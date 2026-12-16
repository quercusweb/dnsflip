# dnsflip

[English](README.md) · **Français**

Changez de DNS en un clic — Windows, macOS et Linux. Écrit en Rust, avec une interface native accélérée par le GPU basée sur [GPUI](https://www.gpui.rs).

## Fournisseurs et variantes

| Fournisseur | Variantes |
|---|---|
| **Cloudflare** | Standard · Sécurité (malwares) · Famille (malwares + adulte) |
| **Quad9** | Recommandé · Sans blocage · Avec ECS |
| **AdGuard** | Par défaut · Sans filtrage · Famille |
| **OpenDNS** | Standard · FamilyShield |
| **Google** | Standard |

Cliquez sur un fournisseur pour voir ses variantes, puis sur **Appliquer**. « Revenir au DNS automatique » rétablit le DHCP.

## Fonctionnement

Le DNS est appliqué à toutes les connexions actives, avec les outils natifs :

| OS | Commande | Élévation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | manifeste « administrateur » (UAC) |
| macOS | `networksetup -setdnsservers` | invite mot de passe (osascript) |
| Linux | `nmcli` (NetworkManager) ou `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

« Inclure IPv6 » ajoute les adresses IPv6 de la variante (désactivé par défaut).

## Compiler

Rust **1.100 ou plus récent** (requis par GPUI).

```sh
cargo run --release
cargo test
```

Linux : `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig-dev libx11-xcb-dev libxcb1-dev libvulkan-dev` (noms Debian/Ubuntu) et un pilote Vulkan.

## Publier une version

`git tag v0.1.0 && git push --tags` : GitHub Actions construit et joint les binaires à la release.

## Licence

Apache-2.0
