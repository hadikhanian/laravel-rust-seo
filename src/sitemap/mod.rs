//! Streaming XML sitemap and sitemap index engine.
//!
//! Enabled by the `sitemap` feature. [`SitemapBuilder`] validates absolute
//! HTTP(S) URLs, excludes `noindex` entries, deduplicates by `loc`, escapes
//! XML strictly, and splits large sets into numbered files plus a
//! `<sitemapindex>`.

#[cfg(feature = "spatie-sitemap")]
pub mod spatie;

use indexmap::IndexMap;
use serde::Serialize;
use url::Url;

use crate::document::{SeoDocument, SeoPage};
use crate::error::{Error, Result};
use crate::meta::{MetaAttribute, MetaTag, RobotsDirective};

const URLSET_HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\" xmlns:video=\"http://www.google.com/schemas/sitemap-video/1.1\" xmlns:news=\"http://www.google.com/schemas/sitemap-news/0.9\">\n";
const URLSET_FOOTER: &str = "</urlset>\n";
const INDEX_HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n";
const INDEX_FOOTER: &str = "</sitemapindex>\n";
const DEFAULT_MAX_URLS_PER_FILE: usize = 50_000;
const DEFAULT_MAX_BYTES_PER_FILE: usize = 50 * 1024 * 1024;

/// How frequently a URL is expected to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeFreq {
    /// `always`.
    Always,
    /// `hourly`.
    Hourly,
    /// `daily`.
    Daily,
    /// `weekly`.
    Weekly,
    /// `monthly`.
    Monthly,
    /// `yearly`.
    Yearly,
    /// `never`.
    Never,
}

impl ChangeFreq {
    /// The sitemap protocol value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Never => "never",
        }
    }
}

/// An image extension entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SitemapImage {
    /// Absolute image URL.
    pub loc: String,
    /// Optional image title.
    pub title: Option<String>,
    /// Optional image caption.
    pub caption: Option<String>,
    /// Optional geographic location.
    pub geo_location: Option<String>,
    /// Optional license URL.
    pub license: Option<String>,
}

impl SitemapImage {
    /// Creates an image entry.
    pub fn new(loc: impl Into<String>) -> Self {
        Self {
            loc: loc.into(),
            title: None,
            caption: None,
            geo_location: None,
            license: None,
        }
    }

    /// Sets the image title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the image caption.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the geographic location.
    pub fn geo_location(mut self, location: impl Into<String>) -> Self {
        self.geo_location = Some(location.into());
        self
    }

    /// Sets the license URL.
    pub fn license(mut self, license: impl Into<String>) -> Self {
        self.license = Some(license.into());
        self
    }
}

/// A video extension entry.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SitemapVideo {
    /// Absolute thumbnail URL.
    pub thumbnail_loc: String,
    /// Video title.
    pub title: String,
    /// Video description.
    pub description: String,
    /// Direct video file URL.
    pub content_loc: Option<String>,
    /// Embeddable player URL.
    pub player_loc: Option<String>,
    /// Duration in seconds.
    pub duration: Option<u32>,
    /// Expiration date.
    pub expiration_date: Option<String>,
    /// Rating from 0.0 to 5.0.
    pub rating: Option<f64>,
    /// View count.
    pub view_count: Option<u64>,
    /// Publication date.
    pub publication_date: Option<String>,
    /// Whether the video is family friendly.
    pub family_friendly: Option<bool>,
    /// Country restriction value.
    pub restriction: Option<String>,
    /// Platform value, such as `web`, `mobile`, or `tv`.
    pub platform: Option<String>,
    /// Whether the video is a live stream.
    pub live: Option<bool>,
}

impl SitemapVideo {
    /// Creates a video entry with required metadata.
    pub fn new(
        thumbnail_loc: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            thumbnail_loc: thumbnail_loc.into(),
            title: title.into(),
            description: description.into(),
            content_loc: None,
            player_loc: None,
            duration: None,
            expiration_date: None,
            rating: None,
            view_count: None,
            publication_date: None,
            family_friendly: None,
            restriction: None,
            platform: None,
            live: None,
        }
    }

    /// Sets the direct video file URL.
    pub fn content_loc(mut self, value: impl Into<String>) -> Self {
        self.content_loc = Some(value.into());
        self
    }

    /// Sets the player URL.
    pub fn player_loc(mut self, value: impl Into<String>) -> Self {
        self.player_loc = Some(value.into());
        self
    }

    /// Sets the duration in seconds.
    pub fn duration(mut self, seconds: u32) -> Self {
        self.duration = Some(seconds);
        self
    }

    /// Sets the expiration date.
    pub fn expiration_date(mut self, value: impl Into<String>) -> Self {
        self.expiration_date = Some(value.into());
        self
    }

    /// Sets the rating.
    pub fn rating(mut self, value: f64) -> Self {
        self.rating = Some(value);
        self
    }

    /// Sets the view count.
    pub fn view_count(mut self, value: u64) -> Self {
        self.view_count = Some(value);
        self
    }

    /// Sets the publication date.
    pub fn publication_date(mut self, value: impl Into<String>) -> Self {
        self.publication_date = Some(value.into());
        self
    }

    /// Sets family-friendly status.
    pub fn family_friendly(mut self, value: bool) -> Self {
        self.family_friendly = Some(value);
        self
    }

    /// Sets the restriction value.
    pub fn restriction(mut self, value: impl Into<String>) -> Self {
        self.restriction = Some(value.into());
        self
    }

    /// Sets the platform value.
    pub fn platform(mut self, value: impl Into<String>) -> Self {
        self.platform = Some(value.into());
        self
    }

    /// Sets live-stream status.
    pub fn live(mut self, value: bool) -> Self {
        self.live = Some(value);
        self
    }
}

/// A Google News extension entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SitemapNews {
    /// Publication name.
    pub publication_name: String,
    /// Publication language code.
    pub publication_language: String,
    /// Publication date.
    pub publication_date: String,
    /// Article title.
    pub title: String,
    /// Optional keywords.
    pub keywords: Vec<String>,
}

impl SitemapNews {
    /// Creates a news entry.
    pub fn new(
        publication_name: impl Into<String>,
        publication_language: impl Into<String>,
        publication_date: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            publication_name: publication_name.into(),
            publication_language: publication_language.into(),
            publication_date: publication_date.into(),
            title: title.into(),
            keywords: Vec::new(),
        }
    }

    /// Replaces the keywords.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Appends a keyword.
    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keywords.push(keyword.into());
        self
    }
}

/// An `xhtml:link` alternate language reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SitemapAlternate {
    /// Language code or `x-default`.
    pub hreflang: String,
    /// Absolute target URL.
    pub href: String,
}

impl SitemapAlternate {
    /// Creates an alternate language reference.
    pub fn new(hreflang: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            hreflang: hreflang.into(),
            href: href.into(),
        }
    }

    /// Creates the `x-default` alternate reference.
    pub fn x_default(href: impl Into<String>) -> Self {
        Self::new("x-default", href)
    }
}

/// One URL entry in a sitemap.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SitemapUrl {
    /// Absolute page URL.
    pub loc: String,
    /// Last modification date.
    pub lastmod: Option<String>,
    /// Change frequency.
    pub changefreq: Option<ChangeFreq>,
    /// Priority clamped to `0.0..=1.0`.
    pub priority: Option<f64>,
    /// Image extensions.
    pub images: Vec<SitemapImage>,
    /// Video extensions.
    pub videos: Vec<SitemapVideo>,
    /// News extensions.
    pub news: Vec<SitemapNews>,
    /// Alternate language references.
    pub alternates: Vec<SitemapAlternate>,
    /// When true, the entry is excluded from generated XML.
    pub noindex: bool,
}

impl SitemapUrl {
    /// Creates a URL entry.
    pub fn new(loc: impl Into<String>) -> Self {
        Self {
            loc: loc.into(),
            lastmod: None,
            changefreq: None,
            priority: None,
            images: Vec::new(),
            videos: Vec::new(),
            news: Vec::new(),
            alternates: Vec::new(),
            noindex: false,
        }
    }

    /// Sets `lastmod`.
    pub fn lastmod(mut self, value: impl Into<String>) -> Self {
        self.lastmod = Some(value.into());
        self
    }

    /// Sets `changefreq`.
    pub fn changefreq(mut self, freq: ChangeFreq) -> Self {
        self.changefreq = Some(freq);
        self
    }

    /// Sets `priority`, clamping finite values to `0.0..=1.0`. Non-finite values
    /// are ignored here and rejected at render time if set directly.
    pub fn priority(mut self, value: f64) -> Self {
        if value.is_finite() {
            self.priority = Some(value.clamp(0.0, 1.0));
        }
        self
    }

    /// Appends an image extension.
    pub fn image(mut self, image: SitemapImage) -> Self {
        self.images.push(image);
        self
    }

    /// Appends a video extension.
    pub fn video(mut self, video: SitemapVideo) -> Self {
        self.videos.push(video);
        self
    }

    /// Appends a news extension.
    pub fn news(mut self, news: SitemapNews) -> Self {
        self.news.push(news);
        self
    }

    /// Appends an alternate language reference.
    pub fn alternate(mut self, alternate: SitemapAlternate) -> Self {
        self.alternates.push(alternate);
        self
    }

    /// Sets the `noindex` exclusion flag.
    pub fn noindex(mut self, noindex: bool) -> Self {
        self.noindex = noindex;
        self
    }

    /// Marks the entry as `noindex` so it is excluded from generated XML.
    pub fn exclude(mut self) -> Self {
        self.noindex = true;
        self
    }

    /// Builds a sitemap entry from a finalized document, returning `None` when
    /// the page is `noindex` or has no usable canonical URL.
    pub fn from_seo_document(document: &SeoDocument, base_url: &str) -> Option<Self> {
        if robots_noindex(&document.robots) || metas_noindex(&document.meta) {
            return None;
        }
        let raw_loc = document
            .canonical
            .as_deref()
            .or(document.open_graph.url.as_deref())
            .or(document.current_url.as_deref())?;
        let loc = resolve_http_url(raw_loc, base_url)?;
        let images = document
            .open_graph
            .images
            .iter()
            .filter_map(|image| {
                let loc = resolve_http_url(&image.url, base_url)?;
                Some(SitemapImage {
                    loc,
                    title: None,
                    caption: image.alt.clone(),
                    geo_location: None,
                    license: None,
                })
            })
            .collect();
        let alternates = document
            .hreflangs
            .iter()
            .filter_map(|hreflang| {
                let href = resolve_http_url(&hreflang.href, base_url)?;
                Some(SitemapAlternate::new(hreflang.locale.clone(), href))
            })
            .collect();
        Some(Self {
            loc,
            lastmod: clean(&document.dublin_core.date),
            changefreq: None,
            priority: None,
            images,
            videos: Vec::new(),
            news: Vec::new(),
            alternates,
            noindex: false,
        })
    }

    /// Builds a sitemap entry from a raw page layer, returning `None` when the
    /// page is `noindex` or has no usable canonical URL.
    pub fn from_seo_page(page: &SeoPage, base_url: &str) -> Option<Self> {
        if robots_noindex(&page.robots) || metas_noindex(&page.custom_meta) {
            return None;
        }
        let raw_loc = page
            .canonical
            .as_deref()
            .or(page.open_graph.url.as_deref())?;
        let loc = resolve_http_url(raw_loc, base_url)?;
        let images = page
            .open_graph
            .images
            .iter()
            .filter_map(|image| {
                let loc = resolve_http_url(&image.url, base_url)?;
                Some(SitemapImage {
                    loc,
                    title: None,
                    caption: image.alt.clone(),
                    geo_location: None,
                    license: None,
                })
            })
            .collect();
        let alternates = page
            .hreflangs
            .iter()
            .filter_map(|hreflang| {
                let href = resolve_http_url(&hreflang.href, base_url)?;
                Some(SitemapAlternate::new(hreflang.locale.clone(), href))
            })
            .collect();
        Some(Self {
            loc,
            lastmod: clean(&page.dublin_core.date),
            changefreq: None,
            priority: None,
            images,
            videos: Vec::new(),
            news: Vec::new(),
            alternates,
            noindex: false,
        })
    }

    fn merge_from(&mut self, later: SitemapUrl) {
        if let Some(value) = clean(&later.lastmod) {
            self.lastmod = Some(value);
        }
        if later.changefreq.is_some() {
            self.changefreq = later.changefreq;
        }
        if later.priority.is_some() {
            self.priority = later.priority;
        }
        self.noindex = self.noindex || later.noindex;

        for image in later.images {
            let key = image.loc.trim().to_ascii_lowercase();
            if let Some(existing) = self
                .images
                .iter_mut()
                .find(|item| item.loc.trim().to_ascii_lowercase() == key)
            {
                *existing = image;
            } else {
                self.images.push(image);
            }
        }
        for video in later.videos {
            let key = (
                video.thumbnail_loc.trim().to_ascii_lowercase(),
                video
                    .content_loc
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase(),
                video
                    .player_loc
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase(),
            );
            let position = self.videos.iter().position(|item| {
                (
                    item.thumbnail_loc.trim().to_ascii_lowercase(),
                    item.content_loc
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase(),
                    item.player_loc
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .to_ascii_lowercase(),
                ) == key
            });
            if let Some(position) = position {
                self.videos[position] = video;
            } else {
                self.videos.push(video);
            }
        }
        for news in later.news {
            let key = (
                news.publication_name.trim().to_ascii_lowercase(),
                news.title.trim().to_ascii_lowercase(),
                news.publication_date.trim().to_ascii_lowercase(),
            );
            let position = self.news.iter().position(|item| {
                (
                    item.publication_name.trim().to_ascii_lowercase(),
                    item.title.trim().to_ascii_lowercase(),
                    item.publication_date.trim().to_ascii_lowercase(),
                ) == key
            });
            if let Some(position) = position {
                self.news[position] = news;
            } else {
                self.news.push(news);
            }
        }
        for alternate in later.alternates {
            let language = alternate.hreflang.trim().to_ascii_lowercase();
            if let Some(existing) = self
                .alternates
                .iter_mut()
                .find(|item| item.hreflang.trim().to_ascii_lowercase() == language)
            {
                *existing = alternate;
            } else {
                self.alternates.push(alternate);
            }
        }
    }
}

/// A source of sitemap URLs, such as a model repository or the SEO layers.
pub trait SitemapSource: Send + Sync {
    /// Returns the sitemap entries for the given absolute base URL.
    fn sitemap_urls(&self, base_url: &str) -> Vec<SitemapUrl>;
}

/// A boxed, `Send` future returned by [`AsyncSitemapSource`].
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// An asynchronous source of sitemap URLs, such as a database-backed
/// repository.
pub trait AsyncSitemapSource: Send + Sync {
    /// Returns the sitemap entries for the given absolute base URL.
    fn sitemap_urls<'a>(&'a self, base_url: &'a str) -> BoxFuture<'a, Result<Vec<SitemapUrl>>>;
}

impl SitemapSource for SeoDocument {
    fn sitemap_urls(&self, base_url: &str) -> Vec<SitemapUrl> {
        SitemapUrl::from_seo_document(self, base_url)
            .into_iter()
            .collect()
    }
}

impl SitemapSource for SeoPage {
    fn sitemap_urls(&self, base_url: &str) -> Vec<SitemapUrl> {
        SitemapUrl::from_seo_page(self, base_url)
            .into_iter()
            .collect()
    }
}

/// Output of [`SitemapBuilder::render_chunks`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RenderedSitemaps {
    /// The `<sitemapindex>` XML when more than one file was produced.
    pub index: Option<String>,
    /// `(filename, xml)` pairs in file order.
    pub files: Vec<(String, String)>,
}

/// Builds, validates, deduplicates, and chunks XML sitemaps.
#[derive(Debug, Clone, PartialEq)]
pub struct SitemapBuilder {
    urls: Vec<SitemapUrl>,
    max_urls_per_file: usize,
    max_bytes_per_file: usize,
}

impl Default for SitemapBuilder {
    fn default() -> Self {
        Self {
            urls: Vec::new(),
            max_urls_per_file: DEFAULT_MAX_URLS_PER_FILE,
            max_bytes_per_file: DEFAULT_MAX_BYTES_PER_FILE,
        }
    }
}

impl SitemapBuilder {
    /// Creates an empty builder with protocol-sized defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a URL entry and returns `self`.
    pub fn with_url(mut self, url: SitemapUrl) -> Self {
        self.urls.push(url);
        self
    }

    /// Appends a URL entry in place.
    pub fn push(&mut self, url: SitemapUrl) {
        self.urls.push(url);
    }

    /// Appends every entry from a source.
    pub fn add_source<S: SitemapSource + ?Sized>(mut self, source: &S, base_url: &str) -> Self {
        self.urls.extend(source.sitemap_urls(base_url));
        self
    }

    /// The raw URL entries before deduplication and `noindex` filtering.
    pub fn urls(&self) -> &[SitemapUrl] {
        &self.urls
    }

    /// Returns whether no entries have been added.
    pub fn is_empty(&self) -> bool {
        self.urls.is_empty()
    }

    /// Sets the maximum URLs per generated file (minimum 1).
    pub fn max_urls_per_file(mut self, maximum: usize) -> Self {
        self.max_urls_per_file = maximum.max(1);
        self
    }

    /// Sets the maximum bytes per generated file (minimum 1).
    pub fn max_bytes_per_file(mut self, maximum: usize) -> Self {
        self.max_bytes_per_file = maximum.max(1);
        self
    }

    fn active_urls(&self) -> Vec<SitemapUrl> {
        dedupe_urls(
            self.urls
                .iter()
                .filter(|url| !url.noindex)
                .cloned()
                .collect(),
        )
    }

    /// Renders one `<urlset>` document.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidUrl`] for non-HTTP(S) or relative URLs, and
    /// [`Error::Sitemap`] for invalid video entries or non-finite priorities.
    pub fn render_single(&self) -> Result<String> {
        let urls = self.active_urls();
        let mut xml = String::from(URLSET_HEADER);
        for url in &urls {
            xml.push_str(&render_url_entry(url)?);
        }
        xml.push_str(URLSET_FOOTER);
        Ok(xml)
    }

    /// Splits entries into numbered files and builds a `<sitemapindex>` when
    /// more than one file is required.
    ///
    /// `filename_pattern` should contain `{n}`, replaced with the 1-based file
    /// number. `base_sitemap_url` is treated as a directory URL, or as the
    /// public sitemap file URL whose directory holds the chunk files.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidUrl`] for invalid URLs, and [`Error::Sitemap`]
    /// for invalid entries or duplicate filenames.
    pub fn render_chunks(
        &self,
        base_sitemap_url: &str,
        filename_pattern: &str,
    ) -> Result<RenderedSitemaps> {
        let urls = self.active_urls();
        let mut blocks: Vec<String> = Vec::with_capacity(urls.len());
        for url in &urls {
            blocks.push(render_url_entry(url)?);
        }

        let max_urls = self.max_urls_per_file.max(1);
        let max_bytes = self.max_bytes_per_file.max(1);
        let overhead = URLSET_HEADER.len() + URLSET_FOOTER.len();

        let mut chunks: Vec<Vec<String>> = Vec::new();
        let mut current: Vec<String> = Vec::new();
        let mut current_bytes = overhead;
        for block in blocks {
            if !current.is_empty()
                && (current.len() >= max_urls || current_bytes + block.len() > max_bytes)
            {
                chunks.push(std::mem::take(&mut current));
                current_bytes = overhead;
            }
            current_bytes += block.len();
            current.push(block);
        }
        if !current.is_empty() {
            chunks.push(current);
        }
        if chunks.is_empty() {
            chunks.push(Vec::new());
        }

        let mut files: Vec<(String, String)> = Vec::with_capacity(chunks.len());
        let mut seen: Vec<String> = Vec::with_capacity(chunks.len());
        for (index, chunk) in chunks.iter().enumerate() {
            let number = index + 1;
            let filename = filename_pattern.replace("{n}", &number.to_string());
            let filename = filename.trim().to_owned();
            if filename.is_empty() {
                return Err(Error::Sitemap("sitemap filename is empty".to_owned()));
            }
            if seen.contains(&filename) {
                return Err(Error::Sitemap(format!(
                    "sitemap filename pattern produced duplicate `{filename}`"
                )));
            }
            seen.push(filename.clone());
            let mut xml = String::from(URLSET_HEADER);
            for block in chunk {
                xml.push_str(block);
            }
            xml.push_str(URLSET_FOOTER);
            files.push((filename, xml));
        }

        let index = if files.len() > 1 {
            let mut xml = String::from(INDEX_HEADER);
            for (filename, _) in &files {
                let loc = join_sitemap_url(base_sitemap_url, filename);
                validate_http_url(&loc)?;
                xml.push_str("  <sitemap>\n");
                push_element(&mut xml, "    ", "loc", &loc);
                xml.push_str("  </sitemap>\n");
            }
            xml.push_str(INDEX_FOOTER);
            Some(xml)
        } else {
            None
        };

        Ok(RenderedSitemaps { index, files })
    }
}

/// Escapes text for XML text nodes and attributes, and strips characters that
/// are forbidden in XML 1.0.
pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if (ch.is_control() && !matches!(ch, '\t' | '\n' | '\r'))
            || matches!(ch, '\u{FFFE}' | '\u{FFFF}')
        {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn validate_http_url(value: &str) -> Result<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(Error::InvalidUrl {
            value: value.to_owned(),
            reason: "URL is empty".to_owned(),
        });
    }
    let url = Url::parse(trimmed).map_err(|error| Error::InvalidUrl {
        value: value.to_owned(),
        reason: error.to_string(),
    })?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::InvalidUrl {
            value: value.to_owned(),
            reason: "sitemap URLs must use http or https".to_owned(),
        });
    }
    if url.host_str().is_none() {
        return Err(Error::InvalidUrl {
            value: value.to_owned(),
            reason: "URL has no host".to_owned(),
        });
    }
    Ok(())
}

fn resolve_http_url(value: &str, base_url: &str) -> Option<String> {
    let resolved = crate::resolve_url(value, Some(base_url)).ok()?;
    validate_http_url(&resolved).ok()?;
    Some(resolved)
}

fn clean(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn robots_noindex(robots: &[RobotsDirective]) -> bool {
    robots.iter().any(RobotsDirective::is_noindex)
}

fn metas_noindex(metas: &[MetaTag]) -> bool {
    metas.iter().any(|meta| {
        meta.attribute == MetaAttribute::Name
            && meta.name.eq_ignore_ascii_case("robots")
            && meta.content.split(',').any(|token| {
                matches!(
                    token.trim().to_ascii_lowercase().as_str(),
                    "noindex" | "none"
                )
            })
    })
}

pub(crate) fn dedupe_urls(urls: Vec<SitemapUrl>) -> Vec<SitemapUrl> {
    let mut out: Vec<SitemapUrl> = Vec::new();
    let mut index: IndexMap<String, usize> = IndexMap::new();
    for url in urls {
        let key = url.loc.trim().to_owned();
        if let Some(&position) = index.get(&key) {
            out[position].merge_from(url);
        } else {
            index.insert(key, out.len());
            out.push(url);
        }
    }
    out
}

fn render_url_entry(url: &SitemapUrl) -> Result<String> {
    validate_http_url(&url.loc)?;
    let loc = url.loc.trim();
    let mut xml = String::new();
    xml.push_str("  <url>\n");
    push_element(&mut xml, "    ", "loc", loc);

    for alternate in &url.alternates {
        let href = alternate.href.trim();
        validate_http_url(href)?;
        let hreflang = alternate.hreflang.trim();
        if hreflang.is_empty() {
            return Err(Error::Sitemap(format!(
                "alternate link for `{loc}` has an empty hreflang"
            )));
        }
        xml.push_str(&format!(
            "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\" />\n",
            escape_xml(hreflang),
            escape_xml(href)
        ));
    }

    if let Some(lastmod) = url
        .lastmod
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        push_element(&mut xml, "    ", "lastmod", lastmod);
    }
    if let Some(freq) = url.changefreq {
        push_element(&mut xml, "    ", "changefreq", freq.as_str());
    }
    if let Some(priority) = url.priority {
        if !priority.is_finite() {
            return Err(Error::Sitemap(format!(
                "priority for `{loc}` must be finite"
            )));
        }
        push_element(
            &mut xml,
            "    ",
            "priority",
            &format!("{:.1}", priority.clamp(0.0, 1.0)),
        );
    }

    for image in &url.images {
        let image_loc = image.loc.trim();
        validate_http_url(image_loc)?;
        xml.push_str("    <image:image>\n");
        push_element(&mut xml, "      ", "image:loc", image_loc);
        if let Some(title) = image
            .title
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "image:title", title);
        }
        if let Some(caption) = image
            .caption
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "image:caption", caption);
        }
        if let Some(geo) = image
            .geo_location
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "image:geo_location", geo);
        }
        if let Some(license) = image
            .license
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            validate_http_url(license)?;
            push_element(&mut xml, "      ", "image:license", license);
        }
        xml.push_str("    </image:image>\n");
    }

    for video in &url.videos {
        let thumbnail = video.thumbnail_loc.trim();
        validate_http_url(thumbnail)?;
        let title = video.title.trim();
        let description = video.description.trim();
        if title.is_empty() || description.is_empty() {
            return Err(Error::Sitemap(format!(
                "video for `{loc}` requires a non-empty title and description"
            )));
        }
        let content = video
            .content_loc
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        let player = video
            .player_loc
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if content.is_none() && player.is_none() {
            return Err(Error::Sitemap(format!(
                "video for `{loc}` requires content_loc or player_loc"
            )));
        }
        if let Some(content) = content {
            validate_http_url(content)?;
        }
        if let Some(player) = player {
            validate_http_url(player)?;
        }
        xml.push_str("    <video:video>\n");
        push_element(&mut xml, "      ", "video:thumbnail_loc", thumbnail);
        push_element(&mut xml, "      ", "video:title", title);
        push_element(&mut xml, "      ", "video:description", description);
        if let Some(content) = content {
            push_element(&mut xml, "      ", "video:content_loc", content);
        }
        if let Some(player) = player {
            push_element(&mut xml, "      ", "video:player_loc", player);
        }
        if let Some(duration) = video.duration {
            push_element(&mut xml, "      ", "video:duration", &duration.to_string());
        }
        if let Some(value) = video
            .expiration_date
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "video:expiration_date", value);
        }
        if let Some(rating) = video.rating {
            if !rating.is_finite() {
                return Err(Error::Sitemap(format!(
                    "video rating for `{loc}` must be finite"
                )));
            }
            push_element(&mut xml, "      ", "video:rating", &format!("{rating:.1}"));
        }
        if let Some(view_count) = video.view_count {
            push_element(
                &mut xml,
                "      ",
                "video:view_count",
                &view_count.to_string(),
            );
        }
        if let Some(value) = video
            .publication_date
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "video:publication_date", value);
        }
        if let Some(family_friendly) = video.family_friendly {
            push_element(
                &mut xml,
                "      ",
                "video:family_friendly",
                if family_friendly { "yes" } else { "no" },
            );
        }
        if let Some(value) = video
            .restriction
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "video:restriction", value);
        }
        if let Some(value) = video
            .platform
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            push_element(&mut xml, "      ", "video:platform", value);
        }
        if let Some(live) = video.live {
            push_element(
                &mut xml,
                "      ",
                "video:live",
                if live { "yes" } else { "no" },
            );
        }
        xml.push_str("    </video:video>\n");
    }

    for news in &url.news {
        let name = news.publication_name.trim();
        let language = news.publication_language.trim();
        let date = news.publication_date.trim();
        let title = news.title.trim();
        if name.is_empty() || language.is_empty() || date.is_empty() || title.is_empty() {
            return Err(Error::Sitemap(format!(
                "news entry for `{loc}` requires publication_name, publication_language, publication_date, and title"
            )));
        }
        xml.push_str("    <news:news>\n");
        xml.push_str("      <news:publication>\n");
        push_element(&mut xml, "        ", "news:name", name);
        push_element(&mut xml, "        ", "news:language", language);
        xml.push_str("      </news:publication>\n");
        push_element(&mut xml, "      ", "news:publication_date", date);
        push_element(&mut xml, "      ", "news:title", title);
        let keywords: Vec<&str> = news
            .keywords
            .iter()
            .map(|keyword| keyword.trim())
            .filter(|keyword| !keyword.is_empty())
            .collect();
        if !keywords.is_empty() {
            push_element(&mut xml, "      ", "news:keywords", &keywords.join(", "));
        }
        xml.push_str("    </news:news>\n");
    }

    xml.push_str("  </url>\n");
    Ok(xml)
}

fn push_element(xml: &mut String, indent: &str, name: &str, value: &str) {
    xml.push_str(indent);
    xml.push('<');
    xml.push_str(name);
    xml.push('>');
    xml.push_str(&escape_xml(value));
    xml.push_str("</");
    xml.push_str(name);
    xml.push_str(">\n");
}

fn join_sitemap_url(base_sitemap_url: &str, filename: &str) -> String {
    let base = base_sitemap_url.trim();
    if base.ends_with(".xml") {
        if let Some(position) = base.rfind('/') {
            return format!("{}/{}", &base[..position], filename.trim_start_matches('/'));
        }
        return filename.to_owned();
    }
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        filename.trim_start_matches('/')
    )
}
