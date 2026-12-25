# laravel-rust-seo
**English** · [فارسی](https://github.com/hadikhanian/laravel-rust-seo/blob/main/README.fa.md)

[![CI](https://github.com/hadikhanian/laravel-rust-seo/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-seo/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-seo.svg)](https://crates.io/crates/laravel-rust-seo)
[![docs.rs](https://docs.rs/laravel-rust-seo/badge.svg)](https://docs.rs/laravel-rust-seo)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-seo/blob/main/Cargo.toml)

`laravel-rust-seo` is a two-layer SEO, structured-data, crawler-policy, sitemap, and AI-discovery toolkit for applications built with [Laravel for Rust](https://laravel.com/rust). It produces one canonical document and renders it for server-side views, Inertia, JSON APIs, plain HTML, HTTP headers, and `laravel::head::Head`.

**Security and safety guarantees.** The crate is `#![forbid(unsafe_code)]`. Every HTML attribute and `<title>` value is escaped, every XML sitemap tag and attribute follows XML 1.0 escaping, JSON-LD `<script>` output neutralizes `</` as `<\/`, and WebMCP registration scripts escape CSP nonces with the same HTML escaper. Request and untrusted input paths avoid `.unwrap()` and `.expect()`. Every optional route, middleware, and discovery document is strictly opt-in: `SeoServiceProvider` exposes zero SEO routes by default. Output is framework-agnostic: the same `SeoDocument` feeds `laravel::head`, a serializable `SeoPayload`, raw HTML, and HTTP headers.

`laravel-rust-seo` has two layers. **Layer 1** (`SeoConfig`) holds site-wide defaults: title template, description, canonical policy, robots, verifications, Open Graph, Twitter/X Cards, JSON-LD defaults, and optional service toggles. **Layer 2** (`SeoPage` and the `Seoable` trait) describes a page, route, or model. `SeoDocument` merges the layers, deduplicates tags, normalizes URLs, and renders the same document for server-side views, Inertia, JSON APIs, plain HTML, and `laravel::head::Head`.

## Install

```bash
cargo add laravel-rust-seo
```

Enable optional features as needed:

```bash
cargo add laravel-rust-seo --features sitemap,ai-discovery,indexnow
cargo add laravel-rust-seo --features full
```

`Cargo.toml` is the source of truth for the framework dependency version. The crate uses Rust edition 2024 and MSRV 1.99.

| Feature | Provides |
|---|---|
| `sitemap` | `SitemapBuilder`, XML escaping, chunking, `<sitemapindex>`, `SitemapSource`, `AsyncSitemapSource` |
| `spatie-sitemap` | `sitemap` plus the `spatie-laravel-sitemap` bridge in `sitemap::spatie` |
| `ard` | ARD v1.0 catalog, URN validation, CORS responses, `Agentmap:` helper |
| `agent-skills` | Agent Skills Discovery v0.2.0, `SKILL.md`, SHA-256 digests |
| `webmcp` | WebMCP tool registry, manifest, declarative form attributes, browser snippet |
| `llms` | `llms.txt`, `llms-full.txt`, `Accept: text/markdown` helpers |
| `indexnow` | IndexNow validation, batching, GET builder, transport trait and fake |
| `ai-discovery` | `ard`, `agent-skills`, `webmcp`, `llms` |
| `full` | `sitemap`, `ai-discovery`, `indexnow` |

## Standards & Specifications

| Area | Standard / specification | Reference |
|---|---|---|
| HTML & linking | WHATWG HTML Living Standard; RFC 6596 (`rel="canonical"`); RFC 8288 (`Link` HTTP header); BCP 47 `hreflang` with `x-default` | [WHATWG HTML](https://html.spec.whatwg.org/), [RFC 6596](https://www.rfc-editor.org/rfc/rfc6596), [RFC 8288](https://www.rfc-editor.org/rfc/rfc8288), [BCP 47](https://www.rfc-editor.org/rfc/bcp/bcp47.txt) |
| Crawler meta | Google Search Central robots meta tag and `X-Robots-Tag`; Bing Webmaster Guidelines | [Google Robots Meta](https://developers.google.com/search/docs/crawling-indexing/robots-meta-tag), [Bing Guidelines](https://www.bing.com/webmasters/help/webmasters-guidelines-30fba23a) |
| Social previews | Open Graph Protocol across all object verticals; X / Twitter Cards | [ogp.me](https://ogp.me/), [X Cards](https://developer.x.com/en/docs/twitter-for-websites/cards/overview/abouts-cards) |
| Structured data | W3C JSON-LD 1.1; Schema.org unified `@graph` with `@id` cross-linking; Google Search Central Structured Data Gallery and 2025-2026 rich-result deprecation advisories; `SpeakableSpecification`, `DefinedTerm` and `DefinedTermSet` | [JSON-LD 1.1](https://www.w3.org/TR/json-ld11/), [Schema.org](https://schema.org/), [Google Structured Data](https://developers.google.com/search/docs/appearance/structured-data/search-gallery) |
| Robots & AI crawlers | RFC 9309; OpenAI crawlers (`GPTBot`, `OAI-SearchBot`, `ChatGPT-User`); Google crawlers and `Google-Extended`; Anthropic (`ClaudeBot`, `Claude-SearchBot`, `Claude-User`); Perplexity (`PerplexityBot`, `Perplexity-User`); Cloudflare Content Signals; IETF `aipref` / `Content-Usage` | [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309), [OpenAI Bots](https://platform.openai.com/docs/bots), [Google Crawlers](https://developers.google.com/search/docs/crawling-indexing/overview-google-crawlers), [Content Signals](https://contentsignals.org/), [IETF aipref](https://datatracker.ietf.org/wg/aipref/documents/) |
| Sitemaps | Sitemaps XML Protocol 0.9 (50,000 URL / 50 MB limits); Google Image, Video, News, and `xhtml:link` hreflang extensions | [Sitemaps Protocol](https://www.sitemaps.org/protocol.html), [Google Sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview) |
| ARD | ARD v1.0 (`/.well-known/ard.json`, legacy `/.well-known/ai-catalog.json`, RFC 8615, `Agentmap:`, `<link rel="ard">`, `urn:air:`) | [Agentic Resource Discovery](https://agenticresourcediscovery.org/), [RFC 8615](https://www.rfc-editor.org/rfc/rfc8615) |
| Agent Skills | Agent Skills Discovery v0.2.0 (`/.well-known/agent-skills/index.json`, `SKILL.md`, SHA-256 `digest`) | [agentskills.io](https://agentskills.io/), [Discovery Schema](https://schemas.agentskills.io/discovery/0.2.0/schema.json) |
| WebMCP | `document.modelContext.registerTool` with `navigator.modelContext.registerTool` fallback, CSP nonce support, declarative form attributes | [webmcp.org](https://webmcp.org/) |
| LLM discovery | `llms.txt`; HTTP Markdown content negotiation (`Accept: text/markdown`, `Vary: Accept`, `x-markdown-tokens`) | [llmstxt.org](https://llmstxt.org/) |
| IndexNow | IndexNow single GET and bulk POST (10,000 URL batching; Bing, Yandex, Naver, Seznam) | [IndexNow Documentation](https://www.indexnow.org/documentation) |

## Quick start: Layer 1

Register `SeoServiceProvider` and adjust `SeoConfig` in the application builder. Optional routes and middleware stay off until their toggle in `seo.services` is set.

```rust
use laravel::Application;
use laravel_seo::{RegistersSeo, SeoConfig, SeoServiceProvider};

let app = Application::configure()
    .with_providers(|providers| providers.add(SeoServiceProvider))
    .with_config(|config, _| {
        let seo = config.section_mut::<SeoConfig>();
        seo.site_name = "Example".into();
        seo.base_url = Some("https://example.com".into());
        seo.title_template =
            laravel_seo::TitleTemplate::parse("%s | Example").ok();
        seo.default_description = Some("Build something great.".into());
        seo.default_robots = vec![
            laravel_seo::RobotsDirective::Index,
            laravel_seo::RobotsDirective::Follow,
        ];
        seo.services.robots_route = true;
    })
    .with_services(|app| {
        app.seo()
            .allow("*", "/public")
            .disallow("*", "/private")
            .sitemap("https://example.com/sitemap.xml");
    })
    .create();
```

Other packages and application code extend the shared `SeoRegistry` through `RegistersSeo` (`app.seo()`). Registrations are kept in the container and read per request, never in shared mutable request state.

**Registration timing.** In `laravel-rust`, `.with_config(...)` runs before `ServiceProvider::register()`, while `.with_services(...)` runs after it. Route toggles in `seo.services` and initial `laravel::head` defaults are read during `register()`. Use `.with_config(...)` or register `SeoServiceProvider::new(seo_config)` (also available as `SeoServiceProvider::configured(seo_config)`) to control route activation and initial head defaults. `app.seo().configure(...)` inside `.with_services(...)` customizes request-time `effective_config()` values only, after routes and head defaults are already wired.

`SeoRegistry` caches effective config, `robots.txt`, ARD JSON, WebMCP JSON, the agent skills index (with precomputed `SKILL.md` bytes and SHA-256 digests), and `llms.txt` output in shared `OnceLock` snapshots. Clones share the warm cache; every mutation resets it. `SeoConfig::from_env(&env)` reads `SEO_*` variables (including `SEO_SITE_NAME`, `SEO_BASE_URL`, `SEO_TITLE_TEMPLATE`, `SEO_DEFAULT_DESCRIPTION`, `SEO_ROBOTS_PRESET`, `SEO_ENABLE_*`, `SEO_HTTP_HEADERS`, `SEO_USE_WEB_MIDDLEWARE`, and IndexNow variables); `SeoServiceProvider::config()` calls it and falls back to `APP_NAME` or `"Laravel"` for the site name.

`SeoRegistry` keeps the strict `ard_entry`, `agent_skill`, and `webmcp_tool` methods and adds validation helpers for `.with_services(...)` callbacks that cannot use `?`: `try_ard_entry` / `ard_entry_or_warn`, `try_agent_skill` / `agent_skill_or_warn`, and `try_webmcp_tool` / `webmcp_tool_or_warn`. The `try_*` methods return a typed error; the `*_or_warn` methods log a `tracing::warn!` and skip invalid input.

## Layer 2: models and merging

Implement `Seoable` for a model and return a `SeoPage`. Start from `SeoDocument::build`, merge pages and models, and call `finalize()`.

```rust
use laravel_seo::schema::{Article, Person};
use laravel_seo::{
    Hreflang, OgArticle, OgImage, OgType, OpenGraph, SeoContext, SeoDocument, SeoPage, Seoable,
};

#[derive(Clone)]
struct Post {
    id: u64,
    title: String,
    summary: String,
}

impl Seoable for Post {
    fn seo(&self, _ctx: &SeoContext) -> SeoPage {
        SeoPage::new()
            .title(self.title.clone())
            .description(self.summary.clone())
            .canonical(format!("/posts/{}", self.id))
            .open_graph(
                OpenGraph::new()
                    .kind(OgType::Article(
                        OgArticle::new()
                            .published_time("2026-01-01T00:00:00Z")
                            .author("Alice"),
                    ))
                    .image(OgImage::new("/images/post.jpg").alt("Post image")),
            )
            .hreflang(Hreflang::new("en", format!("/en/posts/{}", self.id)))
            .hreflang(Hreflang::x_default(format!("/posts/{}", self.id)))
            .schema(
                Article::new()
                    .id(format!("https://example.com/posts/{}#article", self.id))
                    .headline(self.title.clone())
                    .author(Person::new().name("Alice")),
            )
    }
}

let config = laravel_seo::SeoConfig::new("Example").base_url("https://example.com");
let ctx = SeoContext::new("https://example.com/posts/7").locale("en_US");
let post = Post {
    id: 7,
    title: "Rust SEO".into(),
    summary: "Metadata without duplication.".into(),
};

let doc = SeoDocument::build(&config, &ctx)
    .merge(SeoPage::new().description("Model description"))
    .merge_model(&post)
    .merge(
        SeoPage::new()
            .title("Override title")
            .canonical("/posts/7?utm_source=newsletter&fbclid=1"),
    )
    .finalize();
```

Layer order is lowest to highest: `SeoConfig` defaults, earlier `.merge()` layers, `Seoable` models, and later `.merge()` overrides. A higher layer can refine only the fields it provides while lower layers keep the rest.

## Rendering across frontends

### `laravel::head` with Inertia and MiniJinja views

`SeoDocument::into_head()` converts the document into `laravel::head::Head`, and `apply()` merges it into the current request. Inertia pages render the tags through `{{ inertia_head }}` and receive them in the `head` prop when the client enables `serverHead: true` (React or Vue 3). MiniJinja layouts render the tags with `{{ head() }}`.

```rust
use laravel::container::Inject;
use laravel::inertia::{self, props};
use laravel_seo::{SeoConfig, SeoContext, SeoDocument};

async fn show_post(config: Inject<SeoConfig>) -> laravel::Result<laravel::inertia::Page> {
    let post = Post {
        id: 7,
        title: "Rust SEO".into(),
        summary: "Metadata without duplication.".into(),
    };
    let ctx = SeoContext::new("https://example.com/posts/7").locale("en_US");
    let doc = SeoDocument::build(&config, &ctx)
        .merge_model(&post)
        .finalize();
    doc.apply()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(inertia::render("Posts/Show", props! { id => post.id }))
}
```

```html
<!-- Inertia root view: resources/views/app.html -->
<head>
    <meta charset="utf-8">
    {{ inertia_head }}
</head>
<body>{{ inertia }}</body>
```

```ts
// resources/js/app.tsx or app.ts (React or Vue 3)
createInertiaApp({
    serverHead: true,
    // ...
});
```

```html
<!-- MiniJinja layout -->
<head>
    <meta charset="utf-8">
    {{ head() }}
</head>
```

### JSON API, headless Vue/React, raw HTML, and HTTP headers

- `to_payload()` returns `SeoPayload` with `title`, `description`, `canonical`, `robots`, `meta`, `links`, `open_graph`, `twitter`, `http_headers`, `diagnostics`, `json_ld`, and optional `webmcp`. Use it for a JSON API, headless `@unhead/vue`, or a React head manager.
- `render_html()` returns escaped `<title>`, `<meta>`, `<link>`, JSON-LD `<script>` tags, and nothing else.
- `http_headers()` returns `X-Robots-Tag`, canonical `Link`, and ARD `Link` headers.
- `laravel_seo::escape_html` escapes `&`, `<`, `>`, `"`, and `'`.

```rust
use laravel::container::Inject;
use laravel::http::Json;
use laravel_seo::{SeoConfig, SeoContext, SeoDocument, SeoPayload};

async fn api_post(config: Inject<SeoConfig>) -> Json<SeoPayload> {
    let ctx = SeoContext::new("https://example.com/posts/7");
    let post = Post {
        id: 7,
        title: "Rust SEO".into(),
        summary: "Metadata without duplication.".into(),
    };
    let doc = SeoDocument::build(&config, &ctx)
        .merge_model(&post)
        .finalize();
    Json(doc.to_payload())
}

let html = doc.render_html();
let headers = doc.http_headers();
```

## Deduplication and normalization

`SeoDocument::finalize()` resolves every layer before rendering:

- **Title**: the highest layer wins. Page titles go through the effective `TitleTemplate`; exact and default titles stay as written.
- **Canonical**: one canonical URL. Relative paths resolve against `base_url`, fragments are removed, and default tracking parameters (`utm_*`, `fbclid`, `gclid`, `mc_*`, `igshid`, `ref`) are stripped. `CanonicalPolicy` can restrict query parameters with `keep_query_params` and enforce or remove a trailing slash.
- **Meta deduplication**: keyed case-insensitively by `(attribute, name, media)`. Later layers replace earlier values; tags with different media queries remain separate.
- **Link deduplication**: keyed by `(rel, hreflang, type, sizes, resolved href)`. There is one canonical, one `prev`, one `next`, and one alternate per locale.
- **Open Graph media**: images, videos, and audios are deduplicated by resolved URL. A page with media replaces the defaults, and duplicates within a layer keep the richer metadata.
- **Empty values**: blank strings, whitespace-only values, and missing fields are removed.
- **Ordering**: tags render in a deterministic order, so output is stable across requests and tests.

These behaviours follow the [WHATWG HTML Living Standard](https://html.spec.whatwg.org/), [RFC 6596](https://www.rfc-editor.org/rfc/rfc6596) for canonical links, [RFC 8288](https://www.rfc-editor.org/rfc/rfc8288) for `Link` headers, [BCP 47](https://www.rfc-editor.org/rfc/bcp/bcp47.txt) and Google `hreflang` with `x-default`, the [Google robots meta tag and `X-Robots-Tag`](https://developers.google.com/search/docs/crawling-indexing/robots-meta-tag) specification, and [Bing Webmaster Guidelines](https://www.bing.com/webmasters/help/webmasters-guidelines-30fba23a).

## Open Graph and Twitter/X Cards

Open Graph follows the [Open Graph Protocol](https://ogp.me/) across every object vertical. Twitter/X metadata follows the [X Cards documentation](https://developer.x.com/en/docs/twitter-for-websites/cards/overview/abouts-cards).

All Open Graph object types are supported: `Website`, `Article`, `Book`, `Profile`, `Product`, `MusicSong`, `MusicAlbum`, `MusicPlaylist`, `MusicRadioStation`, `VideoMovie`, `VideoEpisode`, `VideoTvShow`, `VideoOther`, `Place`, `Business`, and `Custom`. Images, videos, and audios carry `secure_url`, MIME type, dimensions, and alt text.

```rust
use laravel_seo::{
    OgArticle, OgImage, OgProduct, OgType, OpenGraph, TwitterApp, TwitterAppTarget, TwitterCard,
    TwitterPlayer,
};

let article = OpenGraph::new()
    .title("Rust SEO")
    .description("Metadata without duplication.")
    .url("https://example.com/posts/7")
    .site_name("Example")
    .locale("en_US")
    .kind(OgType::Article(
        OgArticle::new()
            .published_time("2026-01-01T00:00:00Z")
            .modified_time("2026-01-02T00:00:00Z")
            .author("Alice")
            .section("Engineering")
            .tag("rust"),
    ))
    .image(
        OgImage::new("https://example.com/post.jpg")
            .secure_url("https://cdn.example.com/post.jpg")
            .mime_type("image/jpeg")
            .size(1200, 630)
            .alt("Post image"),
    );

let product = OpenGraph::new().kind(OgType::Product(
    OgProduct::new()
        .price_amount("49.00")
        .price_currency("USD")
        .sale_price_amount("39.00")
        .sale_price_currency("USD")
        .availability("https://schema.org/InStock")
        .condition("https://schema.org/NewCondition")
        .brand("Example"),
));

let summary = TwitterCard::summary()
    .site("@example")
    .creator("@alice")
    .title("Rust SEO")
    .description("Metadata without duplication.")
    .image("https://example.com/post.jpg")
    .image_alt("Post image")
    .label("Reading time", "5 min");

let large = TwitterCard::summary_large_image().site("@example");

let player = TwitterCard::player(
    TwitterPlayer::new("https://example.com/player", 640, 360)
        .stream("https://example.com/video.mp4")
        .stream_content_type("video/mp4"),
);

let app = TwitterCard::app(
    TwitterApp::new()
        .country("US")
        .iphone(TwitterAppTarget::new("123").name("Example")),
);
```

## JSON-LD `@graph`

`Node::try_set` and `Node::try_push` return `Error::Serialization` when a value cannot be serialized; `set` and `push` keep their lenient logging behavior. The typed schema builders live in `laravel_seo::schema`. Serialization follows [W3C JSON-LD 1.1](https://www.w3.org/TR/json-ld11/) and [Schema.org](https://schema.org/) with a unified `@graph` and `@id` cross-linking. Every typed value converts into a generic `Node`. `SchemaGraph` merges nodes with the same `@id`, deduplicates identical nodes without an `@id`, deeply prunes nulls and empty values before rendering, and escapes `</` as `<\/` in script tags. `JsonLdMode::UnifiedGraph` renders one `{"@context":"https://schema.org","@graph":[...]}` script; `JsonLdMode::LinkedNodes` renders one script per node. The same graph is exposed at `SeoPayload.json_ld` and added to `laravel::head::Head` as valid schema entries.

```rust
use laravel_seo::schema::{
    Answer, Article, Brand, Clip, CustomNode, Event, EventAttendanceMode, EventKind, EventStatus,
    FAQPage, HowToStep, ImageObject, LocalBusiness, LocalBusinessKind, Offer,
    Organization, Person, Place, PodcastEpisode, PodcastSeries, Product, ProductGroup, Question,
    Recipe, SeekToAction, SpeakableSpecification, VideoObject, VirtualLocation,
};
use laravel_seo::{IdRef, JsonLdMode, SeoConfig, SeoContext, SeoDocument, SeoPage};

let config = SeoConfig::new("Example")
    .base_url("https://example.com")
    .json_ld_mode(JsonLdMode::UnifiedGraph)
    .organization(
        Organization::new()
            .id("https://example.com/#org")
            .name("Example")
            .url("https://example.com"),
    )
    .website(
        laravel_seo::schema::WebSite::new()
            .id("https://example.com/#website")
            .name("Example")
            .url("https://example.com")
            .publisher(IdRef::new("https://example.com/#org")),
    );

let page = SeoPage::new()
    // Article / editorial
    .schema(
        Article::new()
            .id("https://example.com/posts/7#article")
            .headline("Rust SEO")
            .author(Person::new().name("Alice"))
            .publisher(IdRef::new("https://example.com/#org"))
            .image(ImageObject::new().url("/post.jpg").width(1200).height(630).caption("Post"))
            .date_published("2026-01-01T00:00:00Z"),
    )
    // Commerce: Product, ProductGroup, Offer
    .schema(
        ProductGroup::new()
            .name("Trail shoes")
            .product_group_id("trail-shoes")
            .has_variant(
                Product::new()
                    .name("Trail shoes red")
                    .brand(Brand::new().name("Example"))
                    .offers(
                        Offer::new()
                            .price(49.00)
                            .price_currency("USD")
                            .availability("https://schema.org/InStock"),
                    ),
            ),
    )
    // Recipe and HowTo instructions
    .schema(
        Recipe::new()
            .name("Persian rice")
            .prep_time("PT15M")
            .cook_time("PT30M")
            .total_time("PT45M")
            .recipe_yield("4 servings")
            .ingredient("2 cups rice")
            .instruction(HowToStep::new().name("Cook").text("Steam until tender.")),
    )
    // Event with attendance mode and status
    .schema(
        Event::with_kind(EventKind::MusicEvent)
            .name("Concert")
            .start_date("2026-05-01T19:00:00Z")
            .event_attendance_mode(EventAttendanceMode::Mixed)
            .event_status(EventStatus::Scheduled)
            .location(Place::new().name("Hall"))
            .virtual_location(VirtualLocation::new().url("https://stream.example.com/live")),
    )
    // LocalBusiness and Place
    .schema(
        LocalBusiness::with_kind(LocalBusinessKind::Restaurant)
            .name("Cafe")
            .address(laravel_seo::schema::PostalAddress::new().street_address("1 Main St"))
            .opening_hours("Mo-Fr 09:00-17:00"),
    )
    // VideoObject with clip and seek action
    .schema(
        VideoObject::new()
            .name("Video")
            .thumbnail_url("https://example.com/thumb.jpg")
            .upload_date("2026-01-01T00:00:00Z")
            .content_url("https://example.com/video.mp4")
            .clip(Clip::new().name("Intro").start_offset("PT0S").end_offset("PT15S"))
            .seek_action(
                SeekToAction::new()
                    .target("https://example.com/video?t={seek_to_sec}")
                    .start_offset_input("required name=seek_to_sec"),
            ),
    )
    // Podcast
    .schema(
        PodcastSeries::new()
            .name("Example Podcast")
            .episode(PodcastEpisode::new().name("Episode 1").episode_number(1)),
    )
    // FAQ and Speakable
    .schema(
        FAQPage::new().question(
            Question::new()
                .name("Is it free?")
                .accepted_answer(Answer::new().text("Yes.")),
        ),
    )
    .schema(SpeakableSpecification::new().selector("#article"))
    // CustomNode for any other schema.org type
    .schema(CustomNode::new("PropertyValue").set("name", "Material").set("value", "Leather"));

let doc = SeoDocument::build(&config, &SeoContext::new("https://example.com/posts/7"))
    .merge(page)
    .finalize();
```

The typed catalog includes editorial posts, reviews, comments, web pages, FAQ/Q&A, breadcrumbs, commerce and shipping, recipes, how-to guides, organizations, local businesses, people, events, jobs, courses, media, software, datasets, and common values including `SpeakableSpecification` and `DefinedTerm` / `DefinedTermSet`. `SeoAudit` also emits informational advisories for Google SERP-deprecated rich-result types (`ClaimReview`, `SpecialAnnouncement`, `FAQPage`, `Course`, `SearchAction`), which remain useful for AEO and LLM entity parsing. These advisories track the [Google Search Central Structured Data Gallery](https://developers.google.com/search/docs/appearance/structured-data/search-gallery) and its 2025-2026 rich-result deprecation notes.

## `robots.txt` AI crawler policy

`RobotsPolicy` renders [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309) output deterministically. The built-in crawler registry covers the crawler names published by [OpenAI](https://platform.openai.com/docs/bots) (`GPTBot`, `OAI-SearchBot`, `ChatGPT-User`), [Google](https://developers.google.com/search/docs/crawling-indexing/overview-google-crawlers) (`Google-Extended`), Anthropic (`ClaudeBot`, `Claude-SearchBot`, `Claude-User`), and Perplexity (`PerplexityBot`, `Perplexity-User`). `ContentSignal` follows [Cloudflare Content Signals](https://contentsignals.org/), and `ContentUsage` follows the [IETF `aipref`](https://datatracker.ietf.org/wg/aipref/documents/) `Content-Usage` vocabulary. It includes a built-in registry of search, AI retrieval, AI training, and social preview crawlers, plus policies for common choices.

```rust
use laravel_seo::{
    ContentSignal, ContentUsage, RobotsPolicy, RobotsPreset, RobotsRule,
};

let policy = RobotsPolicy::from_preset(RobotsPreset::AllowSearchBlockTraining)
    .comment("Managed by laravel-rust-seo")
    .host("example.com")
    .sitemap("https://example.com/sitemap.xml")
    .agentmap("https://example.com/.well-known/ard.json")
    .agent(
        "Googlebot",
        RobotsRule::new()
            .allow("/")
            .disallow("/private")
            .crawl_delay(5)
            .content_signal(
                ContentSignal::new()
                    .search(true)
                    .ai_input(false)
                    .ai_train(false),
            )
            .content_usage(ContentUsage::TrainAi),
    );

let robots_txt = policy.render();
let advisories = policy.advisories();
```

Presets are `AllowAll`, `AllowSearchBlockTraining` (the default: allows search and AI retrieval, blocks AI training), `AllowAllAiAgents`, `BlockAllAi`, `StrictPrivate`, and `Custom`. Rules for the same `User-agent` merge case-insensitively. Duplicate `Allow`, `Disallow`, `Sitemap:`, and `Agentmap:` values collapse. `advisories()` warns about conflicting Allow/Disallow rules, AI crawlers allowed while an edge AI-blocker such as Cloudflare "AI Scrapers & Crawlers" may override `robots.txt`, invalid sitemap URLs, and missing `Sitemap:` lines when `expect_sitemaps(true)` is set.

Generate `robots.txt` from the CLI:

```bash
seo:robots --stdout
seo:robots --write public
seo:robots --validate
```

## XML sitemaps (`sitemap`) and the `spatie-sitemap` bridge

`SitemapBuilder` validates absolute HTTP(S) URLs, excludes `noindex` entries, escapes XML strictly, deduplicates by `loc`, and splits into files and a `<sitemapindex>` by URL count (default 50,000) or byte size (default 50 MiB), matching the [Sitemaps XML Protocol 0.9](https://www.sitemaps.org/protocol.html) limits. Image, video, news, and `xhtml:link` hreflang extensions follow the [Google sitemap extensions](https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview).

```rust
use laravel_seo::{
    ChangeFreq, SitemapAlternate, SitemapBuilder, SitemapImage, SitemapNews, SitemapUrl,
    SitemapVideo,
};

let builder = SitemapBuilder::new()
    .with_url(
        SitemapUrl::new("https://example.com/posts/7")
            .lastmod("2026-01-01T00:00:00Z")
            .changefreq(ChangeFreq::Daily)
            .priority(0.8)
            .alternate(SitemapAlternate::new("en", "https://example.com/en/posts/7"))
            .image(
                SitemapImage::new("https://example.com/post.jpg")
                    .title("Post")
                    .caption("Post image")
                    .geo_location("Tehran, IR")
                    .license("https://example.com/license"),
            )
            .video(
                SitemapVideo::new(
                    "https://example.com/thumb.jpg",
                    "Video title",
                    "Video description",
                )
                .content_loc("https://example.com/video.mp4")
                .duration(120)
                .family_friendly(true),
            )
            .news(
                SitemapNews::new("Example News", "en", "2026-01-01T00:00:00Z", "News title")
                    .keyword("rust"),
            ),
    )
    .with_url(SitemapUrl::new("https://example.com/hidden").noindex(true));

let single_xml = builder.render_single()?;
let chunks = builder.render_chunks("https://example.com/sitemap.xml", "sitemap-{n}.xml")?;
```

`SitemapSource` lets a repository provide URLs (`fn sitemap_urls(&self, base_url: &str) -> Vec<SitemapUrl>`). For asynchronous repositories, implement `AsyncSitemapSource` and register it with `app.seo().async_sitemap_source(source)`. `SeoRegistry::build_sitemap_async(&config)` awaits sync and async sources together; the `/sitemap.xml` route and `seo:sitemap` command use it. `SitemapUrl::from_seo_document` and `SitemapUrl::from_seo_page` build entries from the SEO layers and automatically return `None` for `noindex` pages.

Enable the route with `seo.services.sitemap = true` (it serves `/sitemap.xml` and chunk files), or generate files from the CLI:

```bash
seo:sitemap --stdout
seo:sitemap --write public
```

With the `spatie-sitemap` feature, bridge values into `spatie_sitemap::Sitemap`:

```rust
use laravel_seo::sitemap::spatie::{
    page_to_spatie_sitemap, register_sitemap_url, spatie_sitemap_from_builder,
};

// inside a function returning Result<_, Box<dyn std::error::Error>>
let sitemap = spatie_sitemap_from_builder(&builder, "https://example.com")?;
let xml = sitemap.render()?;

let page_sitemap = page_to_spatie_sitemap(&page, "https://example.com")?;

let mut policy = laravel_seo::RobotsPolicy::from_preset(laravel_seo::RobotsPreset::Custom);
register_sitemap_url(&mut policy, "https://example.com/sitemap.xml");
```

## Optional AI/AEO/GEO discovery

Every optional service is off by default. Toggle only the routes you want in `seo.services`:

- `robots_route` -> `GET /robots.txt`
- `sitemap` -> `GET /sitemap.xml` and chunk files
- `ard` -> `GET /.well-known/ard.json` and `GET /.well-known/ai-catalog.json`
- `agent_skills` -> `GET /.well-known/agent-skills/index.json` and `GET /.well-known/agent-skills/{name}/SKILL.md`
- `webmcp` -> `GET /.well-known/webmcp.json`
- `llms` -> `GET /llms.txt` and `GET /llms-full.txt`
- `indexnow` -> `GET /{key}.txt` when `IndexNowConfig` is configured
- `http_headers_middleware` -> optional middleware that adds `X-Robots-Tag`, canonical `Link`, and ARD `Link` headers. `SeoDocument::apply()` stores page headers in hidden request context under `laravel_seo:request_headers`; the middleware applies those page-specific headers when present and never overwrites headers already set on the response, falling back to global defaults only when no `SeoDocument` ran.
- `use_web_middleware` -> register enabled discovery routes in the `web` middleware group (`.use_web_middleware(true)`) so group middleware such as security headers runs on them as well

### ARD (`ard`)

ARD v1.0 follows [agenticresourcediscovery.org](https://agenticresourcediscovery.org/) and [RFC 8615](https://www.rfc-editor.org/rfc/rfc8615) well-known URIs. Catalogs validate URN identifiers in the form `urn:air:<domain>:<namespace>:<name>`, serialize to `ard.json` and legacy `ai-catalog.json` with CORS `*`, and can register an `Agentmap:` line.

```rust
use laravel_seo::{ArdCatalog, ArdEntry, ArdTrustManifest};

let mut catalog = ArdCatalog::new("Example", "example.com");
catalog.add(
    ArdEntry::try_new(
        "urn:air:example.com:content:home",
        "Example Home",
        "website",
        "https://example.com/",
    )?
    .description("Example website")
    .capabilities(["content", "search"])
    .representative_queries(["what is example", "example homepage"])
    .trust_manifest(
        ArdTrustManifest::new()
            .identity("https://example.com/about")
            .license("https://example.com/license")
            .contact("mailto:hello@example.com"),
    ),
);
catalog.validate()?;
let json = catalog.to_json()?;
let advisories = catalog.audit();
```

Register entries from a provider or service with `app.seo().ard_entry(entry)` and enable `seo.services.ard = true`.

### Agent Skills v0.2.0 (`agent-skills`)

```rust
use laravel_seo::{AgentSkill, AgentSkillsIndex};

let skill = AgentSkill::new("seo-audit", "SEO Audit", "Audits SEO metadata")?
    .license("MIT")
    .body("# Audit steps\n\nRun the audit.");
let digest = skill.digest(); // sha256:<hex> over the exact rendered SKILL.md
let markdown = skill.render_markdown();

let index = AgentSkillsIndex::new().skill(skill);
let index_json = index.to_json()?;
```

Agent Skills Discovery v0.2.0 follows [agentskills.io](https://agentskills.io/) and the [discovery schema](https://schemas.agentskills.io/discovery/0.2.0/schema.json). Slugs are 1-64 lowercase ASCII letters, digits, or hyphens, with no leading, trailing, or consecutive hyphens. `SKILL.md` carries YAML frontmatter (`name`, `title`, `description`, optional `license`) and the Markdown body. With `ard` enabled, `AgentSkillsIndex::register_in_ard(&mut catalog)` adds published skills to the catalog. Register a skill with `app.seo().agent_skill(skill)` and enable `seo.services.agent_skills = true`.

### WebMCP (`webmcp`)

```rust
use laravel_seo::{ToolAnnotations, WebMcpRegistry, WebMcpTool};

let tool = WebMcpTool::try_new(
    "search_pages",
    "Search pages",
    serde_json::json!({
        "type": "object",
        "properties": { "query": { "type": "string" } },
        "required": ["query"]
    }),
)?
.annotations(ToolAnnotations::new().read_only(true).idempotent(true))
.endpoint("/api/search")
.method("POST");

let mut registry = WebMcpRegistry::new();
registry.register(tool)?;
let manifest = registry.to_json()?;
let script = registry.render_register_script();
let script_with_nonce = registry.render_register_script_with_nonce("csp-nonce");
let form_attrs = registry.tools()[0].declarative_form_attrs();
```

WebMCP follows the [webmcp.org](https://webmcp.org/) `modelContext.registerTool` contract. `WebMcpRegistry` deduplicates tools by name, validating names, descriptions, and JSON Schema object inputs. `render_register_script()` emits a safe `<script>` tag that tries `document.modelContext?.registerTool(...)` and falls back to `navigator.modelContext?.registerTool(...)`, with `</` escaped to `<\/`. `render_register_script_with_nonce(nonce)` emits `<script nonce="...">...</script>` when the trimmed nonce is non-empty and `<script>...</script>` when it is empty; the nonce is escaped with `escape_html`, so `"><script>` cannot break out of the attribute under a strict [CSP Level 3](https://www.w3.org/TR/CSP3/) policy. `declarative_form_attrs()` returns `toolname`, `tooldescription`, and `toolautosubmit` for an HTML `<form>`. With `ard` enabled, tools auto-register into the ARD catalog. Register tools with `app.seo().webmcp_tool(tool)` or `app.seo().try_webmcp_tool(...)` and enable `seo.services.webmcp = true`.

### `llms.txt` (`llms`)

`LlmsTxt` follows [llmstxt.org](https://llmstxt.org/).

```rust
use laravel_seo::{ContentSignal, LlmsSection, LlmsTxt, MarkdownResponse};

let document = LlmsTxt::new("Example Docs")
    .summary("Documentation for Example.")
    .details("Start with the guides.")
    .section(
        LlmsSection::new("Guides")
            .entry("Getting Started", "https://example.com/start", Some("Install and configure"))
            .entry("API", "https://example.com/api", None),
    );

let llms_txt = document.render_llms_txt();
let llms_full = document.render_llms_full_txt();

// Accept: text/markdown negotiation
let accept = "text/html, text/markdown;q=0.9";
if let Some(markdown) = MarkdownResponse::from_accept_header("# Hello\n", Some(accept)) {
    let response = markdown
        .with_signal(&ContentSignal::new().search(true).ai_input(false).ai_train(false))
        .into_response();
    // Content-Type: text/markdown; charset=utf-8
    // Vary: Accept
    // x-markdown-tokens: <estimated>
    // Content-Signal: search=yes, ai-input=no, ai-train=no
}
```

Register sections with `app.seo().llms_section(section)` and enable `seo.services.llms = true` for `/llms.txt` and `/llms-full.txt`.

`laravel_seo::llms::markdown_for_agents` is a middleware for `Accept: text/markdown`. Register a `MarkdownPageResolver` with `app.seo().markdown_resolver(|path: &str| ...)` and append the middleware. Matching pages return Markdown with `Content-Type: text/markdown; charset=utf-8`, `Vary: Accept`, `x-markdown-tokens`, and an optional `Content-Signal` from the robots policy. Without a resolver match it falls back to `llms-full.txt` when LLM content is configured, then passes the request through. Normal responses receive `Vary: Accept`.

### IndexNow (`indexnow`)

IndexNow follows the [IndexNow documentation](https://www.indexnow.org/documentation) for single GET and bulk POST submissions; participating engines include Bing, Yandex, Naver, and Seznam.

```rust
use laravel_seo::{IndexNowClient, IndexNowConfig, IndexNowFake, IndexNowSubmission};

let config = IndexNowConfig::try_new("abcdef1234567890", "example.com")?
    .key_location("https://example.com/abcdef1234567890.txt");

let submission = config.submission([
    "https://example.com/posts/7",
    "https://example.com/posts/8",
])?;
let json = submission.to_json()?;
let get_url = IndexNowSubmission::single_get_url(&config, "https://example.com/posts/7")?;

// Offline testing: the fake records bulk and single requests in memory.
// (inside an async function)
let fake = IndexNowFake::new();
let client = IndexNowClient::new(config, fake.clone());
client.submit_urls(["https://example.com/posts/7"]).await?;
client.submit_single_get("https://example.com/posts/7").await?;
let bulk = fake.bulk_submissions();
```

Keys are 8-128 ASCII alphanumeric characters. URLs must be absolute HTTP(S) URLs on the configured host. Submissions batch up to 10,000 URLs per POST payload. Set `seo.indexnow = Some(config)` and enable `seo.services.indexnow = true` to serve `/{key}.txt`. For production submissions, `IndexNowClient::with_laravel_http(config)` uses `LaravelIndexNowTransport` through `laravel::http::client` with a configurable timeout (10 seconds by default). `200` and `202` succeed, `400`/`403`/`422` return `Error::Validation`, and `5xx`, timeout, or network failures return `Error::Io`. Implement `IndexNowTransport` for custom transports, and use `IndexNowFake` or `laravel::http::client::fake()` in tests.

## CLI commands

Commands are discovered by `SeoServiceProvider` and support `--write <DIR>`, `--stdout`, and `--validate`. Feature-gated commands exist when their feature is compiled.

| Command | Feature | Output |
|---|---|---|
| `seo:robots` | core | `robots.txt` |
| `seo:sitemap` | `sitemap` | `sitemap.xml` (or `sitemap.xml` index plus `sitemap-{n}.xml` chunks) |
| `seo:ard` | `ard` | `ard.json` and `ai-catalog.json` |
| `seo:skills` | `agent-skills` | `agent-skills/index.json` and `agent-skills/{name}/SKILL.md` |
| `seo:llms` | `llms` | `llms.txt` and `llms-full.txt` |
| `seo:audit` | core | audit report covering document checks, robots advisories, ARD, and sitemap validation |

## Diagnostics

`SeoDocument::audit()` returns `SeoAudit` with `Diagnostic` entries (`code`, `message`, `severity`, `field`). Document checks cover missing and over-long titles and descriptions, missing canonical, missing Open Graph image, missing image alt text, relative image URLs without `base_url`, and `noindex` plus canonical conflicts. Schema nodes add informational advisories for SERP-deprecated rich-result types. Robots and ARD policies provide their own `advisories()` / `audit()`, and `seo:audit` combines them.

```bash
seo:audit --stdout
seo:audit --write build/seo
seo:audit --validate
```

## What this package does not do

- It does not run a headless browser or crawl a site. It renders metadata and sitemap XML from your data and configuration.
- It does not change CDN or edge rules such as Cloudflare "AI Scrapers & Crawlers". `RobotsPolicy::advisories()` only warns when AI crawlers are allowed and an edge setting may override `robots.txt`.
- It does not send IndexNow HTTP requests itself. `IndexNowClient` delegates to an `IndexNowTransport` implementation; `IndexNowFake` is for tests.
- Optional routes, middleware, and discovery documents are disabled by default. Nothing is served until the matching `seo.services` toggle is enabled.
- It does not rewrite or translate page content. Titles, descriptions, and schema values are taken from your layers.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
