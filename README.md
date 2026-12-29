<p align="center"><img src="assets/icon.png" width="128" alt="DNSflip"></p>

# DNSflip

**English** · [Français](README.fr.md)

Switch your DNS in one click — Windows, macOS and Linux. Written in Rust, with a native GPU-accelerated interface built on [GPUI](https://www.gpui.rs).

## Languages

French, English, Chinese, Russian, Italian, Spanish, Portuguese, German, Japanese, Arabic, Dutch, Swedish, Norwegian, Polish, Ukrainian, Greek, Bulgarian and Turkish (18 languages). Arabic is shaped correctly but the layout is not mirrored (right-to-left). The language follows your system by default and can be changed with the button at the top right. Translations live in `src/i18n.rs` — corrections and new languages are welcome.

## Providers and variants

| Provider | Variants |
|---|---|
| **Cloudflare** | Standard · Security · Family |
| **Google** | Standard |
| **Quad9** | Recommended · Unfiltered · With ECS |
| **AdGuard** | Default · Non-filtering · Family |
| **OpenDNS** | Home · FamilyShield |
| **CleanBrowsing** | Security · Adult · Family |
| **CIRA Canadian Shield** | Protected · Family |
| **Yandex** | Basic · Safe · Family |
| **UltraDNS** | Public · Family Secure |
| **Control D** | Unfiltered |
| **DNS.SB** · **DNS.WATCH** · **Hurricane Electric** | Standard |
| **Comodo** | Secure DNS |

Only free public resolvers are included. Filter the list by **Unfiltered / Protection / Family**.

Click a provider to see its variants, then click **Apply**. "Revert to automatic DNS" restores DHCP.

## Downloads

| System | Intel/AMD 64-bit (x86_64) | ARM 64-bit |
|---|---|---|
| Windows | `dnsflip-windows-x86_64.exe` | `dnsflip-windows-arm64.exe` |
| Linux (glibc ≥ 2.35) | `dnsflip-linux-x86_64` | `dnsflip-linux-arm64` |

32-bit processors are not supported.

## Latency

Next to each provider (and variant) DNSflip shows its response time in ms, measured with a real DNS query over UDP (no admin rights needed). The fastest one is highlighted in green, so you can pick the best DNS for your connection.

## Updates

At launch DNSflip makes one request to the public GitHub API (via `curl`) to check whether a newer release exists, and shows a banner linking to the releases page. Nothing is sent or stored.

## Windows tray icon

On Windows an icon in the notification area lets you switch DNS (or go back to the default) from a right-click menu, even with the window minimised.

## How it works

DNS is applied to every active connection using each OS's native tools:

| OS | Command | Elevation |
|---|---|---|
| Windows | `Set-DnsClientServerAddress` (PowerShell) | relaunches itself as administrator (UAC prompt) |
| macOS | `networksetup -setdnsservers` | password prompt (osascript) |
| Linux | `nmcli` (NetworkManager) or `resolvectl` (systemd-resolved) | `pkexec` (polkit) |

"Include IPv6" adds the variant's IPv6 addresses (off by default).

## Portable on Windows

The Windows release (`dnsflip-windows-x86_64.exe` or `dnsflip-windows-arm64.exe`) is a single, self-contained file: no installer, no extra runtime. Download it, double-click, accept the administrator prompt. It stores nothing on your PC.

## macOS

Not available yet — the build is paused until GitHub provides macOS runners reliably. The code already targets macOS (`networksetup`), but it is untested.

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

MIT
