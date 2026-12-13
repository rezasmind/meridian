package app.meridian.mobile;

import android.app.Activity;
import android.content.*;
import android.content.res.ColorStateList;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.net.*;
import android.os.*;
import android.provider.Settings;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.HttpsURLConnection;
import org.json.JSONObject;

public final class MainActivity extends Activity {
    static { System.loadLibrary("meridian_android"); }
    private static native String validate(String body, boolean release);
    private static final int BG = 0xff101117, CARD = 0xff1d1e29, INK = 0xfff6f5ff,
        MUTED = 0xffb7b8cc, LILAC = 0xffc6afff, MINT = 0xff7ee8c0;
    private static final String API = "https://api.github.com/repos/rezasmind/meridian/releases/latest";
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private ConnectivityManager cm;
    private SharedPreferences prefs;
    private LinearLayout root;
    static final String AUTO = "applyClockV1";
    private TextView gpsStatus;
    private android.location.LocationManager gps;
    private boolean testing;
    private final SharedPreferences.OnSharedPreferenceChangeListener onToggle = (p, key) -> {
        if (AUTO.equals(key) && this.autoApply.isChecked() != p.getBoolean(AUTO, false)) {
            this.autoApply.setChecked(p.getBoolean(AUTO, false));
            reset();
            refresh();
        }
    };
    private TextView route, location, address, system, release, dns, clock, scope;
    private Switch autoApply, background;
    private final Map<String, Switch> options = new HashMap<>();
    private java.text.DateFormat clockFormat;
    private boolean unsupportedZone;
    private android.app.AlertDialog consent;
    private Button lookup, check, download, iran;
    private TextView iranNotice;
    private String ip, url;
    private String updateMessage = "Check GitHub for a newer version.";
    private Network last;
    private volatile int generation;
    private boolean active, wasVpn, locating, updating;
    private long nextLookup, nextUpdate;

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private GradientDrawable shape(int color, int radius) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(radius));
        return bg;
    }
    private LinearLayout card(String title) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackground(shape(CARD, 22));
        box.setPadding(dp(18), dp(14), dp(18), dp(15));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.topMargin = dp(15);
        root.addView(box, lp);
        text(box, title, 16, LILAC);
        return box;
    }
    private TextView text(LinearLayout box, String value, int size, int color) {
        TextView t = new TextView(this);
        t.setText(value);
        t.setTextColor(color);
        t.setTextSize(size);
        if (size >= 16) t.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        t.setPadding(0, dp(5), 0, dp(5));
        t.setLineSpacing(dp(2), 1f);
        box.addView(t);
        return t;
    }
    private Button button(LinearLayout box, String label, boolean primary, Runnable action) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextSize(15);
        b.setTextColor(primary ? BG : LILAC);
        b.setMinHeight(dp(48));
        b.setBackground(new android.graphics.drawable.RippleDrawable(
            ColorStateList.valueOf(0x33ffffff), shape(primary ? LILAC : 0xff302a45, 14), null));
        b.setOnClickListener(v -> action.run());
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.topMargin = dp(8);
        box.addView(b, lp);
        return b;
    }
    private void toggle(LinearLayout box, String label, String key, boolean fallback) {
        Switch s = new Switch(this);
        s.setText(label);
        s.setTextSize(15);
        s.setTextColor(INK);
        s.setMinHeight(dp(52));
        s.setThumbTintList(new ColorStateList(new int[][]{{android.R.attr.state_checked},{}},
                new int[]{LILAC,MUTED}));
        s.setChecked(prefs.getBoolean(key, fallback));
        s.setSaveEnabled(false);
        options.put(key, s);
        if (AUTO.equals(key)) autoApply = s;
        if (MonitorService.BACKGROUND.equals(key)) background = s;
        s.setOnClickListener(v -> {
            boolean on = s.isChecked();
            if (MonitorService.BACKGROUND.equals(key) && on) {
                s.setChecked(false);
                consent = new android.app.AlertDialog.Builder(this)
                    .setTitle("Keep checking while away?")
                    .setMessage("With Auto-apply on, Meridian will check ipwho.is every 3 minutes and when networks change, even after you leave. VPN only still applies. A notification shows the network zone and locale with a Stop button. GPS simulation stays in the foreground.")
                    .setNegativeButton("Cancel", null)
                    .setPositiveButton("Allow", (dialog, which) -> {
                        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission("android.permission.POST_NOTIFICATIONS") != 0) {
                            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 26);
                        } else enableBackground();
                    }).show();
                return;
            }
            if ("mock".equals(key) && on) {
                s.setChecked(false);
                askForMock(s);
                return;
            }
            boolean allowDirect = "vpn".equals(key) && !on && autoApply.isChecked();
            if ((AUTO.equals(key) && on) || allowDirect) {
                s.setChecked(!on);
                boolean vpnOnly = !allowDirect && prefs.getBoolean("vpn", true);
                consent = new android.app.AlertDialog.Builder(this)
                    .setTitle(allowDirect ? "Allow direct IP checks?" : "Allow automatic changes?")
                    .setMessage("Meridian will contact ipwho.is at startup, on network changes and every 3 minutes. "
                        + (background.isChecked() ? "Background checks are enabled. " : "Checks run while open. ")
                        + (vpnOnly ? "It will wait for a VPN." : "This includes your direct IP when no VPN is connected.")
                        + "\n\nSelected date, time zone and region settings apply to Meridian’s clock only. "
                        + (prefs.getBoolean("mock", false)
                            ? "GPS simulation will send the approximate IP location to Android’s test GPS provider."
                            : "GPS simulation is off."))
                    .setNegativeButton("Cancel", null)
                    .setPositiveButton("Allow & start", (dialog, which) -> {
                        s.setChecked(on);
                        setOption(key, on);
                    })
                    .show();
            } else {
                setOption(key, on);
            }
        });
        box.addView(s, -1, -2);
    }
    private void setOption(String key, boolean on) {
        prefs.edit().putBoolean(key, on).apply();
        if (!"daily".equals(key) && !MonitorService.BACKGROUND.equals(key)) reset();
        if (AUTO.equals(key) || MonitorService.BACKGROUND.equals(key)) syncService();
        if ("daily".equals(key) && on) nextUpdate = 0;
        refresh();
    }

    private void enableBackground() {
        background.setChecked(true);
        setOption(MonitorService.BACKGROUND, true);
    }

    @Override public void onRequestPermissionsResult(int code, String[] permissions, int[] grants) {
        super.onRequestPermissionsResult(code, permissions, grants);
        if (code == 26 && grants.length > 0 && grants[0] == 0) enableBackground();
    }

    private void syncService() {
        Intent service = new Intent(this, MonitorService.class);
        if (active && autoApply.isChecked() && background.isChecked()) {
            try {
                if (!getSystemService(android.app.NotificationManager.class).areNotificationsEnabled())
                    throw new SecurityException();
                startForegroundService(service);
                return;
            } catch (IllegalStateException | SecurityException e) {
                background.setChecked(false);
                prefs.edit().putBoolean(MonitorService.BACKGROUND, false).apply();
                Toast.makeText(this, "Background checks unavailable. Check notification access.", Toast.LENGTH_LONG).show();
            }
        }
        stopService(service);
    }

    private void restoreDefaults() {
        consent = new android.app.AlertDialog.Builder(this)
            .setTitle("Return to normal?")
            .setMessage("Stop automatic checks and GPS simulation, clear the IP result and reset Meridian’s switches. Phone settings changed by hand stay unchanged.")
            .setNegativeButton("Cancel", null)
            .setPositiveButton("Reset Meridian", (dialog, which) -> {
                prefs.edit().clear().apply();
                options.forEach((key, view) -> view.setChecked("vpn".equals(key) || "zone".equals(key) || "region".equals(key)));
                updateMessage = "Check GitHub for a newer version.";
                url = null;
                download.setVisibility(View.GONE);
                syncService();
                reset();
                refresh();
            }).show();
    }

    private void addTile() {
        if (Build.VERSION.SDK_INT >= 33) {
            getSystemService(android.app.StatusBarManager.class).requestAddTileService(
                new ComponentName(this, MeridianTile.class), "Meridian",
                android.graphics.drawable.Icon.createWithResource(this, R.drawable.tile),
                getMainExecutor(), result -> {
                    String tip = result == 2 ? "Meridian added to Quick Settings."
                        : result == 1 ? "Meridian is already in Quick Settings."
                        : "Swipe down twice and tap Edit to add Meridian.";
                    Toast.makeText(this, tip, Toast.LENGTH_LONG).show();
                });
        } else {
            Toast.makeText(this, "Swipe down twice, tap Edit and drag Meridian into Quick Settings.",
                Toast.LENGTH_LONG).show();
        }
    }

    private boolean canMock() {
        android.app.AppOpsManager ops = getSystemService(android.app.AppOpsManager.class);
        return ops.checkOpNoThrow(android.app.AppOpsManager.OPSTR_MOCK_LOCATION,
            android.os.Process.myUid(), getPackageName()) == android.app.AppOpsManager.MODE_ALLOWED;
    }

    private void askForMock(Switch s) {
        boolean allowed = canMock();
        consent = new android.app.AlertDialog.Builder(this)
            .setTitle(allowed ? "Simulate GPS while open?" : "Select Meridian as your mock location app")
            .setMessage(allowed
                ? "With Auto-apply on, apps using Android GPS may receive simulated coordinates near your IP location. Other location sources can differ. This stops when you leave Meridian or turn it off."
                : "In Developer options, choose Select mock location app → Meridian. Return here and switch on GPS simulation to confirm.")
            .setNegativeButton("Cancel", null)
            .setPositiveButton(allowed ? "Allow simulation" : "Developer options", (dialog, which) -> {
                if (allowed && canMock()) {
                    s.setChecked(true);
                    setOption("mock", true);
                } else open(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS));
            }).show();
    }

    private void stopMock() {
        if (testing) {
            try {
                gps.removeTestProvider(android.location.LocationManager.GPS_PROVIDER);
                testing = false;
            } catch (SecurityException | IllegalArgumentException e) {
                gpsStatus.setText("Check the mock location selection in Developer options.");
                return;
            }
        }
        gpsStatus.setText(prefs.getBoolean("mock", false) ? "GPS simulation paused" : "Uses Android’s mock location setting.");
    }

    private void applyMock(JSONObject result) {
        if (!prefs.getBoolean("mock", false)) return;
        if (!canMock() || !result.has("latitude") || !gps.isLocationEnabled()) {
            stopMock();
            gpsStatus.setText(!canMock() ? "Select Meridian in Developer options."
                : !gps.isLocationEnabled() ? "Turn on Location services to simulate GPS." : "No verified coordinates.");
            return;
        }
        String provider = android.location.LocationManager.GPS_PROVIDER;
        try {
            if (!testing) {
                gps.addTestProvider(provider, false, true, false, false, false, false, false,
                    android.location.Criteria.POWER_LOW, android.location.Criteria.ACCURACY_FINE);
                testing = true;
                gps.setTestProviderEnabled(provider, true);
            }
            android.location.Location point = new android.location.Location(provider);
            point.setLatitude(result.optDouble("latitude"));
            point.setLongitude(result.optDouble("longitude"));
            point.setAccuracy(25000);
            point.setTime(System.currentTimeMillis());
            point.setElapsedRealtimeNanos(SystemClock.elapsedRealtimeNanos());
            gps.setTestProviderLocation(provider, point);
            gpsStatus.setText("Simulated GPS · Approximate IP location");
        } catch (SecurityException | IllegalArgumentException e) {
            stopMock();
            gpsStatus.setText("Android could not start GPS simulation.");
        }
    }

    private void showClock() {
        if (clockFormat == null) {
            clock.setVisibility(View.GONE);
            return;
        }
        clock.setText(clockFormat.format(new Date()));
        clock.setVisibility(View.VISIBLE);
    }

    private void open(Intent intent) {
        try { startActivity(intent); }
        catch (ActivityNotFoundException | SecurityException e) {
            Toast.makeText(this, "No app can open this on this device.", Toast.LENGTH_LONG).show();
        }
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        cm = getSystemService(ConnectivityManager.class);
        prefs = getPreferences(MODE_PRIVATE);
        gps = getSystemService(android.location.LocationManager.class);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(BG);
        scroll.setOnApplyWindowInsetsListener((v, i) -> {
            v.setPadding(i.getSystemWindowInsetLeft(), i.getSystemWindowInsetTop(),
                i.getSystemWindowInsetRight(), i.getSystemWindowInsetBottom());
            return i.consumeSystemWindowInsets();
        });
        root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setPadding(dp(18), dp(14), dp(18), dp(30));
        scroll.addView(root);
        TextView title = text(root, "Meridian", 27, INK);
        title.setCompoundDrawablePadding(dp(10));
        android.graphics.drawable.Drawable mark = getDrawable(R.mipmap.launcher);
        mark.setBounds(0, 0, dp(52), dp(52));
        title.setCompoundDrawables(mark, null, null, null);
        title.setGravity(Gravity.CENTER_VERTICAL);
        button(root, "Add to Quick Settings", false, this::addTile);
        LinearLayout automation = card("Automation");
        toggle(automation, "Auto-apply", AUTO, false);
        clock = text(automation, "", 21, MINT);
        clock.setVisibility(View.GONE);
        scope = text(automation, "", 14, MUTED);
        toggle(automation, "Local date & time zone", "zone", true);
        toggle(automation, "Regional formats", "region", true);
        text(automation, "Date and region apply to Meridian’s clock.", 13, MUTED);
        toggle(automation, "Simulate GPS", "mock", false);
        gpsStatus = text(automation, "", 13, MUTED);
        stopMock();
        toggle(automation, "VPN only", "vpn", true);
        toggle(automation, "Keep checking in background", MonitorService.BACKGROUND, false);
        button(automation, "Return to normal", false, this::restoreDefaults);
        LinearLayout network = card("Network location");
        route = text(network, "", 14, MINT);
        location = text(network, "IP not checked", 23, INK);
        location.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        address = text(network, "", 15, MUTED);
        address.setMinHeight(dp(48));
        address.setGravity(Gravity.CENTER_VERTICAL);
        address.setOnClickListener(v -> address.setText(address.getText().equals(ip)
            ? "Show public IP" : ip));
        address.setVisibility(View.GONE);
        text(network, "IP checks use ipwho.is via Android’s active network.", 13, MUTED);
        lookup = button(network, "Check public IP", true, () -> request(false));
        iranNotice = text(network, "One direct check shares your IP with api.ipmyp.ir using network DNS. No settings change.", 13, MUTED);
        iran = button(network, "Check via IPMYP · Iran", false, this::checkIran);
        button(network, "VPN settings", false, () -> open(new Intent(Settings.ACTION_VPN_SETTINGS)));

        LinearLayout settings = card("Device settings");
        system = text(settings, "", 15, INK);
        text(settings, "Compare with the IP result above. Android requires you to make changes in Settings.", 13, MUTED);
        button(settings, "Date & time", false, () -> open(new Intent(Settings.ACTION_DATE_SETTINGS)));
        button(settings, "Language & region", false, () -> open(new Intent(Settings.ACTION_LOCALE_SETTINGS)));
        button(settings, "Location services", false, () -> open(new Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS)));
        dns = text(settings, "", 14, MUTED);
        button(settings, "Network & Private DNS", false, () -> open(new Intent(Settings.ACTION_WIRELESS_SETTINGS)));

        LinearLayout updates = card("App updates");
        release = text(updates, "Check GitHub for a newer version.", 15, INK);
        release.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        toggle(updates, "Daily checks while open", "daily", false);
        check = button(updates, "Check for updates", false, () -> request(true));
        download = button(updates, "Download", true, () -> {
            if (url != null && allowed(cm.getActiveNetwork())) open(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        });
        download.setVisibility(View.GONE);
        try {
            text(updates, "Meridian v" + getPackageManager().getPackageInfo(getPackageName(), 0).versionName
                + "  ·  Downloads open in your browser.", 13, MUTED);
        } catch (android.content.pm.PackageManager.NameNotFoundException ignored) {}
        setContentView(scroll);
        handleTile(getIntent());
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        handleTile(intent);
    }

    private void handleTile(Intent intent) {
        if (MeridianTile.ENABLE.equals(intent.getAction())) {
            intent.setAction(null);
            if (!prefs.getBoolean(AUTO, false) && (consent == null || !consent.isShowing())) {
                autoApply.performClick();
            }
        }
    }

    private static boolean vpn(ConnectivityManager cm, Network n) {
        NetworkCapabilities caps = n == null ? null : cm.getNetworkCapabilities(n);
        return caps != null && caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
    }
    private boolean allowed(Network n) {
        return allowed(cm, prefs, n);
    }
    static boolean allowed(ConnectivityManager cm, SharedPreferences prefs, Network n) {
        return n != null && (!prefs.getBoolean("vpn", true) || vpn(cm, n));
    }
    private void reset() {
        generation++;
        iran.setEnabled(true);
        stopMock();
        locating = updating = false;
        nextLookup = 0;
        clockFormat = null;
        unsupportedZone = false;
        showClock();
        ip = null;
        address.setVisibility(View.GONE);
        location.setText("IP not checked");
        release.setText(updateMessage);
    }
    private void refresh() {
        if (!active) return;
        Network n = cm.getActiveNetwork();
        boolean tunnel = vpn(cm, n);
        if (!testing) gpsStatus.setText(!gps.isLocationEnabled() ? "Device location is off"
            : !canMock() ? "Mock location not authorized"
            : "Mock location allowed · Simulation off");
        if (!Objects.equals(last, n) || tunnel != wasVpn) {
            last = n;
            wasVpn = tunnel;
            reset();
        }
        boolean ok = allowed(n);
        showClock();
        scope.setText(!autoApply.isChecked() ? "Off · Check manually or allow Meridian to follow your IP."
            : !ok ? "Paused · Waiting for an eligible network."
            : !prefs.getBoolean("zone", true) && !prefs.getBoolean("region", true)
                ? "IP checks on · Clock off"
            : unsupportedZone ? "This time zone isn’t available on this Android version."
            : clockFormat == null ? "On · Waiting for a verified IP location."
            : "Applied in Meridian · Updates every 3 minutes.");
        route.setText(n == null ? "Offline" : tunnel ? "VPN connected" : ok ? "Direct connection" : "Waiting for VPN");
        route.setTextColor(tunnel ? MINT : MUTED);
        system.setText(TimeZone.getDefault().getID() + "  ·  " + Locale.getDefault().toLanguageTag());
        LinkProperties lp = n == null ? null : cm.getLinkProperties(n);
        dns.setText(lp == null ? "Private DNS status unavailable" :
            lp.isPrivateDnsActive() ? "Private DNS active" : "Private DNS not active on this network");
        iran.setVisibility(n != null && !tunnel ? View.VISIBLE : View.GONE);
        iranNotice.setVisibility(iran.getVisibility());
        lookup.setEnabled(ok && !locating);
        check.setEnabled(ok && !updating);
        download.setEnabled(ok);
        lookup.setAlpha(lookup.isEnabled() ? 1f : .52f);
        check.setAlpha(check.isEnabled() ? 1f : .52f);
        if (!ok) {
            location.setText(n == null ? "No network" : "Connect a VPN or turn off VPN only");
            release.setText(n == null ? "Offline" : "Waiting for VPN");
            return;
        }
        long now = SystemClock.elapsedRealtime();
        if (autoApply.isChecked() && !locating && now >= nextLookup) request(false);
        if (prefs.getBoolean("daily", false) && !updating && now >= nextUpdate) request(true);
    }

    private void request(boolean update) {
        Network n = cm.getActiveNetwork();
        if (!allowed(n) || !Objects.equals(n, last) || (update ? updating : locating)) return;
        int token = generation;
        if (update) {
            updating = true;
            check.setEnabled(false);
            release.setText("Checking GitHub…");
        } else {
            locating = true;
            lookup.setEnabled(false);
            address.setVisibility(View.GONE);
            ip = null;
            location.setText("Checking IP…");
        }
        worker.execute(() -> {
            if (generation != token) return;
            JSONObject response = fetch(cm, prefs, n, update);
            String error = response.optString("error", null);
            JSONObject result = error == null ? response : null;
            main.post(() -> {
                if (!active || generation != token) return;
                if (!n.equals(cm.getActiveNetwork()) || !allowed(n)) {
                    reset();
                    refresh();
                    return;
                }
                long now = SystemClock.elapsedRealtime();
                if (update) {
                    updating = false;
                    nextUpdate = now + (result == null ? 3600000L : 86400000L);
                    url = result == null ? null : result.optString("url", null);
                    updateMessage = result == null ? error :
                        url == null ? "You’re up to date." : "Available: " + result.optString("tag");
                    release.setText(updateMessage);
                    download.setVisibility(url == null ? View.GONE : View.VISIBLE);
                    download.setText(result != null && result.optBoolean("apk") ? "Download APK" : "View release");
                } else {
                    locating = false;
                    nextLookup = now + 180000;
                    unsupportedZone = false;
                    if (result == null) {
                        stopMock();
                        clockFormat = null;
                        location.setText(error);
                    } else {
                        if (autoApply.isChecked()) applyMock(result);
                        boolean zoneOn = prefs.getBoolean("zone", true);
                        boolean regionOn = prefs.getBoolean("region", true);
                        if (autoApply.isChecked() && (zoneOn || regionOn)) {
                            Locale locale = regionOn ? Locale.forLanguageTag(result.optString("locale"))
                                : Locale.getDefault();
                            TimeZone zone = zoneOn ? TimeZone.getTimeZone(result.optString("zone"))
                                : TimeZone.getDefault();
                            if (!zoneOn || zone.getID().equals(result.optString("zone"))) {
                                clockFormat = java.text.DateFormat.getDateTimeInstance(
                                    java.text.DateFormat.MEDIUM, java.text.DateFormat.SHORT, locale);
                                clockFormat.setTimeZone(zone);
                            } else {
                                clockFormat = null;
                                unsupportedZone = true;
                            }
                        }
                        ip = result.optString("ip");
                        location.setText(result.optString("country") + "\n" + result.optString("zone")
                            + "  ·  " + result.optString("locale"));
                        address.setText("Show public IP");
                        address.setVisibility(View.VISIBLE);
                    }
                }
                refresh();
            });
        });
    }

    private static JSONObject failure(String message) {
        return new JSONObject(Collections.singletonMap("error", message));
    }

    private void checkIran() {
        Network n = cm.getActiveNetwork();
        if (n == null || !n.equals(last) || vpn(cm, n)) {
            refresh();
            return;
        }
        int token = generation;
        iran.setEnabled(false);
        worker.execute(() -> {
            if (generation != token) return;
            JSONObject result = fetch(cm, prefs, n, false, true);
            main.post(() -> {
                if (!active || generation != token) return;
                iran.setEnabled(true);
                if (!n.equals(cm.getActiveNetwork()) || vpn(cm, n)) {
                    refresh();
                    return;
                }
                new android.app.AlertDialog.Builder(this).setTitle("Direct IP · IPMYP")
                    .setMessage(result.optString("ip", result.optString("error")))
                    .setPositiveButton("Close", null).show();
            });
        });
    }

    static JSONObject fetch(ConnectivityManager cm, SharedPreferences prefs, Network network, boolean update) {
        return fetch(cm, prefs, network, update, false);
    }

    private static JSONObject fetch(ConnectivityManager cm, SharedPreferences prefs, Network network, boolean update, boolean domestic) {
        HttpsURLConnection c = null;
        try {
            if (!network.equals(cm.getActiveNetwork()) || (domestic ? vpn(cm, network) : !allowed(cm, prefs, network))) return failure("Network changed. Try again.");
            c = (HttpsURLConnection)network.openConnection(new java.net.URL(domestic ? "https://api.ipmyp.ir/" : update ? API : "https://ipwho.is/"));
            c.setInstanceFollowRedirects(false);
            c.setConnectTimeout(8000);
            c.setReadTimeout(8000);
            c.setUseCaches(false);
            c.setRequestProperty("User-Agent", "Meridian-Android");
            int status = c.getResponseCode();
            if (status != 200) return failure("Service returned HTTP " + status + ". Try later.");
            try (InputStream in = c.getInputStream(); ByteArrayOutputStream data = new ByteArrayOutputStream()) {
                byte[] buf = new byte[4096];
                for (int count; (count = in.read(buf)) != -1;) {
                    if (data.size() + count > (domestic ? 64 : update ? 262144 : 16384)) return failure("Response too large.");
                    data.write(buf, 0, count);
                }
                String body = new String(data.toByteArray(), StandardCharsets.UTF_8);
                if (domestic) {
                    String ip = body.trim();
                    int family = ip.contains(":") ? android.system.OsConstants.AF_INET6 : android.system.OsConstants.AF_INET;
                    java.net.InetAddress parsed = android.system.Os.inet_pton(family, ip);
                    return parsed == null ? failure("Invalid IPMYP response.") : new JSONObject().put("ip", parsed.getHostAddress());
                }
                String json = validate(body, update);
                return json == null ? failure("Could not verify the result. Try later.") : new JSONObject(json);
            }
        } catch (java.net.SocketTimeoutException e) {
            return failure("Request timed out. Try again.");
        } catch (IOException | org.json.JSONException | SecurityException e) {
            return failure("Could not connect securely. Check your network and retry.");
        } finally {
            if (c != null) c.disconnect();
        }
    }

    private final Runnable tick = new Runnable() {
        public void run() {
            if (!active) return;
            refresh();
            main.postDelayed(this, 15000);
        }
    };
    private final ConnectivityManager.NetworkCallback changes = new ConnectivityManager.NetworkCallback() {
        @Override public void onAvailable(Network n) { refresh(); }
        @Override public void onLost(Network n) { refresh(); }
        @Override public void onCapabilitiesChanged(Network n, NetworkCapabilities caps) { refresh(); }
    };
    @Override protected void onStart() {
        super.onStart();
        autoApply.setChecked(prefs.getBoolean(AUTO, false));
        prefs.registerOnSharedPreferenceChangeListener(onToggle);
        active = true;
        MonitorService.visible(true);
        syncService();
        cm.registerDefaultNetworkCallback(changes, main);
        tick.run();
    }
    @Override protected void onStop() {
        active = false;
        MonitorService.visible(false);
        prefs.unregisterOnSharedPreferenceChangeListener(onToggle);
        cm.unregisterNetworkCallback(changes);
        main.removeCallbacks(tick);
        reset();
        super.onStop();
    }
    @Override protected void onDestroy() {
        if (consent != null) consent.dismiss();
        worker.shutdownNow();
        super.onDestroy();
    }
}
