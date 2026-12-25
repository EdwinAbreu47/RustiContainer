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
    pub ip_address: String,
    pub gateway: String,
    pub bridge: String,
    pub subnet: String,
}

#[derive(Default)]
struct IpamState {
    next_host: u32,
    leases: HashMap<String, NetworkLease>,
}

static IPAM: Lazy<Mutex<IpamState>> = Lazy::new(|| {
    Mutex::new(IpamState {
        next_host: 2,
        leases: HashMap::new(),
    })
});

pub fn allocate_network(container_name: &str) -> Result<NetworkLease, String> {
    let mut guard = IPAM.lock().map_err(|_| "ipam lock poisoned".to_string())?;
    if let Some(existing) = guard.leases.get(container_name) {
        return Ok(existing.clone());
    }

    let host_num = guard.next_host;
    guard.next_host += 1;
    let third = ((host_num >> 8) & 0xff) as u8;
    let fourth = (host_num & 0xff).max(2) as u8;
    let ip = format!("10.47.{third}.{fourth}");

    let lease = NetworkLease {
        container_name: container_name.to_string(),
        hostname: format!("{container_name}.rusticontainer.local"),
        ip_address: ip,
        gateway: "10.47.0.1".to_string(),
        bridge: "rcbr0".to_string(),
        subnet: "10.47.0.0/16".to_string(),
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
    let clean = qname.trim_end_matches('.').to_ascii_lowercase();
    let guard = IPAM.lock().ok()?;
    for lease in guard.leases.values() {
        if lease.hostname.to_ascii_lowercase() == clean
            || lease.container_name.to_ascii_lowercase() == clean
        {
            return lease.ip_address.parse::<Ipv4Addr>().ok();
        }
    }
    None
}

#[cfg(target_os = "linux")]
pub fn attach_linux_veth(container_name: &str, pid: u32, ip: &str) {
    use crate::netlink::{enable_ip_forward, ensure_bridge_netlink};
    use std::net::Ipv4Addr;
    use std::process::Command;

    enable_ip_forward();
    let _ = ensure_bridge_netlink("rcbr0", Ipv4Addr::new(10, 47, 0, 1), 16);

    let short: String = container_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect();
    let veth_h = format!("veth{short}h");
    let veth_c = format!("veth{short}c");

    let _ = Command::new("iptables")
        .args(["-t", "nat", "-C", "POSTROUTING", "-s", "10.47.0.0/16", "-j", "MASQUERADE"])
        .status()
        .and_then(|s| {
            if !s.success() {
                Command::new("iptables")
                    .args(["-t", "nat", "-A", "POSTROUTING", "-s", "10.47.0.0/16", "-j", "MASQUERADE"])
                    .status()
            } else {
                Ok(s)
            }
        });

    let _ = Command::new("ip")
        .args(["link", "add", &veth_h, "type", "veth", "peer", "name", &veth_c])
        .status();
    let _ = Command::new("ip").args(["link", "set", &veth_h, "master", "rcbr0"]).status();
    let _ = Command::new("ip").args(["link", "set", &veth_h, "up"]).status();
    let _ = Command::new("ip")
        .args(["link", "set", &veth_c, "netns", &pid.to_string()])
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "addr", "add", &format!("{ip}/16"), "dev", &veth_c])
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "link", "set", &veth_c, "up"])
        .status();
    let _ = Command::new("nsenter")
        .args(["-t", &pid.to_string(), "-n", "ip", "route", "add", "default", "via", "10.47.0.1"])
        .status();
}

#[cfg(target_os = "linux")]
pub fn detach_linux_veth(container_name: &str) {
    let short: String = container_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect();
    let veth_h = format!("veth{short}h");
    let _ = crate::netlink::delete_link_netlink(&veth_h);
}

/// Decodifica el QNAME de una consulta DNS (RFC 1035) y construye una respuesta A.
pub fn handle_dns_packet(req: &[u8]) -> Option<Vec<u8>> {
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

    let mut resp = Vec::with_capacity(qend + 16);
    resp.extend_from_slice(&req[0..2]); // Transaction ID
    if let Some(ip) = resolve_dns_name(&qname) {
        resp.extend_from_slice(&[0x81, 0x80]); // Standard response, NoError
        resp.extend_from_slice(&req[4..6]); // QDCOUNT
        resp.extend_from_slice(&[0x00, 0x01]); // ANCOUNT = 1
        resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]); // NSCOUNT, ARCOUNT
        resp.extend_from_slice(&req[12..qend]); // Question
        // Answer (pointer to offset 12)
        resp.extend_from_slice(&[0xC0, 0x0C]);
        resp.extend_from_slice(&[0x00, 0x01, 0x00, 0x01]); // TYPE A, CLASS IN
        resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x3C]); // TTL 60s
        resp.extend_from_slice(&[0x00, 0x04]); // RDLENGTH 4
        resp.extend_from_slice(&ip.octets());
    } else {
        resp.extend_from_slice(&[0x81, 0x83]); // NXDOMAIN
        resp.extend_from_slice(&req[4..6]);
        resp.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        resp.extend_from_slice(&req[12..qend]);
    }
    Some(resp)
}

/// Inicia un servidor DNS UDP interno en un hilo en segundo plano y retorna el puerto en escucha.
pub fn spawn_internal_dns(bind_addr: &str) -> Result<u16, String> {
    let socket = UdpSocket::bind(bind_addr).map_err(|e| format!("bind dns: {e}"))?;
    let port = socket.local_addr().map_err(|e| format!("dns local_addr: {e}"))?.port();
    thread::spawn(move || {
        let mut buf = [0u8; 512];
        while let Ok((n, peer)) = socket.recv_from(&mut buf) {
            if let Some(reply) = handle_dns_packet(&buf[..n]) {
                let _ = socket.send_to(&reply, peer);
            }
        }
    });
    Ok(port)
}
