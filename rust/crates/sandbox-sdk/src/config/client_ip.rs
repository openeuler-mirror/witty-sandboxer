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
