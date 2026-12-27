//! IndexNow submission batching, transport abstraction, and offline fake.
//!
//! Enabled by the `indexnow` feature.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use url::Url;

use crate::error::{Error, Result};

/// Default IndexNow submission endpoint.
pub const INDEXNOW_ENDPOINT: &str = "https://api.indexnow.org/indexnow";
/// Maximum URLs per IndexNow POST payload.
pub const INDEXNOW_MAX_URLS: usize = 10_000;

/// IndexNow configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexNowConfig {
    /// Verification key: 8-128 ASCII alphanumeric characters.
    pub key: String,
    /// Host whose URLs may be submitted.
    pub host: String,
    /// Optional absolute URL of the key file.
    pub key_location: Option<String>,
    /// Submission endpoint.
    pub endpoint: String,
}

impl IndexNowConfig {
    /// Creates and validates a configuration.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for an invalid key, host, or endpoint.
    pub fn try_new(key: impl Into<String>, host: impl Into<String>) -> Result<Self> {
        let config = Self {
            key: key.into(),
            host: normalize_host(&host.into())?,
            key_location: None,
            endpoint: INDEXNOW_ENDPOINT.to_owned(),
        };
        config.validate()?;
        Ok(config)
    }

    /// Sets an explicit key file URL.
    pub fn key_location(mut self, location: impl Into<String>) -> Self {
        self.key_location = Some(location.into());
        self
    }

    /// Sets the submission endpoint.
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }

    /// Validates the key, host, key location, and endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] with the failing field.
    pub fn validate(&self) -> Result<()> {
        let key = self.key.trim();
        if !(8..=128).contains(&key.len()) || !key.chars().all(|ch| ch.is_ascii_alphanumeric()) {
            return Err(Error::Validation(
                "IndexNow key must be 8-128 ASCII alphanumeric characters".to_owned(),
            ));
        }
        validate_host(&self.host)?;
        validate_http_url(&self.endpoint, "IndexNow endpoint")?;
        if let Some(location) = &self.key_location {
            validate_http_url(location, "IndexNow keyLocation")?;
        }
        Ok(())
    }

    /// The absolute key file URL (`key_location` or `https://{host}/{key}.txt`).
    pub fn key_url(&self) -> String {
        self.key_location
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("https://{}/{}.txt", self.host, self.key))
    }

    /// The route path serving the verification key: `/{key}.txt`.
    pub fn verification_path(&self) -> String {
        format!("/{}.txt", self.key)
    }

    /// Plain-text response body for the verification route.
    pub fn verification_body(&self) -> &str {
        &self.key
    }

    /// The plain-text HTTP response for the verification route.
    pub fn verification_response(&self) -> laravel::http::Response {
        laravel::http::Response::new(self.verification_body().to_owned())
            .with_header("content-type", "text/plain; charset=utf-8")
    }

    /// Whether `requested_key` matches the configured key.
    pub fn verify_key(&self, requested_key: &str) -> bool {
        !self.key.is_empty() && self.key == requested_key
    }

    /// Validates and batches URLs into submissions of at most 10,000 URLs.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when any URL is not an absolute HTTP(S)
    /// URL on the configured host, or the host itself is invalid.
    pub fn submissions<I, S>(&self, urls: I) -> Result<Vec<IndexNowSubmission>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.validate()?;
        let mut valid: Vec<String> = Vec::new();
        for raw in urls {
            let url = validate_submission_url(self, raw.as_ref())?;
            if !valid.contains(&url) {
                valid.push(url);
            }
        }
        let mut submissions = Vec::new();
        for chunk in valid.chunks(INDEXNOW_MAX_URLS) {
            submissions.push(IndexNowSubmission {
                host: self.host.clone(),
                key: self.key.clone(),
                key_location: self.key_url(),
                url_list: chunk.to_vec(),
                endpoint: self.endpoint.clone(),
            });
        }
        Ok(submissions)
    }

    /// Builds a single-submission payload, rejecting more than 10,000 URLs.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for invalid URLs, an empty list, or too
    /// many URLs.
    pub fn submission<I, S>(&self, urls: I) -> Result<IndexNowSubmission>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let submissions = self.submissions(urls)?;
        if submissions.is_empty() {
            return Err(Error::Validation(
                "IndexNow submission requires at least one URL".to_owned(),
            ));
        }
        if submissions.len() > 1 {
            return Err(Error::Validation(
                "IndexNow submission has more than 10,000 URLs; use batches".to_owned(),
            ));
        }
        submissions
            .into_iter()
            .next()
            .ok_or_else(|| Error::Validation("IndexNow submission is empty".to_owned()))
    }
}

/// An IndexNow POST payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexNowSubmission {
    /// Host the URLs belong to.
    pub host: String,
    /// IndexNow key.
    pub key: String,
    /// Absolute key file URL.
    pub key_location: String,
    /// URLs to submit.
    pub url_list: Vec<String>,
    /// Endpoint used for single GET URLs; not serialized.
    #[serde(skip)]
    pub endpoint: String,
}

impl IndexNowSubmission {
    /// Validates URLs against `config.host` and builds one payload (at most
    /// 10,000 URLs).
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for invalid or foreign URLs.
    pub fn try_new<I, S>(config: &IndexNowConfig, urls: I) -> Result<Self>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        config.submission(urls)
    }

    /// The URL list.
    pub fn urls(&self) -> &[String] {
        &self.url_list
    }

    /// Serializes the POST payload to JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Builds an IndexNow GET URL for a single URL.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when the URL is invalid or is not on the
    /// configured host.
    pub fn single_get_url(config: &IndexNowConfig, url: &str) -> Result<String> {
        config.validate()?;
        let url = validate_submission_url(config, url)?;
        let mut endpoint = Url::parse(config.endpoint.trim())
            .map_err(|error| Error::Validation(format!("invalid IndexNow endpoint: {error}")))?;
        endpoint
            .query_pairs_mut()
            .append_pair("url", &url)
            .append_pair("key", config.key.trim())
            .append_pair("keyLocation", &config.key_url());
        Ok(endpoint.into())
    }

    /// Builds a GET URL for this submission when it holds exactly one URL.
    pub fn get_url(&self) -> Option<String> {
        if self.url_list.len() != 1 {
            return None;
        }
        let mut endpoint = Url::parse(self.endpoint.trim()).ok()?;
        endpoint
            .query_pairs_mut()
            .append_pair("url", self.url_list[0].trim())
            .append_pair("key", self.key.trim())
            .append_pair("keyLocation", &self.key_location);
        Some(endpoint.into())
    }
}

/// A minimal IndexNow HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IndexNowResponse {
    /// HTTP status code.
    pub status: u16,
    /// Optional response body.
    pub body: Option<String>,
}

/// A recorded request made through [`IndexNowFake`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum IndexNowRecord {
    /// A bulk POST submission.
    Bulk {
        /// Submitted payload.
        submission: IndexNowSubmission,
    },
    /// A single-URL GET request.
    SingleGet {
        /// Submitted URL.
        url: String,
        /// Fully built GET request URL.
        request_url: String,
    },
}

/// Transport contract for IndexNow submissions.
pub trait IndexNowTransport: Send + Sync {
    /// Submits a bulk payload.
    fn submit(
        &self,
        submission: &IndexNowSubmission,
    ) -> impl std::future::Future<Output = Result<IndexNowResponse>> + Send;

    /// Submits a single URL through a GET request.
    fn submit_single(
        &self,
        url: &str,
        request_url: &str,
    ) -> impl std::future::Future<Output = Result<IndexNowResponse>> + Send;
}

/// An in-memory transport recording submissions for offline tests.
#[derive(Debug, Clone, Default)]
pub struct IndexNowFake {
    records: Arc<Mutex<Vec<IndexNowRecord>>>,
}

impl IndexNowFake {
    /// Creates an empty fake.
    pub fn new() -> Self {
        Self::default()
    }

    /// All recorded requests in order.
    pub fn records(&self) -> Vec<IndexNowRecord> {
        self.records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Recorded bulk payloads.
    pub fn bulk_submissions(&self) -> Vec<IndexNowSubmission> {
        self.records()
            .into_iter()
            .filter_map(|record| match record {
                IndexNowRecord::Bulk { submission } => Some(submission),
                IndexNowRecord::SingleGet { .. } => None,
            })
            .collect()
    }

    /// Recorded single GET URLs.
    pub fn single_gets(&self) -> Vec<String> {
        self.records()
            .into_iter()
            .filter_map(|record| match record {
                IndexNowRecord::SingleGet { request_url, .. } => Some(request_url),
                IndexNowRecord::Bulk { .. } => None,
            })
            .collect()
    }

    /// Clears all records.
    pub fn clear(&self) {
        self.records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }
}

impl IndexNowTransport for IndexNowFake {
    async fn submit(&self, submission: &IndexNowSubmission) -> Result<IndexNowResponse> {
        self.records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(IndexNowRecord::Bulk {
                submission: submission.clone(),
            });
        Ok(IndexNowResponse {
            status: 200,
            body: None,
        })
    }

    async fn submit_single(&self, url: &str, request_url: &str) -> Result<IndexNowResponse> {
        self.records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(IndexNowRecord::SingleGet {
                url: url.to_owned(),
                request_url: request_url.to_owned(),
            });
        Ok(IndexNowResponse {
            status: 200,
            body: None,
        })
    }
}

/// The default `LaravelIndexNowTransport` timeout.
const DEFAULT_INDEXNOW_TIMEOUT: Duration = Duration::from_secs(10);

/// Shared client for IndexNow submissions: never follows redirects, so the
/// submission key never reaches a redirect target, and never retries.
static INDEXNOW_CLIENT: std::sync::LazyLock<laravel::http::client::Client> =
    std::sync::LazyLock::new(|| {
        laravel::http::client::Client::new().configure_transport(|transport| {
            transport
                .redirect(laravel::http::client::reqwest::redirect::Policy::none())
                .retry(laravel::http::client::reqwest::retry::never())
        })
    });

/// A [`IndexNowTransport`] backed by `laravel::http::client`.
///
/// Bulk submissions use `POST` with the JSON payload; single submissions use
/// `GET` with the built single-URL request. `200` and `202` responses are
/// treated as success, validation statuses (`400`, `403`, `422`) return
/// [`Error::Validation`], redirects (`3xx`) are never followed and return
/// [`Error::Validation`], and server errors (`5xx`), timeouts, and network
/// failures return [`Error::Io`].
#[derive(Debug, Clone)]
pub struct LaravelIndexNowTransport {
    timeout: Duration,
}

impl Default for LaravelIndexNowTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl LaravelIndexNowTransport {
    /// Creates a transport with a 10-second timeout.
    pub fn new() -> Self {
        Self {
            timeout: DEFAULT_INDEXNOW_TIMEOUT,
        }
    }

    /// Sets the per-request timeout.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The configured per-request timeout.
    pub fn timeout_duration(&self) -> Duration {
        self.timeout
    }
}

impl IndexNowTransport for LaravelIndexNowTransport {
    async fn submit(&self, submission: &IndexNowSubmission) -> Result<IndexNowResponse> {
        let response = INDEXNOW_CLIENT
            .post(submission.endpoint.as_str())
            .timeout(laravel::time::ExactDuration::from(self.timeout))
            .json(submission)
            .await
            .map_err(map_indexnow_client_error)?;
        let status = response.status().as_u16();
        let body = response.text().into_owned();
        map_indexnow_status(status, body)
    }

    async fn submit_single(&self, _url: &str, request_url: &str) -> Result<IndexNowResponse> {
        let response = INDEXNOW_CLIENT
            .get(request_url)
            .timeout(laravel::time::ExactDuration::from(self.timeout))
            .await
            .map_err(map_indexnow_client_error)?;
        let status = response.status().as_u16();
        let body = response.text().into_owned();
        map_indexnow_status(status, body)
    }
}

fn map_indexnow_client_error(error: laravel::http::client::Error) -> Error {
    if error.is_timeout() {
        return Error::Io(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            format!("IndexNow request timed out: {error}"),
        ));
    }
    Error::Io(std::io::Error::other(format!(
        "IndexNow request failed: {error}"
    )))
}

fn map_indexnow_status(status: u16, body: String) -> Result<IndexNowResponse> {
    let summary = || {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            String::new()
        } else {
            format!(": {trimmed}")
        }
    };
    match status {
        200..=299 => Ok(IndexNowResponse {
            status,
            body: (!body.trim().is_empty()).then_some(body),
        }),
        300..=399 => Err(Error::Validation(format!(
            "IndexNow redirect status {status} was not followed{}",
            summary()
        ))),
        400 | 403 | 422 => Err(Error::Validation(format!(
            "IndexNow rejected the request with status {status}{}",
            summary()
        ))),
        500..=599 => Err(Error::Io(std::io::Error::other(format!(
            "IndexNow server error with status {status}{}",
            summary()
        )))),
        other => Err(Error::Validation(format!(
            "IndexNow returned unexpected status {other}{}",
            summary()
        ))),
    }
}

/// An IndexNow client that batches submissions and delegates to a transport.
#[derive(Debug, Clone)]
pub struct IndexNowClient<T: IndexNowTransport> {
    config: IndexNowConfig,
    transport: T,
}

impl IndexNowClient<LaravelIndexNowTransport> {
    /// Creates a client backed by `laravel::http::client` with the default
    /// 10-second timeout.
    pub fn with_laravel_http(config: IndexNowConfig) -> Self {
        Self::new(config, LaravelIndexNowTransport::new())
    }

    /// Creates a client backed by `laravel::http::client` with a custom timeout.
    pub fn with_laravel_http_timeout(config: IndexNowConfig, timeout: Duration) -> Self {
        Self::new(config, LaravelIndexNowTransport::new().timeout(timeout))
    }
}

impl<T: IndexNowTransport> IndexNowClient<T> {
    /// Creates a client.
    pub fn new(config: IndexNowConfig, transport: T) -> Self {
        Self { config, transport }
    }

    /// The configuration.
    pub fn config(&self) -> &IndexNowConfig {
        &self.config
    }

    /// The transport.
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Submits one already-built payload.
    ///
    /// # Errors
    ///
    /// Returns the transport's error.
    pub async fn submit(&self, submission: &IndexNowSubmission) -> Result<IndexNowResponse> {
        self.transport.submit(submission).await
    }

    /// Validates URLs, batches them by 10,000, and submits every batch.
    ///
    /// # Errors
    ///
    /// Returns validation or transport errors.
    pub async fn submit_urls<I, S>(&self, urls: I) -> Result<Vec<IndexNowResponse>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut responses = Vec::new();
        for submission in self.config.submissions(urls)? {
            responses.push(self.transport.submit(&submission).await?);
        }
        Ok(responses)
    }

    /// Submits one URL through a GET request.
    ///
    /// # Errors
    ///
    /// Returns validation or transport errors.
    pub async fn submit_single_get(&self, url: &str) -> Result<IndexNowResponse> {
        let request_url = IndexNowSubmission::single_get_url(&self.config, url)?;
        self.transport.submit_single(url.trim(), &request_url).await
    }
}

fn validate_submission_url(config: &IndexNowConfig, raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    let url = Url::parse(trimmed)
        .map_err(|error| Error::Validation(format!("invalid IndexNow URL `{trimmed}`: {error}")))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(Error::Validation(format!(
            "IndexNow URL `{trimmed}` must be an absolute http(s) URL"
        )));
    }
    if !host_matches(&url, &config.host) {
        return Err(Error::Validation(format!(
            "IndexNow URL `{trimmed}` does not belong to host `{}`",
            config.host
        )));
    }
    Ok(url.to_string())
}

fn host_matches(url: &Url, host: &str) -> bool {
    let host = host.trim().to_ascii_lowercase();
    let (expected_host, expected_port) = match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.chars().all(|ch| ch.is_ascii_digit()) => {
            (name.to_owned(), Some(port.to_owned()))
        }
        _ => (host, None),
    };
    url.host_str()
        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(&expected_host))
        && expected_port.is_none_or(|port| {
            url.port().map(|value| value.to_string()).as_deref() == Some(port.as_str())
        })
}

fn normalize_host(host: &str) -> Result<String> {
    let raw = host.trim();
    if let Some((scheme, _)) = raw.split_once("://")
        && !scheme.eq_ignore_ascii_case("http")
        && !scheme.eq_ignore_ascii_case("https")
    {
        return Err(Error::Validation(format!(
            "invalid IndexNow host `{host}`: unsupported scheme `{scheme}`"
        )));
    }
    let without_scheme = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .unwrap_or(raw);
    let host = without_scheme
        .split('/')
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    validate_host(&host)?;
    Ok(host)
}

fn validate_host(host: &str) -> Result<()> {
    let host = host.trim();
    let (name, port) = match host.split_once(':') {
        Some((name, port)) => {
            if port.is_empty()
                || port.len() > 5
                || !port.chars().all(|ch| ch.is_ascii_digit())
                || name.contains(':')
            {
                return Err(Error::Validation(format!("invalid IndexNow host `{host}`")));
            }
            (name, Some(port))
        }
        None => (host, None),
    };
    let _ = port;
    if name.is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-'))
        || !name.chars().any(|ch| ch.is_ascii_alphanumeric())
    {
        return Err(Error::Validation(format!("invalid IndexNow host `{host}`")));
    }
    Ok(())
}

fn validate_http_url(value: &str, field: &str) -> Result<()> {
    let trimmed = value.trim();
    let url = Url::parse(trimmed)
        .map_err(|error| Error::Validation(format!("invalid {field} `{trimmed}`: {error}")))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(Error::Validation(format!(
            "{field} `{trimmed}` must be an absolute http(s) URL"
        )));
    }
    Ok(())
}
