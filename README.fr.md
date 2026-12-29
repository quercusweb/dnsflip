<p align="center"><img src="assets/icon.png" width="128" alt="DNSflip"></p>

# DNSflip

[English](README.md) · **Français**

Changez de DNS en un clic — Windows, macOS et Linux. Écrit en Rust, avec une interface native accélérée par le GPU basée sur [GPUI](https://www.gpui.rs).

## Langues

Français, anglais, chinois, russe, italien, espagnol, portugais, allemand, japonais, arabe, néerlandais, suédois, norvégien, polonais, ukrainien, grec, bulgare et turc (18 langues). L'arabe est correctement composé, mais la mise en page n'est pas inversée (droite à gauche). La langue suit celle du système par défaut et se change avec le bouton en haut à droite. Les traductions sont dans `src/i18n.rs` : corrections et nouvelles langues bienvenues.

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

## Téléchargements

| Système | Intel/AMD 64 bits (x86_64) | ARM 64 bits |
|---|---|---|
| Windows | `dnsflip-windows-x86_64.exe` | `dnsflip-windows-arm64.exe` |
| Linux (glibc ≥ 2.35) | `dnsflip-linux-x86_64` | `dnsflip-linux-arm64` |

Les processeurs 32 bits ne sont pas pris en charge.

## Latence

À côté de chaque fournisseur (et variante), DNSflip affiche son temps de réponse en ms, mesuré par une vraie requête DNS en UDP (aucun droit admin requis). Le plus rapide est en vert, pour choisir le meilleur DNS pour votre connexion.

## Mises à jour

Au lancement, DNSflip fait une seule requête à l'API publique de GitHub (via `curl`) pour savoir si une version plus récente existe, et affiche un bandeau qui renvoie vers la page des releases. Rien n'est envoyé ni enregistré.

## Icône dans la barre système (Windows)

Sous Windows, une icône dans la zone de notification permet de changer de DNS (ou de revenir au défaut) par clic droit, même fenêtre réduite.

## Fonctionnement

Le DNS est appliqué à toutes les connexions actives, avec les outils natifs :

| OS | Commande | Élévation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | se relance en administrateur (invite UAC) |
| macOS | `networksetup -setdnsservers` | invite mot de passe (osascript) |
| Linux | `nmcli` (NetworkManager) ou `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

« Inclure IPv6 » ajoute les adresses IPv6 de la variante (désactivé par défaut).

## Portable sous Windows

Le fichier Windows de la release (`dnsflip-windows-x86_64.exe` ou `dnsflip-windows-arm64.exe`) est autonome : aucune installation ni runtime supplémentaire. Téléchargez-le, double-cliquez, acceptez l'invite administrateur. Il ne stocke rien sur votre PC.

## macOS

Pas encore disponible : la compilation est suspendue tant que GitHub ne fournit pas de machines macOS de façon fiable. Le code vise déjà macOS (`networksetup`), mais il n'est pas testé.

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

MIT
