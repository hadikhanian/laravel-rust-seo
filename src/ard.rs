//! ARD v1.0 (AI Resource Discovery) catalog generation.
//!
//! Enabled by the `ard` feature. [`ArdCatalog`] serializes to `ard.json` and
//! `ai-catalog.json`, validates URN identifiers (`urn:air:<domain>:<namespace>:<name>`),
//! registers an `Agentmap:` line on a [`RobotsPolicy`], and provides `<link rel="ard">`
//! and `Link` header helpers.

use std::fmt;

use serde::Serialize;
use url::Url;

use crate::diagnostics::{Diagnostic, Severity};
use crate::error::{Error, Result};
use crate::meta::LinkTag;
use crate::robots::RobotsPolicy;

/// Path served for the ARD catalog.
pub const ARD_PATH: &str = "/.well-known/ard.json";
/// Alternate path served for the same catalog.
pub const AI_CATALOG_PATH: &str = "/.well-known/ai-catalog.json";
/// The ARD specification version emitted in `specVersion`.
pub const ARD_SPEC_VERSION: &str = "1.0";

/// The catalog host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArdHost {
    /// Human-readable host name.
    pub display_name: String,
    /// Host identifier, usually the domain name.
    pub identifier: String,
}

impl ArdHost {
    /// Creates a host.
    pub fn new(display_name: impl Into<String>, identifier: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            identifier: identifier.into(),
        }
    }

    /// The bare domain used to build URNs.
    pub fn domain(&self) -> String {
        let raw = self.identifier.trim();
        let without_scheme = raw
            .strip_prefix("https://")
            .or_else(|| raw.strip_prefix("http://"))
            .unwrap_or(raw);
        let host = without_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .trim();
        if is_urn_component(host) {
            host.to_ascii_lowercase()
        } else {
            "localhost".to_owned()
        }
    }
}

/// Optional trust manifest for an ARD entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArdTrustManifest {
    /// Identity documentation URL or DID.
    pub identity: Option<String>,
    /// License URL or identifier.
    pub license: Option<String>,
    /// Contact URL, email, or handle.
    pub contact: Option<String>,
}

impl ArdTrustManifest {
    /// Creates an empty trust manifest.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the identity reference.
    pub fn identity(mut self, value: impl Into<String>) -> Self {
        self.identity = Some(value.into());
        self
    }

    /// Sets the license reference.
    pub fn license(mut self, value: impl Into<String>) -> Self {
        self.license = Some(value.into());
        self
    }

    /// Sets the contact reference.
    pub fn contact(mut self, value: impl Into<String>) -> Self {
        self.contact = Some(value.into());
        self
    }

    /// Whether no trust field is set.
    pub fn is_empty(&self) -> bool {
        self.identity.is_none() && self.license.is_none() && self.contact.is_none()
    }
}

/// One ARD catalog entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArdEntry {
    /// Validated URN identifier: `urn:air:<domain>:<namespace>:<name>`.
    pub identifier: String,
    /// Human-readable name.
    pub display_name: String,
    /// Entry type, such as `agent-skill`, `webmcp-tool`, or `website`.
    #[serde(rename = "type")]
    pub entry_type: String,
    /// Primary URL.
    pub url: String,
    /// Optional description.
    pub description: Option<String>,
    /// Capability tags.
    pub capabilities: Vec<String>,
    /// Representative user queries (2-5 recommended).
    pub representative_queries: Vec<String>,
    /// Optional trust manifest.
    pub trust_manifest: Option<ArdTrustManifest>,
}

impl ArdEntry {
    /// Creates and validates an entry.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when the URN, URL, or required fields are invalid.
    pub fn try_new(
        identifier: impl Into<String>,
        display_name: impl Into<String>,
        entry_type: impl Into<String>,
        url: impl Into<String>,
    ) -> Result<Self> {
        let entry = Self {
            identifier: identifier.into(),
            display_name: display_name.into(),
            entry_type: entry_type.into(),
            url: url.into(),
            description: None,
            capabilities: Vec::new(),
            representative_queries: Vec::new(),
            trust_manifest: None,
        };
        entry.validate()?;
        Ok(entry)
    }

    /// Sets the description.
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Replaces the capability tags.
    pub fn capabilities(
        mut self,
        capabilities: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.capabilities = capabilities.into_iter().map(Into::into).collect();
        self
    }

    /// Appends a capability tag.
    pub fn capability(mut self, capability: impl Into<String>) -> Self {
        self.capabilities.push(capability.into());
        self
    }

    /// Replaces the representative queries.
    pub fn representative_queries(
        mut self,
        queries: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.representative_queries = queries.into_iter().map(Into::into).collect();
        self
    }

    /// Appends a representative query.
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.representative_queries.push(query.into());
        self
    }

    /// Sets the trust manifest.
    pub fn trust_manifest(mut self, trust_manifest: ArdTrustManifest) -> Self {
        self.trust_manifest = Some(trust_manifest);
        self
    }

    /// Validates the entry's URN, required text fields, URL, and collections.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] with a specific reason.
    pub fn validate(&self) -> Result<()> {
        validate_urn(&self.identifier)?;
        if self.display_name.trim().is_empty() {
            return Err(Error::Validation(
                "ARD entry displayName is required".to_owned(),
            ));
        }
        if self.entry_type.trim().is_empty() {
            return Err(Error::Validation("ARD entry type is required".to_owned()));
        }
        let url = Url::parse(self.url.trim()).map_err(|error| {
            Error::Validation(format!(
                "ARD entry `{}` has an invalid url: {error}",
                self.identifier
            ))
        })?;
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
            return Err(Error::Validation(format!(
                "ARD entry `{}` url must be an absolute http(s) URL",
                self.identifier
            )));
        }
        if self
            .capabilities
            .iter()
            .any(|value| value.trim().is_empty())
        {
            return Err(Error::Validation(format!(
                "ARD entry `{}` has an empty capability",
                self.identifier
            )));
        }
        if self.representative_queries.len() > 5 {
            return Err(Error::Validation(format!(
                "ARD entry `{}` has more than 5 representative queries",
                self.identifier
            )));
        }
        if self
            .representative_queries
            .iter()
            .any(|value| value.trim().is_empty())
        {
            return Err(Error::Validation(format!(
                "ARD entry `{}` has an empty representative query",
                self.identifier
            )));
        }
        if let Some(manifest) = &self.trust_manifest {
            for (name, value) in [
                ("identity", &manifest.identity),
                ("license", &manifest.license),
                ("contact", &manifest.contact),
            ] {
                if value
                    .as_deref()
                    .is_some_and(|value| value.trim().is_empty())
                {
                    return Err(Error::Validation(format!(
                        "ARD entry `{}` trustManifest.{name} cannot be empty",
                        self.identifier
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Validates an ARD URN of the form `urn:air:<domain>:<namespace>:<name>`.
///
/// # Errors
///
/// Returns [`Error::Validation`] when the URN does not match the required shape.
pub fn validate_urn(identifier: &str) -> Result<()> {
    let parts: Vec<&str> = identifier.trim().split(':').collect();
    if parts.len() != 5
        || parts[0] != "urn"
        || parts[1] != "air"
        || !is_urn_domain(parts[2])
        || !is_urn_component(parts[3])
        || !is_urn_component(parts[4])
    {
        return Err(Error::Validation(format!(
            "invalid ARD URN `{identifier}`; expected `urn:air:<domain>:<namespace>:<name>`"
        )));
    }
    Ok(())
}

fn is_urn_component(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

fn is_urn_domain(value: &str) -> bool {
    is_urn_component(value) && value.chars().any(|ch| ch.is_ascii_alphanumeric())
}

/// A versioned ARD v1.0 catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArdCatalog {
    /// Emitted as `specVersion`; defaults to `1.0`.
    pub spec_version: String,
    /// Catalog host.
    pub host: ArdHost,
    /// Catalog entries.
    pub entries: Vec<ArdEntry>,
}

impl ArdCatalog {
    /// Creates an empty catalog for a host.
    pub fn new(host_display_name: impl Into<String>, host_identifier: impl Into<String>) -> Self {
        Self {
            spec_version: ARD_SPEC_VERSION.to_owned(),
            host: ArdHost::new(host_display_name, host_identifier),
            entries: Vec::new(),
        }
    }

    /// Replaces the host.
    pub fn host(mut self, host: ArdHost) -> Self {
        self.host = host;
        self
    }

    /// Adds or replaces an entry by identifier.
    pub fn add(&mut self, entry: ArdEntry) -> &mut Self {
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|existing| existing.identifier == entry.identifier)
        {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
        self
    }

    /// Adds or replaces an entry and returns `self`.
    pub fn entry(mut self, entry: ArdEntry) -> Self {
        self.add(entry);
        self
    }

    /// Appends entries, replacing duplicates by identifier.
    pub fn with_entries(mut self, entries: impl IntoIterator<Item = ArdEntry>) -> Self {
        for entry in entries {
            self.add(entry);
        }
        self
    }

    /// The entries in insertion order.
    pub fn entries(&self) -> &[ArdEntry] {
        &self.entries
    }

    /// The host's bare domain.
    pub fn host_domain(&self) -> String {
        self.host.domain()
    }

    /// Validates the host and every entry.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for an empty host or invalid entry.
    pub fn validate(&self) -> Result<()> {
        if self.spec_version.trim().is_empty() {
            return Err(Error::Validation("ARD specVersion is required".to_owned()));
        }
        if self.host.display_name.trim().is_empty() || self.host.identifier.trim().is_empty() {
            return Err(Error::Validation(
                "ARD host displayName and identifier are required".to_owned(),
            ));
        }
        for entry in &self.entries {
            entry.validate()?;
        }
        Ok(())
    }

    /// Audit advisories for the catalog. Warns when an entry has no
    /// representative queries, has fewer than 2 or more than 5, or fails
    /// validation.
    pub fn audit(&self) -> Vec<Diagnostic> {
        let mut advisories = Vec::new();
        if let Err(error) = self.validate() {
            advisories.push(
                Diagnostic::new(Severity::Warning, "ard_invalid_catalog", error.to_string())
                    .field("ard"),
            );
        }
        for entry in &self.entries {
            if entry.representative_queries.is_empty() {
                advisories.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "ard_missing_representative_queries",
                        format!(
                            "ARD entry `{}` has no representative queries; 2-5 queries are recommended for AI discovery.",
                            entry.identifier
                        ),
                    )
                    .field("ard.representativeQueries"),
                );
            } else if !(2..=5).contains(&entry.representative_queries.len()) {
                advisories.push(
                    Diagnostic::new(
                        Severity::Info,
                        "ard_representative_queries_recommendation",
                        format!(
                            "ARD entry `{}` has {} representative queries; 2-5 are recommended.",
                            entry.identifier,
                            entry.representative_queries.len()
                        ),
                    )
                    .field("ard.representativeQueries"),
                );
            }
        }
        advisories
    }

    /// Serializes the catalog to compact JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Serializes the catalog to pretty JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_pretty_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Builds an HTTP JSON response with CORS headers.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on serialization failure.
    pub fn to_http_response(&self) -> Result<laravel::http::Response> {
        let body = self.to_json()?;
        Ok(laravel::http::Response::new(body)
            .with_header("content-type", "application/json; charset=utf-8")
            .with_header("access-control-allow-origin", "*"))
    }

    /// The absolute catalog URL for a base URL.
    pub fn catalog_url(base_url: &str) -> String {
        format!("{}{}", base_url.trim().trim_end_matches('/'), ARD_PATH)
    }

    /// The absolute Agentmap URL for a base URL.
    pub fn agentmap_url(base_url: &str) -> String {
        Self::catalog_url(base_url)
    }

    /// Registers the catalog as an `Agentmap:` on a robots policy.
    pub fn register_agentmap(&self, policy: RobotsPolicy, base_url: &str) -> RobotsPolicy {
        policy.agentmap(Self::agentmap_url(base_url))
    }

    /// Builds a `<link rel="ard">` tag for the catalog URL.
    pub fn link_tag(base_url: &str) -> LinkTag {
        LinkTag::new("ard", Self::catalog_url(base_url))
    }

    /// Builds an HTTP `Link` header value for the catalog.
    pub fn link_header(base_url: &str) -> (String, String) {
        (
            "Link".to_owned(),
            format!("<{}>; rel=\"ard\"", Self::catalog_url(base_url)),
        )
    }

    /// Appends the catalog's representative queries for a skill or tool.
    pub fn host_urn_domain(&self) -> String {
        self.host.domain()
    }
}

impl fmt::Display for ArdCatalog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.host.display_name)
    }
}
