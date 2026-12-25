use laravel::head::Head;
use laravel_seo::{
    BotDirectives, CanonicalPolicy, DublinCore, Error, ErrorPageConfig, FeedLink, GeoMeta,
    Hreflang, IconLink, ImagePreview, LinkTag, MetaTag, OgArticle, OgBook, OgBusiness, OgImage,
    OgMusic, OgPlace, OgProduct, OgProfile, OgType, OgVideoDetails, OpenGraph, ReferrerPolicy,
    ResourceHint, RobotsDirective, SeoConfig, SeoContext, SeoDocument, SeoPage, Seoable, Severity,
    ThemeColor, TitleTemplate, TwitterApp, TwitterAppTarget, TwitterCard, TwitterCardKind,
    TwitterPlayer, VerificationConfig, escape_html,
};

fn base_config() -> SeoConfig {
    SeoConfig::new("Example").base_url("https://example.com")
}

fn doc_for(page: SeoPage) -> SeoDocument {
    let config = base_config();
    let ctx = SeoContext::new("https://example.com/page");
    SeoDocument::build(&config, &ctx).merge(page).finalize()
}

fn html_for(page: SeoPage) -> String {
    doc_for(page).render_html()
}

#[test]
fn config_defaults_disable_optional_services_and_mark_error_pages_noindex_follow() {
    let config = SeoConfig::new("Example");
    let services = &config.services;
    assert!(!services.robots_route);
    assert!(!services.sitemap);
    assert!(!services.ard);
    assert!(!services.agent_skills);
    assert!(!services.webmcp);
    assert!(!services.llms);
    assert!(!services.indexnow);
    assert!(!services.http_headers_middleware);

    let expected = vec![RobotsDirective::NoIndex, RobotsDirective::Follow];
    assert_eq!(config.error_pages.not_found.robots, expected);
    assert_eq!(config.error_pages.server_error.robots, expected);
    assert_eq!(
        config
            .error_pages
            .for_status(404)
            .map(|page| page.robots.clone()),
        Some(expected.clone())
    );
    assert_eq!(
        config
            .error_pages
            .for_status(503)
            .map(|page| page.robots.clone()),
        Some(expected)
    );

    let custom = ErrorPageConfig::new()
        .title("Not found")
        .description("Missing page");
    assert_eq!(custom.title.as_deref(), Some("Not found"));
    assert_eq!(
        custom.robots,
        vec![RobotsDirective::NoIndex, RobotsDirective::Follow]
    );
}

#[test]
fn title_template_validation_and_error_variants() {
    let template = TitleTemplate::parse("%s | Example").expect("valid template");
    assert_eq!(template.render("About"), "About | Example");

    let missing = TitleTemplate::parse("No placeholder");
    assert!(matches!(missing, Err(Error::InvalidTitleTemplate(_))));

    let twice = TitleTemplate::parse("%s and %s");
    assert!(matches!(twice, Err(Error::InvalidTitleTemplate(_))));

    let config_result = SeoConfig::new("Example").try_title_template("broken");
    assert!(matches!(config_result, Err(Error::InvalidTitleTemplate(_))));

    let page_result = SeoPage::new().try_title_template("broken");
    assert!(matches!(page_result, Err(Error::InvalidTitleTemplate(_))));

    let directive = RobotsDirective::parse("max-image-preview:huge");
    assert!(matches!(directive, Err(Error::InvalidDirective(_))));

    assert_eq!(
        RobotsDirective::parse("max-snippet:-1").expect("parses"),
        RobotsDirective::MaxSnippet(-1)
    );
    assert_eq!(
        RobotsDirective::parse("max-image-preview:large").expect("parses"),
        RobotsDirective::MaxImagePreview(ImagePreview::Large)
    );
    assert_eq!(
        RobotsDirective::parse("unavailable_after:2026-01-01").expect("parses"),
        RobotsDirective::UnavailableAfter("2026-01-01".to_owned())
    );
    assert_eq!(
        RobotsDirective::parse("noai").expect("parses"),
        RobotsDirective::NoAi
    );
    assert_eq!(
        RobotsDirective::Custom("nocache".to_owned()).directive(),
        "nocache"
    );
    assert_eq!(
        RobotsDirective::MaxImagePreview(ImagePreview::Standard).directive(),
        "max-image-preview:standard"
    );
    assert_eq!(ImagePreview::None.as_str(), "none");
}

#[test]
fn all_open_graph_types_render_their_type_and_properties() {
    let cases: Vec<(OgType, &str, Vec<&str>)> = vec![
        (OgType::Website, "website", vec![]),
        (
            OgType::Article(
                OgArticle::new()
                    .published_time("2026-01-01T00:00:00Z")
                    .modified_time("2026-01-02T00:00:00Z")
                    .expiration_time("2027-01-01T00:00:00Z")
                    .author("Alice")
                    .author("Bob")
                    .section("News")
                    .tag("rust")
                    .tag("seo"),
            ),
            "article",
            vec![
                "article:published_time",
                "article:modified_time",
                "article:expiration_time",
                "article:author",
                "article:section",
                "article:tag",
            ],
        ),
        (
            OgType::Book(
                OgBook::new()
                    .author("Alice")
                    .isbn("978-1")
                    .release_date("2026-03-01")
                    .tag("fiction"),
            ),
            "book",
            vec!["book:author", "book:isbn", "book:release_date", "book:tag"],
        ),
        (
            OgType::Profile(
                OgProfile::new()
                    .first_name("Ada")
                    .last_name("Lovelace")
                    .username("ada")
                    .gender("female"),
            ),
            "profile",
            vec![
                "profile:first_name",
                "profile:last_name",
                "profile:username",
                "profile:gender",
            ],
        ),
        (
            OgType::Product(
                OgProduct::new()
                    .price_amount("19.99")
                    .price_currency("USD")
                    .sale_price_amount("14.99")
                    .sale_price_currency("USD")
                    .availability("in stock")
                    .condition("new")
                    .brand("Example")
                    .retailer_item_id("sku-1")
                    .category("Shoes")
                    .isbn("978-2")
                    .ean("1234567890123")
                    .upc("012345678905"),
            ),
            "product",
            vec![
                "product:price:amount",
                "product:price:currency",
                "product:sale_price:amount",
                "product:sale_price:currency",
                "product:availability",
                "product:condition",
                "product:brand",
                "product:retailer_item_id",
                "product:category",
                "product:isbn",
                "product:ean",
                "product:upc",
            ],
        ),
        (
            OgType::MusicSong(
                OgMusic::new()
                    .duration(180)
                    .album("Album")
                    .musician("Artist")
                    .song("Track"),
            ),
            "music.song",
            vec![
                "music:duration",
                "music:album",
                "music:musician",
                "music:song",
            ],
        ),
        (
            OgType::MusicAlbum(OgMusic::new().album("Album")),
            "music.album",
            vec!["music:album"],
        ),
        (
            OgType::MusicPlaylist(OgMusic::new().song("Track")),
            "music.playlist",
            vec!["music:song"],
        ),
        (
            OgType::MusicRadioStation(OgMusic::new().musician("Host")),
            "music.radio_station",
            vec!["music:musician"],
        ),
        (
            OgType::VideoMovie(
                OgVideoDetails::new()
                    .actor("Actor")
                    .director("Director")
                    .writer("Writer")
                    .duration(7200)
                    .release_date("2026-02-01")
                    .tag("clip")
                    .series("Series"),
            ),
            "video.movie",
            vec![
                "video:actor",
                "video:director",
                "video:writer",
                "video:duration",
                "video:release_date",
                "video:tag",
                "video:series",
            ],
        ),
        (
            OgType::VideoEpisode(OgVideoDetails::new().series("S1E1")),
            "video.episode",
            vec!["video:series"],
        ),
        (
            OgType::VideoTvShow(OgVideoDetails::new().actor("Actor")),
            "video.tv_show",
            vec!["video:actor"],
        ),
        (
            OgType::VideoOther(OgVideoDetails::new().director("Director")),
            "video.other",
            vec!["video:director"],
        ),
        (
            OgType::Place(
                OgPlace::new()
                    .latitude("35.7")
                    .longitude("51.4")
                    .altitude("1200"),
            ),
            "place",
            vec![
                "place:location:latitude",
                "place:location:longitude",
                "place:location:altitude",
            ],
        ),
        (
            OgType::Business(
                OgBusiness::new()
                    .name("Example Co")
                    .street_address("1 Main St")
                    .locality("Tehran")
                    .region("Tehran")
                    .postal_code("12345")
                    .country_name("Iran")
                    .phone_number("+98 21 0000")
                    .website("https://example.com"),
            ),
            "business",
            vec![
                "business:name",
                "business:contact_data:street_address",
                "business:contact_data:locality",
                "business:contact_data:region",
                "business:contact_data:postal_code",
                "business:contact_data:country_name",
                "business:contact_data:phone_number",
                "business:contact_data:website",
            ],
        ),
        (
            OgType::Custom("event.party".to_owned()),
            "event.party",
            vec![],
        ),
    ];

    for (kind, expected_type, expected_properties) in cases {
        let html = html_for(
            SeoPage::new()
                .title("Page")
                .open_graph(OpenGraph::new().kind(kind)),
        );
        assert!(
            html.contains(&format!(
                "<meta property=\"og:type\" content=\"{expected_type}\">"
            )),
            "missing og:type for {expected_type}: {html}"
        );
        for property in expected_properties {
            assert!(
                html.contains(&format!("property=\"{property}\"")),
                "missing {property} for {expected_type}: {html}"
            );
        }
    }
}

#[test]
fn all_twitter_card_types_render() {
    let summary = html_for(
        SeoPage::new().twitter(
            TwitterCard::summary()
                .site("@example")
                .site_id("11")
                .creator("@alice")
                .creator_id("22")
                .title("Card title")
                .description("Card description")
                .image("/card.jpg")
                .image_alt("Card alt")
                .label("Reading time", "5 min")
                .label("Category", "Tech"),
        ),
    );
    assert!(summary.contains("<meta name=\"twitter:card\" content=\"summary\">"));
    assert!(summary.contains("<meta name=\"twitter:site\" content=\"@example\">"));
    assert!(summary.contains("<meta name=\"twitter:site:id\" content=\"11\">"));
    assert!(summary.contains("<meta name=\"twitter:creator\" content=\"@alice\">"));
    assert!(summary.contains("<meta name=\"twitter:creator:id\" content=\"22\">"));
    assert!(summary.contains("<meta name=\"twitter:title\" content=\"Card title\">"));
    assert!(summary.contains("<meta name=\"twitter:description\" content=\"Card description\">"));
    assert!(
        summary.contains("<meta name=\"twitter:image\" content=\"https://example.com/card.jpg\">")
    );
    assert!(summary.contains("<meta name=\"twitter:image:alt\" content=\"Card alt\">"));
    assert!(summary.contains("<meta name=\"twitter:label1\" content=\"Reading time\">"));
    assert!(summary.contains("<meta name=\"twitter:data1\" content=\"5 min\">"));
    assert!(summary.contains("<meta name=\"twitter:label2\" content=\"Category\">"));
    assert!(summary.contains("<meta name=\"twitter:data2\" content=\"Tech\">"));

    let large = html_for(SeoPage::new().twitter(TwitterCard::summary_large_image()));
    assert!(large.contains("<meta name=\"twitter:card\" content=\"summary_large_image\">"));

    let player = html_for(
        SeoPage::new().twitter(TwitterCard::player(
            TwitterPlayer::new("https://example.com/player", 640, 360)
                .stream("https://example.com/video.mp4")
                .stream_content_type("video/mp4"),
        )),
    );
    assert!(player.contains("<meta name=\"twitter:card\" content=\"player\">"));
    assert!(
        player.contains("<meta name=\"twitter:player\" content=\"https://example.com/player\">")
    );
    assert!(player.contains("<meta name=\"twitter:player:width\" content=\"640\">"));
    assert!(player.contains("<meta name=\"twitter:player:height\" content=\"360\">"));
    assert!(player.contains(
        "<meta name=\"twitter:player:stream\" content=\"https://example.com/video.mp4\">"
    ));
    assert!(
        player.contains("<meta name=\"twitter:player:stream:content_type\" content=\"video/mp4\">")
    );

    let app = html_for(
        SeoPage::new().twitter(TwitterCard::app(
            TwitterApp::new()
                .country("US")
                .iphone(
                    TwitterAppTarget::new("123")
                        .name("Example iOS")
                        .url("example://ios"),
                )
                .ipad(TwitterAppTarget::new("456"))
                .googleplay(TwitterAppTarget::new("com.example")),
        )),
    );
    assert!(app.contains("<meta name=\"twitter:card\" content=\"app\">"));
    assert!(app.contains("<meta name=\"twitter:app:country\" content=\"US\">"));
    assert!(app.contains("<meta name=\"twitter:app:name:iphone\" content=\"Example iOS\">"));
    assert!(app.contains("<meta name=\"twitter:app:id:iphone\" content=\"123\">"));
    assert!(app.contains("<meta name=\"twitter:app:url:iphone\" content=\"example://ios\">"));
    assert!(app.contains("<meta name=\"twitter:app:id:ipad\" content=\"456\">"));
    assert!(app.contains("<meta name=\"twitter:app:id:googleplay\" content=\"com.example\">"));
}

struct PostModel;

impl Seoable for PostModel {
    fn seo(&self, ctx: &SeoContext) -> SeoPage {
        SeoPage::new()
            .title("Post One")
            .description("Model description")
            .keywords(["rust", "seo", "rust"])
            .authors(["Alice", "alice"])
            .publisher("Example Press")
            .open_graph(
                OpenGraph::new()
                    .kind(OgType::Article(
                        OgArticle::new().author("Alice").tag("rust"),
                    ))
                    .image(OgImage::new("/images/post.jpg").alt("Post image")),
            )
            .hreflang(Hreflang::new("en", "/en/post"))
            .hreflang(Hreflang::x_default("/post"))
            .prev("/posts?page=1")
            .next("/posts?page=3")
            .hint(ResourceHint::preconnect("https://cdn.example.com"))
            .feed(FeedLink::rss("/feed.xml").title("Blog"))
            .icon(
                IconLink::icon("/favicon.svg")
                    .mime_type("image/svg+xml")
                    .sizes("any"),
            )
            .geo(
                GeoMeta::new()
                    .region("IR-TE")
                    .placename("Tehran")
                    .position("35.7;51.4")
                    .icbm("35.7, 51.4"),
            )
            .dublin_core(
                DublinCore::new()
                    .title("Post One")
                    .creator("Alice")
                    .language(ctx.locale.clone().unwrap_or_default()),
            )
            .theme_color(ThemeColor::new("#111111").media("(prefers-color-scheme: dark)"))
            .referrer(ReferrerPolicy::StrictOriginWhenCrossOrigin)
            .bot_directive(
                BotDirectives::gpt_bot()
                    .directive(RobotsDirective::NoIndex)
                    .directive(RobotsDirective::NoAi),
            )
            .meta(MetaTag::name("Custom", "low"))
    }
}

#[test]
fn layer_one_two_and_override_merge_deduplicate_and_normalize() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .try_title_template("%s | Example")
        .expect("valid template")
        .default_description("Default description")
        .default_robots([RobotsDirective::Index, RobotsDirective::Follow])
        .verifications(
            VerificationConfig::new()
                .google("google-token")
                .bing("bing-token"),
        )
        .default_hreflangs([Hreflang::new("en", "/en"), Hreflang::x_default("/")])
        .default_og(
            OpenGraph::new()
                .image(OgImage::new("/default.jpg").alt("Default"))
                .locale("en_US"),
        )
        .default_twitter(TwitterCard::summary().site("@example").site_id("42"));

    let ctx =
        SeoContext::new("https://example.com/posts/1?utm_source=newsletter#top").locale("en_US");

    let override_page = SeoPage::new()
        .title("Override Title")
        .canonical("/posts/1?utm_source=news&utm_medium=email&fbclid=abc&gclid=xyz&page=2")
        .hreflang(Hreflang::new("EN", "/en/override"))
        .prev("/posts?page=0")
        .open_graph(
            OpenGraph::new().image(OgImage::new("/hero.jpg")).image(
                OgImage::new("/hero.jpg")
                    .alt("Hero")
                    .size(1200, 630)
                    .mime_type("image/jpeg"),
            ),
        )
        .meta(MetaTag::name("CUSTOM", "high"))
        .meta(MetaTag::name("custom", "highest"))
        .meta(MetaTag::name("theme-color", "#ffffff"))
        .link(LinkTag::new("Preload", "/app.js").attr("as", "script"))
        .link(LinkTag::new("preload", "https://example.com/app.js").attr("AS", "script"));

    let doc = SeoDocument::build(&config, &ctx)
        .merge_model(&PostModel)
        .merge(override_page)
        .finalize();

    assert_eq!(doc.title.as_deref(), Some("Override Title | Example"));
    assert_eq!(doc.description.as_deref(), Some("Model description"));
    assert_eq!(
        doc.canonical.as_deref(),
        Some("https://example.com/posts/1?page=2")
    );

    // Meta dedup: case-insensitive name wins once, media variants stay separate.
    let customs: Vec<&MetaTag> = doc
        .meta
        .iter()
        .filter(|tag| tag.name.eq_ignore_ascii_case("custom"))
        .collect();
    assert_eq!(customs.len(), 1);
    assert_eq!(customs[0].content, "highest");
    assert!(doc.meta.iter().any(|tag| tag.name == "theme-color"
        && tag.media.as_deref() == Some("(prefers-color-scheme: dark)")));
    assert!(doc.meta.iter().any(|tag| tag.name == "theme-color"
        && tag.media.as_deref() == Some("(prefers-color-scheme: dark)")));
    assert!(
        doc.meta.iter().any(|tag| tag.name == "theme-color"
            && tag.media.is_none()
            && tag.content == "#ffffff")
    );
    let theme_color_count = doc
        .meta
        .iter()
        .filter(|tag| tag.name == "theme-color")
        .count();
    assert_eq!(theme_color_count, 2);

    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "keywords" && tag.content == "rust, seo")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "author" && tag.content == "Alice")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "publisher" && tag.content == "Example Press")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "google-site-verification" && tag.content == "google-token")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "msvalidate.01" && tag.content == "bing-token")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "GPTBot" && tag.content == "noindex, noai")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "referrer" && tag.content == "strict-origin-when-cross-origin")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "DC.title" && tag.content == "Post One")
    );
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "geo.region" && tag.content == "IR-TE")
    );

    // Links dedup: one canonical, one prev, one next, one hreflang per locale,
    // one preload link even when duplicates differ in case or attribute case.
    let canonical_links: Vec<&LinkTag> = doc
        .links
        .iter()
        .filter(|link| link.rel == "canonical")
        .collect();
    assert_eq!(canonical_links.len(), 1);
    assert_eq!(
        canonical_links[0].href,
        "https://example.com/posts/1?page=2"
    );
    assert_eq!(
        doc.links
            .iter()
            .filter(|link| link.rel == "prev")
            .map(|link| link.href.as_str())
            .collect::<Vec<_>>(),
        vec!["https://example.com/posts?page=0"]
    );
    assert_eq!(
        doc.links
            .iter()
            .filter(|link| link.rel == "next")
            .map(|link| link.href.as_str())
            .collect::<Vec<_>>(),
        vec!["https://example.com/posts?page=3"]
    );
    assert_eq!(
        doc.pagination.prev.as_deref(),
        Some("https://example.com/posts?page=0")
    );
    assert_eq!(
        doc.pagination.next.as_deref(),
        Some("https://example.com/posts?page=3")
    );

    let en_links: Vec<&LinkTag> = doc
        .links
        .iter()
        .filter(|link| link.rel == "alternate" && link.attribute("hreflang") == Some("EN"))
        .collect();
    assert_eq!(en_links.len(), 1);
    assert_eq!(en_links[0].href, "https://example.com/en/override");
    assert!(doc.links.iter().any(|link| link.rel == "alternate"
        && link.attribute("hreflang") == Some("x-default")
        && link.href == "https://example.com/post"));
    assert_eq!(doc.hreflangs.len(), 2);

    let preloads: Vec<&LinkTag> = doc
        .links
        .iter()
        .filter(|link| link.rel.eq_ignore_ascii_case("preload"))
        .collect();
    assert_eq!(preloads.len(), 1);
    assert_eq!(preloads[0].href, "https://example.com/app.js");
    assert!(
        doc.links
            .iter()
            .any(|link| link.rel == "preconnect" && link.href == "https://cdn.example.com/")
    );
    assert!(doc.links.iter().any(|link| link.rel == "alternate"
        && link.attribute("type") == Some("application/rss+xml")
        && link.href == "https://example.com/feed.xml"));
    assert!(
        doc.links
            .iter()
            .any(|link| link.rel == "icon" && link.href == "https://example.com/favicon.svg")
    );
    assert!(
        doc.links
            .iter()
            .filter(|link| link.rel == "canonical")
            .count()
            == 1
    );

    // Open Graph media dedup: defaults replaced, duplicates collapsed to richest.
    assert_eq!(doc.open_graph.images.len(), 1);
    let image = &doc.open_graph.images[0];
    assert_eq!(image.url, "https://example.com/hero.jpg");
    assert_eq!(image.alt.as_deref(), Some("Hero"));
    assert_eq!(image.width, Some(1200));
    assert_eq!(image.height, Some(630));
    assert_eq!(image.mime_type.as_deref(), Some("image/jpeg"));
    assert_eq!(doc.open_graph.kind.as_str(), "article");
    assert_eq!(
        doc.open_graph.title.as_deref(),
        Some("Override Title | Example")
    );
    assert_eq!(
        doc.open_graph.description.as_deref(),
        Some("Model description")
    );
    assert_eq!(
        doc.open_graph.url.as_deref(),
        Some("https://example.com/posts/1?page=2")
    );
    assert_eq!(doc.open_graph.site_name.as_deref(), Some("Example"));
    assert_eq!(doc.open_graph.locale.as_deref(), Some("en_US"));

    // Twitter inherits defaults and falls back to Open Graph values.
    assert_eq!(doc.twitter.card, TwitterCardKind::Summary);
    assert_eq!(doc.twitter.site.as_deref(), Some("@example"));
    assert_eq!(doc.twitter.site_id.as_deref(), Some("42"));
    assert_eq!(
        doc.twitter.title.as_deref(),
        Some("Override Title | Example")
    );
    assert_eq!(
        doc.twitter.description.as_deref(),
        Some("Model description")
    );
    assert_eq!(
        doc.twitter.image.as_deref(),
        Some("https://example.com/hero.jpg")
    );
    assert_eq!(doc.twitter.image_alt.as_deref(), Some("Hero"));

    // Deterministic ordering: rendering twice gives identical output, and
    // description sorts before robots before keywords.
    let first = doc.render_html();
    let second = doc.render_html();
    assert_eq!(first, second);
    let description_pos = first
        .find("name=\"description\"")
        .expect("description present");
    let robots_pos = first.find("name=\"robots\"").expect("robots present");
    assert!(description_pos < robots_pos);
}

#[test]
fn tracking_params_are_stripped_and_relative_urls_expand() {
    let policy = CanonicalPolicy::new();
    let url = policy
        .normalize(
            "https://example.com/a?utm_source=x&utm_medium=y&fbclid=1&gclid=2&mc_cid=3&igshid=4&ref=5&page=2&utm_campaign=z",
            None,
        )
        .expect("normalizes");
    assert_eq!(url, "https://example.com/a?page=2");

    let kept = CanonicalPolicy::new()
        .keep_query_params(["page"])
        .normalize(
            "https://example.com/a?utm_source=x&page=2&foo=bar&fbclid=1",
            None,
        )
        .expect("normalizes");
    assert_eq!(kept, "https://example.com/a?page=2");

    let slash_on = CanonicalPolicy::new()
        .enforce_trailing_slash(true)
        .normalize("https://example.com/about?utm_source=x", None)
        .expect("normalizes");
    assert_eq!(slash_on, "https://example.com/about/");

    let slash_off = CanonicalPolicy::new()
        .enforce_trailing_slash(false)
        .normalize("https://example.com/about/?fbclid=1", None)
        .expect("normalizes");
    assert_eq!(slash_off, "https://example.com/about");

    let root = CanonicalPolicy::new()
        .enforce_trailing_slash(false)
        .normalize("https://example.com/?utm_source=x", None)
        .expect("normalizes");
    assert_eq!(root, "https://example.com/");

    let relative = policy
        .normalize("/about?utm_source=news", Some("https://example.com"))
        .expect("normalizes");
    assert_eq!(relative, "https://example.com/about");

    assert!(matches!(
        policy.normalize("/about", None),
        Err(Error::InvalidUrl { .. })
    ));
    assert!(matches!(
        policy.normalize("mailto:test@example.com", None),
        Err(Error::InvalidUrl { .. })
    ));

    let doc = SeoDocument::build(&base_config(), &SeoContext::new("/about?utm_source=news"))
        .merge(
            SeoPage::new()
                .title("About")
                .description("About us")
                .open_graph(OpenGraph::new().image(OgImage::new("/images/og.jpg").alt("OG"))),
        )
        .finalize();
    assert_eq!(doc.canonical.as_deref(), Some("https://example.com/about"));
    assert_eq!(
        doc.open_graph.images[0].url,
        "https://example.com/images/og.jpg"
    );
    assert_eq!(
        doc.open_graph.url.as_deref(),
        Some("https://example.com/about")
    );
}

#[test]
fn html_escaping_blocks_xss_in_title_meta_and_link_attributes() {
    let payload = "\"><script>alert(1)</script>";
    let page = SeoPage::new()
        .exact_title(format!("Title {payload}"))
        .description(format!("Description {payload}"))
        .canonical(format!("/page?q={payload}"))
        .open_graph(OpenGraph::new().image(OgImage::new("/img.jpg").alt(payload)))
        .meta(MetaTag::name(payload, payload))
        .link(
            LinkTag::new(payload, format!("/x?q={payload}"))
                .attr("data-x", payload)
                .attr("title", "it's <b>bold</b> & \"quoted\""),
        );

    let doc = doc_for(page);
    let html = doc.render_html();

    assert!(!html.contains("<script>"), "raw script tag leaked: {html}");
    assert!(!html.contains("onclick="), "raw attribute leaked: {html}");
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("&quot;&gt;&lt;script&gt;"));
    assert!(html.contains("&#x27;"));
    assert!(html.contains("&amp;"));
    assert!(!html.contains("it's"));
    assert!(!html.contains("\"><script>"));

    assert_eq!(escape_html("&<>\"'\""), "&amp;&lt;&gt;&quot;&#x27;&quot;");
}

#[test]
fn diagnostics_report_each_check() {
    let empty = SeoDocument::build(&SeoConfig::default(), &SeoContext::default()).finalize();
    let audit = empty.audit();
    assert!(audit.has_errors());
    assert_eq!(
        audit.find("missing_title").map(|item| item.severity),
        Some(Severity::Error)
    );
    assert_eq!(
        audit.find("missing_description").map(|item| item.severity),
        Some(Severity::Warning)
    );
    assert!(audit.find("missing_canonical").is_some());
    assert!(audit.find("missing_og_image").is_some());

    let long_title = "x".repeat(61);
    let long_description = "y".repeat(161);
    let long = doc_for(
        SeoPage::new()
            .exact_title(long_title)
            .description(long_description)
            .canonical("/long")
            .robots([RobotsDirective::Index]),
    );
    let long_audit = long.audit();
    assert!(long_audit.find("title_too_long").is_some());
    assert!(long_audit.find("description_too_long").is_some());
    assert!(!long_audit.has_errors());

    let missing_alt = SeoDocument::build(&SeoConfig::new("Example"), &SeoContext::default())
        .merge(
            SeoPage::new()
                .title("T")
                .description("D")
                .canonical("https://example.com/x")
                .open_graph(OpenGraph::new().image(OgImage::new("/relative.jpg"))),
        )
        .finalize();
    let audit = missing_alt.audit();
    assert!(audit.find("og_image_missing_alt").is_some());
    assert!(audit.find("relative_og_image_without_base_url").is_some());

    let conflict = doc_for(
        SeoPage::new()
            .title("Hidden")
            .description("Hidden page")
            .canonical("/hidden")
            .robots([RobotsDirective::NoIndex, RobotsDirective::Follow])
            .open_graph(OpenGraph::new().image(OgImage::new("https://example.com/x.jpg").alt("X"))),
    );
    let conflict_audit = conflict.audit();
    assert!(conflict_audit.find("noindex_canonical_conflict").is_some());

    let clean = doc_for(
        SeoPage::new()
            .title("Clean page")
            .description("Clean description")
            .canonical("/clean")
            .robots([RobotsDirective::Index, RobotsDirective::Follow])
            .open_graph(OpenGraph::new().image(OgImage::new("/clean.jpg").alt("Clean image"))),
    );
    assert!(
        clean.audit().is_empty(),
        "unexpected diagnostics: {:?}",
        clean.audit()
    );
}

#[test]
fn payload_serializes_for_frontends_and_http_headers_are_returned() {
    let doc = doc_for(
        SeoPage::new()
            .title("Payload page")
            .description("Payload description")
            .canonical("/payload?utm_source=x")
            .robots([RobotsDirective::NoIndex, RobotsDirective::Follow])
            .open_graph(OpenGraph::new().image(OgImage::new("/og.jpg").alt("OG image")))
            .twitter(TwitterCard::summary().site("@example")),
    );

    let headers = doc.http_headers();
    assert_eq!(
        headers,
        vec![
            ("X-Robots-Tag".to_owned(), "noindex, follow".to_owned()),
            (
                "Link".to_owned(),
                "<https://example.com/payload>; rel=\"canonical\"".to_owned()
            ),
        ]
    );

    let payload = doc.to_payload();
    assert_eq!(payload.title.as_deref(), Some("Payload page"));
    assert_eq!(payload.description.as_deref(), Some("Payload description"));
    assert_eq!(
        payload.canonical.as_deref(),
        Some("https://example.com/payload")
    );
    assert_eq!(payload.robots, vec!["noindex", "follow"]);
    assert!(payload.meta.iter().any(|meta| meta.name == "og:type"
        && meta.attribute == "property"
        && meta.content == "website"));
    assert!(payload.meta.iter().any(|meta| meta.name == "twitter:card"
        && meta.attribute == "name"
        && meta.content == "summary"));
    assert!(
        payload
            .links
            .iter()
            .any(|link| link.rel == "canonical" && link.href == "https://example.com/payload")
    );
    assert_eq!(payload.http_headers.len(), 2);
    assert!(
        payload
            .diagnostics
            .find("noindex_canonical_conflict")
            .is_some()
    );

    let json = serde_json::to_string(&payload).expect("serializes");
    let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
    assert_eq!(value["title"], "Payload page");
    assert_eq!(value["canonical"], "https://example.com/payload");
    assert_eq!(value["http_headers"][0]["name"], "X-Robots-Tag");
    assert_eq!(
        value["open_graph"]["images"][0]["url"],
        "https://example.com/og.jpg"
    );
    assert_eq!(value["twitter"]["card"], "Summary");
    assert!(value["meta"].is_array());
    assert!(value["links"].is_array());
    assert!(value["diagnostics"]["diagnostics"].is_array());

    let plain = doc_for(
        SeoPage::new()
            .exact_title("Plain")
            .description("Plain description")
            .open_graph(
                OpenGraph::new().image(OgImage::new("https://example.com/plain.jpg").alt("Plain")),
            ),
    );
    let plain_headers = plain.http_headers();
    assert_eq!(
        plain_headers,
        vec![(
            "Link".to_owned(),
            "<https://example.com/page>; rel=\"canonical\"".to_owned()
        )]
    );
}

#[test]
fn document_converts_to_laravel_head() {
    let doc = doc_for(
        SeoPage::new()
            .title("Head page")
            .description("Head description")
            .canonical("/head")
            .robots([
                RobotsDirective::Index,
                RobotsDirective::MaxImagePreview(ImagePreview::Large),
            ])
            .open_graph(
                OpenGraph::new()
                    .kind(OgType::Article(OgArticle::new().author("Alice")))
                    .image(
                        OgImage::new("/hero.jpg")
                            .alt("Hero")
                            .size(1200, 630)
                            .mime_type("image/jpeg")
                            .secure_url("https://cdn.example.com/hero.jpg"),
                    )
                    .video(
                        laravel_seo::OgVideo::new("/video.mp4")
                            .mime_type("video/mp4")
                            .size(1280, 720),
                    )
                    .audio(laravel_seo::OgAudio::new("/audio.mp3").mime_type("audio/mpeg")),
            )
            .twitter(
                TwitterCard::player(
                    TwitterPlayer::new("https://example.com/player", 640, 360)
                        .stream("https://example.com/video.mp4")
                        .stream_content_type("video/mp4"),
                )
                .site("@example")
                .label("Reading time", "3 min"),
            )
            .hreflang(Hreflang::new("en", "/en/head"))
            .hint(ResourceHint::preload("/app.js", "script"))
            .feed(FeedLink::atom("/feed.atom").title("Atom"))
            .icon(IconLink::apple_touch_icon("/apple.png").sizes("180x180"))
            .meta(MetaTag::http_equiv("refresh", "300"))
            .meta(MetaTag::name("theme-color", "#111111").media("(prefers-color-scheme: dark)"))
            .link(
                LinkTag::new("search", "/opensearch.xml")
                    .attr("type", "application/opensearchdescription+xml"),
            ),
    );

    let head: Head = doc.into_head().expect("converts");
    let from_ref: Head = Head::try_from(&doc).expect("converts from reference");
    let from_owned: Head = Head::try_from(doc.clone()).expect("converts from owned");
    let _ = (head, from_ref, from_owned);

    // Invalid attribute names are ignored rather than panicking.
    let hostile = doc_for(
        SeoPage::new()
            .exact_title("Hostile")
            .link(LinkTag::new("alternate", "/x").attr("bad name\"", "value")),
    );
    assert!(hostile.into_head().is_ok());
}

#[test]
fn empty_values_are_stripped_and_defaults_fall_back() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .default_title("Default Title")
        .default_description("Default Description");
    let ctx = SeoContext::new("https://example.com/page");
    let doc = SeoDocument::build(&config, &ctx)
        .merge(
            SeoPage::new()
                .title("   ")
                .description(" \t ")
                .canonical("  ")
                .meta(MetaTag::name("  ", "value"))
                .meta(MetaTag::name("empty-content", "   "))
                .meta(MetaTag::name("  padded  ", "  content  "))
                .link(LinkTag::new(" ", "/x"))
                .link(LinkTag::new("alternate", "   "))
                .keyword("  ")
                .keyword(" rust "),
        )
        .finalize();

    assert_eq!(doc.title.as_deref(), Some("Default Title"));
    assert_eq!(doc.description.as_deref(), Some("Default Description"));
    assert_eq!(doc.canonical.as_deref(), Some("https://example.com/page"));
    assert!(!doc.meta.iter().any(|tag| tag.name.is_empty()));
    assert!(!doc.meta.iter().any(|tag| tag.name == "empty-content"));
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "padded" && tag.content == "content")
    );
    assert!(!doc.links.iter().any(|link| link.rel.is_empty()));
    assert!(
        doc.meta
            .iter()
            .any(|tag| tag.name == "keywords" && tag.content == "rust")
    );
}

#[test]
fn higher_layer_media_and_custom_meta_replace_or_merge_as_expected() {
    let config = SeoConfig::new("Example").base_url("https://example.com");
    let ctx = SeoContext::new("https://example.com/page");
    let page = SeoPage::new()
        .title("Media")
        .description("Desc")
        .open_graph(
            OpenGraph::new()
                .image(OgImage::new("/a.jpg").alt("A"))
                .image(OgImage::new("/b.jpg"))
                .image(OgImage::new("/a.jpg").alt("A richer").size(600, 315)),
        )
        .meta(MetaTag::name("custom", "one").media("screen"))
        .meta(MetaTag::name("CUSTOM", "two").media("SCREEN"))
        .meta(MetaTag::name("custom", "three").media("print"));

    let doc = SeoDocument::build(&config, &ctx).merge(page).finalize();
    assert_eq!(doc.open_graph.images.len(), 2);
    assert_eq!(doc.open_graph.images[0].url, "https://example.com/a.jpg");
    assert_eq!(doc.open_graph.images[0].alt.as_deref(), Some("A richer"));
    assert_eq!(doc.open_graph.images[0].width, Some(600));
    assert_eq!(doc.open_graph.images[1].url, "https://example.com/b.jpg");

    let screen: Vec<&MetaTag> = doc
        .meta
        .iter()
        .filter(|tag| {
            tag.name.eq_ignore_ascii_case("custom") && tag.media.as_deref() == Some("SCREEN")
        })
        .collect();
    assert_eq!(screen.len(), 1);
    assert_eq!(screen[0].content, "two");
    assert!(doc.meta.iter().any(|tag| tag.name == "custom"
        && tag.media.as_deref() == Some("print")
        && tag.content == "three"));
}

#[test]
fn seo_config_from_env_reads_all_documented_variables() {
    let env = laravel::config::Env::from_iter([
        ("SEO_SITE_NAME", "Env Site"),
        ("SEO_BASE_URL", "https://env.example"),
        ("SEO_TITLE_TEMPLATE", "%s :: Env"),
        ("SEO_DEFAULT_DESCRIPTION", "Env description"),
        ("SEO_ROBOTS_PRESET", "block-all-ai"),
        ("SEO_ENABLE_ROBOTS", "true"),
        ("SEO_ENABLE_SITEMAP", "1"),
        ("SEO_ENABLE_ARD", "on"),
        ("SEO_ENABLE_AGENT_SKILLS", "yes"),
        ("SEO_ENABLE_WEBMCP", "true"),
        ("SEO_ENABLE_LLMS", "1"),
        ("SEO_ENABLE_INDEXNOW", "on"),
        ("SEO_HTTP_HEADERS", "yes"),
        ("SEO_USE_WEB_MIDDLEWARE", "true"),
    ]);
    let config = SeoConfig::from_env(&env);
    assert_eq!(config.site_name, "Env Site");
    assert_eq!(config.base_url.as_deref(), Some("https://env.example"));
    assert_eq!(
        config
            .title_template
            .as_ref()
            .map(|template| template.render("About")),
        Some("About :: Env".to_owned())
    );
    assert_eq!(
        config.default_description.as_deref(),
        Some("Env description")
    );
    assert_eq!(
        config.robots.preset(),
        &laravel_seo::RobotsPreset::BlockAllAi
    );
    assert!(config.services.robots_route);
    assert!(config.services.sitemap);
    assert!(config.services.ard);
    assert!(config.services.agent_skills);
    assert!(config.services.webmcp);
    assert!(config.services.llms);
    assert!(config.services.indexnow);
    assert!(config.services.http_headers_middleware);
    assert!(config.services.use_web_middleware);

    let defaults = SeoConfig::from_env(&laravel::config::Env::default());
    assert_eq!(defaults.site_name, "");
    assert_eq!(defaults.base_url, None);
    assert_eq!(
        defaults.robots.preset(),
        &laravel_seo::RobotsPreset::AllowSearchBlockTraining
    );
    assert!(!defaults.services.robots_route);
    assert!(!defaults.services.sitemap);
    assert!(!defaults.services.ard);
    assert!(!defaults.services.agent_skills);
    assert!(!defaults.services.webmcp);
    assert!(!defaults.services.llms);
    assert!(!defaults.services.indexnow);
    assert!(!defaults.services.http_headers_middleware);
    assert!(!defaults.services.use_web_middleware);
}
