<p align="center">
  <img src="assets/meridian-banner.png" width="100%" alt="Meridian — Your time zone follows your IP. For macOS, Windows and Linux.">
</p>

<p align="center">
  <a href="https://github.com/rezasmind/meridian/releases/latest"><strong>Download Meridian</strong></a>
  &nbsp; · &nbsp; <a href="#screenshots">Screenshots</a>
  &nbsp; · &nbsp; <a href="#get-started">Desktop setup</a>
  &nbsp; · &nbsp; <a href="#android-beta">Android</a>
  &nbsp; · &nbsp; <a href="#scope-and-privacy">Privacy</a>
  &nbsp; · &nbsp; <a href="#requirements-and-builds">Build from source</a>
</p>

**Switch your VPN from Toronto to Paris.** Meridian can move your system clock to Paris time, update regional formats to French, or change just one of those settings. On Android, Meridian shows the matching time zone and locale and opens the settings you need to change them.

## Download v0.2.3

| Platform | Architecture | Package |
| --- | --- | --- |
| **macOS** | Apple silicon | [Meridian.app · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.2.3/Meridian-macos-arm64.zip) |
| **Windows** | Intel and AMD x64 | [meridian.exe · ZIP](https://github.com/rezasmind/meridian/releases/download/v0.2.3/Meridian-windows-x64.zip) |
| **Linux** | ARM64 · systemd | [Meridian · tar.gz](https://github.com/rezasmind/meridian/releases/download/v0.2.3/Meridian-linux-arm64.tar.gz) |
| **Android beta** | Android 9+ · ARM64 and x86-64 | [Meridian · APK](https://github.com/rezasmind/meridian/releases/download/v0.2.3/Meridian-android.apk) |

[SHA-256 checksums](https://github.com/rezasmind/meridian/releases/download/v0.2.3/SHA256SUMS) · [Source archive](https://github.com/rezasmind/meridian/releases/download/v0.2.3/Meridian-source.zip) · [All releases](https://github.com/rezasmind/meridian/releases)

**Android beta:** This APK is debug-signed for testing. The desktop builds and Android beta include an optional GitHub update checker.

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

## Screenshots

### Android · Check a connection

![Android walkthrough: use VPN settings to connect, check the masked IP result, then open Date and time or Language and region.](assets/android-guide.png)

**VPN only** pauses checks until a VPN connects. The middle screenshot shows a direct connection with this option turned off. The last screenshot shows where to apply the suggested settings and check for updates.

### Desktop · Check once or automate

![Meridian on macOS: check the public IP, review system settings and find Updates in the sidebar.](assets/desktop-overview.png)

Choose **Use manual mode** during setup for a one-time check. From **Overview**, select **Check public IP**, then **Review settings** to compare the result before applying changes.

## Get started

![Desktop setup: choose time zone and region, decide whether to require a VPN, then select Allow and start.](assets/desktop-setup.png)

1. **Choose what follows your IP.** On the first screen, select **Time zone**, **Region & locale**, or both. Keep locale off to preserve your preferred date and number formats.
2. **Choose when to check.** New setups default to **VPN only**. Existing preferences are preserved. Turn this off to follow direct connections too, including after VPN disconnects.
3. **Select Allow & start.** Meridian saves your choices, checks your IP and applies changes. Approve any required OS prompt. Your OS can ask again later.

| When this happens | Meridian's response |
| --- | --- |
| You reopen the app | Reads your saved choices and checks the IP in automatic mode. |
| You change VPN servers | Checks the new route and updates the settings you selected. Matching settings are left alone. |
| The connection drops | Waits for a fresh lookup before using another location. |
| You decline a system prompt | Returns to manual mode. Use **Configure** to resume. |
| You turn off **Automatic changes** | Stops future checks and updates. Use the system panels on Overview to restore previous values. |

Prefer to check your IP on demand? Choose **Use manual mode**. Your IP stays masked on the dashboard until you reveal it.

### Android beta

For Android 9+ on ARM64 phones or x86-64 devices, install `Meridian-android.apk`. VPN-only is on by default. **Check public IP** uses the active Android network and its DNS settings. Optional checks run every three minutes while open and when the network changes. **App updates** checks GitHub for a stable APK and links to the release page if none is attached.

Android shows the suggested time zone and locale beside shortcuts to system settings. It reports Private DNS status, not leak-test results. The app does not set GPS, run a VPN, modify browsers, or change system settings silently. It requests only Internet and network-state permissions.

Build with JDK 17, Android SDK 35, build-tools 35.0.0 and NDK 27.3.13750724. Set `ANDROID_HOME` and `JAVA_HOME`, run `rustup target add aarch64-linux-android x86_64-linux-android`, then `sh android/build.sh`. Output: `target/bundles/<version>/Meridian-android.apk`. The default APK uses the local debug key. For distribution set `MERIDIAN_KEYSTORE` and `MERIDIAN_STORE_PASS`; use the same signing key for future updates.

### App updates

![Desktop Updates screen showing Check now and the optional automatic update switch.](assets/desktop-updates.png)

Open **Updates → Check now** for the latest stable GitHub release. Optional **Automatic update checks** run at launch and every 24 hours while open, retrying failed requests after an hour. This preference is independent of IP syncing and off by default. Checks use GitHub and Cloudflare DNS over HTTPS, follow active VPN-only mode, and can use direct connections in manual mode.

A dot beside **Updates** indicates a newer version. Choose **Download** for your OS and CPU, or open **Release notes & checksums** to review builds. Your browser handles downloads. Verify the checksum, quit Meridian, and replace the app. No installer runs automatically.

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

- macOS uses the administrator prompt for systemsetup. Linux requests interactive polkit authorization through systemd. Windows requests elevation for tzutil only when the regular account cannot apply the time zone. IP lookup does not require GPS permission. On macOS, disable **Set time zone automatically using your current location** under **General → Date & Time** to avoid competing changes. Each successful automatic check reconciles the enabled settings even when the IP stays the same.
- Use the location permissions shortcut to control device access in OS settings. In the macOS app, **System settings → Request or review** asks for optional Location Services access without reading coordinates. Once decided, it opens the system permission panel. On macOS, **Export GPX** saves a new file with the last VPN city for [Xcode simulation](https://developer.apple.com/documentation/corelocation/cllocationsourceinformation/issimulatedbysoftware). The app does not override system GPS or grant itself location permission.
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
| [v0.2.3](https://github.com/rezasmind/meridian/releases/tag/v0.2.3) | Android beta, update checker, VPN-only defaults and macOS permission controls |
| [v0.2.1](https://github.com/rezasmind/meridian/releases/tag/v0.2.1) | Integrated macOS title bar and native window controls |
| [v0.2.0](https://github.com/rezasmind/meridian/releases/tag/v0.2.0) | First-run setup, saved automation and VPN-only checks |
| [v0.1.0](https://github.com/rezasmind/meridian/releases/tag/v0.1.0) | IP lookup, region and time zone controls, temporary Firefox profiles |

## Credits

Built with [Dioxus](https://dioxuslabs.com/), [Rust/UI](https://rust-ui.com/docs/components) components adapted from revision `9fc5802`, and [Lucide](https://lucide.dev/) icons. See the [Rust/UI](LICENSE-RustUI) and [Lucide](LICENSE-Lucide) licenses. Globe geometry uses public-domain [Natural Earth](https://www.naturalearthdata.com/) land data. Location choices use the IANA zone table and likely locales from `Intl.Locale`.
