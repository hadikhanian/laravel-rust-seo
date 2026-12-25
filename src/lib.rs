//! Two-layer SEO metadata for Laravel for Rust.
//!
//! # Two layers
//!
//! - **Layer 1** ([`SeoConfig`]) holds site-wide defaults: base URL, title
//!   template, canonical policy, robots, verification tokens, Open Graph,
//!   Twitter/X cards, error page defaults, and opt-in service toggles.
//! - **Layer 2** ([`SeoPage`], [`Seoable`]) describes page, route, or model
//!   metadata. Higher layers override lower ones.
//!
//! [`SeoDocument::build`] starts a builder; `.merge(page)` and `.merge_model(&model)`
//! add layers; `.finalize()` produces a [`SeoDocument`].
//!
//! # Deduplication and normalization
//!
//! Finalizing keeps a single title, a single normalized canonical URL (tracking
//! parameters stripped and relative URLs resolved against the base URL), single
//! `prev`/`next` links, and deduplicates `<meta>` tags by
//! `(attribute, name, media)` and `<link>` tags by
//! `(rel, hreflang, type, sizes, href)`. Open Graph images, videos, and audios
//! are deduplicated by resolved URL, keeping the richest metadata. Empty values
//! are dropped and tags render in a deterministic order.
//!
//! # Multi-frontend rendering
//!
//! - [`SeoDocument::render_html`] emits escaped `<title>`, `<meta>`, and `<link>` tags.
//! - [`SeoDocument::to_payload`] returns a serializable [`SeoPayload`] for Vue, React,
//!   or APIs.
//! - [`SeoDocument::http_headers`] returns `X-Robots-Tag` and canonical `Link`
//!   headers.
//! - [`SeoDocument::into_head`], `TryFrom<&SeoDocument> for laravel::head::Head`, and
//!   [`SeoDocument::apply`] integrate with `laravel::head`.
//!
//! # Example
//!
//! ```
//! use laravel_seo::{SeoConfig, SeoContext, SeoDocument, SeoPage};
//!
//! let config = SeoConfig::new("Example")
//!     .base_url("https://example.com")
//!     .try_title_template("%s | Example")
//!     .expect("valid template");
//! let ctx = SeoContext::new("/about?utm_source=news");
//!
//! let doc = SeoDocument::build(&config, &ctx)
//!     .merge(
//!         SeoPage::new()
//!             .title("About")
//!             .description("Who we are.")
//!             .canonical("/about"),
//!     )
//!     .finalize();
//!
//! assert_eq!(doc.canonical.as_deref(), Some("https://example.com/about"));
//! assert!(doc.render_html().contains("<title>About | Example</title>"));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "agent-skills")]
pub mod agent_skills;
#[cfg(feature = "ard")]
pub mod ard;
pub mod config;
pub mod console;
pub mod diagnostics;
pub mod document;
pub mod error;
#[cfg(feature = "indexnow")]
pub mod indexnow;
#[cfg(feature = "llms")]
pub mod llms;
pub mod meta;
pub mod open_graph;
pub mod provider;
pub mod render;
pub mod robots;
pub mod schema;
#[cfg(feature = "sitemap")]
pub mod sitemap;
pub mod twitter;
#[cfg(feature = "webmcp")]
pub mod webmcp;

#[cfg(feature = "agent-skills")]
pub use agent_skills::{
    AGENT_SKILLS_INDEX_PATH, AGENT_SKILLS_SCHEMA, AgentSkill, AgentSkillsIndex, SkillIndexEntry,
    SkillSlug, SkillType,
};
#[cfg(feature = "ard")]
pub use ard::{
    AI_CATALOG_PATH, ARD_PATH, ARD_SPEC_VERSION, ArdCatalog, ArdEntry, ArdHost, ArdTrustManifest,
    validate_urn,
};
pub use config::{
    CanonicalPolicy, ErrorPageConfig, ErrorPagesConfig, OptionalServicesConfig, SeoConfig,
    TitleTemplate, VerificationConfig, resolve_url,
};
pub use console::register_commands;
pub use diagnostics::{Diagnostic, SeoAudit, Severity};
pub use document::{SeoContext, SeoDocument, SeoDocumentBuilder, SeoPage, Seoable};
pub use error::{Error, Result};
#[cfg(feature = "indexnow")]
pub use indexnow::{
    INDEXNOW_ENDPOINT, INDEXNOW_MAX_URLS, IndexNowClient, IndexNowConfig, IndexNowFake,
    IndexNowRecord, IndexNowResponse, IndexNowSubmission, IndexNowTransport,
    LaravelIndexNowTransport,
};
#[cfg(feature = "llms")]
pub use llms::{
    LLMS_FULL_TXT_PATH, LLMS_TXT_PATH, LlmsLink, LlmsSection, LlmsTxt, MarkdownResponse,
};
pub use meta::{
    BotDirectives, DublinCore, FeedKind, FeedLink, GeoMeta, Hreflang, IconLink, ImagePreview,
    LinkTag, MetaAttribute, MetaTag, PaginationLinks, ReferrerPolicy, ResourceHint,
    ResourceHintKind, RobotsDirective, ThemeColor,
};
pub use open_graph::{
    OgArticle, OgAudio, OgBook, OgBusiness, OgImage, OgMedia, OgMusic, OgPlace, OgProduct,
    OgProfile, OgType, OgVideo, OgVideoDetails, OpenGraph,
};
pub use provider::{RegistersSeo, SeoRegistry, SeoServiceProvider};
pub use render::{
    PayloadAttribute, PayloadHeader, PayloadLink, PayloadMeta, REQUEST_HEADERS_CONTEXT_KEY,
    SeoPayload, escape_html,
};
pub use robots::{
    BotCategory, BotInfo, BotRegistry, ContentSignal, ContentUsage, RobotsPolicy, RobotsPreset,
    RobotsRule,
};
pub use schema::{
    CustomNode, IdRef, JsonLdMode, JsonLdSchema, Node, SCHEMA_CONTEXT, SchemaGraph, SchemaNode,
    escape_json_ld, prune_value,
};
#[cfg(feature = "sitemap")]
pub use sitemap::{
    AsyncSitemapSource, BoxFuture, ChangeFreq, RenderedSitemaps, SitemapAlternate, SitemapBuilder,
    SitemapImage, SitemapNews, SitemapSource, SitemapUrl, SitemapVideo, escape_xml,
};
pub use twitter::{TwitterApp, TwitterAppTarget, TwitterCard, TwitterCardKind, TwitterPlayer};
#[cfg(feature = "webmcp")]
pub use webmcp::{ToolAnnotations, WEBMCP_PATH, WebMcpManifest, WebMcpRegistry, WebMcpTool};
