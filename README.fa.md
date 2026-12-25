# laravel-rust-seo
[English](https://github.com/hadikhanian/laravel-rust-seo/blob/main/README.md) · **فارسی**

[![CI](https://github.com/hadikhanian/laravel-rust-seo/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-seo/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-seo.svg)](https://crates.io/crates/laravel-rust-seo)
[![docs.rs](https://docs.rs/laravel-rust-seo/badge.svg)](https://docs.rs/laravel-rust-seo)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#مجوز)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-seo/blob/main/Cargo.toml)

`laravel-rust-seo` یک ابزار دو لایه برای سئو، داده ساخت‌یافته، سیاست خزنده‌ها، نقشه سایت و کشف هوش مصنوعی برای اپلیکیشن‌های ساخته‌شده با [Laravel for Rust](https://laravel.com/rust) است. این بسته یک سند canonical می‌سازد و همان سند را برای View سمت سرور، Inertia، JSON API، HTML ساده، هدرهای HTTP و `laravel::head::Head` آماده می‌کند.

**تضمین‌های امنیت و ایمنی.** این crate با `#![forbid(unsafe_code)]` ساخته شده است. همه ویژگی‌های HTML و متن `<title>` escape می‌شوند. هر تگ و ویژگی XML در نقشه سایت از قواعد escape در XML 1.0 پیروی می‌کند. خروجی `<script>` مربوط به JSON-LD رشته `</` را به `<\/` تبدیل می‌کند. اسکریپت ثبت WebMCP مقدار CSP nonce را با همان escape HTML امن می‌کند. مسیرهای ورودی نامعتبر و ورودی‌های نامطمئن از `.unwrap()` و `.expect()` استفاده نمی‌کنند. همه مسیرها، middlewareها و سندهای کشف اختیاری فقط با انتخاب صریح روشن می‌شوند. `SeoServiceProvider` به‌صورت پیش‌فرض هیچ مسیر سئویی را باز نمی‌کند. خروجی به فرانت‌اند وابسته نیست. یک `SeoDocument` هم برای `laravel::head` استفاده می‌شود، هم برای `SeoPayload` قابل سریال‌سازی، هم HTML خام و هم هدرهای HTTP.

`laravel-rust-seo` دو لایه دارد. **لایه ۱** (`SeoConfig`) پیش‌فرض‌های کل سایت را نگه می‌دارد: قالب عنوان، توضیح، سیاست canonical، robots، کدهای تایید، Open Graph، Twitter/X Cards، پیش‌فرض‌های JSON-LD و کلیدهای سرویس‌های اختیاری. **لایه ۲** (`SeoPage` و trait به نام `Seoable`) متادیتای یک صفحه، مسیر یا مدل را توصیف می‌کند. `SeoDocument` لایه‌ها را ادغام می‌کند، تگ‌های تکراری را حذف می‌کند، نشانی‌ها را نرمال می‌کند و یک سند می‌سازد که برای View سمت سرور، Inertia، JSON API، HTML ساده و `laravel::head::Head` قابل استفاده است.

## نصب

```bash
cargo add laravel-rust-seo
```

برای فعال کردن قابلیت‌های اختیاری:

```bash
cargo add laravel-rust-seo --features sitemap,ai-discovery,indexnow
cargo add laravel-rust-seo --features full
```

`Cargo.toml` مرجع نسخه وابستگی فریم‌ورک است. این crate از edition 2024 و MSRV 1.99 استفاده می‌کند.

| قابلیت | خروجی |
|---|---|
| `sitemap` | `SitemapBuilder`، escape برای XML، تقسیم فایل، `<sitemapindex>`، `SitemapSource` و `AsyncSitemapSource` |
| `spatie-sitemap` | قابلیت `sitemap` به‌علاوه پل `spatie-laravel-sitemap` در `sitemap::spatie` |
| `ard` | کاتالوگ ARD v1.0، بررسی URN، پاسخ با CORS و کمکی `Agentmap:` |
| `agent-skills` | Agent Skills Discovery v0.2.0، فایل `SKILL.md` و digest با SHA-256 |
| `webmcp` | رجیستری ابزار WebMCP، manifest، ویژگی‌های فرم اعلامی و snippet مرورگر |
| `llms` | `llms.txt`، `llms-full.txt` و کمکی‌های `Accept: text/markdown` |
| `indexnow` | بررسی و دسته‌بندی IndexNow، سازنده GET، trait انتقال و fake |
| `ai-discovery` | `ard`، `agent-skills`، `webmcp` و `llms` |
| `full` | `sitemap`، `ai-discovery` و `indexnow` |

## استانداردها و مشخصات

| حوزه | استاندارد یا مشخصات | مرجع |
|---|---|---|
| HTML و لینک‌ها | WHATWG HTML Living Standard؛ RFC 6596 (`rel="canonical"`)؛ RFC 8288 (هدر HTTP به نام `Link`)؛ BCP 47 برای `hreflang` با `x-default` | [WHATWG HTML](https://html.spec.whatwg.org/)، [RFC 6596](https://www.rfc-editor.org/rfc/rfc6596)، [RFC 8288](https://www.rfc-editor.org/rfc/rfc8288)، [BCP 47](https://www.rfc-editor.org/rfc/bcp/bcp47.txt) |
| متای خزنده | تگ robots و هدر `X-Robots-Tag` در Google Search Central؛ Bing Webmaster Guidelines | [Google Robots Meta](https://developers.google.com/search/docs/crawling-indexing/robots-meta-tag)، [Bing Guidelines](https://www.bing.com/webmasters/help/webmasters-guidelines-30fba23a) |
| پیش‌نمایش شبکه‌های اجتماعی | Open Graph Protocol برای همه نوع‌های شیء؛ X / Twitter Cards | [ogp.me](https://ogp.me/)، [X Cards](https://developer.x.com/en/docs/twitter-for-websites/cards/overview/abouts-cards) |
| داده ساخت‌یافته | W3C JSON-LD 1.1؛ Schema.org با `@graph` یکپارچه و پیوند `@id`؛ Google Search Central Structured Data Gallery و هشدارهای منسوخ شدن rich result در سال‌های ۲۰۲۵ تا ۲۰۲۶؛ `SpeakableSpecification`، `DefinedTerm` و `DefinedTermSet` | [JSON-LD 1.1](https://www.w3.org/TR/json-ld11/)، [Schema.org](https://schema.org/)، [Google Structured Data](https://developers.google.com/search/docs/appearance/structured-data/search-gallery) |
| robots و ربات‌های هوش مصنوعی | RFC 9309؛ ربات‌های OpenAI (`GPTBot`، `OAI-SearchBot`، `ChatGPT-User`)؛ ربات‌های Google و `Google-Extended`؛ Anthropic (`ClaudeBot`، `Claude-SearchBot`، `Claude-User`)؛ Perplexity (`PerplexityBot`، `Perplexity-User`)؛ Cloudflare Content Signals؛ IETF `aipref` و `Content-Usage` | [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309)، [OpenAI Bots](https://platform.openai.com/docs/bots)، [Google Crawlers](https://developers.google.com/search/docs/crawling-indexing/overview-google-crawlers)، [Content Signals](https://contentsignals.org/)، [IETF aipref](https://datatracker.ietf.org/wg/aipref/documents/) |
| نقشه سایت | Sitemaps XML Protocol 0.9 با محدودیت ۵۰٬۰۰۰ نشانی و ۵۰ MB؛ افزونه‌های Image، Video، News و `xhtml:link` برای hreflang در Google | [Sitemaps Protocol](https://www.sitemaps.org/protocol.html)، [Google Sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview) |
| ARD | ARD v1.0 (`/.well-known/ard.json`، مسیر قدیمی `/.well-known/ai-catalog.json`، RFC 8615، `Agentmap:`، `<link rel="ard">`، `urn:air:`) | [Agentic Resource Discovery](https://agenticresourcediscovery.org/)، [RFC 8615](https://www.rfc-editor.org/rfc/rfc8615) |
| Agent Skills | Agent Skills Discovery v0.2.0 (`/.well-known/agent-skills/index.json`، `SKILL.md`، `digest` با SHA-256) | [agentskills.io](https://agentskills.io/)، [Discovery Schema](https://schemas.agentskills.io/discovery/0.2.0/schema.json) |
| WebMCP | `document.modelContext.registerTool` با fallback به `navigator.modelContext.registerTool`، پشتیبانی CSP nonce و ویژگی‌های فرم اعلامی | [webmcp.org](https://webmcp.org/) |
| کشف LLM | `llms.txt`؛ مذاکره محتوای Markdown در HTTP (`Accept: text/markdown`، `Vary: Accept`، `x-markdown-tokens`) | [llmstxt.org](https://llmstxt.org/) |
| IndexNow | ارسال GET برای یک نشانی و POST دسته‌ای IndexNow (دسته‌های ۱۰٬۰۰۰ نشانی؛ Bing، Yandex، Naver و Seznam) | [IndexNow Documentation](https://www.indexnow.org/documentation) |

## شروع سریع: لایه ۱

`SeoServiceProvider` را ثبت کنید و `SeoConfig` را در سازنده اپلیکیشن تنظیم کنید. مسیرها و middleware اختیاری تا زمانی که کلید آن‌ها در `seo.services` روشن نشود، خاموش می‌مانند.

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

سایر بسته‌ها و کد اپلیکیشن از طریق `RegistersSeo` (`app.seo()`) رجیستری مشترک `SeoRegistry` را گسترش می‌دهند. ثبت‌ها در container نگه داشته می‌شوند و در هر درخواست خوانده می‌شوند. هیچ حالت مخصوص درخواست در سینگلتون‌ها ذخیره نمی‌شود.

**زمان اجرای ثبت‌ها.** در `laravel-rust`، متد `.with_config(...)` پیش از `ServiceProvider::register()` اجرا می‌شود و متد `.with_services(...)` پس از آن. کلیدهای مسیرها در `seo.services` و پیش‌فرض‌های اولیه `laravel::head` در زمان `register()` خوانده می‌شوند. برای کنترل فعال بودن مسیرها و پیش‌فرض‌های اولیه head از `.with_config(...)` یا `SeoServiceProvider::new(seo_config)` استفاده کنید. همین سازنده با نام `SeoServiceProvider::configured(seo_config)` هم در دسترس است. متد `app.seo().configure(...)` در `.with_services(...)` فقط مقدارهای `effective_config()` را در زمان درخواست تغییر می‌دهد. در این مرحله مسیرها و پیش‌فرض‌های head قبلا ثبت شده‌اند.

`SeoRegistry` خروجی effective config، فایل `robots.txt`، JSON مربوط به ARD، JSON مربوط به WebMCP، index مربوط به agent skills (همراه با بایت‌های آماده `SKILL.md` و digest با SHA-256) و خروجی `llms.txt` را در snapshotهای مشترک `OnceLock` نگه می‌دارد. cloneها cache گرم را به اشتراک می‌گذارند. هر تغییر cache را پاک می‌کند. متد `SeoConfig::from_env(&env)` متغیرهای `SEO_*` را می‌خواند: `SEO_SITE_NAME`، `SEO_BASE_URL`، `SEO_TITLE_TEMPLATE`، `SEO_DEFAULT_DESCRIPTION`، `SEO_ROBOTS_PRESET`، `SEO_ENABLE_*`، `SEO_HTTP_HEADERS`، `SEO_USE_WEB_MIDDLEWARE` و متغیرهای IndexNow. `SeoServiceProvider::config()` این متد را صدا می‌زند و اگر نام سایت خالی باشد از `APP_NAME` یا `Laravel` استفاده می‌کند.

`SeoRegistry` متدهای سخت‌گیرانه `ard_entry`، `agent_skill` و `webmcp_tool` را نگه می‌دارد و برای callbackهای `.with_services(...)` که نمی‌توانند از `?` استفاده کنند، متدهای بررسی اضافه دارد: `try_ard_entry` و `ard_entry_or_warn`، `try_agent_skill` و `agent_skill_or_warn`، و `try_webmcp_tool` و `webmcp_tool_or_warn`. متدهای `try_*` خطای نوع‌دار برمی‌گردانند. متدهای `*_or_warn` با `tracing::warn!` هشدار می‌دهند و ورودی نامعتبر را رد می‌کنند.

## لایه ۲: مدل‌ها و ادغام

برای هر مدل `Seoable` را پیاده کنید و `SeoPage` برگردانید. از `SeoDocument::build` شروع کنید، صفحه‌ها و مدل‌ها را merge کنید و در پایان `finalize()` را صدا بزنید.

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

ترتیب لایه‌ها از کم‌ترین به بیشترین است: پیش‌فرض‌های `SeoConfig`، لایه‌های قبلی `.merge()`، مدل‌های `Seoable` و لایه‌های بعدی `.merge()`. لایه بالاتر فقط فیلدهایی را تغییر می‌دهد که خودش تعیین کرده است. بقیه فیلدها از لایه‌های پایین‌تر باقی می‌مانند.

## رندر برای فرانت‌اندهای مختلف

### `laravel::head` با Inertia و Viewهای MiniJinja

`SeoDocument::into_head()` سند را به `laravel::head::Head` تبدیل می‌کند و `apply()` آن را در درخواست جاری merge می‌کند. صفحه‌های Inertia تگ‌ها را با `{{ inertia_head }}` رندر می‌کنند و وقتی کلاینت `serverHead: true` را روشن کند (React یا Vue 3)، تگ‌ها را در prop به نام `head` هم می‌گیرند. چیدمان‌های MiniJinja تگ‌ها را با `{{ head() }}` رندر می‌کنند.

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

### JSON API، Vue/React بدون سرور، HTML ساده و هدرهای HTTP

- `to_payload()` یک `SeoPayload` برمی‌گرداند با فیلدهای `title`، `description`، `canonical`، `robots`، `meta`، `links`، `open_graph`، `twitter`، `http_headers`، `diagnostics`، `json_ld` و در صورت وجود `webmcp`. این خروجی برای JSON API، `@unhead/vue` یا مدیریت head در React مناسب است.
- `render_html()` تگ‌های `<title>`، `<meta>`، `<link>` و `<script>` مربوط به JSON-LD را با escape برمی‌گرداند. خروجی چیز دیگری ندارد.
- `http_headers()` هدرهای `X-Robots-Tag`، `Link` برای canonical و `Link` برای ARD را برمی‌گرداند.
- `laravel_seo::escape_html` کاراکترهای `&`، `<`، `>`، `"` و `'` را escape می‌کند.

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

## حذف تکراری‌ها و نرمال‌سازی

`SeoDocument::finalize()` همه لایه‌ها را پیش از رندر حل می‌کند:

- **عنوان**: لایه بالاتر برنده است. عنوان صفحه از `TitleTemplate` فعال عبور می‌کند. عنوان exact و عنوان پیش‌فرض بدون تغییر می‌مانند.
- **Canonical**: فقط یک نشانی canonical می‌ماند. مسیرهای نسبی با `base_url` کامل می‌شوند. fragment حذف می‌شود و پارامترهای ردیابی پیش‌فرض (`utm_*`، `fbclid`، `gclid`، `mc_*`، `igshid` و `ref`) پاک می‌شوند. `CanonicalPolicy` می‌تواند پارامترهای query را با `keep_query_params` محدود کند و اسلش انتهایی را اضافه یا حذف کند.
- **حذف تکراری متا**: کلید بدون حساسیت به بزرگی حروف از `(attribute, name, media)` ساخته می‌شود. لایه بعدی مقدار قبلی را جایگزین می‌کند. تگ‌هایی با media متفاوت جدا می‌مانند.
- **حذف تکراری لینک**: کلید از `(rel, hreflang, type, sizes, resolved href)` ساخته می‌شود. یک canonical، یک `prev`، یک `next` و یک alternate برای هر زبان می‌ماند.
- **مدیای Open Graph**: تصویرها، ویدیوها و فایل‌های صوتی بر اساس نشانی کامل حذف تکراری می‌شوند. مدیای صفحه، مدیای پیش‌فرض را جایگزین می‌کند. تکراری‌های یک لایه با اطلاعات کامل‌تر نگه داشته می‌شوند.
- **مقادیر خالی**: رشته‌های خالی، رشته‌های فقط فاصله و فیلدهای نداشته حذف می‌شوند.
- **ترتیب**: تگ‌ها به ترتیب ثابت رندر می‌شوند تا خروجی در درخواست‌ها و تست‌ها پایدار بماند.

این رفتارها از [WHATWG HTML Living Standard](https://html.spec.whatwg.org/)، [RFC 6596](https://www.rfc-editor.org/rfc/rfc6596) برای لینک canonical، [RFC 8288](https://www.rfc-editor.org/rfc/rfc8288) برای هدر `Link`، [BCP 47](https://www.rfc-editor.org/rfc/bcp/bcp47.txt) و `hreflang` گوگل با `x-default`، مشخصات [تگ robots و `X-Robots-Tag` گوگل](https://developers.google.com/search/docs/crawling-indexing/robots-meta-tag) و [Bing Webmaster Guidelines](https://www.bing.com/webmasters/help/webmasters-guidelines-30fba23a) پیروی می‌کنند.

## Open Graph و Twitter/X Cards

Open Graph از [Open Graph Protocol](https://ogp.me/) برای همه نوع‌های شیء پیروی می‌کند. متادیتای Twitter/X از [مستندات X Cards](https://developer.x.com/en/docs/twitter-for-websites/cards/overview/abouts-cards) پیروی می‌کند.

همه نوع‌های Open Graph پشتیبانی می‌شوند: `Website`، `Article`، `Book`، `Profile`، `Product`، `MusicSong`، `MusicAlbum`، `MusicPlaylist`، `MusicRadioStation`، `VideoMovie`، `VideoEpisode`، `VideoTvShow`، `VideoOther`، `Place`، `Business` و `Custom`. تصویرها، ویدیوها و فایل‌های صوتی فیلدهای `secure_url`، نوع MIME، ابعاد و متن جایگزین دارند.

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

## JSON-LD و `@graph`

متدهای `Node::try_set` و `Node::try_push` در صورت خطای سریال‌سازی `Error::Serialization` برمی‌گردانند. متدهای `set` و `push` رفتار قبلی را نگه می‌دارند و خطا را log می‌کنند. سازنده‌های نوع‌دار schema در `laravel_seo::schema` هستند. خروجی از [W3C JSON-LD 1.1](https://www.w3.org/TR/json-ld11/) و [Schema.org](https://schema.org/) با `@graph` یکپارچه و پیوند `@id` پیروی می‌کند. هر مقدار نوع‌دار به `Node` عمومی تبدیل می‌شود. `SchemaGraph` گره‌هایی با `@id` یکسان را merge می‌کند، گره‌های بدون `@id` را با برابری JSON حذف تکراری می‌کند، مقادیر null و خالی را در همه عمق‌ها حذف می‌کند و در تگ script، رشته `</` را به `<\/` تبدیل می‌کند. `JsonLdMode::UnifiedGraph` یک script با `{"@context":"https://schema.org","@graph":[...]}` می‌سازد. `JsonLdMode::LinkedNodes` برای هر گره یک script جدا می‌سازد. همین گراف در `SeoPayload.json_ld` قرار می‌گیرد و به `laravel::head::Head` به‌صورت ورودی‌های معتبر schema اضافه می‌شود.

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

فهرست نوع‌های آماده شامل مقاله‌ها، نظرها، صفحه‌های وب، پرسش و پاسخ، breadcrumb، محصول و ارسال، دستور پخت، راهنمای مرحله‌ای، سازمان‌ها، کسب‌وکار محلی، افراد، رویدادها، شغل‌ها، دوره‌ها، رسانه، نرم‌افزار، مجموعه‌داده و مقدارهای مشترک مانند `SpeakableSpecification` و `DefinedTerm` / `DefinedTermSet` است. `SeoAudit` برای نوع‌های منسوخ rich result گوگل (`ClaimReview`، `SpecialAnnouncement`، `FAQPage`، `Course` و `SearchAction`) هشدار اطلاعاتی می‌دهد. این نوع‌ها برای AEO و پردازش موجودیت توسط LLM هنوز مفید هستند. این هشدارها از [Google Search Central Structured Data Gallery](https://developers.google.com/search/docs/appearance/structured-data/search-gallery) و یادداشت‌های منسوخ شدن rich result در سال‌های ۲۰۲۵ تا ۲۰۲۶ پیروی می‌کنند.

## سیاست `robots.txt` برای ربات‌های هوش مصنوعی

`RobotsPolicy` خروجی `robots.txt` را مطابق [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309) و به‌صورت ثابت رندر می‌کند. فهرست ربات‌های داخلی نام ربات‌های منتشرشده توسط [OpenAI](https://platform.openai.com/docs/bots) (`GPTBot`، `OAI-SearchBot`، `ChatGPT-User`)، [Google](https://developers.google.com/search/docs/crawling-indexing/overview-google-crawlers) (`Google-Extended`)، Anthropic (`ClaudeBot`، `Claude-SearchBot`، `Claude-User`) و Perplexity (`PerplexityBot`، `Perplexity-User`) را پوشش می‌دهد. `ContentSignal` از [Cloudflare Content Signals](https://contentsignals.org/) پیروی می‌کند. `ContentUsage` از واژگان `Content-Usage` در [IETF `aipref`](https://datatracker.ietf.org/wg/aipref/documents/) پیروی می‌کند. این ساختار فهرست داخلی ربات‌های جست‌وجو، بازیابی هوش مصنوعی، آموزش هوش مصنوعی و پیش‌نمایش شبکه‌های اجتماعی را دارد. چند preset برای انتخاب‌های رایج هم موجود است.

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

Presetها عبارت‌اند از `AllowAll`، `AllowSearchBlockTraining` (پیش‌فرض: جست‌وجو و بازیابی هوش مصنوعی را اجازه می‌دهد و آموزش را می‌بندد)، `AllowAllAiAgents`، `BlockAllAi`، `StrictPrivate` و `Custom`. قاعده‌های یک `User-agent` بدون حساسیت به بزرگی حروف merge می‌شوند. مقدارهای تکراری `Allow`، `Disallow`، `Sitemap:` و `Agentmap:` حذف می‌شوند. `advisories()` درباره تعارض Allow و Disallow، ربات‌های هوش مصنوعی که اجازه دارند در حالی که یک edge blocker مانند Cloudflare "AI Scrapers & Crawlers" ممکن است `robots.txt` را نادیده بگیرد، نشانی sitemap نامعتبر و نبود خط `Sitemap:` هنگام `expect_sitemaps(true)` هشدار می‌دهد.

ساخت `robots.txt` با CLI:

```bash
seo:robots --stdout
seo:robots --write public
seo:robots --validate
```

## نقشه سایت XML (`sitemap`) و پل `spatie-sitemap`

`SitemapBuilder` نشانی‌های مطلق HTTP(S) را بررسی می‌کند، مدخل‌های `noindex` را حذف می‌کند، XML را با escape سخت‌گیرانه می‌سازد، بر اساس `loc` حذف تکراری انجام می‌دهد و بر اساس تعداد URL (پیش‌فرض ۵۰٬۰۰۰) یا اندازه بایت (پیش‌فرض ۵۰ MiB) فایل‌ها و `<sitemapindex>` می‌سازد. این محدودیت‌ها با [Sitemaps XML Protocol 0.9](https://www.sitemaps.org/protocol.html) هم‌خوان هستند. افزونه‌های Image، Video، News و `xhtml:link` برای hreflang از [افزونه‌های نقشه سایت گوگل](https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview) پیروی می‌کنند.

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

`SitemapSource` به یک مخزن امکان می‌دهد نشانی‌ها را برگرداند (`fn sitemap_urls(&self, base_url: &str) -> Vec<SitemapUrl>`). برای مخزن‌های asynchronous، `AsyncSitemapSource` را پیاده کنید و آن را با `app.seo().async_sitemap_source(source)` ثبت کنید. متد `SeoRegistry::build_sitemap_async(&config)` منبع‌های sync و async را با هم await می‌کند. مسیر `/sitemap.xml` و دستور `seo:sitemap` از همین متد استفاده می‌کنند. `SitemapUrl::from_seo_document` و `SitemapUrl::from_seo_page` مدخل‌ها را از لایه‌های سئو می‌سازند و برای صفحه‌های `noindex` به‌صورت خودکار `None` برمی‌گردانند.

مسیر را با `seo.services.sitemap = true` روشن کنید تا `/sitemap.xml` و فایل‌های chunk سرو شوند. یا فایل‌ها را با CLI بسازید:

```bash
seo:sitemap --stdout
seo:sitemap --write public
```

با قابلیت `spatie-sitemap`، مقدارها را به `spatie_sitemap::Sitemap` تبدیل کنید:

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

## کشف اختیاری هوش مصنوعی، AEO و GEO

همه سرویس‌های اختیاری به‌صورت پیش‌فرض خاموش هستند. فقط مسیرهایی را که لازم دارید در `seo.services` روشن کنید:

- `robots_route` -> `GET /robots.txt`
- `sitemap` -> `GET /sitemap.xml` و فایل‌های chunk
- `ard` -> `GET /.well-known/ard.json` و `GET /.well-known/ai-catalog.json`
- `agent_skills` -> `GET /.well-known/agent-skills/index.json` و `GET /.well-known/agent-skills/{name}/SKILL.md`
- `webmcp` -> `GET /.well-known/webmcp.json`
- `llms` -> `GET /llms.txt` و `GET /llms-full.txt`
- `indexnow` -> `GET /{key}.txt` وقتی `IndexNowConfig` تنظیم شده باشد
- `http_headers_middleware` -> middleware اختیاری که هدرهای `X-Robots-Tag`، `Link` برای canonical و `Link` برای ARD را اضافه می‌کند. متد `SeoDocument::apply()` هدرهای صفحه را در context پنهان درخواست با کلید `laravel_seo:request_headers` ذخیره می‌کند. middleware ابتدا هدرهای صفحه را اعمال می‌کند و هدرهایی را که روی response تنظیم شده‌اند بازنویسی نمی‌کند. فقط وقتی `SeoDocument` اجرا نشده باشد از پیش‌فرض‌های global استفاده می‌کند
- `use_web_middleware` -> مسیرهای فعال کشف را در گروه middleware به نام `web` ثبت می‌کند (`.use_web_middleware(true)`). middlewareهای این گروه مثل security headers هم روی این مسیرها اجرا می‌شوند

### ARD (`ard`)

ARD v1.0 از [agenticresourcediscovery.org](https://agenticresourcediscovery.org/) و [RFC 8615](https://www.rfc-editor.org/rfc/rfc8615) برای مسیرهای well-known پیروی می‌کند. کاتالوگ ARD v1.0 شناسه‌های URN به شکل `urn:air:<domain>:<namespace>:<name>` را بررسی می‌کند. خروجی آن `ard.json` و مسیر قدیمی `ai-catalog.json` با هدر CORS `*` است و می‌تواند خط `Agentmap:` را ثبت کند.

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

مدخل‌ها را از provider یا سرویس با `app.seo().ard_entry(entry)` ثبت کنید و `seo.services.ard = true` را روشن کنید.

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

Agent Skills Discovery v0.2.0 از [agentskills.io](https://agentskills.io/) و [discovery schema](https://schemas.agentskills.io/discovery/0.2.0/schema.json) پیروی می‌کند. slug باید ۱ تا ۶۴ کاراکتر کوچک انگلیسی، رقم یا خط تیره باشد. خط تیره در ابتدا، انتها یا به‌صورت پشت سر هم مجاز نیست. فایل `SKILL.md` شامل frontmatter نوع YAML (`name`، `title`، `description` و `license` اختیاری) و بدنه Markdown است. وقتی `ard` فعال باشد، متد `index.register_in_ard(&mut catalog)` مهارت‌های منتشرشده را به کاتالوگ اضافه می‌کند. مهارت را با `app.seo().agent_skill(skill)` ثبت کنید و `seo.services.agent_skills = true` را روشن کنید.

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

WebMCP از قرارداد `modelContext.registerTool` در [webmcp.org](https://webmcp.org/) پیروی می‌کند. `WebMcpRegistry` ابزارها را بر اساس نام حذف تکراری می‌کند و نام، توضیح و ورودی JSON Schema را بررسی می‌کند. متد `render_register_script()` یک تگ `<script>` امن می‌سازد که ابتدا `document.modelContext?.registerTool(...)` را امتحان می‌کند و سپس به `navigator.modelContext?.registerTool(...)` برمی‌گردد. در این تگ رشته `</` به `<\/` تبدیل می‌شود. متد `render_register_script_with_nonce(nonce)` وقتی nonce پس از حذف فاصله‌ها خالی نباشد، تگ `<script nonce="...">...</script>` می‌سازد. nonce خالی تگ `<script>...</script>` می‌سازد. مقدار nonce با `escape_html` escape می‌شود تا رشته `"><script>` نتواند از ویژگی خارج شود و در CSP سخت‌گیرانه امن باشد. متد `declarative_form_attrs()` برای فرم HTML ویژگی‌های `toolname`، `tooldescription` و `toolautosubmit` را برمی‌گرداند. وقتی `ard` فعال باشد، ابزارها به‌صورت خودکار در کاتالوگ ARD ثبت می‌شوند. ابزارها را با `app.seo().webmcp_tool(tool)` یا `app.seo().try_webmcp_tool(...)` ثبت کنید و `seo.services.webmcp = true` را روشن کنید.

### `llms.txt` (`llms`)

`LlmsTxt` از [llmstxt.org](https://llmstxt.org/) پیروی می‌کند.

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

بخش‌ها را با `app.seo().llms_section(section)` ثبت کنید و `seo.services.llms = true` را برای `/llms.txt` و `/llms-full.txt` روشن کنید.

middleware به نام `laravel_seo::llms::markdown_for_agents` برای `Accept: text/markdown` است. یک `MarkdownPageResolver` را با `app.seo().markdown_resolver(|path: &str| ...)` ثبت کنید و این middleware را اضافه کنید. صفحه‌های منطبق، Markdown را با `Content-Type: text/markdown; charset=utf-8`، `Vary: Accept`، `x-markdown-tokens` و در صورت وجود `Content-Signal` از سیاست robots برمی‌گردانند. اگر resolver موردی پیدا نکند، وقتی محتوای LLM تنظیم شده باشد `llms-full.txt` برگردانده می‌شود. در غیر این صورت درخواست به handler عادی می‌رسد. پاسخ‌های عادی هدر `Vary: Accept` می‌گیرند.

### IndexNow (`indexnow`)

IndexNow از [مستندات IndexNow](https://www.indexnow.org/documentation) برای ارسال GET برای یک نشانی و POST دسته‌ای پیروی می‌کند. موتورهای همکار شامل Bing، Yandex، Naver و Seznam هستند.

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

کلید باید ۸ تا ۱۲۸ کاراکتر الفبایی انگلیسی باشد. نشانی‌ها باید مطلق HTTP(S) و روی میزبان تنظیم‌شده باشند. هر POST حداکثر ۱۰٬۰۰۰ نشانی را در یک دسته می‌فرستد. برای سرو کردن `/{key}.txt` مقدار `seo.indexnow = Some(config)` را تنظیم کنید و `seo.services.indexnow = true` را روشن کنید. برای ارسال در محیط production، متد `IndexNowClient::with_laravel_http(config)` از `LaravelIndexNowTransport` و `laravel::http::client` با timeout قابل تنظیم (پیش‌فرض ۱۰ ثانیه) استفاده می‌کند. پاسخ‌های `200` و `202` موفق هستند. پاسخ‌های `400`، `403` و `422` خطای `Error::Validation` می‌دهند. خطاهای `5xx`، timeout و شبکه خطای `Error::Io` می‌دهند. برای انتقال دلخواه، `IndexNowTransport` را پیاده کنید. در تست‌ها از `IndexNowFake` یا `laravel::http::client::fake()` استفاده کنید.

## دستورهای CLI

دستورها توسط `SeoServiceProvider` کشف می‌شوند و `--write <DIR>`، `--stdout` و `--validate` را پشتیبانی می‌کنند. دستور وابسته به یک قابلیت، فقط وقتی آن قابلیت کامپایل شده باشد موجود است.

| دستور | قابلیت | خروجی |
|---|---|---|
| `seo:robots` | هسته | `robots.txt` |
| `seo:sitemap` | `sitemap` | `sitemap.xml` یا ایندکس `sitemap.xml` به‌همراه فایل‌های `sitemap-{n}.xml` |
| `seo:ard` | `ard` | `ard.json` و `ai-catalog.json` |
| `seo:skills` | `agent-skills` | `agent-skills/index.json` و `agent-skills/{name}/SKILL.md` |
| `seo:llms` | `llms` | `llms.txt` و `llms-full.txt` |
| `seo:audit` | هسته | گزارش بررسی سند، هشدارهای robots، ARD و اعتبارسنجی sitemap |

## عیب‌یابی و بررسی

`SeoDocument::audit()` یک `SeoAudit` برمی‌گرداند که شامل `Diagnostic`هایی با فیلدهای `code`، `message`، `severity` و `field` است. بررسی‌های سند شامل نبود یا طولانی بودن عنوان و توضیح، نبود canonical، نبود تصویر Open Graph، نبود متن جایگزین برای تصویر، نشانی نسبی تصویر بدون `base_url` و تعارض `noindex` با canonical است. گره‌های schema برای نوع‌های منسوخ rich result گوگل هشدار اطلاعاتی اضافه می‌کنند. سیاست‌های robots و ARD هم `advisories()` یا `audit()` خود را دارند و دستور `seo:audit` همه را با هم ترکیب می‌کند.

```bash
seo:audit --stdout
seo:audit --write build/seo
seo:audit --validate
```

## این بسته چه کاری انجام نمی‌دهد

- مرورگر بدون رابط کاربری اجرا نمی‌کند و سایت را خزنده نمی‌کند. متادیتا و XML نقشه سایت را از داده و تنظیمات شما می‌سازد.
- قاعده‌های CDN یا edge مثل Cloudflare "AI Scrapers & Crawlers" را تغییر نمی‌دهد. `RobotsPolicy::advisories()` فقط وقتی ربات‌های هوش مصنوعی اجازه دارند و ممکن است تنظیم edge روی `robots.txt` اثر بگذارد هشدار می‌دهد.
- درخواست HTTP برای IndexNow نمی‌فرستد. `IndexNowClient` کار را به یک پیاده‌سازی `IndexNowTransport` می‌سپارد و `IndexNowFake` برای تست است.
- مسیرها، middleware و سندهای کشف اختیاری به‌صورت پیش‌فرض خاموش هستند. تا زمانی که کلید مربوط در `seo.services` روشن نشود چیزی سرو نمی‌شود.
- محتوای صفحه‌ها را بازنویسی یا ترجمه نمی‌کند. عنوان، توضیح و مقدارهای schema از لایه‌های شما گرفته می‌شوند.

## مجوز

تحت مجوز Apache License, Version 2.0 یا MIT، به انتخاب شما.

## خلاصه

`laravel-rust-seo` برای اپلیکیشن‌های ساخته‌شده با Laravel for Rust، لایه سئوی دو سطحی می‌دهد: تنظیمات سایت در `SeoConfig` و متادیتای هر صفحه یا مدل در `SeoPage` و `Seoable`. موتور `SeoDocument` لایه‌ها را ادغام می‌کند، تگ‌های تکراری را حذف می‌کند، نشانی canonical را نرمال می‌کند و خروجی را برای `laravel::head`، Inertia، JSON API و HTML آماده می‌کند. این بسته همچنین Meta tags، Open Graph، Twitter/X Cards، JSON-LD با `@graph`، سیاست `robots.txt` برای ربات‌های هوش مصنوعی، نقشه سایت XML و ماژول‌های اختیاری ARD، Agent Skills، WebMCP، `llms.txt` و IndexNow را پوشش می‌دهد. همه سرویس‌های اختیاری به‌صورت پیش‌فرض خاموش هستند و با `OptionalServicesConfig` روشن می‌شوند.
