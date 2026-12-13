<p align="center">
  <img src="assets/meridian-banner.png" width="100%" alt="Meridian — Your time zone follows your IP. For macOS, Windows and Linux.">
</p>

<p align="center">
  <a href="https://github.com/rezasmind/meridian/releases/latest"><strong>Download Meridian</strong></a>
  &nbsp; · &nbsp; <a href="#get-started">Quick start</a>
  &nbsp; · &nbsp; <a href="#scope-and-privacy">Privacy</a>
  &nbsp; · &nbsp; <a href="#requirements-and-builds">Build from source</a>
</p>

**Switch your VPN from Toronto to Paris.** Meridian can move your system clock to Paris time, update regional formats to French, or change just one of those settings. It runs on your desktop using Rust, Dioxus and the system webview.

## Download v0.2.1

| Platform | Architecture | Package |
| --- | --- | --- |
| **macOS** | Apple silicon | [Meridian.app · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.2.1/Meridian-macos-arm64.zip) |
| **Windows** | Intel and AMD x64 | [meridian.exe · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.2.1/Meridian-windows-x64.zip) |
| **Linux** | ARM64 · systemd | [Meridian · tar.gz](https://github.com/rezasmind/meridian/releases/download/v0.2.1/Meridian-linux-arm64.tar.gz) |

[SHA-256 checksums](https://github.com/rezasmind/meridian/releases/download/v0.2.1/SHA256SUMS) · [Source archive](https://github.com/rezasmind/meridian/releases/download/v0.2.1/Meridian-source.zip) · [All releases](https://github.com/rezasmind/meridian/releases)

**New on Mac** — The sidebar and page extend behind the native window controls. The separate gray title strip is gone.

<details>
<summary><strong>Install and verify your download</strong></summary>

Download the archive for your CPU and the checksum file from the same release. Compare the hash before opening the archive.

| Platform | Check the SHA-256 hash | Launch |
| --- | --- | --- |
| macOS | `shasum -a 256 Meridian-macos-arm64.zip` | Unzip and move Meridian.app to Applications. |
| Windows PowerShell | `Get-FileHash .\Meridian-windows-x64.zip -Algorithm SHA256` | Extract the ZIP and open meridian.exe. |
| Linux | `sha256sum Meridian-linux-arm64.tar.gz` | Extract with `tar -xzf Meridian-linux-arm64.tar.gz` and run `./meridian`. |

These are early builds. macOS uses an ad hoc signature without notarization. The Windows executable is unsigned. Your OS may warn or block launch. See [build instructions](#requirements-and-builds) to compile locally.

</details>

## Get started

1. **Choose what follows your IP.** On the first screen, select **Time zone**, **Region & locale**, or both. Keep locale off to preserve your preferred date and number formats.
2. **Choose when to check.** Turn on **VPN only** to wait for a tunnel. By default Meridian also checks direct connections, including after you disconnect the VPN.
3. **Select Allow & start.** Meridian saves your choices, checks your IP and applies changes. Approve any required OS prompt. Your OS can ask again later.

| When this happens | Meridian's response |
| --- | --- |
| You reopen the app | Reads your saved choices and checks the IP in automatic mode. |
| You change VPN servers | Checks the new route and updates the settings you selected. Matching settings are left alone. |
| The connection drops | Waits for a fresh lookup before using another location. |
| You decline a system prompt | Returns to manual mode. Use **Configure** to resume. |
| You turn off **Automatic changes** | Stops future checks and updates. Use the system panels on Overview to restore previous values. |

Prefer to check on demand? Choose **Use manual mode**. Your IP stays masked on the dashboard until you reveal it.

## Scope and privacy

> [!IMPORTANT]
> Meridian works with an existing VPN. It does not create a tunnel, replace system GPS or block traffic when the VPN disconnects. Use your VPN client's kill switch and DNS settings for device-wide protection.

### What leaves your device

- The route probe checks the local IPv4 route to 1.1.1.1. A tunnel interface is a hint. Split routing, other devices, other applications and IPv6 traffic can differ. An IPv4 route is required even when the provider reports an IPv6 exit.
- A lookup sends a request to [ipwho.is](https://ipwhois.io/documentation) using system curl with Cloudflare DNS over HTTPS. Both providers can see connection metadata. Meridian bypasses environment proxies. It checks the source address and route before trusting the result. Review provider terms before distribution or commercial use.
- Monitoring polls the local IPv4 route every 15 seconds. It checks the IP on activation, on a route change and every three minutes on eligible connections. IP locations and language suggestions are approximate.
- Only the automation choices are saved in Meridian’s per-user configuration folder. No credentials or IP history are stored there. Meridian runs while open and does not install a service.

### Private Firefox sessions

**Start private Firefox** optionally opens a temporary profile after the first successful sync. It requests strict DNS over HTTPS through Cloudflare, disables WebRTC and blocks location by default. Voice and video calls that rely on WebRTC will be unavailable in this profile.

Enable **Use VPN city in Firefox** to offer an approximate location to sites that ask for permission. Meridian checks the VPN again before launch. Restart the private session after changing servers. Browser policies and DNS exceptions can affect these protections.

Close the private Firefox window before quitting Meridian to allow cleanup. A crash or quitting Meridian first may leave the profile and its coordinates on disk. Existing profiles, other browsers and system DNS remain unchanged.

### System permissions

- macOS uses the administrator prompt for systemsetup. Linux requests interactive polkit authorization through systemd. Windows requests elevation for tzutil only when the regular account cannot apply the time zone. IP lookup does not require GPS permission.
- Use the location permissions shortcut to control device access in OS settings. On macOS, **Export GPX** saves a new file with the last VPN city for [Xcode simulation](https://developer.apple.com/documentation/corelocation/cllocationsourceinformation/issimulatedbysoftware). The app does not override system GPS or grant itself location permission.
- Time zone and locale changes are separate operations. A time zone can remain changed if a locale update fails. Linux uses the system default locale and requires it to be installed. Desktop overrides can take precedence. Windows changes the current user’s culture and home region. macOS updates AppleLocale. Some changes require signing out or restarting other apps.

## Requirements and builds

Install stable Rust and a system curl build with HTTPS and DNS-over-HTTPS support. Desktop Firefox is optional.

```sh
git clone https://github.com/rezasmind/meridian.git
cd meridian
cargo build --locked --release
```

The executable is in `target/release`.

- **macOS** uses WebKit. Run `sh package-macos.sh` for an ad hoc signed app in `target/bundles/<version>`. Supply an unused output path as the first argument for another build. Local builds are not notarized.
- **Windows** uses WebView2, Windows PowerShell and the standard system tools under `C:\Windows\System32`. Build with the MSVC toolchain. The bundled executable is unsigned.
- **Linux** targets systemd desktops. Install iproute2, curl, WebKitGTK 4.1, libxdo and the distribution’s app indicator library. Desktop shortcuts target GNOME and KDE. For a Debian 12 source build install `build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev`. Build on the target architecture for x86-64 or ARM64.

## Release history

| Version | Highlights |
| --- | --- |
| [v0.2.1](https://github.com/rezasmind/meridian/releases/tag/v0.2.1) | Integrated macOS title bar and native window controls |
| [v0.2.0](https://github.com/rezasmind/meridian/releases/tag/v0.2.0) | First-run setup, saved automation and VPN-only checks |
| [v0.1.0](https://github.com/rezasmind/meridian/releases/tag/v0.1.0) | IP lookup, region and time zone controls, temporary Firefox profiles |

## Credits

Built with [Dioxus](https://dioxuslabs.com/), [Rust/UI](https://rust-ui.com/docs/components) components adapted from revision `9fc5802`, and [Lucide](https://lucide.dev/) icons. See the [Rust/UI](LICENSE-RustUI) and [Lucide](LICENSE-Lucide) licenses. Globe geometry uses public-domain [Natural Earth](https://www.naturalearthdata.com/) land data. Location choices use the IANA zone table and likely locales from `Intl.Locale`.
