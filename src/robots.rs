//! The `robots.txt` AI crawler and search policy engine.
//!
//! [`RobotsPolicy`] builds RFC 9309 compliant `robots.txt` output with
//! case-insensitive user-agent merging, path deduplication, `Content-Signal`
//! and `Content-Usage` directives, `Sitemap:`, `Agentmap:`, and `Host:` lines.

use std::fmt;

use indexmap::IndexMap;
use serde::{Serialize, Serializer};
use url::Url;

use crate::diagnostics::{Diagnostic, Severity};

/// Coarse purpose of a crawler user agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BotCategory {
    /// Traditional search indexing.
    Search,
    /// AI answer engines and retrieval agents that fetch pages on demand.
    AiSearch,
    /// AI model training crawlers.
    AiTraining,
    /// Social link preview bots.
    SocialPreview,
    /// A custom category.
    Custom,
}

impl BotCategory {
    /// Returns the category token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::AiSearch => "ai-search",
            Self::AiTraining => "ai-training",
            Self::SocialPreview => "social-preview",
            Self::Custom => "custom",
        }
    }
}

/// Information about a known crawler user agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BotInfo {
    /// The robot user-agent token.
    pub user_agent: String,
    /// The crawler's purpose category.
    pub category: BotCategory,
    /// The operating company, when known.
    pub operator: Option<String>,
    /// A short description of the crawler.
    pub description: Option<String>,
}

/// A registry of well-known search, AI, and social crawlers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BotRegistry {
    /// Registered bots in deterministic order.
    pub bots: Vec<BotInfo>,
}

impl BotRegistry {
    /// Creates the built-in registry of search, AI retrieval, AI training, and
    /// social preview crawlers.
    pub fn builtin() -> Self {
        let entries: &[(&str, BotCategory, &str, &str)] = &[
            (
                "Googlebot",
                BotCategory::Search,
                "Google",
                "Google Search crawler",
            ),
            (
                "Googlebot-Image",
                BotCategory::Search,
                "Google",
                "Google Images crawler",
            ),
            (
                "Bingbot",
                BotCategory::Search,
                "Microsoft",
                "Bing Search crawler",
            ),
            (
                "Applebot",
                BotCategory::Search,
                "Apple",
                "Apple search crawler",
            ),
            (
                "DuckDuckBot",
                BotCategory::Search,
                "DuckDuckGo",
                "DuckDuckGo search crawler",
            ),
            (
                "Yandex",
                BotCategory::Search,
                "Yandex",
                "Yandex search crawler",
            ),
            (
                "Baiduspider",
                BotCategory::Search,
                "Baidu",
                "Baidu search crawler",
            ),
            (
                "OAI-SearchBot",
                BotCategory::AiSearch,
                "OpenAI",
                "OpenAI search index crawler",
            ),
            (
                "ChatGPT-User",
                BotCategory::AiSearch,
                "OpenAI",
                "Fetches pages for ChatGPT user requests",
            ),
            (
                "Claude-SearchBot",
                BotCategory::AiSearch,
                "Anthropic",
                "Claude search crawler",
            ),
            (
                "Claude-User",
                BotCategory::AiSearch,
                "Anthropic",
                "Fetches pages for Claude user requests",
            ),
            (
                "PerplexityBot",
                BotCategory::AiSearch,
                "Perplexity",
                "Perplexity answer engine crawler",
            ),
            (
                "Perplexity-User",
                BotCategory::AiSearch,
                "Perplexity",
                "Fetches pages for Perplexity user requests",
            ),
            (
                "DuckAssistBot",
                BotCategory::AiSearch,
                "DuckDuckGo",
                "DuckDuckGo AI assistant crawler",
            ),
            (
                "MistralAI-User",
                BotCategory::AiSearch,
                "Mistral AI",
                "Fetches pages for Mistral AI user requests",
            ),
            (
                "GPTBot",
                BotCategory::AiTraining,
                "OpenAI",
                "OpenAI model training crawler",
            ),
            (
                "ClaudeBot",
                BotCategory::AiTraining,
                "Anthropic",
                "Anthropic model training crawler",
            ),
            (
                "Google-Extended",
                BotCategory::AiTraining,
                "Google",
                "Controls Gemini and AI training use of Googlebot content",
            ),
            (
                "Applebot-Extended",
                BotCategory::AiTraining,
                "Apple",
                "Controls Apple Intelligence training use of Applebot content",
            ),
            (
                "CCBot",
                BotCategory::AiTraining,
                "Common Crawl",
                "Common Crawl dataset crawler",
            ),
            (
                "Bytespider",
                BotCategory::AiTraining,
                "ByteDance",
                "ByteDance model crawler",
            ),
            (
                "Meta-ExternalAgent",
                BotCategory::AiTraining,
                "Meta",
                "Meta AI crawler",
            ),
            (
                "Amazonbot",
                BotCategory::AiTraining,
                "Amazon",
                "Amazon AI crawler",
            ),
            (
                "Cohere-ai",
                BotCategory::AiTraining,
                "Cohere",
                "Cohere model crawler",
            ),
            (
                "Diffbot",
                BotCategory::AiTraining,
                "Diffbot",
                "Diffbot knowledge graph crawler",
            ),
            (
                "Omgilibot",
                BotCategory::AiTraining,
                "Omgili",
                "Omgili data crawler",
            ),
            (
                "Twitterbot",
                BotCategory::SocialPreview,
                "X",
                "Link preview for X/Twitter",
            ),
            (
                "facebookexternalhit",
                BotCategory::SocialPreview,
                "Meta",
                "Link preview for Facebook",
            ),
            (
                "LinkedInBot",
                BotCategory::SocialPreview,
                "LinkedIn",
                "Link preview for LinkedIn",
            ),
            (
                "TelegramBot",
                BotCategory::SocialPreview,
                "Telegram",
                "Link preview for Telegram",
            ),
            (
                "WhatsApp",
                BotCategory::SocialPreview,
                "Meta",
                "Link preview for WhatsApp",
            ),
            (
                "Slackbot",
                BotCategory::SocialPreview,
                "Slack",
                "Link preview for Slack",
            ),
        ];

        Self {
            bots: entries
                .iter()
                .map(|(user_agent, category, operator, description)| BotInfo {
                    user_agent: (*user_agent).to_owned(),
                    category: *category,
                    operator: Some((*operator).to_owned()),
                    description: Some((*description).to_owned()),
                })
                .collect(),
        }
    }

    /// All registered bots.
    pub fn all(&self) -> &[BotInfo] {
        &self.bots
    }

    /// Finds a bot by user agent, case-insensitively.
    pub fn find(&self, user_agent: &str) -> Option<&BotInfo> {
        let target = user_agent.trim();
        self.bots
            .iter()
            .find(|bot| bot.user_agent.eq_ignore_ascii_case(target))
    }

    /// Returns all bots in the given category.
    pub fn by_category(&self, category: BotCategory) -> Vec<&BotInfo> {
        self.bots
            .iter()
            .filter(|bot| bot.category == category)
            .collect()
    }
}

/// A named robots policy preset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RobotsPreset {
    /// Allow every crawler.
    AllowAll,
    /// Allow search and AI retrieval bots, but disallow AI training crawlers.
    AllowSearchBlockTraining,
    /// Allow every crawler and explicitly allow all AI agents.
    AllowAllAiAgents,
    /// Allow traditional search, but disallow AI retrieval and training bots.
    BlockAllAi,
    /// Disallow everything.
    StrictPrivate,
    /// A policy built from scratch with no preset rules.
    Custom,
}

impl RobotsPreset {
    /// Returns the preset name.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AllowAll => "allow-all",
            Self::AllowSearchBlockTraining => "allow-search-block-training",
            Self::AllowAllAiAgents => "allow-all-ai-agents",
            Self::BlockAllAi => "block-all-ai",
            Self::StrictPrivate => "strict-private",
            Self::Custom => "custom",
        }
    }
}

/// Cloudflare-style `Content-Signal` directives.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ContentSignal {
    /// Whether search indexing is allowed.
    pub search: Option<bool>,
    /// Whether AI input/retrieval is allowed.
    pub ai_input: Option<bool>,
    /// Whether AI training is allowed.
    pub ai_train: Option<bool>,
}

impl ContentSignal {
    /// Creates an empty content signal.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `search`.
    pub fn search(mut self, allowed: bool) -> Self {
        self.search = Some(allowed);
        self
    }

    /// Sets `ai-input`.
    pub fn ai_input(mut self, allowed: bool) -> Self {
        self.ai_input = Some(allowed);
        self
    }

    /// Sets `ai-train`.
    pub fn ai_train(mut self, allowed: bool) -> Self {
        self.ai_train = Some(allowed);
        self
    }

    /// Renders the signal value, or `None` when no flag is set.
    pub fn render(&self) -> Option<String> {
        let yes_no = |value: bool| if value { "yes" } else { "no" };
        let mut parts = Vec::new();
        if let Some(value) = self.search {
            parts.push(format!("search={}", yes_no(value)));
        }
        if let Some(value) = self.ai_input {
            parts.push(format!("ai-input={}", yes_no(value)));
        }
        if let Some(value) = self.ai_train {
            parts.push(format!("ai-train={}", yes_no(value)));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(", "))
        }
    }
}

/// IETF `aipref` draft `Content-Usage` tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentUsage {
    /// `bots`.
    Bots,
    /// `train_ai`.
    TrainAi,
    /// `search`.
    Search,
    /// `ai_output`.
    AiOutput,
    /// Any other token.
    Custom(String),
}

impl ContentUsage {
    /// Returns the usage token.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Bots => "bots",
            Self::TrainAi => "train_ai",
            Self::Search => "search",
            Self::AiOutput => "ai_output",
            Self::Custom(value) => value,
        }
    }
}

impl fmt::Display for ContentUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ContentUsage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Rules for one user agent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct RobotsRule {
    /// Allowed paths.
    pub allow: Vec<String>,
    /// Disallowed paths.
    pub disallow: Vec<String>,
    /// Optional `Crawl-delay` in seconds.
    pub crawl_delay: Option<u32>,
    /// Optional `Content-Signal`.
    pub content_signal: Option<ContentSignal>,
    /// Optional `Content-Usage`.
    pub content_usage: Option<ContentUsage>,
}

impl RobotsRule {
    /// Creates an empty rule.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an allowed path.
    pub fn allow(mut self, path: impl Into<String>) -> Self {
        self.allow.push(path.into());
        self
    }

    /// Appends a disallowed path.
    pub fn disallow(mut self, path: impl Into<String>) -> Self {
        self.disallow.push(path.into());
        self
    }

    /// Sets `Crawl-delay`.
    pub fn crawl_delay(mut self, seconds: u32) -> Self {
        self.crawl_delay = Some(seconds);
        self
    }

    /// Sets `Content-Signal`.
    pub fn content_signal(mut self, signal: ContentSignal) -> Self {
        self.content_signal = Some(signal);
        self
    }

    /// Sets `Content-Usage`.
    pub fn content_usage(mut self, usage: ContentUsage) -> Self {
        self.content_usage = Some(usage);
        self
    }

    fn merge(&mut self, higher: RobotsRule) {
        self.allow.extend(higher.allow);
        self.disallow.extend(higher.disallow);
        if higher.crawl_delay.is_some() {
            self.crawl_delay = higher.crawl_delay;
        }
        if higher.content_signal.is_some() {
            self.content_signal = higher.content_signal;
        }
        if higher.content_usage.is_some() {
            self.content_usage = higher.content_usage;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct AgentGroup {
    user_agent: String,
    rule: RobotsRule,
}

/// A `robots.txt` policy with user-agent merging and deterministic rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RobotsPolicy {
    preset: RobotsPreset,
    groups: IndexMap<String, AgentGroup>,
    sitemaps: Vec<String>,
    agentmaps: Vec<String>,
    host: Option<String>,
    comments: Vec<String>,
    expect_sitemaps: bool,
    registry: BotRegistry,
}

impl Default for RobotsPolicy {
    fn default() -> Self {
        Self::from_preset(RobotsPreset::AllowSearchBlockTraining)
    }
}

impl RobotsPolicy {
    /// Builds a policy from a preset.
    pub fn from_preset(preset: RobotsPreset) -> Self {
        let registry = BotRegistry::builtin();
        let mut policy = Self {
            preset: preset.clone(),
            groups: IndexMap::new(),
            sitemaps: Vec::new(),
            agentmaps: Vec::new(),
            host: None,
            comments: Vec::new(),
            expect_sitemaps: false,
            registry,
        };

        match preset {
            RobotsPreset::AllowAll => {
                policy.merge_group("*", RobotsRule::new().allow("/"));
            }
            RobotsPreset::AllowSearchBlockTraining => {
                policy.merge_group("*", RobotsRule::new().allow("/"));
                let agents: Vec<String> = policy
                    .registry
                    .bots
                    .iter()
                    .filter(|bot| bot.category == BotCategory::AiTraining)
                    .map(|bot| bot.user_agent.clone())
                    .collect();
                for user_agent in agents {
                    policy.merge_group(&user_agent, RobotsRule::new().disallow("/"));
                }
            }
            RobotsPreset::AllowAllAiAgents => {
                policy.merge_group("*", RobotsRule::new().allow("/"));
                let agents: Vec<String> = policy
                    .registry
                    .bots
                    .iter()
                    .filter(|bot| {
                        matches!(
                            bot.category,
                            BotCategory::AiSearch | BotCategory::AiTraining
                        )
                    })
                    .map(|bot| bot.user_agent.clone())
                    .collect();
                for user_agent in agents {
                    policy.merge_group(&user_agent, RobotsRule::new().allow("/"));
                }
            }
            RobotsPreset::BlockAllAi => {
                policy.merge_group("*", RobotsRule::new().allow("/"));
                let agents: Vec<String> = policy
                    .registry
                    .bots
                    .iter()
                    .filter(|bot| {
                        matches!(
                            bot.category,
                            BotCategory::AiSearch | BotCategory::AiTraining
                        )
                    })
                    .map(|bot| bot.user_agent.clone())
                    .collect();
                for user_agent in agents {
                    policy.merge_group(&user_agent, RobotsRule::new().disallow("/"));
                }
            }
            RobotsPreset::StrictPrivate => {
                policy.merge_group("*", RobotsRule::new().disallow("/"));
            }
            RobotsPreset::Custom => {}
        }

        policy
    }

    /// The preset this policy started from.
    pub fn preset(&self) -> &RobotsPreset {
        &self.preset
    }

    /// The built-in crawler registry used by presets and advisories.
    pub fn registry(&self) -> &BotRegistry {
        &self.registry
    }

    /// Registered user agents in rendering order.
    pub fn user_agents(&self) -> Vec<&str> {
        self.groups
            .values()
            .map(|group| group.user_agent.as_str())
            .collect()
    }

    /// The merged rule for a user agent, or the `*` rule when no specific
    /// group exists.
    pub fn rule_for(&self, user_agent: &str) -> Option<&RobotsRule> {
        let key = user_agent.trim().to_ascii_lowercase();
        self.groups
            .get(&key)
            .or_else(|| self.groups.get("*"))
            .map(|group| &group.rule)
    }

    /// Whether a crawler is allowed to access the site root.
    pub fn is_bot_allowed(&self, user_agent: &str) -> bool {
        let Some(rule) = self.rule_for(user_agent) else {
            return true;
        };
        !rule.disallow.iter().any(|path| path.trim() == "/")
    }

    /// Configured `Sitemap:` URLs.
    pub fn sitemaps(&self) -> &[String] {
        &self.sitemaps
    }

    /// Configured `Agentmap:` URLs.
    pub fn agentmaps(&self) -> &[String] {
        &self.agentmaps
    }

    /// The `Content-Signal` configured for the `*` group, when present.
    pub fn content_signal(&self) -> Option<&ContentSignal> {
        self.groups
            .get("*")
            .and_then(|group| group.rule.content_signal.as_ref())
    }

    /// The configured `Host:` value.
    pub fn host_value(&self) -> Option<&str> {
        self.host.as_deref()
    }

    /// Configured comment lines.
    pub fn comments(&self) -> &[String] {
        &self.comments
    }

    fn merge_group(&mut self, user_agent: &str, rule: RobotsRule) {
        let user_agent = user_agent.trim();
        if user_agent.is_empty() {
            return;
        }
        let key = user_agent.to_ascii_lowercase();
        if let Some(group) = self.groups.get_mut(&key) {
            group.rule.merge(rule);
        } else {
            self.groups.insert(
                key,
                AgentGroup {
                    user_agent: user_agent.to_owned(),
                    rule,
                },
            );
        }
    }

    /// Adds or merges a rule for a user agent, case-insensitively.
    pub fn agent(mut self, user_agent: impl Into<String>, rule: RobotsRule) -> Self {
        self.merge_group(&user_agent.into(), rule);
        self
    }

    /// Allows a path for a user agent, creating the group if needed.
    pub fn allow(mut self, user_agent: impl Into<String>, path: impl Into<String>) -> Self {
        self.merge_group(&user_agent.into(), RobotsRule::new().allow(path));
        self
    }

    /// Disallows a path for a user agent, creating the group if needed.
    pub fn disallow(mut self, user_agent: impl Into<String>, path: impl Into<String>) -> Self {
        self.merge_group(&user_agent.into(), RobotsRule::new().disallow(path));
        self
    }

    /// Adds a `Sitemap:` URL, ignoring duplicates.
    pub fn sitemap(mut self, url: impl Into<String>) -> Self {
        self.add_sitemap(url);
        self
    }

    /// Adds a `Sitemap:` URL in place, ignoring duplicates.
    pub fn add_sitemap(&mut self, url: impl Into<String>) {
        push_unique(&mut self.sitemaps, url.into());
    }

    /// Adds an `Agentmap:` URL, ignoring duplicates.
    pub fn agentmap(mut self, url: impl Into<String>) -> Self {
        self.add_agentmap(url);
        self
    }

    /// Adds an `Agentmap:` URL in place, ignoring duplicates.
    pub fn add_agentmap(&mut self, url: impl Into<String>) {
        push_unique(&mut self.agentmaps, url.into());
    }

    /// Sets the `Host:` directive.
    pub fn host(mut self, host: impl Into<String>) -> Self {
        let host = host.into().trim().to_owned();
        self.host = if host.is_empty() { None } else { Some(host) };
        self
    }

    /// Appends a comment line.
    pub fn comment(mut self, text: impl Into<String>) -> Self {
        let text = text.into().replace(['\r', '\n'], " ");
        let text = text.trim();
        if !text.is_empty() {
            self.comments.push(text.to_owned());
        }
        self
    }

    /// Marks whether sitemaps are expected, enabling the missing-sitemap advisory.
    pub fn expect_sitemaps(mut self, expected: bool) -> Self {
        self.expect_sitemaps = expected;
        self
    }

    /// Renders RFC 9309 `robots.txt` deterministically.
    pub fn render(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        for comment in &self.comments {
            lines.push(format!("# {comment}"));
        }
        if let Some(host) = &self.host {
            lines.push(format!("Host: {host}"));
        }
        for sitemap in &self.sitemaps {
            lines.push(format!("Sitemap: {sitemap}"));
        }
        for agentmap in &self.agentmaps {
            lines.push(format!("Agentmap: {agentmap}"));
        }

        let mut groups: Vec<String> = Vec::new();
        for group in self.groups.values() {
            let mut group_lines = vec![format!("User-agent: {}", group.user_agent)];
            for path in normalized_unique(&group.rule.allow) {
                group_lines.push(format!("Allow: {path}"));
            }
            for path in normalized_unique(&group.rule.disallow) {
                group_lines.push(format!("Disallow: {path}"));
            }
            if let Some(delay) = group.rule.crawl_delay {
                group_lines.push(format!("Crawl-delay: {delay}"));
            }
            if let Some(signal) = group
                .rule
                .content_signal
                .as_ref()
                .and_then(ContentSignal::render)
            {
                group_lines.push(format!("Content-Signal: {signal}"));
            }
            if let Some(usage) = &group.rule.content_usage {
                group_lines.push(format!("Content-Usage: {usage}"));
            }
            groups.push(group_lines.join("\n"));
        }

        let mut output = lines.join("\n");
        if !groups.is_empty() {
            if !output.is_empty() {
                output.push_str("\n\n");
            }
            output.push_str(&groups.join("\n\n"));
        }
        if !output.is_empty() {
            output.push('\n');
        }
        output
    }

    /// Policy advisories: conflicting Allow/Disallow rules, AI crawlers allowed
    /// alongside CDN/edge AI blockers, invalid sitemap URLs, and missing
    /// `Sitemap:` lines when sitemaps are expected.
    pub fn advisories(&self) -> Vec<Diagnostic> {
        let mut advisories = Vec::new();

        for group in self.groups.values() {
            let allow = normalized_unique(&group.rule.allow);
            let disallow = normalized_unique(&group.rule.disallow);
            let conflicts: Vec<String> = allow
                .iter()
                .filter(|path| disallow.contains(path))
                .cloned()
                .collect();
            if !conflicts.is_empty() {
                advisories.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "robots_conflicting_rules",
                        format!(
                            "User-agent `{}` both allows and disallows: {}.",
                            group.user_agent,
                            conflicts.join(", ")
                        ),
                    )
                    .field("robots"),
                );
            }
        }

        let allowed_ai: Vec<&str> = self
            .registry
            .bots
            .iter()
            .filter(|bot| {
                matches!(
                    bot.category,
                    BotCategory::AiSearch | BotCategory::AiTraining
                ) && self.is_bot_allowed(&bot.user_agent)
            })
            .map(|bot| bot.user_agent.as_str())
            .collect();
        if !allowed_ai.is_empty() {
            advisories.push(
                Diagnostic::new(
                    Severity::Warning,
                    "robots_ai_allowed_cdn_override",
                    format!(
                        "AI crawlers are allowed by robots.txt ({}); CDN or edge AI-blocker settings such as Cloudflare's \"AI Scrapers & Crawlers\" may override robots.txt silently.",
                        allowed_ai.join(", ")
                    ),
                )
                .field("robots"),
            );
        }

        for sitemap in &self.sitemaps {
            if !is_http_url(sitemap) {
                advisories.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "robots_invalid_sitemap_url",
                        format!("Sitemap URL `{sitemap}` is not an absolute http(s) URL."),
                    )
                    .field("sitemap"),
                );
            }
        }

        if self.expect_sitemaps && self.sitemaps.is_empty() {
            advisories.push(
                Diagnostic::new(
                    Severity::Warning,
                    "robots_missing_sitemap",
                    "Sitemaps are configured for the site, but robots.txt has no Sitemap: line.",
                )
                .field("sitemap"),
            );
        }

        advisories
    }
}

fn push_unique(list: &mut Vec<String>, value: String) {
    let value = value.trim().to_owned();
    if !value.is_empty() && !list.contains(&value) {
        list.push(value);
    }
}

fn normalized_unique(paths: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in paths {
        let path = path.trim();
        if path.is_empty() {
            continue;
        }
        let normalized = if path == "*" || path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        if !out.contains(&normalized) {
            out.push(normalized);
        }
    }
    out
}

fn is_http_url(value: &str) -> bool {
    Url::parse(value.trim())
        .is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
}
