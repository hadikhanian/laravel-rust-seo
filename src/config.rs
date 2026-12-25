//! Layer 1 configuration: site-wide SEO defaults.

use laravel::config::Env;
use serde::Serialize;
use url::Url;

#[cfg(feature = "ard")]
use crate::ard::ArdCatalog;
use crate::error::{Error, Result};
#[cfg(feature = "indexnow")]
use crate::indexnow::IndexNowConfig;
#[cfg(feature = "llms")]
use crate::llms::LlmsTxt;
use crate::meta::{Hreflang, MetaTag, RobotsDirective};
use crate::open_graph::OpenGraph;
use crate::robots::{RobotsPolicy, RobotsPreset};
use crate::schema::{JsonLdMode, Node, Organization, SchemaGraph, WebSite};
use crate::twitter::TwitterCard;

/// A title template split around its single `%s` placeholder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TitleTemplate {
    /// Text before `%s`.
    pub before: String,
    /// Text after `%s`.
    pub after: String,
}

impl TitleTemplate {
    /// Parses a template such as `%s | Example`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidTitleTemplate`] unless `%s` appears exactly once.
    pub fn parse(template: impl Into<String>) -> Result<Self> {
        let template = template.into();
        let mut parts = template.split("%s");
        let (Some(before), Some(after), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(Error::InvalidTitleTemplate(template));
        };

        Ok(Self {
            before: before.to_owned(),
            after: after.to_owned(),
        })
    }

    /// Alias for [`parse`](Self::parse).
    pub fn new(template: impl Into<String>) -> Result<Self> {
        Self::parse(template)
    }

    /// Renders a page title through the template.
    pub fn render(&self, title: &str) -> String {
        format!("{}{title}{}", self.before, self.after)
    }
}

/// Canonical URL normalization policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CanonicalPolicy {
    /// Remove tracking query parameters.
    pub strip_tracking_params: bool,
    /// Tracking parameter names; a trailing `*` matches a prefix.
    pub tracking_params: Vec<String>,
    /// When non-empty, keep only these query parameters.
    pub keep_query_params: Vec<String>,
    /// `Some(true)` forces a trailing slash, `Some(false)` removes it.
    pub enforce_trailing_slash: Option<bool>,
}

impl Default for CanonicalPolicy {
    fn default() -> Self {
        Self {
            strip_tracking_params: true,
            tracking_params: ["utm_*", "fbclid", "gclid", "mc_*", "igshid", "ref"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            keep_query_params: Vec::new(),
            enforce_trailing_slash: None,
        }
    }
}

impl CanonicalPolicy {
    /// Creates the default policy: strip common tracking parameters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Disables tracking parameter stripping.
    pub fn keep_tracking_params(mut self) -> Self {
        self.strip_tracking_params = false;
        self
    }

    /// Replaces the tracking parameter patterns.
    pub fn tracking_params(mut self, params: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tracking_params = params.into_iter().map(Into::into).collect();
        self
    }

    /// Restricts the query string to these parameters.
    pub fn keep_query_params(
        mut self,
        params: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.keep_query_params = params.into_iter().map(Into::into).collect();
        self
    }

    /// Enforces or removes a trailing slash.
    pub fn enforce_trailing_slash(mut self, enforce: bool) -> Self {
        self.enforce_trailing_slash = Some(enforce);
        self
    }

    /// Whether `key` matches a tracking pattern.
    pub fn is_tracking_param(&self, key: &str) -> bool {
        let key = key.trim().to_ascii_lowercase();
        self.tracking_params.iter().any(|pattern| {
            let pattern = pattern.trim().to_ascii_lowercase();
            match pattern.strip_suffix('*') {
                Some(prefix) => key.starts_with(prefix),
                None => key == pattern,
            }
        })
    }

    /// Resolves a URL to absolute form, strips tracking parameters, drops the
    /// fragment, and applies the trailing-slash policy.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidUrl`] when the URL is malformed, relative without a
    /// usable `base_url`, or not HTTP(S).
    pub fn normalize(&self, input: &str, base_url: Option<&str>) -> Result<String> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(Error::InvalidUrl {
                value: input.to_owned(),
                reason: "URL is empty".to_owned(),
            });
        }

        let mut url = resolve_parsed(trimmed, base_url)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(Error::InvalidUrl {
                value: input.to_owned(),
                reason: "canonical URLs must use http or https".to_owned(),
            });
        }

        url.set_fragment(None);

        let should_filter = self.strip_tracking_params || !self.keep_query_params.is_empty();
        if should_filter {
            let pairs: Vec<(String, String)> = url
                .query_pairs()
                .filter(|(key, _)| {
                    let key_lc = key.trim().to_ascii_lowercase();
                    let allowed = self.keep_query_params.is_empty()
                        || self
                            .keep_query_params
                            .iter()
                            .any(|kept| kept.trim().eq_ignore_ascii_case(&key_lc));
                    let tracking = self.strip_tracking_params && self.is_tracking_param(&key_lc);
                    allowed && !tracking
                })
                .map(|(key, value)| (key.into_owned(), value.into_owned()))
                .collect();

            if pairs.is_empty() {
                url.set_query(None);
            } else {
                let mut serializer = url.query_pairs_mut();
                serializer.clear();
                for (key, value) in &pairs {
                    serializer.append_pair(key, value);
                }
            }
        }

        if let Some(enforce) = self.enforce_trailing_slash {
            let path = url.path().to_owned();
            if enforce {
                if !path.ends_with('/') {
                    url.set_path(&format!("{path}/"));
                }
            } else if path.len() > 1 && path.ends_with('/') {
                url.set_path(path.trim_end_matches('/'));
            }
        }

        Ok(url.into())
    }
}

/// Resolves `input` to an absolute HTTP(S) URL, using `base_url` for relative
/// references. Preserves query parameters.
///
/// # Errors
///
/// Returns [`Error::InvalidUrl`] when the URL is malformed or relative without a
/// usable base URL.
pub fn resolve_url(input: &str, base_url: Option<&str>) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(Error::InvalidUrl {
            value: input.to_owned(),
            reason: "URL is empty".to_owned(),
        });
    }

    let url = resolve_parsed(trimmed, base_url)?;
    Ok(url.into())
}

fn resolve_parsed(input: &str, base_url: Option<&str>) -> Result<Url> {
    if let Ok(url) = Url::parse(input) {
        return Ok(url);
    }

    let Some(base) = base_url.map(str::trim).filter(|base| !base.is_empty()) else {
        return Err(Error::InvalidUrl {
            value: input.to_owned(),
            reason: "relative URL without a base URL".to_owned(),
        });
    };

    let base = Url::parse(base).map_err(|error| Error::InvalidUrl {
        value: base.to_owned(),
        reason: error.to_string(),
    })?;
    base.join(input).map_err(|error| Error::InvalidUrl {
        value: input.to_owned(),
        reason: error.to_string(),
    })
}

/// Search engine and platform verification tokens.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct VerificationConfig {
    /// Google Search Console token.
    pub google: Option<String>,
    /// Bing Webmaster token.
    pub bing: Option<String>,
    /// Yandex Webmaster token.
    pub yandex: Option<String>,
    /// Baidu token.
    pub baidu: Option<String>,
    /// Pinterest domain verification token.
    pub pinterest: Option<String>,
    /// Meta domain verification token.
    pub facebook: Option<String>,
    /// Apple site verification token.
    pub apple: Option<String>,
}

impl VerificationConfig {
    /// Creates an empty verification config.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether no token is set.
    pub fn is_empty(&self) -> bool {
        self.google.is_none()
            && self.bing.is_none()
            && self.yandex.is_none()
            && self.baidu.is_none()
            && self.pinterest.is_none()
            && self.facebook.is_none()
            && self.apple.is_none()
    }

    /// Sets the Google token.
    pub fn google(mut self, token: impl Into<String>) -> Self {
        self.google = Some(token.into());
        self
    }

    /// Sets the Bing token.
    pub fn bing(mut self, token: impl Into<String>) -> Self {
        self.bing = Some(token.into());
        self
    }

    /// Sets the Yandex token.
    pub fn yandex(mut self, token: impl Into<String>) -> Self {
        self.yandex = Some(token.into());
        self
    }

    /// Sets the Baidu token.
    pub fn baidu(mut self, token: impl Into<String>) -> Self {
        self.baidu = Some(token.into());
        self
    }

    /// Sets the Pinterest token.
    pub fn pinterest(mut self, token: impl Into<String>) -> Self {
        self.pinterest = Some(token.into());
        self
    }

    /// Sets the Meta/Facebook token.
    pub fn facebook(mut self, token: impl Into<String>) -> Self {
        self.facebook = Some(token.into());
        self
    }

    /// Sets the Apple token.
    pub fn apple(mut self, token: impl Into<String>) -> Self {
        self.apple = Some(token.into());
        self
    }

    /// The verification tags in deterministic order.
    pub fn meta_tags(&self) -> Vec<MetaTag> {
        [
            ("google-site-verification", self.google.as_deref()),
            ("msvalidate.01", self.bing.as_deref()),
            ("yandex-verification", self.yandex.as_deref()),
            ("baidu-site-verification", self.baidu.as_deref()),
            ("p:domain_verify", self.pinterest.as_deref()),
            ("facebook-domain-verification", self.facebook.as_deref()),
            ("apple-site-verification", self.apple.as_deref()),
        ]
        .into_iter()
        .filter_map(|(name, token)| {
            let token = token?;
            let token = token.trim();
            if token.is_empty() {
                None
            } else {
                Some(MetaTag::name(name, token))
            }
        })
        .collect()
    }
}

/// Defaults for one HTTP error page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ErrorPageConfig {
    /// Error page title.
    pub title: Option<String>,
    /// Error page description.
    pub description: Option<String>,
    /// Robots directives; defaults to `noindex, follow`.
    pub robots: Vec<RobotsDirective>,
}

impl Default for ErrorPageConfig {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            robots: vec![RobotsDirective::NoIndex, RobotsDirective::Follow],
        }
    }
}

impl ErrorPageConfig {
    /// Creates error page defaults with `noindex, follow`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the error page title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the error page description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Replaces the robots directives.
    pub fn robots(mut self, robots: impl IntoIterator<Item = RobotsDirective>) -> Self {
        self.robots = robots.into_iter().collect();
        self
    }
}

/// Defaults for 404 and 500 error pages.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ErrorPagesConfig {
    /// 404 Not Found defaults.
    pub not_found: ErrorPageConfig,
    /// 500 Internal Server Error defaults.
    pub server_error: ErrorPageConfig,
}

impl ErrorPagesConfig {
    /// Creates the default error page configuration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the 404 defaults.
    pub fn not_found(mut self, config: ErrorPageConfig) -> Self {
        self.not_found = config;
        self
    }

    /// Sets the 500 defaults.
    pub fn server_error(mut self, config: ErrorPageConfig) -> Self {
        self.server_error = config;
        self
    }

    /// Looks up defaults by status code.
    pub fn for_status(&self, status: u16) -> Option<&ErrorPageConfig> {
        match status {
            404 => Some(&self.not_found),
            500..=599 => Some(&self.server_error),
            _ => None,
        }
    }
}

/// Opt-in toggles for optional services. Everything defaults to `false`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OptionalServicesConfig {
    /// Serve a `robots.txt` route.
    pub robots_route: bool,
    /// Generate XML sitemaps.
    pub sitemap: bool,
    /// Serve AI Readiness Discovery documents.
    pub ard: bool,
    /// Generate agent skill manifests.
    pub agent_skills: bool,
    /// Enable WebMCP discovery.
    pub webmcp: bool,
    /// Serve `llms.txt`.
    pub llms: bool,
    /// Submit URLs to IndexNow.
    pub indexnow: bool,
    /// Apply SEO HTTP headers through middleware.
    pub http_headers_middleware: bool,
    /// Register enabled SEO discovery routes in the `web` middleware group so
    /// group middleware such as security headers also runs on them.
    pub use_web_middleware: bool,
}

impl OptionalServicesConfig {
    /// Creates a config with every optional service disabled.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers enabled SEO discovery routes in the `web` middleware group
    /// instead of the bare router.
    pub fn use_web_middleware(mut self, enabled: bool) -> Self {
        self.use_web_middleware = enabled;
        self
    }
}

/// Site-wide SEO configuration (Layer 1).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SeoConfig {
    /// Site or application name.
    pub site_name: String,
    /// Canonical origin, such as `https://example.com`.
    pub base_url: Option<String>,
    /// Default title template.
    pub title_template: Option<TitleTemplate>,
    /// Default title used when a page has none.
    pub default_title: Option<String>,
    /// Default meta description.
    pub default_description: Option<String>,
    /// Canonical normalization policy.
    pub canonical: CanonicalPolicy,
    /// Default robots directives.
    pub default_robots: Vec<RobotsDirective>,
    /// Site verification tokens.
    pub verifications: VerificationConfig,
    /// Default hreflang alternates.
    pub default_hreflangs: Vec<Hreflang>,
    /// Default Open Graph metadata.
    pub default_og: OpenGraph,
    /// Default Twitter/X card metadata.
    pub default_twitter: TwitterCard,
    /// Error page defaults.
    pub error_pages: ErrorPagesConfig,
    /// Optional service toggles.
    pub services: OptionalServicesConfig,
    /// Default JSON-LD graph nodes.
    pub schema_graph: SchemaGraph,
    /// Default organization node added to the JSON-LD graph.
    pub organization: Option<Organization>,
    /// Default website node added to the JSON-LD graph.
    pub website: Option<WebSite>,
    /// JSON-LD script layout.
    pub json_ld_mode: JsonLdMode,
    /// The robots.txt crawler policy.
    pub robots: RobotsPolicy,
    /// Optional default ARD catalog.
    #[cfg(feature = "ard")]
    pub ard_catalog: Option<ArdCatalog>,
    /// Optional default llms.txt document.
    #[cfg(feature = "llms")]
    pub llms: Option<LlmsTxt>,
    /// Optional IndexNow configuration.
    #[cfg(feature = "indexnow")]
    pub indexnow: Option<IndexNowConfig>,
}

impl SeoConfig {
    /// Creates a config for a named site.
    pub fn new(site_name: impl Into<String>) -> Self {
        Self {
            site_name: site_name.into(),
            ..Self::default()
        }
    }

    /// Sets the site name.
    pub fn site_name(mut self, site_name: impl Into<String>) -> Self {
        self.site_name = site_name.into();
        self
    }

    /// Sets the base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Sets the title template.
    pub fn title_template(mut self, template: TitleTemplate) -> Self {
        self.title_template = Some(template);
        self
    }

    /// Parses and sets the title template.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidTitleTemplate`] for a malformed template.
    pub fn try_title_template(mut self, template: impl Into<String>) -> Result<Self> {
        self.title_template = Some(TitleTemplate::parse(template)?);
        Ok(self)
    }

    /// Sets the default title.
    pub fn default_title(mut self, title: impl Into<String>) -> Self {
        self.default_title = Some(title.into());
        self
    }

    /// Sets the default description.
    pub fn default_description(mut self, description: impl Into<String>) -> Self {
        self.default_description = Some(description.into());
        self
    }

    /// Sets the canonical policy.
    pub fn canonical(mut self, policy: CanonicalPolicy) -> Self {
        self.canonical = policy;
        self
    }

    /// Sets the default robots directives.
    pub fn default_robots(mut self, robots: impl IntoIterator<Item = RobotsDirective>) -> Self {
        self.default_robots = robots.into_iter().collect();
        self
    }

    /// Sets the verification config.
    pub fn verifications(mut self, verifications: VerificationConfig) -> Self {
        self.verifications = verifications;
        self
    }

    /// Sets the default hreflang alternates.
    pub fn default_hreflangs(mut self, hreflangs: impl IntoIterator<Item = Hreflang>) -> Self {
        self.default_hreflangs = hreflangs.into_iter().collect();
        self
    }

    /// Sets the default Open Graph metadata.
    pub fn default_og(mut self, open_graph: OpenGraph) -> Self {
        self.default_og = open_graph;
        self
    }

    /// Sets the default Twitter/X card metadata.
    pub fn default_twitter(mut self, twitter: TwitterCard) -> Self {
        self.default_twitter = twitter;
        self
    }

    /// Sets the error page defaults.
    pub fn error_pages(mut self, error_pages: ErrorPagesConfig) -> Self {
        self.error_pages = error_pages;
        self
    }

    /// Sets the optional service toggles.
    pub fn services(mut self, services: OptionalServicesConfig) -> Self {
        self.services = services;
        self
    }

    /// Sets the default JSON-LD graph.
    pub fn schema_graph(mut self, schema_graph: SchemaGraph) -> Self {
        self.schema_graph = schema_graph;
        self
    }

    /// Appends a default JSON-LD node to the schema graph.
    pub fn schema(mut self, node: impl Into<Node>) -> Self {
        self.schema_graph.push(node);
        self
    }

    /// Sets the default organization node.
    pub fn organization(mut self, organization: Organization) -> Self {
        self.organization = Some(organization);
        self
    }

    /// Sets the default website node.
    pub fn website(mut self, website: WebSite) -> Self {
        self.website = Some(website);
        self
    }

    /// Sets the JSON-LD script layout.
    pub fn json_ld_mode(mut self, mode: JsonLdMode) -> Self {
        self.json_ld_mode = mode;
        self
    }

    /// Sets the robots.txt policy.
    pub fn robots(mut self, robots: RobotsPolicy) -> Self {
        self.robots = robots;
        self
    }

    /// Builds the robots.txt policy from a preset.
    pub fn robots_preset(mut self, preset: RobotsPreset) -> Self {
        self.robots = RobotsPolicy::from_preset(preset);
        self
    }

    /// Sets the default ARD catalog.
    #[cfg(feature = "ard")]
    pub fn ard_catalog(mut self, catalog: ArdCatalog) -> Self {
        self.ard_catalog = Some(catalog);
        self
    }

    /// Sets the default `llms.txt` document.
    #[cfg(feature = "llms")]
    pub fn llms(mut self, llms: LlmsTxt) -> Self {
        self.llms = Some(llms);
        self
    }

    /// Sets the IndexNow configuration.
    #[cfg(feature = "indexnow")]
    pub fn indexnow(mut self, config: IndexNowConfig) -> Self {
        self.indexnow = Some(config);
        self
    }

    /// Builds a configuration from `SEO_*` environment variables.
    ///
    /// Reads `SEO_SITE_NAME`, `SEO_BASE_URL`, `SEO_TITLE_TEMPLATE`,
    /// `SEO_DEFAULT_DESCRIPTION`, `SEO_ROBOTS_PRESET`, the boolean toggles
    /// `SEO_ENABLE_ROBOTS`, `SEO_ENABLE_SITEMAP`, `SEO_ENABLE_ARD`,
    /// `SEO_ENABLE_AGENT_SKILLS`, `SEO_ENABLE_WEBMCP`, `SEO_ENABLE_LLMS`,
    /// `SEO_ENABLE_INDEXNOW`, `SEO_HTTP_HEADERS`, `SEO_USE_WEB_MIDDLEWARE`, and
    /// with the `indexnow` feature `SEO_INDEXNOW_KEY`, `SEO_INDEXNOW_HOST`,
    /// and `SEO_INDEXNOW_KEY_LOCATION`.
    ///
    /// Every boolean toggle defaults to `false`. Invalid values are logged and
    /// ignored.
    pub fn from_env(env: &Env) -> Self {
        let mut seo = Self::default();

        if let Some(site_name) = env.get::<String>("SEO_SITE_NAME") {
            seo.site_name = site_name;
        }
        if let Some(base_url) = env.get::<String>("SEO_BASE_URL") {
            seo.base_url = Some(base_url);
        }
        if let Some(raw) = env.get::<String>("SEO_TITLE_TEMPLATE") {
            match TitleTemplate::parse(raw) {
                Ok(template) => seo.title_template = Some(template),
                Err(error) => tracing::warn!(%error, "invalid SEO_TITLE_TEMPLATE ignored"),
            }
        }
        if let Some(description) = env.get::<String>("SEO_DEFAULT_DESCRIPTION") {
            seo.default_description = Some(description);
        }
        if let Some(raw) = env.get::<String>("SEO_ROBOTS_PRESET") {
            match parse_robots_preset(&raw) {
                Some(preset) => seo.robots = RobotsPolicy::from_preset(preset),
                None => tracing::warn!(value = %raw, "unknown SEO_ROBOTS_PRESET ignored"),
            }
        }

        seo.services.robots_route = env.get::<bool>("SEO_ENABLE_ROBOTS").unwrap_or(false);
        seo.services.sitemap = env.get::<bool>("SEO_ENABLE_SITEMAP").unwrap_or(false);
        seo.services.ard = env.get::<bool>("SEO_ENABLE_ARD").unwrap_or(false);
        seo.services.agent_skills = env.get::<bool>("SEO_ENABLE_AGENT_SKILLS").unwrap_or(false);
        seo.services.webmcp = env.get::<bool>("SEO_ENABLE_WEBMCP").unwrap_or(false);
        seo.services.llms = env.get::<bool>("SEO_ENABLE_LLMS").unwrap_or(false);
        seo.services.indexnow = env.get::<bool>("SEO_ENABLE_INDEXNOW").unwrap_or(false);
        seo.services.http_headers_middleware = env.get::<bool>("SEO_HTTP_HEADERS").unwrap_or(false);
        seo.services.use_web_middleware =
            env.get::<bool>("SEO_USE_WEB_MIDDLEWARE").unwrap_or(false);

        #[cfg(feature = "indexnow")]
        {
            let key = env.get::<String>("SEO_INDEXNOW_KEY");
            let host = env.get::<String>("SEO_INDEXNOW_HOST");
            if let (Some(key), Some(host)) = (key, host) {
                match IndexNowConfig::try_new(key, host) {
                    Ok(mut config) => {
                        if let Some(location) = env.get::<String>("SEO_INDEXNOW_KEY_LOCATION") {
                            config = config.key_location(location);
                        }
                        match config.validate() {
                            Ok(()) => seo.indexnow = Some(config),
                            Err(error) => {
                                tracing::warn!(%error, "invalid IndexNow environment config ignored")
                            }
                        }
                    }
                    Err(error) => {
                        tracing::warn!(%error, "invalid IndexNow environment config ignored")
                    }
                }
            }
        }

        seo
    }
}

fn parse_robots_preset(value: &str) -> Option<RobotsPreset> {
    match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
        "allow-all" | "allowall" => Some(RobotsPreset::AllowAll),
        "allow-search-block-training" | "allowsearchblocktraining" => {
            Some(RobotsPreset::AllowSearchBlockTraining)
        }
        "allow-all-ai-agents" | "allowallaiagents" => Some(RobotsPreset::AllowAllAiAgents),
        "block-all-ai" | "blockallai" => Some(RobotsPreset::BlockAllAi),
        "strict-private" | "strictprivate" => Some(RobotsPreset::StrictPrivate),
        "custom" => Some(RobotsPreset::Custom),
        _ => None,
    }
}
