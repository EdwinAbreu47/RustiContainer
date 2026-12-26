use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeDependency {
    pub service: String,
    pub condition: String, // "service_started" | "service_healthy"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeServiceSpec {
    pub name: String,
    pub image: String,
    pub command: String,
    pub ports_json: String,
    pub env_json: String,
    pub volumes_json: String,
    pub cpu_limit: f64,
    pub memory_limit_mb: i64,
    pub healthcheck_cmd: Option<String>,
    pub healthcheck_interval_secs: i64,
    pub healthcheck_timeout_secs: i64,
    pub healthcheck_retries: i64,
    pub depends_on: Vec<ComposeDependency>,
}

#[derive(Debug, Deserialize)]
struct ComposeFile {
    services: HashMap<String, ComposeServiceRaw>,
}

#[derive(Debug, Deserialize)]
struct ComposeHealthcheckRaw {
    test: Option<serde_json::Value>,
    interval: Option<String>,
    timeout: Option<String>,
    retries: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct ComposeServiceRaw {
    image: Option<String>,
    command: Option<String>,
    ports: Option<Vec<String>>,
    environment: Option<serde_json::Value>,
    volumes: Option<Vec<String>>,
    cpus: Option<f64>,
    mem_limit_mb: Option<i64>,
    healthcheck: Option<ComposeHealthcheckRaw>,
    depends_on: Option<serde_json::Value>,
}

fn parse_duration_secs(raw: Option<String>, default_secs: i64) -> i64 {
    let Some(s) = raw else {
        return default_secs;
    };
    let clean = s.trim().to_ascii_lowercase();
    if let Some(v) = clean.strip_suffix('s') {
        return v.trim().parse::<i64>().unwrap_or(default_secs).max(1);
    }
    if let Some(v) = clean.strip_suffix('m') {
        return (v.trim().parse::<i64>().unwrap_or(1) * 60).max(1);
    }
    clean.parse::<i64>().unwrap_or(default_secs).max(1)
}

fn parse_healthcheck_cmd(val: Option<serde_json::Value>) -> Option<String> {
    match val {
        Some(serde_json::Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        }
        Some(serde_json::Value::Array(arr)) => {
            let parts: Vec<String> = arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let filtered: Vec<String> = if parts.first().map(|s| s == "CMD-SHELL" || s == "CMD").unwrap_or(false) {
                parts.into_iter().skip(1).collect()
            } else {
                parts
            };
            if filtered.is_empty() { None } else { Some(filtered.join(" ")) }
        }
        _ => None,
    }
}

fn parse_depends_on(val: Option<serde_json::Value>) -> Vec<ComposeDependency> {
    let mut deps = Vec::new();
    match val {
        Some(serde_json::Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    deps.push(ComposeDependency {
                        service: s.to_string(),
                        condition: "service_started".to_string(),
                    });
                }
            }
        }
        Some(serde_json::Value::Object(map)) => {
            for (svc, cfg) in map {
                let cond = cfg
                    .get("condition")
                    .and_then(|c| c.as_str())
                    .unwrap_or("service_started")
                    .to_string();
                deps.push(ComposeDependency {
                    service: svc,
                    condition: cond,
                });
            }
        }
        _ => {}
    }
    deps.sort_by(|a, b| a.service.cmp(&b.service));
    deps
}

fn topo_sort_services(mut services: Vec<ComposeServiceSpec>) -> Vec<ComposeServiceSpec> {
    services.sort_by(|a, b| a.name.cmp(&b.name));
    let mut ordered = Vec::with_capacity(services.len());
    let mut placed: HashSet<String> = HashSet::new();
    let mut remaining = services;

    while !remaining.is_empty() {
        let mut progressed = false;
        let mut next_rem = Vec::new();
        for svc in remaining {
            let ready = svc
                .depends_on
                .iter()
                .all(|d| placed.contains(&d.service));
            if ready {
                placed.insert(svc.name.clone());
                ordered.push(svc);
                progressed = true;
            } else {
                next_rem.push(svc);
            }
        }
        if !progressed {
            // Ciclo o dependencia externa: agregar restantes en orden determinista
            ordered.extend(next_rem);
            break;
        }
        remaining = next_rem;
    }
    ordered
}

pub fn parse_compose_yaml(raw: &str) -> Result<Vec<ComposeServiceSpec>, String> {
    let parsed: ComposeFile =
        serde_yaml::from_str(raw).map_err(|e| format!("invalid compose yaml: {e}"))?;

    let mut services = Vec::new();
    for (svc_name, svc) in parsed.services {
        let image = svc.image.unwrap_or_else(|| "alpine:latest".to_string());
        let command = svc.command.unwrap_or_else(|| "/bin/sh".to_string());
        let ports_json = serde_json::to_string(&svc.ports.unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());
        let volumes_json = serde_json::to_string(&svc.volumes.unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());

        let env_json = match svc.environment {
            Some(serde_json::Value::Object(map)) => serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string()),
            Some(serde_json::Value::Array(arr)) => {
                let mut m = HashMap::new();
                for item in arr {
                    if let Some(s) = item.as_str() {
                        if let Some((k, v)) = s.split_once('=') {
                            m.insert(k.to_string(), v.to_string());
                        }
                    }
                }
                serde_json::to_string(&m).unwrap_or_else(|_| "{}".to_string())
            }
            _ => "{}".to_string(),
        };

        let (hc_cmd, hc_int, hc_to, hc_ret) = match svc.healthcheck {
            Some(hc) => (
                parse_healthcheck_cmd(hc.test),
                parse_duration_secs(hc.interval, 5),
                parse_duration_secs(hc.timeout, 3),
                hc.retries.unwrap_or(5).max(1),
            ),
            None => (None, 5, 3, 3),
        };
        let depends_on = parse_depends_on(svc.depends_on);

        services.push(ComposeServiceSpec {
            name: svc_name,
            image,
            command,
            ports_json,
            env_json,
            volumes_json,
            cpu_limit: svc.cpus.unwrap_or(0.5),
            memory_limit_mb: svc.mem_limit_mb.unwrap_or(128),
            healthcheck_cmd: hc_cmd,
            healthcheck_interval_secs: hc_int,
            healthcheck_timeout_secs: hc_to,
            healthcheck_retries: hc_ret,
            depends_on,
        });
    }
    Ok(topo_sort_services(services))
}

/// Convierte un `compose.yaml` en manifiestos Kubernetes (`ConfigMap` + `Secret` + `Deployment` con Probes + `Service`).
pub fn compose_to_k8s_yaml(stack_name: &str, raw_compose: &str) -> Result<String, String> {
    let services = parse_compose_yaml(raw_compose)?;
    let mut docs = Vec::new();

    for svc in services {
        let app_label = format!("{stack_name}-{}", svc.name);
        let mut port_num: i64 = 80;
        if let Ok(ports) = serde_json::from_str::<Vec<String>>(&svc.ports_json) {
            if let Some(first) = ports.first() {
                if let Some((_, cport)) = first.split_once(':') {
                    port_num = cport.trim().parse::<i64>().unwrap_or(80);
                } else if let Ok(p) = first.trim().parse::<i64>() {
                    port_num = p;
                }
            }
        }

        let env_map: HashMap<String, String> =
            serde_json::from_str(&svc.env_json).unwrap_or_default();
        let mut config_lines = Vec::new();
        let mut secret_lines = Vec::new();
        for (k, v) in &env_map {
            let ku = k.to_ascii_uppercase();
            if ku.contains("SECRET") || ku.contains("PASSWORD") || ku.contains("TOKEN") || ku.contains("KEY") {
                secret_lines.push(format!("  {k}: \"{v}\""));
            } else {
                config_lines.push(format!("  {k}: \"{v}\""));
            }
        }

        let mut env_from = String::new();
        if !config_lines.is_empty() {
            docs.push(format!(
                "apiVersion: v1\nkind: ConfigMap\nmetadata:\n  name: {app_label}-config\ndata:\n{}\n",
                config_lines.join("\n")
            ));
            env_from.push_str(&format!("            - configMapRef:\n                name: {app_label}-config\n"));
        }
        if !secret_lines.is_empty() {
            docs.push(format!(
                "apiVersion: v1\nkind: Secret\nmetadata:\n  name: {app_label}-secret\ntype: Opaque\nstringData:\n{}\n",
                secret_lines.join("\n")
            ));
            env_from.push_str(&format!("            - secretRef:\n                name: {app_label}-secret\n"));
        }
        let env_from_block = if env_from.is_empty() {
            String::new()
        } else {
            format!("          envFrom:\n{env_from}")
        };

        let probe_block = if let Some(ref hc) = svc.healthcheck_cmd {
            format!(
                "          readinessProbe:\n            exec:\n              command: [\"/bin/sh\", \"-c\", \"{hc}\"]\n            periodSeconds: {}\n            timeoutSeconds: {}\n            failureThreshold: {}\n",
                svc.healthcheck_interval_secs, svc.healthcheck_timeout_secs, svc.healthcheck_retries
            )
        } else {
            String::new()
        };

        let k8s_doc = format!(
            "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: {app_label}\nspec:\n  replicas: 1\n  selector:\n    matchLabels:\n      app: {app_label}\n  template:\n    metadata:\n      labels:\n        app: {app_label}\n    spec:\n      containers:\n        - name: {svc_name}\n          image: {image}\n          ports:\n            - containerPort: {port_num}\n{env_from_block}{probe_block}          resources:\n            limits:\n              cpu: \"{cpu}\"\n              memory: \"{mem}Mi\"\n---\napiVersion: v1\nkind: Service\nmetadata:\n  name: {app_label}-svc\nspec:\n  selector:\n    app: {app_label}\n  ports:\n    - port: {port_num}\n      targetPort: {port_num}\n",
            app_label = app_label,
            svc_name = svc.name,
            image = svc.image,
            port_num = port_num,
            env_from_block = env_from_block,
            probe_block = probe_block,
            cpu = svc.cpu_limit,
            mem = svc.memory_limit_mb,
        );
        docs.push(k8s_doc);
    }

    Ok(docs.join("---\n"))
}
