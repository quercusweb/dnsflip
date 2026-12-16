# dnsflip

Changez de DNS en un clic — Windows, macOS et Linux. Écrit en Rust (une seule petite application, sans runtime).

Fournisseurs : **Cloudflare**, **Quad9**, **AdGuard**, **OpenDNS**, **Google**, plus un retour à l'**automatique (DHCP)**.

## Fonctionnement

Le DNS est appliqué à toutes les connexions actives, avec les outils natifs :

| OS | Commande | Élévation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | manifeste « administrateur » (UAC) |
| macOS | `networksetup -setdnsservers` | invite mot de passe (osascript) |
| Linux | `nmcli` (NetworkManager) ou `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

L'option « Inclure IPv6 » ajoute les adresses IPv6 des fournisseurs (désactivée par défaut).

## Compiler

```sh
cargo run --release
cargo test
```

Linux : prérequis `libxkbcommon-dev libwayland-dev libx11-dev` (selon la distribution).

## Publier une version

`git tag v0.1.0 && git push --tags` : le workflow GitHub Actions construit et joint les binaires à la release.

## Licence

MIT
