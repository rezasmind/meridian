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
    private TextView route, location, address, system, release, dns;
    private Button lookup, check, download;
    private String ip, url;
    private String updateMessage = "Check GitHub for a newer version.";
    private Network last;
    private int generation;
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
        s.setOnCheckedChangeListener((v, on) -> {
            prefs.edit().putBoolean(key, on).apply();
            if ("vpn".equals(key)) reset();
            if ("daily".equals(key) && on) nextUpdate = 0;
            if ("auto".equals(key) && on) nextLookup = 0;
            refresh();
        });
        box.addView(s, -1, -2);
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
        title.setCompoundDrawablesWithIntrinsicBounds(getApplicationInfo().icon, 0, 0, 0);
        title.setGravity(Gravity.CENTER_VERTICAL);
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
        toggle(network, "VPN only", "vpn", true);
        toggle(network, "Auto-check while open", "auto", false);
        text(network, "Checks use ipwho.is via Android’s active network. Auto-check repeats every 3 minutes.", 13, MUTED);
        lookup = button(network, "Check public IP", true, () -> request(false));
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
    }

    private boolean vpn(Network n) {
        NetworkCapabilities caps = n == null ? null : cm.getNetworkCapabilities(n);
        return caps != null && caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
    }
    private boolean allowed(Network n) {
        return n != null && (!prefs.getBoolean("vpn", true) || vpn(n));
    }
    private void reset() {
        generation++;
        locating = updating = false;
        nextLookup = 0;
        ip = null;
        address.setVisibility(View.GONE);
        location.setText("IP not checked");
        release.setText(updateMessage);
    }
    private void refresh() {
        if (!active) return;
        Network n = cm.getActiveNetwork();
        boolean tunnel = vpn(n);
        if (!Objects.equals(last, n) || tunnel != wasVpn) {
            last = n;
            wasVpn = tunnel;
            reset();
        }
        boolean ok = allowed(n);
        route.setText(n == null ? "Offline" : tunnel ? "VPN connected" : ok ? "Direct connection" : "Waiting for VPN");
        route.setTextColor(tunnel ? MINT : MUTED);
        system.setText(TimeZone.getDefault().getID() + "  ·  " + Locale.getDefault().toLanguageTag());
        LinkProperties lp = n == null ? null : cm.getLinkProperties(n);
        dns.setText(lp == null ? "Private DNS status unavailable" :
            lp.isPrivateDnsActive() ? "Private DNS active" : "Private DNS not active on this network");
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
        if (prefs.getBoolean("auto", false) && !locating && now >= nextLookup) request(false);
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
            JSONObject response = fetch(n, update);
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
                    if (result == null) location.setText(error);
                    else {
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

    private JSONObject failure(String message) {
        return new JSONObject(Collections.singletonMap("error", message));
    }

    private JSONObject fetch(Network network, boolean update) {
        HttpsURLConnection c = null;
        try {
            if (!network.equals(cm.getActiveNetwork()) || !allowed(network)) return failure("Network changed. Try again.");
            c = (HttpsURLConnection)network.openConnection(new java.net.URL(update ? API : "https://ipwho.is/"));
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
                    if (data.size() + count > (update ? 262144 : 16384)) return failure("Response too large.");
                    data.write(buf, 0, count);
                }
                String json = validate(new String(data.toByteArray(), StandardCharsets.UTF_8), update);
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
    };
    @Override protected void onStart() {
        super.onStart();
        active = true;
        cm.registerDefaultNetworkCallback(changes, main);
        tick.run();
    }
    @Override protected void onStop() {
        active = false;
        cm.unregisterNetworkCallback(changes);
        main.removeCallbacks(tick);
        reset();
        super.onStop();
    }
    @Override protected void onDestroy() {
        worker.shutdownNow();
        super.onDestroy();
    }
}
