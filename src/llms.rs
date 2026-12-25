//! `llms.txt` / `llms-full.txt` generation and `Accept: text/markdown`
//! content negotiation helpers.
//!
//! Enabled by the `llms` feature.

use laravel::container::Inject;
use laravel::http::{Next, Request, Response};
use serde::Serialize;

use crate::config::SeoConfig;
use crate::provider::SeoRegistry;
use crate::robots::ContentSignal;

/// Path served for `llms.txt`.
pub const LLMS_TXT_PATH: &str = "/llms.txt";
/// Path served for `llms-full.txt`.
pub const LLMS_FULL_TXT_PATH: &str = "/llms-full.txt";

/// One link inside an [`LlmsSection`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmsLink {
    /// Link title.
    pub title: String,
    /// Target URL.
    pub url: String,
    /// Optional description.
    pub description: Option<String>,
}

impl LlmsLink {
    /// Creates a link.
    pub fn new(title: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            url: url.into(),
            description: None,
        }
    }

    /// Sets the description.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A titled section of [`LlmsLink`] entries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LlmsSection {
    /// Section title.
    pub title: String,
    /// Section links.
    pub entries: Vec<LlmsLink>,
}

impl LlmsSection {
    /// Creates an empty section.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            entries: Vec::new(),
        }
    }

    /// Appends a link.
    pub fn link(mut self, link: LlmsLink) -> Self {
        self.entries.push(link);
        self
    }

    /// Appends a link from title, URL, and optional description.
    pub fn entry(
        mut self,
        title: impl Into<String>,
        url: impl Into<String>,
        description: Option<&str>,
    ) -> Self {
        let mut link = LlmsLink::new(title, url);
        if let Some(description) = description {
            link = link.description(description);
        }
        self.entries.push(link);
        self
    }

    /// Replaces the entries.
    pub fn entries(mut self, entries: impl IntoIterator<Item = LlmsLink>) -> Self {
        self.entries = entries.into_iter().collect();
        self
    }
}

/// An `llms.txt` document following llmstxt.org.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LlmsTxt {
    /// H1 title.
    pub title: String,
    /// Blockquote summary.
    pub summary: Option<String>,
    /// Optional details paragraphs.
    pub details: Option<String>,
    /// H2 sections.
    pub sections: Vec<LlmsSection>,
}

impl LlmsTxt {
    /// Creates a document with a title.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            summary: None,
            details: None,
            sections: Vec::new(),
        }
    }

    /// Sets the summary.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// Sets the details.
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// Appends a section.
    pub fn section(mut self, section: LlmsSection) -> Self {
        self.sections.push(section);
        self
    }

    /// Replaces the sections.
    pub fn sections(mut self, sections: impl IntoIterator<Item = LlmsSection>) -> Self {
        self.sections = sections.into_iter().collect();
        self
    }

    /// Whether the document has no sections.
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// Renders the compact `llms.txt` document.
    pub fn render_llms_txt(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        let title = trimmed_or(&self.title, "LLMs");
        lines.push(format!("# {title}"));
        if let Some(summary) = self
            .summary
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            lines.push(String::new());
            lines.push(format!("> {summary}"));
        }
        if let Some(details) = self
            .details
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            lines.push(String::new());
            lines.push(details.to_owned());
        }
        for section in &self.sections {
            let heading = section.title.trim();
            if heading.is_empty() || section.entries.is_empty() {
                continue;
            }
            lines.push(String::new());
            lines.push(format!("## {heading}"));
            lines.push(String::new());
            for link in &section.entries {
                let title = link.title.trim();
                let url = link.url.trim();
                if title.is_empty() || url.is_empty() {
                    continue;
                }
                let mut line = format!("- [{title}]({url})");
                if let Some(description) = link
                    .description
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                {
                    line.push_str(&format!(": {description}"));
                }
                lines.push(line);
            }
        }
        let mut output = lines.join("\n");
        output.push('\n');
        output
    }

    /// Renders the expanded `llms-full.txt` document.
    pub fn render_llms_full_txt(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        let title = trimmed_or(&self.title, "LLMs");
        lines.push(format!("# {title}"));
        if let Some(summary) = self
            .summary
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            lines.push(String::new());
            lines.push(format!("> {summary}"));
        }
        if let Some(details) = self
            .details
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            lines.push(String::new());
            lines.push(details.to_owned());
        }
        for section in &self.sections {
            let heading = section.title.trim();
            if heading.is_empty() {
                continue;
            }
            lines.push(String::new());
            lines.push(format!("# {heading}"));
            for link in &section.entries {
                let title = link.title.trim();
                let url = link.url.trim();
                if title.is_empty() || url.is_empty() {
                    continue;
                }
                lines.push(String::new());
                lines.push(format!("## {title}"));
                lines.push(String::new());
                lines.push(format!("URL: {url}"));
                if let Some(description) = link
                    .description
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                {
                    lines.push(String::new());
                    lines.push(description.to_owned());
                }
            }
        }
        let mut output = lines.join("\n");
        output.push('\n');
        output
    }

    /// Builds a `text/plain` HTTP response for `llms.txt`.
    pub fn llms_txt_response(&self) -> laravel::http::Response {
        laravel::http::Response::new(self.render_llms_txt())
            .with_header("content-type", "text/plain; charset=utf-8")
    }

    /// Builds a `text/plain` HTTP response for `llms-full.txt`.
    pub fn llms_full_txt_response(&self) -> laravel::http::Response {
        laravel::http::Response::new(self.render_llms_full_txt())
            .with_header("content-type", "text/plain; charset=utf-8")
    }
}

fn trimmed_or<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}

/// A Markdown response for `Accept: text/markdown` negotiation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownResponse {
    /// Markdown body.
    pub body: String,
    /// Estimated token count.
    pub tokens: usize,
    /// Optional `Content-Signal` header value.
    pub content_signal: Option<String>,
}

impl MarkdownResponse {
    /// Creates a Markdown response and estimates its token count.
    pub fn new(body: impl Into<String>) -> Self {
        let body = body.into();
        let tokens = estimate_tokens(&body);
        Self {
            body,
            tokens,
            content_signal: None,
        }
    }

    /// Whether an `Accept` header accepts `text/markdown`.
    pub fn accepts_markdown(accept: &str) -> bool {
        accept.split(',').any(|part| {
            let mut segments = part.split(';');
            let media = segments.next().unwrap_or("").trim();
            if !media.eq_ignore_ascii_case("text/markdown") {
                return false;
            }
            segments.all(|parameter| {
                let parameter = parameter.trim();
                match parameter
                    .strip_prefix("q=")
                    .or_else(|| parameter.strip_prefix("Q="))
                {
                    Some(quality) => quality
                        .trim()
                        .parse::<f32>()
                        .map(|value| value > 0.0)
                        .unwrap_or(true),
                    None => true,
                }
            })
        })
    }

    /// Returns a Markdown response when the `Accept` header accepts
    /// `text/markdown`.
    pub fn from_accept_header(body: impl Into<String>, accept: Option<&str>) -> Option<Self> {
        let accept = accept?;
        if Self::accepts_markdown(accept) {
            Some(Self::new(body))
        } else {
            None
        }
    }

    /// The estimated token count (`ceil(chars / 4)`).
    pub fn token_count(&self) -> usize {
        self.tokens
    }

    /// Sets the `Content-Signal` header value.
    pub fn with_content_signal(mut self, signal: impl Into<String>) -> Self {
        self.content_signal = Some(signal.into());
        self
    }

    /// Sets the `Content-Signal` header from a [`ContentSignal`].
    pub fn with_signal(mut self, signal: &ContentSignal) -> Self {
        self.content_signal = signal.render();
        self
    }

    /// Builds the HTTP response with `Content-Type`, `Vary: Accept`,
    /// `x-markdown-tokens`, and optional `Content-Signal`.
    pub fn into_response(self) -> laravel::http::Response {
        let mut response = laravel::http::Response::new(self.body)
            .with_header("content-type", "text/markdown; charset=utf-8")
            .with_header("vary", "Accept")
            .with_header("x-markdown-tokens", self.tokens.to_string());
        if let Some(signal) = self.content_signal {
            response = response.with_header("content-signal", signal);
        }
        response
    }
}

fn estimate_tokens(body: &str) -> usize {
    let chars = body.chars().count();
    chars.div_ceil(4)
}

/// Resolves a request path to Markdown for
/// [`markdown_for_agents`] content negotiation.
pub trait MarkdownPageResolver: Send + Sync {
    /// Returns the Markdown document for `path`, or `None` to fall back to
    /// `llms-full.txt` or the normal handler.
    fn markdown_for_path(&self, path: &str) -> Option<String>;
}

impl<F> MarkdownPageResolver for F
where
    F: for<'a> Fn(&'a str) -> Option<String> + Send + Sync,
{
    fn markdown_for_path(&self, path: &str) -> Option<String> {
        self(path)
    }
}

/// Middleware that negotiates `Accept: text/markdown` for AI agents.
///
/// When the request accepts Markdown, a registered
/// [`MarkdownPageResolver`] may return the
/// page's Markdown. Otherwise, when LLM content is configured, the response
/// falls back to `llms-full.txt`. If neither applies, the request passes
/// through to the next handler. Markdown responses carry
/// `Content-Type: text/markdown; charset=utf-8`, `Vary: Accept`,
/// `x-markdown-tokens`, and an optional `Content-Signal` header from the
/// robots policy. Normal responses receive `Vary: Accept`.
#[laravel::http::middleware]
pub async fn markdown_for_agents(
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.path().to_owned();
    let accept = request.header("accept").map(str::to_owned);

    if accept
        .as_deref()
        .is_some_and(MarkdownResponse::accepts_markdown)
    {
        let effective = registry.effective_config(&config);
        let body = registry.markdown_for_path(&path).or_else(|| {
            if registry.has_llms_content(&effective) {
                Some(registry.llms_full_txt_string(&effective))
            } else {
                None
            }
        });
        if let Some(body) = body {
            let mut response = MarkdownResponse::new(body);
            if let Some(signal) = effective.robots.content_signal() {
                response = response.with_signal(signal);
            }
            return response.into_response();
        }
    }

    with_vary_accept(next.run(request).await)
}

fn with_vary_accept(response: Response) -> Response {
    let existing = response
        .headers()
        .get("vary")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    match existing {
        Some(value)
            if value
                .split(',')
                .any(|part| part.trim().eq_ignore_ascii_case("accept")) =>
        {
            response
        }
        Some(value) if !value.trim().is_empty() => {
            response.with_header("vary", format!("{value}, Accept"))
        }
        _ => response.with_header("vary", "Accept"),
    }
}
