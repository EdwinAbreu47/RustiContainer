use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
}

#[derive(Debug, Deserialize)]
struct ComposeFile {
    services: HashMap<String, ComposeServiceRaw>,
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

        services.push(ComposeServiceSpec {
            name: svc_name,
            image,
            command,
            ports_json,
            env_json,
            volumes_json,
            cpu_limit: svc.cpus.unwrap_or(0.5),
            memory_limit_mb: svc.mem_limit_mb.unwrap_or(128),
        });
    }
    services.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(services)
}

/// Convierte un `compose.yaml` en manifiestos Kubernetes (`Deployment` + `Service`).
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

        let k8s_doc = format!(
            "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: {app_label}\nspec:\n  replicas: 1\n  selector:\n    matchLabels:\n      app: {app_label}\n  template:\n    metadata:\n      labels:\n        app: {app_label}\n    spec:\n      containers:\n        - name: {svc_name}\n          image: {image}\n          ports:\n            - containerPort: {port_num}\n          resources:\n            limits:\n              cpu: \"{cpu}\"\n              memory: \"{mem}Mi\"\n---\napiVersion: v1\nkind: Service\nmetadata:\n  name: {app_label}-svc\nspec:\n  selector:\n    app: {app_label}\n  ports:\n    - port: {port_num}\n      targetPort: {port_num}\n",
            svc_name = svc.name,
            image = svc.image,
            cpu = svc.cpu_limit,
            mem = svc.memory_limit_mb
        );
        docs.push(k8s_doc);
    }

    Ok(docs.join("---\n"))
}
