#[cfg(target_os = "linux")]
use std::ffi::CString;
#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::mem;
#[cfg(target_os = "linux")]
use std::net::Ipv4Addr;

#[cfg(target_os = "linux")]
const NLM_F_REQUEST: u16 = 0x01;
#[cfg(target_os = "linux")]
const NLM_F_ACK: u16 = 0x04;
#[cfg(target_os = "linux")]
const NLM_F_CREATE: u16 = 0x400;
#[cfg(target_os = "linux")]
const NLM_F_EXCL: u16 = 0x200;
#[cfg(target_os = "linux")]
const RTM_NEWLINK: u16 = 16;
#[cfg(target_os = "linux")]
const RTM_DELLINK: u16 = 17;
#[cfg(target_os = "linux")]
const RTM_NEWADDR: u16 = 20;
#[cfg(target_os = "linux")]
const IFLA_IFNAME: u16 = 3;
#[cfg(target_os = "linux")]
const IFLA_LINKINFO: u16 = 18;
#[cfg(target_os = "linux")]
const IFLA_INFO_KIND: u16 = 1;
#[cfg(target_os = "linux")]
const IFA_LOCAL: u16 = 2;
#[cfg(target_os = "linux")]
const IFA_ADDRESS: u16 = 1;
#[cfg(target_os = "linux")]
const IFF_UP: u32 = 0x1;

#[cfg(target_os = "linux")]
fn align4(n: usize) -> usize {
    (n + 3) & !3
}

#[cfg(target_os = "linux")]
fn push_attr(buf: &mut Vec<u8>, rta_type: u16, payload: &[u8]) {
    let rta_len = (4 + payload.len()) as u16;
    buf.extend_from_slice(&rta_len.to_ne_bytes());
    buf.extend_from_slice(&rta_type.to_ne_bytes());
    buf.extend_from_slice(payload);
    let pad = align4(buf.len()) - buf.len();
    buf.resize(buf.len() + pad, 0);
}

#[cfg(target_os = "linux")]
fn send_netlink_msg(msg: &[u8]) -> Result<(), String> {
    unsafe {
        let fd = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW, libc::NETLINK_ROUTE);
        if fd < 0 {
            return Err("netlink socket failed".to_string());
        }
        let mut sa: libc::sockaddr_nl = mem::zeroed();
        sa.nl_family = libc::AF_NETLINK as u16;
        if libc::bind(fd, &sa as *const _ as *const libc::sockaddr, mem::size_of::<libc::sockaddr_nl>() as u32) < 0 {
            libc::close(fd);
            return Err("netlink bind failed".to_string());
        }
        let sent = libc::send(fd, msg.as_ptr() as *const libc::c_void, msg.len(), 0);
        if sent < 0 {
            libc::close(fd);
            return Err("netlink send failed".to_string());
        }
        let mut resp = [0u8; 4096];
        let n = libc::recv(fd, resp.as_mut_ptr() as *mut libc::c_void, resp.len(), 0);
        libc::close(fd);
        if n >= 20 {
            let nlmsg_type = u16::from_ne_bytes([resp[4], resp[5]]);
            if nlmsg_type == 2 {
                // NLMSG_ERROR
                let err_code = i32::from_ne_bytes([resp[16], resp[17], resp[18], resp[19]]);
                if err_code != 0 && err_code != -libc::EEXIST {
                    return Err(format!("netlink error code: {err_code}"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
pub fn enable_ip_forward() {
    let _ = fs::write("/proc/sys/net/ipv4/ip_forward", "1\n");
}

#[cfg(target_os = "linux")]
pub fn ensure_bridge_netlink(name: &str, gateway: Ipv4Addr, prefix_len: u8) -> Result<(), String> {
    // 1. RTM_NEWLINK create bridge + IFF_UP
    let mut pkt = vec![0u8; 16]; // nlmsghdr
    // ifinfomsg (16 bytes)
    let mut ifi = [0u8; 16];
    ifi[0] = libc::AF_UNSPEC as u8;
    ifi[8..12].copy_from_slice(&IFF_UP.to_ne_bytes());
    ifi[12..16].copy_from_slice(&IFF_UP.to_ne_bytes());
    pkt.extend_from_slice(&ifi);

    let mut cname = name.as_bytes().to_vec();
    cname.push(0);
    push_attr(&mut pkt, IFLA_IFNAME, &cname);

    let mut linkinfo = Vec::new();
    push_attr(&mut linkinfo, IFLA_INFO_KIND, b"bridge\0");
    push_attr(&mut pkt, IFLA_LINKINFO, &linkinfo);

    let total_len = pkt.len() as u32;
    pkt[0..4].copy_from_slice(&total_len.to_ne_bytes());
    pkt[4..6].copy_from_slice(&RTM_NEWLINK.to_ne_bytes());
    pkt[6..8].copy_from_slice(&(NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL).to_ne_bytes());
    pkt[8..12].copy_from_slice(&1u32.to_ne_bytes());
    let _ = send_netlink_msg(&pkt);

    // 2. RTM_NEWADDR on bridge
    let cstr = CString::new(name).map_err(|e| format!("bridge name: {e}"))?;
    let ifindex = unsafe { libc::if_nametoindex(cstr.as_ptr()) };
    if ifindex > 0 {
        let mut apkt = vec![0u8; 16];
        let mut ifa = [0u8; 8];
        ifa[0] = libc::AF_INET as u8;
        ifa[1] = prefix_len;
        ifa[4..8].copy_from_slice(&ifindex.to_ne_bytes());
        apkt.extend_from_slice(&ifa);
        let octets = gateway.octets();
        push_attr(&mut apkt, IFA_LOCAL, &octets);
        push_attr(&mut apkt, IFA_ADDRESS, &octets);

        let alen = apkt.len() as u32;
        apkt[0..4].copy_from_slice(&alen.to_ne_bytes());
        apkt[4..6].copy_from_slice(&RTM_NEWADDR.to_ne_bytes());
        apkt[6..8].copy_from_slice(&(NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL).to_ne_bytes());
        apkt[8..12].copy_from_slice(&2u32.to_ne_bytes());
        let _ = send_netlink_msg(&apkt);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn delete_link_netlink(name: &str) -> Result<(), String> {
    let mut pkt = vec![0u8; 16];
    let mut ifi = [0u8; 16];
    ifi[0] = libc::AF_UNSPEC as u8;
    pkt.extend_from_slice(&ifi);
    let mut cname = name.as_bytes().to_vec();
    cname.push(0);
    push_attr(&mut pkt, IFLA_IFNAME, &cname);
    let total_len = pkt.len() as u32;
    pkt[0..4].copy_from_slice(&total_len.to_ne_bytes());
    pkt[4..6].copy_from_slice(&RTM_DELLINK.to_ne_bytes());
    pkt[6..8].copy_from_slice(&(NLM_F_REQUEST | NLM_F_ACK).to_ne_bytes());
    pkt[8..12].copy_from_slice(&3u32.to_ne_bytes());
    send_netlink_msg(&pkt)
}
