use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutFinding {
    pub severity: String,
    pub category: String,
    pub path: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutReport {
    pub os_release: String,
    pub total_files: i64,
    pub total_bytes: i64,
    pub sbom_packages: Vec<String>,
    pub findings: Vec<ScoutFinding>,
    pub risk_score: String,
}

fn walk_dir(
    root: &Path,
    cur: &Path,
    files: &mut i64,
    bytes: &mut i64,
    packages: &mut Vec<String>,
    findings: &mut Vec<ScoutFinding>,
    os_release: &mut String,
) {
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");

        if path.is_dir() {
            walk_dir(root, &path, files, bytes, packages, findings, os_release);
            continue;
        }

        *files += 1;
        if let Ok(meta) = entry.metadata() {
            *bytes += meta.len() as i64;
        }

        if rel == "etc/os-release" || rel == "usr/lib/os-release" {
            if let Ok(txt) = fs::read_to_string(&path) {
                for line in txt.lines() {
                    if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                        *os_release = val.trim_matches('"').to_string();
                    }
                }
            }
        }

        if rel == "lib/apk/db/installed" {
            if let Ok(txt) = fs::read_to_string(&path) {
                for line in txt.lines() {
                    if let Some(pkg) = line.strip_prefix("P:") {
                        packages.push(pkg.trim().to_string());
                    }
                }
            }
        }

        let lower = rel.to_ascii_lowercase();
        if lower.ends_with(".pem") || lower.ends_with(".key") || lower.ends_with("/.env") || lower == ".env" {
            findings.push(ScoutFinding {
                severity: "HIGH".to_string(),
                category: "exposed-secret".to_string(),
                path: rel,
                detail: "Archivo sensible (.env / .pem / .key) empaquetado en la capa".to_string(),
            });
        } else if lower.contains("shadow") && !lower.ends_with(".so") {
            findings.push(ScoutFinding {
                severity: "MEDIUM".to_string(),
                category: "credentials-file".to_string(),
                path: rel,
                detail: "Archivo de credenciales del sistema detectado".to_string(),
            });
        }
    }
}

pub fn scan_layer_directory(layer_path: &Path) -> Result<ScoutReport, String> {
    if !layer_path.exists() {
        return Err(format!("layer path not found: {}", layer_path.display()));
    }

    let mut total_files: i64 = 0;
    let mut total_bytes: i64 = 0;
    let mut sbom_packages: Vec<String> = Vec::new();
    let mut findings: Vec<ScoutFinding> = Vec::new();
    let mut os_release = "unknown".to_string();

    walk_dir(
        layer_path,
        layer_path,
        &mut total_files,
        &mut total_bytes,
        &mut sbom_packages,
        &mut findings,
        &mut os_release,
    );

    let has_high = findings.iter().any(|f| f.severity == "HIGH");
    let risk_score = if has_high {
        "HIGH".to_string()
    } else if !findings.is_empty() {
        "MEDIUM".to_string()
    } else {
        "LOW".to_string()
    };

    Ok(ScoutReport {
        os_release,
        total_files,
        total_bytes,
        sbom_packages,
        findings,
        risk_score,
    })
}
