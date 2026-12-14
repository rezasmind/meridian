<p align="center">
  <img src="assets/meridian-banner.png" width="100%" alt="Meridian — Your time zone follows your IP. For macOS, Windows, Linux and Android.">
</p>

<p align="center">
  <a href="https://github.com/rezasmind/meridian/releases/latest"><strong>Download Meridian</strong></a>
  &nbsp; · &nbsp; <a href="#showcase">Showcase</a>
  &nbsp; · &nbsp; <a href="#how-it-works">How it works</a>
  &nbsp; · &nbsp; <a href="#android">Android</a>
  &nbsp; · &nbsp; <a href="#scope-and-privacy">Privacy</a>
  &nbsp; · &nbsp; <a href="#requirements-and-builds">Build from source</a>
</p>

**One toggle. Everywhere.** Switch Meridian **ON** and it detects your VPN IP, moves your time zone and regional formats to match, and keeps your identity aligned across servers. Switch it **OFF** and Meridian restores your original settings cleanly back to normal.

[Changes in 0.3.1](CHANGELOG.md) · Passwordless macOS toggling, 1-click SHA-256 verified in-app updates (Desktop & Android), and persistent Android background survival after swiping away.

## Showcase

<p align="center">
  <img src="assets/meridian-showcase.png" width="100%" alt="Meridian on macOS and Android side by side — animated 3D half-globe rising from the bottom with a single glowing ON/OFF toggle orb.">
</p>

### What's new in v0.3.1 · Passwordless macOS, In-App Updates & Persistent Android Background

<p align="center">
  <img src="assets/meridian-v031-features.png" width="100%" alt="Meridian v0.3.1: macOS passwordless time zone helper, 1-click SHA-256 verified in-app updates, and Android unrestricted background survival.">
</p>

## Download v0.3.1

| Platform | Architecture | Package |
| --- | --- | --- |
| **macOS** | Apple silicon | [Meridian.app · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.3.1/Meridian-macos-arm64.zip) |
| **Windows** | Intel and AMD x64 | [meridian.exe · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.3.1/Meridian-windows-x64.zip) |
| **Linux** | ARM64 · systemd | [Meridian · tar.gz](https://github.com/rezasmind/meridian/releases/download/v0.3.1/Meridian-linux-arm64.tar.gz) |
| **Android** | Android 9+ · ARM64 and x86-64 | [Meridian · APK](https://github.com/rezasmind/meridian/releases/download/v0.3.1/Meridian-android.apk) |

[SHA-256 checksums](https://github.com/rezasmind/meridian/releases/download/v0.3.1/SHA256SUMS) · [Source archive](https://github.com/rezasmind/meridian/releases/download/v0.3.1/Meridian-source.zip) · [All releases](https://github.com/rezasmind/meridian/releases)

**Built-in In-App Updates:** Future versions update right inside Meridian with automatic SHA-256 verification — no browser download or manual reinstall required. **Android APK** is debug-signed for sideloading.

<details>
<summary><strong>Install and verify your download</strong></summary>

Download the archive for your CPU and the checksum file from the same release. Compare the SHA-256 hash before opening the archive.

| Platform | Check the SHA-256 hash | Launch |
| --- | --- | --- |
| macOS | `shasum -a 256 Meridian-macos-arm64.zip` | Unzip and move `Meridian.app` to Applications. |
| Windows PowerShell | `Get-FileHash .\Meridian-windows-x64.zip -Algorithm SHA256` | Extract the ZIP and open `meridian.exe`. |
| Linux | `sha256sum Meridian-linux-arm64.tar.gz` | Extract with `tar -xzf Meridian-linux-arm64.tar.gz` and run `./meridian`. |

macOS uses an ad hoc signature without notarization, and the Windows executable is unsigned. Your OS may prompt before first launch. See [build instructions](#requirements-and-builds) to compile locally.

</details>

## How it works

1. **Tap the Power Orb ON.** Meridian verifies your public IP (waiting for a VPN tunnel by default, with a one-tap direct fallback if you need it), illuminates the rotating 3D globe with a beacon locked to your exit city, and automatically applies your selected time zone and region settings.
2. **Stay in sync automatically.** Meridian watches your active network route every 15 seconds and rechecks every 3 minutes so switching VPN servers or OS drift is corrected automatically.
3. **Tap the Power Orb OFF to return to normal.** Automation stops immediately. Desktop restores the original time zone, locale and Windows home region saved before changes; Android stops background monitoring, removes all mock location providers (`gps`, `network`, `fused`), and restores system time zone if privileged/root sync was enabled.
4. **Fine-tune anytime.** Tap the top-right **Settings** button for System targets, **VPN & Network** (including one-tap **IPMYP** direct IP check for Iran), **Private Firefox** (strict DoH + WebRTC off), tray/menu bar controls, and **Updates**.

| When this happens | Meridian's response |
| --- | --- |
| You tap the orb **ON** | Saves your original settings, checks your IP and applies matching time zone, locale and (on Android) continuous GPS/Network/Fused mock protection. |
| You switch VPN servers | Detects the route change, updates the globe beacon, and syncs the new location automatically. |
| Your VPN disconnects | Clears the old IP result and waits for the tunnel to return without leaking direct IP lookups. |
| You tap the orb **OFF** | Stops monitoring and restores original settings cleanly back to normal. |

## Android

For Android 9+ (ARM64 and x86-64), install `Meridian-android.apk`:

- **Continuous multi-provider location protection:** Select Meridian under **Developer options → Select mock location app**. Once toggled **ON**, Meridian's foreground service continuously updates `GPS`, `Network`, and `Fused` providers every second at high precision (`3.2m`) — even after you leave Meridian and open Maps, Chrome, or other apps — so your real Wi-Fi/cell/GPS location stays hidden. Toggling **OFF** (from the orb, Quick Settings tile, or notification) immediately removes all test providers.
- **Quick Settings tile:** Open **Settings → Add Quick Settings tile** to toggle Meridian from your notification shade.
- **Time zone & clock:** Meridian displays a live synced clock and regional formatting for your VPN exit. On stock unrooted Android, OS security reserves `SET_TIME_ZONE` for system apps: enable Android 12+ **Date & time → Use location to set time zone** (fed by Meridian's continuous location lock), tap **Match device clock → `<zone>`** for one-tap Date & time access with the zone copied, or enable **System clock sync (rooted devices)** in Settings on rooted phones to change and restore the top-left status-bar clock automatically.
- **Direct IP · Iran:** When not on a VPN, **Settings → Check via IPMYP · Iran** checks your direct IP via `api.ipmyp.ir` using device DNS without changing VPN-only settings.

Build Android locally with JDK 17, Android SDK 35, build-tools 35.0.0 and NDK 27.3.13750724: run `rustup target add aarch64-linux-android x86_64-linux-android` then `sh android/build.sh`.

## Scope and privacy

> [!IMPORTANT]
> Meridian works alongside your existing VPN. It does not create a VPN tunnel or block traffic when a VPN disconnects. Use your VPN client's kill switch for network-level leak protection.

- **Minimal network surface:** Desktop lookups bind to the observed local IPv4 source via system `curl` with Cloudflare DNS-over-HTTPS (`ipwho.is`), bypassing environment proxies. **Check via IPMYP** is manual-only on direct connections and never alters automation settings.
- **Private Firefox sessions (Desktop):** **Settings → Browser** launches an isolated temporary Firefox profile with strict Cloudflare DoH, WebRTC disabled, and optional VPN city coordinates. Close Firefox before quitting Meridian for cleanup.
- **System permissions & macOS passwordless toggle:** macOS uses `systemsetup` (disable **General → Date & Time → Set time zone automatically** to avoid resets). Enable **Settings → System → Passwordless time zone switching** once to install a root-owned scoped helper (`/Library/PrivilegedHelperTools/app.meridian.timezone`) validated via `visudo` so toggling ON/OFF never asks for your password again — and toggle it off anytime to remove it cleanly. Linux uses `systemd` polkit authorization. Windows uses `tzutil` and PowerShell culture/GeoId APIs. Original settings are backed up locally in your per-user configuration folder.
- **Persistent Android background:** Android runs a `stopWithTask="false"` foreground service with swipe-away revival, boot recovery, and immediate mock-lock restoration on restart. Enable **Settings → Stay active when closed → Allow unrestricted background** so OEM battery managers never terminate Meridian when you swipe it out of Recents.
- **Low memory & battery:** Both the Desktop HTML5 Canvas globe and Android hardware-accelerated `GlobeView` pause rendering automatically when hidden or backgrounded.

## Requirements and builds

Install stable Rust and a system `curl` build with HTTPS and DNS-over-HTTPS support.

```sh
git clone https://github.com/rezasmind/meridian.git
cd meridian
cargo build --locked --release
```

- **macOS:** Run `sh package-macos.sh` to build an ad hoc signed `Meridian.app` in `target/bundles/<version>`.
- **Windows:** Uses WebView2, PowerShell, and `C:\Windows\System32\tzutil.exe`. Build with the MSVC toolchain.
- **Linux:** Targets systemd desktops. Install `build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev` on Debian/Ubuntu.

## Release history

| Version | Highlights |
| --- | --- |
| [v0.3.1](https://github.com/rezasmind/meridian/releases/tag/v0.3.1) | macOS passwordless time zone helper, 1-click SHA-256 in-app updates (Desktop & Android), and Android swipe-away background survival |
| [v0.3.0](https://github.com/rezasmind/meridian/releases/tag/v0.3.0) | Living 3D half-globe UI with single ON/OFF toggle & auto-restore, Android GPS/Network/Fused background lock and timezone fixes |
| [v0.2.6](https://github.com/rezasmind/meridian/releases/tag/v0.2.6) | Tray and menu bar, restore, IPMYP direct checks and Android background monitoring |
| [v0.2.5](https://github.com/rezasmind/meridian/releases/tag/v0.2.5) | Android adaptive icon, Quick Settings tile, consent-based clock and optional GPS simulation |
| [v0.2.3](https://github.com/rezasmind/meridian/releases/tag/v0.2.3) | Android beta, update checker, VPN-only defaults and macOS permission controls |
| [v0.2.1](https://github.com/rezasmind/meridian/releases/tag/v0.2.1) | Integrated macOS title bar and native window controls |
| [v0.2.0](https://github.com/rezasmind/meridian/releases/tag/v0.2.0) | First-run setup, saved automation and VPN-only checks |
| [v0.1.0](https://github.com/rezasmind/meridian/releases/tag/v0.1.0) | IP lookup, region and time zone controls, temporary Firefox profiles |

## Credits

Built with [Dioxus](https://dioxuslabs.com/), [Rust/UI](https://rust-ui.com/docs/components) components adapted from revision `9fc5802`, and [Lucide](https://lucide.dev/) icons. See [LICENSE-RustUI](LICENSE-RustUI) and [LICENSE-Lucide](LICENSE-Lucide).
