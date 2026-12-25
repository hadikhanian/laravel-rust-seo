//! Typed W3C WebMCP registry, manifest, and declarative form attributes.
//!
//! Enabled by the `webmcp` feature.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::render::escape_html;
use crate::schema::escape_json_ld;

/// Path served for the WebMCP manifest.
pub const WEBMCP_PATH: &str = "/.well-known/webmcp.json";

/// Behavioral hints for a WebMCP tool.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolAnnotations {
    /// The tool only reads data.
    pub read_only: bool,
    /// The tool may perform destructive updates.
    pub destructive: bool,
    /// Repeated calls produce the same result.
    pub idempotent: bool,
    /// The tool interacts with external systems.
    pub open_world: bool,
}

impl ToolAnnotations {
    /// Creates annotations with every flag false.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `readOnlyHint`.
    pub fn read_only(mut self, value: bool) -> Self {
        self.read_only = value;
        self
    }

    /// Sets `destructiveHint`.
    pub fn destructive(mut self, value: bool) -> Self {
        self.destructive = value;
        self
    }

    /// Sets `idempotentHint`.
    pub fn idempotent(mut self, value: bool) -> Self {
        self.idempotent = value;
        self
    }

    /// Sets `openWorldHint`.
    pub fn open_world(mut self, value: bool) -> Self {
        self.open_world = value;
        self
    }
}

/// A WebMCP tool declaration.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebMcpTool {
    /// Stable tool name.
    pub name: String,
    /// Tool description shown to agents.
    pub description: String,
    /// JSON Schema object describing input arguments.
    pub input_schema: Value,
    /// Behavioral annotations.
    pub annotations: ToolAnnotations,
    /// Optional endpoint that executes the tool.
    pub endpoint: Option<String>,
    /// Optional HTTP method for the endpoint.
    pub method: Option<String>,
    /// Whether the tool requires authentication.
    pub auth_required: bool,
}

impl WebMcpTool {
    /// Creates and validates a tool.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for an invalid name, description, or JSON Schema.
    pub fn try_new(
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
    ) -> Result<Self> {
        let tool = Self {
            name: name.into(),
            description: description.into(),
            input_schema,
            annotations: ToolAnnotations::new(),
            endpoint: None,
            method: None,
            auth_required: false,
        };
        tool.validate()?;
        Ok(tool)
    }

    /// Sets the tool annotations.
    pub fn annotations(mut self, annotations: ToolAnnotations) -> Self {
        self.annotations = annotations;
        self
    }

    /// Sets the endpoint.
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    /// Sets the HTTP method.
    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }

    /// Sets whether authentication is required.
    pub fn auth_required(mut self, required: bool) -> Self {
        self.auth_required = required;
        self
    }

    /// Validates the tool name, description, endpoint, method, and JSON Schema
    /// object.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] with the failing field and reason.
    pub fn validate(&self) -> Result<()> {
        let name = self.name.trim();
        if name.is_empty() || name.len() > 128 {
            return Err(Error::Validation(
                "WebMCP tool name must be 1-128 characters".to_owned(),
            ));
        }
        if !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
        {
            return Err(Error::Validation(format!(
                "WebMCP tool name `{name}` may only contain letters, digits, `_`, `-`, and `.`"
            )));
        }
        if self.description.trim().is_empty() {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` description is required"
            )));
        }
        let Some(schema) = self.input_schema.as_object() else {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` inputSchema must be a JSON object"
            )));
        };
        if schema.get("type").and_then(Value::as_str) != Some("object") {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` inputSchema must have type \"object\""
            )));
        }
        if let Some(properties) = schema.get("properties")
            && !properties.is_object()
        {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` inputSchema.properties must be an object"
            )));
        }
        if let Some(required) = schema.get("required") {
            let Some(items) = required.as_array() else {
                return Err(Error::Validation(format!(
                    "WebMCP tool `{name}` inputSchema.required must be an array"
                )));
            };
            if items.iter().any(|item| !item.is_string()) {
                return Err(Error::Validation(format!(
                    "WebMCP tool `{name}` inputSchema.required must contain strings"
                )));
            }
        }
        if self
            .endpoint
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` endpoint cannot be empty when present"
            )));
        }
        if self
            .method
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(Error::Validation(format!(
                "WebMCP tool `{name}` method cannot be empty when present"
            )));
        }
        Ok(())
    }

    /// Attributes for a declarative HTML `<form>` element.
    pub fn declarative_form_attrs(&self) -> BTreeMap<String, String> {
        let mut attrs = BTreeMap::new();
        attrs.insert("toolname".to_owned(), self.name.trim().to_owned());
        attrs.insert(
            "tooldescription".to_owned(),
            self.description.trim().to_owned(),
        );
        let autosubmit = if self.annotations.destructive || self.auth_required {
            "false"
        } else {
            "true"
        };
        attrs.insert("toolautosubmit".to_owned(), autosubmit.to_owned());
        attrs
    }

    #[cfg(feature = "ard")]
    fn ard_slug(&self) -> String {
        let mut slug: String = self
            .name
            .trim()
            .chars()
            .map(|ch| {
                if ch.is_ascii_alphanumeric() {
                    ch.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        while slug.contains("--") {
            slug = slug.replace("--", "-");
        }
        let trimmed = slug.trim_matches('-').to_owned();
        if trimmed.is_empty() {
            "tool".to_owned()
        } else {
            trimmed
        }
    }
}

/// The WebMCP manifest document served at `/.well-known/webmcp.json`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WebMcpManifest {
    /// Registered tools.
    pub tools: Vec<WebMcpTool>,
}

/// A deduplicated registry of WebMCP tools.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebMcpRegistry {
    /// Registered tools in insertion order.
    pub tools: Vec<WebMcpTool>,
}

impl WebMcpRegistry {
    /// Creates an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Validates and registers a tool, replacing any existing tool with the
    /// same name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when the tool is invalid.
    pub fn register(&mut self, tool: WebMcpTool) -> Result<()> {
        tool.validate()?;
        let name = tool.name.trim().to_owned();
        if let Some(existing) = self.tools.iter_mut().find(|item| item.name == name) {
            *existing = tool;
        } else {
            self.tools.push(tool);
        }
        Ok(())
    }

    /// Validates and registers a tool, returning `self`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when the tool is invalid.
    pub fn try_tool(mut self, tool: WebMcpTool) -> Result<Self> {
        self.register(tool)?;
        Ok(self)
    }

    /// The registered tools.
    pub fn tools(&self) -> &[WebMcpTool] {
        &self.tools
    }

    /// Builds the manifest value.
    pub fn manifest(&self) -> WebMcpManifest {
        WebMcpManifest {
            tools: self.tools.clone(),
        }
    }

    /// Validates every registered tool.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for the first invalid tool.
    pub fn validate(&self) -> Result<()> {
        for tool in &self.tools {
            tool.validate()?;
        }
        Ok(())
    }

    /// Serializes the manifest to compact JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(&self.manifest())?)
    }

    /// Serializes the manifest to pretty JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_pretty_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(&self.manifest())?)
    }

    /// Builds an HTTP JSON response for `webmcp.json`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on serialization failure.
    pub fn to_http_response(&self) -> Result<laravel::http::Response> {
        let body = self.to_json()?;
        Ok(laravel::http::Response::new(body)
            .with_header("content-type", "application/json; charset=utf-8"))
    }

    /// Renders a safe `<script>` tag that registers every tool in the browser.
    ///
    /// The snippet prefers `document.modelContext?.registerTool(...)` and
    /// falls back to `navigator.modelContext?.registerTool(...)`. JSON is
    /// serialized with `</` escaped as `<\/`, preventing `</script>` breakout.
    pub fn render_register_script(&self) -> String {
        self.render_register_script_with_nonce("")
    }

    /// Renders a safe `<script>` tag with an optional CSP nonce.
    ///
    /// When `nonce.trim()` is non-empty, emits
    /// `<script nonce="{escaped_nonce}">...</script>`. An empty or
    /// whitespace-only nonce emits `<script>...</script>`, matching
    /// [`render_register_script`](Self::render_register_script). The nonce is
    /// escaped with [`escape_html`], so `"><script>` cannot break out of the
    /// attribute.
    pub fn render_register_script_with_nonce(&self, nonce: &str) -> String {
        let body = self.register_script_body();
        let nonce = nonce.trim();
        if nonce.is_empty() {
            format!("<script>{body}</script>")
        } else {
            format!("<script nonce=\"{}\">{body}</script>", escape_html(nonce))
        }
    }

    fn register_script_body(&self) -> String {
        let json = serde_json::to_string(&self.tools)
            .map(|json| escape_json_ld(&json))
            .unwrap_or_else(|_| "[]".to_owned());
        format!(
            "(function () {{\n  const tools = {json};\n  const register = (tool) => {{\n    if (document.modelContext?.registerTool) {{\n      return document.modelContext.registerTool(tool);\n    }}\n    if (navigator.modelContext?.registerTool) {{\n      return navigator.modelContext.registerTool(tool);\n    }}\n  }};\n  for (const tool of tools) {{\n    register(tool);\n  }}\n}})();"
        )
    }

    /// Auto-registers every tool as an ARD entry when the `ard` feature is
    /// enabled.
    #[cfg(feature = "ard")]
    pub fn register_in_ard(&self, catalog: &mut crate::ard::ArdCatalog) {
        let domain = catalog.host_domain();
        for tool in &self.tools {
            let slug = tool.ard_slug();
            let identifier = format!("urn:air:{domain}:webmcp:{slug}");
            let endpoint = tool
                .endpoint
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| {
                    if value.starts_with("http://") || value.starts_with("https://") {
                        value.to_owned()
                    } else if value.starts_with('/') {
                        format!("https://{domain}{value}")
                    } else {
                        format!("https://{domain}/{value}")
                    }
                })
                .unwrap_or_else(|| format!("https://{domain}{WEBMCP_PATH}"));
            let Ok(entry) = crate::ard::ArdEntry::try_new(
                identifier,
                tool.name.trim(),
                "webmcp-tool",
                endpoint,
            ) else {
                continue;
            };
            let mut capabilities = vec!["webmcp".to_owned(), "tool".to_owned()];
            if tool.annotations.read_only {
                capabilities.push("read-only".to_owned());
            }
            if tool.annotations.destructive {
                capabilities.push("destructive".to_owned());
            }
            if tool.annotations.idempotent {
                capabilities.push("idempotent".to_owned());
            }
            catalog.add(
                entry
                    .description(tool.description.trim())
                    .capabilities(capabilities)
                    .representative_queries([
                        format!("Call the {} tool", tool.name.trim()),
                        format!("Use {} for {}", tool.name.trim(), tool.description.trim()),
                    ]),
            );
        }
    }
}
