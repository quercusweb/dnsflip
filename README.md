# dnsflip

**English** · [Français](README.fr.md)

Switch your DNS in one click — Windows, macOS and Linux. Written in Rust, with a native GPU-accelerated interface built on [GPUI](https://www.gpui.rs).

## Providers and variants

| Provider | Variants |
|---|---|
| **Cloudflare** | Standard · Security (malware) · Family (malware + adult content) |
| **Quad9** | Recommended · Unfiltered · With ECS |
| **AdGuard** | Default · Non-filtering · Family |
| **OpenDNS** | Standard · FamilyShield |
| **Google** | Standard |

Click a provider to see its variants, then click **Apply**. "Revert to automatic DNS" restores DHCP.

## How it works

DNS is applied to every active connection using each OS's native tools:

| OS | Command | Elevation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | "administrator" manifest (UAC) |
| macOS | `networksetup -setdnsservers` | password prompt (osascript) |
| Linux | `nmcli` (NetworkManager) or `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

"Include IPv6" adds the variant's IPv6 addresses (off by default).

## Build

Requires Rust **1.100 or newer** (needed by GPUI).

```sh
cargo run --release
cargo test
```

Linux: `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig-dev libx11-xcb-dev libxcb1-dev libvulkan-dev` (Debian/Ubuntu package names) and a Vulkan driver.

## Release

`git tag v0.1.0 && git push --tags`: GitHub Actions builds the binaries and attaches them to the release.

## License

Apache-2.0
