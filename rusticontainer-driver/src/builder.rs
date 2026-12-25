use crate::oci_importer::{import_oci_layer, ImportedLayer};
use crate::registry::ExtractedOciConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltImageResult {
    pub layer: ImportedLayer,
    pub config: ExtractedOciConfig,
    pub steps_executed: i64,
}

#[derive(Debug, Clone)]
pub struct ParsedDockerfile {
    pub base_image: String,
    pub run_cmds: Vec<String>,
    pub copy_specs: Vec<(String, String)>,
    pub env_map: HashMap<String, String>,
    pub working_dir: String,
    pub exposed_ports: Vec<String>,
    pub cmd: Option<String>,
    pub entrypoint: Option<String>,
}

pub fn parse_dockerfile(raw: &str) -> ParsedDockerfile {
    let mut parsed = ParsedDockerfile {
        base_image: "scratch".to_string(),
        run_cmds: Vec::new(),
        copy_specs: Vec::new(),
        env_map: HashMap::new(),
        working_dir: "/".to_string(),
        exposed_ports: Vec::new(),
        cmd: None,
        entrypoint: None,
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let instr = parts.next().unwrap_or("").to_ascii_uppercase();
        let rest = parts.next().unwrap_or("").trim();

        match instr.as_str() {
            "FROM" => {
                if !rest.is_empty() {
                    parsed.base_image = rest.split_whitespace().next().unwrap_or("scratch").to_string();
                }
            }
            "RUN" => {
                if !rest.is_empty() {
                    parsed.run_cmds.push(rest.to_string());
                }
            }
            "COPY" | "ADD" => {
                let args: Vec<&str> = rest.split_whitespace().collect();
                if args.len() >= 2 {
                    parsed
                        .copy_specs
                        .push((args[0].to_string(), args[1].to_string()));
                }
            }
            "ENV" => {
                if let Some((k, v)) = rest.split_once('=') {
                    parsed
                        .env_map
                        .insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
                } else {
                    let args: Vec<&str> = rest.splitn(2, char::is_whitespace).collect();
                    if args.len() == 2 {
                        parsed
                            .env_map
                            .insert(args[0].to_string(), args[1].trim().to_string());
                    }
                }
            }
            "WORKDIR" => {
                if !rest.is_empty() {
                    parsed.working_dir = rest.to_string();
                }
            }
            "EXPOSE" => {
                for tok in rest.split_whitespace() {
                    parsed.exposed_ports.push(tok.to_string());
                }
            }
            "CMD" => {
                parsed.cmd = Some(clean_exec_form(rest));
            }
            "ENTRYPOINT" => {
                parsed.entrypoint = Some(clean_exec_form(rest));
            }
            _ => {}
        }
    }
    parsed
}

fn clean_exec_form(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with('[') && t.ends_with(']') {
        if let Ok(arr) = serde_json::from_str::<Vec<String>>(t) {
            return arr.join(" ");
        }
    }
    t.to_string()
}

pub fn build_image_from_dockerfile(
    data_dir: &Path,
    tag: &str,
    dockerfile: &str,
    context_dir: Option<&Path>,
) -> Result<BuiltImageResult, String> {
    let parsed = parse_dockerfile(dockerfile);
    let build_root = data_dir
        .join("tmp_builds")
        .join(tag.replace([':', '/', '\\'], "_"));
    if build_root.exists() {
        let _ = fs::remove_dir_all(&build_root);
    }
    fs::create_dir_all(&build_root).map_err(|e| format!("mkdir build_root: {e}"))?;

    let mut steps: i64 = 0;

    // COPY steps (if context_dir provided and exists)
    if let Some(ctx) = context_dir {
        if ctx.exists() {
            for (src_rel, dst_rel) in &parsed.copy_specs {
                if src_rel.contains("..") || dst_rel.contains("..") {
                    continue;
                }
                let src = ctx.join(src_rel);
                let dst = build_root.join(dst_rel.trim_start_matches('/'));
                if src.is_file() {
                    if let Some(p) = dst.parent() {
                        let _ = fs::create_dir_all(p);
                    }
                    let _ = fs::copy(&src, &dst);
                }
                steps += 1;
            }
        }
    }

    // RUN steps inside build_root
    for cmd_str in &parsed.run_cmds {
        let status = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", cmd_str])
                .current_dir(&build_root)
                .status()
        } else {
            Command::new("/bin/sh")
                .args(["-c", cmd_str])
                .current_dir(&build_root)
                .status()
        };
        if let Ok(st) = status {
            if !st.success() {
                let _ = fs::remove_dir_all(&build_root);
                return Err(format!("RUN step failed: {cmd_str}"));
            }
        }
        steps += 1;
    }

    // Write build metadata file into layer
    let _ = fs::write(
        build_root.join(".rusticontainer_build"),
        format!("FROM {}\nWORKDIR {}\n", parsed.base_image, parsed.working_dir),
    );

    // Pack build_root into tar and import via oci_importer (SHA-256 deduplicated)
    let tar_path = data_dir
        .join("tmp_builds")
        .join(format!("{}.tar", tag.replace([':', '/', '\\'], "_")));
    {
        let file = File::create(&tar_path).map_err(|e| format!("create build tar: {e}"))?;
        let mut builder = tar::Builder::new(file);
        builder
            .append_dir_all(".", &build_root)
            .map_err(|e| format!("pack build tar: {e}"))?;
        builder.finish().map_err(|e| format!("finish build tar: {e}"))?;
    }

    let layer = import_oci_layer(data_dir, tag, &tar_path)?;
    let _ = fs::remove_file(&tar_path);
    let _ = fs::remove_dir_all(&build_root);

    let default_cmd = match (parsed.entrypoint, parsed.cmd) {
        (Some(ep), Some(c)) => format!("{ep} {c}"),
        (Some(ep), None) => ep,
        (None, Some(c)) => c,
        (None, None) => "/bin/sh".to_string(),
    };

    let config = ExtractedOciConfig {
        default_command: default_cmd,
        default_env_json: serde_json::to_string(&parsed.env_map).unwrap_or_else(|_| "{}".to_string()),
        working_dir: parsed.working_dir,
        exposed_ports_json: serde_json::to_string(&parsed.exposed_ports)
            .unwrap_or_else(|_| "[]".to_string()),
    };

    Ok(BuiltImageResult {
        layer,
        config,
        steps_executed: steps,
    })
}
