//! General `<meta>` and `<link>` primitives: robots directives, hreflang,
//! pagination, resource hints, feeds, icons, geo, Dublin Core, theme colors,
//! referrer policy, and custom tags.

use std::fmt;

use serde::Serialize;

use crate::error::{Error, Result};

/// The largest image preview a search engine may show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImagePreview {
    /// `none`.
    None,
    /// `standard`.
    Standard,
    /// `large`.
    Large,
}

impl ImagePreview {
    /// The token written inside `max-image-preview:`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Standard => "standard",
            Self::Large => "large",
        }
    }
}

/// A robots directive, including standard search and AI crawler controls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RobotsDirective {
    /// `index`.
    Index,
    /// `noindex`.
    NoIndex,
    /// `follow`.
    Follow,
    /// `nofollow`.
    NoFollow,
    /// `none`.
    None,
    /// `all`.
    All,
    /// `noarchive`.
    NoArchive,
    /// `nosnippet`.
    NoSnippet,
    /// `noimageindex`.
    NoImageIndex,
    /// `notranslate`.
    NoTranslate,
    /// `indexifembedded`.
    IndexIfEmbedded,
    /// `noai`.
    NoAi,
    /// `noimageai`.
    NoImageAi,
    /// `max-snippet:{n}`, with `-1` for no limit.
    MaxSnippet(i32),
    /// `max-image-preview:{size}`.
    MaxImagePreview(ImagePreview),
    /// `max-video-preview:{seconds}`, with `-1` for no limit.
    MaxVideoPreview(i32),
    /// `unavailable_after:{date}`.
    UnavailableAfter(String),
    /// Any other directive, written as given.
    Custom(String),
}

impl RobotsDirective {
    /// Renders the directive token.
    pub fn directive(&self) -> String {
        match self {
            Self::Index => "index".to_owned(),
            Self::NoIndex => "noindex".to_owned(),
            Self::Follow => "follow".to_owned(),
            Self::NoFollow => "nofollow".to_owned(),
            Self::None => "none".to_owned(),
            Self::All => "all".to_owned(),
            Self::NoArchive => "noarchive".to_owned(),
            Self::NoSnippet => "nosnippet".to_owned(),
            Self::NoImageIndex => "noimageindex".to_owned(),
            Self::NoTranslate => "notranslate".to_owned(),
            Self::IndexIfEmbedded => "indexifembedded".to_owned(),
            Self::NoAi => "noai".to_owned(),
            Self::NoImageAi => "noimageai".to_owned(),
            Self::MaxSnippet(n) => format!("max-snippet:{n}"),
            Self::MaxImagePreview(size) => format!("max-image-preview:{}", size.as_str()),
            Self::MaxVideoPreview(n) => format!("max-video-preview:{n}"),
            Self::UnavailableAfter(date) => format!("unavailable_after:{date}"),
            Self::Custom(raw) => raw.clone(),
        }
    }

    /// Parses a directive token.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidDirective`] when the token is unknown or a numeric
    /// argument cannot be parsed.
    pub fn parse(input: &str) -> Result<Self> {
        let token = input.trim().to_ascii_lowercase();
        let parsed = match token.as_str() {
            "index" => Self::Index,
            "noindex" => Self::NoIndex,
            "follow" => Self::Follow,
            "nofollow" => Self::NoFollow,
            "none" => Self::None,
            "all" => Self::All,
            "noarchive" => Self::NoArchive,
            "nosnippet" => Self::NoSnippet,
            "noimageindex" => Self::NoImageIndex,
            "notranslate" => Self::NoTranslate,
            "indexifembedded" => Self::IndexIfEmbedded,
            "noai" => Self::NoAi,
            "noimageai" => Self::NoImageAi,
            other => {
                if let Some(value) = other.strip_prefix("max-snippet:") {
                    let n = value
                        .parse::<i32>()
                        .map_err(|_| Error::InvalidDirective(input.to_owned()))?;
                    Self::MaxSnippet(n)
                } else if let Some(value) = other.strip_prefix("max-image-preview:") {
                    let size = match value {
                        "none" => ImagePreview::None,
                        "standard" => ImagePreview::Standard,
                        "large" => ImagePreview::Large,
                        _ => return Err(Error::InvalidDirective(input.to_owned())),
                    };
                    Self::MaxImagePreview(size)
                } else if let Some(value) = other.strip_prefix("max-video-preview:") {
                    let n = value
                        .parse::<i32>()
                        .map_err(|_| Error::InvalidDirective(input.to_owned()))?;
                    Self::MaxVideoPreview(n)
                } else if let Some(value) = other.strip_prefix("unavailable_after:") {
                    if value.is_empty() {
                        return Err(Error::InvalidDirective(input.to_owned()));
                    }
                    Self::UnavailableAfter(value.to_owned())
                } else {
                    return Err(Error::InvalidDirective(input.to_owned()));
                }
            }
        };

        Ok(parsed)
    }

    /// Whether this directive prevents indexing.
    pub fn is_noindex(&self) -> bool {
        matches!(self, Self::NoIndex | Self::None)
    }
}

impl fmt::Display for RobotsDirective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.directive())
    }
}

/// Directives for a single crawler, rendered as `<meta name="{bot}" content="...">`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BotDirectives {
    /// The crawler name written in the `name` attribute.
    pub bot: String,
    /// Directives applied to that crawler.
    pub directives: Vec<RobotsDirective>,
}

impl BotDirectives {
    /// Creates directives for a custom crawler name.
    pub fn new(bot: impl Into<String>) -> Self {
        Self {
            bot: bot.into(),
            directives: Vec::new(),
        }
    }

    /// Directives for `googlebot`.
    pub fn googlebot() -> Self {
        Self::new("googlebot")
    }

    /// Directives for `googlebot-news`.
    pub fn googlebot_news() -> Self {
        Self::new("googlebot-news")
    }

    /// Directives for `bingbot`.
    pub fn bingbot() -> Self {
        Self::new("bingbot")
    }

    /// Directives for `GPTBot`.
    pub fn gpt_bot() -> Self {
        Self::new("GPTBot")
    }

    /// Directives for `OAI-SearchBot`.
    pub fn oai_search_bot() -> Self {
        Self::new("OAI-SearchBot")
    }

    /// Directives for `ClaudeBot`.
    pub fn claude_bot() -> Self {
        Self::new("ClaudeBot")
    }

    /// Directives for `PerplexityBot`.
    pub fn perplexity_bot() -> Self {
        Self::new("PerplexityBot")
    }

    /// Directives for a custom crawler.
    pub fn custom(bot: impl Into<String>) -> Self {
        Self::new(bot)
    }

    /// Appends one directive.
    pub fn directive(mut self, directive: RobotsDirective) -> Self {
        self.directives.push(directive);
        self
    }

    /// Appends several directives.
    pub fn directives(mut self, directives: impl IntoIterator<Item = RobotsDirective>) -> Self {
        self.directives.extend(directives);
        self
    }

    /// The `content` value, joining directives with `, `.
    pub fn content(&self) -> String {
        join_directives(&self.directives)
    }
}

/// Joins directives with `, `, preserving order and collapsing repeats.
pub(crate) fn join_directives(directives: &[RobotsDirective]) -> String {
    let mut seen = Vec::with_capacity(directives.len());
    let mut out = Vec::with_capacity(directives.len());
    for directive in directives {
        let token = directive.directive();
        let normalized = token.to_ascii_lowercase();
        if !normalized.is_empty() && !seen.contains(&normalized) {
            seen.push(normalized);
            out.push(token);
        }
    }
    out.join(", ")
}

/// An alternate language link, including `x-default`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hreflang {
    /// The language or region code, or `x-default`.
    pub locale: String,
    /// The target URL, absolute or relative to `base_url`.
    pub href: String,
}

impl Hreflang {
    /// Creates an hreflang entry.
    pub fn new(locale: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            locale: locale.into(),
            href: href.into(),
        }
    }

    /// Creates the `x-default` entry.
    pub fn x_default(href: impl Into<String>) -> Self {
        Self::new("x-default", href)
    }
}

/// `rel="prev"` and `rel="next"` links for paginated pages.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PaginationLinks {
    /// Previous page URL.
    pub prev: Option<String>,
    /// Next page URL.
    pub next: Option<String>,
}

impl PaginationLinks {
    /// Creates empty pagination links.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the previous page URL.
    pub fn prev(mut self, href: impl Into<String>) -> Self {
        self.prev = Some(href.into());
        self
    }

    /// Sets the next page URL.
    pub fn next(mut self, href: impl Into<String>) -> Self {
        self.next = Some(href.into());
        self
    }
}

/// A resource hint's `rel` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResourceHintKind {
    /// `preconnect`.
    Preconnect,
    /// `dns-prefetch`.
    DnsPrefetch,
    /// `prefetch`.
    Prefetch,
    /// `preload`.
    Preload,
}

impl ResourceHintKind {
    /// The `rel` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Preconnect => "preconnect",
            Self::DnsPrefetch => "dns-prefetch",
            Self::Prefetch => "prefetch",
            Self::Preload => "preload",
        }
    }
}

/// A `<link rel="preconnect|dns-prefetch|prefetch|preload">` resource hint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResourceHint {
    /// The hint kind.
    pub kind: ResourceHintKind,
    /// The hinted URL or origin.
    pub href: String,
    /// The `as` attribute for preload hints.
    pub as_type: Option<String>,
    /// The `crossorigin` attribute value, when present.
    pub crossorigin: Option<String>,
}

impl ResourceHint {
    /// Builds a hint of the given kind.
    pub fn new(kind: ResourceHintKind, href: impl Into<String>) -> Self {
        Self {
            kind,
            href: href.into(),
            as_type: None,
            crossorigin: None,
        }
    }

    /// `preconnect` hint.
    pub fn preconnect(href: impl Into<String>) -> Self {
        Self::new(ResourceHintKind::Preconnect, href)
    }

    /// `dns-prefetch` hint.
    pub fn dns_prefetch(href: impl Into<String>) -> Self {
        Self::new(ResourceHintKind::DnsPrefetch, href)
    }

    /// `prefetch` hint.
    pub fn prefetch(href: impl Into<String>) -> Self {
        Self::new(ResourceHintKind::Prefetch, href)
    }

    /// `preload` hint with an `as` destination.
    pub fn preload(href: impl Into<String>, as_type: impl Into<String>) -> Self {
        let mut hint = Self::new(ResourceHintKind::Preload, href);
        hint.as_type = Some(as_type.into());
        hint
    }

    /// Sets the `crossorigin` value.
    pub fn crossorigin(mut self, value: impl Into<String>) -> Self {
        self.crossorigin = Some(value.into());
        self
    }
}

/// A feed's format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FeedKind {
    /// RSS.
    Rss,
    /// Atom.
    Atom,
    /// JSON Feed.
    Json,
}

impl FeedKind {
    /// The MIME type written in `type`.
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Rss => "application/rss+xml",
            Self::Atom => "application/atom+xml",
            Self::Json => "application/feed+json",
        }
    }
}

/// A feed autodiscovery link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeedLink {
    /// Feed format.
    pub kind: FeedKind,
    /// Feed URL.
    pub href: String,
    /// Optional feed title.
    pub title: Option<String>,
}

impl FeedLink {
    /// Creates a feed link.
    pub fn new(kind: FeedKind, href: impl Into<String>) -> Self {
        Self {
            kind,
            href: href.into(),
            title: None,
        }
    }

    /// RSS feed link.
    pub fn rss(href: impl Into<String>) -> Self {
        Self::new(FeedKind::Rss, href)
    }

    /// Atom feed link.
    pub fn atom(href: impl Into<String>) -> Self {
        Self::new(FeedKind::Atom, href)
    }

    /// JSON feed link.
    pub fn json(href: impl Into<String>) -> Self {
        Self::new(FeedKind::Json, href)
    }

    /// Sets the feed title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// An icon or manifest link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IconLink {
    /// The `rel` value: `icon`, `apple-touch-icon`, `mask-icon`, or `manifest`.
    pub rel: String,
    /// The link target.
    pub href: String,
    /// Optional `sizes` attribute.
    pub sizes: Option<String>,
    /// Optional MIME `type` attribute.
    pub mime_type: Option<String>,
    /// Optional `media` attribute.
    pub media: Option<String>,
}

impl IconLink {
    /// Creates an icon link with a custom `rel`.
    pub fn new(rel: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            rel: rel.into(),
            href: href.into(),
            sizes: None,
            mime_type: None,
            media: None,
        }
    }

    /// `rel="icon"`.
    pub fn icon(href: impl Into<String>) -> Self {
        Self::new("icon", href)
    }

    /// `rel="apple-touch-icon"`.
    pub fn apple_touch_icon(href: impl Into<String>) -> Self {
        Self::new("apple-touch-icon", href)
    }

    /// `rel="mask-icon"`.
    pub fn mask_icon(href: impl Into<String>) -> Self {
        Self::new("mask-icon", href)
    }

    /// `rel="manifest"`.
    pub fn manifest(href: impl Into<String>) -> Self {
        Self::new("manifest", href)
    }

    /// Sets the `sizes` attribute.
    pub fn sizes(mut self, sizes: impl Into<String>) -> Self {
        self.sizes = Some(sizes.into());
        self
    }

    /// Sets the MIME `type` attribute.
    pub fn mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }

    /// Sets the `media` attribute.
    pub fn media(mut self, media: impl Into<String>) -> Self {
        self.media = Some(media.into());
        self
    }
}

/// Geographic metadata tags (`geo.*` and `ICBM`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct GeoMeta {
    /// `geo.region`, such as `US-CA`.
    pub region: Option<String>,
    /// `geo.placename`.
    pub placename: Option<String>,
    /// `geo.position`, such as `37.7749;-122.4194`.
    pub position: Option<String>,
    /// `ICBM`, such as `37.7749, -122.4194`.
    pub icbm: Option<String>,
}

impl GeoMeta {
    /// Creates empty geographic metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether no geo field is set.
    pub fn is_empty(&self) -> bool {
        self.region.is_none()
            && self.placename.is_none()
            && self.position.is_none()
            && self.icbm.is_none()
    }

    /// Sets `geo.region`.
    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    /// Sets `geo.placename`.
    pub fn placename(mut self, value: impl Into<String>) -> Self {
        self.placename = Some(value.into());
        self
    }

    /// Sets `geo.position`.
    pub fn position(mut self, value: impl Into<String>) -> Self {
        self.position = Some(value.into());
        self
    }

    /// Sets `ICBM`.
    pub fn icbm(mut self, value: impl Into<String>) -> Self {
        self.icbm = Some(value.into());
        self
    }
}

/// Dublin Core metadata tags.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DublinCore {
    /// `DC.title`.
    pub title: Option<String>,
    /// `DC.creator`.
    pub creator: Option<String>,
    /// `DC.subject`.
    pub subject: Option<String>,
    /// `DC.description`.
    pub description: Option<String>,
    /// `DC.publisher`.
    pub publisher: Option<String>,
    /// `DC.date`.
    pub date: Option<String>,
    /// `DC.language`.
    pub language: Option<String>,
    /// `DC.rights`.
    pub rights: Option<String>,
}

impl DublinCore {
    /// Creates empty Dublin Core metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether no Dublin Core field is set.
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.creator.is_none()
            && self.subject.is_none()
            && self.description.is_none()
            && self.publisher.is_none()
            && self.date.is_none()
            && self.language.is_none()
            && self.rights.is_none()
    }

    /// Sets `DC.title`.
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `DC.creator`.
    pub fn creator(mut self, value: impl Into<String>) -> Self {
        self.creator = Some(value.into());
        self
    }

    /// Sets `DC.subject`.
    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    /// Sets `DC.description`.
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Sets `DC.publisher`.
    pub fn publisher(mut self, value: impl Into<String>) -> Self {
        self.publisher = Some(value.into());
        self
    }

    /// Sets `DC.date`.
    pub fn date(mut self, value: impl Into<String>) -> Self {
        self.date = Some(value.into());
        self
    }

    /// Sets `DC.language`.
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    /// Sets `DC.rights`.
    pub fn rights(mut self, value: impl Into<String>) -> Self {
        self.rights = Some(value.into());
        self
    }
}

/// A `<meta name="theme-color">` entry, optionally scoped to a media query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ThemeColor {
    /// The CSS color value.
    pub color: String,
    /// Optional `media` query.
    pub media: Option<String>,
}

impl ThemeColor {
    /// Creates a theme color.
    pub fn new(color: impl Into<String>) -> Self {
        Self {
            color: color.into(),
            media: None,
        }
    }

    /// Scopes the theme color to a media query.
    pub fn media(mut self, media: impl Into<String>) -> Self {
        self.media = Some(media.into());
        self
    }
}

/// The value of `<meta name="referrer">`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReferrerPolicy {
    /// `no-referrer`.
    NoReferrer,
    /// `no-referrer-when-downgrade`.
    NoReferrerWhenDowngrade,
    /// `origin`.
    Origin,
    /// `origin-when-cross-origin`.
    OriginWhenCrossOrigin,
    /// `same-origin`.
    SameOrigin,
    /// `strict-origin`.
    StrictOrigin,
    /// `strict-origin-when-cross-origin`.
    StrictOriginWhenCrossOrigin,
    /// `unsafe-url`.
    UnsafeUrl,
}

impl ReferrerPolicy {
    /// The referrer policy token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoReferrer => "no-referrer",
            Self::NoReferrerWhenDowngrade => "no-referrer-when-downgrade",
            Self::Origin => "origin",
            Self::OriginWhenCrossOrigin => "origin-when-cross-origin",
            Self::SameOrigin => "same-origin",
            Self::StrictOrigin => "strict-origin",
            Self::StrictOriginWhenCrossOrigin => "strict-origin-when-cross-origin",
            Self::UnsafeUrl => "unsafe-url",
        }
    }
}

/// The attribute used to name a `<meta>` tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MetaAttribute {
    /// `name="..."`.
    Name,
    /// `property="..."`.
    Property,
    /// `http-equiv="..."`.
    HttpEquiv,
}

impl MetaAttribute {
    /// The attribute name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Property => "property",
            Self::HttpEquiv => "http-equiv",
        }
    }
}

/// A custom `<meta>` tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MetaTag {
    /// Which attribute carries the name.
    pub attribute: MetaAttribute,
    /// The name, property, or http-equiv value.
    pub name: String,
    /// The `content` value.
    pub content: String,
    /// Optional `media` attribute.
    pub media: Option<String>,
}

impl MetaTag {
    /// Creates `<meta name=".." content="..">`.
    pub fn name(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self::with(MetaAttribute::Name, name, content)
    }

    /// Creates `<meta property=".." content="..">`.
    pub fn property(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self::with(MetaAttribute::Property, name, content)
    }

    /// Creates `<meta http-equiv=".." content="..">`.
    pub fn http_equiv(name: impl Into<String>, content: impl Into<String>) -> Self {
        Self::with(MetaAttribute::HttpEquiv, name, content)
    }

    fn with(attribute: MetaAttribute, name: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            attribute,
            name: name.into(),
            content: content.into(),
            media: None,
        }
    }

    /// Sets the `media` attribute.
    pub fn media(mut self, media: impl Into<String>) -> Self {
        self.media = Some(media.into());
        self
    }

    /// The deduplication key: `(attribute, name lowercase, media lowercase)`.
    pub fn dedup_key(&self) -> (MetaAttribute, String, String) {
        (
            self.attribute,
            self.name.trim().to_ascii_lowercase(),
            self.media
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase(),
        )
    }

    /// Whether the tag has an empty name or content after trimming.
    pub fn is_blank(&self) -> bool {
        self.name.trim().is_empty() || self.content.trim().is_empty()
    }
}

/// A custom `<link>` tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkTag {
    /// The `rel` value.
    pub rel: String,
    /// The `href` value.
    pub href: String,
    /// Additional attributes as `(name, value)` pairs.
    pub attributes: Vec<(String, String)>,
}

impl LinkTag {
    /// Creates `<link rel=".." href="..">`.
    pub fn new(rel: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            rel: rel.into(),
            href: href.into(),
            attributes: Vec::new(),
        }
    }

    /// Adds an attribute.
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.attributes.push((name.into(), value.into()));
        self
    }

    /// Adds an attribute when the value is present.
    pub fn attr_opt(self, name: impl Into<String>, value: Option<impl Into<String>>) -> Self {
        match value {
            Some(value) => self.attr(name, value),
            None => self,
        }
    }

    /// Reads an attribute value by name, case-insensitively.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The deduplication key:
    /// `(rel lowercase, hreflang lowercase, type lowercase, sizes lowercase, resolved href)`.
    pub fn dedup_key(&self, resolved_href: &str) -> (String, String, String, String, String) {
        let attr = |name: &str| {
            self.attribute(name)
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        };

        (
            self.rel.trim().to_ascii_lowercase(),
            attr("hreflang"),
            attr("type"),
            attr("sizes"),
            resolved_href.to_owned(),
        )
    }
}
