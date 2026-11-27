//! Best-effort detection of the SDK host's own intranet IP address.
//!
//! Mirrors `opensandbox/config/client_ip.py`. The Python implementation walks
//! `getifaddrs(3)` via ctypes; Rust has no std equivalent, so NIC enumeration
//! is a best-effort approximation and selection helpers are kept identical.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

pub const CLIENT_IP_HEADER: &str = "OPEN-SANDBOX-CLIENT-IP";

const VIRTUAL_NIC_PREFIXES: &[&str] = &[
    "docker", "veth", "br-", "virbr", "vmnet", "vbox", "utun", "tun", "tap", "zt", "cni",
    "flannel", "cali",
];

/// Whether an interface name belongs to a virtual/container/VPN NIC.
pub fn is_virtual_nic(name: &str) -> bool {
    let lower = name.to_lowercase();
    VIRTUAL_NIC_PREFIXES
        .iter()
        .any(|p| lower.starts_with(p))
}

/// Rank an interface name by likelihood of being the primary intranet NIC.
pub fn nic_name_rank(name: &str) -> i32 {
    let name = name.to_lowercase();
    if name == "en0" {
        return 0;
    }
    if name == "eth0" {
        return 1;
    }
    if name.starts_with("eth") {
        return 2;
    }
    if name.starts_with("en") {
        return 3;
    }
    if name.starts_with("bond") {
        return 4;
    }
    100
}

/// Return the addr when it is a usable non-loopback, non-link-local IPv4.
pub fn usable_ipv4(ip: &str) -> Option<Ipv4Addr> {
    let addr: IpAddr = ip.parse().ok()?;
    let v4 = match addr {
        IpAddr::V4(v4) => v4,
        IpAddr::V6(_) => return None,
    };
    if v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() {
        return None;
    }
    Some(v4)
}

/// Pick the host's intranet IPv4 from `(name, ips)` interface entries.
///
/// Prefers known NIC names, then RFC1918 private addresses.
pub fn select_client_ip(nics: &[(String, Vec<String>)]) -> String {
    let mut best = String::new();
    let mut best_rank = 0i32;
    let mut best_private = false;
    let mut found = false;

    for (name, ips) in nics {
        if is_virtual_nic(name) {
            continue;
        }
        let rank = nic_name_rank(name);
        for ip in ips {
            let addr = match usable_ipv4(ip) {
                Some(a) => a,
                None => continue,
            };
            let private = addr.is_private();
            if !found || rank < best_rank || (rank == best_rank && private && !best_private) {
                best = ip.clone();
                best_rank = rank;
                best_private = private;
                found = true;
            }
        }
    }
    best
}

/// Enumerate `(name, [ipv4])`. Rust std cannot list interfaces; this probes
/// the routing table by opening an unbound UDP socket (no packet is sent).
fn enumerate_nics() -> Vec<(String, Vec<String>)> {
    match UdpSocket::bind("0.0.0.0:0") {
        Ok(sock) => {
            if sock.connect("8.8.8.8:80").is_ok() {
                if let Ok(local) = sock.local_addr() {
                    if let IpAddr::V4(v4) = local.ip() {
                        if !v4.is_loopback() && !v4.is_unspecified() {
                            return vec![("eth0".to_string(), vec![v4.to_string()])];
                        }
                    }
                }
            }
            Vec::new()
        }
        Err(_) => Vec::new(),
    }
}

/// Return the host's intranet IPv4, or "" if it cannot be determined.
pub fn detect_outbound_ip() -> String {
    select_client_ip(&enumerate_nics())
}

static CACHED_IP: once_cell::sync::OnceCell<String> = once_cell::sync::OnceCell::new();

/// Return the intranet IP, detected once and cached for the process.
pub fn get_client_ip() -> String {
    CACHED_IP.get_or_init(detect_outbound_ip).clone()
}

/// Add the client IP header unless already present or undetectable.
pub fn apply_client_ip(headers: &mut std::collections::HashMap<String, String>) {
    let ip = get_client_ip();
    if ip.is_empty() {
        return;
    }
    let exists = headers
        .keys()
        .any(|k| k.eq_ignore_ascii_case(CLIENT_IP_HEADER));
    if !exists {
        headers.insert(CLIENT_IP_HEADER.to_string(), ip);
    }
}
