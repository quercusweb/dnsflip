//! Liste des fournisseurs DNS proposés.

use std::net::IpAddr;

pub struct Provider {
    pub name: &'static str,
    pub tagline: &'static str,
    v4: [&'static str; 2],
    v6: [&'static str; 2],
}

impl Provider {
    /// Serveurs à appliquer (IPv4, + IPv6 si demandé).
    pub fn servers(&self, ipv6: bool) -> Vec<IpAddr> {
        let v6: &[&str] = if ipv6 { &self.v6 } else { &[] };
        self.v4
            .iter()
            .chain(v6)
            .map(|s| s.parse().expect("adresse DNS invalide"))
            .collect()
    }

    /// Vrai si tous les serveurs détectés appartiennent à ce fournisseur.
    pub fn matches(&self, detected: &[IpAddr]) -> bool {
        let all = self.servers(true);
        !detected.is_empty() && detected.iter().all(|ip| all.contains(ip))
    }
}

pub const PROVIDERS: &[Provider] = &[
    Provider {
        name: "Cloudflare",
        tagline: "Rapide et respectueux de la vie privée",
        v4: ["1.1.1.1", "1.0.0.1"],
        v6: ["2606:4700:4700::1111", "2606:4700:4700::1001"],
    },
    Provider {
        name: "Quad9",
        tagline: "Bloque les domaines malveillants",
        v4: ["9.9.9.9", "149.112.112.112"],
        v6: ["2620:fe::fe", "2620:fe::9"],
    },
    Provider {
        name: "AdGuard",
        tagline: "Bloque publicités et traqueurs",
        v4: ["94.140.14.14", "94.140.15.15"],
        v6: ["2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"],
    },
    Provider {
        name: "OpenDNS",
        tagline: "Cisco, filtrage de sécurité",
        v4: ["208.67.222.222", "208.67.220.220"],
        v6: ["2620:119:35::35", "2620:119:53::53"],
    },
    Provider {
        name: "Google",
        tagline: "Public DNS, fiable et universel",
        v4: ["8.8.8.8", "8.8.4.4"],
        v6: ["2001:4860:4860::8888", "2001:4860:4860::8844"],
    },
];

/// Fournisseur correspondant aux DNS détectés, s'il y en a un.
pub fn identify(detected: &[IpAddr]) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|p| p.matches(detected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_addresses_parse() {
        for p in PROVIDERS {
            assert_eq!(p.servers(false).len(), 2);
            assert_eq!(p.servers(true).len(), 4);
        }
    }

    #[test]
    fn identify_works() {
        let cf = PROVIDERS[0].servers(false);
        assert_eq!(identify(&cf).unwrap().name, "Cloudflare");
        assert!(identify(&[]).is_none());
        assert!(identify(&["192.168.1.1".parse().unwrap()]).is_none());
    }
}
