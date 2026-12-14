# Meridian changelog

## 0.3.1 · Community requests: no password prompts on macOS, built-in in-app updates & persistent Android background

### macOS

- **“Can we stop macOS from asking for the admin password every time we toggle ON/OFF?”** Added **Settings → System → Passwordless time zone switching**. With one-time administrator approval, Meridian installs a tiny root-owned helper (`/Library/PrivilegedHelperTools/app.meridian.timezone`) that strictly validates IANA time zone paths and only executes `/usr/sbin/systemsetup -settimezone`, paired with a `visudo`-verified rule in `/etc/sudoers.d/meridian-timezone`. Toggling ON, switching VPN servers, and toggling OFF to restore original settings now happen instantly with zero password prompts. Turning the switch off removes both files cleanly.

### macOS, Windows, Linux and Android

- **“Add built-in in-app updates so we don't have to download and reinstall manually.”**
  - **Desktop:** **Settings → Updates → Update & restart** downloads the release archive and `SHA256SUMS` over HTTPS (respecting VPN-only mode), verifies the SHA-256 digest (and macOS code signature), atomically swaps the installed app with automatic rollback on failure, and relaunches Meridian automatically. A subtle `Update vX.Y.Z` pill also appears in the top bar when a new stable release is ready.
  - **Android:** **Settings → In-app updates → Update in app** downloads `Meridian-android.apk` with live progress, verifies its SHA-256 digest against `SHA256SUMS`, and launches Android's native update installer directly inside Meridian via a restricted read-only `ApkProvider`.

### Android

- **“Android deactivates when I exit/swipe the app away, even with background activity enabled.”** Configured `MonitorService` with `android:stopWithTask="false"`, `onTaskRemoved` self-revival via `AlarmManager` + `ReviveReceiver`, `BOOT_COMPLETED` / `MY_PACKAGE_REPLACED` recovery, and immediate mock-GPS lock restoration inside `onCreate()`. Added **Settings → Stay active when closed** with live unrestricted battery status and a one-tap battery optimization exemption shortcut.

## 0.3.0 · Living half-globe, one-toggle restore & Android GPS lock fix

### macOS, Windows, Linux and Android

- **Unified 3D half-globe interface:** Replaced the cluttered multi-card home screen with a full-bleed dark obsidian stage featuring a large, continuously rotating 3D dotted-matrix Earth anchored at the bottom (only the top half visible) with smooth multi-layered atmospheric glow, drifting starfield, orbiting spark, and a live pulsing target beacon locked to your exit city.
- **Single glowing ON/OFF Power Orb:** Tap **ON** to automatically check your IP and apply your time zone, locale/region and privacy settings. Tap **OFF** to stop monitoring and automatically restore your original settings cleanly back to normal.
- **Tucked Settings drawer:** System controls, VPN & Network (including IPMYP direct IP check for Iran), Private Firefox sessions, Quick Settings tile setup, and GitHub Updates remain one tap away in the top-right Settings button.

### Android fixes

- **Fixed real location exposure during GPS mock:** Previously, Meridian only pushed a single 25 km-accuracy fix to `GPS_PROVIDER` once every 3 minutes and tore down the mock provider in `MainActivity.onStop()` the moment you switched to another app. Meridian now runs a persistent foreground `MockLocationEngine` that continuously injects high-precision (`3.2m`) updates every second across `GPS`, `Network`, and `Fused` providers — keeping your real location hidden while using Maps, Chrome, or other apps — and cleanly removes all test providers when toggled OFF.
- **Fixed mock-location permission resume flow:** Returning from Developer options after selecting Meridian as your mock location app now automatically completes activation instead of leaving GPS simulation turned off.
- **Improved Android time zone handling:** Supports automatic `AlarmManager.setTimeZone` when privileged, adds an opt-in **System clock sync (rooted devices)** switch (`cmd time_zone_detector`) that restores auto time zone on OFF, and surfaces a one-tap **Match device clock** pill (with target zone copied) on unrooted devices where Android reserves `SET_TIME_ZONE` for system apps.

## 0.2.6 · User requests

### macOS, Windows, Linux and Android

- **“Can I check my IP from Iran when my VPN is off?”** On a detected direct connection, choose **Check via IPMYP** on Overview or Network (Android: Network location). This one-time HTTPS request uses [IPMYP](https://ipmyp.ir/docs/#public-ip-api) and the device’s DNS rather than depending on Cloudflare. IPMYP sees the direct IP. The result is for display only: it does not change settings, start automation or disable **VPN only**.
- **“Check again gives an error after I disconnect the VPN.”** With **VPN only** enabled, Meridian clears the old network result and waits for a tunnel. Automatic checks resume on an eligible network. On desktop, ordinary lookups also retry selected connection failures with a second encrypted DNS endpoint if the route is unchanged.
- **“How do I go back to normal?”** On desktop, **System settings → Review restore** shows the time zone and locale saved before Meridian first attempts to change each one, including the Windows home region for locale changes. **Restore and turn off** stops automation before restoring these values. Backups survive restarts and failed restores. Values already changed by older versions cannot be recovered. On Android, **Return to normal** stops monitoring and GPS simulation, clears the result and resets Meridian’s switches. It does not undo phone settings edited by hand.

### Desktop

- **“Keep Meridian running when I click ×.”** Closing hides the window by default when a tray is available. Reopen or quit from the tray, or turn off **Keep running when closed** in System settings. Linux requires a registered StatusNotifier host; without one, closing exits.
- **“Add access from the Mac menu bar.”** The menu bar icon opens Meridian, System settings or the restore review, and includes **Quit Meridian**.
- **“I allowed location access but still see Review.”** macOS now reads Core Location authorization on screen render and when the window regains focus. Firefox location controls remain separate.

### Android

- **“Keep Meridian available in the background.”** Enable **Keep checking in background** with **Auto-apply** and allow notifications. The notification shows network status and a **Stop** action. Tap it to reopen Meridian. GPS simulation still stops when you leave the app.
- **“Show the actual location permission.”** The GPS controls distinguish disabled device location, missing mock-location authorization and authorized simulation.
