# Meridian

Meridian is a Rust desktop companion for an existing VPN. It starts in manual mode. The dashboard reads local settings without requesting location permission.

## Get started

1. Connect with your VPN client. Open Meridian and choose **Check public IP**. The address stays masked unless you reveal it.
2. Open **System settings**. Check the proposed time zone and locale. You can also choose a location manually. Review and confirm only the changes you want.
3. For automation, enable **Monitor VPN changes**, then turn on **Apply again on VPN match** before confirming a change. Meridian matches an approved country and time zone when the tunnel exit changes. The OS can still require authorization.
4. View or revoke approvals in **VPN & network**. Turning monitoring off or quitting forgets approvals. Applied system settings persist. Use the system panels on Overview to restore your previous settings.
5. Open **Browser privacy** to start a new Firefox profile. Close that Firefox instance before closing Meridian so the temporary profile can be removed.

## Scope and privacy

- The route probe checks the local IPv4 route to 1.1.1.1. A tunnel interface is a hint. Split routing, other devices, other applications and IPv6 traffic can differ. An IPv4 route is required even when the provider reports an IPv6 exit.
- A lookup sends a request to [ipwho.is](https://ipwhois.io/documentation) using system curl with Cloudflare DNS over HTTPS. Both providers can see connection metadata. Meridian bypasses environment proxies. It checks the source address and route before trusting the result. Review provider terms before distribution or commercial use.
- Monitoring polls the local route every 15 seconds. It checks the IP on activation, on a tunnel route change and every three minutes while a tunnel is detected. Confirming an IP suggestion and offering a city to Firefox also trigger fresh checks. IP locations are approximate.
- The app keeps session state in memory. It does not install a service, store credentials or log IP history. It cannot guarantee anonymity, prevent every DNS leak or stop traffic on VPN disconnect. Configure the VPN client’s kill switch and DNS policy for system-wide protection.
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
