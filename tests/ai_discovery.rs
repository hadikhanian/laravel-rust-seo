#![cfg_attr(feature = "ard", allow(unused_imports))]

#[cfg(feature = "ard")]
mod ard_tests {
    use laravel_seo::robots::{RobotsPolicy, RobotsPreset};
    use laravel_seo::{
        AI_CATALOG_PATH, ARD_PATH, ARD_SPEC_VERSION, ArdCatalog, ArdEntry, ArdHost,
        ArdTrustManifest, Error, Severity, validate_urn,
    };

    #[test]
    fn ard_v1_catalog_serializes_validates_and_builds_helpers() {
        let entry = ArdEntry::try_new(
            "urn:air:example.com:content:home",
            "Example Home",
            "website",
            "https://example.com/",
        )
        .expect("valid entry")
        .description("Example website")
        .capabilities(["content", "search"])
        .representative_queries(["what is example", "example homepage"])
        .trust_manifest(
            ArdTrustManifest::new()
                .identity("https://example.com/about")
                .license("https://example.com/license")
                .contact("mailto:hello@example.com"),
        );

        let mut catalog = ArdCatalog::new("Example", "example.com");
        catalog.add(entry);
        catalog.validate().expect("catalog valid");
        assert!(catalog.audit().is_empty());

        let json = catalog.to_json().expect("json");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["specVersion"], ARD_SPEC_VERSION);
        assert_eq!(value["specVersion"], "1.0");
        assert_eq!(value["host"]["displayName"], "Example");
        assert_eq!(value["host"]["identifier"], "example.com");
        assert_eq!(
            value["entries"][0]["identifier"],
            "urn:air:example.com:content:home"
        );
        assert_eq!(value["entries"][0]["type"], "website");
        assert_eq!(value["entries"][0]["displayName"], "Example Home");
        assert_eq!(value["entries"][0]["url"], "https://example.com/");
        assert_eq!(
            value["entries"][0]["trustManifest"]["identity"],
            "https://example.com/about"
        );
        assert_eq!(
            value["entries"][0]["representativeQueries"][0],
            "what is example"
        );

        let pretty = catalog.to_pretty_json().expect("pretty json");
        let pretty_value: serde_json::Value = serde_json::from_str(&pretty).expect("valid pretty");
        assert_eq!(pretty_value, value);

        let response = catalog.to_http_response().expect("response");
        assert_eq!(response.status(), 200);
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("application/json; charset=utf-8")
        );
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok()),
            Some("*")
        );

        assert_eq!(
            ArdCatalog::catalog_url("https://example.com/"),
            "https://example.com/.well-known/ard.json"
        );
        assert_eq!(
            ArdCatalog::agentmap_url("https://example.com"),
            "https://example.com/.well-known/ard.json"
        );
        assert_eq!(ARD_PATH, "/.well-known/ard.json");
        assert_eq!(AI_CATALOG_PATH, "/.well-known/ai-catalog.json");
        let tag = ArdCatalog::link_tag("https://example.com");
        assert_eq!(tag.rel, "ard");
        assert_eq!(tag.href, "https://example.com/.well-known/ard.json");
        let (name, value) = ArdCatalog::link_header("https://example.com");
        assert_eq!(name, "Link");
        assert_eq!(
            value,
            "<https://example.com/.well-known/ard.json>; rel=\"ard\""
        );

        let policy = RobotsPolicy::from_preset(RobotsPreset::Custom).allow("*", "/");
        let policy = catalog.register_agentmap(policy, "https://example.com");
        assert!(
            policy
                .render()
                .contains("Agentmap: https://example.com/.well-known/ard.json\n")
        );
        assert_eq!(policy.agentmaps().len(), 1);
    }

    #[test]
    fn ard_urn_and_entry_validation_rejects_bad_input() {
        for valid in [
            "urn:air:example.com:content:home",
            "urn:air:sub.example.co.uk:webmcp:search-tool",
            "urn:air:localhost:skills:seo_audit",
        ] {
            validate_urn(valid).unwrap_or_else(|error| panic!("{valid}: {error}"));
        }
        for invalid in [
            "urn:air:example.com:content",
            "urn:air::content:home",
            "urn:air:example.com::home",
            "urn:air:example.com:content:",
            "https://example.com/content/home",
            "urn:air:example.com:content:bad name",
            "urn:air:example.com:content:home:extra",
        ] {
            assert!(
                matches!(validate_urn(invalid), Err(Error::Validation(_))),
                "expected invalid URN for {invalid}"
            );
        }

        assert!(matches!(
            ArdEntry::try_new("not-a-urn", "Name", "type", "https://example.com"),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            ArdEntry::try_new(
                "urn:air:example.com:content:x",
                " ",
                "type",
                "https://example.com"
            ),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            ArdEntry::try_new("urn:air:example.com:content:x", "Name", "type", "/relative"),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            ArdEntry::try_new(
                "urn:air:example.com:content:x",
                "Name",
                "type",
                "ftp://example.com"
            ),
            Err(Error::Validation(_))
        ));

        let mut entry = ArdEntry::try_new(
            "urn:air:example.com:content:x",
            "Name",
            "type",
            "https://example.com",
        )
        .expect("valid");
        entry.representative_queries = vec!["one".to_owned(); 6];
        assert!(matches!(entry.validate(), Err(Error::Validation(_))));

        let entry = ArdEntry::try_new(
            "urn:air:example.com:content:empty",
            "Empty",
            "type",
            "https://example.com",
        )
        .expect("valid");
        let catalog = ArdCatalog::new("Example", "example.com").entry(entry);
        let advisories = catalog.audit();
        assert!(advisories.iter().any(|diagnostic| {
            diagnostic.code == "ard_missing_representative_queries"
                && diagnostic.severity == Severity::Warning
        }));

        assert_eq!(
            ArdHost::new("Example", "https://example.com/").domain(),
            "example.com"
        );
    }
}

#[cfg(feature = "agent-skills")]
mod agent_skills_tests {
    use laravel_seo::{
        AGENT_SKILLS_SCHEMA, AgentSkill, AgentSkillsIndex, Error, SkillSlug, SkillType,
    };
    use sha2::{Digest, Sha256};

    #[test]
    fn skill_slug_validation_covers_edge_cases() {
        for valid in ["a", "seo-audit", "agent123", &"a".repeat(64)] {
            assert!(
                SkillSlug::parse(valid).is_ok(),
                "expected valid slug {valid}"
            );
        }
        for invalid in [
            "",
            "Upper",
            "-leading",
            "trailing-",
            "double--hyphen",
            "with space",
            "under_score",
            "slash/name",
        ] {
            assert!(
                matches!(SkillSlug::parse(invalid), Err(Error::Validation(_))),
                "expected invalid slug {invalid}"
            );
        }
        assert!(SkillSlug::parse("a".repeat(65)).is_err());
        assert_eq!(
            SkillSlug::parse("seo-audit").expect("slug").as_str(),
            "seo-audit"
        );
        assert_eq!(
            "seo-audit"
                .parse::<SkillSlug>()
                .expect("fromstr")
                .to_string(),
            "seo-audit"
        );
    }

    #[test]
    fn skill_markdown_frontmatter_and_exact_sha256_digest() {
        let skill = AgentSkill::new(
            "seo-audit",
            "SEO Audit \"Skill\"",
            "Audits pages for SEO issues.\nSecond line.",
        )
        .expect("valid")
        .license("MIT")
        .body("# Instructions\n\n1. Inspect the head tags.\n2. Run diagnostics.");
        assert_eq!(skill.skill_type, SkillType::SkillMd);
        assert_eq!(
            skill.resolved_url(),
            "/.well-known/agent-skills/seo-audit/SKILL.md"
        );

        let markdown = skill.render_markdown();
        assert!(markdown.starts_with("---\nname: seo-audit\n"));
        assert!(markdown.contains("title: \"SEO Audit \\\"Skill\\\"\"\n"));
        assert!(
            markdown.contains("description: \"Audits pages for SEO issues.\\nSecond line.\"\n")
        );
        assert!(markdown.contains("license: \"MIT\"\n"));
        assert!(markdown.contains("---\n# Instructions\n\n1. Inspect the head tags."));
        assert!(markdown.ends_with('\n'));

        let expected = format!(
            "sha256:{}",
            hex::encode(Sha256::digest(markdown.as_bytes()))
        );
        assert_eq!(skill.digest(), expected);
        assert!(expected.starts_with("sha256:"));
        assert_eq!(expected.len(), "sha256:".len() + 64);

        let archive = AgentSkill::new("archive-skill", "Archive", "Packaged skill")
            .expect("valid")
            .archive()
            .url("https://example.com/skills/archive.zip")
            .body("Body");
        assert_eq!(archive.skill_type, SkillType::Archive);
        assert_eq!(archive.skill_type.as_str(), "archive");
        assert_eq!(
            archive.index_entry().url,
            "https://example.com/skills/archive.zip"
        );

        let index = AgentSkillsIndex::new()
            .skill(skill)
            .skill(archive.clone())
            .skill(archive);
        assert_eq!(index.skills.len(), 2);
        assert_eq!(index.schema, AGENT_SKILLS_SCHEMA);
        index.validate().expect("valid index");
        let json = index.to_json().expect("json");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["$schema"], AGENT_SKILLS_SCHEMA);
        assert_eq!(value["skills"][0]["name"], "seo-audit");
        assert_eq!(value["skills"][0]["type"], "skill-md");
        assert_eq!(
            value["skills"][0]["digest"],
            skill_digest(&value["skills"][0]["digest"])
        );
        assert_eq!(
            value["skills"][0]["digest"],
            format!(
                "sha256:{}",
                hex::encode(Sha256::digest(
                    index.markdown("seo-audit").expect("markdown").as_bytes()
                ))
            )
        );
        assert_eq!(value["skills"][1]["type"], "archive");
        assert_eq!(
            value["skills"][1]["url"],
            "https://example.com/skills/archive.zip"
        );
        assert!(index.markdown("missing").is_none());

        let response = index.to_http_response().expect("response");
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("application/json; charset=utf-8")
        );
        let markdown_response = index.find("seo-audit").expect("skill").to_http_response();
        assert_eq!(
            markdown_response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("text/markdown; charset=utf-8")
        );

        assert!(matches!(
            AgentSkill::new("Bad Slub", "T", "D"),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            AgentSkill::new("ok-slug", " ", "D"),
            Err(Error::Validation(_))
        ));
    }

    fn skill_digest(value: &serde_json::Value) -> String {
        value.as_str().unwrap_or("").to_owned()
    }
}

#[cfg(all(feature = "agent-skills", feature = "ard"))]
mod skills_ard_tests {
    use laravel_seo::{AgentSkill, AgentSkillsIndex, ArdCatalog};

    #[test]
    fn published_skills_register_into_ard_catalog() {
        let skill = AgentSkill::new("seo-audit", "SEO Audit", "Audits SEO metadata")
            .expect("skill")
            .license("MIT")
            .body("# Audit");
        let index = AgentSkillsIndex::new().skill(skill);
        let mut catalog = ArdCatalog::new("Example", "example.com");
        index.register_in_ard(&mut catalog);
        let entry = catalog
            .entries()
            .iter()
            .find(|entry| entry.identifier == "urn:air:example.com:skills:seo-audit")
            .expect("registered entry");
        assert_eq!(entry.entry_type, "agent-skill");
        assert_eq!(entry.display_name, "SEO Audit");
        assert_eq!(
            entry.url,
            "https://example.com/.well-known/agent-skills/seo-audit/SKILL.md"
        );
        assert_eq!(entry.representative_queries.len(), 2);
        assert_eq!(
            entry
                .trust_manifest
                .as_ref()
                .and_then(|manifest| manifest.license.as_deref()),
            Some("MIT")
        );
    }
}

#[cfg(feature = "webmcp")]
mod webmcp_tests {
    use laravel_seo::{
        Error, OgImage, OpenGraph, RobotsDirective, SeoConfig, SeoContext, SeoDocument, SeoPage,
        ToolAnnotations, WebMcpRegistry, WebMcpTool,
    };
    use serde_json::json;

    fn schema() -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "query": { "type": "string" }
            },
            "required": ["query"]
        })
    }

    #[test]
    fn webmcp_tools_validate_deduplicate_and_render_manifest_and_form_attrs() {
        let tool = WebMcpTool::try_new("search_pages", "Search pages", schema())
            .expect("valid")
            .annotations(ToolAnnotations::new().read_only(true).idempotent(true))
            .endpoint("/api/search")
            .method("POST")
            .auth_required(false);
        tool.validate().expect("valid");

        let attrs = tool.declarative_form_attrs();
        assert_eq!(
            attrs.get("toolname").map(String::as_str),
            Some("search_pages")
        );
        assert_eq!(
            attrs.get("tooldescription").map(String::as_str),
            Some("Search pages")
        );
        assert_eq!(
            attrs.get("toolautosubmit").map(String::as_str),
            Some("true")
        );

        let destructive = WebMcpTool::try_new("delete_page", "Delete a page", schema())
            .expect("valid")
            .annotations(ToolAnnotations::new().destructive(true));
        assert_eq!(
            destructive
                .declarative_form_attrs()
                .get("toolautosubmit")
                .map(String::as_str),
            Some("false")
        );

        let mut registry = WebMcpRegistry::new();
        registry.register(tool.clone()).expect("register");
        registry
            .register(
                WebMcpTool::try_new("search_pages", "Updated search", schema()).expect("valid"),
            )
            .expect("replace");
        assert_eq!(registry.tools().len(), 1);
        assert_eq!(registry.tools()[0].description, "Updated search");

        let manifest = registry.manifest();
        assert_eq!(manifest.tools.len(), 1);
        let json = registry.to_json().expect("json");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["tools"][0]["name"], "search_pages");
        assert_eq!(value["tools"][0]["inputSchema"]["type"], "object");
        assert_eq!(value["tools"][0]["authRequired"], false);

        let response = registry.to_http_response().expect("response");
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("application/json; charset=utf-8")
        );

        for (name, description, schema) in [
            ("", "desc", schema()),
            ("bad name", "desc", schema()),
            ("ok", "  ", schema()),
            ("ok", "desc", json!("not an object")),
            ("ok", "desc", json!({"type": "array"})),
            ("ok", "desc", json!({"type": "object", "properties": "no"})),
            ("ok", "desc", json!({"type": "object", "required": "no"})),
        ] {
            assert!(
                matches!(
                    WebMcpTool::try_new(name, description, schema),
                    Err(Error::Validation(_))
                ),
                "expected validation error for {name:?}"
            );
        }
    }

    #[test]
    fn webmcp_register_script_uses_fallback_and_escapes_script_breakout() {
        let tool = WebMcpTool::try_new(
            "search_pages",
            "</script><script>alert(1)</script>",
            schema(),
        )
        .expect("valid");
        let registry = WebMcpRegistry::new().try_tool(tool).expect("registry");
        let script = registry.render_register_script();
        assert!(script.starts_with("<script>"));
        assert!(script.ends_with("</script>"));
        assert!(script.contains("document.modelContext?.registerTool"));
        assert!(script.contains("navigator.modelContext?.registerTool"));
        assert!(script.contains("search_pages"));
        assert!(!script.contains("</script><script>"));
        assert!(script.contains("<\\/script>"));
        assert_eq!(script.matches("</script>").count(), 1);
    }

    #[test]
    fn webmcp_register_script_supports_csp_nonce_safely() {
        let tool = WebMcpTool::try_new(
            "search_pages",
            "</script><script>alert(1)</script>",
            schema(),
        )
        .expect("valid");
        let registry = WebMcpRegistry::new().try_tool(tool).expect("registry");

        let with_nonce = registry.render_register_script_with_nonce("  abc123  ");
        assert!(with_nonce.starts_with("<script nonce=\"abc123\">"));
        assert!(with_nonce.ends_with("</script>"));
        assert!(with_nonce.contains("document.modelContext?.registerTool"));
        assert!(with_nonce.contains("<\\/script>"));
        assert_eq!(with_nonce.matches("</script>").count(), 1);

        assert_eq!(
            registry.render_register_script_with_nonce(""),
            registry.render_register_script()
        );
        assert_eq!(
            registry.render_register_script_with_nonce("   "),
            registry.render_register_script()
        );
        assert!(
            !registry
                .render_register_script_with_nonce("   ")
                .contains("nonce=")
        );

        let hostile_nonce = "\"><script>alert(1)</script>";
        let escaped = registry.render_register_script_with_nonce(hostile_nonce);
        assert!(
            escaped
                .starts_with("<script nonce=\"&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;\">")
        );
        assert!(!escaped.contains("\"><script>alert(1)</script>\">"));
        assert_eq!(escaped.matches("</script>").count(), 1);
        assert!(escaped.contains("<\\/script>"));
    }

    #[test]
    fn webmcp_wires_into_seo_page_document_and_payload() {
        let tool = WebMcpTool::try_new("search_pages", "Search pages", schema()).expect("valid");
        let updated = WebMcpTool::try_new("search_pages", "Updated", schema()).expect("valid");
        let config = SeoConfig::new("Example").base_url("https://example.com");
        let ctx = SeoContext::new("https://example.com/page");
        let doc = SeoDocument::build(&config, &ctx)
            .merge(
                SeoPage::new()
                    .title("Page")
                    .description("Page description")
                    .canonical("/page")
                    .robots([RobotsDirective::Index, RobotsDirective::Follow])
                    .open_graph(OpenGraph::new().image(OgImage::new("/og.jpg").alt("OG")))
                    .webmcp(tool),
            )
            .merge(SeoPage::new().webmcp(updated))
            .finalize();
        assert_eq!(doc.webmcp.as_ref().map(Vec::len), Some(1));
        assert_eq!(
            doc.webmcp
                .as_ref()
                .and_then(|tools| tools.first())
                .map(|tool| tool.description.as_str()),
            Some("Updated")
        );
        let payload = doc.to_payload();
        assert_eq!(payload.webmcp.as_ref().map(Vec::len), Some(1));
        let json = serde_json::to_value(&payload).expect("serializes");
        assert_eq!(json["webmcp"][0]["name"], "search_pages");
    }

    #[cfg(feature = "ard")]
    #[test]
    fn webmcp_tools_auto_register_into_ard_catalog() {
        let tool = WebMcpTool::try_new("search_pages", "Search pages", schema())
            .expect("valid")
            .endpoint("/api/search");
        let registry = WebMcpRegistry::new().try_tool(tool).expect("registry");
        let mut catalog = laravel_seo::ArdCatalog::new("Example", "example.com");
        registry.register_in_ard(&mut catalog);
        let entry = catalog
            .entries()
            .iter()
            .find(|entry| entry.identifier == "urn:air:example.com:webmcp:search-pages")
            .expect("registered");
        assert_eq!(entry.entry_type, "webmcp-tool");
        assert_eq!(entry.url, "https://example.com/api/search");
    }
}

#[cfg(feature = "llms")]
mod llms_tests {
    use laravel_seo::{ContentSignal, LlmsLink, LlmsSection, LlmsTxt, MarkdownResponse};

    #[test]
    fn llms_txt_and_full_render_follow_llmstxt_org() {
        let doc = LlmsTxt::new("Example Docs")
            .summary("Documentation for Example.")
            .details("Start with the guides.")
            .section(
                LlmsSection::new("Guides")
                    .link(
                        LlmsLink::new("Getting Started", "https://example.com/start")
                            .description("Install and configure"),
                    )
                    .entry("API", "https://example.com/api", None),
            );
        let txt = doc.render_llms_txt();
        assert!(txt.starts_with("# Example Docs\n"));
        assert!(txt.contains("> Documentation for Example.\n"));
        assert!(txt.contains("Start with the guides.\n"));
        assert!(txt.contains("## Guides\n"));
        assert!(
            txt.contains("- [Getting Started](https://example.com/start): Install and configure\n")
        );
        assert!(txt.contains("- [API](https://example.com/api)\n"));

        let full = doc.render_llms_full_txt();
        assert!(full.contains("# Example Docs"));
        assert!(full.contains("# Guides"));
        assert!(full.contains("## Getting Started"));
        assert!(full.contains("URL: https://example.com/start"));
        assert!(full.contains("Install and configure"));
        assert!(full.contains("URL: https://example.com/api"));

        let response = doc.llms_txt_response();
        assert_eq!(
            response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("text/plain; charset=utf-8")
        );
    }

    #[test]
    fn markdown_negotiation_sets_tokens_vary_and_content_signal_headers() {
        let body = "Hello Markdown world";
        let expected_tokens = body.chars().count().div_ceil(4);
        let response =
            MarkdownResponse::from_accept_header(body, Some("text/html, text/markdown;q=0.9"))
                .expect("accepts markdown");
        assert_eq!(response.token_count(), expected_tokens);
        assert!(MarkdownResponse::accepts_markdown("text/markdown"));
        assert!(!MarkdownResponse::accepts_markdown("text/markdown;q=0"));
        assert!(MarkdownResponse::from_accept_header(body, Some("application/json")).is_none());
        assert!(MarkdownResponse::from_accept_header(body, None).is_none());

        let response = response.with_signal(
            &ContentSignal::new()
                .search(true)
                .ai_input(false)
                .ai_train(false),
        );
        let http = response.into_response();
        assert_eq!(
            http.headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok()),
            Some("text/markdown; charset=utf-8")
        );
        assert_eq!(
            http.headers().get("vary").and_then(|v| v.to_str().ok()),
            Some("Accept")
        );
        assert_eq!(
            http.headers()
                .get("x-markdown-tokens")
                .and_then(|v| v.to_str().ok()),
            Some(expected_tokens.to_string().as_str())
        );
        assert_eq!(
            http.headers()
                .get("content-signal")
                .and_then(|v| v.to_str().ok()),
            Some("search=yes, ai-input=no, ai-train=no")
        );
        assert_eq!(MarkdownResponse::new("").token_count(), 0);
    }
}

#[cfg(feature = "indexnow")]
mod indexnow_tests {
    use laravel_seo::{
        Error, IndexNowClient, IndexNowConfig, IndexNowFake, IndexNowRecord, IndexNowSubmission,
    };

    #[test]
    fn indexnow_config_validation_and_submission_url_checks() {
        let config =
            IndexNowConfig::try_new("abcdef1234567890", "example.com").expect("valid config");
        assert_eq!(config.endpoint, "https://api.indexnow.org/indexnow");
        assert_eq!(config.key_url(), "https://example.com/abcdef1234567890.txt");
        assert_eq!(config.verification_path(), "/abcdef1234567890.txt");
        assert!(config.verify_key("abcdef1234567890"));
        assert!(!config.verify_key("wrong"));

        let configured = IndexNowConfig::try_new("abcdef1234567890", "https://Example.com/")
            .expect("valid")
            .key_location("https://cdn.example.com/key.txt");
        assert_eq!(configured.host, "example.com");
        assert_eq!(configured.key_url(), "https://cdn.example.com/key.txt");

        for (key, host) in [
            ("short", "example.com"),
            ("has space 123", "example.com"),
            ("abcdefghijklmnop", ""),
            ("abcdefghijklmnop", "bad host"),
            ("abcdefghijklmnop", "ftp://example.com"),
        ] {
            assert!(
                matches!(
                    IndexNowConfig::try_new(key, host),
                    Err(Error::Validation(_))
                ),
                "expected invalid config for {key:?} {host:?}"
            );
        }

        let submission = IndexNowSubmission::try_new(
            &config,
            [
                "https://example.com/a",
                "https://example.com/a",
                "https://example.com/b?x=1",
            ],
        )
        .expect("submission");
        assert_eq!(
            submission.url_list,
            vec!["https://example.com/a", "https://example.com/b?x=1"]
        );
        let json = submission.to_json().expect("json");
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["host"], "example.com");
        assert_eq!(value["key"], "abcdef1234567890");
        assert_eq!(
            value["keyLocation"],
            "https://example.com/abcdef1234567890.txt"
        );
        assert_eq!(value["urlList"][0], "https://example.com/a");

        assert!(matches!(
            IndexNowSubmission::try_new(&config, ["https://other.com/a"]),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            IndexNowSubmission::try_new(&config, ["/relative"]),
            Err(Error::Validation(_))
        ));
        assert!(matches!(
            IndexNowSubmission::try_new(&config, Vec::<String>::new()),
            Err(Error::Validation(_))
        ));

        let get_url = IndexNowSubmission::single_get_url(&config, "https://example.com/a?x=1&y=2")
            .expect("get url");
        assert!(get_url.starts_with("https://api.indexnow.org/indexnow?"));
        assert!(get_url.contains("key=abcdef1234567890"));
        assert!(get_url.contains("url=https%3A%2F%2Fexample.com%2Fa"));
        let single = IndexNowSubmission {
            host: config.host.clone(),
            key: config.key.clone(),
            key_location: config.key_url(),
            url_list: vec!["https://example.com/a".to_owned()],
            endpoint: config.endpoint.clone(),
        };
        assert!(single.get_url().is_some());
    }

    #[test]
    fn indexnow_batches_ten_thousand_urls_and_fake_records_requests() {
        let config =
            IndexNowConfig::try_new("abcdef1234567890", "example.com").expect("valid config");
        let urls: Vec<String> = (0..10_001)
            .map(|index| format!("https://example.com/page/{index}"))
            .collect();
        let submissions = config.submissions(&urls).expect("batches");
        assert_eq!(submissions.len(), 2);
        assert_eq!(submissions[0].url_list.len(), 10_000);
        assert_eq!(submissions[1].url_list.len(), 1);
        assert!(matches!(
            config.submission(urls.clone()),
            Err(Error::Validation(_))
        ));
        let first_batch = config
            .submission(urls.iter().take(10_000))
            .expect("single batch");
        assert_eq!(first_batch.url_list.len(), 10_000);

        laravel::testing::__run(async {
            let fake = IndexNowFake::new();
            let client = IndexNowClient::new(config.clone(), fake.clone());
            let responses = client
                .submit_urls([
                    "https://example.com/a",
                    "https://example.com/b",
                    "https://example.com/c",
                ])
                .await
                .expect("submits");
            assert_eq!(responses.len(), 1);
            assert_eq!(responses[0].status, 200);

            let single = client
                .submit_single_get("https://example.com/a")
                .await
                .expect("single get");
            assert_eq!(single.status, 200);

            let bulk = fake.bulk_submissions();
            assert_eq!(bulk.len(), 1);
            assert_eq!(bulk[0].url_list.len(), 3);
            let single_gets = fake.single_gets();
            assert_eq!(single_gets.len(), 1);
            assert!(single_gets[0].contains("key=abcdef1234567890"));
            assert_eq!(fake.records().len(), 2);
            assert!(matches!(fake.records()[0], IndexNowRecord::Bulk { .. }));
            assert!(matches!(
                fake.records()[1],
                IndexNowRecord::SingleGet { .. }
            ));
            fake.clear();
            assert!(fake.records().is_empty());
        });

        laravel::testing::__run(async {
            let fake = IndexNowFake::new();
            let client = IndexNowClient::new(config, fake);
            assert!(matches!(
                client.submit_urls(["https://other.com/x"]).await,
                Err(Error::Validation(_))
            ));
            assert!(matches!(
                client.submit_single_get("https://other.com/x").await,
                Err(Error::Validation(_))
            ));
        });
    }

    #[test]
    fn laravel_indexnow_transport_uses_laravel_http_fake() {
        use laravel::Application;
        use laravel::config::Env;
        use laravel::http::Method;
        use laravel::http::client;
        use laravel_seo::LaravelIndexNowTransport;

        let config = IndexNowConfig::try_new("abcdef1234567890", "example.com").expect("config");
        let submission = config
            .submission(["https://example.com/a"])
            .expect("submission");

        let app = Application::configure()
            .replace_env(Env::default())
            .create();
        laravel::testing::__run(app.scope(async || {
            let client_ok = IndexNowClient::with_laravel_http(config.clone());

            let http = client::fake().with("api.indexnow.org/*", 200);
            let response = client_ok.submit(&submission).await.expect("200");
            assert_eq!(response.status, 200);
            http.assert_sent(|request| {
                request.method() == Method::POST
                    && request.url() == "https://api.indexnow.org/indexnow"
                    && request.data()["host"] == "example.com"
                    && request.data()["key"] == "abcdef1234567890"
                    && request.data()["urlList"][0] == "https://example.com/a"
            });
            drop(http);

            let http = client::fake().with("api.indexnow.org/*", 202);
            let response = client_ok
                .submit_single_get("https://example.com/a")
                .await
                .expect("202");
            assert_eq!(response.status, 202);
            http.assert_sent(|request| {
                request.method() == Method::GET
                    && request.url().contains("url=https%3A%2F%2Fexample.com%2Fa")
                    && request.url().contains("key=abcdef1234567890")
            });
            drop(http);

            for status in [400, 403, 422] {
                let http = client::fake().with("api.indexnow.org/*", status);
                let error = client_ok
                    .submit(&submission)
                    .await
                    .expect_err("validation error");
                assert!(
                    matches!(error, Error::Validation(_)),
                    "status {status}: {error}"
                );
                drop(http);
            }
            for status in [301, 302, 303, 307, 308] {
                let http = client::fake().with("api.indexnow.org/*", status);
                let error = client_ok
                    .submit(&submission)
                    .await
                    .expect_err("redirect error");
                assert!(
                    matches!(error, Error::Validation(_)),
                    "status {status}: {error}"
                );
                assert!(
                    error.to_string().contains("redirect"),
                    "status {status}: {error}"
                );
                drop(http);
            }
            for status in [500, 503] {
                let http = client::fake().with("api.indexnow.org/*", status);
                let error = client_ok
                    .submit(&submission)
                    .await
                    .expect_err("server error");
                assert!(matches!(error, Error::Io(_)), "status {status}: {error}");
                drop(http);
            }

            let http = client::fake().with("api.indexnow.org/*", client::failed_connection());
            let error = client_ok
                .submit(&submission)
                .await
                .expect_err("network error");
            assert!(matches!(error, Error::Io(_)));
            drop(http);
        }));

        let transport = LaravelIndexNowTransport::new().timeout(std::time::Duration::from_secs(3));
        assert_eq!(
            transport.timeout_duration(),
            std::time::Duration::from_secs(3)
        );
        assert_eq!(
            LaravelIndexNowTransport::default().timeout_duration(),
            std::time::Duration::from_secs(10)
        );
    }

    #[test]
    fn laravel_indexnow_transport_does_not_follow_redirects() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::time::Duration;

        use laravel::Application;
        use laravel::config::Env;
        use laravel_seo::{IndexNowTransport, LaravelIndexNowTransport};

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let (done_tx, done_rx) = mpsc::channel::<()>();
        let (count_tx, count_rx) = mpsc::channel::<usize>();

        let server = std::thread::spawn(move || {
            listener.set_nonblocking(true).expect("nonblocking");
            let mut connections = 0usize;
            loop {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        connections += 1;
                        stream.set_nonblocking(false).expect("blocking");
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .expect("read timeout");
                        let mut buffer = [0u8; 4096];
                        let _ = stream.read(&mut buffer);
                        let response = format!(
                            "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port}/leaked\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        );
                        let _ = stream.write_all(response.as_bytes());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if done_rx.try_recv().is_ok() {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
            let _ = count_tx.send(connections);
        });

        let app = Application::configure()
            .replace_env(Env::default())
            .create();
        laravel::testing::__run(app.scope(async || {
            let config = IndexNowConfig::try_new("abcdef1234567890", "example.com")
                .expect("config")
                .endpoint(format!("http://127.0.0.1:{port}/indexnow"));
            let submission = config
                .submission(["https://example.com/a"])
                .expect("submission");

            let transport = LaravelIndexNowTransport::new();
            let error = transport
                .submit(&submission)
                .await
                .expect_err("redirect must fail");
            assert!(
                matches!(error, Error::Validation(_)),
                "unexpected error: {error}"
            );
            assert!(error.to_string().contains("redirect"), "{error}");

            let request_url = IndexNowSubmission::single_get_url(&config, "https://example.com/a")
                .expect("single request url");
            let error = transport
                .submit_single("https://example.com/a", &request_url)
                .await
                .expect_err("redirect must fail");
            assert!(
                matches!(error, Error::Validation(_)),
                "unexpected error: {error}"
            );
            assert!(error.to_string().contains("redirect"), "{error}");
        }));

        done_tx.send(()).expect("signal server");
        let connections = count_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("server result");
        server.join().expect("server thread");
        assert_eq!(connections, 2, "redirect targets must never be requested");
    }

    #[test]
    fn seo_config_from_env_reads_indexnow_variables() {
        use laravel_seo::SeoConfig;

        let env = laravel::config::Env::from_iter([
            ("SEO_INDEXNOW_KEY", "abcdef1234567890"),
            ("SEO_INDEXNOW_HOST", "example.com"),
            (
                "SEO_INDEXNOW_KEY_LOCATION",
                "https://cdn.example.com/key.txt",
            ),
        ]);
        let config = SeoConfig::from_env(&env);
        let indexnow = config.indexnow.expect("indexnow config");
        assert_eq!(indexnow.key, "abcdef1234567890");
        assert_eq!(indexnow.host, "example.com");
        assert_eq!(
            indexnow.key_location.as_deref(),
            Some("https://cdn.example.com/key.txt")
        );

        let invalid = laravel::config::Env::from_iter([
            ("SEO_INDEXNOW_KEY", "short"),
            ("SEO_INDEXNOW_HOST", "example.com"),
        ]);
        assert!(SeoConfig::from_env(&invalid).indexnow.is_none());
    }
}
