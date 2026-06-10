use std::net::SocketAddr;
use std::net::ToSocketAddrs;

use anyhow::Result;
use anyhow::anyhow;

fn select_preferred_socket_addr(resolved_addrs: Vec<SocketAddr>) -> Result<SocketAddr> {
    for resolved_addr in &resolved_addrs {
        if resolved_addr.is_ipv4() {
            return Ok(*resolved_addr);
        }
    }

    resolved_addrs
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("Failed to resolve socket address"))
}

fn resolve_socket_addr(arg: &str) -> Result<SocketAddr> {
    select_preferred_socket_addr(arg.to_socket_addrs()?.collect())
}

pub fn parse_socket_addr(arg: &str) -> Result<SocketAddr> {
    if let Ok(socket_addr) = arg.parse() {
        Ok(socket_addr)
    } else {
        resolve_socket_addr(arg)
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;
    use std::net::Ipv6Addr;
    use std::net::SocketAddr;
    use std::net::SocketAddrV4;
    use std::net::SocketAddrV6;

    use super::parse_socket_addr;
    use super::select_preferred_socket_addr;

    fn ipv4_socket_addr() -> SocketAddr {
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8080))
    }

    fn ipv6_socket_addr() -> SocketAddr {
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 8080, 0, 0))
    }

    #[test]
    fn select_prefers_ipv4_when_both_present() {
        assert_eq!(
            select_preferred_socket_addr(vec![ipv6_socket_addr(), ipv4_socket_addr()]).ok(),
            Some(ipv4_socket_addr()),
        );
    }

    #[test]
    fn select_returns_ipv6_when_no_ipv4() {
        assert_eq!(
            select_preferred_socket_addr(vec![ipv6_socket_addr()]).ok(),
            Some(ipv6_socket_addr()),
        );
    }

    #[test]
    fn select_errors_when_no_addresses() {
        assert_eq!(select_preferred_socket_addr(vec![]).ok(), None);
    }

    #[test]
    fn parses_literal_socket_addr() {
        assert_eq!(
            parse_socket_addr("127.0.0.1:8080").ok(),
            Some(ipv4_socket_addr()),
        );
    }

    #[test]
    fn resolves_loopback_hostname() {
        assert_eq!(
            parse_socket_addr("localhost:8080")
                .ok()
                .map(|socket_addr| socket_addr.port()),
            Some(8080),
        );
    }

    #[test]
    fn errors_when_hostname_unresolvable() {
        assert_eq!(parse_socket_addr("nonexistent.invalid:8080").ok(), None);
    }
}
