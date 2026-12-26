//! Vérification de nouvelle version : une seule requête vers l'API publique de GitHub,
//! au lancement, via `curl` (présent sur Windows 10+, macOS et la plupart des Linux).
//! Aucune donnée n'est envoyée, aucun fichier n'est écrit ; en cas d'échec, on ignore.

pub const RELEASES_URL: &str = "https://github.com/quercusweb/dnsflip/releases/latest";
const API_URL: &str = "https://api.github.com/repos/quercusweb/dnsflip/releases/latest";

/// « v1.2.3 » / « 1.2.3-beta » → (1, 2, 3)
pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u32>().ok());
    Some((it.next()??, it.next().unwrap_or(Some(0))?, it.next().unwrap_or(Some(0))?))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parse_version(latest), parse_version(current)), (Some(l), Some(c)) if l > c)
}

fn tag_from_json(body: &str) -> Option<String> {
    let rest = &body[body.find("\"tag_name\"")? + 10..];
    let rest = &rest[rest.find('"')? + 1..];
    Some(rest[..rest.find('"')?].to_string())
}

/// Dernière version publiée si elle est plus récente que `current`.
pub fn check(current: &str) -> Option<String> {
    let out = crate::platform::base_command("curl")
        .args(["-fsSL", "--max-time", "8", "-H", "User-Agent: dnsflip", "-H", "Accept: application/vnd.github+json", API_URL])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let tag = tag_from_json(&String::from_utf8_lossy(&out.stdout))?;
    is_newer(&tag, current).then_some(tag)
}

/// Ouvre la page des releases dans le navigateur par défaut.
pub fn open_releases() {
    #[cfg(windows)]
    let _ = crate::platform::base_command("cmd").args(["/C", "start", "", RELEASES_URL]).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(RELEASES_URL).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(RELEASES_URL).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert_eq!(parse_version("v0.5.0"), Some((0, 5, 0)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
        assert!(is_newer("v0.10.0", "0.9.9"));
        assert!(!is_newer("v0.5.0", "0.5.0"));
        assert!(!is_newer("garbage", "0.5.0"));
    }
    #[test]
    fn tag() {
        assert_eq!(tag_from_json(r#"{"url":"x","tag_name": "v0.6.1","name":"y"}"#).as_deref(), Some("v0.6.1"));
        assert_eq!(tag_from_json("{}"), None);
    }
}
