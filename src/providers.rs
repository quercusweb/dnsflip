//! Fournisseurs DNS et leurs variantes (standard, filtrage, famille…).

use std::net::IpAddr;

pub struct Variant {
    pub name: &'static str,
    pub desc: &'static str,
    pub v4: &'static [&'static str],
    pub v6: &'static [&'static str],
}

pub struct Provider {
    pub name: &'static str,
    pub tagline: &'static str,
    pub variants: &'static [Variant],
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

pub const PROVIDERS: &[Provider] = &[
    Provider {
        name: "Cloudflare",
        tagline: "Rapide et respectueux de la vie privée",
        variants: &[
            Variant {
                name: "Standard",
                desc: "Sans filtrage",
                v4: &["1.1.1.1", "1.0.0.1"],
                v6: &["2606:4700:4700::1111", "2606:4700:4700::1001"],
            },
            Variant {
                name: "Sécurité",
                desc: "Bloque les malwares",
                v4: &["1.1.1.2", "1.0.0.2"],
                v6: &["2606:4700:4700::1112", "2606:4700:4700::1002"],
            },
            Variant {
                name: "Famille",
                desc: "Bloque malwares et contenu adulte",
                v4: &["1.1.1.3", "1.0.0.3"],
                v6: &["2606:4700:4700::1113", "2606:4700:4700::1003"],
            },
        ],
    },
    Provider {
        name: "Quad9",
        tagline: "Bloque les domaines malveillants",
        variants: &[
            Variant {
                name: "Recommandé",
                desc: "Blocage des malwares, DNSSEC",
                v4: &["9.9.9.9", "149.112.112.112"],
                v6: &["2620:fe::fe", "2620:fe::9"],
            },
            Variant {
                name: "Sans blocage",
                desc: "Sans filtrage, DNSSEC",
                v4: &["9.9.9.10", "149.112.112.10"],
                v6: &["2620:fe::10", "2620:fe::fe:10"],
            },
            Variant {
                name: "Avec ECS",
                desc: "Blocage + EDNS Client Subnet (CDN)",
                v4: &["9.9.9.11", "149.112.112.11"],
                v6: &["2620:fe::11", "2620:fe::fe:11"],
            },
        ],
    },
    Provider {
        name: "AdGuard",
        tagline: "Bloque publicités et traqueurs",
        variants: &[
            Variant {
                name: "Par défaut",
                desc: "Bloque pubs, traqueurs et domaines malveillants",
                v4: &["94.140.14.14", "94.140.15.15"],
                v6: &["2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"],
            },
            Variant {
                name: "Sans filtrage",
                desc: "Aucun blocage",
                v4: &["94.140.14.140", "94.140.14.141"],
                v6: &["2a10:50c0::1:ff", "2a10:50c0::2:ff"],
            },
            Variant {
                name: "Famille",
                desc: "Par défaut + contrôle parental",
                v4: &["94.140.14.15", "94.140.15.16"],
                v6: &["2a10:50c0::bad1:ff", "2a10:50c0::bad2:ff"],
            },
        ],
    },
    Provider {
        name: "OpenDNS",
        tagline: "Cisco, filtrage de sécurité",
        variants: &[
            Variant {
                name: "Standard",
                desc: "Résolveur public Cisco",
                v4: &["208.67.222.222", "208.67.220.220"],
                v6: &["2620:119:35::35", "2620:119:53::53"],
            },
            Variant {
                name: "FamilyShield",
                desc: "Bloque le contenu adulte (IPv4 uniquement)",
                v4: &["208.67.222.123", "208.67.220.123"],
                v6: &[],
            },
        ],
    },
    Provider {
        name: "Google",
        tagline: "Public DNS, fiable et universel",
        variants: &[Variant {
            name: "Standard",
            desc: "Public DNS",
            v4: &["8.8.8.8", "8.8.4.4"],
            v6: &["2001:4860:4860::8888", "2001:4860:4860::8844"],
        }],
    },
];

/// Fournisseur et variante correspondant aux DNS détectés.
pub fn identify(detected: &[IpAddr]) -> Option<(usize, usize)> {
    PROVIDERS.iter().enumerate().find_map(|(i, p)| {
        p.variants.iter().position(|v| v.matches(detected)).map(|j| (i, j))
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
        let fam = PROVIDERS[2].variants[2].servers(false);
        assert_eq!(identify(&fam), Some((2, 2)));
        assert!(identify(&[]).is_none());
        assert!(identify(&["192.168.1.1".parse().unwrap()]).is_none());
    }
}
