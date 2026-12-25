use laravel_seo::{
    BotCategory, BotRegistry, ContentSignal, ContentUsage, RobotsPolicy, RobotsPreset, RobotsRule,
    Severity,
};

#[test]
fn bot_registry_covers_all_search_ai_and_social_crawlers() {
    let registry = BotRegistry::builtin();
    assert_eq!(registry.by_category(BotCategory::Search).len(), 7);
    assert_eq!(registry.by_category(BotCategory::AiSearch).len(), 8);
    assert_eq!(registry.by_category(BotCategory::AiTraining).len(), 11);
    assert_eq!(registry.by_category(BotCategory::SocialPreview).len(), 6);
    assert_eq!(registry.all().len(), 32);

    for expected in [
        "Googlebot",
        "Googlebot-Image",
        "Bingbot",
        "Applebot",
        "DuckDuckBot",
        "Yandex",
        "Baiduspider",
        "OAI-SearchBot",
        "ChatGPT-User",
        "Claude-SearchBot",
        "Claude-User",
        "PerplexityBot",
        "Perplexity-User",
        "DuckAssistBot",
        "MistralAI-User",
        "GPTBot",
        "ClaudeBot",
        "Google-Extended",
        "Applebot-Extended",
        "CCBot",
        "Bytespider",
        "Meta-ExternalAgent",
        "Amazonbot",
        "Cohere-ai",
        "Diffbot",
        "Omgilibot",
        "Twitterbot",
        "facebookexternalhit",
        "LinkedInBot",
        "TelegramBot",
        "WhatsApp",
        "Slackbot",
    ] {
        assert!(
            registry.find(expected).is_some(),
            "missing built-in bot {expected}"
        );
    }
    assert_eq!(
        registry
            .find("googlebot")
            .map(|bot| bot.user_agent.as_str()),
        Some("Googlebot")
    );
    assert_eq!(BotCategory::AiSearch.as_str(), "ai-search");
}

#[test]
fn every_robots_preset_renders_expected_policy() {
    let allow_all = RobotsPolicy::from_preset(RobotsPreset::AllowAll);
    assert_eq!(allow_all.user_agents(), vec!["*"]);
    assert!(allow_all.is_bot_allowed("GPTBot"));
    let rendered = allow_all.render();
    assert!(rendered.contains("User-agent: *\nAllow: /"));
    assert!(!rendered.contains("Disallow:"));
    assert_eq!(allow_all.preset().as_str(), "allow-all");

    let middle = RobotsPolicy::from_preset(RobotsPreset::AllowSearchBlockTraining);
    assert!(middle.is_bot_allowed("Googlebot"));
    assert!(middle.is_bot_allowed("OAI-SearchBot"));
    assert!(middle.is_bot_allowed("Claude-SearchBot"));
    assert!(!middle.is_bot_allowed("GPTBot"));
    assert!(!middle.is_bot_allowed("ClaudeBot"));
    assert!(!middle.is_bot_allowed("CCBot"));
    let rendered = middle.render();
    assert!(rendered.contains("User-agent: *\nAllow: /"));
    assert!(rendered.contains("User-agent: GPTBot\nDisallow: /"));
    assert!(rendered.contains("User-agent: CCBot\nDisallow: /"));
    assert!(!rendered.contains("User-agent: OAI-SearchBot"));

    let all_ai = RobotsPolicy::from_preset(RobotsPreset::AllowAllAiAgents);
    assert!(all_ai.is_bot_allowed("GPTBot"));
    assert!(all_ai.is_bot_allowed("OAI-SearchBot"));
    assert!(all_ai.is_bot_allowed("PerplexityBot"));
    let rendered = all_ai.render();
    assert!(rendered.contains("User-agent: GPTBot\nAllow: /"));
    assert!(rendered.contains("User-agent: OAI-SearchBot\nAllow: /"));

    let block_ai = RobotsPolicy::from_preset(RobotsPreset::BlockAllAi);
    assert!(block_ai.is_bot_allowed("Googlebot"));
    assert!(!block_ai.is_bot_allowed("OAI-SearchBot"));
    assert!(!block_ai.is_bot_allowed("GPTBot"));
    assert!(!block_ai.is_bot_allowed("ClaudeBot"));
    let rendered = block_ai.render();
    assert!(rendered.contains("User-agent: OAI-SearchBot\nDisallow: /"));
    assert!(rendered.contains("User-agent: GPTBot\nDisallow: /"));
    assert!(rendered.contains("User-agent: *\nAllow: /"));

    let private = RobotsPolicy::from_preset(RobotsPreset::StrictPrivate);
    assert!(!private.is_bot_allowed("Googlebot"));
    assert!(!private.is_bot_allowed("GPTBot"));
    assert!(private.render().contains("User-agent: *\nDisallow: /"));
}

#[test]
fn rules_merge_case_insensitively_deduplicate_and_render_directives() {
    let signal = ContentSignal::new()
        .search(true)
        .ai_input(false)
        .ai_train(false);
    assert_eq!(
        signal.render().as_deref(),
        Some("search=yes, ai-input=no, ai-train=no")
    );
    assert_eq!(ContentUsage::TrainAi.as_str(), "train_ai");
    assert_eq!(ContentUsage::Search.as_str(), "search");
    assert_eq!(ContentUsage::Bots.as_str(), "bots");
    assert_eq!(ContentUsage::AiOutput.as_str(), "ai_output");

    let policy = RobotsPolicy::from_preset(RobotsPreset::Custom)
        .comment("Managed by laravel-rust-seo")
        .host("example.com")
        .sitemap("https://example.com/sitemap.xml")
        .sitemap("https://example.com/sitemap.xml")
        .agentmap("https://example.com/agentmap.json")
        .agentmap("https://example.com/agentmap.json")
        .agent(
            "Googlebot",
            RobotsRule::new()
                .allow("/")
                .disallow("/private")
                .crawl_delay(5)
                .content_signal(signal.clone())
                .content_usage(ContentUsage::TrainAi),
        )
        .allow("googlebot", "/private/ok")
        .disallow("GOOGLEBOT", "private")
        .agent("Googlebot", RobotsRule::new().allow("/"))
        .disallow("*", "/admin");

    assert_eq!(policy.user_agents(), vec!["Googlebot", "*"]);
    assert_eq!(policy.sitemaps().len(), 1);
    assert_eq!(policy.agentmaps().len(), 1);
    assert_eq!(policy.host_value(), Some("example.com"));
    assert_eq!(policy.comments(), vec!["Managed by laravel-rust-seo"]);

    let rendered = policy.render();
    assert_eq!(rendered.matches("User-agent: Googlebot").count(), 1);
    assert_eq!(rendered.matches("User-agent: googlebot").count(), 0);
    assert_eq!(rendered.matches("Allow: /").count(), 2);
    assert_eq!(rendered.matches("Disallow: /private\n").count(), 1);
    assert!(rendered.contains("Allow: /private/ok\n"));
    assert!(rendered.contains("Crawl-delay: 5\n"));
    assert!(rendered.contains("Content-Signal: search=yes, ai-input=no, ai-train=no\n"));
    assert!(rendered.contains("Content-Usage: train_ai\n"));
    assert_eq!(rendered.matches("Sitemap:").count(), 1);
    assert_eq!(rendered.matches("Agentmap:").count(), 1);
    assert!(rendered.contains("Host: example.com\n"));
    assert!(rendered.contains("# Managed by laravel-rust-seo\n"));
    assert!(rendered.contains("User-agent: *\nDisallow: /admin\n"));
    assert!(rendered.ends_with('\n'));

    let empty_signal = ContentSignal::new();
    assert_eq!(empty_signal.render(), None);
    assert_eq!(
        ContentUsage::Custom("fine_tune".to_owned()).as_str(),
        "fine_tune"
    );
}

#[test]
fn advisories_cover_conflicts_cdn_overrides_sitemaps_and_invalid_urls() {
    let allow_all = RobotsPolicy::from_preset(RobotsPreset::AllowAll).expect_sitemaps(true);
    let advisories = allow_all.advisories();
    let cdn = advisories
        .iter()
        .find(|item| item.code == "robots_ai_allowed_cdn_override")
        .expect("cdn advisory");
    assert_eq!(cdn.severity, Severity::Warning);
    assert!(cdn.message.contains("Cloudflare"));
    assert!(cdn.message.contains("AI Scrapers & Crawlers"));
    assert!(cdn.message.contains("silently"));
    assert!(
        advisories
            .iter()
            .any(|item| item.code == "robots_missing_sitemap")
    );

    let blocked = RobotsPolicy::from_preset(RobotsPreset::BlockAllAi)
        .sitemap("https://example.com/sitemap.xml")
        .expect_sitemaps(true);
    let blocked_advisories = blocked.advisories();
    assert!(
        blocked_advisories
            .iter()
            .all(|item| item.code != "robots_ai_allowed_cdn_override")
    );
    assert!(
        blocked_advisories
            .iter()
            .all(|item| item.code != "robots_missing_sitemap")
    );

    let middle = RobotsPolicy::from_preset(RobotsPreset::AllowSearchBlockTraining);
    let middle_advisories = middle.advisories();
    let cdn = middle_advisories
        .iter()
        .find(|item| item.code == "robots_ai_allowed_cdn_override")
        .expect("AI retrieval bots are still allowed");
    assert!(cdn.message.contains("OAI-SearchBot"));
    assert!(!cdn.message.contains("GPTBot"));

    let conflict = RobotsPolicy::from_preset(RobotsPreset::Custom)
        .allow("Googlebot", "/x")
        .allow("Googlebot", "/")
        .disallow("Googlebot", "/x")
        .sitemap("not-a-url");
    let advisories = conflict.advisories();
    let conflict_item = advisories
        .iter()
        .find(|item| item.code == "robots_conflicting_rules")
        .expect("conflict advisory");
    assert!(conflict_item.message.contains("/x"));
    assert_eq!(conflict_item.field, Some("robots"));
    let invalid = advisories
        .iter()
        .find(|item| item.code == "robots_invalid_sitemap_url")
        .expect("invalid sitemap advisory");
    assert!(invalid.message.contains("not-a-url"));
    assert_eq!(invalid.field, Some("sitemap"));

    let clean = RobotsPolicy::from_preset(RobotsPreset::BlockAllAi)
        .sitemap("https://example.com/sitemap.xml");
    assert!(
        clean.advisories().is_empty(),
        "unexpected: {:?}",
        clean.advisories()
    );
}

#[cfg(feature = "sitemap")]
mod sitemap_tests {
    use laravel_seo::{
        ChangeFreq, Error, MetaTag, OgImage, OpenGraph, RobotsDirective, SeoConfig, SeoContext,
        SeoDocument, SeoPage, SitemapAlternate, SitemapBuilder, SitemapImage, SitemapNews,
        SitemapSource, SitemapUrl, SitemapVideo, escape_xml,
    };

    fn sample_url(loc: &str) -> SitemapUrl {
        SitemapUrl::new(loc)
    }

    #[test]
    fn renders_basic_sitemap_with_extensions_and_clamped_priority() {
        let url = SitemapUrl::new("https://example.com/posts/1")
            .lastmod("2026-01-01T00:00:00Z")
            .changefreq(ChangeFreq::Daily)
            .priority(1.5)
            .alternate(SitemapAlternate::new(
                "en",
                "https://example.com/en/posts/1",
            ))
            .alternate(SitemapAlternate::x_default("https://example.com/posts/1"))
            .image(
                SitemapImage::new("https://example.com/hero.jpg")
                    .title("Hero")
                    .caption("Hero caption")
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
                .player_loc("https://example.com/player")
                .duration(120)
                .expiration_date("2027-01-01T00:00:00Z")
                .rating(4.5)
                .view_count(100)
                .publication_date("2026-01-01T00:00:00Z")
                .family_friendly(true)
                .restriction("US")
                .platform("web")
                .live(false),
            )
            .news(
                SitemapNews::new("Example News", "en", "2026-01-01T00:00:00Z", "News title")
                    .keyword("rust")
                    .keyword("seo"),
            );
        let second = sample_url("https://example.com/posts/2").priority(-0.5);

        let builder = SitemapBuilder::new().with_url(url).with_url(second);
        let xml = builder.render_single().expect("renders");
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\""));
        assert!(xml.contains("xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\""));
        assert!(xml.contains("xmlns:video=\"http://www.google.com/schemas/sitemap-video/1.1\""));
        assert!(xml.contains("xmlns:news=\"http://www.google.com/schemas/sitemap-news/0.9\""));
        assert!(xml.contains("xmlns:xhtml=\"http://www.w3.org/1999/xhtml\""));
        assert!(xml.contains("<loc>https://example.com/posts/1</loc>"));
        assert!(xml.contains("<lastmod>2026-01-01T00:00:00Z</lastmod>"));
        assert!(xml.contains("<changefreq>daily</changefreq>"));
        assert!(xml.contains("<priority>1.0</priority>"));
        assert!(xml.contains("<priority>0.0</priority>"));
        assert!(xml.contains(
            "<xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"https://example.com/en/posts/1\" />"
        ));
        assert!(xml.contains("hreflang=\"x-default\""));
        assert!(xml.contains("<image:loc>https://example.com/hero.jpg</image:loc>"));
        assert!(xml.contains("<image:title>Hero</image:title>"));
        assert!(xml.contains("<image:caption>Hero caption</image:caption>"));
        assert!(xml.contains("<image:geo_location>Tehran, IR</image:geo_location>"));
        assert!(xml.contains("<image:license>https://example.com/license</image:license>"));
        assert!(
            xml.contains(
                "<video:thumbnail_loc>https://example.com/thumb.jpg</video:thumbnail_loc>"
            )
        );
        assert!(xml.contains("<video:title>Video title</video:title>"));
        assert!(xml.contains("<video:description>Video description</video:description>"));
        assert!(
            xml.contains("<video:content_loc>https://example.com/video.mp4</video:content_loc>")
        );
        assert!(xml.contains("<video:player_loc>https://example.com/player</video:player_loc>"));
        assert!(xml.contains("<video:duration>120</video:duration>"));
        assert!(
            xml.contains("<video:expiration_date>2027-01-01T00:00:00Z</video:expiration_date>")
        );
        assert!(xml.contains("<video:rating>4.5</video:rating>"));
        assert!(xml.contains("<video:view_count>100</video:view_count>"));
        assert!(
            xml.contains("<video:publication_date>2026-01-01T00:00:00Z</video:publication_date>")
        );
        assert!(xml.contains("<video:family_friendly>yes</video:family_friendly>"));
        assert!(xml.contains("<video:restriction>US</video:restriction>"));
        assert!(xml.contains("<video:platform>web</video:platform>"));
        assert!(xml.contains("<video:live>no</video:live>"));
        assert!(xml.contains("<news:name>Example News</news:name>"));
        assert!(xml.contains("<news:language>en</news:language>"));
        assert!(
            xml.contains("<news:publication_date>2026-01-01T00:00:00Z</news:publication_date>")
        );
        assert!(xml.contains("<news:title>News title</news:title>"));
        assert!(xml.contains("<news:keywords>rust, seo</news:keywords>"));
    }

    #[test]
    fn noindex_entries_are_excluded_from_xml_and_seo_helpers() {
        let builder = SitemapBuilder::new()
            .with_url(sample_url("https://example.com/visible"))
            .with_url(sample_url("https://example.com/hidden").noindex(true));
        let xml = builder.render_single().expect("renders");
        assert!(xml.contains("https://example.com/visible"));
        assert!(!xml.contains("https://example.com/hidden"));
        assert_eq!(xml.matches("<url>\n").count(), 1);

        let config = SeoConfig::new("Example")
            .base_url("https://example.com")
            .default_hreflangs([laravel_seo::Hreflang::new("en", "/en/about")]);
        let ctx = SeoContext::new("https://example.com/about");
        let page = SeoPage::new()
            .title("About")
            .description("About page")
            .canonical("/about")
            .dublin_core(laravel_seo::DublinCore::new().date("2026-01-01"))
            .open_graph(OpenGraph::new().image(OgImage::new("/about.jpg").alt("About image")));
        let doc = SeoDocument::build(&config, &ctx)
            .merge(page.clone())
            .finalize();
        let from_doc =
            SitemapUrl::from_seo_document(&doc, "https://example.com").expect("document url");
        assert_eq!(from_doc.loc, "https://example.com/about");
        assert_eq!(from_doc.lastmod.as_deref(), Some("2026-01-01"));
        assert_eq!(from_doc.images.len(), 1);
        assert_eq!(from_doc.images[0].loc, "https://example.com/about.jpg");
        assert_eq!(from_doc.images[0].caption.as_deref(), Some("About image"));
        assert_eq!(from_doc.alternates.len(), 1);
        assert_eq!(from_doc.alternates[0].hreflang, "en");
        assert_eq!(doc.sitemap_urls("https://example.com").len(), 1);
        assert_eq!(page.sitemap_urls("https://example.com").len(), 1);

        let noindex_page = page
            .clone()
            .robots([RobotsDirective::NoIndex, RobotsDirective::Follow]);
        assert!(SitemapUrl::from_seo_page(&noindex_page, "https://example.com").is_none());
        let noindex_doc = SeoDocument::build(&config, &ctx)
            .merge(noindex_page.clone())
            .finalize();
        assert!(SitemapUrl::from_seo_document(&noindex_doc, "https://example.com").is_none());
        assert!(noindex_doc.sitemap_urls("https://example.com").is_empty());

        let meta_noindex = page
            .clone()
            .meta(MetaTag::name("robots", "noindex, follow"));
        assert!(SitemapUrl::from_seo_page(&meta_noindex, "https://example.com").is_none());
        let meta_noindex_doc = SeoDocument::build(&config, &ctx)
            .merge(meta_noindex)
            .finalize();
        assert!(SitemapUrl::from_seo_document(&meta_noindex_doc, "https://example.com").is_none());
    }

    #[test]
    fn duplicate_locs_merge_keeping_richer_and_later_metadata() {
        let first = SitemapUrl::new("https://example.com/dup")
            .lastmod("2026-01-01")
            .image(SitemapImage::new("https://example.com/a.jpg"))
            .image(SitemapImage::new("https://example.com/a.jpg").title("A"));
        let second = SitemapUrl::new("https://example.com/dup")
            .changefreq(ChangeFreq::Weekly)
            .video(
                SitemapVideo::new("https://example.com/t.jpg", "V", "D")
                    .content_loc("https://example.com/v.mp4"),
            )
            .alternate(SitemapAlternate::new("en", "https://example.com/en/dup"));
        let builder = SitemapBuilder::new().with_url(first).with_url(second);
        let xml = builder.render_single().expect("renders");
        assert_eq!(xml.matches("<url>\n").count(), 1);
        assert!(xml.contains("<loc>https://example.com/dup</loc>"));
        assert!(xml.contains("<lastmod>2026-01-01</lastmod>"));
        assert!(xml.contains("<changefreq>weekly</changefreq>"));
        assert!(xml.contains("<image:title>A</image:title>"));
        assert!(xml.contains("<video:content_loc>https://example.com/v.mp4</video:content_loc>"));
        assert!(xml.contains("hreflang=\"en\""));
    }

    #[test]
    fn splits_into_sitemapindex_when_exceeding_urls_or_bytes() {
        let mut builder = SitemapBuilder::new().max_urls_per_file(2);
        for number in 1..=5 {
            builder.push(sample_url(&format!("https://example.com/page/{number}")));
        }
        builder.push(sample_url("https://example.com/hidden").noindex(true));

        let rendered = builder
            .render_chunks("https://example.com/sitemap.xml", "sitemap-{n}.xml")
            .expect("chunks");
        assert_eq!(rendered.files.len(), 3);
        assert_eq!(
            rendered
                .files
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            vec!["sitemap-1.xml", "sitemap-2.xml", "sitemap-3.xml"]
        );
        assert_eq!(rendered.files[0].1.matches("<url>\n").count(), 2);
        assert_eq!(rendered.files[1].1.matches("<url>\n").count(), 2);
        assert_eq!(rendered.files[2].1.matches("<url>\n").count(), 1);
        assert!(!rendered.files.iter().any(|(_, xml)| xml.contains("hidden")));

        let index = rendered.index.expect("index");
        assert!(
            index.contains("<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">")
        );
        assert_eq!(index.matches("<sitemap>").count(), 3);
        assert!(index.contains("<loc>https://example.com/sitemap-1.xml</loc>"));
        assert!(index.contains("<loc>https://example.com/sitemap-2.xml</loc>"));
        assert!(index.contains("<loc>https://example.com/sitemap-3.xml</loc>"));

        let single = SitemapBuilder::new()
            .with_url(sample_url("https://example.com/only"))
            .render_chunks("https://example.com/sitemap.xml", "sitemap-{n}.xml")
            .expect("single chunk");
        assert_eq!(single.index, None);
        assert_eq!(single.files.len(), 1);
        assert_eq!(single.files[0].0, "sitemap-1.xml");

        let mut bytes_builder = SitemapBuilder::new().max_bytes_per_file(420);
        bytes_builder.push(sample_url("https://example.com/first"));
        bytes_builder.push(sample_url("https://example.com/second"));
        let bytes_rendered = bytes_builder
            .render_chunks("https://example.com/sitemaps", "part-{n}.xml")
            .expect("byte chunks");
        assert!(
            bytes_rendered.files.len() >= 2,
            "expected byte-based split, got {}",
            bytes_rendered.files.len()
        );
        assert!(bytes_rendered.index.is_some());

        let duplicate_names = SitemapBuilder::new()
            .with_url(sample_url("https://example.com/a"))
            .with_url(sample_url("https://example.com/b"))
            .max_urls_per_file(1)
            .render_chunks("https://example.com/sitemap.xml", "sitemap.xml");
        assert!(matches!(duplicate_names, Err(Error::Sitemap(_))));
    }

    #[test]
    fn xml_escaping_blocks_injection_in_text_and_attributes() {
        assert_eq!(escape_xml("<>&\"'"), "&lt;&gt;&amp;&quot;&apos;");
        let injection = "<script>alert(1)</script> & \"quoted\" 'single'";
        let builder = SitemapBuilder::new().with_url(
            SitemapUrl::new("https://example.com/search?a=1&b=2")
                .image(SitemapImage::new("https://example.com/img.jpg?x=1&y=2").caption(injection))
                .video(
                    SitemapVideo::new("https://example.com/t.jpg", injection, injection)
                        .content_loc("https://example.com/v.mp4"),
                )
                .news(SitemapNews::new(
                    "Example & Co",
                    "en",
                    "2026-01-01",
                    injection,
                ))
                .alternate(SitemapAlternate::new(
                    "en",
                    "https://example.com/en?a=1&b=2",
                )),
        );
        let xml = builder.render_single().expect("renders");
        assert!(!xml.contains("<script>"));
        assert!(xml.contains(
            "&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;quoted&quot; &apos;single&apos;"
        ));
        assert!(xml.contains("<loc>https://example.com/search?a=1&amp;b=2</loc>"));
        assert!(xml.contains("href=\"https://example.com/en?a=1&amp;b=2\""));
        assert!(xml.contains("<image:loc>https://example.com/img.jpg?x=1&amp;y=2</image:loc>"));
        assert!(xml.contains("<news:name>Example &amp; Co</news:name>"));
    }

    #[test]
    fn invalid_inputs_return_typed_errors_instead_of_panicking() {
        for bad in ["not-a-url", "/relative", "ftp://example.com/x", " "] {
            let error = SitemapBuilder::new()
                .with_url(sample_url(bad))
                .render_single();
            assert!(
                matches!(error, Err(Error::InvalidUrl { .. })),
                "expected InvalidUrl for {bad:?}, got {error:?}"
            );
        }

        let mut nan_priority = sample_url("https://example.com/nan");
        nan_priority.priority = Some(f64::NAN);
        assert!(matches!(
            SitemapBuilder::new().with_url(nan_priority).render_single(),
            Err(Error::Sitemap(_))
        ));

        let video_without_location =
            SitemapVideo::new("https://example.com/t.jpg", "Title", "Description");
        assert!(matches!(
            SitemapBuilder::new()
                .with_url(sample_url("https://example.com/v").video(video_without_location))
                .render_single(),
            Err(Error::Sitemap(_))
        ));

        let bad_base = SitemapBuilder::new()
            .with_url(sample_url("https://example.com/a"))
            .with_url(sample_url("https://example.com/b"))
            .max_urls_per_file(1)
            .render_chunks("not-a-base", "sitemap-{n}.xml");
        assert!(matches!(bad_base, Err(Error::InvalidUrl { .. })));
    }

    struct AsyncSource;

    impl laravel_seo::AsyncSitemapSource for AsyncSource {
        fn sitemap_urls<'a>(
            &'a self,
            base_url: &'a str,
        ) -> laravel_seo::BoxFuture<'a, laravel_seo::Result<Vec<SitemapUrl>>> {
            let url = format!("{base_url}/async");
            Box::pin(async move { Ok(vec![SitemapUrl::new(url)]) })
        }
    }

    struct FailingAsyncSource;

    impl laravel_seo::AsyncSitemapSource for FailingAsyncSource {
        fn sitemap_urls<'a>(
            &'a self,
            _base_url: &'a str,
        ) -> laravel_seo::BoxFuture<'a, laravel_seo::Result<Vec<SitemapUrl>>> {
            Box::pin(async { Err(Error::Validation("async sitemap failed".to_owned())) })
        }
    }

    #[test]
    fn async_sitemap_sources_are_awaited_and_errors_propagate() {
        let config = SeoConfig::new("Example").base_url("https://example.com");
        let mut registry = laravel_seo::SeoRegistry::new();
        registry.async_sitemap_source(AsyncSource);
        laravel::testing::__run(async {
            let builder = registry
                .build_sitemap_async(&config)
                .await
                .expect("async builder");
            let xml = builder.render_single().expect("renders");
            assert!(xml.contains("<loc>https://example.com/async</loc>"));
        });

        let mut failing = laravel_seo::SeoRegistry::new();
        failing.async_sitemap_source(FailingAsyncSource);
        laravel::testing::__run(async {
            assert!(matches!(
                failing.build_sitemap_async(&config).await,
                Err(Error::Validation(_))
            ));
        });
    }

    #[test]
    fn empty_builder_renders_valid_empty_urlset() {
        let xml = SitemapBuilder::new().render_single().expect("renders");
        assert!(xml.contains("<urlset"));
        assert!(xml.contains("</urlset>"));
        let chunks = SitemapBuilder::new()
            .render_chunks("https://example.com/sitemap.xml", "sitemap-{n}.xml")
            .expect("chunks");
        assert_eq!(chunks.files.len(), 1);
        assert_eq!(chunks.index, None);
    }
}

#[cfg(feature = "spatie-sitemap")]
mod spatie_tests {
    use laravel_seo::robots::{RobotsPolicy, RobotsPreset};
    use laravel_seo::sitemap::spatie::{
        document_to_spatie_sitemap, page_to_spatie_sitemap, register_sitemap_url,
        register_sitemap_urls, spatie_sitemap_from_builder, spatie_sitemap_from_urls,
        to_spatie_url,
    };
    use laravel_seo::{
        ChangeFreq, Hreflang, OgImage, OpenGraph, RobotsDirective, SeoConfig, SeoContext,
        SeoDocument, SeoPage, SitemapAlternate, SitemapBuilder, SitemapImage, SitemapNews,
        SitemapUrl, SitemapVideo,
    };

    #[test]
    fn page_and_document_convert_to_spatie_sitemap_and_render() {
        let page = SeoPage::new()
            .title("About")
            .description("About page")
            .canonical("/about")
            .open_graph(OpenGraph::new().image(OgImage::new("/about.jpg").alt("About image")))
            .hreflang(Hreflang::new("en", "/en/about"));
        let sitemap = page_to_spatie_sitemap(&page, "https://example.com")
            .expect("converts")
            .expect("present");
        let xml = sitemap.render().expect("spatie renders");
        assert!(xml.contains("<loc>https://example.com/about</loc>"));
        assert!(xml.contains("<image:loc>https://example.com/about.jpg</image:loc>"));
        assert!(xml.contains("<image:caption>About image</image:caption>"));
        assert!(xml.contains("hreflang=\"en\""));
        assert!(xml.contains("https://example.com/en/about"));

        let noindex = page
            .clone()
            .robots([RobotsDirective::NoIndex, RobotsDirective::Follow]);
        assert!(
            page_to_spatie_sitemap(&noindex, "https://example.com")
                .expect("converts")
                .is_none()
        );

        let config = SeoConfig::new("Example").base_url("https://example.com");
        let ctx = SeoContext::new("https://example.com/doc");
        let doc = SeoDocument::build(&config, &ctx)
            .merge(
                SeoPage::new()
                    .title("Doc")
                    .description("Doc page")
                    .canonical("/doc")
                    .robots([RobotsDirective::Index, RobotsDirective::Follow])
                    .open_graph(OpenGraph::new().image(OgImage::new("/doc.jpg").alt("Doc image"))),
            )
            .finalize();
        let sitemap = document_to_spatie_sitemap(&doc, "https://example.com")
            .expect("converts")
            .expect("present");
        let xml = sitemap.render().expect("spatie renders");
        assert!(xml.contains("<loc>https://example.com/doc</loc>"));
        assert!(xml.contains("doc.jpg"));
        assert!(xml.contains("<image:caption>Doc image</image:caption>"));
    }

    #[test]
    fn rich_entries_bridge_to_spatie_and_register_robots_sitemaps() {
        let url = SitemapUrl::new("https://example.com/rich")
            .lastmod("2026-01-01T00:00:00Z")
            .changefreq(ChangeFreq::Daily)
            .priority(0.8)
            .image(
                SitemapImage::new("https://example.com/rich.jpg")
                    .title("Rich")
                    .caption("Rich caption")
                    .geo_location("Tehran")
                    .license("https://example.com/license"),
            )
            .video(
                SitemapVideo::new("https://example.com/rich-thumb.jpg", "Rich video", "Desc")
                    .content_loc("https://example.com/rich.mp4")
                    .player_loc("https://example.com/player")
                    .duration(120)
                    .expiration_date("2027-01-01")
                    .rating(4.5)
                    .view_count(42)
                    .publication_date("2026-01-01")
                    .family_friendly(true)
                    .restriction("US")
                    .platform("web")
                    .live(false),
            )
            .news(
                SitemapNews::new("Example News", "en", "2026-01-01", "Rich news")
                    .keyword("rust")
                    .keyword("seo"),
            )
            .alternate(SitemapAlternate::new("en", "https://example.com/en/rich"));

        let converted = to_spatie_url(&url).expect("converts").expect("present");
        assert_eq!(converted.url, "https://example.com/rich");

        let sitemap = spatie_sitemap_from_urls("https://example.com", std::slice::from_ref(&url))
            .expect("builds sitemap");
        let xml = sitemap.render().expect("renders");
        assert!(xml.contains("<loc>https://example.com/rich</loc>"));
        assert!(xml.contains("<lastmod>2026-01-01T00:00:00+00:00</lastmod>"));
        assert!(xml.contains("<changefreq>daily</changefreq>"));
        assert!(xml.contains("<priority>0.8</priority>"));
        assert!(xml.contains("<image:caption>Rich caption</image:caption>"));
        assert!(
            xml.contains("<video:content_loc>https://example.com/rich.mp4</video:content_loc>")
        );
        assert!(xml.contains("<video:player_loc>https://example.com/player</video:player_loc>"));
        assert!(xml.contains("<video:duration>120</video:duration>"));
        assert!(xml.contains("<video:expiration_date>2027-01-01</video:expiration_date>"));
        assert!(xml.contains("<video:rating>4.5</video:rating>"));
        assert!(xml.contains("<video:view_count>42</video:view_count>"));
        assert!(xml.contains("<video:family_friendly>yes</video:family_friendly>"));
        assert!(xml.contains("<news:name>Example News</news:name>"));
        assert!(xml.contains("<news:title>Rich news</news:title>"));
        assert!(xml.contains("<news:keywords>rust, seo</news:keywords>"));
        assert!(xml.contains("hreflang=\"en\""));

        let hidden = url.clone().noindex(true);
        assert!(to_spatie_url(&hidden).expect("converts").is_none());

        let builder = SitemapBuilder::new()
            .with_url(url)
            .with_url(SitemapUrl::new("https://example.com/second"));
        let sitemap = spatie_sitemap_from_builder(&builder, "https://example.com")
            .expect("builds from builder");
        let xml = sitemap.render().expect("renders");
        assert!(xml.contains("https://example.com/rich"));
        assert!(xml.contains("https://example.com/second"));

        let mut policy = RobotsPolicy::from_preset(RobotsPreset::Custom).allow("*", "/");
        register_sitemap_url(&mut policy, "https://example.com/sitemap.xml");
        register_sitemap_url(&mut policy, "https://example.com/sitemap.xml");
        register_sitemap_urls(
            &mut policy,
            [
                "https://example.com/sitemap-1.xml",
                "https://example.com/sitemap-2.xml",
            ],
        );
        let rendered = policy.render();
        assert_eq!(
            rendered
                .lines()
                .filter(|line| line.starts_with("Sitemap:"))
                .count(),
            3
        );
        assert!(rendered.contains("Sitemap: https://example.com/sitemap.xml"));
    }

    #[test]
    fn spatie_bridge_reports_invalid_inputs_cleanly() {
        let bad_url = SitemapUrl::new("not-a-url");
        assert!(to_spatie_url(&bad_url).is_err());
        assert!(spatie_sitemap_from_urls("https://example.com", &[bad_url]).is_err());

        let bad_date = SitemapUrl::new("https://example.com/x").lastmod("not-a-date");
        assert!(to_spatie_url(&bad_date).is_err());

        let bad_news = SitemapUrl::new("https://example.com/x").news(SitemapNews::new(
            "Name",
            "en",
            "not-a-date",
            "Title",
        ));
        assert!(to_spatie_url(&bad_news).is_err());

        let bad_video = SitemapUrl::new("https://example.com/x").video(SitemapVideo::new(
            "https://example.com/t.jpg",
            "Title",
            "Description",
        ));
        assert!(to_spatie_url(&bad_video).is_err());
    }
}
