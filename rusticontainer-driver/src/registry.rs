use crate::oci_importer::{import_oci_layer, ImportedLayer};
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, AUTHORIZATION, WWW_AUTHENTICATE};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OciReference {
    pub registry: String,
    pub repository: String,
    pub tag: String,
}

impl OciReference {
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        let (name_part, tag) = match trimmed.rsplit_once(':') {
            Some((left, right)) if !right.contains('/') => (left, right.to_string()),
            _ => (trimmed, "latest".to_string()),
        };

        let parts: Vec<&str> = name_part.split('/').collect();
        if parts.len() == 1 {
            Self {
                registry: "registry-1.docker.io".to_string(),
                repository: format!("library/{}", parts[0]),
                tag,
            }
        } else if parts[0].contains('.') || parts[0].contains(':') || parts[0] == "localhost" {
            Self {
                registry: parts[0].to_string(),
                repository: parts[1..].join("/"),
                tag,
            }
        } else {
            Self {
                registry: "registry-1.docker.io".to_string(),
                repository: name_part.to_string(),
                tag,
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct BearerTokenResp {
    token: Option<String>,
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OciManifest {
    config: Option<OciDescriptor>,
    layers: Option<Vec<OciDescriptor>>,
    manifests: Option<Vec<OciManifestEntry>>,
}

#[derive(Debug, Deserialize)]
struct OciDescriptor {
    digest: String,
}

#[derive(Debug, Deserialize)]
struct OciManifestEntry {
    digest: String,
    platform: Option<OciPlatform>,
}

#[derive(Debug, Deserialize)]
struct OciPlatform {
    architecture: Option<String>,
    os: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OciConfigBlob {
    config: Option<OciContainerConfig>,
}

#[derive(Debug, Deserialize)]
struct OciContainerConfig {
    #[serde(rename = "Entrypoint")]
    entrypoint: Option<Vec<String>>,
    #[serde(rename = "Cmd")]
    cmd: Option<Vec<String>>,
    #[serde(rename = "Env")]
    env: Option<Vec<String>>,
    #[serde(rename = "WorkingDir")]
    working_dir: Option<String>,
    #[serde(rename = "ExposedPorts")]
    exposed_ports: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedOciConfig {
    pub default_command: String,
    pub default_env_json: String,
    pub working_dir: String,
    pub exposed_ports_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PulledOciBundle {
    pub layers: Vec<ImportedLayer>,
    pub config: ExtractedOciConfig,
}

pub fn parse_oci_config_json(raw: &str) -> Result<ExtractedOciConfig, String> {
    let parsed: OciConfigBlob =
        serde_json::from_str(raw).map_err(|e| format!("parse oci config: {e}"))?;
    let cfg = parsed.config;

    let mut cmd_parts = Vec::new();
    let mut env_map = HashMap::new();
    let mut working_dir = "/".to_string();
    let mut ports: Vec<String> = Vec::new();

    if let Some(c) = cfg {
        if let Some(ep) = c.entrypoint {
            cmd_parts.extend(ep);
        }
        if let Some(cmd) = c.cmd {
            cmd_parts.extend(cmd);
        }
        if let Some(envs) = c.env {
            for item in envs {
                if let Some((k, v)) = item.split_once('=') {
                    env_map.insert(k.to_string(), v.to_string());
                }
            }
        }
        if let Some(wd) = c.working_dir {
            if !wd.is_empty() {
                working_dir = wd;
            }
        }
        if let Some(ep) = c.exposed_ports {
            ports = ep.keys().cloned().collect();
            ports.sort();
        }
    }

    let default_command = if cmd_parts.is_empty() {
        "/bin/sh".to_string()
    } else {
        cmd_parts.join(" ")
    };

    Ok(ExtractedOciConfig {
        default_command,
        default_env_json: serde_json::to_string(&env_map).unwrap_or_else(|_| "{}".to_string()),
        working_dir,
        exposed_ports_json: serde_json::to_string(&ports).unwrap_or_else(|_| "[]".to_string()),
    })
}

pub fn parse_bearer_challenge(header: &str) -> Option<(String, String, String)> {
    let body = header.strip_prefix("Bearer ")?.trim();
    let mut realm = String::new();
    let mut service = String::new();
    let mut scope = String::new();

    for part in body.split(',') {
        let kv = part.trim();
        if let Some((k, v)) = kv.split_once('=') {
            let val = v.trim_matches('"').to_string();
            match k.trim() {
                "realm" => realm = val,
                "service" => service = val,
                "scope" => scope = val,
                _ => {}
            }
        }
    }

    if realm.is_empty() {
        None
    } else {
        Some((realm, service, scope))
    }
}

fn fetch_bearer_token(client: &Client, challenge: &str) -> Result<String, String> {
    let (realm, service, scope) =
        parse_bearer_challenge(challenge).ok_or_else(|| "invalid WWW-Authenticate header".to_string())?;
    let mut url = format!("{realm}?service={service}");
    if !scope.is_empty() {
        url.push_str(&format!("&scope={scope}"));
    }
    let resp: BearerTokenResp = client
        .get(&url)
        .send()
        .map_err(|e| format!("auth request: {e}"))?
        .json()
        .map_err(|e| format!("auth json: {e}"))?;

    resp.token
        .or(resp.access_token)
        .ok_or_else(|| "missing bearer token in registry response".to_string())
}

/// Descarga manifiesto, config OCI (ENTRYPOINT/CMD/ENV) y capas en paralelo.
pub fn pull_oci_bundle(data_dir: &Path, reference: &str) -> Result<PulledOciBundle, String> {
    let oci = OciReference::parse(reference);
    let client = Client::builder()
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    let accept = "application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json, application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json";
    let manifest_url = format!(
        "https://{}/v2/{}/manifests/{}",
        oci.registry, oci.repository, oci.tag
    );

    let mut resp = client
        .get(&manifest_url)
        .header(ACCEPT, accept)
        .send()
        .map_err(|e| format!("manifest request: {e}"))?;

    let mut token: Option<String> = None;
    if resp.status().as_u16() == 401 {
        if let Some(hdr) = resp.headers().get(WWW_AUTHENTICATE).and_then(|v| v.to_str().ok()) {
            let tok = fetch_bearer_token(&client, hdr)?;
            token = Some(tok.clone());
            resp = client
                .get(&manifest_url)
                .header(ACCEPT, accept)
                .header(AUTHORIZATION, format!("Bearer {tok}"))
                .send()
                .map_err(|e| format!("manifest retry: {e}"))?;
        }
    }

    if !resp.status().is_success() {
        return Err(format!("registry returned HTTP {}", resp.status()));
    }

    let mut manifest: OciManifest = resp.json().map_err(|e| format!("parse manifest: {e}"))?;

    if manifest.layers.is_none() {
        if let Some(entries) = manifest.manifests {
            let chosen = entries
                .iter()
                .find(|m| {
                    m.platform
                        .as_ref()
                        .map(|p| {
                            p.os.as_deref() == Some("linux")
                                && p.architecture.as_deref() == Some("amd64")
                        })
                        .unwrap_or(false)
                })
                .or_else(|| entries.first())
                .ok_or_else(|| "empty manifest index".to_string())?;

            let sub_url = format!(
                "https://{}/v2/{}/manifests/{}",
                oci.registry, oci.repository, chosen.digest
            );
            let mut req = client.get(&sub_url).header(ACCEPT, accept);
            if let Some(ref tok) = token {
                req = req.header(AUTHORIZATION, format!("Bearer {tok}"));
            }
            manifest = req
                .send()
                .map_err(|e| format!("sub-manifest: {e}"))?
                .json()
                .map_err(|e| format!("parse sub-manifest: {e}"))?;
        }
    }

    let extracted_cfg = if let Some(cfg_desc) = manifest.config {
        let cfg_url = format!(
            "https://{}/v2/{}/blobs/{}",
            oci.registry, oci.repository, cfg_desc.digest
        );
        let mut req = client.get(&cfg_url);
        if let Some(ref tok) = token {
            req = req.header(AUTHORIZATION, format!("Bearer {tok}"));
        }
        let raw_cfg = req
            .send()
            .map_err(|e| format!("fetch config blob: {e}"))?
            .text()
            .map_err(|e| format!("read config blob: {e}"))?;
        parse_oci_config_json(&raw_cfg).unwrap_or_else(|_| ExtractedOciConfig {
            default_command: "/bin/sh".to_string(),
            default_env_json: "{}".to_string(),
            working_dir: "/".to_string(),
            exposed_ports_json: "[]".to_string(),
        })
    } else {
        ExtractedOciConfig {
            default_command: "/bin/sh".to_string(),
            default_env_json: "{}".to_string(),
            working_dir: "/".to_string(),
            exposed_ports_json: "[]".to_string(),
        }
    };

    let layers = manifest
        .layers
        .ok_or_else(|| "manifest has no layers".to_string())?;
    let tmp_dir = data_dir.join("tmp_pulls");
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("mkdir tmp_pulls: {e}"))?;

    let results: Vec<Result<ImportedLayer, String>> = std::thread::scope(|s| {
        let handles: Vec<_> = layers
            .iter()
            .map(|desc| {
                let c = &client;
                let tok_ref = &token;
                let reg = &oci.registry;
                let repo = &oci.repository;
                let tmp_ref = &tmp_dir;
                let digest = desc.digest.clone();
                s.spawn(move || {
                    let blob_url = format!("https://{reg}/v2/{repo}/blobs/{digest}");
                    let mut req = c.get(&blob_url);
                    if let Some(ref tok) = tok_ref {
                        req = req.header(AUTHORIZATION, format!("Bearer {tok}"));
                    }
                    let bytes = req
                        .send()
                        .map_err(|e| format!("download blob {digest}: {e}"))?
                        .bytes()
                        .map_err(|e| format!("read blob {digest}: {e}"))?;

                    let safe_name = digest.replace(':', "_");
                    let archive_path = tmp_ref.join(format!("{safe_name}.tar.gz"));
                    {
                        let mut f = File::create(&archive_path)
                            .map_err(|e| format!("create temp blob: {e}"))?;
                        f.write_all(&bytes)
                            .map_err(|e| format!("write temp blob: {e}"))?;
                    }
                    let layer = import_oci_layer(data_dir, reference, &archive_path);
                    let _ = fs::remove_file(&archive_path);
                    layer
                })
            })
            .collect();

        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("blob thread panicked".to_string())))
            .collect()
    });

    let mut imported = Vec::with_capacity(results.len());
    for r in results {
        imported.push(r?);
    }
    Ok(PulledOciBundle {
        layers: imported,
        config: extracted_cfg,
    })
}

pub fn pull_oci_image_layers(data_dir: &Path, reference: &str) -> Result<Vec<ImportedLayer>, String> {
    Ok(pull_oci_bundle(data_dir, reference)?.layers)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HubRepoResult {
    pub repo_name: String,
    pub short_description: String,
    pub star_count: i64,
    pub is_official: bool,
}

#[derive(Debug, Deserialize)]
struct HubSearchApiResp {
    results: Option<Vec<HubSearchItem>>,
}

#[derive(Debug, Deserialize)]
struct HubSearchItem {
    repo_name: Option<String>,
    short_description: Option<String>,
    star_count: Option<i64>,
    is_official: Option<bool>,
}

pub fn search_docker_hub_repos(query: &str) -> Result<Vec<HubRepoResult>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("hub client: {e}"))?;
    let url = format!("https://hub.docker.com/v2/search/repositories/?query={q}&page_size=12");
    let resp: HubSearchApiResp = client
        .get(&url)
        .send()
        .map_err(|e| format!("hub search error: {e}"))?
        .json()
        .map_err(|e| format!("hub search json: {e}"))?;

    let mut out = Vec::new();
    for item in resp.results.unwrap_or_default() {
        if let Some(name) = item.repo_name {
            out.push(HubRepoResult {
                repo_name: name,
                short_description: item.short_description.unwrap_or_default(),
                star_count: item.star_count.unwrap_or(0),
                is_official: item.is_official.unwrap_or(false),
            });
        }
    }
    Ok(out)
}
