//! SEO diagnostics: audit a finalized document for common mistakes.

use serde::Serialize;

use crate::document::SeoDocument;
use crate::meta::RobotsDirective;

/// How serious a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Informational note.
    Info,
    /// Something worth fixing.
    Warning,
    /// A critical SEO problem.
    Error,
}

/// One audit finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Finding severity.
    pub severity: Severity,
    /// Stable machine-readable code.
    pub code: &'static str,
    /// Human-readable explanation.
    pub message: String,
    /// The affected SEO field, when applicable.
    pub field: Option<&'static str>,
}

impl Diagnostic {
    /// Creates a diagnostic.
    pub fn new(severity: Severity, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity,
            code,
            message: message.into(),
            field: None,
        }
    }

    /// Attaches an affected field.
    pub fn field(mut self, field: &'static str) -> Self {
        self.field = Some(field);
        self
    }
}

/// The result of auditing a [`SeoDocument`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SeoAudit {
    /// Findings in deterministic check order.
    pub diagnostics: Vec<Diagnostic>,
}

impl SeoAudit {
    /// Creates an empty audit.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a finding.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Whether there are no findings.
    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }

    /// Number of findings.
    pub fn len(&self) -> usize {
        self.diagnostics.len()
    }

    /// All findings.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Finds the first diagnostic with `code`.
    pub fn find(&self, code: &str) -> Option<&Diagnostic> {
        self.diagnostics.iter().find(|item| item.code == code)
    }

    /// Whether any finding has [`Severity::Error`].
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|item| item.severity == Severity::Error)
    }

    /// Findings with [`Severity::Error`].
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|item| item.severity == Severity::Error)
    }

    /// Findings with [`Severity::Warning`].
    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|item| item.severity == Severity::Warning)
    }

    /// Findings with [`Severity::Info`].
    pub fn infos(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|item| item.severity == Severity::Info)
    }
}

/// Audits a finalized document.
pub(crate) fn audit_document(document: &SeoDocument) -> SeoAudit {
    let mut audit = SeoAudit::new();

    match document.title.as_deref().map(str::trim) {
        None | Some("") => {
            audit.push(
                Diagnostic::new(Severity::Error, "missing_title", "The page has no title.")
                    .field("title"),
            );
        }
        Some(title) => {
            let length = title.chars().count();
            if length > 60 {
                audit.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "title_too_long",
                        format!(
                            "The title is {length} characters; search results usually show about 60."
                        ),
                    )
                    .field("title"),
                );
            }
        }
    }

    match document.description.as_deref().map(str::trim) {
        None | Some("") => {
            audit.push(
                Diagnostic::new(
                    Severity::Warning,
                    "missing_description",
                    "The page has no meta description.",
                )
                .field("description"),
            );
        }
        Some(description) => {
            let length = description.chars().count();
            if length > 160 {
                audit.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "description_too_long",
                        format!(
                            "The description is {length} characters; search results usually show about 160."
                        ),
                    )
                    .field("description"),
                );
            }
        }
    }

    if document
        .canonical
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        audit.push(
            Diagnostic::new(
                Severity::Warning,
                "missing_canonical",
                "The page has no canonical URL.",
            )
            .field("canonical"),
        );
    }

    if document.open_graph.images.is_empty() {
        audit.push(
            Diagnostic::new(
                Severity::Warning,
                "missing_og_image",
                "The page has no Open Graph image.",
            )
            .field("open_graph.images"),
        );
    }

    for image in &document.open_graph.images {
        if image.alt.as_deref().map(str::trim).unwrap_or("").is_empty() {
            audit.push(
                Diagnostic::new(
                    Severity::Warning,
                    "og_image_missing_alt",
                    format!("The Open Graph image `{}` has no alt text.", image.url),
                )
                .field("open_graph.images.alt"),
            );
        }

        if document
            .base_url
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
            && !is_absolute_url(&image.url)
        {
            audit.push(
                Diagnostic::new(
                    Severity::Warning,
                    "relative_og_image_without_base_url",
                    format!(
                        "The Open Graph image `{}` is relative and no base_url is configured.",
                        image.url
                    ),
                )
                .field("open_graph.images.url"),
            );
        }
    }

    let noindex = document.robots.iter().any(RobotsDirective::is_noindex);
    if noindex
        && document
            .canonical
            .as_deref()
            .map(str::trim)
            .is_some_and(|url| !url.is_empty())
    {
        audit.push(
            Diagnostic::new(
                Severity::Warning,
                "noindex_canonical_conflict",
                "The page is noindex but also declares a canonical URL; search engines ignore canonical from noindex pages.",
            )
            .field("canonical"),
        );
    }

    let mut schema_types: Vec<String> = Vec::new();
    if let Some(value) = document
        .schema
        .to_json_value(crate::schema::JsonLdMode::UnifiedGraph)
    {
        collect_schema_types(&value, &mut schema_types);
    } else {
        for node in &document.schema.finalized().nodes {
            for type_name in node.types() {
                if !schema_types.contains(type_name) {
                    schema_types.push(type_name.clone());
                }
            }
        }
    }

    let deprecated = [
        (
            "ClaimReview",
            "google_deprecated_claim_review",
            "Google no longer shows ClaimReview rich results in most SERPs; the schema remains valuable for AEO and LLM fact-check parsing.",
        ),
        (
            "SpecialAnnouncement",
            "google_deprecated_special_announcement",
            "Google retired SpecialAnnouncement rich results in SERPs; the schema remains useful for AEO and LLM announcement parsing.",
        ),
        (
            "FAQPage",
            "google_deprecated_faq_page",
            "Google restricts FAQPage rich results to government and health sites; the schema remains valuable for AEO and LLM answer extraction.",
        ),
        (
            "Course",
            "google_deprecated_course",
            "Google deprecated Course rich results in most SERPs; the schema remains valid for AEO and LLM entity parsing.",
        ),
        (
            "SearchAction",
            "google_deprecated_search_action",
            "Google retired the Sitelinks SearchBox rich result; SearchAction remains valid for AEO and LLM site-search discovery.",
        ),
    ];
    for (type_name, code, message) in deprecated {
        if schema_types.iter().any(|item| item == type_name) && audit.find(code).is_none() {
            audit.push(Diagnostic::new(Severity::Info, code, message).field("schema"));
        }
    }

    audit
}

fn collect_schema_types(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(kind) = map.get("@type") {
                match kind {
                    serde_json::Value::String(type_name) => {
                        if !out.contains(type_name) {
                            out.push(type_name.clone());
                        }
                    }
                    serde_json::Value::Array(items) => {
                        for item in items {
                            if let serde_json::Value::String(type_name) = item
                                && !out.contains(type_name)
                            {
                                out.push(type_name.clone());
                            }
                        }
                    }
                    _ => {}
                }
            }
            for child in map.values() {
                collect_schema_types(child, out);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_schema_types(item, out);
            }
        }
        _ => {}
    }
}

fn is_absolute_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}
