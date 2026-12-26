//! Application du DNS sur Windows, macOS et Linux.
//!
//! La construction des commandes (`build`) est pure et testée sur toutes les
//! plateformes ; seules `discover`, `current_dns` et `run` touchent au système.

use std::net::IpAddr;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    /// Linux avec NetworkManager (`nmcli`).
    LinuxNm,
    /// Linux avec systemd-resolved seul (`resolvectl`).
    LinuxResolved,
}

/// Une connexion réseau active (service macOS, connexion NM, interface…).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub device: String,
}

/// Une commande système à exécuter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub prog: String,
    pub args: Vec<String>,
    /// Un échec de cette commande est ignoré (ex : vider le cache DNS).
    pub optional: bool,
}

fn cmd(prog: &str, args: &[&str]) -> Cmd {
    Cmd { prog: prog.into(), args: args.iter().map(|s| s.to_string()).collect(), optional: false }
}
fn cmd_s(prog: &str, args: Vec<String>) -> Cmd {
    Cmd { prog: prog.into(), args, optional: false }
}
fn optional(mut c: Cmd) -> Cmd {
    c.optional = true;
    c
}

fn join_ips(ips: &[IpAddr], sep: &str) -> String {
    ips.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(sep)
}

/// Construit les commandes pour appliquer `servers` (`None` = retour automatique/DHCP).
pub fn build(platform: Platform, targets: &[Target], servers: Option<&[IpAddr]>) -> Vec<Cmd> {
    let mut out = Vec::new();
    match platform {
        Platform::Windows => {
            let body = match servers {
                Some(s) => {
                    let list = s.iter().map(|i| format!("'{i}'")).collect::<Vec<_>>().join(",");
                    format!("Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses @({list})")
                }
                None => "Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses".into(),
            };
            let script = format!(
                "$ErrorActionPreference='Stop'; Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | ForEach-Object {{ {body} }}"
            );
            out.push(cmd("powershell", &["-NoProfile", "-NonInteractive", "-Command", &script]));
            out.push(optional(cmd("ipconfig", &["/flushdns"])));
        }
        Platform::MacOs => {
            for t in targets {
                let mut args = vec!["-setdnsservers".to_string(), t.name.clone()];
                match servers {
                    Some(s) => args.extend(s.iter().map(|i| i.to_string())),
                    None => args.push("Empty".into()),
                }
                out.push(cmd_s("networksetup", args));
            }
            out.push(optional(cmd("dscacheutil", &["-flushcache"])));
            out.push(optional(cmd("killall", &["-HUP", "mDNSResponder"])));
        }
        Platform::LinuxNm => {
            for t in targets {
                let mut args: Vec<String> = vec!["connection".into(), "modify".into(), t.name.clone()];
                match servers {
                    Some(s) => {
                        let v4: Vec<IpAddr> = s.iter().copied().filter(IpAddr::is_ipv4).collect();
                        let v6: Vec<IpAddr> = s.iter().copied().filter(IpAddr::is_ipv6).collect();
                        for (fam, list) in [("ipv4", v4), ("ipv6", v6)] {
                            args.extend([
                                format!("{fam}.dns"),
                                join_ips(&list, " "),
                                format!("{fam}.ignore-auto-dns"),
                                if list.is_empty() { "no" } else { "yes" }.into(),
                            ]);
                        }
                    }
                    None => {
                        for fam in ["ipv4", "ipv6"] {
                            args.extend([format!("{fam}.dns"), String::new(), format!("{fam}.ignore-auto-dns"), "no".into()]);
                        }
                    }
                }
                out.push(cmd_s("nmcli", args));
                out.push(cmd("nmcli", &["device", "reapply", &t.device]));
            }
            out.push(optional(cmd("resolvectl", &["flush-caches"])));
        }
        Platform::LinuxResolved => {
            for t in targets {
                match servers {
                    Some(s) => {
                        let mut args = vec!["dns".to_string(), t.device.clone()];
                        args.extend(s.iter().map(|i| i.to_string()));
                        out.push(cmd_s("resolvectl", args));
                    }
                    None => out.push(cmd("resolvectl", &["revert", &t.device])),
                }
            }
            out.push(optional(cmd("resolvectl", &["flush-caches"])));
        }
    }
    out
}

// ---------------------------------------------------------------- exécution

/// Windows : si l'application n'est pas administrateur, la relance avec l'invite UAC.
/// Renvoie `false` quand il faut quitter (une instance élevée a été lancée).
pub fn ensure_elevated() -> bool {
    if !cfg!(target_os = "windows") {
        return true;
    }
    // `fltmc` ne réussit que pour un administrateur.
    if base_command("fltmc").output().is_ok_and(|o| o.status.success()) {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else { return true };
    let exe = exe.to_string_lossy().replace('\'', "''");
    let started = base_command("powershell")
        .args(["-NoProfile", "-Command", &format!("Start-Process -FilePath '{exe}' -Verb RunAs")])
        .status()
        .is_ok_and(|s| s.success());
    // Si l'utilisateur refuse l'UAC, on continue : l'erreur sera affichée à l'application.
    !started
}

pub(crate) fn base_command(prog: &str) -> Command {
    let c = Command::new(prog);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = c;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        return c;
    }
    #[cfg(not(windows))]
    c
}

fn output(prog: &str, args: &[&str]) -> Result<String, String> {
    let o = base_command(prog)
        .args(args)
        .output()
        .map_err(|e| format!("impossible d'exécuter « {prog} » : {e}"))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

pub fn detect_platform() -> Platform {
    if cfg!(target_os = "windows") {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOs
    } else if output("nmcli", &["-t", "-f", "RUNNING", "general"]).is_ok_and(|s| s.trim() == "running") {
        Platform::LinuxNm
    } else {
        Platform::LinuxResolved
    }
}

/// Liste les connexions actives à modifier.
pub fn discover(platform: Platform) -> Result<Vec<Target>, String> {
    match platform {
        Platform::Windows => Ok(vec![]),
        Platform::MacOs => {
            let out = output("networksetup", &["-listallnetworkservices"])?;
            let mut targets = Vec::new();
            for name in parse_macos_services(&out) {
                // Ne garde que les services réellement connectés.
                let dev = output("networksetup", &["-getinfo", &name]).unwrap_or_default();
                if dev.lines().any(|l| l.starts_with("IP address: ") || l.starts_with("IPv6 IP address:")) {
                    targets.push(Target { name, device: String::new() });
                }
            }
            if targets.is_empty() {
                Err("aucune connexion réseau active".into())
            } else {
                Ok(targets)
            }
        }
        Platform::LinuxNm => {
            let out = output("nmcli", &["-t", "-f", "NAME,DEVICE,TYPE", "connection", "show", "--active"])?;
            let t = parse_nmcli_active(&out);
            if t.is_empty() { Err("aucune connexion réseau active".into()) } else { Ok(t) }
        }
        Platform::LinuxResolved => {
            let mut t = Vec::new();
            for e in std::fs::read_dir("/sys/class/net").map_err(|e| e.to_string())?.flatten() {
                let dev = e.file_name().to_string_lossy().into_owned();
                let up = std::fs::read_to_string(e.path().join("operstate")).is_ok_and(|s| s.trim() == "up");
                let virt = ["lo", "docker", "veth", "br-", "virbr", "tun", "tap"].iter().any(|p| dev.starts_with(p));
                if up && !virt {
                    t.push(Target { name: dev.clone(), device: dev });
                }
            }
            if t.is_empty() { Err("aucune interface réseau active".into()) } else { Ok(t) }
        }
    }
}

/// DNS actuellement utilisés (pour savoir quel fournisseur est actif).
pub fn current_dns(platform: Platform, targets: &[Target]) -> Vec<IpAddr> {
    let mut ips = match platform {
        Platform::Windows => output(
            "powershell",
            &["-NoProfile", "-NonInteractive", "-Command",
              "(Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | Get-DnsClientServerAddress | Select-Object -ExpandProperty ServerAddresses) -join ' '"],
        )
        .map(|s| parse_ips(&s))
        .unwrap_or_default(),
        Platform::MacOs => targets
            .iter()
            .flat_map(|t| parse_ips(&output("networksetup", &["-getdnsservers", &t.name]).unwrap_or_default()))
            .collect(),
        Platform::LinuxNm | Platform::LinuxResolved => match output("resolvectl", &["dns"]) {
            Ok(s) => parse_resolvectl(&s),
            Err(_) => std::fs::read_to_string("/etc/resolv.conf").map(|s| parse_resolv_conf(&s)).unwrap_or_default(),
        },
    };
    ips.sort();
    ips.dedup();
    ips
}

/// Exécute le plan avec élévation de privilèges si nécessaire.
pub fn run(platform: Platform, cmds: &[Cmd]) -> Result<(), String> {
    match platform {
        // L'application a été relancée en administrateur au démarrage (ensure_elevated).
        Platform::Windows => {
            for c in cmds {
                let args: Vec<&str> = c.args.iter().map(String::as_str).collect();
                match output(&c.prog, &args) {
                    Err(e) if !c.optional => {
                        return Err(if e.is_empty() { "échec (lancez dnsflip en administrateur)".into() } else { e })
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        Platform::MacOs => {
            let script = to_shell(cmds);
            let osa = format!(
                "do shell script \"{}\" with administrator privileges",
                script.replace('\\', "\\\\").replace('"', "\\\"")
            );
            output("osascript", &["-e", &osa]).map(|_| ()).map_err(|e| {
                if e.contains("-128") { "opération annulée".into() } else { e }
            })
        }
        Platform::LinuxNm | Platform::LinuxResolved => {
            let script = to_shell(cmds);
            let is_root = output("id", &["-u"]).is_ok_and(|s| s.trim() == "0");
            if is_root {
                output("sh", &["-c", &script]).map(|_| ())
            } else {
                output("pkexec", &["sh", "-c", &script]).map(|_| ()).map_err(|e| {
                    if e.is_empty() { "autorisation refusée ou annulée".into() } else { e }
                })
            }
        }
    }
}

// ------------------------------------------------------------------ parsing

pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Script shell unique (une seule demande de mot de passe pour l'utilisateur).
pub fn to_shell(cmds: &[Cmd]) -> String {
    let mut s = String::from("set -e\n");
    for c in cmds {
        s.push_str(&sh_quote(&c.prog));
        for a in &c.args {
            s.push(' ');
            s.push_str(&sh_quote(a));
        }
        if c.optional {
            s.push_str(" >/dev/null 2>&1 || true");
        }
        s.push('\n');
    }
    s
}

pub fn parse_ips(s: &str) -> Vec<IpAddr> {
    s.split(|c: char| c.is_whitespace() || c == ',').filter_map(|t| t.parse().ok()).collect()
}

/// `networksetup -listallnetworkservices` : 1re ligne = note, `*` = désactivé.
pub fn parse_macos_services(s: &str) -> Vec<String> {
    s.lines().skip(1).filter(|l| !l.is_empty() && !l.starts_with('*')).map(str::to_string).collect()
}

fn split_nmcli(line: &str) -> Vec<String> {
    let (mut fields, mut cur, mut esc) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        match (esc, c) {
            (true, c) => { cur.push(c); esc = false }
            (false, '\\') => esc = true,
            (false, ':') => fields.push(std::mem::take(&mut cur)),
            (false, c) => cur.push(c),
        }
    }
    fields.push(cur);
    fields
}

/// Sortie de `nmcli -t -f NAME,DEVICE,TYPE connection show --active`.
pub fn parse_nmcli_active(s: &str) -> Vec<Target> {
    s.lines()
        .filter_map(|l| {
            let f = split_nmcli(l);
            let [name, device, kind] = <[String; 3]>::try_from(f).ok()?;
            let virt = device.is_empty() || ["loopback", "bridge", "tun", "veth", "wireguard"].iter().any(|k| kind.contains(k));
            (!virt).then_some(Target { name, device })
        })
        .collect()
}

/// Sortie de `resolvectl dns` : « Link 2 (eth0): 1.1.1.1 1.0.0.1 ».
pub fn parse_resolvectl(s: &str) -> Vec<IpAddr> {
    s.lines().filter_map(|l| l.split_once(": ").map(|x| x.1)).flat_map(parse_ips).collect()
}

pub fn parse_resolv_conf(s: &str) -> Vec<IpAddr> {
    s.lines()
        .filter_map(|l| l.trim().strip_prefix("nameserver"))
        .flat_map(parse_ips)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ips(l: &[&str]) -> Vec<IpAddr> { l.iter().map(|s| s.parse().unwrap()).collect() }
    fn t(n: &str, d: &str) -> Target { Target { name: n.into(), device: d.into() } }

    #[test]
    fn macos_plan() {
        let p = build(Platform::MacOs, &[t("Wi-Fi", "")], Some(&ips(&["1.1.1.1", "1.0.0.1"])));
        assert_eq!(p[0].prog, "networksetup");
        assert_eq!(p[0].args, ["-setdnsservers", "Wi-Fi", "1.1.1.1", "1.0.0.1"]);
        let r = build(Platform::MacOs, &[t("Wi-Fi", "")], None);
        assert_eq!(r[0].args, ["-setdnsservers", "Wi-Fi", "Empty"]);
    }

    #[test]
    fn nm_plan_splits_families() {
        let p = build(Platform::LinuxNm, &[t("Maison", "wlan0")], Some(&ips(&["9.9.9.9", "2620:fe::fe"])));
        assert_eq!(
            p[0].args,
            ["connection", "modify", "Maison", "ipv4.dns", "9.9.9.9", "ipv4.ignore-auto-dns", "yes",
             "ipv6.dns", "2620:fe::fe", "ipv6.ignore-auto-dns", "yes"]
        );
        assert_eq!(p[1].args, ["device", "reapply", "wlan0"]);
        // IPv4 seulement : l'IPv6 reste automatique.
        let p = build(Platform::LinuxNm, &[t("Maison", "wlan0")], Some(&ips(&["9.9.9.9"])));
        assert!(p[0].args.ends_with(&["ipv6.dns".into(), "".into(), "ipv6.ignore-auto-dns".into(), "no".into()]));
    }

    #[test]
    fn windows_plan() {
        let p = build(Platform::Windows, &[], Some(&ips(&["8.8.8.8", "8.8.4.4"])));
        assert!(p[0].args.last().unwrap().contains("@('8.8.8.8','8.8.4.4')"));
        let p = build(Platform::Windows, &[], None);
        assert!(p[0].args.last().unwrap().contains("-ResetServerAddresses"));
    }

    #[test]
    fn shell_quoting() {
        let s = to_shell(&build(Platform::MacOs, &[t("Bob's \"Wi-Fi\"", "")], None));
        assert!(s.contains(r#"'Bob'\''s "Wi-Fi"'"#));
        assert!(s.contains("|| true"));
    }

    #[test]
    fn parsers() {
        assert_eq!(parse_macos_services("An asterisk (*) denotes...\nWi-Fi\n*Thunderbolt\nEthernet\n"), ["Wi-Fi", "Ethernet"]);
        assert_eq!(parse_ips("There aren't any DNS Servers set on Wi-Fi."), Vec::<IpAddr>::new());
        assert_eq!(parse_ips("1.1.1.1\n2606:4700:4700::1111\n").len(), 2);
        let nm = "Maison\\: 5G:wlan0:802-11-wireless\nlo:lo:loopback\ndocker0:docker0:bridge\nVPN::vpn\n";
        assert_eq!(parse_nmcli_active(nm), [t("Maison: 5G", "wlan0")]);
        let rc = "Global: \nLink 2 (eth0): 1.1.1.1 1.0.0.1\nLink 3 (wlan0): 2606:4700:4700::1111\n";
        assert_eq!(parse_resolvectl(rc).len(), 3);
        assert_eq!(parse_resolv_conf("# x\nnameserver 8.8.8.8\nsearch lan\n"), ips(&["8.8.8.8"]));
    }
}
