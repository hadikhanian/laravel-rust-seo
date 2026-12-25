//! Renderers: HTML tags, a JSON-ready payload, HTTP headers, and conversion to
//! `laravel::head::Head`.

use laravel::head::{
    Head, ImageType, Link, Media, Meta, OgAudio, OgImage, OgType as HeadOgType, OgVideo,
    TwitterCard as HeadTwitterCard, TwitterImage,
};
use serde::Serialize;

use crate::diagnostics::SeoAudit;
use crate::document::SeoDocument;
use crate::error::{Error, Result};
use crate::meta::{MetaAttribute, MetaTag};
use crate::open_graph::{OgMedia, OgType, OpenGraph};
use crate::twitter::{TwitterCard, TwitterCardKind, card_extra_tags};

/// Hidden context key storing per-request SEO HTTP headers from [`SeoDocument::apply`].
pub const REQUEST_HEADERS_CONTEXT_KEY: &str = "laravel_seo:request_headers";

/// A serializable metadata payload for Vue, React, or an API response.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeoPayload {
    /// Final title.
    pub title: Option<String>,
    /// Final meta description.
    pub description: Option<String>,
    /// Final canonical URL.
    pub canonical: Option<String>,
    /// Robots directive tokens.
    pub robots: Vec<String>,
    /// Every `<meta>` tag, including Open Graph and Twitter tags.
    pub meta: Vec<PayloadMeta>,
    /// Every `<link>` tag.
    pub links: Vec<PayloadLink>,
    /// Structured Open Graph metadata.
    pub open_graph: OpenGraph,
    /// Structured Twitter/X Card metadata.
    pub twitter: TwitterCard,
    /// Recommended HTTP response headers.
    pub http_headers: Vec<PayloadHeader>,
    /// SEO diagnostics.
    pub diagnostics: SeoAudit,
    /// Finalized JSON-LD value, when a schema graph is present.
    pub json_ld: Option<serde_json::Value>,
    /// WebMCP tools, when a graph declares any.
    #[cfg(feature = "webmcp")]
    pub webmcp: Option<Vec<crate::webmcp::WebMcpTool>>,
}

/// A `<meta>` tag in the JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PayloadMeta {
    /// `name`, `property`, or `http-equiv`.
    pub attribute: String,
    /// The tag name.
    pub name: String,
    /// The tag content.
    pub content: String,
    /// Optional media query.
    pub media: Option<String>,
}

/// A `<link>` attribute in the JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PayloadAttribute {
    /// Attribute name.
    pub name: String,
    /// Attribute value.
    pub value: String,
}

/// A `<link>` tag in the JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PayloadLink {
    /// The `rel` value.
    pub rel: String,
    /// The `href` value.
    pub href: String,
    /// Additional attributes.
    pub attributes: Vec<PayloadAttribute>,
}

/// An HTTP header in the JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PayloadHeader {
    /// Header name.
    pub name: String,
    /// Header value.
    pub value: String,
}

/// Escapes text for HTML attributes and `<title>` content.
///
/// Escapes `&`, `<`, `>`, `"`, and `'`.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

impl SeoDocument {
    /// Renders the document as `<title>`, `<meta>`, and `<link>` HTML tags,
    /// one per line, with strict escaping on every attribute and `<title>`.
    pub fn render_html(&self) -> String {
        let mut lines: Vec<String> = Vec::new();

        if let Some(title) = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            lines.push(format!("<title>{}</title>", escape_html(title)));
        }

        for tag in &self.meta {
            lines.push(render_meta_tag(tag));
        }
        for tag in open_graph_meta_tags(&self.open_graph) {
            lines.push(render_meta_tag(&tag));
        }
        for tag in twitter_meta_tags(&self.twitter) {
            lines.push(render_meta_tag(&tag));
        }
        for link in &self.links {
            lines.push(render_link_tag(link));
        }
        lines.extend(self.json_ld_scripts());

        lines.join("\n")
    }

    /// Builds a serializable payload for client-side frontends and APIs.
    pub fn to_payload(&self) -> SeoPayload {
        let mut meta: Vec<PayloadMeta> = self.meta.iter().map(payload_meta).collect();
        meta.extend(
            open_graph_meta_tags(&self.open_graph)
                .iter()
                .map(payload_meta),
        );
        meta.extend(twitter_meta_tags(&self.twitter).iter().map(payload_meta));

        let links = self
            .links
            .iter()
            .map(|link| PayloadLink {
                rel: link.rel.clone(),
                href: link.href.clone(),
                attributes: link
                    .attributes
                    .iter()
                    .map(|(name, value)| PayloadAttribute {
                        name: name.clone(),
                        value: value.clone(),
                    })
                    .collect(),
            })
            .collect();

        SeoPayload {
            title: self.title.clone(),
            description: self.description.clone(),
            canonical: self.canonical.clone(),
            robots: self.robots.iter().map(|d| d.directive()).collect(),
            meta,
            links,
            open_graph: self.open_graph.clone(),
            twitter: self.twitter.clone(),
            http_headers: self
                .http_headers()
                .into_iter()
                .map(|(name, value)| PayloadHeader { name, value })
                .collect(),
            diagnostics: self.audit(),
            json_ld: self.json_ld(),
            #[cfg(feature = "webmcp")]
            webmcp: self.webmcp.clone(),
        }
    }

    /// HTTP response headers: `X-Robots-Tag` when robots are set and a
    /// `Link` header with the canonical URL.
    pub fn http_headers(&self) -> Vec<(String, String)> {
        let mut headers = Vec::new();
        if let Some(robots) = self.robots_content() {
            headers.push(("X-Robots-Tag".to_owned(), robots));
        }
        if let Some(canonical) = self
            .canonical
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            headers.push((
                "Link".to_owned(),
                format!("<{canonical}>; rel=\"canonical\""),
            ));
        }
        for link in &self.links {
            if link.rel.eq_ignore_ascii_case("ard") {
                let href = link.href.trim();
                if !href.is_empty() {
                    headers.push(("Link".to_owned(), format!("<{href}>; rel=\"ard\"")));
                }
            }
        }
        headers
    }

    /// Converts the document into a `laravel::head::Head`.
    ///
    /// # Errors
    ///
    /// Currently infallible, but returns [`Result`] so future head features can
    /// report invalid input.
    pub fn into_head(&self) -> Result<Head> {
        let mut head = Head::new();

        if let Some(title) = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            head = head.exact_title(title);
        }

        for tag in &self.meta {
            let meta = match tag.attribute {
                MetaAttribute::Name => Meta::name(&tag.name, &tag.content),
                MetaAttribute::Property => Meta::property(&tag.name, &tag.content),
                MetaAttribute::HttpEquiv => {
                    tracing::warn!(
                        name = %tag.name,
                        "laravel::head has no http-equiv meta API; skipping tag"
                    );
                    continue;
                }
            };
            let meta = match tag.media.as_deref() {
                Some(media) => meta.media(Media::Query(media.to_owned())),
                None => meta,
            };
            head = head.meta_tag(meta);
        }

        head = apply_open_graph(head, &self.open_graph);
        head = apply_twitter(head, &self.twitter);

        for tag in &self.links {
            let href = tag.href.trim();
            if href.is_empty() {
                continue;
            }
            let mut link = Link::new(tag.rel.trim(), href);
            for (name, value) in &tag.attributes {
                let name = name.trim();
                let value = value.trim();
                if is_valid_attribute_name(name) && !value.is_empty() {
                    link = link.attr(name, value);
                }
            }
            head = head.link(link);
        }

        for schema in self.schema.schema_entries() {
            head = head.schema(schema);
        }

        Ok(head)
    }

    /// Applies the document to the current request's head via
    /// `laravel::head::merge`.
    ///
    /// # Errors
    ///
    /// Returns conversion errors from [`into_head`](Self::into_head).
    ///
    /// # Panics
    ///
    /// Panics when called outside an application request, matching
    /// `laravel::head::merge`.
    pub fn apply(&self) -> Result<()> {
        let head = self.into_head()?;
        laravel::head::merge(head);
        if laravel::context::Context::current().is_some() {
            laravel::context::add_hidden(REQUEST_HEADERS_CONTEXT_KEY, self.http_headers());
        }
        Ok(())
    }
}

impl TryFrom<&SeoDocument> for Head {
    type Error = Error;

    fn try_from(document: &SeoDocument) -> Result<Self> {
        document.into_head()
    }
}

impl TryFrom<SeoDocument> for Head {
    type Error = Error;

    fn try_from(document: SeoDocument) -> Result<Self> {
        document.into_head()
    }
}

fn render_meta_tag(tag: &MetaTag) -> String {
    let mut out = format!(
        "<meta {}=\"{}\" content=\"{}\"",
        tag.attribute.as_str(),
        escape_html(&tag.name),
        escape_html(&tag.content),
    );
    if let Some(media) = tag
        .media
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        out.push_str(&format!(" media=\"{}\"", escape_html(media)));
    }
    out.push('>');
    out
}

fn render_link_tag(link: &crate::meta::LinkTag) -> String {
    let mut out = format!(
        "<link rel=\"{}\" href=\"{}\"",
        escape_html(&link.rel),
        escape_html(&link.href),
    );
    for (name, value) in &link.attributes {
        out.push_str(&format!(
            " {}=\"{}\"",
            escape_html(name),
            escape_html(value)
        ));
    }
    out.push('>');
    out
}

fn payload_meta(tag: &MetaTag) -> PayloadMeta {
    PayloadMeta {
        attribute: tag.attribute.as_str().to_owned(),
        name: tag.name.clone(),
        content: tag.content.clone(),
        media: tag.media.clone(),
    }
}

/// Builds the full deterministic list of Open Graph meta tags.
pub(crate) fn open_graph_meta_tags(og: &OpenGraph) -> Vec<MetaTag> {
    let mut tags = Vec::new();
    let mut push = |name: &str, value: &str| {
        let value = value.trim();
        if !value.is_empty() {
            tags.push(MetaTag::property(name, value));
        }
    };

    push("og:type", og.kind.as_str());
    if let Some(value) = &og.title {
        push("og:title", value);
    }
    if let Some(value) = &og.description {
        push("og:description", value);
    }
    if let Some(value) = &og.url {
        push("og:url", value);
    }
    if let Some(value) = &og.site_name {
        push("og:site_name", value);
    }
    if let Some(value) = &og.locale {
        push("og:locale", value);
    }
    for locale in &og.locale_alternate {
        push("og:locale:alternate", locale);
    }
    if let Some(value) = &og.determiner {
        push("og:determiner", value);
    }
    if let Some(value) = &og.fb_app_id {
        push("fb:app_id", value);
    }
    for admin in &og.fb_admins {
        push("fb:admins", admin);
    }
    for (name, value) in og.kind.extra_properties() {
        push(&name, &value);
    }

    push_media_properties("og:image", &og.images, &mut push);
    push_media_properties("og:video", &og.videos, &mut push);
    push_media_properties("og:audio", &og.audios, &mut push);

    tags
}

fn push_media_properties(
    property: &'static str,
    media: &[OgMedia],
    push: &mut impl FnMut(&str, &str),
) {
    for item in media {
        push(property, &item.url);
        if let Some(value) = &item.secure_url {
            push(&format!("{property}:secure_url"), value);
        }
        if let Some(value) = &item.mime_type {
            push(&format!("{property}:type"), value);
        }
        if let Some(width) = item.width {
            push(&format!("{property}:width"), &width.to_string());
        }
        if let Some(height) = item.height {
            push(&format!("{property}:height"), &height.to_string());
        }
        if let Some(alt) = &item.alt {
            push(&format!("{property}:alt"), alt);
        }
    }
}

/// Builds the deterministic list of Twitter/X Card meta tags.
pub(crate) fn twitter_meta_tags(card: &TwitterCard) -> Vec<MetaTag> {
    let mut tags = Vec::new();
    let mut push = |name: String, value: &str| {
        let value = value.trim();
        if !value.is_empty() {
            tags.push(MetaTag::name(name, value));
        }
    };

    push("twitter:card".to_owned(), card.card.as_str());
    if let Some(value) = &card.site {
        push("twitter:site".to_owned(), value);
    }
    if let Some(value) = &card.site_id {
        push("twitter:site:id".to_owned(), value);
    }
    if let Some(value) = &card.creator {
        push("twitter:creator".to_owned(), value);
    }
    if let Some(value) = &card.creator_id {
        push("twitter:creator:id".to_owned(), value);
    }
    if let Some(value) = &card.title {
        push("twitter:title".to_owned(), value);
    }
    if let Some(value) = &card.description {
        push("twitter:description".to_owned(), value);
    }
    if let Some(value) = &card.image {
        push("twitter:image".to_owned(), value);
    }
    if let Some(value) = &card.image_alt {
        push("twitter:image:alt".to_owned(), value);
    }
    for (name, value) in card_extra_tags(&card.card) {
        push(name, &value);
    }
    for (index, (label, data)) in card.labels.iter().enumerate() {
        let number = index + 1;
        push(format!("twitter:label{number}"), label);
        push(format!("twitter:data{number}"), data);
    }

    tags
}

pub(crate) fn apply_open_graph(mut head: Head, og: &OpenGraph) -> Head {
    head = head.og_type(map_og_type(&og.kind));

    if let Some(title) = &og.title {
        head = head.og_title(title);
    }
    if let Some(description) = &og.description {
        head = head.og_description(description);
    }
    if let Some(site_name) = &og.site_name {
        head = head.og_site_name(site_name);
    }
    if let Some(locale) = &og.locale {
        head = head.og_locale(locale);
    }
    for extra in [
        ("og:url", &og.url),
        ("og:determiner", &og.determiner),
        ("fb:app_id", &og.fb_app_id),
    ] {
        if let Some(value) = extra.1 {
            head = head.meta_tag(Meta::property(extra.0, value));
        }
    }
    for locale in &og.locale_alternate {
        head = head.meta_tag(Meta::property("og:locale:alternate", locale));
    }
    for admin in &og.fb_admins {
        head = head.meta_tag(Meta::property("fb:admins", admin));
    }
    for (name, value) in og.kind.extra_properties() {
        head = head.meta_tag(Meta::property(name, value));
    }

    for image in &og.images {
        let mut item = OgImage::new(&image.url);
        if let Some(secure_url) = &image.secure_url {
            item = item.secure_url(secure_url);
        }
        if let Some(mime) = image.mime_type.as_deref().and_then(map_image_type) {
            item = item.mime(mime);
        }
        if let (Some(width), Some(height)) = (image.width, image.height) {
            item = item.size(width, height);
        }
        if let Some(alt) = &image.alt {
            item = item.alt(alt);
        }
        head = head.og_image(item);
    }
    for video in &og.videos {
        let mut item = OgVideo::new(&video.url);
        if let Some(secure_url) = &video.secure_url {
            item = item.secure_url(secure_url);
        }
        if let Some(mime) = &video.mime_type {
            item = item.mime(mime);
        }
        if let (Some(width), Some(height)) = (video.width, video.height) {
            item = item.size(width, height);
        }
        head = head.og_video(item);
    }
    for audio in &og.audios {
        let mut item = OgAudio::new(&audio.url);
        if let Some(secure_url) = &audio.secure_url {
            item = item.secure_url(secure_url);
        }
        if let Some(mime) = &audio.mime_type {
            item = item.mime(mime);
        }
        head = head.og_audio(item);
    }

    head
}

pub(crate) fn apply_twitter(mut head: Head, card: &TwitterCard) -> Head {
    head = head.twitter_card(map_twitter_card(&card.card));
    if let Some(site) = &card.site {
        head = head.twitter_site(site);
    }
    if let Some(site_id) = &card.site_id {
        head = head.meta_tag(Meta::name("twitter:site:id", site_id));
    }
    if let Some(creator) = &card.creator {
        head = head.twitter_creator(creator);
    }
    if let Some(creator_id) = &card.creator_id {
        head = head.meta_tag(Meta::name("twitter:creator:id", creator_id));
    }
    if let Some(title) = &card.title {
        head = head.twitter_title(title);
    }
    if let Some(description) = &card.description {
        head = head.twitter_description(description);
    }
    if let Some(image) = &card.image {
        let mut target = TwitterImage::new(image);
        if let Some(alt) = &card.image_alt {
            target = target.alt(alt);
        }
        head = head.twitter_image(target);
    }
    for (name, value) in card_extra_tags(&card.card) {
        head = head.meta_tag(Meta::name(name, value));
    }
    for (index, (label, data)) in card.labels.iter().enumerate() {
        let number = index + 1;
        head = head.meta_tag(Meta::name(format!("twitter:label{number}"), label));
        head = head.meta_tag(Meta::name(format!("twitter:data{number}"), data));
    }
    head
}

fn map_og_type(kind: &OgType) -> HeadOgType {
    match kind {
        OgType::Website => HeadOgType::Website,
        OgType::Article(_) => HeadOgType::Article,
        OgType::Profile(_) => HeadOgType::Profile,
        OgType::Book(_) => HeadOgType::Book,
        other => HeadOgType::Other(other.as_str().to_owned()),
    }
}

fn map_twitter_card(kind: &TwitterCardKind) -> HeadTwitterCard {
    match kind {
        TwitterCardKind::Summary => HeadTwitterCard::Summary,
        TwitterCardKind::SummaryLargeImage => HeadTwitterCard::SummaryLargeImage,
        TwitterCardKind::Player(_) => HeadTwitterCard::Player,
        TwitterCardKind::App(_) => HeadTwitterCard::App,
    }
}

fn map_image_type(mime: &str) -> Option<ImageType> {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/avif" => Some(ImageType::Avif),
        "image/gif" => Some(ImageType::Gif),
        "image/x-icon" | "image/vnd.microsoft.icon" | "image/ico" => Some(ImageType::Ico),
        "image/jpeg" | "image/jpg" => Some(ImageType::Jpeg),
        "image/png" => Some(ImageType::Png),
        "image/svg+xml" => Some(ImageType::Svg),
        "image/webp" => Some(ImageType::Webp),
        _ => None,
    }
}

fn is_valid_attribute_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.'))
}
