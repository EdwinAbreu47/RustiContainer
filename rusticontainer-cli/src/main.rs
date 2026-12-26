mod tui;

use clap::{Parser, Subcommand};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(name = "rusticontainer", version, about = "CLI ultra-ligero para RustiContainer")]
pub struct Cli {
    /// URL base de la API de RustiContainer
    #[arg(long, env = "RUSTICONTAINER_URL", default_value = "http://127.0.0.1:4700")]
    pub url: String,
    /// API Key opcional para despliegues remotos / CI/CD
    #[arg(long, global = true, env = "RUSTICONTAINER_API_KEY")]
    pub api_key: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Inicia el daemon de RustiContainer (headless por defecto)
    Up {
        /// Activa el dashboard web embebido en /ui
        #[arg(long, conflicts_with = "no_ui")]
        ui: bool,
        /// Fuerza el modo headless sin UI web
        #[arg(long)]
        no_ui: bool,
        /// Dirección de escucha HTTP (ej. 127.0.0.1:4700)
        #[arg(long)]
        addr: Option<String>,
    },
    /// Lista los contenedores registrados
    Ps {
        /// Filtra por estado (created, running, stopped)
        #[arg(long)]
        status: Option<String>,
    },
    /// Muestra logs de un contenedor
    Logs {
        /// ID del contenedor
        id: i64,
        /// Lee stdout/stderr directo del driver sandbox/linux
        #[arg(long)]
        live: bool,
    },
    /// Detiene un contenedor activo
    Stop {
        /// ID del contenedor
        id: i64,
    },
    /// Elimina un contenedor
    Rm {
        /// ID del contenedor
        id: i64,
    },
    /// Muestra métricas de CPU, RAM, disco y contenedores
    Stats,
    /// Crea un snapshot de configuración del contenedor
    Snapshot {
        /// ID del contenedor
        id: i64,
        /// Etiqueta opcional del snapshot
        #[arg(long)]
        label: Option<String>,
    },
    /// Restaura un contenedor a un snapshot previo
    Rollback {
        /// ID del contenedor
        id: i64,
        /// ID específico del snapshot (opcional; usa el último si se omite)
        #[arg(long)]
        snapshot_id: Option<i64>,
    },
    /// Abre la interfaz interactiva de terminal (TUI)
    Tui,
    /// Gestiona secretos cifrados en el Vault (AES-256-GCM)
    Secrets {
        /// Acción: ls | set | rm
        action: String,
        /// Nombre o ID del secreto
        target: Option<String>,
        /// Valor del secreto (solo para 'set')
        value: Option<String>,
    },
    /// Gestiona backups cifrados de volúmenes
    Backup {
        /// Acción: create | ls | restore
        action: String,
        /// Nombre del volumen
        volume: String,
        /// ID del backup (solo para 'restore')
        backup_id: Option<i64>,
    },
    /// Construye una imagen desde un Containerfile local
    Build {
        /// Tag destino (ej. miapp:latest)
        tag: String,
        /// Ruta al Containerfile
        #[arg(long, default_value = "Containerfile")]
        file: String,
        /// Directorio de contexto
        #[arg(long)]
        context: Option<String>,
    },
    /// Gestiona stacks Compose (up)
    Stack {
        /// Acción: up
        action: String,
        /// Nombre del stack
        name: String,
        /// Ruta al archivo compose.yaml
        #[arg(long, default_value = "compose.yaml")]
        file: String,
    },
    /// Construye (si hay Containerfile) y despliega un contenedor en CI/CD
    Deploy {
        /// Nombre del contenedor
        name: String,
        /// Tag de imagen
        #[arg(long)]
        tag: String,
        /// Ruta al Containerfile (opcional)
        #[arg(long)]
        file: Option<String>,
        /// Mapeo de puerto (ej. 8080:80)
        #[arg(long)]
        port: Option<String>,
        /// Modo de red: bridge | host | none
        #[arg(long, default_value = "bridge")]
        network_mode: String,
    },
}

fn api_client(api_key: Option<&str>) -> Client {
    use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
    let mut headers = HeaderMap::new();
    if let Some(key) = api_key.filter(|k| !k.trim().is_empty()) {
        if let Ok(hv) = HeaderValue::from_str(&format!("Bearer {key}")) {
            headers.insert(AUTHORIZATION, hv);
        }
        if let Ok(hv) = HeaderValue::from_str(key) {
            headers.insert("X-API-Key", hv);
        }
    }
    Client::builder()
        .default_headers(headers)
        .build()
        .expect("failed to initialize HTTP client")
}

fn print_json_data(val: &Value) {
    let target = val.get("data").unwrap_or(val);
    println!("{}", serde_json::to_string_pretty(target).unwrap_or_default());
}

fn main() {
    let cli = Cli::parse();
    let base = cli.url.trim_end_matches('/');
    let client = api_client(cli.api_key.as_deref());

    match cli.command {
        Commands::Up { ui, no_ui, addr } => {
            let enable_ui = if ui {
                "true"
            } else if no_ui {
                "false"
            } else {
                "false"
            };
            let mut cmd = Command::new("flowrust");
            cmd.args(["run", "rusticontainer-core/src/main.fr"])
                .env("ENABLE_UI", enable_ui);
            if let Some(a) = addr {
                cmd.env("SERVER_ADDR", a);
            }
            println!(
                "Iniciando RustiContainer (ENABLE_UI={})...",
                enable_ui
            );
            let status = cmd.status().expect("no se pudo ejecutar 'flowrust run'");
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Ps { status } => {
            let mut url = format!("{base}/api/v1/containers?per_page=100");
            if let Some(st) = status {
                url.push_str(&format!("&status={st}"));
            }
            let resp: Value = client
                .get(&url)
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            if let Some(items) = resp.get("data").and_then(|d| d.as_array()) {
                println!("{:<6} {:<22} {:<22} {:<10}", "ID", "NOMBRE", "IMAGEN", "ESTADO");
                for c in items {
                    println!(
                        "{:<6} {:<22} {:<22} {:<10}",
                        c["id"].as_i64().unwrap_or(0),
                        c["name"].as_str().unwrap_or("-"),
                        c["image"].as_str().unwrap_or("-"),
                        c["status"].as_str().unwrap_or("-")
                    );
                }
            } else {
                print_json_data(&resp);
            }
        }
        Commands::Logs { id, live } => {
            let path = if live {
                format!("{base}/api/v1/containers/{id}/logs/live")
            } else {
                format!("{base}/api/v1/containers/{id}/logs?per_page=50")
            };
            let resp: Value = client
                .get(&path)
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            if live {
                if let Some(lines) = resp.get("data").and_then(|d| d.as_array()) {
                    for line in lines {
                        println!("{}", line.as_str().unwrap_or(""));
                    }
                    return;
                }
            }
            print_json_data(&resp);
        }
        Commands::Stop { id } => {
            let resp: Value = client
                .post(format!("{base}/api/v1/containers/{id}/stop"))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            print_json_data(&resp);
        }
        Commands::Rm { id } => {
            let resp = client
                .delete(format!("{base}/api/v1/containers/{id}"))
                .send()
                .expect("error de conexión");
            println!("Contenedor #{id} eliminado (HTTP {})", resp.status());
        }
        Commands::Stats => {
            let resp: Value = client
                .get(format!("{base}/api/v1/system/stats"))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            print_json_data(&resp);
        }
        Commands::Snapshot { id, label } => {
            let resp: Value = client
                .post(format!("{base}/api/v1/containers/{id}/snapshot"))
                .json(&json!({ "label": label }))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            print_json_data(&resp);
        }
        Commands::Rollback { id, snapshot_id } => {
            let resp: Value = client
                .post(format!("{base}/api/v1/containers/{id}/rollback"))
                .json(&json!({ "snapshot_id": snapshot_id }))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            print_json_data(&resp);
        }
        Commands::Tui => {
            if let Err(e) = tui::run_tui(base.to_string(), client) {
                eprintln!("Error TUI: {e}");
                std::process::exit(1);
            }
        }
        Commands::Secrets { action, target, value } => match action.as_str() {
            "ls" => {
                let resp: Value = client
                    .get(format!("{base}/api/v1/secrets?per_page=100"))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            }
            "set" => {
                let name = target.expect("indica el nombre del secreto");
                let val = value.expect("indica el valor del secreto");
                let resp: Value = client
                    .post(format!("{base}/api/v1/secrets"))
                    .json(&json!({ "name": name, "value": val }))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            }
            "rm" => {
                let id = target.expect("indica el ID del secreto");
                let status = client
                    .delete(format!("{base}/api/v1/secrets/{id}"))
                    .send()
                    .expect("error de conexión")
                    .status();
                println!("Secreto eliminado: {status}");
            }
            other => eprintln!("Acción desconocida: {other}. Usa ls | set | rm"),
        },
        Commands::Backup { action, volume, backup_id } => match action.as_str() {
            "ls" => {
                let resp: Value = client
                    .get(format!("{base}/api/v1/volumes/{volume}/backups?per_page=50"))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            }
            "create" => {
                let resp: Value = client
                    .post(format!("{base}/api/v1/volumes/{volume}/backup"))
                    .json(&json!({ "encrypt": true }))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            }
            "restore" => {
                let bid = backup_id.expect("indica el backup_id para restaurar");
                let resp: Value = client
                    .post(format!("{base}/api/v1/volumes/{volume}/restore/{bid}"))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            }
            other => eprintln!("Acción desconocida: {other}. Usa create | ls | restore"),
        },
        Commands::Build { tag, file, context } => {
            let df = std::fs::read_to_string(&file).expect("no se pudo leer Containerfile");
            let resp: Value = client
                .post(format!("{base}/api/v1/images/build"))
                .json(&json!({ "tag": tag, "dockerfile": df, "context_dir": context }))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            print_json_data(&resp);
        }
        Commands::Stack { action, name, file } => {
            if action == "up" {
                let yaml = std::fs::read_to_string(&file).expect("no se pudo leer compose.yaml");
                let resp: Value = client
                    .post(format!("{base}/api/v1/stacks/up"))
                    .json(&json!({ "name": name, "yaml_content": yaml }))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&resp);
            } else {
                eprintln!("Acción de stack no soportada: {action}");
            }
        }
        Commands::Deploy { name, tag, file, port, network_mode } => {
            if let Some(df_path) = file {
                let df = std::fs::read_to_string(&df_path).expect("no se pudo leer Containerfile");
                let _: Value = client
                    .post(format!("{base}/api/v1/images/build"))
                    .json(&json!({ "tag": tag, "dockerfile": df, "context_dir": "." }))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
            }
            let ports_json = port.map(|p| json!([p]).to_string());
            let created: Value = client
                .post(format!("{base}/api/v1/containers"))
                .json(&json!({
                    "name": name,
                    "image": tag,
                    "ports_json": ports_json,
                    "network_mode": network_mode
                }))
                .send()
                .expect("error de conexión")
                .json()
                .expect("JSON inválido");
            let cid = created["data"]["id"].as_i64().unwrap_or(0);
            if cid > 0 {
                let started: Value = client
                    .post(format!("{base}/api/v1/containers/{cid}/start"))
                    .send()
                    .expect("error de conexión")
                    .json()
                    .expect("JSON inválido");
                print_json_data(&started);
            } else {
                print_json_data(&created);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_up_with_ui_and_no_ui() {
        let with_ui = Cli::try_parse_from(["rusticontainer", "up", "--ui"]).unwrap();
        match with_ui.command {
            Commands::Up { ui, no_ui, .. } => {
                assert!(ui);
                assert!(!no_ui);
            }
            _ => panic!("expected Up"),
        }

        let headless = Cli::try_parse_from(["rusticontainer", "up", "--no-ui"]).unwrap();
        match headless.command {
            Commands::Up { ui, no_ui, .. } => {
                assert!(!ui);
                assert!(no_ui);
            }
            _ => panic!("expected Up"),
        }
    }

    #[test]
    fn parses_lifecycle_and_snapshot_commands() {
        let ps = Cli::try_parse_from(["rusticontainer", "ps", "--status", "running"]).unwrap();
        assert!(matches!(ps.command, Commands::Ps { status: Some(_) }));

        let logs = Cli::try_parse_from(["rusticontainer", "logs", "7", "--live"]).unwrap();
        assert!(matches!(logs.command, Commands::Logs { id: 7, live: true }));

        let snap = Cli::try_parse_from(["rusticontainer", "snapshot", "3", "--label", "v1"]).unwrap();
        assert!(matches!(snap.command, Commands::Snapshot { id: 3, label: Some(_) }));

        let rb = Cli::try_parse_from(["rusticontainer", "rollback", "3", "--snapshot-id", "2"]).unwrap();
        assert!(matches!(rb.command, Commands::Rollback { id: 3, snapshot_id: Some(2) }));

        let stop = Cli::try_parse_from(["rusticontainer", "stop", "3"]).unwrap();
        assert!(matches!(stop.command, Commands::Stop { id: 3 }));

        let rm = Cli::try_parse_from(["rusticontainer", "rm", "3"]).unwrap();
        assert!(matches!(rm.command, Commands::Rm { id: 3 }));

        let stats = Cli::try_parse_from(["rusticontainer", "stats"]).unwrap();
        assert!(matches!(stats.command, Commands::Stats));

        let tui_cmd = Cli::try_parse_from(["rusticontainer", "tui"]).unwrap();
        assert!(matches!(tui_cmd.command, Commands::Tui));

        let sec_cmd = Cli::try_parse_from(["rusticontainer", "secrets", "set", "API_KEY", "123"]).unwrap();
        assert!(matches!(sec_cmd.command, Commands::Secrets { .. }));

        let bak_cmd = Cli::try_parse_from(["rusticontainer", "backup", "create", "pgdata"]).unwrap();
        assert!(matches!(bak_cmd.command, Commands::Backup { .. }));

        let dep_cmd = Cli::try_parse_from([
            "rusticontainer", "--api-key", "secret123", "deploy", "web", "--tag", "web:v1", "--port", "8080:80"
        ]).unwrap();
        assert_eq!(dep_cmd.api_key.as_deref(), Some("secret123"));
        assert!(matches!(dep_cmd.command, Commands::Deploy { .. }));
    }
}
