//! Agent Skills Discovery v0.2.0 (`SKILL.md` documents and `index.json`).
//!
//! Enabled by the `agent-skills` feature.

use std::fmt;
use std::str::FromStr;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

/// The JSON schema identifier for Agent Skills Discovery v0.2.0.
pub const AGENT_SKILLS_SCHEMA: &str = "https://schemas.agentskills.io/discovery/0.2.0/schema.json";
/// Index path served for the skill catalog.
pub const AGENT_SKILLS_INDEX_PATH: &str = "/.well-known/agent-skills/index.json";

/// A validated skill slug: 1-64 lowercase ASCII letters, digits, or hyphens,
/// with no leading, trailing, or consecutive hyphens.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct SkillSlug(String);

impl SkillSlug {
    /// Validates and creates a skill slug.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when the name violates the slug rules.
    pub fn parse(name: impl AsRef<str>) -> Result<Self> {
        let name = name.as_ref();
        if name.is_empty() || name.len() > 64 {
            return Err(Error::Validation(
                "skill slug must be 1-64 characters".to_owned(),
            ));
        }
        if !name
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        {
            return Err(Error::Validation(format!(
                "skill slug `{name}` may only contain lowercase letters, digits, and hyphens"
            )));
        }
        if name.starts_with('-') || name.ends_with('-') {
            return Err(Error::Validation(format!(
                "skill slug `{name}` cannot start or end with a hyphen"
            )));
        }
        if name.contains("--") {
            return Err(Error::Validation(format!(
                "skill slug `{name}` cannot contain consecutive hyphens"
            )));
        }
        Ok(Self(name.to_owned()))
    }

    /// The slug as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SkillSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SkillSlug {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::parse(value)
    }
}

/// How the skill document is published.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkillType {
    /// A Markdown `SKILL.md` document.
    SkillMd,
    /// A downloadable archive.
    Archive,
}

impl SkillType {
    /// The index value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SkillMd => "skill-md",
            Self::Archive => "archive",
        }
    }
}

/// An index entry for one published skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillIndexEntry {
    /// Validated slug.
    pub name: SkillSlug,
    /// Human-readable title.
    pub title: String,
    /// Short description.
    pub description: String,
    /// Optional license identifier.
    pub license: Option<String>,
    /// Publication type.
    #[serde(rename = "type")]
    pub skill_type: SkillType,
    /// Published URL (relative or absolute).
    pub url: String,
    /// `sha256:<hex>` digest of the rendered `SKILL.md` bytes.
    pub digest: String,
}

/// A skill definition with its Markdown instructions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSkill {
    /// Validated slug.
    pub name: SkillSlug,
    /// Human-readable title.
    pub title: String,
    /// Short description.
    pub description: String,
    /// Optional license identifier.
    pub license: Option<String>,
    /// Publication type.
    #[serde(rename = "type")]
    pub skill_type: SkillType,
    /// Published URL; defaults to the well-known path when empty.
    pub url: String,
    /// Markdown instruction body.
    pub body: String,
}

impl AgentSkill {
    /// Creates a skill, validating its slug and required text fields.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for an invalid slug or missing title/description.
    pub fn new(
        name: impl AsRef<str>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Result<Self> {
        let name = SkillSlug::parse(name)?;
        let skill = Self {
            name,
            title: title.into(),
            description: description.into(),
            license: None,
            skill_type: SkillType::SkillMd,
            url: String::new(),
            body: String::new(),
        };
        skill.validate()?;
        Ok(skill)
    }

    /// Creates a skill from an already validated slug.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] for a missing title/description.
    pub fn with_slug(
        name: SkillSlug,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Result<Self> {
        let skill = Self {
            name,
            title: title.into(),
            description: description.into(),
            license: None,
            skill_type: SkillType::SkillMd,
            url: String::new(),
            body: String::new(),
        };
        skill.validate()?;
        Ok(skill)
    }

    /// Sets the license.
    pub fn license(mut self, license: impl Into<String>) -> Self {
        self.license = Some(license.into());
        self
    }

    /// Sets the publication type.
    pub fn skill_type(mut self, skill_type: SkillType) -> Self {
        self.skill_type = skill_type;
        self
    }

    /// Marks the skill as an archive.
    pub fn archive(mut self) -> Self {
        self.skill_type = SkillType::Archive;
        self
    }

    /// Sets the published URL.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Sets the Markdown body.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    /// Validates the title, description, license, and slug.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when required text is blank.
    pub fn validate(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(Error::Validation("skill title is required".to_owned()));
        }
        if self.description.trim().is_empty() {
            return Err(Error::Validation(
                "skill description is required".to_owned(),
            ));
        }
        if self
            .license
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(Error::Validation(
                "skill license cannot be empty when present".to_owned(),
            ));
        }
        Ok(())
    }

    /// The URL used in the index: the explicit URL, or the well-known path.
    pub fn resolved_url(&self) -> String {
        let url = self.url.trim();
        if url.is_empty() {
            format!("/.well-known/agent-skills/{}/SKILL.md", self.name)
        } else {
            url.to_owned()
        }
    }

    /// Renders the exact `SKILL.md` bytes: YAML frontmatter plus Markdown body.
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("---\n");
        out.push_str(&format!("name: {}\n", self.name));
        out.push_str(&format!("title: {}\n", yaml_quote(self.title.trim())));
        out.push_str(&format!(
            "description: {}\n",
            yaml_quote(self.description.trim())
        ));
        if let Some(license) = self
            .license
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            out.push_str(&format!("license: {}\n", yaml_quote(license)));
        }
        out.push_str("---\n");
        let body = self.body.trim();
        if !body.is_empty() {
            out.push_str(body);
            out.push('\n');
        }
        out
    }

    /// Computes the `sha256:<hex>` digest of the exact rendered `SKILL.md` bytes.
    pub fn digest(&self) -> String {
        let rendered = self.render_markdown();
        digest_markdown(&rendered)
    }

    /// Builds the index entry for this skill using already-rendered `SKILL.md`
    /// bytes, avoiding a second render and digest pass.
    pub(crate) fn index_entry_with_markdown(&self, rendered: &str) -> SkillIndexEntry {
        SkillIndexEntry {
            name: self.name.clone(),
            title: self.title.trim().to_owned(),
            description: self.description.trim().to_owned(),
            license: self
                .license
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
            skill_type: self.skill_type,
            url: self.resolved_url(),
            digest: digest_markdown(rendered),
        }
    }

    /// Builds the index entry for this skill.
    pub fn index_entry(&self) -> SkillIndexEntry {
        let rendered = self.render_markdown();
        self.index_entry_with_markdown(&rendered)
    }

    /// Builds an HTTP `text/markdown` response with the rendered `SKILL.md`.
    pub fn to_http_response(&self) -> laravel::http::Response {
        laravel::http::Response::new(self.render_markdown())
            .with_header("content-type", "text/markdown; charset=utf-8")
    }
}

/// The Agent Skills Discovery v0.2.0 index (`index.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentSkillsIndex {
    /// Always the v0.2.0 schema URL.
    #[serde(rename = "$schema")]
    pub schema: String,
    /// Index entries.
    pub skills: Vec<SkillIndexEntry>,
    /// Full definitions used to render `SKILL.md` and register ARD entries.
    #[serde(skip)]
    definitions: Vec<AgentSkill>,
    /// Precomputed `SKILL.md` bytes, parallel to `definitions`.
    #[serde(skip)]
    rendered: Vec<String>,
}

impl Default for AgentSkillsIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentSkillsIndex {
    /// Creates an empty index.
    pub fn new() -> Self {
        Self {
            schema: AGENT_SKILLS_SCHEMA.to_owned(),
            skills: Vec::new(),
            definitions: Vec::new(),
            rendered: Vec::new(),
        }
    }

    /// Adds or replaces a skill by slug, precomputing its `SKILL.md` bytes and
    /// SHA-256 digest once.
    pub fn add(&mut self, skill: AgentSkill) -> &mut Self {
        let rendered = skill.render_markdown();
        let entry = skill.index_entry_with_markdown(&rendered);
        if let Some(position) = self
            .skills
            .iter()
            .position(|existing| existing.name == skill.name)
        {
            self.skills[position] = entry;
            self.definitions[position] = skill;
            self.rendered[position] = rendered;
        } else {
            self.skills.push(entry);
            self.definitions.push(skill);
            self.rendered.push(rendered);
        }
        self
    }

    /// Adds a skill and returns `self`.
    pub fn skill(mut self, skill: AgentSkill) -> Self {
        self.add(skill);
        self
    }

    /// The full skill definitions.
    pub fn definitions(&self) -> &[AgentSkill] {
        &self.definitions
    }

    /// Finds a skill definition by slug.
    pub fn find(&self, name: &str) -> Option<&AgentSkill> {
        self.definitions
            .iter()
            .find(|skill| skill.name.as_str() == name)
    }

    /// Returns the precomputed rendered `SKILL.md` for a slug.
    pub fn markdown(&self, name: &str) -> Option<String> {
        let position = self
            .definitions
            .iter()
            .position(|skill| skill.name.as_str() == name)?;
        self.rendered.get(position).cloned()
    }

    /// Validates every skill and confirms the recorded digest matches.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] when any definition is invalid.
    pub fn validate(&self) -> Result<()> {
        for skill in &self.definitions {
            skill.validate()?;
        }
        Ok(())
    }

    /// Serializes the index to compact JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Serializes the index to pretty JSON.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on unexpected serialization failure.
    pub fn to_pretty_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Builds an HTTP JSON response for `index.json`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Serialization`] on serialization failure.
    pub fn to_http_response(&self) -> Result<laravel::http::Response> {
        let body = self.to_json()?;
        Ok(laravel::http::Response::new(body)
            .with_header("content-type", "application/json; charset=utf-8"))
    }

    /// Registers every published skill as an ARD entry when the `ard` feature
    /// is enabled.
    #[cfg(feature = "ard")]
    pub fn register_in_ard(&self, catalog: &mut crate::ard::ArdCatalog) {
        let domain = catalog.host_domain();
        for skill in &self.definitions {
            let identifier = format!("urn:air:{domain}:skills:{}", skill.name);
            let raw_url = skill.resolved_url();
            let url = if raw_url.starts_with("http://") || raw_url.starts_with("https://") {
                raw_url
            } else if raw_url.starts_with('/') {
                format!("https://{domain}{raw_url}")
            } else {
                format!("https://{domain}/{raw_url}")
            };
            let Ok(entry) =
                crate::ard::ArdEntry::try_new(identifier, skill.title.trim(), "agent-skill", url)
            else {
                continue;
            };
            let mut entry = entry
                .description(skill.description.trim())
                .capabilities(["agent-skill"])
                .representative_queries([
                    format!("How do I use the {} skill?", skill.title.trim()),
                    format!("{} {}", skill.name, skill.description.trim()),
                ]);
            if let Some(license) = skill
                .license
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
            {
                entry = entry.trust_manifest(crate::ard::ArdTrustManifest::new().license(license));
            }
            catalog.add(entry);
        }
    }
}

fn digest_markdown(rendered: &str) -> String {
    let hash = Sha256::digest(rendered.as_bytes());
    format!("sha256:{}", hex::encode(hash))
}

fn yaml_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
