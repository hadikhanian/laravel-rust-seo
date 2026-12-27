use std::path::Path;

use laravel::Application;
use laravel::container::{Inject, Registrar};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::http::{Json, Next, Request, Response};
use laravel::routing::Params;
use laravel::testing::MakesConsoleRequests;
use laravel::testing::MakesHttpRequests;
use laravel_seo::schema::Article;
use laravel_seo::{
    OgImage, OpenGraph, RegistersSeo, RobotsDirective, SeoConfig, SeoContext, SeoDocument, SeoPage,
    SeoServiceProvider, Seoable,
};

fn builder(base_path: impl AsRef<Path>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_env("APP_NAME", "Example")
        .with_env("APP_URL", "https://example.com")
        .with_providers(|providers| {
            providers.add(SeoServiceProvider);
        })
}

fn test_app(configure: impl FnOnce(&mut SeoConfig) + 'static) -> Application {
    builder(env!("CARGO_MANIFEST_DIR"))
        .with_config(move |config, _| {
            configure(config.section_mut::<SeoConfig>());
        })
        .create()
}

#[test]
fn default_opt_in_gate_returns_404_for_every_optional_endpoint() {
    laravel::testing::__run(async {
        let app = test_app(|seo| {
            // Every optional route and middleware stays off by default.
            assert!(!seo.services.robots_route);
            assert!(!seo.services.sitemap);
            assert!(!seo.services.ard);
            assert!(!seo.services.agent_skills);
            assert!(!seo.services.webmcp);
            assert!(!seo.services.llms);
            assert!(!seo.services.indexnow);
            assert!(!seo.services.http_headers_middleware);
            assert!(!seo.services.use_web_middleware);
        });
        for path in [
            "/robots.txt",
            "/sitemap.xml",
            "/.well-known/ard.json",
            "/.well-known/ai-catalog.json",
            "/.well-known/agent-skills/index.json",
            "/.well-known/webmcp.json",
            "/llms.txt",
            "/llms-full.txt",
        ] {
            app.get(path).await.assert_not_found();
        }
    });
}

#[test]
fn robots_route_is_opt_in_and_uses_registry_patches() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.robots_route = true;
            })
            .with_services(|app| {
                app.seo()
                    .comment("managed by seo package")
                    .allow("*", "/public")
                    .disallow("*", "/private")
                    .sitemap("https://example.com/sitemap.xml")
                    .sitemap("https://example.com/sitemap.xml")
                    .agentmap("https://example.com/.well-known/ard.json");
            })
            .create();
        let response = app.get("/robots.txt").await;
        response
            .assert_ok()
            .assert_header("content-type", "text/plain; charset=utf-8");
        let body = response.text();
        assert!(body.contains("# managed by seo package"));
        assert!(body.contains("Allow: /public\n"));
        assert!(body.contains("Disallow: /private\n"));
        assert_eq!(
            body.matches("Sitemap: https://example.com/sitemap.xml")
                .count(),
            1
        );
        assert!(body.contains("Agentmap: https://example.com/.well-known/ard.json\n"));
    });
}

#[cfg(feature = "sitemap")]
struct StaticSource(&'static [&'static str]);

#[cfg(feature = "sitemap")]
impl laravel_seo::SitemapSource for StaticSource {
    fn sitemap_urls(&self, base_url: &str) -> Vec<laravel_seo::SitemapUrl> {
        self.0
            .iter()
            .map(|path| {
                laravel_seo::SitemapUrl::new(format!("{}{path}", base_url.trim_end_matches('/')))
            })
            .collect()
    }
}

#[cfg(feature = "sitemap")]
#[test]
fn sitemap_route_is_opt_in_and_excludes_noindex_entries() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.sitemap = true;
            })
            .with_services(|app| {
                app.seo()
                    .sitemap_url(
                        laravel_seo::SitemapUrl::new("https://example.com/hidden").noindex(true),
                    )
                    .sitemap_source(StaticSource(&["/one", "/two"]));
            })
            .create();
        let response = app.get("/sitemap.xml").await;
        response
            .assert_ok()
            .assert_header("content-type", "application/xml; charset=utf-8");
        let body = response.text();
        assert!(body.contains("<loc>https://example.com/one</loc>"));
        assert!(body.contains("<loc>https://example.com/two</loc>"));
        assert!(!body.contains("hidden"));
        app.get("/sitemap-99.xml").await.assert_not_found();
    });
}

#[cfg(feature = "ard")]
#[test]
fn ard_routes_are_opt_in_and_served_at_both_paths_with_cors() {
    use laravel_seo::{ArdCatalog, ArdEntry};

    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.ard = true;
            })
            .with_services(|app| {
                app.seo().ard_entry(
                    ArdEntry::try_new(
                        "urn:air:example.com:content:home",
                        "Example Home",
                        "website",
                        "https://example.com/",
                    )
                    .expect("entry")
                    .representative_queries(["example home", "what is example"]),
                );
                app.seo().configure(|seo| {
                    seo.ard_catalog = Some(
                        ArdCatalog::new("Example", "example.com").entry(
                            ArdEntry::try_new(
                                "urn:air:example.com:content:about",
                                "About",
                                "website",
                                "https://example.com/about",
                            )
                            .expect("entry"),
                        ),
                    );
                });
            })
            .create();

        let ard = app.get("/.well-known/ard.json").await;
        let catalog = app.get("/.well-known/ai-catalog.json").await;
        ard.assert_ok()
            .assert_header("content-type", "application/json; charset=utf-8")
            .assert_header("access-control-allow-origin", "*");
        catalog
            .assert_ok()
            .assert_header("content-type", "application/json; charset=utf-8")
            .assert_header("access-control-allow-origin", "*");
        assert_eq!(ard.text(), catalog.text());
        let value: serde_json::Value = serde_json::from_str(&ard.text()).expect("json");
        assert_eq!(value["specVersion"], "1.0");
        assert_eq!(value["host"]["identifier"], "example.com");
        let identifiers: Vec<&str> = value["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .filter_map(|entry| entry["identifier"].as_str())
            .collect();
        assert!(identifiers.contains(&"urn:air:example.com:content:home"));
        assert!(identifiers.contains(&"urn:air:example.com:content:about"));
    });
}

#[cfg(feature = "agent-skills")]
#[test]
fn agent_skills_routes_are_opt_in_and_serve_index_and_markdown() {
    use laravel_seo::AgentSkill;

    laravel::testing::__run(async {
        let skill = AgentSkill::new("seo-audit", "SEO Audit", "Audits SEO metadata")
            .expect("skill")
            .license("MIT")
            .body("# Audit steps\n\nRun the audit.");
        let rendered = skill.render_markdown();
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.agent_skills = true;
            })
            .with_services(|app| {
                app.seo().agent_skill(skill);
            })
            .create();

        let index = app.get("/.well-known/agent-skills/index.json").await;
        index
            .assert_ok()
            .assert_header("content-type", "application/json; charset=utf-8");
        let value: serde_json::Value = serde_json::from_str(&index.text()).expect("json");
        assert_eq!(
            value["$schema"],
            "https://schemas.agentskills.io/discovery/0.2.0/schema.json"
        );
        assert_eq!(value["skills"][0]["name"], "seo-audit");
        assert!(
            value["skills"][0]["digest"]
                .as_str()
                .is_some_and(|digest| digest.starts_with("sha256:"))
        );

        let markdown = app
            .get("/.well-known/agent-skills/seo-audit/SKILL.md")
            .await;
        markdown
            .assert_ok()
            .assert_header("content-type", "text/markdown; charset=utf-8");
        assert_eq!(markdown.text(), rendered);
        app.get("/.well-known/agent-skills/missing/SKILL.md")
            .await
            .assert_not_found();
    });
}

#[cfg(feature = "webmcp")]
#[test]
fn webmcp_route_is_opt_in_and_serves_manifest() {
    use laravel_seo::WebMcpTool;

    laravel::testing::__run(async {
        let tool = WebMcpTool::try_new(
            "search_pages",
            "Search pages",
            serde_json::json!({
                "type": "object",
                "properties": { "query": { "type": "string" } }
            }),
        )
        .expect("tool");
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.webmcp = true;
            })
            .with_services(|app| {
                app.seo().webmcp_tool(tool);
            })
            .create();
        let response = app.get("/.well-known/webmcp.json").await;
        response
            .assert_ok()
            .assert_header("content-type", "application/json; charset=utf-8");
        let value: serde_json::Value = serde_json::from_str(&response.text()).expect("json");
        assert_eq!(value["tools"][0]["name"], "search_pages");
    });
}

#[cfg(feature = "llms")]
#[test]
fn llms_routes_are_opt_in_and_render_both_documents() {
    use laravel_seo::{LlmsSection, LlmsTxt};

    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.services.llms = true;
                seo.llms = Some(
                    LlmsTxt::new("Example Docs")
                        .summary("Docs for Example")
                        .details("Read the guides."),
                );
            })
            .with_services(|app| {
                app.seo().llms_section(LlmsSection::new("Guides").entry(
                    "Start",
                    "https://example.com/start",
                    Some("Install"),
                ));
            })
            .create();
        let txt = app.get("/llms.txt").await;
        txt.assert_ok()
            .assert_header("content-type", "text/plain; charset=utf-8");
        assert!(txt.text().contains("# Example Docs"));
        assert!(txt.text().contains("## Guides"));
        assert!(
            txt.text()
                .contains("- [Start](https://example.com/start): Install")
        );

        let full = app.get("/llms-full.txt").await;
        full.assert_ok()
            .assert_header("content-type", "text/plain; charset=utf-8");
        assert!(full.text().contains("## Start"));
        assert!(full.text().contains("URL: https://example.com/start"));
    });
}

#[cfg(feature = "indexnow")]
#[test]
fn indexnow_key_route_is_opt_in_and_returns_plain_text_key() {
    use laravel_seo::IndexNowConfig;

    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.services.indexnow = true;
                seo.indexnow = Some(
                    IndexNowConfig::try_new("abcdef1234567890", "example.com").expect("config"),
                );
            })
            .create();
        let response = app.get("/abcdef1234567890.txt").await;
        response
            .assert_ok()
            .assert_header("content-type", "text/plain; charset=utf-8");
        assert_eq!(response.text(), "abcdef1234567890");
    });
}

struct ProviderA;
struct ProviderB;

impl ServiceProvider for ProviderA {
    fn register(&self, app: &mut Registrar) {
        app.seo().comment("provider-a");
        #[cfg(feature = "sitemap")]
        app.seo()
            .sitemap_url(laravel_seo::SitemapUrl::new("https://example.com/a"));
        #[cfg(feature = "ard")]
        app.seo().ard_entry(
            laravel_seo::ArdEntry::try_new(
                "urn:air:example.com:content:a",
                "A",
                "website",
                "https://example.com/a",
            )
            .expect("entry"),
        );
        #[cfg(feature = "agent-skills")]
        app.seo().agent_skill(
            laravel_seo::AgentSkill::new("skill-a", "Skill A", "From A").expect("skill"),
        );
        #[cfg(feature = "webmcp")]
        app.seo().webmcp_tool(
            laravel_seo::WebMcpTool::try_new(
                "shared",
                "From A",
                serde_json::json!({"type": "object"}),
            )
            .expect("tool"),
        );
        #[cfg(feature = "llms")]
        app.seo()
            .llms_section(laravel_seo::LlmsSection::new("Section A").entry("A", "/a", None));
    }
}

impl ServiceProvider for ProviderB {
    fn register(&self, app: &mut Registrar) {
        app.seo().comment("provider-b");
        app.seo().disallow("*", "/private");
        #[cfg(feature = "sitemap")]
        app.seo()
            .sitemap_url(laravel_seo::SitemapUrl::new("https://example.com/b"));
        #[cfg(feature = "ard")]
        app.seo().ard_entry(
            laravel_seo::ArdEntry::try_new(
                "urn:air:example.com:content:b",
                "B",
                "website",
                "https://example.com/b",
            )
            .expect("entry"),
        );
        #[cfg(feature = "agent-skills")]
        app.seo().agent_skill(
            laravel_seo::AgentSkill::new("skill-b", "Skill B", "From B").expect("skill"),
        );
        #[cfg(feature = "webmcp")]
        app.seo().webmcp_tool(
            laravel_seo::WebMcpTool::try_new(
                "shared",
                "From B",
                serde_json::json!({"type": "object"}),
            )
            .expect("tool"),
        );
        #[cfg(feature = "llms")]
        app.seo()
            .llms_section(laravel_seo::LlmsSection::new("Section B").entry("B", "/b", None));
    }
}

#[test]
fn multiple_providers_and_with_services_merge_cleanly() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(ProviderA);
                providers.add(ProviderB);
            })
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.services.robots_route = true;
                #[cfg(feature = "sitemap")]
                {
                    seo.services.sitemap = true;
                }
                #[cfg(feature = "ard")]
                {
                    seo.services.ard = true;
                }
                #[cfg(feature = "agent-skills")]
                {
                    seo.services.agent_skills = true;
                }
                #[cfg(feature = "webmcp")]
                {
                    seo.services.webmcp = true;
                }
                #[cfg(feature = "llms")]
                {
                    seo.services.llms = true;
                }
            })
            .with_services(|app| {
                app.seo().comment("with-services");
                #[cfg(feature = "webmcp")]
                app.seo().webmcp_tool(
                    laravel_seo::WebMcpTool::try_new(
                        "unique",
                        "Unique",
                        serde_json::json!({"type": "object"}),
                    )
                    .expect("tool"),
                );
            })
            .create();

        let robots = app.get("/robots.txt").await.text();
        assert!(robots.contains("# provider-a"));
        assert!(robots.contains("# provider-b"));
        assert!(robots.contains("# with-services"));
        assert!(robots.contains("Disallow: /private\n"));

        #[cfg(feature = "sitemap")]
        {
            let sitemap = app.get("/sitemap.xml").await.text();
            assert!(sitemap.contains("<loc>https://example.com/a</loc>"));
            assert!(sitemap.contains("<loc>https://example.com/b</loc>"));
        }
        #[cfg(feature = "ard")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/ard.json").await.text()).expect("json");
            let identifiers: Vec<&str> = value["entries"]
                .as_array()
                .expect("entries")
                .iter()
                .filter_map(|entry| entry["identifier"].as_str())
                .collect();
            assert!(identifiers.contains(&"urn:air:example.com:content:a"));
            assert!(identifiers.contains(&"urn:air:example.com:content:b"));
        }
        #[cfg(feature = "agent-skills")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/agent-skills/index.json").await.text())
                    .expect("json");
            let names: Vec<&str> = value["skills"]
                .as_array()
                .expect("skills")
                .iter()
                .filter_map(|skill| skill["name"].as_str())
                .collect();
            assert!(names.contains(&"skill-a"));
            assert!(names.contains(&"skill-b"));
        }
        #[cfg(feature = "webmcp")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/webmcp.json").await.text())
                    .expect("json");
            let tools = value["tools"].as_array().expect("tools");
            assert_eq!(tools.len(), 2);
            let shared = tools
                .iter()
                .find(|tool| tool["name"] == "shared")
                .expect("shared tool");
            assert_eq!(shared["description"], "From B");
        }
        #[cfg(feature = "llms")]
        {
            let txt = app.get("/llms.txt").await.text();
            assert!(txt.contains("## Section A"));
            assert!(txt.contains("## Section B"));
        }
    });
}

#[test]
fn optional_http_headers_middleware_adds_robots_canonical_and_ard_links() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.services.http_headers_middleware = true;
                seo.default_robots = vec![RobotsDirective::Index, RobotsDirective::Follow];
                #[cfg(feature = "ard")]
                {
                    seo.services.ard = true;
                }
            })
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/ping", async || "pong");
                });
            })
            .create();
        let response = app.get("/ping").await;
        response
            .assert_ok()
            .assert_header("x-robots-tag", "index, follow");
        let link = response.header("link").unwrap_or("");
        assert!(
            link.contains("<https://example.com/ping>; rel=\"canonical\""),
            "{link}"
        );
        #[cfg(feature = "ard")]
        assert!(
            link.contains("<https://example.com/.well-known/ard.json>; rel=\"ard\""),
            "{link}"
        );
    });
}

#[derive(Clone)]
struct Post {
    id: u64,
    title: String,
}

impl Seoable for Post {
    fn seo(&self, _ctx: &SeoContext) -> SeoPage {
        SeoPage::new()
            .title(self.title.clone())
            .description(format!("Description for {}", self.title))
            .canonical(format!("/posts/{}", self.id))
            .robots([RobotsDirective::Index, RobotsDirective::Follow])
            .open_graph(
                OpenGraph::new()
                    .image(OgImage::new(format!("/images/{}.jpg", self.id)).alt("Post image")),
            )
            .schema(Article::new().headline(self.title.clone()))
    }
}

fn post_document(config: &SeoConfig, post: &Post, path: &str) -> SeoDocument {
    let ctx = SeoContext::new(format!("https://example.com{path}")).locale("en_US");
    SeoDocument::build(config, &ctx)
        .merge_model(post)
        .finalize()
}

struct HandleInertia;

impl laravel::inertia::Middleware for HandleInertia {}

async fn view_show(
    Params(id): Params<u64>,
    config: Inject<SeoConfig>,
) -> laravel::Result<laravel::view::View> {
    let post = Post {
        id,
        title: format!("Post {id}"),
    };
    let document = post_document(&config, &post, &format!("/posts/{id}"));
    document
        .apply()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    Ok(laravel::view::view(
        "page",
        laravel::view::data! { id => id },
    ))
}

async fn inertia_show(
    Params(id): Params<u64>,
    config: Inject<SeoConfig>,
) -> laravel::Result<laravel::inertia::Page> {
    let post = Post {
        id,
        title: format!("Inertia Post {id}"),
    };
    let document = post_document(&config, &post, &format!("/inertia/posts/{id}"));
    let head = document
        .into_head()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    laravel::head::merge(head);
    Ok(laravel::inertia::render(
        "Posts/Show",
        laravel::inertia::props! { id => id },
    ))
}

async fn inertia_vue(
    Params(id): Params<u64>,
    config: Inject<SeoConfig>,
) -> laravel::Result<laravel::inertia::Page> {
    let post = Post {
        id,
        title: format!("Vue Post {id}"),
    };
    let document = post_document(&config, &post, &format!("/inertia/vue/{id}"));
    let head = document
        .into_head()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    laravel::head::merge(head);
    Ok(laravel::inertia::render(
        "Posts/Vue",
        laravel::inertia::props! { id => id },
    ))
}

async fn inertia_react(
    Params(id): Params<u64>,
    config: Inject<SeoConfig>,
) -> laravel::Result<laravel::inertia::Page> {
    let post = Post {
        id,
        title: format!("React Post {id}"),
    };
    let document = post_document(&config, &post, &format!("/inertia/react/{id}"));
    let head = document
        .into_head()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    laravel::head::merge(head);
    Ok(laravel::inertia::render(
        "Posts/React",
        laravel::inertia::props! { id => id },
    ))
}

async fn api_show(Params(id): Params<u64>, config: Inject<SeoConfig>) -> laravel::Result<Response> {
    let post = Post {
        id,
        title: format!("API Post {id}"),
    };
    let document = post_document(&config, &post, &format!("/api/posts/{id}"));
    let payload = document.to_payload();
    let mut response = Response::new(Json(payload));
    for (name, value) in document.http_headers() {
        response = response.with_header(name.as_str(), value.as_str());
    }
    Ok(response)
}

#[tokio::test]
async fn view_inertia_and_json_api_render_seo_and_keep_requests_isolated() {
    let temp = tempfile::tempdir().expect("tempdir");
    let views = temp.path().join("resources/views");
    std::fs::create_dir_all(&views).expect("views dir");
    std::fs::write(
        views.join("page.html"),
        "<!doctype html><html><head><meta charset=\"utf-8\">{{ head() }}</head><body>{{ id }}</body></html>",
    )
    .expect("page view");
    std::fs::write(
        views.join("app.html"),
        "<!doctype html><html><head><meta charset=\"utf-8\">{{ inertia_head }}</head><body>{{ inertia }}</body></html>",
    )
    .expect("app view");

    let app = builder(temp.path())
        .with_config(|config, _| {
            let seo = config.section_mut::<SeoConfig>();
            seo.base_url = Some("https://example.com".to_owned());
            seo.title_template =
                Some(laravel_seo::TitleTemplate::parse("%s | Example").expect("template"));
            seo.default_robots = vec![RobotsDirective::Index, RobotsDirective::Follow];
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(laravel::inertia::middleware(HandleInertia));
            });
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{id}", view_show);
                route.get("/inertia/posts/{id}", inertia_show);
                route.get("/inertia/vue/{id}", inertia_vue);
                route.get("/inertia/react/{id}", inertia_react);
            });
            routing.routes(|route| {
                route.get("/api/posts/{id}", api_show);
            });
        })
        .create();

    // Server-rendered view.
    app.get("/posts/1")
        .await
        .assert_ok()
        .assert_head()
        .title("Post 1 | Example")
        .meta("description", "Description for Post 1")
        .link("canonical", "https://example.com/posts/1")
        .schema("Article");

    // Inertia initial HTML and JSON protocols for Vue and React serverHead.
    app.get("/inertia/vue/1")
        .await
        .assert_ok()
        .assert_head()
        .title("Vue Post 1 | Example")
        .schema("Article");
    app.get("/inertia/react/2")
        .await
        .assert_ok()
        .assert_head()
        .title("React Post 2 | Example")
        .meta("description", "Description for React Post 2");
    app.get("/inertia/vue/1")
        .header("x-inertia", "true")
        .await
        .assert_inertia()
        .component("Posts/Vue")
        .has("head");
    app.get("/inertia/react/2")
        .header("x-inertia", "true")
        .await
        .assert_inertia()
        .component("Posts/React")
        .has("head");

    // JSON API payload and HTTP headers.
    let api = app.get("/api/posts/7").await;
    api.assert_ok()
        .assert_header("content-type", "application/json")
        .assert_header("x-robots-tag", "index, follow")
        .assert_header("link", "<https://example.com/posts/7>; rel=\"canonical\"");
    let payload: serde_json::Value = api.json();
    assert_eq!(payload["title"], "API Post 7 | Example");
    assert_eq!(payload["description"], "Description for API Post 7");
    assert_eq!(payload["canonical"], "https://example.com/posts/7");
    assert_eq!(
        payload["open_graph"]["images"][0]["url"],
        "https://example.com/images/7.jpg"
    );
    assert_eq!(payload["meta"][0]["name"], "description");
    assert!(
        payload["meta"]
            .as_array()
            .is_some_and(|tags| tags.iter().any(|tag| tag["name"] == "og:title"))
    );
    assert_eq!(payload["robots"][0], "index");

    // Concurrent requests for different Seoable models must not leak state.
    let (first, second) = tokio::join!(app.get("/api/posts/1"), app.get("/api/posts/2"),);
    let first_json = first.assert_ok().json();
    let second_json = second.assert_ok().json();
    assert_eq!(first_json["title"], "API Post 1 | Example");
    assert_eq!(second_json["title"], "API Post 2 | Example");
    assert_eq!(first_json["canonical"], "https://example.com/posts/1");
    assert_eq!(second_json["canonical"], "https://example.com/posts/2");
    assert_eq!(
        first_json["open_graph"]["images"][0]["url"],
        "https://example.com/images/1.jpg"
    );
    assert_eq!(
        second_json["open_graph"]["images"][0]["url"],
        "https://example.com/images/2.jpg"
    );

    let (first_view, second_view) = tokio::join!(app.get("/posts/11"), app.get("/posts/12"),);
    first_view
        .assert_ok()
        .assert_head()
        .title("Post 11 | Example")
        .link("canonical", "https://example.com/posts/11");
    second_view
        .assert_ok()
        .assert_head()
        .title("Post 12 | Example")
        .link("canonical", "https://example.com/posts/12");
}

#[laravel::http::middleware]
async fn mark_web(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("x-web-seo", "1")
}

#[test]
fn discovery_routes_can_opt_into_web_middleware_group() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.services.robots_route = true;
                seo.services.use_web_middleware = true;
            })
            .with_middleware(|middleware, _| {
                middleware.web(|web| {
                    web.append(mark_web);
                });
            })
            .create();
        app.get("/robots.txt")
            .await
            .assert_ok()
            .assert_header("x-web-seo", "1");
    });
}

#[test]
fn configured_provider_registers_seo_config_before_register() {
    let mut config = SeoConfig::new("Configured Site").base_url("https://configured.example");
    config.services.robots_route = true;
    config.robots = config.robots.comment("configured-provider");

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_NAME", "Fallback Name")
        .with_env("APP_URL", "https://fallback.example")
        .with_providers(|providers| {
            providers.add(SeoServiceProvider::new(config.clone()));
        })
        .create();

    assert_eq!(
        app.config().section::<SeoConfig>().site_name,
        "Configured Site"
    );
    laravel::testing::__run(async {
        let response = app.get("/robots.txt").await;
        response.assert_ok();
        assert!(response.text().contains("# configured-provider"));
        assert!(response.text().contains("User-agent: *"));
    });
}

#[cfg(any(feature = "ard", feature = "agent-skills", feature = "webmcp"))]
#[test]
fn registry_validation_helpers_accept_valid_and_skip_invalid() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                #[cfg(feature = "ard")]
                {
                    seo.services.ard = true;
                }
                #[cfg(feature = "agent-skills")]
                {
                    seo.services.agent_skills = true;
                }
                #[cfg(feature = "webmcp")]
                {
                    seo.services.webmcp = true;
                }
            })
            .with_services(|services| {
                #[cfg(feature = "ard")]
                {
                    services
                        .seo()
                        .ard_entry_or_warn("not-a-urn", "Bad", "website", "https://example.com")
                        .try_ard_entry(
                            "urn:air:example.com:content:good",
                            "Good",
                            "website",
                            "https://example.com/good",
                        )
                        .expect("valid ARD entry");
                }
                #[cfg(feature = "agent-skills")]
                {
                    services
                        .seo()
                        .agent_skill_or_warn("Bad Slug", "Bad", "Bad", "Bad")
                        .try_agent_skill("good-skill", "Good", "Good skill", "# Good")
                        .expect("valid skill");
                }
                #[cfg(feature = "webmcp")]
                {
                    services
                        .seo()
                        .webmcp_tool_or_warn(
                            "bad name",
                            "Bad",
                            serde_json::json!({"type": "object"}),
                        )
                        .try_webmcp_tool(
                            "good_tool",
                            "Good tool",
                            serde_json::json!({"type": "object"}),
                        )
                        .expect("valid tool");
                }
            })
            .create();

        #[cfg(feature = "ard")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/ard.json").await.text()).expect("json");
            let identifiers: Vec<&str> = value["entries"]
                .as_array()
                .expect("entries")
                .iter()
                .filter_map(|entry| entry["identifier"].as_str())
                .collect();
            assert!(identifiers.contains(&"urn:air:example.com:content:good"));
            assert!(!identifiers.iter().any(|id| id.contains("not-a-urn")));
        }
        #[cfg(feature = "agent-skills")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/agent-skills/index.json").await.text())
                    .expect("json");
            let names: Vec<&str> = value["skills"]
                .as_array()
                .expect("skills")
                .iter()
                .filter_map(|skill| skill["name"].as_str())
                .collect();
            assert_eq!(names, vec!["good-skill"]);
        }
        #[cfg(feature = "webmcp")]
        {
            let value: serde_json::Value =
                serde_json::from_str(&app.get("/.well-known/webmcp.json").await.text())
                    .expect("json");
            let names: Vec<&str> = value["tools"]
                .as_array()
                .expect("tools")
                .iter()
                .filter_map(|tool| tool["name"].as_str())
                .collect();
            assert_eq!(names, vec!["good_tool"]);
        }
    });
}

#[test]
fn cli_generates_robots_and_audits_cleanly() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = builder(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            let seo = config.section_mut::<SeoConfig>();
            seo.base_url = Some("https://example.com".to_owned());
            seo.default_title = Some("Example".to_owned());
            seo.default_description = Some("Example description".to_owned());
        })
        .create();

    let path = temp.path().to_string_lossy().into_owned();
    laravel::testing::__run(async {
        app.command_args(["seo:robots", "--write", &path])
            .await
            .assert_successful();
        let robots = std::fs::read_to_string(temp.path().join("robots.txt")).expect("robots file");
        assert!(robots.contains("User-agent: *"));

        app.command("seo:robots --validate --stdout")
            .await
            .assert_successful()
            .assert_output_contains("User-agent: *")
            .assert_error_output_contains("robots.txt is valid.");

        app.command_args(["seo:audit", "--write", &path])
            .await
            .assert_successful();
        let audit = std::fs::read_to_string(temp.path().join("seo-audit.txt")).expect("audit file");
        assert!(audit.contains("missing_og_image"));

        app.command("seo:audit --validate")
            .await
            .assert_successful()
            .assert_error_output_contains("SEO audit passed.");
    });
}

#[cfg(feature = "sitemap")]
#[test]
fn cli_seo_sitemap_writes_sitemap() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = builder(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.section_mut::<SeoConfig>().base_url = Some("https://example.com".to_owned());
        })
        .with_services(|app| {
            app.seo()
                .sitemap_url(laravel_seo::SitemapUrl::new("https://example.com/page"));
        })
        .create();
    let path = temp.path().to_string_lossy().into_owned();
    laravel::testing::__run(async {
        app.command_args(["seo:sitemap", "--write", &path, "--validate"])
            .await
            .assert_successful();
        let sitemap = std::fs::read_to_string(temp.path().join("sitemap.xml")).expect("sitemap");
        assert!(sitemap.contains("<loc>https://example.com/page</loc>"));
        app.command("seo:sitemap --stdout")
            .await
            .assert_successful()
            .assert_output_contains("<urlset");
    });
}

#[cfg(feature = "ard")]
#[test]
fn cli_seo_ard_writes_both_catalogs() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = builder(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.section_mut::<SeoConfig>().base_url = Some("https://example.com".to_owned());
        })
        .with_services(|app| {
            app.seo().ard_entry(
                laravel_seo::ArdEntry::try_new(
                    "urn:air:example.com:content:home",
                    "Home",
                    "website",
                    "https://example.com/",
                )
                .expect("entry"),
            );
        })
        .create();
    let path = temp.path().to_string_lossy().into_owned();
    laravel::testing::__run(async {
        app.command_args(["seo:ard", "--write", &path, "--validate"])
            .await
            .assert_successful();
        let ard = std::fs::read_to_string(temp.path().join("ard.json")).expect("ard");
        let catalog =
            std::fs::read_to_string(temp.path().join("ai-catalog.json")).expect("catalog");
        assert_eq!(ard, catalog);
        assert!(ard.contains("urn:air:example.com:content:home"));
        app.command("seo:ard --stdout")
            .await
            .assert_successful()
            .assert_output_contains("\"specVersion\": \"1.0\"");
    });
}

#[cfg(feature = "agent-skills")]
#[test]
fn cli_seo_skills_writes_index_and_markdown() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = builder(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.seo().agent_skill(
                laravel_seo::AgentSkill::new("seo-audit", "SEO Audit", "Audits SEO")
                    .expect("skill")
                    .body("# Audit"),
            );
        })
        .create();
    let path = temp.path().to_string_lossy().into_owned();
    laravel::testing::__run(async {
        app.command_args(["seo:skills", "--write", &path, "--validate"])
            .await
            .assert_successful();
        let index =
            std::fs::read_to_string(temp.path().join("agent-skills/index.json")).expect("index");
        assert!(index.contains("\"seo-audit\""));
        let markdown = std::fs::read_to_string(temp.path().join("agent-skills/seo-audit/SKILL.md"))
            .expect("skill markdown");
        assert!(markdown.starts_with("---\nname: seo-audit\n"));
        app.command("seo:skills --stdout")
            .await
            .assert_successful()
            .assert_output_contains("seo-audit");
    });
}

#[cfg(feature = "llms")]
#[test]
fn cli_seo_llms_writes_both_documents() {
    let temp = tempfile::tempdir().expect("tempdir");
    let app = builder(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.section_mut::<SeoConfig>().llms =
                Some(laravel_seo::LlmsTxt::new("Example Docs").summary("Docs for Example"));
        })
        .with_services(|app| {
            app.seo().llms_section(
                laravel_seo::LlmsSection::new("Guides").entry("Start", "/start", None),
            );
        })
        .create();
    let path = temp.path().to_string_lossy().into_owned();
    laravel::testing::__run(async {
        app.command_args(["seo:llms", "--write", &path, "--validate"])
            .await
            .assert_successful();
        let txt = std::fs::read_to_string(temp.path().join("llms.txt")).expect("llms.txt");
        let full =
            std::fs::read_to_string(temp.path().join("llms-full.txt")).expect("llms-full.txt");
        assert!(txt.contains("# Example Docs"));
        assert!(txt.contains("## Guides"));
        assert!(full.contains("URL: /start"));
        app.command("seo:llms --stdout")
            .await
            .assert_successful()
            .assert_output_contains("- [Start](/start)");
    });
}

#[test]
fn registry_cache_is_shared_across_clones_and_invalidated_on_mutation() {
    let base = SeoConfig::new("Example").base_url("https://example.com");
    let mut registry = laravel_seo::SeoRegistry::new();
    let clone = registry.clone();

    assert_eq!(registry.cache_id(), clone.cache_id());
    let warm = registry.robots_txt(&base);
    assert!(warm.contains("User-agent: *"));
    assert_eq!(clone.robots_txt(&base), warm);
    assert_eq!(registry.cache_id(), clone.cache_id());

    registry.comment("cache-invalidated");
    assert_ne!(registry.cache_id(), clone.cache_id());
    let updated = registry.robots_txt(&base);
    assert!(updated.contains("# cache-invalidated"));
    assert!(!clone.robots_txt(&base).contains("# cache-invalidated"));

    registry.configure(|seo| seo.site_name = "Updated".to_owned());
    assert_eq!(registry.effective_config(&base).site_name, "Updated");
    assert_eq!(clone.effective_config(&base).site_name, "Example");

    #[cfg(feature = "ard")]
    {
        let before = registry.cache_id();
        registry
            .try_ard_entry(
                "urn:air:example.com:content:cache",
                "Cache",
                "website",
                "https://example.com/cache",
            )
            .expect("valid entry");
        assert_ne!(before, registry.cache_id());
        let json = registry.ard_json(&base).expect("ard json");
        assert!(json.contains("urn:air:example.com:content:cache"));
        let before = registry.cache_id();
        registry
            .try_ard_entry(
                "urn:air:example.com:content:cache2",
                "Cache 2",
                "website",
                "https://example.com/cache2",
            )
            .expect("valid entry");
        assert_ne!(before, registry.cache_id());
        assert!(
            registry
                .ard_json(&base)
                .expect("ard json")
                .contains("urn:air:example.com:content:cache2")
        );
    }
}

async fn page_document_handler(config: Inject<SeoConfig>) -> String {
    let ctx = SeoContext::new("https://example.com/page");
    let document = SeoDocument::build(&config, &ctx)
        .merge(
            SeoPage::new()
                .exact_title("Page")
                .description("Page description")
                .canonical("/custom")
                .robots([RobotsDirective::NoIndex, RobotsDirective::Follow]),
        )
        .finalize();
    if document.apply().is_err() {
        return "error".to_owned();
    }
    "page".to_owned()
}

async fn manual_headers_handler(config: Inject<SeoConfig>) -> Response {
    let ctx = SeoContext::new("https://example.com/manual");
    let document = SeoDocument::build(&config, &ctx)
        .merge(
            SeoPage::new()
                .exact_title("Manual")
                .description("Manual description")
                .canonical("/manual-doc")
                .robots([RobotsDirective::NoIndex, RobotsDirective::Follow]),
        )
        .finalize();
    let _ = document.apply();
    Response::new("manual")
        .with_header("x-robots-tag", "manual")
        .with_header("link", "<https://manual.example/>; rel=\"canonical\"")
}

async fn plain_headers_handler() -> Response {
    Response::new("plain").with_header("x-robots-tag", "manual-plain")
}

#[test]
fn seo_http_headers_prefers_document_page_headers_and_keeps_manual_headers() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.base_url = Some("https://example.com".to_owned());
                seo.default_robots = vec![RobotsDirective::Index, RobotsDirective::Follow];
                seo.services.http_headers_middleware = true;
            })
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/page", page_document_handler);
                    route.get("/manual", manual_headers_handler);
                    route.get("/plain", plain_headers_handler);
                });
            })
            .create();

        let page = app.get("/page").await;
        page.assert_ok()
            .assert_header("x-robots-tag", "noindex, follow")
            .assert_header_contains("link", "<https://example.com/custom>; rel=\"canonical\"");
        assert!(
            !page
                .header("link")
                .unwrap_or("")
                .contains("https://example.com/page")
        );

        let manual = app.get("/manual").await;
        manual
            .assert_ok()
            .assert_header("x-robots-tag", "manual")
            .assert_header("link", "<https://manual.example/>; rel=\"canonical\"");

        let plain = app.get("/plain").await;
        plain
            .assert_ok()
            .assert_header("x-robots-tag", "manual-plain")
            .assert_header_contains("link", "<https://example.com/plain>; rel=\"canonical\"");
    });
}

#[cfg(feature = "sitemap")]
struct AsyncRouteSource;

#[cfg(feature = "sitemap")]
impl laravel_seo::AsyncSitemapSource for AsyncRouteSource {
    fn sitemap_urls<'a>(
        &'a self,
        base_url: &'a str,
    ) -> laravel_seo::BoxFuture<'a, laravel_seo::Result<Vec<laravel_seo::SitemapUrl>>> {
        let url = format!("{base_url}/async-route");
        Box::pin(async move { Ok(vec![laravel_seo::SitemapUrl::new(url)]) })
    }
}

#[cfg(feature = "sitemap")]
#[test]
fn sitemap_route_awaits_async_sitemap_sources() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.sitemap = true;
            })
            .with_services(|app| {
                app.seo().async_sitemap_source(AsyncRouteSource);
            })
            .create();
        let response = app.get("/sitemap.xml").await;
        response.assert_ok();
        assert!(
            response
                .text()
                .contains("<loc>https://example.com/async-route</loc>")
        );
    });
}

#[cfg(feature = "sitemap")]
struct FailingAsyncRouteSource;

#[cfg(feature = "sitemap")]
impl laravel_seo::AsyncSitemapSource for FailingAsyncRouteSource {
    fn sitemap_urls<'a>(
        &'a self,
        _base_url: &'a str,
    ) -> laravel_seo::BoxFuture<'a, laravel_seo::Result<Vec<laravel_seo::SitemapUrl>>> {
        Box::pin(async {
            Err(laravel_seo::Error::Validation(
                "internal-secret-token-42".to_owned(),
            ))
        })
    }
}

#[cfg(feature = "sitemap")]
#[test]
fn endpoint_errors_return_generic_500_without_internal_details() {
    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                config.section_mut::<SeoConfig>().services.sitemap = true;
            })
            .with_services(|app| {
                app.seo().async_sitemap_source(FailingAsyncRouteSource);
            })
            .create();
        let response = app.get("/sitemap.xml").await;
        response.assert_status(500);
        let body = response.text();
        assert_eq!(body, "Internal Server Error");
        assert!(!body.contains("internal-secret-token-42"));
        assert!(!body.contains("SEO error"));
    });
}

#[cfg(feature = "llms")]
async fn markdown_docs_handler() -> &'static str {
    "plain docs"
}

#[cfg(feature = "llms")]
async fn markdown_page_handler() -> &'static str {
    "plain page"
}

#[cfg(feature = "llms")]
#[test]
fn markdown_for_agents_negotiates_resolver_fallback_and_vary() {
    use laravel_seo::llms::markdown_for_agents;
    use laravel_seo::{ContentSignal, LlmsSection, LlmsTxt, RobotsRule};

    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_config(|config, _| {
                let seo = config.section_mut::<SeoConfig>();
                seo.base_url = Some("https://example.com".to_owned());
                seo.llms = Some(
                    LlmsTxt::new("Example Docs")
                        .summary("Docs summary")
                        .section(LlmsSection::new("Guides").entry(
                            "Start",
                            "/start",
                            Some("Begin"),
                        )),
                );
                seo.robots = std::mem::take(&mut seo.robots).agent(
                    "*",
                    RobotsRule::new().content_signal(
                        ContentSignal::new()
                            .search(true)
                            .ai_input(false)
                            .ai_train(false),
                    ),
                );
            })
            .with_services(|app| {
                app.seo().markdown_resolver(|path: &str| {
                    (path == "/docs").then(|| "# Docs markdown".to_owned())
                });
            })
            .with_middleware(|middleware, _| {
                middleware.append(markdown_for_agents);
            })
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/docs", markdown_docs_handler);
                    route.get("/page", markdown_page_handler);
                });
            })
            .create();

        let normal = app.get("/docs").await;
        normal.assert_ok().assert_header("vary", "Accept");
        assert_eq!(normal.text(), "plain docs");
        assert!(normal.header("x-markdown-tokens").is_none());

        let docs_markdown = app.get("/docs").header("accept", "text/markdown").await;
        docs_markdown
            .assert_ok()
            .assert_header("content-type", "text/markdown; charset=utf-8")
            .assert_header("vary", "Accept")
            .assert_header("content-signal", "search=yes, ai-input=no, ai-train=no");
        assert_eq!(docs_markdown.text(), "# Docs markdown");
        assert_eq!(
            docs_markdown.header("x-markdown-tokens"),
            Some("4".to_owned().as_str())
        );

        let fallback = app
            .get("/page")
            .header("accept", "text/html, text/markdown;q=0.9")
            .await;
        fallback
            .assert_ok()
            .assert_header("content-type", "text/markdown; charset=utf-8")
            .assert_header("vary", "Accept");
        assert!(fallback.text().contains("# Example Docs"));
        assert!(fallback.text().contains("# Guides"));
        assert!(fallback.text().contains("URL: /start"));
        assert!(fallback.header("x-markdown-tokens").is_some());
    });

    laravel::testing::__run(async {
        let app = builder(env!("CARGO_MANIFEST_DIR"))
            .with_middleware(|middleware, _| {
                middleware.append(markdown_for_agents);
            })
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/plain", markdown_page_handler);
                });
            })
            .create();
        let response = app.get("/plain").header("accept", "text/markdown").await;
        response.assert_ok().assert_header("vary", "Accept");
        assert_eq!(response.text(), "plain page");
        assert!(response.header("x-markdown-tokens").is_none());
    });
}
