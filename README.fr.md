# dnsflip

[English](README.md) · **Français**

Changez de DNS en un clic — Windows, macOS et Linux. Écrit en Rust, avec une interface native accélérée par le GPU basée sur [GPUI](https://www.gpui.rs).

## Langues

Français, anglais, chinois, russe, italien, espagnol, portugais et allemand. La langue suit celle du système par défaut et se change avec le bouton en haut à droite. Les traductions sont dans `src/i18n.rs` : corrections et nouvelles langues bienvenues.

## Fournisseurs et variantes

| Fournisseur | Variantes |
|---|---|
| **Cloudflare** | Standard · Sécurité · Famille |
| **Google** | Standard |
| **Quad9** | Recommandé · Sans blocage · Avec ECS |
| **AdGuard** | Par défaut · Sans filtrage · Famille |
| **OpenDNS** | Home · FamilyShield |
| **CleanBrowsing** | Security · Adult · Family |
| **CIRA Canadian Shield** | Protected · Family |
| **Yandex** | Basic · Safe · Family |
| **UltraDNS** | Public · Family Secure |
| **Control D** | Non filtrant |
| **DNS.SB** · **DNS.WATCH** · **Hurricane Electric** | Standard |
| **Comodo** | Secure DNS |

Uniquement des résolveurs publics gratuits. La liste se filtre par **Sans filtrage / Protection / Famille**.

Cliquez sur un fournisseur pour voir ses variantes, puis sur **Appliquer**. « Revenir au DNS automatique » rétablit le DHCP.

## Fonctionnement

Le DNS est appliqué à toutes les connexions actives, avec les outils natifs :

| OS | Commande | Élévation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | se relance en administrateur (invite UAC) |
| macOS | `networksetup -setdnsservers` | invite mot de passe (osascript) |
| Linux | `nmcli` (NetworkManager) ou `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

« Inclure IPv6 » ajoute les adresses IPv6 de la variante (désactivé par défaut).

## Portable sous Windows

Le fichier `dnsflip-windows-x86_64.exe` de la release est autonome : aucune installation ni runtime supplémentaire. Téléchargez-le, double-cliquez, acceptez l'invite administrateur. Il ne stocke rien sur votre PC.

## macOS

Téléchargez `dnsflip-macos-universal.zip` (Apple Silicon et Intel), décompressez-le et placez `DNSflip.app` dans Applications. L'application n'est pas notariée : au premier lancement, clic droit → **Ouvrir** → **Ouvrir**. Le changement de DNS demande votre mot de passe.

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
