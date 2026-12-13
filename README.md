# Meridian

Meridian matches system settings to the public IP of a direct connection or an existing VPN. It checks local settings on first launch and waits for your choice before contacting an IP provider.

## Get started

1. On **Automatic setup**, choose time zone, region and locale, or both. Enable **VPN only** to skip IP lookups on direct connections. Without it, disconnecting your VPN can move the settings back to your direct IP location.
2. Choose **Allow & start** to save these choices, check the IP and apply changes immediately. Approve any required OS prompt. An account with sufficient rights or settings that already match may need no prompt. The OS can request authorization again later.
3. Meridian repeats this process at launch and when the IP or location changes. If a system update fails or you decline authorization, Meridian switches to manual mode. Review the message and choose **Configure** to resume. An offline or changing connection instead waits for a fresh lookup.
4. Use **Automatic changes** on Overview to turn off future checks and changes. Previous system changes persist. Use the system panels to restore earlier values. **Use manual mode** keeps IP checks and settings changes on demand.
5. **Start private Firefox** optionally opens one temporary profile after the first successful sync. **Use VPN city in Firefox** checks the tunnel location again before sharing it with the new profile. Close that Firefox instance before closing Meridian so the profile can be removed.

## Scope and privacy

- The route probe checks the local IPv4 route to 1.1.1.1. A tunnel interface is a hint. Split routing, other devices, other applications and IPv6 traffic can differ. An IPv4 route is required even when the provider reports an IPv6 exit.
- A lookup sends a request to [ipwho.is](https://ipwhois.io/documentation) using system curl with Cloudflare DNS over HTTPS. Both providers can see connection metadata. Meridian bypasses environment proxies. It checks the source address and route before trusting the result. Review provider terms before distribution or commercial use.
- Monitoring polls the local IPv4 route every 15 seconds. It checks the IP on activation, on a route change and every three minutes on eligible connections. IP locations and language suggestions are approximate.
- Only the automation choices are saved in Meridian’s per-user configuration folder. No credentials or IP history are stored there. Meridian runs while open and does not install a service. Configure your VPN client’s kill switch and DNS policy for system-wide protection.
- macOS uses the administrator prompt for systemsetup. Linux requests interactive polkit authorization through systemd. Windows requests elevation for tzutil only when the regular account cannot apply the time zone. IP lookup does not require GPS permission.
- The temporary Firefox profile requests strict Cloudflare DNS over HTTPS, disables WebRTC and blocks geolocation by default. The optional city setting configures Firefox’s network location provider using the checked coordinates. Sites still need permission. Browser versions, enterprise policies and DNS exceptions can affect behavior. Restart the session after a VPN change. A crash or quitting Meridian first may leave the profile and its coordinates on disk.
- Use the location permissions shortcut to control device access in OS settings. On macOS, **Export GPX** saves a new file with the last VPN city for [Xcode simulation](https://developer.apple.com/documentation/corelocation/cllocationsourceinformation/issimulatedbysoftware). The app does not override system GPS or grant itself location permission.
- Time zone and locale changes are separate operations. A time zone can remain changed if a locale update fails. Linux uses the system default locale and requires it to be installed. Desktop overrides can take precedence. Windows changes the current user’s culture and home region. macOS updates AppleLocale. Some changes require signing out or restarting other apps.

## Requirements and builds

Use a current stable Rust toolchain and run `cargo build --locked --release`. The release executable is in `target/release`. Use a system curl build with HTTPS and DNS-over-HTTPS support. Desktop Firefox is optional.

- **macOS** uses WebKit. Run `sh package-macos.sh` for an ad hoc signed app in `target/bundles`. Supply an unused output path as the first argument for another build. Local builds are not notarized.
- **Windows** uses WebView2, Windows PowerShell and the standard system tools under `C:\Windows\System32`. Build with the MSVC toolchain. The bundled executable is unsigned.
- **Linux** targets systemd desktops. Install iproute2, curl, WebKitGTK 4.1, libxdo and the distribution’s app indicator library. Desktop shortcuts target GNOME and KDE. For a Debian 12 source build install `build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev`. Build on the target architecture for x86-64 or ARM64.

## Credits

[Rust/UI components](https://rust-ui.com/docs/components) adapted from rust-ui/ui revision 9fc5802 with plain CSS and controlled switches. See LICENSE-RustUI and LICENSE-Lucide. Globe geometry uses public-domain Natural Earth land data. Location choices use the public-domain IANA zone table and likely locales from Intl.Locale.
