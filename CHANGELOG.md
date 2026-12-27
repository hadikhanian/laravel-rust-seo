# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## 0.3.0 — 2026-12-27

### Changed

- Updated for `laravel-rust` 0.7 compatibility.
- `LaravelIndexNowTransport` sends requests through a shared `Client` that never follows redirects and never retries; `3xx` responses are rejected explicitly with `Error::Validation` so the submission key cannot leak to a redirect target.
- SEO endpoint failures now log the real error through `tracing::error!` and return a generic `500 Internal Server Error` body without internal error details.

## 0.2.0 — 2026-12-25

### Added

- `AsyncSitemapSource`, `BoxFuture`, `SeoRegistry::async_sitemap_source`, and `SeoRegistry::build_sitemap_async`; the `/sitemap.xml` route, chunk route, `seo:sitemap`, and `seo:audit` await sync and async sitemap sources together.
- Shared `OnceLock` snapshot caches on `SeoRegistry` for effective config, `robots.txt`, ARD JSON, WebMCP JSON, the agent skills index (with precomputed `SKILL.md` bytes and SHA-256 digests), and `llms.txt` / `llms-full.txt`. Clones share the warm cache and every mutation resets it; `cache_id()` exposes the cache identity.
- Request-scoped page headers: `SeoDocument::apply()` stores `http_headers()` in hidden context under `laravel_seo:request_headers`, and the optional HTTP headers middleware applies page-specific `X-Robots-Tag` and `Link` headers without overwriting headers already set on the response, falling back to global defaults only when no `SeoDocument` ran.
- `LaravelIndexNowTransport` backed by `laravel::http::client` with a configurable timeout (10 seconds by default), plus `IndexNowClient::with_laravel_http(config)` and `with_laravel_http_timeout`. `200`/`202` succeed, `400`/`403`/`422` return `Error::Validation`, and `5xx`, timeouts, and network failures return `Error::Io`.
- `SeoConfig::from_env(env: &Env)` reading `SEO_SITE_NAME`, `SEO_BASE_URL`, `SEO_TITLE_TEMPLATE`, `SEO_DEFAULT_DESCRIPTION`, `SEO_ROBOTS_PRESET`, `SEO_ENABLE_ROBOTS`, `SEO_ENABLE_SITEMAP`, `SEO_ENABLE_ARD`, `SEO_ENABLE_AGENT_SKILLS`, `SEO_ENABLE_WEBMCP`, `SEO_ENABLE_LLMS`, `SEO_ENABLE_INDEXNOW`, `SEO_HTTP_HEADERS`, `SEO_USE_WEB_MIDDLEWARE`, and (with the `indexnow` feature) `SEO_INDEXNOW_KEY`, `SEO_INDEXNOW_HOST`, and `SEO_INDEXNOW_KEY_LOCATION`. `SeoServiceProvider::config()` uses it with `APP_NAME` / `"Laravel"` fallback.
- `MarkdownPageResolver` and the `markdown_for_agents` middleware for `Accept: text/markdown` negotiation, serving registered page Markdown or falling back to `llms-full.txt`, with `Content-Type: text/markdown; charset=utf-8`, `Vary: Accept`, `x-markdown-tokens`, optional `Content-Signal`, and `Vary: Accept` on normal responses.
- `Node::try_set` and `Node::try_push` returning `Error::Serialization(String)` on serialization failure while `set` and `push` keep their lenient logging behavior.
- `RobotsPolicy::content_signal()` exposing the `Content-Signal` configured for the `*` group.
- Tests for async sitemap sources, cache sharing and invalidation, per-page HTTP headers and manual header preservation, `LaravelIndexNowTransport` with `laravel::http::client::fake()`, `SeoConfig::from_env`, the `markdown_for_agents` middleware, and `Node::try_set` / `try_push`.

### Changed

- `Error::Serialization` now carries a `String` message and converts from `serde_json::Error`.
- Version bumped to `0.2.0`.

## [0.1.0] - 2026-12-25

### Added

- Two-layer SEO core: site defaults in `SeoConfig` and page, route, or model metadata in `SeoPage` and the `Seoable` trait.
- `SeoDocument` merge engine with deterministic title resolution, title templates, canonical URL normalization, tracking parameter stripping, query parameter allow-lists, and trailing-slash policy.
- Case-insensitive `<meta>` deduplication by `(attribute, name, media)` and `<link>` deduplication by `(rel, hreflang, type, sizes, resolved href)`.
- Open Graph media deduplication by resolved URL, keeping the richer metadata, with page media replacing site defaults.
- Complete Open Graph object types: `Website`, `Article`, `Book`, `Profile`, `Product`, music types, video types, `Place`, `Business`, and `Custom`, with article, book, profile, product, music, video, place, and business properties.
- Twitter/X Cards: `Summary`, `SummaryLargeImage`, `Player`, and `App`, including label/data pairs, site and creator ids, player details, and app store targets.
- General metadata helpers: robots directives including AI controls, per-bot directives, `hreflang` with `x-default`, pagination links, resource hints, feeds, icons, geo tags, Dublin Core tags, theme colors, referrer policy, and custom meta and link tags.
- Strict HTML escaping on every attribute and `<title>` text, with a security test covering XSS injection vectors.
- Renderers: `render_html()`, `to_payload()` for JSON APIs and headless frontends, `http_headers()` for `X-Robots-Tag` and `Link` headers, and `laravel::head::Head` conversion through `into_head()`, `TryFrom`, and `apply()`.
- SEO diagnostics through `SeoAudit`, `Diagnostic`, and `Severity`: missing or long titles and descriptions, missing canonical, missing Open Graph image, missing image alt text, relative image URLs without a base URL, and `noindex` plus canonical conflicts.
- Typed JSON-LD `@graph` engine in `src/schema/` with a broad set of schema.org builders across editorial, web page, commerce, recipe and how-to, organization and place, event and job, media, software, dataset, and common value categories.
- JSON-LD features: `JsonLdMode::UnifiedGraph` and `LinkedNodes`, `IdRef` cross-links, `@id` deduplication and merging, exact duplicate collapsing, deep pruning of nulls and empty values, `</` neutralization in script output, `CustomNode`, and `laravel::head::schema::Schema` integration.
- Google SERP-deprecation advisories for `ClaimReview`, `SpecialAnnouncement`, `FAQPage`, `Course`, and `SearchAction`, noting they remain useful for AEO and LLM entity parsing.
- `robots.txt` AI crawler and search policy engine with a 32-bot built-in registry, presets (`AllowAll`, `AllowSearchBlockTraining`, `AllowAllAiAgents`, `BlockAllAi`, `StrictPrivate`, `Custom`), case-insensitive agent merging, path and sitemap deduplication, `Content-Signal`, `Content-Usage`, `Agentmap:`, `Host:`, and policy advisories.
- XML sitemap engine behind the `sitemap` feature: `SitemapBuilder`, image, video, news, and hreflang extensions, automatic `noindex` exclusion, URL deduplication, strict XML 1.0 escaping, URL validation, and chunking into multiple files with a `<sitemapindex>` by URL count or byte size.
- `SitemapSource` and helpers that build sitemap entries from `SeoDocument` and `SeoPage`, skipping `noindex` pages.
- Optional `spatie-sitemap` feature bridging sitemap entries and SEO layers into `spatie-laravel-sitemap`, plus robots sitemap registration helpers.
- Optional ARD v1.0 catalog behind the `ard` feature with URN validation, trust manifests, representative queries, CORS responses at `/.well-known/ard.json` and `/.well-known/ai-catalog.json`, `Agentmap:` registration, `<link rel="ard">`, and `Link` header helpers.
- Optional Agent Skills Discovery v0.2.0 behind the `agent-skills` feature with slug validation, YAML frontmatter `SKILL.md` rendering, exact SHA-256 digests, `index.json`, and automatic ARD registration.
- Optional WebMCP registry behind the `webmcp` feature with JSON Schema validation, tool deduplication, manifest JSON, declarative form attributes, safe `document.modelContext` with `navigator.modelContext` fallback registration snippet, payload wiring, and automatic ARD registration.
- Optional `llms.txt` and `llms-full.txt` generation behind the `llms` feature, plus `MarkdownResponse` for `Accept: text/markdown` negotiation with token estimation, `Vary: Accept`, and optional `Content-Signal`.
- Optional IndexNow support behind the `indexnow` feature: configuration validation, host checks, 10,000-URL batching, GET URL builder, verification key route, `IndexNowTransport`, and an in-memory `IndexNowFake`.
- `SeoRegistry`, `RegistersSeo` (`app.seo()`), and `SeoServiceProvider` with strict opt-in gating: every optional route and the HTTP headers middleware are disabled by default.
- `laravel::head` defaults wired from `SeoConfig`, including title template, default title and description, robots, verification tags, Open Graph, Twitter/X Cards, hreflang, and error page metadata.
- Optional HTTP headers middleware adding `X-Robots-Tag`, canonical `Link`, and ARD `Link` headers.
- Console commands `seo:robots`, `seo:sitemap`, `seo:ard`, `seo:skills`, `seo:llms`, and `seo:audit`, each supporting `--write <DIR>`, `--stdout`, and `--validate`.
- `SeoServiceProvider::new(config)` and `SeoServiceProvider::configured(config)` returning `ConfiguredSeoServiceProvider`, so applications can supply a prepared `SeoConfig` before `register()` while `providers.add(SeoServiceProvider)` keeps working with environment-derived defaults.
- Documentation of registration timing: `.with_config(...)` runs before `ServiceProvider::register()`, `.with_services(...)` runs after it, route toggles and initial head defaults are read during `register()`, and `SeoRegistry::configure(...)` customizes request-time `effective_config()` values.
- Non-panicking `SeoRegistry` validation helpers for `.with_services(...)` callbacks: `try_ard_entry` / `ard_entry_or_warn`, `try_agent_skill` / `agent_skill_or_warn`, and `try_webmcp_tool` / `webmcp_tool_or_warn`; the warning variants log a `tracing::warn!` and skip invalid input.
- `WebMcpRegistry::render_register_script_with_nonce(nonce)` emitting `<script nonce="...">...</script>` with an HTML-escaped nonce, or `<script>...</script>` for an empty nonce; `render_register_script()` now returns the `<script>` tag form.
- `OptionalServicesConfig::use_web_middleware` (default `false`) and its `.use_web_middleware(bool)` builder, so enabled discovery routes can run in the `web` middleware group for security headers or other group middleware.
- Integration tests for the opt-in gate, selective service enabling, multi-provider registry merging, MiniJinja views, Inertia Vue and React `serverHead`, JSON API payloads, HTTP headers, concurrent request isolation, and CLI output.

### Security

- HTML attribute and title escaping covers `&`, `<`, `>`, `"`, and `'`.
- JSON-LD `<script>` output escapes `</` as `<\/` to prevent script tag breakout.
- WebMCP registration snippets serialize JSON with the same `</` escaping.
- XML sitemaps escape all text and attributes and strip characters forbidden in XML 1.0.
- Request handling and generated output avoid panicking on untrusted input; validation errors are typed.
