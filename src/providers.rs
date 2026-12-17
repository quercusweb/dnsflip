//! Fournisseurs DNS et leurs variantes (standard, filtrage, famille…).

use crate::i18n::{Lang, Msg, Text};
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

    pub fn label(self, lang: Lang) -> &'static str {
        let m = match self {
            Kind::Open => Msg::KindOpen,
            Kind::Protection => Msg::KindProtection,
            Kind::Family => Msg::KindFamily,
        };
        crate::i18n::tr(lang, m)
    }
}

pub struct Variant {
    pub name: Text,
    pub desc: Text,
    pub kind: Kind,
    pub v4: &'static [&'static str],
    pub v6: &'static [&'static str],
}

pub struct Provider {
    pub name: &'static str,
    pub tagline: Text,
    /// Fichier d'icône (dans `assets/icons`).
    pub icon: &'static str,
    pub variants: &'static [Variant],
}

const fn t(m: Msg) -> Text {
    Text::T(m)
}

const fn raw(s: &'static str) -> Text {
    Text::Raw(s)
}

const fn var(
    name: Text,
    desc: Text,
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
        tagline: t(Msg::TagCloudflare),
        icon: "cloud",
        variants: &[
            var(t(Msg::NameStandard), t(Msg::DescNoFilter), Open, &["1.1.1.1", "1.0.0.1"], &["2606:4700:4700::1111", "2606:4700:4700::1001"]),
            var(t(Msg::NameSecurity), t(Msg::DescMalware), Protection, &["1.1.1.2", "1.0.0.2"], &["2606:4700:4700::1112", "2606:4700:4700::1002"]),
            var(t(Msg::NameFamily), t(Msg::DescMalwareAdult), Family, &["1.1.1.3", "1.0.0.3"], &["2606:4700:4700::1113", "2606:4700:4700::1003"]),
        ],
    },
    Provider {
        name: "Google",
        tagline: t(Msg::TagGoogle),
        icon: "globe",
        variants: &[var(t(Msg::NameStandard), raw("Public DNS"), Open, &["8.8.8.8", "8.8.4.4"], &["2001:4860:4860::8888", "2001:4860:4860::8844"])],
    },
    Provider {
        name: "Quad9",
        tagline: t(Msg::TagQuad9),
        icon: "shield",
        variants: &[
            var(t(Msg::NameRecommended), t(Msg::DescMalwareDnssec), Protection, &["9.9.9.9", "149.112.112.112"], &["2620:fe::fe", "2620:fe::9"]),
            var(t(Msg::NameNoBlocking), t(Msg::DescDnssec), Open, &["9.9.9.10", "149.112.112.10"], &["2620:fe::10", "2620:fe::fe:10"]),
            var(t(Msg::NameWithEcs), t(Msg::DescEcs), Protection, &["9.9.9.11", "149.112.112.11"], &["2620:fe::11", "2620:fe::fe:11"]),
        ],
    },
    Provider {
        name: "AdGuard",
        tagline: t(Msg::TagAdguard),
        icon: "shield-check",
        variants: &[
            var(t(Msg::NameDefault), t(Msg::DescAds), Protection, &["94.140.14.14", "94.140.15.15"], &["2a10:50c0::ad1:ff", "2a10:50c0::ad2:ff"]),
            var(t(Msg::DescNoFilter), t(Msg::DescNoBlock), Open, &["94.140.14.140", "94.140.14.141"], &["2a10:50c0::1:ff", "2a10:50c0::2:ff"]),
            var(t(Msg::NameFamily), t(Msg::DescAdsAdult), Family, &["94.140.14.15", "94.140.15.16"], &["2a10:50c0::bad1:ff", "2a10:50c0::bad2:ff"]),
        ],
    },
    Provider {
        name: "OpenDNS",
        tagline: t(Msg::TagOpendns),
        icon: "umbrella",
        variants: &[
            var(raw("Home"), t(Msg::DescHome), Protection, &["208.67.222.222", "208.67.220.220"], &["2620:119:35::35", "2620:119:53::53"]),
            var(raw("FamilyShield"), t(Msg::DescAdult), Family, &["208.67.222.123", "208.67.220.123"], &[]),
        ],
    },
    Provider {
        name: "CleanBrowsing",
        tagline: t(Msg::TagCleanbrowsing),
        icon: "sparkle",
        variants: &[
            var(raw("Security"), t(Msg::DescMalwarePhishing), Protection, &["185.228.168.9", "185.228.169.9"], &[]),
            var(raw("Adult"), t(Msg::DescAdultThreats), Family, &["185.228.168.10", "185.228.169.10"], &[]),
            var(raw("Family"), t(Msg::DescStrongFilter), Family, &["185.228.168.168", "185.228.169.168"], &[]),
        ],
    },
    Provider {
        name: "CIRA Canadian Shield",
        tagline: t(Msg::TagCira),
        icon: "leaf",
        variants: &[
            var(raw("Protected"), t(Msg::DescMalwarePhishing), Protection, &["149.112.121.20", "149.112.122.20"], &[]),
            var(raw("Family"), t(Msg::DescProtectionAdult), Family, &["149.112.121.30", "149.112.122.30"], &[]),
        ],
    },
    Provider {
        name: "Yandex",
        tagline: t(Msg::TagYandex),
        icon: "search",
        variants: &[
            var(raw("Basic"), t(Msg::DescNoFilter), Open, &["77.88.8.8", "77.88.8.1"], &[]),
            var(raw("Safe"), t(Msg::DescDangerousSites), Protection, &["77.88.8.88", "77.88.8.2"], &[]),
            var(raw("Family"), t(Msg::DescAdultThreats), Family, &["77.88.8.7", "77.88.8.3"], &[]),
        ],
    },
    Provider {
        name: "UltraDNS",
        tagline: raw("Vercara (ex-Neustar)"),
        icon: "bolt",
        variants: &[
            var(raw("Public"), t(Msg::DescNoFilter), Open, &["64.6.64.6", "64.6.65.6"], &[]),
            var(raw("Family Secure"), t(Msg::DescFamilyFilter), Family, &["156.154.70.3", "156.154.71.3"], &[]),
        ],
    },
    Provider {
        name: "Control D",
        tagline: t(Msg::TagControld),
        icon: "sliders",
        variants: &[var(t(Msg::DescNoFilter), t(Msg::DescNoFilter), Open, &["76.76.2.0", "76.76.10.0"], &[])],
    },
    Provider {
        name: "DNS.SB",
        tagline: t(Msg::TagDnssb),
        icon: "server",
        variants: &[var(t(Msg::NameStandard), t(Msg::DescNoFilter), Open, &["185.222.222.222", "45.11.45.11"], &[])],
    },
    Provider {
        name: "DNS.WATCH",
        tagline: t(Msg::TagDnswatch),
        icon: "eye",
        variants: &[var(t(Msg::NameStandard), t(Msg::DescNoFilter), Open, &["84.200.69.80", "84.200.70.40"], &[])],
    },
    Provider {
        name: "Hurricane Electric",
        tagline: t(Msg::TagHe),
        icon: "wind",
        variants: &[var(t(Msg::NameStandard), t(Msg::DescSingleServer), Open, &["74.82.42.42"], &[])],
    },
    Provider {
        name: "Comodo",
        tagline: t(Msg::TagComodo),
        icon: "lock",
        variants: &[var(raw("Secure DNS"), t(Msg::DescSecurityFilter), Protection, &["8.26.56.26", "8.20.247.20"], &[])],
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
