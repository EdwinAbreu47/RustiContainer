use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::Mutex;
use std::thread;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkLease {
    pub container_name: String,
    pub hostname: String,
    pub service_alias: String,
    pub stack_name: String,
    pub ip_address: String,
    pub gateway: String,
    pub bridge: String,
    pub subnet: String,
}

#[derive(Default)]
struct IpamState {
    next_host: u32,
    next_stack_octet: u8,
    stack_octets: HashMap<String, u8>,
    leases: HashMap<String, NetworkLease>,
}

static IPAM: Lazy<Mutex<IpamState>> = Lazy::new(|| {
    Mutex::new(IpamState {
        next_host: 2,
        next_stack_octet: 1,
        stack_octets: HashMap::new(),
        leases: HashMap::new(),
    })
});

static DNS_STARTED: Lazy<Mutex<bool>> = Lazy::new(|| Mutex::new(false));

pub fn allocate_network(container_name: &str) -> Result<NetworkLease, String> {
    allocate_network_in_stack(container_name, "", "")
}

pub fn allocate_network_in_stack(
    container_name: &str,
    stack_name: &str,
    service_alias: &str,
) -> Result<NetworkLease, String> {
    let mut guard = IPAM.lock().map_err(|_| "ipam lock poisoned".to_string())?;
    if let Some(existing) = guard.leases.get(container_name) {
        return Ok(existing.clone());
    }

    let host_num = guard.next_host;
    guard.next_host += 1;

    let (third, subnet) = if stack_name.trim().is_empty() {
        (0u8, "10.47.0.0/24".to_string())
    } else {
        let oct = if let Some(&existing_oct) = guard.stack_octets.get(stack_name) {
            existing_oct
        } else {
            let assigned = guard.next_stack_octet.max(1);
            guard.next_stack_octet = guard.next_stack_octet.saturating_add(1).max(1);
            guard.stack_octets.insert(stack_name.to_string(), assigned);
            assigned
        };
        (oct, format!("10.47.{oct}.0/24"))
    };

    let fourth = ((host_num % 250) + 2) as u8;
    let ip = format!("10.47.{third}.{fourth}");
    let alias = if service_alias.trim().is_empty() {
        container_name.to_string()
    } else {
        service_alias.to_string()
    };

    let lease = NetworkLease {
        container_name: container_name.to_string(),
        hostname: format!("{alias}.rusticontainer.local"),
        service_alias: alias,
        stack_name: stack_name.to_string(),
        ip_address: ip,
        gateway: "10.47.0.1".to_string(),
        bridge: "rcbr0".to_string(),
        subnet,
    };
    guard.leases.insert(container_name.to_string(), lease.clone());
    Ok(lease)
}

pub fn release_network(container_name: &str) {
    if let Ok(mut guard) = IPAM.lock() {
        guard.leases.remove(container_name);
    }
    #[cfg(target_os = "linux")]
    detach_linux_veth(container_name);
}

pub fn list_network_leases() -> Vec<NetworkLease> {
    IPAM.lock()
        .map(|g| g.leases.values().cloned().collect())
        .unwrap_or_default()
}

pub fn resolve_dns_name(qname: &str) -> Option<Ipv4Addr> {
    resolve_dns_name_for_source(qname, None)
}

pub fn resolve_dns_name_for_source(qname: &str, source_ip: Option<Ipv4Addr>) -> Option<Ipv4Addr> {
    let clean = qname.trim_end_matches('.').to_ascii_lowercase();
    let guard = IPAM.lock().ok()?;
    let caller_stack = source_ip.and_then(|sip| {
        let s = sip.to_string();
        guard
            .leases
            .values()
            .find(|l| l.ip_address == s)
            .map(|l| l.stack_name.clone())
    });

    for lease in guard.leases.values() {
        if let Some(ref c_stack) = caller_stack {
            if !c_stack.is_empty() && !lease.stack_name.is_empty() && lease.stack_name != *c_stack {
                continue;
            }
        }
        if lease.hostname.to_ascii_lowercase() == clean
            || lease.container_name.to_ascii_lowercase() == clean
            || lease.service_alias.to_ascii_lowercase() == clean
        {
            return lease.ip_address.parse::<Ipv4Addr>().ok();
        }
    }
    None
}

/// Resuelve el modo de red ("bridge", "host" o "none") desde env_json o variable de entorno.
pub fn resolve_network_mode(env_json: &str) -> String {
    if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(env_json) {
        if let Some(mode) = map.get("RUSTICONTAINER_NETWORK_MODE") {
            let clean = mode.trim().to_ascii_lowercase();
            if clean == "host" || clean == "none" || clean == "bridge" {
                return clean;
            }
        }
    }
    if let Ok(env_mode) = std::env::var("RUSTICONTAINER_NETWORK_MODE") {
        let clean = env_mode.trim().to_ascii_lowercase();
        if clean == "host" || clean == "none" || clean == "bridge" {
            return clean;
        }
    }
    "bridge".to_string()
}

/// Verifica que `pid` tenga un network namespace distinto al del proceso host.
/// Si falla o coincide con el host, NUNCA se deben ejecutar comandos `ip`/`nsenter`.
#[cfg(target_os = "linux")]
pub fn verify_isolated_netns(pid: u32) -> Result<(), String> {
    use std::fs;
    use std::os::unix::fs::MetadataExt;

    let host_meta = fs::metadata("/proc/self/ns/net")
        .map_err(|e| format!("no se pudo leer host netns: {e}"))?;
    let child_path = format!("/proc/{pid}/ns/net");
    let child_meta = fs::metadata(&child_path)
        .map_err(|e| format!("netns del contenedor {pid} no disponible: {e}"))?;

    if host_meta.dev() == child_meta.dev() && host_meta.ino() == child_meta.ino() {
        return Err(format!(
            "ABORTADO: el contenedor {pid} comparte el netns del host (inode {}); se omiten cambios de red",
            host_meta.ino()
        ));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn iptables_ensure_rule(table: Option<&str>, check_args: &[&str], apply_args: &[&str]) {
    use std::process::{Command, Stdio};

    let mut check = Command::new("iptables");
    if let Some(t) = table {
        check.args(["-t", t]);
    }
    check
        .arg("-C")
        .args(check_args)
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Ok(st) = check.status() {
        if !st.success() {
            let mut apply = Command::new("iptables");
            if let Some(t) = table {
                apply.args(["-t", t]);
            }
            let _ = apply
                .args(apply_args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

#[cfg(target_os = "linux")]
pub fn attach_linux_veth(container_name: &str, pid: u32, ip: &str) {
    use crate::netlink::{enable_ip_forward, ensure_bridge_netlink};
    use std::net::Ipv4Addr;
    use std::process::{Command, Stdio};
    use std::time::Duration;

    // Esperar brevemente a que pre_exec complete unshare(CLONE_NEWNET).
    let mut isolated = false;
    for _ in 0..10 {
        if verify_isolated_netns(pid).is_ok() {
            isolated = true;
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    if !isolated {
        return;
    }

    enable_ip_forward();
    let _ = ensure_bridge_netlink("rcbr0", Ipv4Addr::new(10, 47, 0, 1), 16);
    ensure_internal_dns_running();

    // Aislamiento entre subredes de stacks distintos en rcbr0
    if let Ok(guard) = IPAM.lock() {
        if let Some(lease) = guard.leases.get(container_name) {
            if !lease.stack_name.is_empty() && lease.subnet != "10.47.0.0/24" {
                iptables_ensure_rule(
                    None,
                    &["FORWARD", "-s", &lease.subnet, "!", "-d", &lease.subnet, "-d", "10.47.0.0/16", "-j", "DROP"],
                    &["-I", "FORWARD", "1", "-s", &lease.subnet, "!", "-d", &lease.subnet, "-d", "10.47.0.0/16", "-j", "DROP"],
                );
            }
        }
    }

    let short: String = container_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect();
    let veth_h = format!("veth{short}h");
    let veth_c = format!("veth{short}c");

    // Reglas seguras que nunca tocan eth0, ufw ni cadenas DOCKER.
    iptables_ensure_rule(
        Some("nat"),
        &["POSTROUTING", "-s", "10.47.0.0/16", "!", "-o", "rcbr0", "-j", "MASQUERADE"],
        &["-A", "POSTROUTING", "-s", "10.47.0.0/16", "!", "-o", "rcbr0", "-j", "MASQUERADE"],
    );
    iptables_ensure_rule(
        None,
        &["FORWARD", "-i", "rcbr0", "-j", "ACCEPT"],
        &["-I", "FORWARD", "1", "-i", "rcbr0", "-j", "ACCEPT"],
    );
    iptables_ensure_rule(
        None,
        &["FORWARD", "-o", "rcbr0", "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
        &["-I", "FORWARD", "1", "-o", "rcbr0", "-m", "conntrack", "--ctstate", "RELATED,ESTABLISHED", "-j", "ACCEPT"],
    );

    let _ = Command::new("ip")
        .args(["link", "add", &veth_h, "type", "veth", "peer", "name", &veth_c])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("ip")
        .args(["link", "set", &veth_h, "master", "rcbr0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("ip")
        .args(["link", "set", &veth_h, "up"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let moved = Command::new("ip")
        .args(["link", "set", &veth_c, "netns", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !moved || verify_isolated_netns(pid).is_err() {
        let _ = crate::netlink::delete_link_netlink(&veth_h);
        return;
    }

    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "link", "set", "lo", "up"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "addr", "add", &format!("{ip}/16"), "dev", &veth_c])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "link", "set", &veth_c, "up"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "route", "replace", "default", "via", "10.47.0.1"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(target_os = "linux")]
pub fn detach_linux_veth(container_name: &str) {
    unpublish_container_ports(container_name);
    let short: String = container_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect();
    let veth_h = format!("veth{short}h");
    let _ = crate::netlink::delete_link_netlink(&veth_h);
}

#[cfg(target_os = "linux")]
static PUBLISHED_PORT_RULES: Lazy<Mutex<HashMap<String, Vec<(u16, String, u16)>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[cfg(target_os = "linux")]
pub fn publish_container_ports(container_name: &str, container_ip: &str, ports_json: &str) {
    let mappings = crate::driver::parse_port_mappings(ports_json);
    if mappings.is_empty() {
        return;
    }
    let _ = std::fs::write("/proc/sys/net/ipv4/conf/all/route_localnet", "1\n");
    let mut recorded = Vec::new();
    for (hp, cp) in mappings {
        let hp_s = hp.to_string();
        let dest = format!("{container_ip}:{cp}");
        iptables_ensure_rule(
            Some("nat"),
            &["OUTPUT", "-o", "lo", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest],
            &["-A", "OUTPUT", "-o", "lo", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest],
        );
        iptables_ensure_rule(
            Some("nat"),
            &["PREROUTING", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest],
            &["-A", "PREROUTING", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest],
        );
        recorded.push((hp, container_ip.to_string(), cp));
    }
    if let Ok(mut guard) = PUBLISHED_PORT_RULES.lock() {
        guard.insert(container_name.to_string(), recorded);
    }
}

#[cfg(target_os = "linux")]
pub fn unpublish_container_ports(container_name: &str) {
    use std::process::{Command, Stdio};
    let rules = PUBLISHED_PORT_RULES
        .lock()
        .ok()
        .and_then(|mut g| g.remove(container_name))
        .unwrap_or_default();
    for (hp, ip, cp) in rules {
        let hp_s = hp.to_string();
        let dest = format!("{ip}:{cp}");
        let _ = Command::new("iptables")
            .args(["-t", "nat", "-D", "OUTPUT", "-o", "lo", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("iptables")
            .args(["-t", "nat", "-D", "PREROUTING", "-p", "tcp", "--dport", &hp_s, "-j", "DNAT", "--to-destination", &dest])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Decodifica el QNAME de una consulta DNS (RFC 1035) y construye una respuesta A.
pub fn handle_dns_packet(req: &[u8]) -> Option<Vec<u8>> {
    handle_dns_packet_from(req, None)
}

fn forward_dns_upstream(req: &[u8]) -> Option<Vec<u8>> {
    use std::time::Duration;
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    let _ = sock.set_read_timeout(Some(Duration::from_millis(1200)));
    for upstream in ["1.1.1.1:53", "8.8.8.8:53"] {
        if sock.send_to(req, upstream).is_ok() {
            let mut resp = [0u8; 512];
            if let Ok((n, _)) = sock.recv_from(&mut resp) {
                return Some(resp[..n].to_vec());
            }
        }
    }
    None
}

pub fn handle_dns_packet_from(req: &[u8], source_ip: Option<Ipv4Addr>) -> Option<Vec<u8>> {
    if req.len() < 12 {
        return None;
    }
    let mut pos = 12;
    let mut labels = Vec::new();
    while pos < req.len() {
        let len = req[pos] as usize;
        pos += 1;
        if len == 0 {
            break;
        }
        if pos + len > req.len() {
            return None;
        }
        labels.push(String::from_utf8_lossy(&req[pos..pos + len]).to_string());
        pos += len;
    }
    if pos + 4 > req.len() {
        return None;
    }
    let qend = pos + 4;
    let qname = labels.join(".");

    if let Some(ip) = resolve_dns_name_for_source(&qname, source_ip) {
        let mut resp = Vec::with_capacity(qend + 16);
        resp.extend_from_slice(&req[0..2]); // Transaction ID
        resp.extend_from_slice(&[0x81, 0x80]); // Standard response, NoError
        resp.extend_from_slice(&req[4..6]); // QDCOUNT
        resp.extend_from_slice(&[0x00, 0x01]); // ANCOUNT = 1
        resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // NSCOUNT, ARCOUNT
        resp.extend_from_slice(&req[12..qend]); // Question
        resp.extend_from_slice(&[0xC0, 0x0C]);
        resp.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // TYPE A, CLASS IN
        resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x3C]); // TTL 60s
        resp.extend_from_slice(&[0x00, 0x04]); // RDLENGTH 4
        resp.extend_from_slice(&ip.octets());
        return Some(resp);
    }

    if let Some(up) = forward_dns_upstream(req) {
        return Some(up);
    }

    let mut resp = Vec::with_capacity(qend + 4);
    resp.extend_from_slice(&req[0..2]);
    resp.extend_from_slice(&[0x81, 0x83]); // NXDOMAIN
    resp.extend_from_slice(&req[4..6]);
    resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    resp.extend_from_slice(&req[12..qend]);
    Some(resp)
}

/// Inicia un servidor DNS UDP interno en un hilo en segundo plano y retorna el puerto en escucha.
pub fn spawn_internal_dns(bind_addr: &str) -> Result<u16, String> {
    let socket = UdpSocket::bind(bind_addr).map_err(|e| format!("bind dns: {e}"))?;
    let port = socket.local_addr().map_err(|e| format!("dns local_addr: {e}"))?.port();
    thread::spawn(move || {
        let mut buf = [0u8; 512];
        while let Ok((n, peer)) = socket.recv_from(&mut buf) {
            let src_ip = match peer.ip() {
                std::net::IpAddr::V4(v4) => Some(v4),
                _ => None,
            };
            if let Some(reply) = handle_dns_packet_from(&buf[..n], src_ip) {
                let _ = socket.send_to(&reply, peer);
            }
        }
    });
    Ok(port)
}

pub fn ensure_internal_dns_running() {
    if let Ok(mut started) = DNS_STARTED.lock() {
        if *started {
            return;
        }
        let addr = std::env::var("RUSTICONTAINER_DNS_ADDR")
            .unwrap_or_else(|_| "10.47.0.1:53".to_string());
        if spawn_internal_dns(&addr).is_ok() {
            *started = true;
        }
    }
}
