//! Fournisseurs DNS et leurs variantes (standard, filtrage, famille…).

use std::net::IpAddr;

/// Catégorie de filtrage d'une variante.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Aucun filtrage
    Open,
    /// Malwares, phishing, publicités…
    Protection,
    /// Contenu adulte + protection
    Family,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Open, Kind::Protection, Kind::Family];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Open => "Sans filtrage",
            Kind::Protection => "Protection",
            Kind::Family => "Famille",
        }
    }
}

pub struct Variant {
    pub name: &'static str,
    pub desc: &'static str,
    pub kind: Kind,
    pub v4: &'static [&'static str],
    pub v6: &'static [&'static str],
}

pub struct Provider {
    pub name: &'static str,
    pub tagline: &'static str,
    pub variants: &'static [Variant],
}

const fn var(
    name: &'static str,
    desc: &'static str,
    kind: Kind,
    v4: &'static [&'static str],
    v6: &'static [&'static str],
) -> Variant {
    Variant { name, desc, kind, v4, v6 }
}

impl Variant {
    /// Serveurs à appliquer (IPv4, + IPv6 si demandé).
    pub fn servers(&self, ipv6: bool) -> Vec<IpAddr> {
        let v6: &[&str] = if ipv6 { self.v6 } else { &[] };
        self.v4
            .iter()
            .chain(v6)
            .map(|s| s.parse().expect("adresse DNS invalide"))
            .collect()
    }

    /// Vrai si tous les serveurs détectés appartiennent à cette variante.
    pub fn matches(&self, detected: &[IpAddr]) -> bool {
        let all = self.servers(true);
        !detected.is_empty() && detected.iter().all(|ip| all.contains(ip))
    }
}

use Kind::{Family, Open, Protection};

pub const PROVIDERS: &[Provider] = &[
    Provider {
        name: "Cloudflare",
        tagline: "Rapide et respectueux de la vie privée",
        variants: &[
            var("Standard", "Sans filtrage", Open, &["1.1.1.1", "1.0.0.1"], &["2606:4700:4700::1111", "2606:4700:4700::1001"]),
            var("Sécurité", "Bloque les malwares", Protection, &["1.1.1.2", "1.0.0.2"], &["2606:4700:4700::1112", "2606:4700:4700::1002"]),
            var("Famille", "Bloque malwares et contenu adulte", Family, &["1.1.1.3", "1.0.0.3"], &["2606:4700:4700::1113", "2606:4700:4700::1003"]),
        ],
    },
    Provider {
        name: "Google",
        tagline: "Public DNS, fiable et universel",
        variants: &[var("Standard", "Public DNS", Open, &["8.8.8.8", "8.8.4.4"], &["2001:4860:4860::8888", "2001:4860:4860::8844"])],
    },
    Provider {
        name: "Quad9",
        tagline: "Bloque les domaines malveillants",
        variants: &[
            var("Recommandé", "Blocage des malwares, DNSSEC", Protection, &["9.9.9.9", "149.112.112.112"], &["2620:fe::fe", "2620:fe::9"]),
            var("Sans blocage", "Sans filtrage, DNSSEC", Open, &["9.9.9.10", "149.112.112.10"], &["2620:fe::10", "2620:fe::fe:10"]),
            var("Avec ECS", "Blocage + EDNS Client Subnet (CDN)", Protection, &["9.9.9.11", "149.112.112.11"], &["2620:fe::11", "2620:fe::fe:11"]),
        ],
    },
    Provider {
        name: "AdGuard",
        tagline: "Bloque publicités et traqueurs",
        variants: &[
            var("Par défaut", "Bloque pubs, traqueurs et phishing", Protection, &["94.140.14.14", "94.140.15.15"], &["2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"]),
            var("Sans filtrage", "Aucun blocage", Open, &["94.140.14.140", "94.140.14.141"], &["2a10:50c0::1:ff", "2a10:50c0::2:ff"]),
            var("Famille", "Par défaut + contenu adulte", Family, &["94.140.14.15", "94.140.15.16"], &["2a10:50c0::bad1:ff", "2a10:50c0::bad2:ff"]),
        ],
    },
    Provider {
        name: "OpenDNS",
        tagline: "Cisco, filtrage de sécurité",
        variants: &[
            var("Home", "Protection de base (filtres personnalisables avec compte)", Protection, &["208.67.222.222", "208.67.220.220"], &["2620:119:35::35", "2620:119:53::53"]),
            var("FamilyShield", "Bloque le contenu adulte", Family, &["208.67.222.123", "208.67.220.123"], &[]),
        ],
    },
    Provider {
        name: "CleanBrowsing",
        tagline: "Filtrage famille et sécurité",
        variants: &[
            var("Security", "Bloque malwares et phishing", Protection, &["185.228.168.9", "185.228.169.9"], &[]),
            var("Adult", "Bloque contenu adulte et menaces", Family, &["185.228.168.10", "185.228.169.10"], &[]),
            var("Family", "Filtre renforcé + SafeSearch", Family, &["185.228.168.168", "185.228.169.168"], &[]),
        ],
    },
    Provider {
        name: "CIRA Canadian Shield",
        tagline: "Résolveur canadien à but non lucratif",
        variants: &[
            var("Protected", "Bloque malwares et phishing", Protection, &["149.112.121.20", "149.112.122.20"], &[]),
            var("Family", "Protection + contenu adulte", Family, &["149.112.121.30", "149.112.122.30"], &[]),
        ],
    },
    Provider {
        name: "Yandex",
        tagline: "Résolveur de Yandex",
        variants: &[
            var("Basic", "Sans filtrage", Open, &["77.88.8.8", "77.88.8.1"], &[]),
            var("Safe", "Protection contre les sites dangereux", Protection, &["77.88.8.88", "77.88.8.2"], &[]),
            var("Family", "Contenu adulte et menaces", Family, &["77.88.8.7", "77.88.8.3"], &[]),
        ],
    },
    Provider {
        name: "UltraDNS",
        tagline: "Vercara (ex-Neustar)",
        variants: &[
            var("Public", "Sans filtrage", Open, &["64.6.64.6", "64.6.65.6"], &[]),
            var("Family Secure", "Filtrage familial", Family, &["156.154.70.3", "156.154.71.3"], &[]),
        ],
    },
    Provider {
        name: "Control D",
        tagline: "Résolveur non filtrant",
        variants: &[var("Non filtrant", "Sans filtrage", Open, &["76.76.2.0", "76.76.10.0"], &[])],
    },
    Provider {
        name: "DNS.SB",
        tagline: "Résolveur public indépendant",
        variants: &[var("Standard", "Sans filtrage", Open, &["185.222.222.222", "45.11.45.11"], &[])],
    },
    Provider {
        name: "DNS.WATCH",
        tagline: "Sans journalisation, sans filtrage",
        variants: &[var("Standard", "Sans filtrage", Open, &["84.200.69.80", "84.200.70.40"], &[])],
    },
    Provider {
        name: "Hurricane Electric",
        tagline: "Résolveur de l'opérateur HE.net",
        variants: &[var("Standard", "Sans filtrage (un seul serveur)", Open, &["74.82.42.42"], &[])],
    },
    Provider {
        name: "Comodo",
        tagline: "Secure DNS (usage personnel)",
        variants: &[var("Secure DNS", "Filtrage de sécurité", Protection, &["8.26.56.26", "8.20.247.20"], &[])],
    },
];

/// Vrai pour une adresse locale (box, routeur, boucle locale, lien local).
pub fn is_local(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => a.is_private() || a.is_loopback() || a.is_link_local(),
        IpAddr::V6(a) => {
            let seg = a.segments()[0];
            a.is_loopback() || (seg & 0xffc0) == 0xfe80 || (seg & 0xfe00) == 0xfc00 || seg == 0xfec0
        }
    }
}

/// Adresses utiles pour reconnaître un fournisseur : toutes les IPv4, et les IPv6
/// qui appartiennent à un fournisseur connu. Les IPv6 de la box (souvent présentes
/// même quand on a réglé l'IPv4) sont ignorées.
pub fn relevant(detected: &[IpAddr]) -> Vec<IpAddr> {
    let known: Vec<IpAddr> = PROVIDERS
        .iter()
        .flat_map(|p| p.variants)
        .flat_map(|v| v.servers(true))
        .collect();
    detected
        .iter()
        .copied()
        .filter(|ip| ip.is_ipv4() || known.contains(ip))
        .collect()
}

/// Vrai si les DNS détectés viennent du réseau (box, routeur, DHCP) et non d'un choix.
pub fn is_automatic(detected: &[IpAddr]) -> bool {
    let r = relevant(detected);
    r.iter().all(is_local)
}

/// Fournisseur et variante correspondant aux DNS détectés.
pub fn identify(detected: &[IpAddr]) -> Option<(usize, usize)> {
    let r = relevant(detected);
    PROVIDERS.iter().enumerate().find_map(|(i, p)| {
        p.variants.iter().position(|v| v.matches(&r)).map(|j| (i, j))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_addresses_parse() {
        for p in PROVIDERS {
            for v in p.variants {
                assert_eq!(v.servers(false).len(), v.v4.len());
                assert!(!v.v4.is_empty());
                assert_eq!(v.servers(true).len(), v.v4.len() + v.v6.len());
            }
        }
    }

    #[test]
    fn no_overlap_between_variants() {
        let all: Vec<IpAddr> = PROVIDERS.iter().flat_map(|p| p.variants).flat_map(|v| v.servers(true)).collect();
        let mut dedup = all.clone();
        dedup.sort();
        dedup.dedup();
        assert_eq!(all.len(), dedup.len(), "une adresse est utilisée deux fois");
    }

    #[test]
    fn identify_works() {
        let fam = PROVIDERS[3].variants[2].servers(false);
        assert_eq!(identify(&fam), Some((3, 2)));
        assert!(identify(&[]).is_none());
        assert!(identify(&["192.168.1.1".parse().unwrap()]).is_none());
    }

    #[test]
    fn ignores_router_ipv6() {
        // Cas réel (Windows) : IPv4 AdGuard + IPv6 de la box restées en place.
        let d: Vec<IpAddr> = ["94.140.14.14", "94.140.15.15", "2a01:cb19:9580:1800:ca7f:2bff:feab:ebc0", "fe80::ca7f:2bff:feab:ebc0"]
            .iter().map(|s| s.parse().unwrap()).collect();
        assert_eq!(identify(&d), Some((3, 0)));
        assert!(!is_automatic(&d));
    }

    #[test]
    fn automatic_when_router_dns() {
        let d: Vec<IpAddr> = ["192.168.1.1", "2a01:cb19:9580:1800:ca7f:2bff:feab:ebc0", "fe80::1"]
            .iter().map(|s| s.parse().unwrap()).collect();
        assert!(identify(&d).is_none());
        assert!(is_automatic(&d));
        assert!(is_automatic(&[]));
        assert!(!is_automatic(&["9.9.9.9".parse().unwrap()]));
    }
}
