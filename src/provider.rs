//! Framework integration: [`SeoRegistry`], [`RegistersSeo`], and
//! [`SeoServiceProvider`].
//!
//! The provider registers [`SeoConfig`] defaults with every optional route and
//! middleware disabled. Applications opt in through
//! [`OptionalServicesConfig`](crate::config::OptionalServicesConfig).

use std::sync::Arc;

use laravel::config::{Config, Env};
use laravel::container::{Container, Inject, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::head::{Head, Meta};
#[cfg(any(
    feature = "sitemap",
    feature = "ard",
    feature = "agent-skills",
    feature = "webmcp",
    feature = "indexnow"
))]
use laravel::http::StatusCode;
use laravel::http::{Next, Request, Response};
use url::Url;

use crate::config::SeoConfig;
use crate::document::SeoContext;
use crate::meta::join_directives;
use crate::render::{apply_open_graph, apply_twitter};
use crate::robots::RobotsRule;

#[cfg(feature = "agent-skills")]
use crate::agent_skills::{AgentSkill, AgentSkillsIndex};
#[cfg(feature = "ard")]
use crate::ard::ArdCatalog;
#[cfg(feature = "ard")]
use crate::ard::ArdEntry;
#[cfg(feature = "llms")]
use crate::llms::{LlmsSection, LlmsTxt};
#[cfg(feature = "sitemap")]
use crate::sitemap::{SitemapBuilder, SitemapSource, SitemapUrl};
#[cfg(feature = "webmcp")]
use crate::webmcp::{WebMcpRegistry, WebMcpTool};

type ConfigMutator = Arc<dyn Fn(&mut SeoConfig) + Send + Sync>;

/// A collection of registrations contributed by providers, packages, and the
/// application before requests are served.
#[derive(Clone, Default)]
pub struct SeoRegistry {
    config_mutators: Vec<ConfigMutator>,
    robots_rules: Vec<(String, RobotsRule)>,
    robots_sitemaps: Vec<String>,
    robots_agentmaps: Vec<String>,
    robots_host: Option<String>,
    robots_comments: Vec<String>,
    robots_expect_sitemaps: Option<bool>,
    #[cfg(feature = "sitemap")]
    sitemap_sources: Vec<Arc<dyn SitemapSource>>,
    #[cfg(feature = "sitemap")]
    sitemap_urls: Vec<SitemapUrl>,
    #[cfg(feature = "ard")]
    ard_entries: Vec<ArdEntry>,
    #[cfg(feature = "agent-skills")]
    agent_skills: Vec<AgentSkill>,
    #[cfg(feature = "webmcp")]
    webmcp_tools: Vec<WebMcpTool>,
    #[cfg(feature = "llms")]
    llms_sections: Vec<LlmsSection>,
    #[cfg(feature = "llms")]
    llms_title: Option<String>,
    #[cfg(feature = "llms")]
    llms_summary: Option<String>,
    #[cfg(feature = "llms")]
    llms_details: Option<String>,
}

impl std::fmt::Debug for SeoRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeoRegistry")
            .field("config_mutators", &self.config_mutators.len())
            .field("robots_rules", &self.robots_rules.len())
            .field("robots_sitemaps", &self.robots_sitemaps.len())
            .finish_non_exhaustive()
    }
}

impl SeoRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a mutation applied to a cloned [`SeoConfig`] for each
    /// request or command.
    ///
    /// # Timing
    ///
    /// `laravel-rust` runs `.with_config(...)` before `ServiceProvider::register`
    /// and `.with_services(...)` after it. Route toggles in
    /// [`OptionalServicesConfig`](crate::config::OptionalServicesConfig) and
    /// initial `laravel::head` defaults are read during `register()`.
    ///
    /// Use `.with_config(|config, _| config.section_mut::<SeoConfig>()...)`
    /// or register [`SeoServiceProvider::new`] / [`SeoServiceProvider::configured`]
    /// to control route activation and initial head defaults. Use
    /// `services.seo().configure(...)` to customize request-time
    /// [`effective_config`](Self::effective_config) values such as base URL
    /// overrides, default robots, or ARD/LLMS defaults after registration.
    pub fn configure(
        &mut self,
        configure: impl Fn(&mut SeoConfig) + Send + Sync + 'static,
    ) -> &mut Self {
        self.config_mutators.push(Arc::new(configure));
        self
    }

    /// Adds or merges a robots rule for a user agent.
    pub fn robots_rule(&mut self, user_agent: impl Into<String>, rule: RobotsRule) -> &mut Self {
        self.robots_rules.push((user_agent.into(), rule));
        self
    }

    /// Allows a path for a user agent.
    pub fn allow(&mut self, user_agent: impl Into<String>, path: impl Into<String>) -> &mut Self {
        self.robots_rule(user_agent, RobotsRule::new().allow(path))
    }

    /// Disallows a path for a user agent.
    pub fn disallow(
        &mut self,
        user_agent: impl Into<String>,
        path: impl Into<String>,
    ) -> &mut Self {
        self.robots_rule(user_agent, RobotsRule::new().disallow(path))
    }

    /// Registers a `Sitemap:` URL.
    pub fn sitemap(&mut self, url: impl Into<String>) -> &mut Self {
        self.robots_sitemaps.push(url.into());
        self
    }

    /// Registers an `Agentmap:` URL.
    pub fn agentmap(&mut self, url: impl Into<String>) -> &mut Self {
        self.robots_agentmaps.push(url.into());
        self
    }

    /// Sets the `Host:` directive.
    pub fn host(&mut self, host: impl Into<String>) -> &mut Self {
        self.robots_host = Some(host.into());
        self
    }

    /// Appends a robots.txt comment.
    pub fn comment(&mut self, comment: impl Into<String>) -> &mut Self {
        self.robots_comments.push(comment.into());
        self
    }

    /// Marks whether sitemaps are expected for robots advisories.
    pub fn expect_sitemaps(&mut self, expected: bool) -> &mut Self {
        self.robots_expect_sitemaps = Some(expected);
        self
    }

    /// Applies all registered config mutations and robots patches to a clone of
    /// `base`.
    pub fn effective_config(&self, base: &SeoConfig) -> SeoConfig {
        let mut config = base.clone();
        for mutate in &self.config_mutators {
            mutate(&mut config);
        }

        let mut robots = std::mem::take(&mut config.robots);
        for (user_agent, rule) in &self.robots_rules {
            robots = robots.agent(user_agent.clone(), rule.clone());
        }
        for url in &self.robots_sitemaps {
            robots.add_sitemap(url.clone());
        }
        for url in &self.robots_agentmaps {
            robots.add_agentmap(url.clone());
        }
        if let Some(host) = &self.robots_host {
            robots = robots.host(host.clone());
        }
        for comment in &self.robots_comments {
            robots = robots.comment(comment.clone());
        }
        if let Some(expected) = self.robots_expect_sitemaps {
            robots = robots.expect_sitemaps(expected);
        }
        config.robots = robots;
        config
    }

    /// Registers a sitemap URL source.
    #[cfg(feature = "sitemap")]
    pub fn sitemap_source<S: SitemapSource + 'static>(&mut self, source: S) -> &mut Self {
        self.sitemap_sources.push(Arc::new(source));
        self
    }

    /// Registers a single sitemap URL.
    #[cfg(feature = "sitemap")]
    pub fn sitemap_url(&mut self, url: SitemapUrl) -> &mut Self {
        self.sitemap_urls.push(url);
        self
    }

    /// Builds a [`SitemapBuilder`] from all registered sitemap sources.
    #[cfg(feature = "sitemap")]
    pub fn sitemap_builder(&self, base_url: &str) -> SitemapBuilder {
        let mut builder = SitemapBuilder::new();
        for url in &self.sitemap_urls {
            builder.push(url.clone());
        }
        for source in &self.sitemap_sources {
            builder = builder.add_source(source.as_ref(), base_url);
        }
        builder
    }

    /// Registers an ARD entry.
    #[cfg(feature = "ard")]
    pub fn ard_entry(&mut self, entry: ArdEntry) -> &mut Self {
        self.ard_entries.push(entry);
        self
    }

    /// Validates and registers an ARD entry from its parts.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Validation`] when the URN, URL, or required
    /// fields are invalid.
    #[cfg(feature = "ard")]
    pub fn try_ard_entry(
        &mut self,
        identifier: impl Into<String>,
        display_name: impl Into<String>,
        entry_type: impl Into<String>,
        url: impl Into<String>,
    ) -> crate::error::Result<&mut Self> {
        let entry = ArdEntry::try_new(identifier, display_name, entry_type, url)?;
        self.ard_entries.push(entry);
        Ok(self)
    }

    /// Validates and registers an ARD entry, logging a warning and continuing
    /// when the input is invalid.
    #[cfg(feature = "ard")]
    pub fn ard_entry_or_warn(
        &mut self,
        identifier: impl Into<String>,
        display_name: impl Into<String>,
        entry_type: impl Into<String>,
        url: impl Into<String>,
    ) -> &mut Self {
        match ArdEntry::try_new(identifier, display_name, entry_type, url) {
            Ok(entry) => {
                self.ard_entries.push(entry);
            }
            Err(error) => tracing::warn!(%error, "invalid ARD entry ignored"),
        }
        self
    }

    /// Registers an agent skill.
    #[cfg(feature = "agent-skills")]
    pub fn agent_skill(&mut self, skill: AgentSkill) -> &mut Self {
        self.agent_skills.push(skill);
        self
    }

    /// Validates and registers an agent skill from its parts.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Validation`] for an invalid slug or missing
    /// title or description.
    #[cfg(feature = "agent-skills")]
    pub fn try_agent_skill(
        &mut self,
        name: impl AsRef<str>,
        title: impl Into<String>,
        description: impl Into<String>,
        body: impl Into<String>,
    ) -> crate::error::Result<&mut Self> {
        let skill = AgentSkill::new(name, title, description)?.body(body);
        self.agent_skills.push(skill);
        Ok(self)
    }

    /// Validates and registers an agent skill, logging a warning and continuing
    /// when the input is invalid.
    #[cfg(feature = "agent-skills")]
    pub fn agent_skill_or_warn(
        &mut self,
        name: impl AsRef<str>,
        title: impl Into<String>,
        description: impl Into<String>,
        body: impl Into<String>,
    ) -> &mut Self {
        match AgentSkill::new(name, title, description) {
            Ok(skill) => {
                self.agent_skills.push(skill.body(body));
            }
            Err(error) => tracing::warn!(%error, "invalid agent skill ignored"),
        }
        self
    }

    /// Builds the merged agent skills index.
    #[cfg(feature = "agent-skills")]
    pub fn agent_skills_index(&self) -> AgentSkillsIndex {
        let mut index = AgentSkillsIndex::new();
        for skill in &self.agent_skills {
            index.add(skill.clone());
        }
        index
    }

    /// Registers a WebMCP tool.
    #[cfg(feature = "webmcp")]
    pub fn webmcp_tool(&mut self, tool: WebMcpTool) -> &mut Self {
        self.webmcp_tools.push(tool);
        self
    }

    /// Validates and registers a WebMCP tool from its parts.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Validation`] for an invalid name, description,
    /// or JSON Schema object.
    #[cfg(feature = "webmcp")]
    pub fn try_webmcp_tool(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: serde_json::Value,
    ) -> crate::error::Result<&mut Self> {
        let tool = WebMcpTool::try_new(name, description, input_schema)?;
        self.webmcp_tools.push(tool);
        Ok(self)
    }

    /// Validates and registers a WebMCP tool, logging a warning and continuing
    /// when the input is invalid.
    #[cfg(feature = "webmcp")]
    pub fn webmcp_tool_or_warn(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: serde_json::Value,
    ) -> &mut Self {
        match WebMcpTool::try_new(name, description, input_schema) {
            Ok(tool) => {
                self.webmcp_tools.push(tool);
            }
            Err(error) => tracing::warn!(%error, "invalid WebMCP tool ignored"),
        }
        self
    }

    /// Builds the merged WebMCP registry.
    #[cfg(feature = "webmcp")]
    pub fn webmcp_registry(&self) -> WebMcpRegistry {
        let mut registry = WebMcpRegistry::new();
        for tool in &self.webmcp_tools {
            if let Err(error) = registry.register(tool.clone()) {
                tracing::warn!(%error, "invalid WebMCP tool ignored");
            }
        }
        registry
    }

    /// Registers an `llms.txt` section.
    #[cfg(feature = "llms")]
    pub fn llms_section(&mut self, section: LlmsSection) -> &mut Self {
        self.llms_sections.push(section);
        self
    }

    /// Overrides the `llms.txt` title.
    #[cfg(feature = "llms")]
    pub fn llms_title(&mut self, title: impl Into<String>) -> &mut Self {
        self.llms_title = Some(title.into());
        self
    }

    /// Overrides the `llms.txt` summary.
    #[cfg(feature = "llms")]
    pub fn llms_summary(&mut self, summary: impl Into<String>) -> &mut Self {
        self.llms_summary = Some(summary.into());
        self
    }

    /// Overrides the `llms.txt` details.
    #[cfg(feature = "llms")]
    pub fn llms_details(&mut self, details: impl Into<String>) -> &mut Self {
        self.llms_details = Some(details.into());
        self
    }

    /// Builds the effective `llms.txt` document from config and registered
    /// sections.
    #[cfg(feature = "llms")]
    pub fn llms_txt(&self, base: &SeoConfig) -> LlmsTxt {
        let mut document = base.llms.clone().unwrap_or_else(|| {
            let title = if base.site_name.trim().is_empty() {
                "LLMs".to_owned()
            } else {
                base.site_name.trim().to_owned()
            };
            LlmsTxt::new(title)
        });
        if let Some(title) = &self.llms_title {
            document.title = title.clone();
        }
        if let Some(summary) = &self.llms_summary {
            document.summary = Some(summary.clone());
        } else if document.summary.is_none() {
            document.summary = base.default_description.clone();
        }
        if let Some(details) = &self.llms_details {
            document.details = Some(details.clone());
        }
        for section in &self.llms_sections {
            document.sections.push(section.clone());
        }
        document
    }

    /// Builds the merged ARD catalog, including auto-registered agent skills
    /// and WebMCP tools when those features are enabled.
    #[cfg(feature = "ard")]
    pub fn ard_catalog(&self, base: &SeoConfig) -> ArdCatalog {
        let display_name = if base.site_name.trim().is_empty() {
            "Site".to_owned()
        } else {
            base.site_name.trim().to_owned()
        };
        let domain = base
            .base_url
            .as_deref()
            .and_then(|url| Url::parse(url.trim()).ok())
            .and_then(|url| url.host_str().map(str::to_owned))
            .unwrap_or_else(|| "localhost".to_owned());
        let mut catalog = base
            .ard_catalog
            .clone()
            .unwrap_or_else(|| ArdCatalog::new(display_name, domain));
        for entry in &self.ard_entries {
            catalog.add(entry.clone());
        }
        #[cfg(feature = "agent-skills")]
        self.agent_skills_index().register_in_ard(&mut catalog);
        #[cfg(feature = "webmcp")]
        self.webmcp_registry().register_in_ard(&mut catalog);
        catalog
    }
}

/// Extension trait giving [`Registrar`] access to the shared [`SeoRegistry`]
/// builder.
pub trait RegistersSeo {
    /// Returns the shared [`SeoRegistry`] builder, creating it on first use.
    fn seo(&mut self) -> &mut SeoRegistry;
}

impl RegistersSeo for Registrar {
    fn seo(&mut self) -> &mut SeoRegistry {
        self.builder::<SeoRegistry>()
    }
}

/// The SEO service provider.
///
/// Registers [`SeoConfig`] defaults with every optional route and middleware
/// disabled, wires `laravel::head` defaults, conditionally registers enabled
/// routes, and discovers the `seo:*` console commands.
///
/// Use `providers.add(SeoServiceProvider)` for environment-derived defaults, or
/// `providers.add(SeoServiceProvider::new(config))` to supply a prepared
/// [`SeoConfig`] before registration runs.
#[derive(Debug, Clone, Copy, Default)]
pub struct SeoServiceProvider;

impl SeoServiceProvider {
    /// Creates a service provider that registers the given [`SeoConfig`] as
    /// its defaults.
    ///
    /// Use it from `with_providers`, before `.with_config(...)` and
    /// `.with_services(...)`:
    ///
    /// ```no_run
    /// use laravel::Application;
    /// use laravel_seo::{SeoConfig, SeoServiceProvider};
    ///
    /// let seo = SeoConfig::new("Example").base_url("https://example.com");
    /// let app = Application::configure()
    ///     .with_providers(|providers| {
    ///         providers.add(SeoServiceProvider::new(seo));
    ///     })
    ///     .create();
    /// # let _ = app;
    /// ```
    #[allow(
        clippy::new_ret_no_self,
        reason = "returns a configured provider so `SeoServiceProvider` remains usable as a unit struct"
    )]
    pub fn new(config: SeoConfig) -> ConfiguredSeoServiceProvider {
        ConfiguredSeoServiceProvider { config }
    }

    /// Alias for [`new`](Self::new).
    pub fn configured(config: SeoConfig) -> ConfiguredSeoServiceProvider {
        Self::new(config)
    }
}

/// A [`SeoServiceProvider`] carrying an explicit [`SeoConfig`].
#[derive(Debug, Clone)]
pub struct ConfiguredSeoServiceProvider {
    config: SeoConfig,
}

impl ServiceProvider for SeoServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let mut seo = SeoConfig::default();
        if !config.app.name.trim().is_empty() {
            seo.site_name = config.app.name.clone();
        }
        if let Ok(url) = Url::parse(config.app.url.trim())
            && matches!(url.scheme(), "http" | "https")
        {
            seo.base_url = Some(url.origin().ascii_serialization());
        }
        let _ = env;
        config.set(seo);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<SeoConfig>().clone();
        register_seo(app, &config);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let _ = app;
        Ok(())
    }
}

impl ServiceProvider for ConfiguredSeoServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let _ = env;
        config.set(self.config.clone());
    }

    fn register(&self, app: &mut Registrar) {
        register_seo(app, &self.config);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let _ = app;
        Ok(())
    }
}

fn add_routes(
    app: &mut Registrar,
    use_web: bool,
    routes: impl FnOnce(&mut laravel::routing::Router) + 'static,
) {
    if use_web {
        app.routing().web(routes);
    } else {
        app.routing().routes(routes);
    }
}

fn register_seo(app: &mut Registrar, config: &SeoConfig) {
    apply_head_defaults(app, config);

    app.instance(config.clone());
    app.seo();

    let use_web = config.services.use_web_middleware;

    if config.services.robots_route {
        add_routes(app, use_web, |route| {
            route.get("/robots.txt", robots_txt);
        });
    }

    #[cfg(feature = "sitemap")]
    if config.services.sitemap {
        add_routes(app, use_web, |route| {
            route.get("/sitemap.xml", sitemap_xml);
            route.get("/sitemap-{name}", sitemap_chunk);
        });
    }

    #[cfg(feature = "ard")]
    if config.services.ard {
        add_routes(app, use_web, |route| {
            route.get(crate::ard::ARD_PATH, ard_json);
            route.get(crate::ard::AI_CATALOG_PATH, ai_catalog_json);
        });
    }

    #[cfg(feature = "agent-skills")]
    if config.services.agent_skills {
        add_routes(app, use_web, |route| {
            route.get(
                crate::agent_skills::AGENT_SKILLS_INDEX_PATH,
                agent_skills_index,
            );
            route.get("/.well-known/agent-skills/{*path}", agent_skill_markdown);
        });
    }

    #[cfg(feature = "webmcp")]
    if config.services.webmcp {
        add_routes(app, use_web, |route| {
            route.get(crate::webmcp::WEBMCP_PATH, webmcp_manifest);
        });
    }

    #[cfg(feature = "llms")]
    if config.services.llms {
        add_routes(app, use_web, |route| {
            route.get(crate::llms::LLMS_TXT_PATH, llms_txt);
            route.get(crate::llms::LLMS_FULL_TXT_PATH, llms_full_txt);
        });
    }

    #[cfg(feature = "indexnow")]
    if config.services.indexnow
        && let Some(indexnow) = &config.indexnow
    {
        let path = indexnow.verification_path();
        add_routes(app, use_web, move |route| {
            route.get(&path, indexnow_key);
        });
    }

    if config.services.http_headers_middleware {
        app.middleware().append(seo_http_headers);
    }

    crate::console::register_commands(app);
}

fn apply_head_defaults(app: &mut Registrar, config: &SeoConfig) {
    let mut head = Head::new();
    if let Some(template) = &config.title_template {
        head = head.title_template(format!("{}%s{}", template.before, template.after));
    }
    if let Some(title) = config
        .default_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        head = head.exact_title(title);
    }
    if let Some(description) = config
        .default_description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        head = head.description(description);
    }
    if !config.default_robots.is_empty() {
        let content = join_directives(&config.default_robots);
        if !content.is_empty() {
            head = head.meta_tag(Meta::name("robots", content));
        }
    }
    for tag in config.verifications.meta_tags() {
        head = head.meta_tag(Meta::name(tag.name, tag.content));
    }
    if !config.site_name.trim().is_empty() {
        head = head.og_site_name(config.site_name.trim());
    }
    head = apply_open_graph(head, &config.default_og);
    head = apply_twitter(head, &config.default_twitter);
    for hreflang in &config.default_hreflangs {
        head = head.alternate(hreflang.locale.as_str(), hreflang.href.as_str());
    }
    app.head().defaults(head);

    let mut errors = Head::new();
    let error_robots = join_directives(&config.error_pages.not_found.robots);
    if !error_robots.is_empty() {
        errors = errors.meta_tag(Meta::name("robots", error_robots));
    }
    app.head().errors(errors);

    if let Some(error) = error_page_head(&config.error_pages.not_found) {
        app.head().error(404, error);
    }
    if let Some(error) = error_page_head(&config.error_pages.server_error) {
        app.head().error(500, error);
    }
}

fn error_page_head(page: &crate::config::ErrorPageConfig) -> Option<Head> {
    let title = page
        .title
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let description = page
        .description
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if title.is_none() && description.is_none() {
        return None;
    }
    let mut head = Head::new();
    if let Some(title) = title {
        head = head.exact_title(title);
    }
    if let Some(description) = description {
        head = head.description(description);
    }
    Some(head)
}

fn text_response(body: impl Into<String>, content_type: &'static str) -> Response {
    Response::new(body.into()).with_header("content-type", content_type)
}

#[cfg(any(
    feature = "sitemap",
    feature = "ard",
    feature = "agent-skills",
    feature = "webmcp"
))]
fn json_error(error: impl std::fmt::Display) -> Response {
    Response::new(format!("SEO error: {error}")).with_status(StatusCode::INTERNAL_SERVER_ERROR)
}

/// `GET /robots.txt`.
pub async fn robots_txt(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    let effective = registry.effective_config(&config);
    text_response(effective.robots.render(), "text/plain; charset=utf-8")
}

/// `GET /sitemap.xml`.
#[cfg(feature = "sitemap")]
pub async fn sitemap_xml(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    let effective = registry.effective_config(&config);
    let base = effective.base_url.clone().unwrap_or_default();
    let builder = registry.sitemap_builder(&base);
    let base_index = if base.trim().is_empty() {
        "http://localhost/sitemap.xml".to_owned()
    } else {
        format!("{}/sitemap.xml", base.trim().trim_end_matches('/'))
    };
    match builder.render_chunks(&base_index, "sitemap-{n}.xml") {
        Ok(rendered) => {
            if let Some(index) = rendered.index {
                return text_response(index, "application/xml; charset=utf-8");
            }
            let xml = rendered
                .files
                .into_iter()
                .next()
                .map(|(_, xml)| xml)
                .unwrap_or_default();
            text_response(xml, "application/xml; charset=utf-8")
        }
        Err(error) => json_error(error),
    }
}

/// `GET /sitemap-{n}.xml` (served through the `sitemap-{name}` route pattern).
#[cfg(feature = "sitemap")]
pub async fn sitemap_chunk(
    laravel::routing::Params(name): laravel::routing::Params<String>,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
) -> Response {
    let Some(number) = name
        .trim()
        .strip_suffix(".xml")
        .and_then(|value| value.parse::<usize>().ok())
    else {
        return Response::new("Not Found").with_status(StatusCode::NOT_FOUND);
    };
    let wanted = format!("sitemap-{number}.xml");
    let effective = registry.effective_config(&config);
    let base = effective.base_url.clone().unwrap_or_default();
    let base_index = if base.trim().is_empty() {
        "http://localhost/sitemap.xml".to_owned()
    } else {
        format!("{}/sitemap.xml", base.trim().trim_end_matches('/'))
    };
    match registry
        .sitemap_builder(&base)
        .render_chunks(&base_index, "sitemap-{n}.xml")
    {
        Ok(rendered) => match rendered
            .files
            .into_iter()
            .find(|(filename, _)| filename == &wanted)
        {
            Some((_, xml)) => text_response(xml, "application/xml; charset=utf-8"),
            None => Response::new("Not Found").with_status(StatusCode::NOT_FOUND),
        },
        Err(error) => json_error(error),
    }
}

#[cfg(feature = "ard")]
fn ard_response(config: &SeoConfig, registry: &SeoRegistry) -> Response {
    let effective = registry.effective_config(config);
    let catalog = registry.ard_catalog(&effective);
    match catalog.to_http_response() {
        Ok(response) => response,
        Err(error) => json_error(error),
    }
}

/// `GET /.well-known/ard.json`.
#[cfg(feature = "ard")]
pub async fn ard_json(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    ard_response(&config, &registry)
}

/// `GET /.well-known/ai-catalog.json`.
#[cfg(feature = "ard")]
pub async fn ai_catalog_json(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    ard_response(&config, &registry)
}

/// `GET /.well-known/agent-skills/index.json`.
#[cfg(feature = "agent-skills")]
pub async fn agent_skills_index(registry: Inject<SeoRegistry>) -> Response {
    match registry.agent_skills_index().to_http_response() {
        Ok(response) => response,
        Err(error) => json_error(error),
    }
}

/// `GET /.well-known/agent-skills/{name}/SKILL.md`.
#[cfg(feature = "agent-skills")]
pub async fn agent_skill_markdown(
    laravel::routing::Params(path): laravel::routing::Params<String>,
    registry: Inject<SeoRegistry>,
) -> Response {
    let trimmed = path.trim().trim_start_matches('/');
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() != 2 || parts[1] != "SKILL.md" || parts[0].trim().is_empty() {
        return Response::new("Not Found").with_status(StatusCode::NOT_FOUND);
    }
    match registry.agent_skills_index().markdown(parts[0]) {
        Some(markdown) => text_response(markdown, "text/markdown; charset=utf-8"),
        None => Response::new("Not Found").with_status(StatusCode::NOT_FOUND),
    }
}

/// `GET /.well-known/webmcp.json`.
#[cfg(feature = "webmcp")]
pub async fn webmcp_manifest(registry: Inject<SeoRegistry>) -> Response {
    match registry.webmcp_registry().to_http_response() {
        Ok(response) => response,
        Err(error) => json_error(error),
    }
}

/// `GET /llms.txt`.
#[cfg(feature = "llms")]
pub async fn llms_txt(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    let effective = registry.effective_config(&config);
    registry.llms_txt(&effective).llms_txt_response()
}

/// `GET /llms-full.txt`.
#[cfg(feature = "llms")]
pub async fn llms_full_txt(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    let effective = registry.effective_config(&config);
    registry.llms_txt(&effective).llms_full_txt_response()
}

/// `GET /{key}.txt` for IndexNow verification.
#[cfg(feature = "indexnow")]
pub async fn indexnow_key(config: Inject<SeoConfig>, registry: Inject<SeoRegistry>) -> Response {
    let effective = registry.effective_config(&config);
    match &effective.indexnow {
        Some(indexnow) => indexnow.verification_response(),
        None => Response::new("Not Found").with_status(StatusCode::NOT_FOUND),
    }
}

/// Optional middleware that adds SEO response headers (`X-Robots-Tag`,
/// canonical `Link`, and ARD `Link`) to successful responses.
#[laravel::http::middleware]
pub async fn seo_http_headers(
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    request: Request,
    next: Next,
) -> Response {
    let target = request
        .uri()
        .path_and_query()
        .map(|value| value.as_str().to_owned())
        .unwrap_or_else(|| "/".to_owned());
    let response = next.run(request).await;
    if !response.status().is_success() {
        return response;
    }

    let effective = registry.effective_config(&config);
    let mut response = response;

    if !response.headers().contains_key("x-robots-tag") && !effective.default_robots.is_empty() {
        let content = join_directives(&effective.default_robots);
        if !content.is_empty() {
            response = response.with_header("x-robots-tag", content);
        }
    }

    if !response.headers().contains_key("link")
        && let Some(base_url) = effective
            .base_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    {
        let mut links: Vec<String> = Vec::new();
        if let Ok(canonical) = effective.canonical.normalize(&target, Some(base_url)) {
            links.push(format!("<{canonical}>; rel=\"canonical\""));
        }
        if effective.services.ard {
            links.push(format!("<{}>; rel=\"ard\"", ard_url(base_url)));
        }
        if !links.is_empty() {
            response = response.with_header("link", links.join(", "));
        }
    }

    response
}

fn ard_url(base_url: &str) -> String {
    #[cfg(feature = "ard")]
    {
        crate::ard::ArdCatalog::catalog_url(base_url)
    }
    #[cfg(not(feature = "ard"))]
    {
        format!(
            "{}/.well-known/ard.json",
            base_url.trim().trim_end_matches('/')
        )
    }
}

/// Helper used by tests and commands to build a document context.
pub fn document_context(config: &SeoConfig, path: &str) -> SeoContext {
    let base = config.base_url.clone();
    let current = base
        .as_deref()
        .map(|base| format!("{}{}", base.trim().trim_end_matches('/'), path));
    SeoContext {
        base_url: base,
        current_url: current,
        locale: None,
        request_path: Some(path.to_owned()),
    }
}
