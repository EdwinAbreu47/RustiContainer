pub mod backup;
pub mod builder;
pub mod compose;
pub mod driver;
pub mod exec;
pub mod linux_driver;
pub mod microvm_driver;
pub mod netlink;
pub mod network;
pub mod oci_importer;
pub mod overlay;
pub mod policy;
pub mod registry;
pub mod sandbox_driver;
pub mod scout;
pub mod seccomp;
pub mod signing;
pub mod tls;
pub mod vault;
pub mod vm_driver;
pub mod volumes;

pub use backup::{backup_volume_archive, restore_volume_archive, VolumeBackupResult};
pub use builder::{build_image_from_dockerfile, BuiltImageResult};
pub use compose::{compose_to_k8s_yaml, parse_compose_yaml, ComposeDependency, ComposeServiceSpec};
pub use driver::{ContainerDriver, ContainerRuntimeState, ContainerSpec};
pub use exec::{exec_in_sandbox, ExecResult};
pub use microvm_driver::{
    build_firecracker_config, detect_microvm_capabilities, MicroVmCapabilities, MicroVmDriver,
};
pub use network::{
    allocate_network, list_network_leases, release_network, spawn_internal_dns, NetworkLease,
};
pub use oci_importer::{import_oci_layer, ImportedLayer};
pub use overlay::{mount_overlay, umount_overlay, OverlayLayout};
pub use policy::{
    allow_egress_domain, get_container_policy, is_egress_domain_allowed, list_egress_events,
    record_egress_event, set_container_policy, EgressAuditRecord, RuntimePolicy,
};
pub use tls::{get_acme_challenge, issue_local_tls_cert, store_acme_challenge, TlsCertResult};
pub use vault::{
    cleanup_ephemeral_secrets, vault_decrypt_str, vault_encrypt_str, write_ephemeral_secrets,
};
pub use registry::{
    pull_oci_bundle, pull_oci_image_layers, search_docker_hub_repos, ExtractedOciConfig,
    HubRepoResult, PulledOciBundle,
};
pub use scout::{scan_layer_directory, ScoutFinding, ScoutReport};
pub use signing::{
    generate_ed25519_keypair, sign_sha256_digest, verify_sha256_signature, SigningKeypair,
};

use sandbox_driver::ProcessSandboxDriver;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use sysinfo::{Disks, System};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_usage_percent: f64,
    pub memory_used_mb: i64,
    pub memory_total_mb: i64,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub os_name: String,
    pub driver_mode: String,
}

fn resolve_data_dir() -> PathBuf {
    std::env::var("RUSTICONTAINER_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./data"))
}

pub fn active_driver() -> Box<dyn ContainerDriver> {
    let data_dir = resolve_data_dir();
    let mode = std::env::var("RUSTICONTAINER_DRIVER").unwrap_or_else(|_| "auto".to_string());

    #[cfg(target_os = "linux")]
    if mode == "linux" || mode == "auto" {
        return Box::new(linux_driver::LinuxNativeDriver::new(data_dir));
    }

    if cfg!(target_os = "windows") && mode == "wsl2" {
        return Box::new(vm_driver::VmContainerDriver::wsl2(data_dir));
    }
    if cfg!(target_os = "macos") && mode == "lima" {
        return Box::new(vm_driver::VmContainerDriver::lima(data_dir));
    }

    let _ = mode;
    Box::new(ProcessSandboxDriver::new(data_dir))
}

pub fn driver_start(
    name: String,
    command: String,
    cpu_limit: f64,
    memory_limit_mb: i64,
    env_json: String,
) -> Result<ContainerRuntimeState, String> {
    driver_start_with_layers(name, command, cpu_limit, memory_limit_mb, env_json, Vec::new())
}

pub fn driver_start_with_layers(
    name: String,
    command: String,
    cpu_limit: f64,
    memory_limit_mb: i64,
    env_json: String,
    layer_paths: Vec<String>,
) -> Result<ContainerRuntimeState, String> {
    driver_start_with_options(
        name,
        command,
        cpu_limit,
        memory_limit_mb,
        env_json,
        layer_paths,
        "default".to_string(),
    )
}

pub fn driver_start_with_options(
    name: String,
    command: String,
    cpu_limit: f64,
    memory_limit_mb: i64,
    env_json: String,
    layer_paths: Vec<String>,
    security_profile: String,
) -> Result<ContainerRuntimeState, String> {
    driver_start_full(
        name,
        command,
        cpu_limit,
        memory_limit_mb,
        env_json,
        layer_paths,
        security_profile,
        "[]".to_string(),
    )
}

pub fn driver_start_full(
    name: String,
    command: String,
    cpu_limit: f64,
    memory_limit_mb: i64,
    env_json: String,
    layer_paths: Vec<String>,
    security_profile: String,
    volumes_json: String,
) -> Result<ContainerRuntimeState, String> {
    driver_start_prod(
        name,
        command,
        cpu_limit,
        memory_limit_mb,
        env_json,
        layer_paths,
        security_profile,
        volumes_json,
        "[]".to_string(),
    )
}

pub fn driver_start_prod(
    name: String,
    command: String,
    cpu_limit: f64,
    memory_limit_mb: i64,
    env_json: String,
    layer_paths: Vec<String>,
    security_profile: String,
    volumes_json: String,
    ports_json: String,
) -> Result<ContainerRuntimeState, String> {
    let data_dir = resolve_data_dir();
    if !layer_paths.is_empty() {
        let mut layout = OverlayLayout::for_container(&data_dir, &name, &layer_paths);
        let _ = mount_overlay(&mut layout);
    }
    if let Ok(vols) = serde_json::from_str::<Vec<String>>(&volumes_json) {
        for v in vols {
            let _ = volumes::bind_volume_into_sandbox(&data_dir, &name, &v);
        }
    }
    let mut env_map: std::collections::HashMap<String, String> =
        serde_json::from_str(&env_json).unwrap_or_default();
    if !volumes_json.trim().is_empty() && volumes_json.trim() != "[]" {
        env_map.insert("RUSTICONTAINER_VOLUMES_JSON".to_string(), volumes_json);
    }
    if !ports_json.trim().is_empty() && ports_json.trim() != "[]" {
        env_map.insert("RUSTICONTAINER_PORTS_JSON".to_string(), ports_json);
    }
    let merged_env = serde_json::to_string(&env_map).unwrap_or(env_json);

    let net_mode = network::resolve_network_mode(&merged_env);
    if net_mode == "bridge" {
        let _ = allocate_network(&name);
    }
    let spec = ContainerSpec {
        name,
        command,
        cpu_limit,
        memory_limit_mb,
        rootfs_path: None,
        layer_paths,
        env_json: merged_env,
        security_profile,
    };
    active_driver().start(&spec)
}

pub fn driver_is_pid_alive(pid: i64) -> bool {
    if pid <= 0 {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        let stat_path = format!("/proc/{pid}/stat");
        if let Ok(raw) = std::fs::read_to_string(&stat_path) {
            if let Some(rparen) = raw.rfind(')') {
                let state = raw[rparen + 1..].trim().chars().next().unwrap_or('Z');
                return state != 'Z' && state != 'X';
            }
            return true;
        }
        return false;
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut sys = System::new();
        let spid = sysinfo::Pid::from_u32(pid as u32);
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[spid]), true);
        sys.process(spid).is_some()
    }
}

pub fn driver_stop(name: String) -> Result<(), String> {
    release_network(&name);
    active_driver().stop(&name)
}

pub fn network_allocate_stack(
    container_name: String,
    stack_name: String,
    service_alias: String,
) -> Result<NetworkLease, String> {
    network::allocate_network_in_stack(&container_name, &stack_name, &service_alias)
}

pub fn wait_service_healthy(
    container_name: String,
    health_cmd: Option<String>,
    interval_secs: i64,
    retries: i64,
) -> bool {
    let Some(cmd) = health_cmd.filter(|c| !c.trim().is_empty()) else {
        return active_driver()
            .status(&container_name)
            .map(|s| s.running)
            .unwrap_or(false);
    };
    let tries = retries.max(1) as usize;
    let wait_ms = ((interval_secs.max(1) as u64) * 1000).min(3000);
    for _ in 0..tries {
        let pid = active_driver().status(&container_name).map(|s| s.pid).unwrap_or(0);
        if let Ok(res) = exec::exec_in_sandbox(&resolve_data_dir(), &container_name, pid, &cmd) {
            if res.exit_code == 0 {
                return true;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(wait_ms));
    }
    false
}

pub fn network_list_hosts() -> Vec<NetworkLease> {
    list_network_leases()
}

pub fn start_internal_dns_server(bind_addr: String) -> Result<u16, String> {
    spawn_internal_dns(&bind_addr)
}

pub fn pull_oci_image(reference: String) -> Result<Vec<ImportedLayer>, String> {
    let data_dir = resolve_data_dir();
    std::thread::spawn(move || pull_oci_image_layers(&data_dir, &reference))
        .join()
        .map_err(|_| "pull thread panicked".to_string())?
}

pub fn pull_oci_image_bundle(reference: String) -> Result<PulledOciBundle, String> {
    let data_dir = resolve_data_dir();
    std::thread::spawn(move || pull_oci_bundle(&data_dir, &reference))
        .join()
        .map_err(|_| "pull bundle thread panicked".to_string())?
}

pub fn save_and_import_oci_bytes(
    tag: String,
    filename: String,
    data: Vec<u8>,
) -> Result<ImportedLayer, String> {
    let data_dir = resolve_data_dir();
    let tmp_dir = data_dir.join("tmp_uploads");
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("mkdir tmp_uploads: {e}"))?;
    let safe_name = filename.replace(['/', '\\', ':', '*'], "_");
    let tmp_path = tmp_dir.join(safe_name);
    std::fs::write(&tmp_path, &data).map_err(|e| format!("write upload: {e}"))?;
    let res = import_oci_layer(&data_dir, &tag, &tmp_path);
    let _ = std::fs::remove_file(&tmp_path);
    res
}

pub fn volume_create(name: String) -> Result<String, String> {
    let data_dir = resolve_data_dir();
    let dir = volumes::ensure_volume_dir(&data_dir, &name)?;
    Ok(dir.to_string_lossy().to_string())
}

pub fn volume_delete(name: String) -> Result<(), String> {
    let data_dir = resolve_data_dir();
    volumes::remove_volume_dir(&data_dir, &name)
}

pub fn build_dockerfile_image(
    tag: String,
    dockerfile: String,
    context_dir: Option<String>,
) -> Result<BuiltImageResult, String> {
    let data_dir = resolve_data_dir();
    let ctx = context_dir.map(PathBuf::from);
    build_image_from_dockerfile(&data_dir, &tag, &dockerfile, ctx.as_deref())
}

pub fn build_dockerfile_image_with_base(
    tag: String,
    dockerfile: String,
    context_dir: Option<String>,
    base_layer_paths: Vec<String>,
) -> Result<BuiltImageResult, String> {
    let data_dir = resolve_data_dir();
    let ctx = context_dir.map(PathBuf::from);
    builder::build_image_from_dockerfile_with_base(
        &data_dir,
        &tag,
        &dockerfile,
        ctx.as_deref(),
        &base_layer_paths,
    )
}

pub fn export_oci_image_bytes(tag: String, layer_paths: Vec<String>) -> Result<Vec<u8>, String> {
    oci_importer::export_oci_archive_bytes(&tag, &layer_paths)
}

pub fn prometheus_container_line(name: String, image: String, is_running: bool, pid: i64) -> String {
    let rt = active_driver().status(&name);
    let (cpu, mem_bytes) = match rt {
        Ok(s) => (s.cpu_percent, (s.memory_mb * 1048576.0).round() as i64),
        Err(_) => (0.0, 0),
    };
    let run_val = if is_running { 1 } else { 0 };
    format!(
        "rusticontainer_container_running{{name=\"{name}\",image=\"{image}\"}} {run_val}\n\
         rusticontainer_container_cpu_percent{{name=\"{name}\"}} {cpu:.2}\n\
         rusticontainer_container_memory_bytes{{name=\"{name}\"}} {mem_bytes}\n\
         rusticontainer_container_pid{{name=\"{name}\"}} {pid}\n"
    )
}

pub fn exec_container_command(name: String, command: String) -> Result<ExecResult, String> {
    let data_dir = resolve_data_dir();
    let pid = active_driver().status(&name).map(|s| s.pid).unwrap_or(0);
    exec_in_sandbox(&data_dir, &name, pid, &command)
}

pub fn parse_compose_services(yaml_raw: String) -> Result<Vec<ComposeServiceSpec>, String> {
    parse_compose_yaml(&yaml_raw)
}

pub fn export_compose_to_k8s(stack_name: String, yaml_raw: String) -> Result<String, String> {
    compose_to_k8s_yaml(&stack_name, &yaml_raw)
}

pub fn scout_scan_layer(local_path: String) -> Result<ScoutReport, String> {
    scan_layer_directory(PathBuf::from(local_path).as_path())
}

pub fn hub_search_images(query: String) -> Result<Vec<HubRepoResult>, String> {
    std::thread::spawn(move || search_docker_hub_repos(&query))
        .join()
        .map_err(|_| "hub search thread panicked".to_string())?
}

pub fn microvm_capabilities() -> MicroVmCapabilities {
    detect_microvm_capabilities()
}

pub fn signing_generate_keypair() -> SigningKeypair {
    generate_ed25519_keypair()
}

pub fn signing_sign_digest(digest: String, secret_key_hex: String) -> Result<String, String> {
    sign_sha256_digest(&digest, &secret_key_hex)
}

pub fn signing_verify_digest(
    digest: String,
    signature_hex: String,
    public_key_hex: String,
) -> Result<bool, String> {
    verify_sha256_signature(&digest, &signature_hex, &public_key_hex)
}

pub fn policy_apply_json(container_name: String, policy_json: String) -> Result<(), String> {
    let pol: RuntimePolicy =
        serde_json::from_str(&policy_json).map_err(|e| format!("invalid policy json: {e}"))?;
    set_container_policy(&container_name, pol);
    Ok(())
}

pub fn policy_check_egress(container_name: String, domain: String) -> bool {
    is_egress_domain_allowed(&container_name, &domain)
}

pub fn policy_allow_egress(container_name: String, domain: String) -> String {
    let pol = allow_egress_domain(&container_name, &domain);
    serde_json::to_string(&pol).unwrap_or_else(|_| "{}".to_string())
}

pub fn policy_egress_events(container_name: String) -> Vec<EgressAuditRecord> {
    list_egress_events(&container_name)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultCipherPair {
    pub ciphertext_hex: String,
    pub nonce_hex: String,
}

pub fn vault_encrypt_secret(master_key: String, plaintext: String) -> Result<VaultCipherPair, String> {
    let (ciphertext_hex, nonce_hex) = vault_encrypt_str(&master_key, &plaintext)?;
    Ok(VaultCipherPair {
        ciphertext_hex,
        nonce_hex,
    })
}

pub fn vault_decrypt_secret(
    master_key: String,
    ciphertext_hex: String,
    nonce_hex: String,
) -> Result<String, String> {
    vault_decrypt_str(&master_key, &ciphertext_hex, &nonce_hex)
}

pub fn vault_stage_runtime_secrets(
    container_id: String,
    secrets_json: String,
) -> Result<String, String> {
    let pairs: Vec<(String, String)> =
        serde_json::from_str(&secrets_json).map_err(|e| format!("secrets json error: {e}"))?;
    write_ephemeral_secrets(&resolve_data_dir(), &container_id, &pairs)
}

pub fn vault_cleanup_runtime_secrets(container_id: String) {
    cleanup_ephemeral_secrets(&resolve_data_dir(), &container_id);
}

pub fn volume_backup_create(
    volume_name: String,
    encrypt_key: String,
    timestamp_tag: String,
) -> Result<VolumeBackupResult, String> {
    let key_opt = if encrypt_key.trim().is_empty() {
        None
    } else {
        Some(encrypt_key.as_str())
    };
    backup_volume_archive(&resolve_data_dir(), &volume_name, key_opt, &timestamp_tag)
}

pub fn volume_backup_restore(
    volume_name: String,
    archive_path: String,
    decrypt_key: String,
) -> Result<(), String> {
    let key_opt = if decrypt_key.trim().is_empty() {
        None
    } else {
        Some(decrypt_key.as_str())
    };
    restore_volume_archive(
        &resolve_data_dir(),
        &volume_name,
        std::path::Path::new(&archive_path),
        key_opt,
    )
}

pub fn proxy_issue_tls_cert(domain: String) -> Result<TlsCertResult, String> {
    issue_local_tls_cert(&resolve_data_dir(), &domain)
}

pub fn proxy_store_acme_token(token: String, key_auth: String) {
    store_acme_challenge(&token, &key_auth);
}

pub fn proxy_get_acme_token(token: String) -> String {
    get_acme_challenge(&token).unwrap_or_default()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyResponse {
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

pub fn resolve_container_proxy_host(container_name: String) -> String {
    if cfg!(target_os = "linux") {
        list_network_leases()
            .into_iter()
            .find(|l| l.container_name == container_name)
            .map(|l| l.ip_address)
            .unwrap_or_else(|| "127.0.0.1".to_string())
    } else {
        "127.0.0.1".to_string()
    }
}

pub fn proxy_forward_http(
    method: String,
    target_host: String,
    target_port: i64,
    path: String,
    body: String,
) -> Result<ProxyResponse, String> {
    std::thread::spawn(move || {
        let clean_path = if path.starts_with('/') {
            path
        } else {
            format!("/{path}")
        };
        let url = format!("http://{target_host}:{target_port}{clean_path}");
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(|e| format!("proxy client: {e}"))?;

        let req = match method.to_ascii_uppercase().as_str() {
            "POST" => client.post(&url).body(body),
            "PUT" => client.put(&url).body(body),
            "DELETE" => client.delete(&url),
            _ => client.get(&url),
        };

        let resp = req.send().map_err(|e| format!("proxy upstream error: {e}"))?;
        let status = resp.status().as_u16();
        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("text/plain; charset=utf-8")
            .to_string();
        let text = resp.text().unwrap_or_default();

        Ok(ProxyResponse {
            status,
            content_type,
            body: text,
        })
    })
    .join()
    .map_err(|_| "proxy thread panicked".to_string())?
}

pub fn driver_status(name: String) -> Result<ContainerRuntimeState, String> {
    active_driver().status(&name)
}

pub fn driver_read_logs(name: String, tail: i64) -> Result<Vec<String>, String> {
    let count = tail.max(1) as usize;
    active_driver().read_logs(&name, count)
}

pub fn import_oci_archive(tag: String, archive_path: String) -> Result<ImportedLayer, String> {
    let data_dir = resolve_data_dir();
    import_oci_layer(&data_dir, &tag, PathBuf::from(archive_path).as_path())
}

pub fn is_ui_enabled() -> bool {
    std::env::var("ENABLE_UI")
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(false)
}

pub fn ui_index_html() -> String {
    include_str!("../../ui-web/index.html").to_string()
}

pub fn ui_styles_css() -> String {
    include_str!("../../ui-web/styles.css").to_string()
}

pub fn ui_app_js() -> String {
    include_str!("../../ui-web/app.js").to_string()
}

pub fn ui_i18n_js() -> String {
    include_str!("../../ui-web/i18n.js").to_string()
}

pub fn ui_logo_png() -> Vec<u8> {
    include_bytes!("../../ui-web/logo-light.png").to_vec()
}

pub fn ui_logo_light_png() -> Vec<u8> {
    include_bytes!("../../ui-web/logo-light.png").to_vec()
}

pub fn ui_logo_dark_png() -> Vec<u8> {
    include_bytes!("../../ui-web/logo-dark.png").to_vec()
}

/// Recolecta métricas básicas de CPU, RAM y disco del host.
pub fn collect_system_metrics() -> SystemMetrics {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpu_usage_percent = sys.global_cpu_usage() as f64;
    let memory_used_mb = (sys.used_memory() / (1024 * 1024)) as i64;
    let memory_total_mb = (sys.total_memory() / (1024 * 1024)) as i64;

    let disks = Disks::new_with_refreshed_list();
    let mut total_bytes: u64 = 0;
    let mut avail_bytes: u64 = 0;
    for disk in disks.list() {
        total_bytes = total_bytes.saturating_add(disk.total_space());
        avail_bytes = avail_bytes.saturating_add(disk.available_space());
    }
    let used_bytes = total_bytes.saturating_sub(avail_bytes);
    let bytes_per_gb = 1024.0 * 1024.0 * 1024.0;

    SystemMetrics {
        cpu_usage_percent,
        memory_used_mb,
        memory_total_mb,
        disk_used_gb: used_bytes as f64 / bytes_per_gb,
        disk_total_gb: total_bytes as f64 / bytes_per_gb,
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        driver_mode: active_driver().mode_name().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn sandbox_driver_runs_captures_logs_and_stops() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_sandbox");
        let _ = fs::remove_dir_all(&tmp);
        let drv = ProcessSandboxDriver::new(tmp.clone());

        let cmd = if cfg!(target_os = "windows") {
            "echo hello-sandbox && ping -n 2 127.0.0.1 > nul".to_string()
        } else {
            "echo hello-sandbox && sleep 1".to_string()
        };

        let spec = ContainerSpec {
            name: "test-box".to_string(),
            command: cmd,
            cpu_limit: 0.5,
            memory_limit_mb: 64,
            rootfs_path: None,
            layer_paths: Vec::new(),
            env_json: "{}".to_string(),
            security_profile: "default".to_string(),
        };

        let st = drv.start(&spec).expect("start sandbox");
        assert!(st.running);
        assert!(st.pid > 0);

        thread::sleep(Duration::from_millis(250));
        let logs = drv.read_logs("test-box", 10).expect("read logs");
        assert!(logs.iter().any(|l| l.contains("hello-sandbox")));

        drv.stop("test-box").expect("stop sandbox");
        let after = drv.status("test-box").expect("status after stop");
        assert!(!after.running);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn oci_importer_extracts_and_deduplicates_by_sha256() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_oci");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let tar_path = tmp.join("sample.tar");
        {
            let file = fs::File::create(&tar_path).unwrap();
            let mut builder = tar::Builder::new(file);
            let data = b"#!/bin/sh\necho ok\n";
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append_data(&mut header, "bin/hello.sh", &data[..]).unwrap();
            builder.finish().unwrap();
        }

        let first = import_oci_layer(&tmp, "alpine:test", &tar_path).expect("first import");
        assert!(!first.deduplicated);
        assert!(first.digest.starts_with("sha256:"));
        assert!(PathBuf::from(&first.local_path).join("bin/hello.sh").exists());

        let second = import_oci_layer(&tmp, "alpine:test", &tar_path).expect("second import");
        assert!(second.deduplicated);
        assert_eq!(first.digest, second.digest);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn embedded_ui_assets_are_non_empty() {
        assert!(ui_index_html().contains("RustiContainer"));
        assert!(ui_styles_css().contains("--bg"));
        assert!(ui_app_js().contains("/api/v1/containers"));
        assert!(ui_logo_png().len() > 100);
    }

    #[test]
    fn overlay_layout_prepares_upper_work_merged_dirs() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_overlay");
        let _ = fs::remove_dir_all(&tmp);
        let layer_dir = tmp.join("layer1");
        fs::create_dir_all(&layer_dir).unwrap();

        let mut layout = OverlayLayout::for_container(
            &tmp,
            "ov-box",
            &[layer_dir.to_string_lossy().to_string()],
        );
        let merged = mount_overlay(&mut layout).expect("mount overlay");
        assert!(merged.exists());
        assert!(layout.upper_dir.exists());
        assert!(layout.work_dir.exists());
        umount_overlay(&mut layout).expect("umount overlay");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn ipam_and_internal_dns_resolve_container_hostname() {
        let lease = allocate_network("dns-demo").expect("allocate ip");
        assert!(lease.ip_address.starts_with("10.47."));
        assert_eq!(lease.hostname, "dns-demo.rusticontainer.local");

        let port = spawn_internal_dns("127.0.0.1:0").expect("spawn dns");
        let client = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        client.set_read_timeout(Some(Duration::from_secs(2))).unwrap();

        // Build minimal DNS query for dns-demo.rusticontainer.local (A record)
        let mut pkt = vec![
            0x12, 0x34, // ID
            0x01, 0x00, // RD=1
            0x00, 0x01, // QDCOUNT=1
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ];
        for label in ["dns-demo", "rusticontainer", "local"] {
            pkt.push(label.len() as u8);
            pkt.extend_from_slice(label.as_bytes());
        }
        pkt.push(0x00);
        pkt.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // TYPE A, CLASS IN

        client.send_to(&pkt, format!("127.0.0.1:{port}")).unwrap();
        let mut resp = [0u8; 512];
        let (n, _) = client.recv_from(&mut resp).unwrap();
        assert!(n >= 12);
        assert_eq!(resp[0], 0x12);
        assert_eq!(resp[1], 0x34);
        assert_eq!(resp[7], 1); // ANCOUNT == 1

        let expected_ip: std::net::Ipv4Addr = lease.ip_address.parse().unwrap();
        assert_eq!(&resp[n - 4..n], &expected_ip.octets());

        release_network("dns-demo");
    }

    #[test]
    fn oci_reference_and_bearer_challenge_parse_correctly() {
        let r1 = registry::OciReference::parse("alpine:latest");
        assert_eq!(r1.registry, "registry-1.docker.io");
        assert_eq!(r1.repository, "library/alpine");
        assert_eq!(r1.tag, "latest");

        let r2 = registry::OciReference::parse("ghcr.io/org/app:v2");
        assert_eq!(r2.registry, "ghcr.io");
        assert_eq!(r2.repository, "org/app");
        assert_eq!(r2.tag, "v2");

        let hdr = "Bearer realm=\"https://auth.docker.io/token\",service=\"registry.docker.io\",scope=\"repository:library/alpine:pull\"";
        let (realm, svc, scope) = registry::parse_bearer_challenge(hdr).unwrap();
        assert_eq!(realm, "https://auth.docker.io/token");
        assert_eq!(svc, "registry.docker.io");
        assert_eq!(scope, "repository:library/alpine:pull");
    }

    #[test]
    fn seccomp_bpf_program_encodes_blocked_syscalls() {
        let blocked = seccomp::blocked_syscalls_x86_64();
        let prog = seccomp::build_seccomp_bpf_program(blocked);
        // 1 load + N jumps + 2 ret
        assert_eq!(prog.len(), blocked.len() + 3);
        assert_eq!(prog.last().unwrap().k, 0x0005_0001);
    }

    #[test]
    fn proxy_forward_http_relays_to_upstream() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port() as i64;
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let resp = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\n\r\n{\"ok\":true}";
                let _ = stream.write_all(resp.as_bytes());
            }
        });

        let res = proxy_forward_http(
            "GET".to_string(),
            "127.0.0.1".to_string(),
            port,
            "/ping".to_string(),
            "".to_string(),
        )
        .expect("proxy forward");
        assert_eq!(res.status, 200);
        assert_eq!(res.body, "{\"ok\":true}");
    }

    #[test]
    fn oci_config_blob_parses_entrypoint_cmd_env_and_ports() {
        let raw = r#"{
            "config": {
                "Entrypoint": ["/docker-entrypoint.sh"],
                "Cmd": ["nginx", "-g", "daemon off;"],
                "Env": ["PATH=/usr/local/sbin:/usr/bin", "NGINX_VERSION=1.27"],
                "WorkingDir": "/usr/share/nginx/html",
                "ExposedPorts": { "80/tcp": {} }
            }
        }"#;
        let cfg = registry::parse_oci_config_json(raw).expect("parse oci config");
        assert_eq!(cfg.default_command, "/docker-entrypoint.sh nginx -g daemon off;");
        assert!(cfg.default_env_json.contains("NGINX_VERSION"));
        assert_eq!(cfg.working_dir, "/usr/share/nginx/html");
        assert!(cfg.exposed_ports_json.contains("80/tcp"));
    }

    #[test]
    fn windows_to_wsl_path_translates_drive_letters() {
        assert_eq!(
            vm_driver::windows_to_wsl_path(r"E:\Sistemas\RustiContainer\data"),
            "/mnt/e/Sistemas/RustiContainer/data"
        );
    }

    #[test]
    fn oci_importer_handles_safe_symlinks_and_whiteouts() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_symlinks_wh");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let tar_path = tmp.join("layer.tar");
        {
            let file = fs::File::create(&tar_path).unwrap();
            let mut builder = tar::Builder::new(file);

            let mut sym = tar::Header::new_gnu();
            sym.set_entry_type(tar::EntryType::Symlink);
            sym.set_size(0);
            sym.set_mode(0o777);
            builder.append_link(&mut sym, "bin/sh", "/bin/busybox").unwrap();

            let mut wh = tar::Header::new_gnu();
            wh.set_size(0);
            wh.set_mode(0o644);
            wh.set_cksum();
            builder.append_data(&mut wh, "etc/.wh.oldfile", &[][..]).unwrap();

            builder.finish().unwrap();
        }

        let imported = import_oci_layer(&tmp, "alpine:sym", &tar_path).expect("import with symlink/wh");
        let layer_root = PathBuf::from(&imported.local_path);
        assert!(fs::symlink_metadata(layer_root.join("bin/sh")).is_ok());
        assert!(layer_root.join("etc/.rusticontainer_whiteouts").exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn seccomp_relaxed_profile_has_fewer_blocked_syscalls() {
        assert!(seccomp::blocked_syscalls_relaxed_x86_64().len() < seccomp::blocked_syscalls_x86_64().len());
    }

    #[test]
    fn volume_create_bind_and_delete_works() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_vols");
        let _ = fs::remove_dir_all(&tmp);
        let dir = volumes::ensure_volume_dir(&tmp, "pgdata").expect("create vol");
        assert!(dir.exists());
        volumes::bind_volume_into_sandbox(&tmp, "db-1", "pgdata:/var/lib/pg").expect("bind");
        assert!(tmp.join("sandboxes/db-1/mounts/var/lib/pg").exists());
        volumes::remove_volume_dir(&tmp, "pgdata").expect("delete vol");
        assert!(!dir.exists());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn dockerfile_builder_creates_layer_and_config() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_builder");
        let _ = fs::remove_dir_all(&tmp);
        let df = "FROM alpine:latest\nWORKDIR /app\nENV PORT=8080\nEXPOSE 8080\nRUN echo built > marker.txt\nCMD [\"/app/server\"]\n";
        let res = build_image_from_dockerfile(&tmp, "custom:v1", df, None).expect("build df");
        assert_eq!(res.config.working_dir, "/app");
        assert_eq!(res.config.default_command, "/app/server");
        assert!(res.config.default_env_json.contains("8080"));
        assert!(PathBuf::from(&res.layer.local_path).join("marker.txt").exists());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn exec_in_sandbox_runs_command_and_captures_stdout() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_exec");
        let _ = fs::remove_dir_all(&tmp);
        let res = exec_in_sandbox(&tmp, "exec-box", 0, "echo hello-exec").expect("exec");
        assert_eq!(res.exit_code, 0);
        assert!(res.stdout.contains("hello-exec"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn compose_yaml_parses_services_correctly() {
        let yaml = r#"
services:
  web:
    image: nginx:alpine
    ports:
      - "8080:80"
    volumes:
      - "webdata:/usr/share/nginx/html"
    cpus: 1.0
    mem_limit_mb: 256
  cache:
    image: redis:alpine
    environment:
      - REDIS_MODE=fast
"#;
        let svcs = parse_compose_yaml(yaml).expect("parse compose");
        assert_eq!(svcs.len(), 2);
        assert_eq!(svcs[0].name, "cache");
        assert_eq!(svcs[1].name, "web");
        assert!(svcs[1].volumes_json.contains("webdata"));

        let k8s = compose_to_k8s_yaml("demo", yaml).expect("k8s export");
        assert!(k8s.contains("kind: Deployment"));
        assert!(k8s.contains("kind: Service"));
        assert!(k8s.contains("demo-web"));
    }

    #[test]
    fn scout_scans_layer_and_detects_exposed_secrets() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_scout");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("etc")).unwrap();
        fs::write(tmp.join("etc/os-release"), "PRETTY_NAME=\"Alpine Linux v3.20\"\n").unwrap();
        fs::write(tmp.join(".env"), "SECRET=123\n").unwrap();

        let report = scan_layer_directory(&tmp).expect("scout scan");
        assert_eq!(report.os_release, "Alpine Linux v3.20");
        assert_eq!(report.risk_score, "HIGH");
        assert!(!report.findings.is_empty());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn ed25519_signing_and_verification_roundtrip() {
        let kp = generate_ed25519_keypair();
        let digest = "sha256:abcdef1234567890";
        let sig = sign_sha256_digest(digest, &kp.secret_key_hex).expect("sign");
        assert!(verify_sha256_signature(digest, &sig, &kp.public_key_hex).expect("verify"));
        assert!(!verify_sha256_signature("sha256:tampered", &sig, &kp.public_key_hex).expect("tampered"));
    }

    #[test]
    fn runtime_policy_enforces_egress_allowlist() {
        let pol = RuntimePolicy {
            allowed_egress_domains: vec!["api.anthropic.com".to_string(), "github.com".to_string()],
            read_only_rootfs: true,
            max_pids: 64,
            allow_exec: true,
        };
        set_container_policy("agent-1", pol);
        assert!(is_egress_domain_allowed("agent-1", "api.anthropic.com"));
        assert!(is_egress_domain_allowed("agent-1", "raw.github.com"));
        assert!(!is_egress_domain_allowed("agent-1", "evil.example.com"));
    }

    #[test]
    fn firecracker_config_builds_valid_machine_spec() {
        let spec = ContainerSpec {
            name: "vm-agent".to_string(),
            command: "/bin/sh".to_string(),
            cpu_limit: 1.5,
            memory_limit_mb: 256,
            rootfs_path: None,
            layer_paths: Vec::new(),
            env_json: "{}".to_string(),
            security_profile: "default".to_string(),
        };
        let cfg = build_firecracker_config(&spec, "/tmp/rootfs.ext4");
        assert_eq!(cfg["machine-config"]["vcpu_count"], 2);
        assert_eq!(cfg["machine-config"]["mem_size_mib"], 256);
    }

    #[test]
    fn vault_encrypt_decrypt_roundtrip_works() {
        let pair = vault_encrypt_str("master-secret-key", "super-api-token-123").expect("enc");
        assert_ne!(pair.0, "super-api-token-123");
        let plain = vault_decrypt_str("master-secret-key", &pair.0, &pair.1).expect("dec");
        assert_eq!(plain, "super-api-token-123");
        assert!(vault_decrypt_str("wrong-key", &pair.0, &pair.1).is_err());
    }

    #[test]
    fn volume_backup_and_restore_encrypted_roundtrip() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_backup_enc");
        let _ = std::fs::remove_dir_all(&tmp);
        let vol_dir = tmp.join("volumes").join("pgdata");
        std::fs::create_dir_all(&vol_dir).unwrap();
        std::fs::write(vol_dir.join("state.txt"), b"important-db-row").unwrap();

        let bak = backup_volume_archive(&tmp, "pgdata", Some("bak-key-1"), "20261225")
            .expect("backup");
        assert!(bak.encrypted);
        assert!(bak.size_bytes > 0);

        std::fs::write(vol_dir.join("state.txt"), b"corrupted").unwrap();
        restore_volume_archive(&tmp, "pgdata", std::path::Path::new(&bak.archive_path), Some("bak-key-1"))
            .expect("restore");
        let restored = std::fs::read_to_string(vol_dir.join("state.txt")).unwrap();
        assert_eq!(restored, "important-db-row");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn tls_cert_generation_and_acme_challenge_work() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_tls");
        let _ = std::fs::remove_dir_all(&tmp);
        let cert = issue_local_tls_cert(&tmp, "api.rusticontainer.local").expect("cert");
        assert!(std::path::Path::new(&cert.cert_path).exists());
        assert!(std::path::Path::new(&cert.key_path).exists());
        store_acme_challenge("tok-123", "tok-123.thumbprint");
        assert_eq!(get_acme_challenge("tok-123").as_deref(), Some("tok-123.thumbprint"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolve_network_mode_supports_host_none_and_bridge() {
        assert_eq!(network::resolve_network_mode("{}"), "bridge");
        assert_eq!(
            network::resolve_network_mode(r#"{"RUSTICONTAINER_NETWORK_MODE":"host"}"#),
            "host"
        );
        assert_eq!(
            network::resolve_network_mode(r#"{"RUSTICONTAINER_NETWORK_MODE":"none"}"#),
            "none"
        );
    }

    #[test]
    fn multistage_dockerfile_copies_artifacts_between_stages() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_multistage_df");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let df = r#"
FROM alpine:latest AS builder
RUN mkdir dist && echo ok > dist/app.txt

FROM scratch
WORKDIR /app
COPY --from=builder dist /app/dist
ENV APP_ENV=prod
EXPOSE 8080
CMD ["/app/dist/app.txt"]
"#;
        let res = build_image_from_dockerfile(&tmp, "loandcp47:multistage", df, None)
            .expect("multistage build");
        assert_eq!(res.config.working_dir, "/app");
        assert!(res.steps_executed >= 2);
        let copied = std::path::Path::new(&res.layer.local_path)
            .join("app")
            .join("dist")
            .join("app.txt");
        assert!(copied.exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn shell_words_and_port_mappings_parse_cleanly() {
        let args = driver::split_command_shell("nginx -g 'daemon off;'");
        assert_eq!(args, vec!["nginx", "-g", "daemon off;"]);

        let sh_args = driver::split_command_shell("/bin/sh -c 'echo hello world'");
        assert_eq!(sh_args, vec!["/bin/sh", "-c", "echo hello world"]);

        let ports = driver::parse_port_mappings(r#"["18089:8089","8080:80/tcp"]"#);
        assert_eq!(ports, vec![(18089, 8089), (8080, 80)]);

        assert!(driver_is_pid_alive(std::process::id() as i64));
        assert!(!driver_is_pid_alive(0));
    }

    #[test]
    fn stack_dns_isolation_and_compose_health_k8s_work() {
        let l_a = network::allocate_network_in_stack("stA-api", "stA", "api").unwrap();
        let l_b = network::allocate_network_in_stack("stB-api", "stB", "api").unwrap();
        assert_ne!(l_a.subnet, l_b.subnet);

        let ip_a = l_a.ip_address.parse::<std::net::Ipv4Addr>().unwrap();
        let ip_b = l_b.ip_address.parse::<std::net::Ipv4Addr>().unwrap();
        assert_eq!(network::resolve_dns_name_for_source("api", Some(ip_a)), Some(ip_a));
        assert_eq!(network::resolve_dns_name_for_source("api", Some(ip_b)), Some(ip_b));

        let compose_yaml = r#"
services:
  frontend:
    image: nginx:alpine
    depends_on:
      backend:
        condition: service_healthy
  backend:
    image: alpine:latest
    environment:
      APP_PORT: "8080"
      DB_PASSWORD: "secret"
    healthcheck:
      test: ["CMD-SHELL", "echo ok"]
      interval: 2s
      retries: 3
"#;
        let svcs = parse_compose_yaml(compose_yaml).unwrap();
        assert_eq!(svcs[0].name, "backend");
        assert_eq!(svcs[1].name, "frontend");
        assert_eq!(svcs[0].healthcheck_cmd.as_deref(), Some("echo ok"));

        let k8s = compose_to_k8s_yaml("demo", compose_yaml).unwrap();
        assert!(k8s.contains("kind: ConfigMap"));
        assert!(k8s.contains("kind: Secret"));
        assert!(k8s.contains("readinessProbe:"));
    }

    #[test]
    fn oci_export_archive_contains_manifest_and_layout() {
        let tmp = std::env::temp_dir().join("rusticontainer_test_oci_export");
        let _ = std::fs::remove_dir_all(&tmp);
        let layer_dir = tmp.join("layer0");
        std::fs::create_dir_all(&layer_dir).unwrap();
        std::fs::write(layer_dir.join("hello.txt"), b"oci-data").unwrap();

        let bytes = oci_importer::export_oci_archive_bytes(
            "demo:v1",
            &[layer_dir.to_string_lossy().to_string()],
        )
        .expect("export oci");
        assert!(bytes.len() > 100);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
