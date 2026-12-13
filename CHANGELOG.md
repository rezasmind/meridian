# Meridian changelog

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
