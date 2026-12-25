//! Layer 2 page metadata, the `Seoable` trait, and `SeoDocument`: the merge,
//! deduplication, and normalization engine.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::config::{SeoConfig, TitleTemplate, resolve_url};
use crate::diagnostics::{SeoAudit, audit_document};
use crate::meta::{
    BotDirectives, DublinCore, FeedLink, GeoMeta, Hreflang, IconLink, LinkTag, MetaAttribute,
    MetaTag, PaginationLinks, ReferrerPolicy, ResourceHint, RobotsDirective, ThemeColor,
    join_directives,
};
use crate::open_graph::{OgMedia, OpenGraph};
use crate::schema::{JsonLdMode, Node, SchemaGraph};
use crate::twitter::TwitterCard;
#[cfg(feature = "webmcp")]
use crate::webmcp::WebMcpTool;

/// Request context passed to [`Seoable::seo`] and used to resolve relative URLs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SeoContext {
    /// Base origin; overrides `SeoConfig::base_url` when set.
    pub base_url: Option<String>,
    /// The current page's URL.
    pub current_url: Option<String>,
    /// The current locale, such as `en_US`.
    pub locale: Option<String>,
    /// The current request path.
    pub request_path: Option<String>,
}

impl SeoContext {
    /// Creates a context for the current URL.
    pub fn new(current_url: impl Into<String>) -> Self {
        Self {
            current_url: Some(current_url.into()),
            ..Self::default()
        }
    }

    /// Sets the base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Sets the current URL.
    pub fn current_url(mut self, current_url: impl Into<String>) -> Self {
        self.current_url = Some(current_url.into());
        self
    }

    /// Sets the locale.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Sets the request path.
    pub fn request_path(mut self, request_path: impl Into<String>) -> Self {
        self.request_path = Some(request_path.into());
        self
    }
}

/// Page, route, or model metadata (Layer 2). Every builder method returns `self`
/// so layers can be chained and merged into a [`SeoDocument`].
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SeoPage {
    /// Title rendered through the title template.
    pub title: Option<String>,
    /// Title rendered exactly as written, without the template.
    pub exact_title: Option<String>,
    /// Title template override for this layer.
    pub title_template: Option<TitleTemplate>,
    /// Meta description.
    pub description: Option<String>,
    /// Keyword list; rendered as one comma-separated `keywords` tag.
    pub keywords: Vec<String>,
    /// Author list; rendered as one comma-separated `author` tag.
    pub authors: Vec<String>,
    /// Publisher name.
    pub publisher: Option<String>,
    /// Canonical URL, absolute or relative to the base URL.
    pub canonical: Option<String>,
    /// Robots directives.
    pub robots: Vec<RobotsDirective>,
    /// Per-crawler robots directives.
    pub bot_directives: Vec<BotDirectives>,
    /// Alternate language links.
    pub hreflangs: Vec<Hreflang>,
    /// Previous/next pagination links.
    pub pagination: PaginationLinks,
    /// Open Graph metadata.
    pub open_graph: OpenGraph,
    /// Twitter/X Card metadata.
    pub twitter: Option<TwitterCard>,
    /// Geographic metadata.
    pub geo: GeoMeta,
    /// Dublin Core metadata.
    pub dublin_core: DublinCore,
    /// Resource hints.
    pub hints: Vec<ResourceHint>,
    /// Feed autodiscovery links.
    pub feeds: Vec<FeedLink>,
    /// Icon and manifest links.
    pub icons: Vec<IconLink>,
    /// Theme colors.
    pub theme_colors: Vec<ThemeColor>,
    /// Referrer policy.
    pub referrer: Option<ReferrerPolicy>,
    /// Custom `<meta>` tags.
    pub custom_meta: Vec<MetaTag>,
    /// Custom `<link>` tags.
    pub custom_links: Vec<LinkTag>,
    /// JSON-LD schema graph nodes for this layer.
    pub schema: SchemaGraph,
    /// WebMCP tools declared by this layer.
    #[cfg(feature = "webmcp")]
    pub webmcp_tools: Vec<WebMcpTool>,
}

impl SeoPage {
    /// Creates an empty page layer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the exact title.
    pub fn exact_title(mut self, title: impl Into<String>) -> Self {
        self.exact_title = Some(title.into());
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
    /// Returns [`crate::Error::InvalidTitleTemplate`] for a malformed template.
    pub fn try_title_template(mut self, template: impl Into<String>) -> crate::Result<Self> {
        self.title_template = Some(TitleTemplate::parse(template)?);
        Ok(self)
    }

    /// Sets the meta description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends keywords.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Appends one keyword.
    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keywords.push(keyword.into());
        self
    }

    /// Appends authors.
    pub fn authors(mut self, authors: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.authors.extend(authors.into_iter().map(Into::into));
        self
    }

    /// Appends one author.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.authors.push(author.into());
        self
    }

    /// Sets the publisher.
    pub fn publisher(mut self, publisher: impl Into<String>) -> Self {
        self.publisher = Some(publisher.into());
        self
    }

    /// Sets the canonical URL.
    pub fn canonical(mut self, canonical: impl Into<String>) -> Self {
        self.canonical = Some(canonical.into());
        self
    }

    /// Replaces the robots directives.
    pub fn robots(mut self, robots: impl IntoIterator<Item = RobotsDirective>) -> Self {
        self.robots = robots.into_iter().collect();
        self
    }

    /// Appends one robots directive.
    pub fn robot(mut self, robot: RobotsDirective) -> Self {
        self.robots.push(robot);
        self
    }

    /// Replaces the per-crawler directives.
    pub fn bot_directives(mut self, bots: impl IntoIterator<Item = BotDirectives>) -> Self {
        self.bot_directives = bots.into_iter().collect();
        self
    }

    /// Appends per-crawler directives.
    pub fn bot_directive(mut self, bot: BotDirectives) -> Self {
        self.bot_directives.push(bot);
        self
    }

    /// Replaces the hreflang links.
    pub fn hreflangs(mut self, hreflangs: impl IntoIterator<Item = Hreflang>) -> Self {
        self.hreflangs = hreflangs.into_iter().collect();
        self
    }

    /// Appends an hreflang link.
    pub fn hreflang(mut self, hreflang: Hreflang) -> Self {
        self.hreflangs.push(hreflang);
        self
    }

    /// Sets the pagination links.
    pub fn pagination(mut self, pagination: PaginationLinks) -> Self {
        self.pagination = pagination;
        self
    }

    /// Sets the previous page link.
    pub fn prev(mut self, href: impl Into<String>) -> Self {
        self.pagination.prev = Some(href.into());
        self
    }

    /// Sets the next page link.
    pub fn next(mut self, href: impl Into<String>) -> Self {
        self.pagination.next = Some(href.into());
        self
    }

    /// Sets the Open Graph metadata.
    pub fn open_graph(mut self, open_graph: OpenGraph) -> Self {
        self.open_graph = open_graph;
        self
    }

    /// Sets the Twitter/X Card metadata.
    pub fn twitter(mut self, twitter: TwitterCard) -> Self {
        self.twitter = Some(twitter);
        self
    }

    /// Sets the geographic metadata.
    pub fn geo(mut self, geo: GeoMeta) -> Self {
        self.geo = geo;
        self
    }

    /// Sets the Dublin Core metadata.
    pub fn dublin_core(mut self, dublin_core: DublinCore) -> Self {
        self.dublin_core = dublin_core;
        self
    }

    /// Replaces the resource hints.
    pub fn hints(mut self, hints: impl IntoIterator<Item = ResourceHint>) -> Self {
        self.hints = hints.into_iter().collect();
        self
    }

    /// Appends a resource hint.
    pub fn hint(mut self, hint: ResourceHint) -> Self {
        self.hints.push(hint);
        self
    }

    /// Replaces the feed links.
    pub fn feeds(mut self, feeds: impl IntoIterator<Item = FeedLink>) -> Self {
        self.feeds = feeds.into_iter().collect();
        self
    }

    /// Appends a feed link.
    pub fn feed(mut self, feed: FeedLink) -> Self {
        self.feeds.push(feed);
        self
    }

    /// Replaces the icon links.
    pub fn icons(mut self, icons: impl IntoIterator<Item = IconLink>) -> Self {
        self.icons = icons.into_iter().collect();
        self
    }

    /// Appends an icon link.
    pub fn icon(mut self, icon: IconLink) -> Self {
        self.icons.push(icon);
        self
    }

    /// Replaces the theme colors.
    pub fn theme_colors(mut self, colors: impl IntoIterator<Item = ThemeColor>) -> Self {
        self.theme_colors = colors.into_iter().collect();
        self
    }

    /// Appends a theme color.
    pub fn theme_color(mut self, color: ThemeColor) -> Self {
        self.theme_colors.push(color);
        self
    }

    /// Sets the referrer policy.
    pub fn referrer(mut self, policy: ReferrerPolicy) -> Self {
        self.referrer = Some(policy);
        self
    }

    /// Appends a custom `<meta>` tag.
    pub fn meta(mut self, meta: MetaTag) -> Self {
        self.custom_meta.push(meta);
        self
    }

    /// Appends a custom `<link>` tag.
    pub fn link(mut self, link: LinkTag) -> Self {
        self.custom_links.push(link);
        self
    }

    /// Appends a JSON-LD schema node.
    pub fn schema(mut self, node: impl Into<Node>) -> Self {
        self.schema.push(node);
        self
    }

    /// Extends the page's JSON-LD schema graph.
    pub fn graph(mut self, graph: SchemaGraph) -> Self {
        self.schema.extend(graph);
        self
    }

    /// Appends a WebMCP tool declaration.
    #[cfg(feature = "webmcp")]
    pub fn webmcp(mut self, tool: WebMcpTool) -> Self {
        self.webmcp_tools.push(tool);
        self
    }

    /// Appends every WebMCP tool from a registry.
    #[cfg(feature = "webmcp")]
    pub fn webmcp_registry(mut self, registry: &crate::webmcp::WebMcpRegistry) -> Self {
        self.webmcp_tools.extend(registry.tools().iter().cloned());
        self
    }
}

/// A model, controller output, or other value that describes its own SEO layer.
pub trait Seoable {
    /// Returns the page metadata for the given request context.
    fn seo(&self, ctx: &SeoContext) -> SeoPage;
}

impl Seoable for SeoPage {
    fn seo(&self, _ctx: &SeoContext) -> SeoPage {
        self.clone()
    }
}

/// A finalized SEO document: single values, deduplicated tags, and resolved URLs.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeoDocument {
    /// Final title.
    pub title: Option<String>,
    /// Final meta description.
    pub description: Option<String>,
    /// Final normalized canonical URL.
    pub canonical: Option<String>,
    /// Final robots directives.
    pub robots: Vec<RobotsDirective>,
    /// Deduplicated general `<meta>` tags, deterministically ordered.
    pub meta: Vec<MetaTag>,
    /// Deduplicated `<link>` tags, deterministically ordered.
    pub links: Vec<LinkTag>,
    /// Final hreflang links.
    pub hreflangs: Vec<Hreflang>,
    /// Final pagination links.
    pub pagination: PaginationLinks,
    /// Final Open Graph metadata.
    pub open_graph: OpenGraph,
    /// Final Twitter/X Card metadata.
    pub twitter: TwitterCard,
    /// Final geographic metadata.
    pub geo: GeoMeta,
    /// Final Dublin Core metadata.
    pub dublin_core: DublinCore,
    /// Final resource hints.
    pub hints: Vec<ResourceHint>,
    /// Final feed links.
    pub feeds: Vec<FeedLink>,
    /// Final icon links.
    pub icons: Vec<IconLink>,
    /// Final theme colors.
    pub theme_colors: Vec<ThemeColor>,
    /// Final referrer policy.
    pub referrer: Option<ReferrerPolicy>,
    /// Effective base URL used for resolving relative URLs.
    pub base_url: Option<String>,
    /// Effective locale.
    pub locale: Option<String>,
    /// Effective current URL before canonical normalization.
    pub current_url: Option<String>,
    /// Finalized, `@id`-deduplicated, and pruned JSON-LD schema graph.
    pub schema: SchemaGraph,
    /// JSON-LD script layout.
    pub json_ld_mode: JsonLdMode,
    /// Final WebMCP tool declarations, deduplicated by tool name.
    #[cfg(feature = "webmcp")]
    pub webmcp: Option<Vec<WebMcpTool>>,
}

impl SeoDocument {
    /// Starts building a document from Layer 1 config and request context.
    pub fn build(config: &SeoConfig, ctx: &SeoContext) -> SeoDocumentBuilder {
        let base_url = clean_opt(&ctx.base_url).or_else(|| clean_opt(&config.base_url));
        SeoDocumentBuilder {
            config: config.clone(),
            ctx: ctx.clone(),
            base_url,
            layers: Vec::new(),
        }
    }

    /// Runs diagnostics against the finalized document.
    pub fn audit(&self) -> SeoAudit {
        audit_document(self)
    }

    /// The finalized JSON-LD value for the configured layout.
    pub fn json_ld(&self) -> Option<serde_json::Value> {
        self.schema.to_json_value(self.json_ld_mode)
    }

    /// The rendered `<script type="application/ld+json">` blocks.
    pub fn json_ld_scripts(&self) -> Vec<String> {
        self.schema.render_scripts(self.json_ld_mode)
    }

    /// The `content` value for `<meta name="robots">`, when directives are set.
    pub fn robots_content(&self) -> Option<String> {
        if self.robots.is_empty() {
            None
        } else {
            Some(join_directives(&self.robots))
        }
    }
}

/// Builder returned by [`SeoDocument::build`].
#[derive(Debug, Clone)]
pub struct SeoDocumentBuilder {
    config: SeoConfig,
    ctx: SeoContext,
    base_url: Option<String>,
    layers: Vec<SeoPage>,
}

impl SeoDocumentBuilder {
    /// Merges a page layer. Later layers take precedence.
    pub fn merge(mut self, page: SeoPage) -> Self {
        self.layers.push(page);
        self
    }

    /// Calls [`Seoable::seo`] on a model and merges the result as a higher layer.
    pub fn merge_model<M: Seoable + ?Sized>(self, model: &M) -> Self {
        let page = model.seo(&self.ctx);
        self.merge(page)
    }

    /// Resolves, deduplicates, and normalizes every layer into a [`SeoDocument`].
    pub fn finalize(self) -> SeoDocument {
        let config = &self.config;
        let ctx = &self.ctx;
        let base = self.base_url.as_deref();

        let mut title_choice: Option<TitleChoice> = None;
        let mut page_template = config.title_template.clone();
        let mut description: Option<String> = None;
        let mut canonical_raw: Option<String> = None;
        let mut robots = dedupe_directives(&config.default_robots);
        let mut pagination = PaginationLinks::default();
        let mut hreflang_map: IndexMap<String, Hreflang> = IndexMap::new();
        let mut keywords: Vec<String> = Vec::new();
        let mut authors: Vec<String> = Vec::new();
        let mut publisher: Option<String> = None;
        let mut geo = GeoMeta::default();
        let mut dublin_core = DublinCore::default();
        let mut referrer: Option<ReferrerPolicy> = None;
        let mut theme_colors: Vec<ThemeColor> = Vec::new();
        let mut bot_map: IndexMap<String, BotDirectives> = IndexMap::new();
        let mut custom_metas: Vec<MetaTag> = Vec::new();
        let mut custom_links: Vec<LinkTag> = Vec::new();
        let mut open_graph = config.default_og.clone();
        let mut twitter = config.default_twitter.clone();
        let mut hints: Vec<ResourceHint> = Vec::new();
        let mut feeds: Vec<FeedLink> = Vec::new();
        let mut icons: Vec<IconLink> = Vec::new();
        let mut schema = config.schema_graph.clone();
        #[cfg(feature = "webmcp")]
        let mut webmcp_tools: Vec<WebMcpTool> = Vec::new();
        if let Some(organization) = &config.organization {
            schema.push(organization.clone());
        }
        if let Some(website) = &config.website {
            schema.push(website.clone());
        }

        for hreflang in &config.default_hreflangs {
            insert_hreflang(&mut hreflang_map, hreflang);
        }

        for layer in &self.layers {
            if let Some(title) = clean_opt(&layer.exact_title) {
                title_choice = Some(TitleChoice::Exact(title));
            } else if let Some(title) = clean_opt(&layer.title) {
                title_choice = Some(TitleChoice::Page(title));
            }
            if let Some(template) = &layer.title_template {
                page_template = Some(template.clone());
            }
            if let Some(value) = clean_opt(&layer.description) {
                description = Some(value);
            }
            if let Some(value) = clean_opt(&layer.canonical) {
                canonical_raw = Some(value);
            }
            if !layer.robots.is_empty() {
                robots = dedupe_directives(&layer.robots);
            }
            for bot in &layer.bot_directives {
                let name = bot.bot.trim();
                if name.is_empty() {
                    continue;
                }
                bot_map.insert(
                    name.to_ascii_lowercase(),
                    BotDirectives {
                        bot: name.to_owned(),
                        directives: dedupe_directives(&bot.directives),
                    },
                );
            }
            for keyword in &layer.keywords {
                keywords.push(keyword.clone());
            }
            for author in &layer.authors {
                authors.push(author.clone());
            }
            if let Some(value) = clean_opt(&layer.publisher) {
                publisher = Some(value);
            }
            if let Some(prev) = clean_opt(&layer.pagination.prev) {
                pagination.prev = Some(prev);
            }
            if let Some(next) = clean_opt(&layer.pagination.next) {
                pagination.next = Some(next);
            }
            for hreflang in &layer.hreflangs {
                insert_hreflang(&mut hreflang_map, hreflang);
            }
            merge_geo(&mut geo, &layer.geo);
            merge_dublin_core(&mut dublin_core, &layer.dublin_core);
            if let Some(policy) = layer.referrer {
                referrer = Some(policy);
            }
            for theme_color in &layer.theme_colors {
                if !theme_color.color.trim().is_empty() {
                    theme_colors.push(theme_color.clone());
                }
            }
            for meta in &layer.custom_meta {
                if !meta.is_blank() {
                    custom_metas.push(meta.clone());
                }
            }
            for link in &layer.custom_links {
                if !link.rel.trim().is_empty() && !link.href.trim().is_empty() {
                    custom_links.push(link.clone());
                }
            }
            merge_open_graph(&mut open_graph, &layer.open_graph);
            if let Some(card) = &layer.twitter {
                merge_twitter(&mut twitter, card);
            }
            hints.extend(layer.hints.iter().cloned());
            feeds.extend(layer.feeds.iter().cloned());
            icons.extend(layer.icons.iter().cloned());
            schema.extend(layer.schema.clone());
            #[cfg(feature = "webmcp")]
            for tool in &layer.webmcp_tools {
                if let Some(existing) = webmcp_tools
                    .iter_mut()
                    .find(|existing| existing.name == tool.name)
                {
                    *existing = tool.clone();
                } else {
                    webmcp_tools.push(tool.clone());
                }
            }
        }

        let title = resolve_title(
            title_choice.or_else(|| clean_opt(&config.default_title).map(TitleChoice::Exact)),
            page_template.as_ref(),
        );
        let description = description.or_else(|| clean_opt(&config.default_description));

        let canonical = resolve_canonical(
            canonical_raw
                .or_else(|| clean_opt(&ctx.current_url))
                .or_else(|| resolve_request_path(ctx.request_path.as_deref(), base)),
            &config.canonical,
            base,
        );

        let pagination = PaginationLinks {
            prev: pagination.prev.map(|href| resolve_or_raw(&href, base)),
            next: pagination.next.map(|href| resolve_or_raw(&href, base)),
        };

        let hreflangs: Vec<Hreflang> = hreflang_map
            .into_values()
            .map(|mut hreflang| {
                hreflang.href = resolve_or_raw(&hreflang.href, base);
                hreflang
            })
            .collect();

        let hints = dedupe_hints(hints, base);
        let feeds = dedupe_feeds(feeds, base);
        let icons = dedupe_icons(icons, base);
        let theme_colors = dedupe_theme_colors(theme_colors);

        // Open Graph and Twitter fallbacks from the resolved page values.
        if open_graph.title.is_none() {
            open_graph.title = title.clone();
        }
        if open_graph.description.is_none() {
            open_graph.description = description.clone();
        }
        if open_graph.site_name.is_none() {
            open_graph.site_name = clean_str(&config.site_name).map(str::to_owned);
        }
        if open_graph.locale.is_none() {
            open_graph.locale = clean_opt(&ctx.locale);
        }
        open_graph.url = match open_graph.url {
            Some(url) => resolve_canonical(Some(url), &config.canonical, base),
            None => canonical.clone(),
        };
        open_graph.locale_alternate = dedupe_strings(&open_graph.locale_alternate);
        open_graph.fb_admins = dedupe_exact(&open_graph.fb_admins);
        open_graph.images = finalize_media(std::mem::take(&mut open_graph.images), base);
        open_graph.videos = finalize_media(std::mem::take(&mut open_graph.videos), base);
        open_graph.audios = finalize_media(std::mem::take(&mut open_graph.audios), base);

        let twitter = finalize_twitter(twitter, &open_graph, base);

        let bots: Vec<BotDirectives> = bot_map.into_values().collect();
        let meta = build_meta_tags(MetaInputs {
            description: description.as_deref(),
            robots: &robots,
            bots: &bots,
            keywords: &dedupe_strings(&keywords),
            authors: &dedupe_strings(&authors),
            publisher: publisher.as_deref(),
            verifications: config.verifications.meta_tags(),
            theme_colors: &theme_colors,
            geo: &geo,
            dublin_core: &dublin_core,
            referrer,
            custom_metas: &custom_metas,
        });

        let links = build_links(LinkInputs {
            canonical: canonical.as_deref(),
            pagination: &pagination,
            hreflangs: &hreflangs,
            hints: &hints,
            feeds: &feeds,
            icons: &icons,
            custom_links: &custom_links,
            base,
        });

        #[cfg(feature = "ard")]
        let links = {
            let mut links = links;
            if config.services.ard
                && let Some(base_url) = base
                && !links
                    .iter()
                    .any(|link| link.rel.eq_ignore_ascii_case("ard"))
            {
                links.push(crate::ard::ArdCatalog::link_tag(base_url));
            }
            links
        };

        let locale = clean_opt(&ctx.locale).or_else(|| open_graph.locale.clone());
        let current_url = clean_opt(&ctx.current_url);
        let schema = schema.finalized();

        SeoDocument {
            title,
            description,
            canonical,
            robots,
            meta,
            links,
            hreflangs,
            pagination,
            open_graph,
            twitter,
            geo,
            dublin_core,
            theme_colors,
            hints,
            feeds,
            icons,
            referrer,
            base_url: self.base_url,
            locale,
            current_url,
            schema,
            json_ld_mode: config.json_ld_mode,
            #[cfg(feature = "webmcp")]
            webmcp: if webmcp_tools.is_empty() {
                None
            } else {
                Some(webmcp_tools)
            },
        }
    }
}

#[derive(Debug, Clone)]
enum TitleChoice {
    Page(String),
    Exact(String),
}

fn resolve_title(choice: Option<TitleChoice>, template: Option<&TitleTemplate>) -> Option<String> {
    match choice {
        Some(TitleChoice::Exact(title)) => Some(title),
        Some(TitleChoice::Page(title)) => Some(match template {
            Some(template) => template.render(&title),
            None => title,
        }),
        None => None,
    }
    .map(|title| title.trim().to_owned())
    .filter(|title| !title.is_empty())
}

fn resolve_request_path(path: Option<&str>, base: Option<&str>) -> Option<String> {
    let path = path?.trim();
    let base = base?;
    if path.is_empty() {
        return None;
    }
    resolve_url(path, Some(base)).ok()
}

fn resolve_canonical(
    raw: Option<String>,
    policy: &crate::config::CanonicalPolicy,
    base: Option<&str>,
) -> Option<String> {
    let raw = raw?;
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    match policy.normalize(raw, base) {
        Ok(url) => Some(url),
        Err(error) => {
            tracing::warn!(%error, url = raw, "canonical URL could not be normalized; keeping raw value");
            Some(raw.to_owned())
        }
    }
}

fn resolve_or_raw(input: &str, base: Option<&str>) -> String {
    let trimmed = input.trim();
    match resolve_url(trimmed, base) {
        Ok(url) => url,
        Err(error) => {
            tracing::warn!(%error, url = trimmed, "URL could not be resolved; keeping raw value");
            trimmed.to_owned()
        }
    }
}

fn clean_opt(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn dedupe_directives(directives: &[RobotsDirective]) -> Vec<RobotsDirective> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for directive in directives {
        let token = directive.directive();
        let normalized = token.trim().to_ascii_lowercase();
        if normalized.is_empty() || seen.contains(&normalized) {
            continue;
        }
        seen.push(normalized);
        out.push(directive.clone());
    }
    out
}

fn dedupe_strings(values: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        let normalized = trimmed.to_ascii_lowercase();
        if seen.contains(&normalized) {
            continue;
        }
        seen.push(normalized);
        out.push(trimmed.to_owned());
    }
    out
}

fn dedupe_exact(values: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for value in values {
        let trimmed = value.trim();
        if trimmed.is_empty() || seen.iter().any(|item| item == trimmed) {
            continue;
        }
        seen.push(trimmed.to_owned());
        out.push(trimmed.to_owned());
    }
    out
}

fn insert_hreflang(map: &mut IndexMap<String, Hreflang>, hreflang: &Hreflang) {
    let locale = hreflang.locale.trim();
    let href = hreflang.href.trim();
    if locale.is_empty() || href.is_empty() {
        return;
    }
    map.insert(
        locale.to_ascii_lowercase(),
        Hreflang {
            locale: locale.to_owned(),
            href: href.to_owned(),
        },
    );
}

fn merge_geo(target: &mut GeoMeta, source: &GeoMeta) {
    if let Some(value) = clean_opt(&source.region) {
        target.region = Some(value);
    }
    if let Some(value) = clean_opt(&source.placename) {
        target.placename = Some(value);
    }
    if let Some(value) = clean_opt(&source.position) {
        target.position = Some(value);
    }
    if let Some(value) = clean_opt(&source.icbm) {
        target.icbm = Some(value);
    }
}

fn merge_dublin_core(target: &mut DublinCore, source: &DublinCore) {
    let pairs = [
        (&source.title, &mut target.title),
        (&source.creator, &mut target.creator),
        (&source.subject, &mut target.subject),
        (&source.description, &mut target.description),
        (&source.publisher, &mut target.publisher),
        (&source.date, &mut target.date),
        (&source.language, &mut target.language),
        (&source.rights, &mut target.rights),
    ];
    for (from, to) in pairs {
        if let Some(value) = clean_opt(from) {
            *to = Some(value);
        }
    }
}

fn merge_open_graph(target: &mut OpenGraph, source: &OpenGraph) {
    if let Some(value) = clean_opt(&source.title) {
        target.title = Some(value);
    }
    if let Some(value) = clean_opt(&source.description) {
        target.description = Some(value);
    }
    if let Some(value) = clean_opt(&source.url) {
        target.url = Some(value);
    }
    if let Some(value) = clean_opt(&source.site_name) {
        target.site_name = Some(value);
    }
    if let Some(value) = clean_opt(&source.locale) {
        target.locale = Some(value);
    }
    if let Some(value) = clean_opt(&source.determiner) {
        target.determiner = Some(value);
    }
    if let Some(value) = clean_opt(&source.fb_app_id) {
        target.fb_app_id = Some(value);
    }
    target
        .locale_alternate
        .extend(source.locale_alternate.iter().cloned());
    target.fb_admins.extend(source.fb_admins.iter().cloned());
    if !source.kind.is_website() {
        target.kind = source.kind.clone();
    }
    // A higher layer's media replaces lower layers when it sets any.
    if !source.images.is_empty() {
        target.images = source.images.clone();
    }
    if !source.videos.is_empty() {
        target.videos = source.videos.clone();
    }
    if !source.audios.is_empty() {
        target.audios = source.audios.clone();
    }
}

fn merge_twitter(target: &mut TwitterCard, source: &TwitterCard) {
    target.card = source.card.clone();
    if let Some(value) = clean_opt(&source.site) {
        target.site = Some(value);
    }
    if let Some(value) = clean_opt(&source.site_id) {
        target.site_id = Some(value);
    }
    if let Some(value) = clean_opt(&source.creator) {
        target.creator = Some(value);
    }
    if let Some(value) = clean_opt(&source.creator_id) {
        target.creator_id = Some(value);
    }
    if let Some(value) = clean_opt(&source.title) {
        target.title = Some(value);
    }
    if let Some(value) = clean_opt(&source.description) {
        target.description = Some(value);
    }
    if let Some(value) = clean_opt(&source.image) {
        target.image = Some(value);
    }
    if let Some(value) = clean_opt(&source.image_alt) {
        target.image_alt = Some(value);
    }
    target.labels.extend(source.labels.iter().cloned());
}

fn finalize_twitter(
    mut twitter: TwitterCard,
    open_graph: &OpenGraph,
    base: Option<&str>,
) -> TwitterCard {
    if twitter.title.is_none() {
        twitter.title = open_graph.title.clone();
    }
    if twitter.description.is_none() {
        twitter.description = open_graph.description.clone();
    }
    if twitter.image.is_none() {
        twitter.image = open_graph.images.first().map(|image| image.url.clone());
    }
    if twitter.image_alt.is_none() {
        twitter.image_alt = open_graph
            .images
            .first()
            .and_then(|image| image.alt.clone());
    }

    twitter.site = clean_opt(&twitter.site);
    twitter.site_id = clean_opt(&twitter.site_id);
    twitter.creator = clean_opt(&twitter.creator);
    twitter.creator_id = clean_opt(&twitter.creator_id);
    twitter.title = clean_opt(&twitter.title);
    twitter.description = clean_opt(&twitter.description);
    twitter.image = twitter
        .image
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| resolve_or_raw(value, base));
    twitter.image_alt = clean_opt(&twitter.image_alt);

    let mut label_map: IndexMap<String, (String, String)> = IndexMap::new();
    for (label, data) in &twitter.labels {
        let label = label.trim();
        let data = data.trim();
        if label.is_empty() || data.is_empty() {
            continue;
        }
        label_map.insert(
            label.to_ascii_lowercase(),
            (label.to_owned(), data.to_owned()),
        );
    }
    twitter.labels = label_map.into_values().collect();
    twitter
}

fn finalize_media(items: Vec<OgMedia>, base: Option<&str>) -> Vec<OgMedia> {
    let mut out: Vec<OgMedia> = Vec::new();
    for mut item in items {
        let raw_url = item.url.trim().to_owned();
        if raw_url.is_empty() {
            continue;
        }
        item.url = resolve_or_raw(&raw_url, base);
        item.secure_url = item
            .secure_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| resolve_or_raw(value, base));
        item.mime_type = item
            .mime_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        item.alt = item
            .alt
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);

        if let Some(existing) = out.iter_mut().find(|existing| existing.url == item.url) {
            if item.richness() > existing.richness() {
                item.fill_from(existing);
                *existing = item;
            } else {
                existing.fill_from(&item);
            }
        } else {
            out.push(item);
        }
    }
    out
}

fn dedupe_hints(hints: Vec<ResourceHint>, base: Option<&str>) -> Vec<ResourceHint> {
    let mut map: IndexMap<(String, String, String, String), ResourceHint> = IndexMap::new();
    for mut hint in hints {
        let href = hint.href.trim();
        if href.is_empty() {
            continue;
        }
        hint.href = resolve_or_raw(href, base);
        hint.as_type = hint
            .as_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        hint.crossorigin = hint
            .crossorigin
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let key = (
            hint.kind.as_str().to_owned(),
            hint.as_type.clone().unwrap_or_default(),
            hint.crossorigin.clone().unwrap_or_default(),
            hint.href.clone(),
        );
        map.insert(key, hint);
    }
    map.into_values().collect()
}

fn dedupe_feeds(feeds: Vec<FeedLink>, base: Option<&str>) -> Vec<FeedLink> {
    let mut map: IndexMap<(String, String, String), FeedLink> = IndexMap::new();
    for mut feed in feeds {
        let href = feed.href.trim();
        if href.is_empty() {
            continue;
        }
        feed.href = resolve_or_raw(href, base);
        feed.title = clean_opt(&feed.title);
        let key = (
            feed.kind.mime_type().to_owned(),
            feed.title.clone().unwrap_or_default(),
            feed.href.clone(),
        );
        map.insert(key, feed);
    }
    map.into_values().collect()
}

fn dedupe_icons(icons: Vec<IconLink>, base: Option<&str>) -> Vec<IconLink> {
    let mut map: IndexMap<(String, String, String, String, String), IconLink> = IndexMap::new();
    for mut icon in icons {
        let href = icon.href.trim();
        let rel = icon.rel.trim();
        if href.is_empty() || rel.is_empty() {
            continue;
        }
        icon.rel = rel.to_owned();
        icon.href = resolve_or_raw(href, base);
        icon.sizes = clean_opt(&icon.sizes);
        icon.mime_type = clean_opt(&icon.mime_type);
        icon.media = clean_opt(&icon.media);
        let key = (
            icon.rel.to_ascii_lowercase(),
            String::new(),
            icon.mime_type
                .clone()
                .unwrap_or_default()
                .to_ascii_lowercase(),
            icon.sizes.clone().unwrap_or_default().to_ascii_lowercase(),
            icon.href.clone(),
        );
        map.insert(key, icon);
    }
    map.into_values().collect()
}

fn dedupe_theme_colors(colors: Vec<ThemeColor>) -> Vec<ThemeColor> {
    let mut map: IndexMap<(String, String), ThemeColor> = IndexMap::new();
    for color in colors {
        let value = color.color.trim();
        if value.is_empty() {
            continue;
        }
        let media = color
            .media
            .as_deref()
            .map(str::trim)
            .filter(|media| !media.is_empty())
            .map(str::to_owned);
        let key = (
            value.to_ascii_lowercase(),
            media.clone().unwrap_or_default().to_ascii_lowercase(),
        );
        map.insert(
            key,
            ThemeColor {
                color: value.to_owned(),
                media,
            },
        );
    }
    map.into_values().collect()
}

struct MetaInputs<'a> {
    description: Option<&'a str>,
    robots: &'a [RobotsDirective],
    bots: &'a [BotDirectives],
    keywords: &'a [String],
    authors: &'a [String],
    publisher: Option<&'a str>,
    verifications: Vec<MetaTag>,
    theme_colors: &'a [ThemeColor],
    geo: &'a GeoMeta,
    dublin_core: &'a DublinCore,
    referrer: Option<ReferrerPolicy>,
    custom_metas: &'a [MetaTag],
}

fn build_meta_tags(inputs: MetaInputs<'_>) -> Vec<MetaTag> {
    let mut map: BTreeMap<(MetaAttribute, String, String), MetaTag> = BTreeMap::new();
    let mut insert = |tag: MetaTag| {
        let name = tag.name.trim();
        let content = tag.content.trim();
        if name.is_empty() || content.is_empty() {
            return;
        }
        let media = tag
            .media
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let normalized = MetaTag {
            attribute: tag.attribute,
            name: name.to_owned(),
            content: content.to_owned(),
            media,
        };
        map.insert(normalized.dedup_key(), normalized);
    };

    if let Some(description) = inputs.description.and_then(clean_str) {
        insert(MetaTag::name("description", description));
    }

    if !inputs.robots.is_empty() {
        let content = join_directives(inputs.robots);
        if !content.is_empty() {
            insert(MetaTag::name("robots", content));
        }
    }

    for bot in inputs.bots {
        let name = bot.bot.trim();
        if name.is_empty() {
            continue;
        }
        let content = bot.content();
        if !content.is_empty() {
            insert(MetaTag::name(name, content));
        }
    }

    if !inputs.keywords.is_empty() {
        insert(MetaTag::name("keywords", inputs.keywords.join(", ")));
    }

    if !inputs.authors.is_empty() {
        insert(MetaTag::name("author", inputs.authors.join(", ")));
    }

    if let Some(publisher) = inputs.publisher.and_then(clean_str) {
        insert(MetaTag::name("publisher", publisher));
    }

    for tag in inputs.verifications {
        insert(tag);
    }

    for theme_color in inputs.theme_colors {
        let mut tag = MetaTag::name("theme-color", theme_color.color.trim());
        if let Some(media) = &theme_color.media {
            tag = tag.media(media.trim());
        }
        insert(tag);
    }

    if let Some(value) = inputs.geo.region.as_deref().and_then(clean_str) {
        insert(MetaTag::name("geo.region", value));
    }
    if let Some(value) = inputs.geo.placename.as_deref().and_then(clean_str) {
        insert(MetaTag::name("geo.placename", value));
    }
    if let Some(value) = inputs.geo.position.as_deref().and_then(clean_str) {
        insert(MetaTag::name("geo.position", value));
    }
    if let Some(value) = inputs.geo.icbm.as_deref().and_then(clean_str) {
        insert(MetaTag::name("ICBM", value));
    }

    let dc = inputs.dublin_core;
    for (name, value) in [
        ("DC.title", dc.title.as_deref()),
        ("DC.creator", dc.creator.as_deref()),
        ("DC.subject", dc.subject.as_deref()),
        ("DC.description", dc.description.as_deref()),
        ("DC.publisher", dc.publisher.as_deref()),
        ("DC.date", dc.date.as_deref()),
        ("DC.language", dc.language.as_deref()),
        ("DC.rights", dc.rights.as_deref()),
    ] {
        if let Some(value) = value.and_then(clean_str) {
            insert(MetaTag::name(name, value));
        }
    }

    if let Some(policy) = inputs.referrer {
        insert(MetaTag::name("referrer", policy.as_str()));
    }

    for meta in inputs.custom_metas {
        insert(meta.clone());
    }

    let mut tags: Vec<MetaTag> = map.into_values().collect();
    tags.sort_by(|left, right| {
        let left_media = left.media.as_deref().unwrap_or("").to_ascii_lowercase();
        let right_media = right.media.as_deref().unwrap_or("").to_ascii_lowercase();
        (
            meta_rank(&left.name),
            left.attribute,
            left.name.to_ascii_lowercase(),
            left_media,
        )
            .cmp(&(
                meta_rank(&right.name),
                right.attribute,
                right.name.to_ascii_lowercase(),
                right_media,
            ))
    });
    tags
}

fn clean_str(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn meta_rank(name: &str) -> u8 {
    let lower = name.trim().to_ascii_lowercase();
    match lower.as_str() {
        "description" => 0,
        "robots" => 1,
        "keywords" => 3,
        "author" => 4,
        "publisher" => 5,
        "theme-color" => 6,
        "referrer" => 7,
        _ if lower.starts_with("geo.") || lower == "icbm" => 8,
        _ if lower.starts_with("dc.") => 9,
        _ => 10,
    }
}

struct LinkInputs<'a> {
    canonical: Option<&'a str>,
    pagination: &'a PaginationLinks,
    hreflangs: &'a [Hreflang],
    hints: &'a [ResourceHint],
    feeds: &'a [FeedLink],
    icons: &'a [IconLink],
    custom_links: &'a [LinkTag],
    base: Option<&'a str>,
}

type LinkDedupKey = (String, String, String, String, String);

fn build_links(inputs: LinkInputs<'_>) -> Vec<LinkTag> {
    let mut map: IndexMap<LinkDedupKey, LinkTag> = IndexMap::new();
    let mut insert = |tag: LinkTag| {
        let key = tag.dedup_key(&tag.href);
        map.insert(key, tag);
    };

    if let Some(canonical) = inputs.canonical.and_then(clean_str) {
        insert(LinkTag::new("canonical", canonical));
    }
    if let Some(prev) = inputs.pagination.prev.as_deref().and_then(clean_str) {
        insert(LinkTag::new("prev", prev));
    }
    if let Some(next) = inputs.pagination.next.as_deref().and_then(clean_str) {
        insert(LinkTag::new("next", next));
    }
    for hreflang in inputs.hreflangs {
        insert(
            LinkTag::new("alternate", hreflang.href.as_str()).attr("hreflang", &hreflang.locale),
        );
    }
    for hint in inputs.hints {
        let mut tag = LinkTag::new(hint.kind.as_str(), hint.href.as_str());
        if let Some(as_type) = &hint.as_type {
            tag = tag.attr("as", as_type);
        }
        if let Some(crossorigin) = &hint.crossorigin {
            tag = tag.attr("crossorigin", crossorigin);
        }
        insert(tag);
    }
    for feed in inputs.feeds {
        let mut tag =
            LinkTag::new("alternate", feed.href.as_str()).attr("type", feed.kind.mime_type());
        if let Some(title) = &feed.title {
            tag = tag.attr("title", title);
        }
        insert(tag);
    }
    for icon in inputs.icons {
        let mut tag = LinkTag::new(icon.rel.as_str(), icon.href.as_str());
        if let Some(mime_type) = &icon.mime_type {
            tag = tag.attr("type", mime_type);
        }
        if let Some(sizes) = &icon.sizes {
            tag = tag.attr("sizes", sizes);
        }
        if let Some(media) = &icon.media {
            tag = tag.attr("media", media);
        }
        insert(tag);
    }
    for link in inputs.custom_links {
        let href = resolve_or_raw(&link.href, inputs.base);
        let mut tag = LinkTag::new(link.rel.trim(), href);
        for (name, value) in &link.attributes {
            let name = name.trim();
            let value = value.trim();
            if !name.is_empty() && !value.is_empty() {
                tag = tag.attr(name, value);
            }
        }
        insert(tag);
    }

    map.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_template_renders() {
        let template = TitleTemplate::parse("%s | Example").expect("valid template");
        assert_eq!(template.render("About"), "About | Example");
    }
}
