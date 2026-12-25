//! Bridge to the `spatie-laravel-sitemap` crate (`spatie_sitemap`).
//!
//! Converts this crate's [`SitemapUrl`], [`SitemapBuilder`], [`SeoPage`], and
//! [`SeoDocument`] values into `spatie_sitemap::tags::Url` and
//! `spatie_sitemap::Sitemap`, and registers sitemap URLs on a [`RobotsPolicy`].

use chrono::{DateTime, FixedOffset, NaiveDate};
use spatie_sitemap::Sitemap as SpatieSitemap;
use spatie_sitemap::tags::{self as spatie_tags, VideoLocation};

use super::{
    ChangeFreq, SitemapBuilder, SitemapImage, SitemapNews, SitemapUrl, SitemapVideo, dedupe_urls,
    validate_http_url,
};
use crate::document::{SeoDocument, SeoPage};
use crate::error::{Error, Result};
use crate::robots::RobotsPolicy;

/// Converts one sitemap entry into a `spatie_sitemap` URL tag.
///
/// Returns `Ok(None)` for `noindex` entries so they never enter the generated
/// sitemap.
///
/// # Errors
///
/// Returns [`Error::InvalidUrl`] for invalid URLs, and [`Error::Sitemap`] for
/// malformed dates, non-finite priorities, or videos without a location.
pub fn to_spatie_url(url: &SitemapUrl) -> Result<Option<spatie_tags::Url>> {
    if url.noindex {
        return Ok(None);
    }
    let loc = url.loc.trim();
    validate_http_url(loc)?;
    let mut tag = spatie_tags::Url::new(loc);

    if let Some(lastmod) = url
        .lastmod
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        tag = tag.set_last_modification_date(parse_date(lastmod)?);
    }
    if let Some(freq) = url.changefreq {
        tag = tag.set_change_frequency(map_change_freq(freq));
    }
    if let Some(priority) = url.priority {
        if !priority.is_finite() {
            return Err(Error::Sitemap(format!(
                "priority for `{loc}` must be finite"
            )));
        }
        tag = tag.set_priority(priority.clamp(0.0, 1.0));
    }
    for alternate in &url.alternates {
        let href = alternate.href.trim();
        validate_http_url(href)?;
        let hreflang = alternate.hreflang.trim();
        if hreflang.is_empty() {
            return Err(Error::Sitemap(format!(
                "alternate link for `{loc}` has an empty hreflang"
            )));
        }
        tag = tag.add_alternate(href, hreflang);
    }
    for image in &url.images {
        tag = tag.add_image(to_spatie_image(image)?);
    }
    for video in &url.videos {
        tag = tag.add_video(to_spatie_video(video, loc)?);
    }
    for news in &url.news {
        tag = tag.add_news(to_spatie_news(news, loc)?);
    }

    Ok(Some(tag))
}

/// Converts a slice of sitemap entries into a `spatie_sitemap::Sitemap`.
///
/// Entries are deduplicated by `loc` first and `noindex` entries are skipped.
///
/// # Errors
///
/// Returns [`Error::Sitemap`] when `base_url` is not a valid HTTP(S) base URL,
/// or any conversion error from [`to_spatie_url`].
pub fn spatie_sitemap_from_urls(base_url: &str, urls: &[SitemapUrl]) -> Result<SpatieSitemap> {
    let mut sitemap = SpatieSitemap::new(base_url).map_err(map_spatie_error)?;
    for url in dedupe_urls(urls.to_vec()) {
        if let Some(tag) = to_spatie_url(&url)? {
            sitemap.add(tag);
        }
    }
    Ok(sitemap)
}

/// Converts a [`SitemapBuilder`] into a `spatie_sitemap::Sitemap`.
///
/// # Errors
///
/// Returns [`Error::Sitemap`] when `base_url` is invalid, or any conversion
/// error from [`to_spatie_url`].
pub fn spatie_sitemap_from_builder(
    builder: &SitemapBuilder,
    base_url: &str,
) -> Result<SpatieSitemap> {
    spatie_sitemap_from_urls(base_url, builder.urls())
}

/// Converts a [`SeoPage`] into a `spatie_sitemap::Sitemap`.
///
/// Returns `Ok(None)` when the page is `noindex` or has no canonical URL.
///
/// # Errors
///
/// Returns conversion errors from [`spatie_sitemap_from_urls`].
pub fn page_to_spatie_sitemap(page: &SeoPage, base_url: &str) -> Result<Option<SpatieSitemap>> {
    let Some(url) = SitemapUrl::from_seo_page(page, base_url) else {
        return Ok(None);
    };
    Ok(Some(spatie_sitemap_from_urls(base_url, &[url])?))
}

/// Converts a [`SeoDocument`] into a `spatie_sitemap::Sitemap`.
///
/// Returns `Ok(None)` when the document is `noindex` or has no canonical URL.
///
/// # Errors
///
/// Returns conversion errors from [`spatie_sitemap_from_urls`].
pub fn document_to_spatie_sitemap(
    document: &SeoDocument,
    base_url: &str,
) -> Result<Option<SpatieSitemap>> {
    let Some(url) = SitemapUrl::from_seo_document(document, base_url) else {
        return Ok(None);
    };
    Ok(Some(spatie_sitemap_from_urls(base_url, &[url])?))
}

/// Registers a sitemap URL in a [`RobotsPolicy`].
pub fn register_sitemap_url(policy: &mut RobotsPolicy, url: impl Into<String>) {
    policy.add_sitemap(url);
}

/// Registers several sitemap URLs in a [`RobotsPolicy`].
pub fn register_sitemap_urls(
    policy: &mut RobotsPolicy,
    urls: impl IntoIterator<Item = impl Into<String>>,
) {
    for url in urls {
        policy.add_sitemap(url);
    }
}

fn to_spatie_image(image: &SitemapImage) -> Result<spatie_tags::Image> {
    let loc = image.loc.trim();
    validate_http_url(loc)?;
    let mut out = spatie_tags::Image::new(loc);
    if let Some(title) = image
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        out = out.set_title(title);
    }
    if let Some(caption) = image
        .caption
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        out = out.set_caption(caption);
    }
    if let Some(geo) = image
        .geo_location
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        out = out.set_geo_location(geo);
    }
    if let Some(license) = image
        .license
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        validate_http_url(license)?;
        out = out.set_license(license);
    }
    Ok(out)
}

fn to_spatie_video(video: &SitemapVideo, page_loc: &str) -> Result<spatie_tags::Video> {
    let thumbnail = video.thumbnail_loc.trim();
    validate_http_url(thumbnail)?;
    let title = video.title.trim();
    let description = video.description.trim();
    if title.is_empty() || description.is_empty() {
        return Err(Error::Sitemap(format!(
            "video for `{page_loc}` requires a non-empty title and description"
        )));
    }
    let content = video
        .content_loc
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let player = video
        .player_loc
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let location = match (content, player) {
        (Some(content), Some(player)) => {
            validate_http_url(content)?;
            validate_http_url(player)?;
            VideoLocation::Both {
                content: content.to_owned(),
                player: player.to_owned(),
            }
        }
        (Some(content), None) => {
            validate_http_url(content)?;
            VideoLocation::Content(content.to_owned())
        }
        (None, Some(player)) => {
            validate_http_url(player)?;
            VideoLocation::Player(player.to_owned())
        }
        (None, None) => {
            return Err(Error::Sitemap(format!(
                "video for `{page_loc}` requires content_loc or player_loc"
            )));
        }
    };

    let mut out = spatie_tags::Video::new(thumbnail, title, description, location);
    let mut options = spatie_tags::Options::new();
    if let Some(duration) = video.duration {
        options.insert("duration".to_owned(), duration.to_string());
    }
    if let Some(value) = clean(video.expiration_date.as_deref()) {
        options.insert("expiration_date".to_owned(), value.to_owned());
    }
    if let Some(rating) = video.rating {
        if !rating.is_finite() {
            return Err(Error::Sitemap(format!(
                "video rating for `{page_loc}` must be finite"
            )));
        }
        options.insert("rating".to_owned(), format!("{rating:.1}"));
    }
    if let Some(view_count) = video.view_count {
        options.insert("view_count".to_owned(), view_count.to_string());
    }
    if let Some(value) = clean(video.publication_date.as_deref()) {
        options.insert("publication_date".to_owned(), value.to_owned());
    }
    if let Some(family_friendly) = video.family_friendly {
        options.insert(
            "family_friendly".to_owned(),
            if family_friendly { "yes" } else { "no" }.to_owned(),
        );
    }
    if let Some(value) = clean(video.restriction.as_deref()) {
        options.insert("restriction".to_owned(), value.to_owned());
    }
    if let Some(value) = clean(video.platform.as_deref()) {
        options.insert("platform".to_owned(), value.to_owned());
    }
    if let Some(live) = video.live {
        options.insert(
            "live".to_owned(),
            if live { "yes" } else { "no" }.to_owned(),
        );
    }
    if !options.is_empty() {
        out = out.set_options(options);
    }
    Ok(out)
}

fn to_spatie_news(news: &SitemapNews, page_loc: &str) -> Result<spatie_tags::News> {
    let name = news.publication_name.trim();
    let language = news.publication_language.trim();
    let date = news.publication_date.trim();
    let title = news.title.trim();
    if name.is_empty() || language.is_empty() || date.is_empty() || title.is_empty() {
        return Err(Error::Sitemap(format!(
            "news entry for `{page_loc}` requires publication_name, publication_language, publication_date, and title"
        )));
    }
    let date = parse_date(date)?;
    let mut out = spatie_tags::News::new(name, language, title, date);
    let keywords: Vec<&str> = news
        .keywords
        .iter()
        .map(|keyword| keyword.trim())
        .filter(|keyword| !keyword.is_empty())
        .collect();
    if !keywords.is_empty() {
        let mut options = spatie_tags::Options::new();
        options.insert("keywords".to_owned(), keywords.join(", "));
        out = out.set_options(options);
    }
    Ok(out)
}

fn parse_date(value: &str) -> Result<DateTime<FixedOffset>> {
    if let Ok(date) = DateTime::parse_from_rfc3339(value) {
        return Ok(date.fixed_offset());
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        && let Some(datetime) = date.and_hms_opt(0, 0, 0)
    {
        return Ok(datetime.and_utc().fixed_offset());
    }
    Err(Error::Sitemap(format!(
        "invalid date `{value}`; expected RFC 3339 or YYYY-MM-DD"
    )))
}

fn map_change_freq(freq: ChangeFreq) -> spatie_tags::ChangeFrequency {
    match freq {
        ChangeFreq::Always => spatie_tags::ChangeFrequency::Always,
        ChangeFreq::Hourly => spatie_tags::ChangeFrequency::Hourly,
        ChangeFreq::Daily => spatie_tags::ChangeFrequency::Daily,
        ChangeFreq::Weekly => spatie_tags::ChangeFrequency::Weekly,
        ChangeFreq::Monthly => spatie_tags::ChangeFrequency::Monthly,
        ChangeFreq::Yearly => spatie_tags::ChangeFrequency::Yearly,
        ChangeFreq::Never => spatie_tags::ChangeFrequency::Never,
    }
}

fn map_spatie_error(error: spatie_sitemap::Error) -> Error {
    Error::Sitemap(error.to_string())
}

fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}
