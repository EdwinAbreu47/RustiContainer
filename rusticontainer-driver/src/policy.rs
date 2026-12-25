use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimePolicy {
    pub allowed_egress_domains: Vec<String>,
    pub read_only_rootfs: bool,
    pub max_pids: i64,
    pub allow_exec: bool,
}

impl Default for RuntimePolicy {
    fn default() -> Self {
        Self {
            allowed_egress_domains: Vec::new(),
            read_only_rootfs: false,
            max_pids: 128,
            allow_exec: true,
        }
    }
}

static CONTAINER_POLICIES: Lazy<Mutex<HashMap<String, RuntimePolicy>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EgressAuditRecord {
    pub container_name: String,
    pub destination_host: String,
    pub port: u16,
    pub action: String,
}

static EGRESS_EVENTS: Lazy<Mutex<Vec<EgressAuditRecord>>> = Lazy::new(|| Mutex::new(Vec::new()));

pub fn set_container_policy(container_name: &str, policy: RuntimePolicy) {
    if let Ok(mut guard) = CONTAINER_POLICIES.lock() {
        guard.insert(container_name.to_string(), policy);
    }
}

pub fn get_container_policy(container_name: &str) -> RuntimePolicy {
    CONTAINER_POLICIES
        .lock()
        .ok()
        .and_then(|g| g.get(container_name).cloned())
        .unwrap_or_default()
}

pub fn allow_egress_domain(container_name: &str, domain: &str) -> RuntimePolicy {
    let mut pol = get_container_policy(container_name);
    let clean = domain.trim().to_ascii_lowercase();
    if !clean.is_empty() && !pol.allowed_egress_domains.iter().any(|d| d.eq_ignore_ascii_case(&clean)) {
        pol.allowed_egress_domains.push(clean);
    }
    set_container_policy(container_name, pol.clone());
    pol
}

pub fn record_egress_event(container_name: &str, destination_host: &str, port: u16, allowed: bool) {
    if let Ok(mut guard) = EGRESS_EVENTS.lock() {
        guard.push(EgressAuditRecord {
            container_name: container_name.to_string(),
            destination_host: destination_host.to_string(),
            port,
            action: if allowed { "allowed" } else { "blocked" }.to_string(),
        });
        if guard.len() > 250 {
            let drain = guard.len() - 250;
            guard.drain(0..drain);
        }
    }
}

pub fn list_egress_events(container_name: &str) -> Vec<EgressAuditRecord> {
    EGRESS_EVENTS
        .lock()
        .ok()
        .map(|g| {
            g.iter()
                .filter(|ev| container_name.is_empty() || ev.container_name == container_name)
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

pub fn is_egress_domain_allowed(container_name: &str, domain: &str) -> bool {
    let pol = get_container_policy(container_name);
    let allowed = if pol.allowed_egress_domains.is_empty() {
        true
    } else {
        let clean = domain.trim_end_matches('.').to_ascii_lowercase();
        pol.allowed_egress_domains.iter().any(|a_dom| {
            let a = a_dom.trim().to_ascii_lowercase();
            clean == a || clean.ends_with(&format!(".{a}"))
        })
    };
    record_egress_event(container_name, domain, 443, allowed);
    allowed
}
