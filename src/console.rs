//! Console commands for generating and validating SEO artifacts.
//!
//! `seo:robots`, `seo:sitemap`, `seo:ard`, `seo:skills`, `seo:llms`, and
//! `seo:audit` all support `--write <DIR>`, `--stdout`, and `--validate`.

use std::path::{Path, PathBuf};

use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::config::SeoConfig;
use crate::diagnostics::Severity;
use crate::document::SeoDocument;
use crate::provider::{SeoRegistry, document_context};

/// Registers every `seo:*` command in this crate with an application registrar.
pub fn register_commands(app: &mut laravel::container::Registrar) {
    app.discover(env!("CARGO_CRATE_NAME"));
}

fn write_file(dir: &Path, relative: &str, content: &str) -> laravel::Result<()> {
    let path = dir.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            laravel::Error::msg(format!(
                "failed to create directory `{}`: {error}",
                parent.display()
            ))
        })?;
    }
    std::fs::write(&path, content).map_err(|error| {
        laravel::Error::msg(format!("failed to write `{}`: {error}", path.display()))
    })?;
    Ok(())
}

/// Generate or validate `robots.txt`.
#[command("seo:robots")]
pub async fn seo_robots(
    /// Directory to write generated files into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the generated output to stdout.
    #[arg(long)]
    stdout: bool,
    /// Validate the generated output.
    #[arg(long)]
    validate: bool,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let output = registry.robots_txt(&config);
    let has_write = write.is_some();
    if validate {
        console.success("robots.txt is valid.");
    }
    if let Some(dir) = write {
        write_file(&dir, "robots.txt", &output)?;
        console.success(format!("Wrote {}", dir.join("robots.txt").display()));
    }
    if stdout || (!validate && !has_write) {
        console.line(output);
    }
    Ok(())
}

/// Generate or validate XML sitemaps.
#[cfg(feature = "sitemap")]
#[command("seo:sitemap")]
pub async fn seo_sitemap(
    /// Directory to write generated files into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the generated output to stdout.
    #[arg(long)]
    stdout: bool,
    /// Validate the generated output.
    #[arg(long)]
    validate: bool,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let effective = registry.effective_config(&config);
    let base = effective.base_url.clone().unwrap_or_default();
    let base_index = if base.trim().is_empty() {
        "http://localhost/sitemap.xml".to_owned()
    } else {
        format!("{}/sitemap.xml", base.trim().trim_end_matches('/'))
    };
    let builder = registry
        .build_sitemap_async(&effective)
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let rendered = builder
        .render_chunks(&base_index, "sitemap-{n}.xml")
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let has_write = write.is_some();
    let primary = rendered
        .index
        .clone()
        .or_else(|| rendered.files.first().map(|(_, xml)| xml.clone()))
        .unwrap_or_default();
    if validate {
        console.success("sitemap is valid.");
    }
    if let Some(dir) = write {
        if let Some(index) = &rendered.index {
            write_file(&dir, "sitemap.xml", index)?;
            for (name, xml) in &rendered.files {
                write_file(&dir, name, xml)?;
            }
        } else {
            write_file(&dir, "sitemap.xml", &primary)?;
        }
        console.success(format!("Wrote sitemaps to {}", dir.display()));
    }
    if stdout || (!validate && !has_write) {
        console.line(primary);
    }
    Ok(())
}

/// Generate or validate the ARD catalog (`ard.json` and `ai-catalog.json`).
#[cfg(feature = "ard")]
#[command("seo:ard")]
pub async fn seo_ard(
    /// Directory to write generated files into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the generated output to stdout.
    #[arg(long)]
    stdout: bool,
    /// Validate the generated output.
    #[arg(long)]
    validate: bool,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let effective = registry.effective_config(&config);
    let catalog = registry.ard_catalog(&effective);
    catalog
        .validate()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let has_write = write.is_some();
    let json = catalog
        .to_pretty_json()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    if validate {
        console.success("ARD catalog is valid.");
    }
    if let Some(dir) = write {
        write_file(&dir, "ard.json", &json)?;
        write_file(&dir, "ai-catalog.json", &json)?;
        console.success(format!("Wrote ARD catalogs to {}", dir.display()));
    }
    if stdout || (!validate && !has_write) {
        console.line(json);
    }
    Ok(())
}

/// Generate or validate the Agent Skills index and `SKILL.md` documents.
#[cfg(feature = "agent-skills")]
#[command("seo:skills")]
pub async fn seo_skills(
    /// Directory to write generated files into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the generated output to stdout.
    #[arg(long)]
    stdout: bool,
    /// Validate the generated output.
    #[arg(long)]
    validate: bool,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let index = registry.agent_skills_index();
    index
        .validate()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let has_write = write.is_some();
    let json = index
        .to_pretty_json()
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    if validate {
        console.success("agent skills index is valid.");
    }
    if let Some(dir) = write {
        write_file(&dir, "agent-skills/index.json", &json)?;
        for skill in index.definitions() {
            let path = format!("agent-skills/{}/SKILL.md", skill.name);
            write_file(&dir, &path, &skill.render_markdown())?;
        }
        console.success(format!("Wrote agent skills to {}", dir.display()));
    }
    if stdout || (!validate && !has_write) {
        console.line(json);
    }
    Ok(())
}

/// Generate or validate `llms.txt` and `llms-full.txt`.
#[cfg(feature = "llms")]
#[command("seo:llms")]
pub async fn seo_llms(
    /// Directory to write generated files into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the generated output to stdout.
    #[arg(long)]
    stdout: bool,
    /// Validate the generated output.
    #[arg(long)]
    validate: bool,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let effective = registry.effective_config(&config);
    let compact = registry.llms_txt_string(&effective);
    let full = registry.llms_full_txt_string(&effective);
    let has_write = write.is_some();
    if validate {
        if compact.trim().is_empty() {
            return Err(laravel::Error::msg("llms.txt is empty"));
        }
        console.success("llms.txt is valid.");
    }
    if let Some(dir) = write {
        write_file(&dir, "llms.txt", &compact)?;
        write_file(&dir, "llms-full.txt", &full)?;
        console.success(format!("Wrote llms files to {}", dir.display()));
    }
    if stdout || (!validate && !has_write) {
        console.line(compact);
    }
    Ok(())
}

/// Audit the configured SEO defaults, robots policy, schema, ARD, and sitemap.
#[command("seo:audit")]
pub async fn seo_audit(
    /// Directory to write the audit report into.
    #[arg(long, value_name = "DIR")]
    write: Option<PathBuf>,
    /// Print the audit report to stdout.
    #[arg(long)]
    stdout: bool,
    /// Fail when the audit reports errors.
    #[arg(long)]
    validate: bool,
    config: Inject<SeoConfig>,
    registry: Inject<SeoRegistry>,
    console: &mut Console,
) -> laravel::Result<()> {
    let effective = registry.effective_config(&config);
    let ctx = document_context(&effective, "/");
    let document = SeoDocument::build(&effective, &ctx).finalize();
    let mut audit = document.audit();
    for diagnostic in effective.robots.advisories() {
        if audit.find(diagnostic.code).is_none() {
            audit.push(diagnostic);
        }
    }
    #[cfg(feature = "ard")]
    for diagnostic in registry.ard_catalog(&effective).audit() {
        if audit.find(diagnostic.code).is_none() {
            audit.push(diagnostic);
        }
    }
    #[cfg(feature = "sitemap")]
    {
        match registry.build_sitemap_async(&effective).await {
            Ok(builder) => {
                if let Err(error) = builder.render_single() {
                    audit.push(
                        crate::diagnostics::Diagnostic::new(
                            Severity::Error,
                            "sitemap_invalid",
                            error.to_string(),
                        )
                        .field("sitemap"),
                    );
                }
            }
            Err(error) => audit.push(
                crate::diagnostics::Diagnostic::new(
                    Severity::Error,
                    "sitemap_invalid",
                    error.to_string(),
                )
                .field("sitemap"),
            ),
        }
    }

    let mut lines: Vec<String> = Vec::new();
    for diagnostic in audit.diagnostics() {
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        lines.push(format!(
            "{} [{}]: {}",
            diagnostic.code, severity, diagnostic.message
        ));
    }
    let report = if lines.is_empty() {
        "No SEO issues found.\n".to_owned()
    } else {
        format!("{}\n", lines.join("\n"))
    };

    if validate {
        if audit.has_errors() {
            return Err(laravel::Error::msg(format!(
                "SEO audit found {} error(s):\n{report}",
                audit.errors().count()
            )));
        }
        console.success("SEO audit passed.");
    }
    if let Some(dir) = write {
        write_file(&dir, "seo-audit.txt", &report)?;
        console.success(format!(
            "Wrote SEO audit to {}",
            dir.join("seo-audit.txt").display()
        ));
    }
    if stdout {
        console.line(report);
    }
    Ok(())
}
