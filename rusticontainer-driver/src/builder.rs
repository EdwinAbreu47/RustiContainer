use crate::oci_importer::{import_oci_layer, ImportedLayer};
use crate::registry::ExtractedOciConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltImageResult {
    pub layer: ImportedLayer,
    pub config: ExtractedOciConfig,
    pub steps_executed: i64,
}

#[derive(Debug, Clone)]
pub struct CopySpec {
    pub from_stage: Option<String>,
    pub src: String,
    pub dst: String,
}

#[derive(Debug, Clone)]
pub enum StageStep {
    Copy(CopySpec),
    Run(String),
}

#[derive(Debug, Clone)]
pub struct BuildStage {
    pub alias: Option<String>,
    pub base_image: String,
    pub steps: Vec<StageStep>,
    pub env_map: HashMap<String, String>,
    pub working_dir: String,
    pub exposed_ports: Vec<String>,
    pub cmd: Option<String>,
    pub entrypoint: Option<String>,
}

impl BuildStage {
    fn new(base_image: String, alias: Option<String>) -> Self {
        Self {
            alias,
            base_image,
            steps: Vec::new(),
            env_map: HashMap::new(),
            working_dir: "/".to_string(),
            exposed_ports: Vec::new(),
            cmd: None,
            entrypoint: None,
        }
    }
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

fn join_continued_lines(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut acc = String::new();
    for line in raw.lines() {
        let trimmed_end = line.trim_end();
        if acc.is_empty() && (trimmed_end.trim().is_empty() || trimmed_end.trim_start().starts_with('#')) {
            continue;
        }
        if let Some(stripped) = trimmed_end.strip_suffix('\\') {
            acc.push_str(stripped);
            acc.push(' ');
        } else {
            acc.push_str(trimmed_end);
            out.push(acc.trim().to_string());
            acc.clear();
        }
    }
    if !acc.trim().is_empty() {
        out.push(acc.trim().to_string());
    }
    out
}

fn parse_copy_args(rest: &str) -> Option<CopySpec> {
    let mut from_stage = None;
    let mut positional = Vec::new();
    for tok in rest.split_whitespace() {
        if let Some(val) = tok.strip_prefix("--from=") {
            from_stage = Some(val.to_string());
        } else if tok.starts_with("--") {
            continue;
        } else {
            positional.push(tok.to_string());
        }
    }
    if positional.len() >= 2 {
        let dst = positional.pop()?;
        let src = positional.remove(0);
        Some(CopySpec {
            from_stage,
            src,
            dst,
        })
    } else {
        None
    }
}

pub fn parse_multistage_dockerfile(raw: &str) -> Vec<BuildStage> {
    let mut stages: Vec<BuildStage> = Vec::new();
    let lines = join_continued_lines(raw);

    for line in lines {
        let mut parts = line.splitn(2, char::is_whitespace);
        let instr = parts.next().unwrap_or("").to_ascii_uppercase();
        let rest = parts.next().unwrap_or("").trim();

        if instr == "FROM" {
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            let base = tokens.first().copied().unwrap_or("scratch").to_string();
            let mut alias = None;
            if tokens.len() >= 3 && tokens[1].eq_ignore_ascii_case("AS") {
                alias = Some(tokens[2].to_string());
            }
            stages.push(BuildStage::new(base, alias));
            continue;
        }

        if stages.is_empty() {
            stages.push(BuildStage::new("scratch".to_string(), None));
        }
        let current = stages.last_mut().expect("stage present");

        match instr.as_str() {
            "RUN" => {
                if !rest.is_empty() {
                    current.steps.push(StageStep::Run(rest.to_string()));
                }
            }
            "COPY" | "ADD" => {
                if let Some(spec) = parse_copy_args(rest) {
                    current.steps.push(StageStep::Copy(spec));
                }
            }
            "ENV" => {
                if let Some((k, v)) = rest.split_once('=') {
                    current
                        .env_map
                        .insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
                } else {
                    let args: Vec<&str> = rest.splitn(2, char::is_whitespace).collect();
                    if args.len() == 2 {
                        current
                            .env_map
                            .insert(args[0].to_string(), args[1].trim().to_string());
                    }
                }
            }
            "WORKDIR" => {
                if !rest.is_empty() {
                    current.working_dir = rest.to_string();
                }
            }
            "EXPOSE" => {
                for tok in rest.split_whitespace() {
                    current.exposed_ports.push(tok.to_string());
                }
            }
            "CMD" => {
                current.cmd = Some(clean_exec_form(rest));
            }
            "ENTRYPOINT" => {
                current.entrypoint = Some(clean_exec_form(rest));
            }
            _ => {}
        }
    }

    if stages.is_empty() {
        stages.push(BuildStage::new("scratch".to_string(), None));
    }
    stages
}

pub fn parse_dockerfile(raw: &str) -> ParsedDockerfile {
    let stages = parse_multistage_dockerfile(raw);
    let last = stages.last().expect("at least one stage");
    let mut run_cmds = Vec::new();
    let mut copy_specs = Vec::new();
    for s in &last.steps {
        match s {
            StageStep::Run(r) => run_cmds.push(r.clone()),
            StageStep::Copy(c) => copy_specs.push((c.src.clone(), c.dst.clone())),
        }
    }
    ParsedDockerfile {
        base_image: last.base_image.clone(),
        run_cmds,
        copy_specs,
        env_map: last.env_map.clone(),
        working_dir: last.working_dir.clone(),
        exposed_ports: last.exposed_ports.clone(),
        cmd: last.cmd.clone(),
        entrypoint: last.entrypoint.clone(),
    }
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

fn copy_path_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir copy dst: {e}"))?;
        }
        fs::copy(src, dst).map_err(|e| format!("copy file: {e}"))?;
        if let Ok(meta) = fs::metadata(src) {
            let _ = fs::set_permissions(dst, meta.permissions());
        }
        return Ok(());
    }
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| format!("mkdir copy dir: {e}"))?;
        for entry in fs::read_dir(src).map_err(|e| format!("read_dir: {e}"))? {
            let entry = entry.map_err(|e| format!("dir entry: {e}"))?;
            let path = entry.path();
            let target = dst.join(entry.file_name());
            copy_path_recursive(&path, &target)?;
        }
        if let Ok(meta) = fs::metadata(src) {
            let _ = fs::set_permissions(dst, meta.permissions());
        }
    }
    Ok(())
}

fn resolve_stage_source<'a>(
    from_ref: &str,
    stages: &[BuildStage],
    stage_roots: &'a [PathBuf],
) -> Option<&'a PathBuf> {
    if let Ok(idx) = from_ref.parse::<usize>() {
        return stage_roots.get(idx);
    }
    for (i, st) in stages.iter().enumerate() {
        if st.alias.as_deref() == Some(from_ref) {
            return stage_roots.get(i);
        }
    }
    None
}

pub fn build_image_from_dockerfile(
    data_dir: &Path,
    tag: &str,
    dockerfile: &str,
    context_dir: Option<&Path>,
) -> Result<BuiltImageResult, String> {
    build_image_from_dockerfile_with_base(data_dir, tag, dockerfile, context_dir, &[])
}

pub fn build_image_from_dockerfile_with_base(
    data_dir: &Path,
    tag: &str,
    dockerfile: &str,
    context_dir: Option<&Path>,
    base_layer_paths: &[String],
) -> Result<BuiltImageResult, String> {
    let stages = parse_multistage_dockerfile(dockerfile);
    let safe_tag = tag.replace([':', '/', '\\'], "_");
    let build_root = data_dir.join("tmp_builds").join(&safe_tag);
    if build_root.exists() {
        let _ = fs::remove_dir_all(&build_root);
    }
    fs::create_dir_all(&build_root).map_err(|e| format!("mkdir build_root: {e}"))?;

    let mut stage_roots: Vec<PathBuf> = Vec::with_capacity(stages.len());
    let mut total_steps: i64 = 0;

    for (idx, stage) in stages.iter().enumerate() {
        let stage_name = stage.alias.as_deref().unwrap_or("stage");
        let stage_root = build_root.join("stages").join(format!("{idx}_{stage_name}"));
        fs::create_dir_all(&stage_root).map_err(|e| format!("mkdir stage_root: {e}"))?;

        if stage.base_image != "scratch" && !base_layer_paths.is_empty() {
            for lp in base_layer_paths {
                let lp_path = Path::new(lp);
                if lp_path.exists() {
                    let _ = copy_path_recursive(lp_path, &stage_root);
                }
            }
        }

        for step in &stage.steps {
            match step {
                StageStep::Copy(cp) => {
                    if cp.src.contains("..") || cp.dst.contains("..") {
                        continue;
                    }
                    let src_rel = cp.src.trim_start_matches("./").trim_start_matches('/');
                    let dst_rel = if cp.dst == "." || cp.dst == "./" {
                        src_rel
                    } else {
                        cp.dst.trim_start_matches("./").trim_start_matches('/')
                    };

                    let src_path_opt = if let Some(ref from_ref) = cp.from_stage {
                        resolve_stage_source(from_ref, &stages, &stage_roots)
                            .map(|base| base.join(src_rel))
                    } else {
                        context_dir.map(|ctx| ctx.join(src_rel))
                    };

                    if let Some(src_path) = src_path_opt {
                        if src_path.exists() {
                            let dst_path = stage_root.join(dst_rel);
                            copy_path_recursive(&src_path, &dst_path)?;
                        }
                    }
                    total_steps += 1;
                }
                StageStep::Run(cmd_str) => {
                    let mut command = if cfg!(target_os = "windows") {
                        let mut c = Command::new("cmd");
                        c.args(["/C", cmd_str]);
                        c
                    } else {
                        let mut c = Command::new("/bin/sh");
                        c.args(["-c", cmd_str]);
                        c
                    };
                    command.current_dir(&stage_root);
                    for (k, v) in &stage.env_map {
                        command.env(k, v);
                    }
                    let status = command.status();
                    if let Ok(st) = status {
                        if !st.success() {
                            let _ = fs::remove_dir_all(&build_root);
                            return Err(format!("RUN step failed in stage {idx}: {cmd_str}"));
                        }
                    }
                    total_steps += 1;
                }
            }
        }

        stage_roots.push(stage_root);
    }

    let final_stage = stages.last().expect("final stage");
    let final_root = stage_roots.last().expect("final stage root");

    let _ = fs::write(
        final_root.join(".rusticontainer_build"),
        format!(
            "FROM {}\nWORKDIR {}\nSTAGES {}\n",
            final_stage.base_image,
            final_stage.working_dir,
            stages.len()
        ),
    );

    let tar_path = data_dir
        .join("tmp_builds")
        .join(format!("{safe_tag}.tar"));
    {
        let file = File::create(&tar_path).map_err(|e| format!("create build tar: {e}"))?;
        let mut builder = tar::Builder::new(file);
        builder.mode(tar::HeaderMode::Complete);
        builder
            .append_dir_all(".", final_root)
            .map_err(|e| format!("pack build tar: {e}"))?;
        builder.finish().map_err(|e| format!("finish build tar: {e}"))?;
    }

    let layer = import_oci_layer(data_dir, tag, &tar_path)?;
    let _ = fs::remove_file(&tar_path);
    let _ = fs::remove_dir_all(&build_root);

    let default_cmd = match (&final_stage.entrypoint, &final_stage.cmd) {
        (Some(ep), Some(c)) => format!("{ep} {c}"),
        (Some(ep), None) => ep.clone(),
        (None, Some(c)) => c.clone(),
        (None, None) => "/bin/sh".to_string(),
    };

    let config = ExtractedOciConfig {
        default_command: default_cmd,
        default_env_json: serde_json::to_string(&final_stage.env_map)
            .unwrap_or_else(|_| "{}".to_string()),
        working_dir: final_stage.working_dir.clone(),
        exposed_ports_json: serde_json::to_string(&final_stage.exposed_ports)
            .unwrap_or_else(|_| "[]".to_string()),
    };

    Ok(BuiltImageResult {
        layer,
        config,
        steps_executed: total_steps,
    })
}
