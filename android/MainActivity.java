package app.meridian.mobile;

import android.app.Activity;
import android.content.*;
import android.content.res.ColorStateList;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.net.*;
import android.os.*;
import android.provider.Settings;
import android.service.quicksettings.TileService;
import android.text.TextUtils;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.text.DateFormat;
import java.util.*;
import java.util.concurrent.*;
import javax.net.ssl.HttpsURLConnection;
import org.json.JSONObject;

public final class MainActivity extends Activity {
    static { System.loadLibrary("meridian_android"); }
    private static native String validate(String body, boolean release);

    static final String AUTO = "applyClockV1";
    private static final String API = "https://api.github.com/repos/rezasmind/meridian/releases/latest";
    private static final int BG = 0xff090a10, CARD = 0xd6151621, INK = 0xfff6f5fc,
        MUTED = 0xff9f9fb8, LILAC = 0xffb89eff, MINT = 0xff6cf0c6, AMBER = 0xfff0c982;

    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private ConnectivityManager cm;
    private SharedPreferences prefs;

    // Home stage views
    private FrameLayout homePage;
    private GlobeView globeView;
    private PowerOrbView orbView;
    private TextView routeBadge, eyebrow, headline, subline, ipChip, mockChip, tzFixChip, orbCaption, updateDot, updatePill;
    private LinearLayout activeMeta;
    private boolean showIp;
    private boolean pendingActivate;
    private boolean pendingInstallApk;
    private boolean askedNotif;

    // Settings overlay views
    private LinearLayout settingsPage;
    private ScrollView settingsScroll;
    private LinearLayout settingsContent;
    private TextView sysInfo, dnsInfo, mockDetail, batteryStatus, releaseInfo, iranNotice;
    private Button checkBtn, installBtn, batteryBtn, iranBtn;
    private final Map<String, Switch> switches = new HashMap<>();
    private String updateUrl, updateChecksumsUrl, updateTag;
    private boolean updateCanInstall, installingUpdate;
    private String updateMessage = "Check GitHub for a newer version.";
    private boolean updating, visible;
    private long nextUpdate;
    private android.app.AlertDialog dialog;

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private GradientDrawable pill(int fill, int stroke, int radiusDp) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(fill);
        bg.setCornerRadius(dp(radiusDp));
        if (stroke != 0) bg.setStroke(dp(1), stroke);
        return bg;
    }

    private TextView label(ViewGroup parent, String text, int sp, int color, boolean medium) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(sp);
        tv.setTextColor(color);
        if (medium) tv.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        parent.addView(tv);
        return tv;
    }

    private LinearLayout card(String title) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setBackground(pill(CARD, 0x18ffffff, 20));
        box.setPadding(dp(18), dp(15), dp(18), dp(16));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.topMargin = dp(14);
        settingsContent.addView(box, lp);
        TextView h = label(box, title, 15, LILAC, true);
        h.setPadding(0, 0, 0, dp(6));
        return box;
    }

    private Button actionBtn(LinearLayout box, String title, boolean primary, Runnable onClick) {
        Button b = new Button(this);
        b.setText(title);
        b.setAllCaps(false);
        b.setTextSize(14);
        b.setTextColor(primary ? BG : INK);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        b.setMinHeight(dp(46));
        b.setBackground(new android.graphics.drawable.RippleDrawable(
            ColorStateList.valueOf(0x33ffffff),
            pill(primary ? LILAC : 0x16ffffff, primary ? 0 : 0x22ffffff, 13), null));
        b.setOnClickListener(v -> onClick.run());
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.topMargin = dp(8);
        box.addView(b, lp);
        return b;
    }

    private Switch addSwitch(LinearLayout box, String title, String key, boolean defVal) {
        Switch sw = new Switch(this);
        sw.setText(title);
        sw.setTextSize(14);
        sw.setTextColor(INK);
        sw.setMinHeight(dp(48));
        sw.setThumbTintList(new ColorStateList(new int[][]{{android.R.attr.state_checked}, {}},
            new int[]{MINT, MUTED}));
        sw.setTrackTintList(new ColorStateList(new int[][]{{android.R.attr.state_checked}, {}},
            new int[]{0x666cf0c6, 0x33ffffff}));
        sw.setChecked(prefs.getBoolean(key, defVal));
        sw.setSaveEnabled(false);
        switches.put(key, sw);
        sw.setOnClickListener(v -> {
            boolean on = sw.isChecked();
            if ("mock".equals(key) && on && !MockLocationEngine.canMock(this)) {
                sw.setChecked(false);
                promptMockPermission(false);
                return;
            }
            prefs.edit().putBoolean(key, on).apply();
            if ("daily".equals(key) && on) nextUpdate = 0;
            if (prefs.getBoolean(AUTO, false)) sendService(MonitorService.ACTION_CHECK_NOW);
            render();
        });
        box.addView(sw, -1, -2);
        return sw;
    }

    @Override protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Window win = getWindow();
        win.setStatusBarColor(Color.TRANSPARENT);
        win.setNavigationBarColor(Color.TRANSPARENT);
        win.getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);

        cm = getSystemService(ConnectivityManager.class);
        prefs = getPreferences(MODE_PRIVATE);
        if (!prefs.contains("mock")) prefs.edit().putBoolean("mock", true).apply();
        if (!prefs.contains("daily")) prefs.edit().putBoolean("daily", true).apply();

        FrameLayout deck = new FrameLayout(this);
        deck.setBackgroundColor(BG);

        buildHomeStage();
        buildSettingsOverlay();
        deck.addView(homePage, new FrameLayout.LayoutParams(-1, -1));
        deck.addView(settingsPage, new FrameLayout.LayoutParams(-1, -1));
        settingsPage.setVisibility(View.GONE);

        deck.setOnApplyWindowInsetsListener((v, insets) -> {
            int top = insets.getSystemWindowInsetTop();
            int bottom = insets.getSystemWindowInsetBottom();
            homePage.getChildAt(1).setPadding(dp(20), top + dp(14), dp(20), bottom + dp(18));
            settingsPage.setPadding(0, top, 0, bottom);
            return insets.consumeSystemWindowInsets();
        });

        setContentView(deck);
        handleTileIntent(getIntent());
    }

    private void buildHomeStage() {
        homePage = new FrameLayout(this);
        homePage.setBackgroundColor(BG);

        // Full-bleed animated 3D half-globe anchored at bottom
        globeView = new GlobeView(this);
        homePage.addView(globeView, new FrameLayout.LayoutParams(-1, -1));

        // Foreground minimal UI overlay
        LinearLayout ui = new LinearLayout(this);
        ui.setOrientation(LinearLayout.VERTICAL);
        ui.setGravity(Gravity.CENTER_HORIZONTAL);
        homePage.addView(ui, new FrameLayout.LayoutParams(-1, -1));

        // Minimal top bar
        LinearLayout topbar = new LinearLayout(this);
        topbar.setOrientation(LinearLayout.HORIZONTAL);
        topbar.setGravity(Gravity.CENTER_VERTICAL);
        ui.addView(topbar, new LinearLayout.LayoutParams(-1, -2));

        ImageView mark = new ImageView(this);
        mark.setImageDrawable(getDrawable(R.mipmap.launcher));
        LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(dp(30), dp(30));
        mlp.rightMargin = dp(9);
        topbar.addView(mark, mlp);

        TextView brand = label(topbar, "Meridian", 17, INK, true);
        brand.setLetterSpacing(-0.02f);

        routeBadge = new TextView(this);
        routeBadge.setTextSize(11);
        routeBadge.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        routeBadge.setPadding(dp(10), dp(4), dp(10), dp(4));
        LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(-2, -2);
        rlp.leftMargin = dp(10);
        topbar.addView(routeBadge, rlp);

        View spacer = new View(this);
        topbar.addView(spacer, new LinearLayout.LayoutParams(0, 1, 1f));

        updatePill = new TextView(this);
        updatePill.setTextSize(11);
        updatePill.setTextColor(MINT);
        updatePill.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        updatePill.setPadding(dp(10), dp(6), dp(10), dp(6));
        updatePill.setBackground(pill(0x206cf0c6, 0x506cf0c6, 99));
        updatePill.setVisibility(View.GONE);
        updatePill.setOnClickListener(v -> {
            showSettings(true);
            settingsScroll.post(() -> settingsScroll.fullScroll(View.FOCUS_DOWN));
        });
        LinearLayout.LayoutParams uplp = new LinearLayout.LayoutParams(-2, -2);
        uplp.rightMargin = dp(8);
        topbar.addView(updatePill, uplp);

        FrameLayout gearWrap = new FrameLayout(this);
        TextView gear = new TextView(this);
        gear.setText("⚙");
        gear.setTextSize(19);
        gear.setTextColor(INK);
        gear.setGravity(Gravity.CENTER);
        gear.setBackground(pill(0x14ffffff, 0x20ffffff, 13));
        gear.setContentDescription("Open settings");
        gear.setOnClickListener(v -> showSettings(true));
        gearWrap.addView(gear, new FrameLayout.LayoutParams(dp(40), dp(40)));

        updateDot = new TextView(this);
        updateDot.setBackground(pill(MINT, 0, 5));
        FrameLayout.LayoutParams dlp = new FrameLayout.LayoutParams(dp(8), dp(8), Gravity.TOP | Gravity.END);
        dlp.topMargin = dp(6);
        dlp.rightMargin = dp(6);
        updateDot.setVisibility(View.GONE);
        gearWrap.addView(updateDot, dlp);
        topbar.addView(gearWrap, new LinearLayout.LayoutParams(dp(40), dp(40)));

        // Upper-center status & location hero block
        LinearLayout hero = new LinearLayout(this);
        hero.setOrientation(LinearLayout.VERTICAL);
        hero.setGravity(Gravity.CENTER_HORIZONTAL);
        LinearLayout.LayoutParams hlp = new LinearLayout.LayoutParams(-1, -2);
        hlp.topMargin = dp(30);
        ui.addView(hero, hlp);

        eyebrow = new TextView(this);
        eyebrow.setTextSize(11);
        eyebrow.setLetterSpacing(0.11f);
        eyebrow.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        eyebrow.setPadding(dp(13), dp(5), dp(13), dp(5));
        hero.addView(eyebrow, new LinearLayout.LayoutParams(-2, -2));

        headline = label(hero, "Meridian", 33, INK, true);
        headline.setGravity(Gravity.CENTER);
        headline.setSingleLine(true);
        headline.setEllipsize(TextUtils.TruncateAt.END);
        headline.setLetterSpacing(-0.03f);
        LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(-1, -2);
        tlp.topMargin = dp(12);
        headline.setLayoutParams(tlp);

        subline = label(hero, "", 13, MUTED, false);
        subline.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(-2, -2);
        slp.topMargin = dp(6);
        subline.setLayoutParams(slp);
        subline.setOnClickListener(v -> {
            if (prefs.getBoolean(AUTO, false) && prefs.getBoolean("vpn", true) && !vpn(cm, cm.getActiveNetwork())) {
                prefs.edit().putBoolean("vpn", false).apply();
                Switch vpnSw = switches.get("vpn");
                if (vpnSw != null) vpnSw.setChecked(false);
                sendService(MonitorService.ACTION_CHECK_NOW);
                render();
            }
        });

        activeMeta = new LinearLayout(this);
        activeMeta.setOrientation(LinearLayout.VERTICAL);
        activeMeta.setGravity(Gravity.CENTER_HORIZONTAL);
        LinearLayout.LayoutParams amlp = new LinearLayout.LayoutParams(-1, -2);
        amlp.topMargin = dp(10);
        hero.addView(activeMeta, amlp);

        ipChip = new TextView(this);
        ipChip.setTextSize(12);
        ipChip.setTypeface(Typeface.MONOSPACE);
        ipChip.setTextColor(0xffdbd9f2);
        ipChip.setPadding(dp(12), dp(6), dp(12), dp(6));
        ipChip.setBackground(pill(0xaa161826, 0x22ffffff, 99));
        ipChip.setOnClickListener(v -> {
            showIp = !showIp;
            render();
        });
        activeMeta.addView(ipChip, new LinearLayout.LayoutParams(-2, -2));

        mockChip = new TextView(this);
        mockChip.setTextSize(11);
        mockChip.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        mockChip.setPadding(dp(11), dp(4), dp(11), dp(4));
        LinearLayout.LayoutParams mclp = new LinearLayout.LayoutParams(-2, -2);
        mclp.topMargin = dp(7);
        mockChip.setOnClickListener(v -> {
            if (!MockLocationEngine.isLocationEnabled(this)) {
                openIntent(new Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS));
            } else if (!MockLocationEngine.canMock(this)) {
                promptMockPermission(false);
            }
        });
        activeMeta.addView(mockChip, mclp);

        tzFixChip = new TextView(this);
        tzFixChip.setTextSize(11);
        tzFixChip.setTextColor(LILAC);
        tzFixChip.setPadding(dp(11), dp(4), dp(11), dp(4));
        tzFixChip.setBackground(pill(0x22b89eff, 0x44b89eff, 99));
        LinearLayout.LayoutParams tzlp = new LinearLayout.LayoutParams(-2, -2);
        tzlp.topMargin = dp(6);
        tzFixChip.setOnClickListener(v -> {
            String targetTz = prefs.getString(MonitorService.K_ZONE, "");
            if (!targetTz.isEmpty()) {
                ClipboardManager clip = getSystemService(ClipboardManager.class);
                if (clip != null) clip.setPrimaryClip(ClipData.newPlainText("Time zone", targetTz));
                Toast.makeText(this, "Copied " + targetTz + " · Select in Date & time", Toast.LENGTH_LONG).show();
            }
            openIntent(new Intent(Settings.ACTION_DATE_SETTINGS));
        });
        activeMeta.addView(tzFixChip, tzlp);

        // Single centerpiece Power Toggle Orb hovering cleanly over the rising half-globe
        orbView = new PowerOrbView(this);
        LinearLayout.LayoutParams olp = new LinearLayout.LayoutParams(dp(178), dp(178));
        olp.topMargin = dp(20);
        ui.addView(orbView, olp);
        orbView.setOnClickListener(v -> onMasterToggle());

        orbCaption = label(ui, "OFF · Tap to sync to IP", 13, 0xffc6c4dc, true);
        orbCaption.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(-2, -2);
        clp.topMargin = dp(2);
        orbCaption.setLayoutParams(clp);
    }

    private void buildSettingsOverlay() {
        settingsPage = new LinearLayout(this);
        settingsPage.setOrientation(LinearLayout.VERTICAL);
        settingsPage.setBackgroundColor(BG);

        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(16), dp(12), dp(16), dp(12));
        header.setBackgroundColor(0xcc0d0e17);
        settingsPage.addView(header, new LinearLayout.LayoutParams(-1, -2));

        TextView back = new TextView(this);
        back.setText("← Globe");
        back.setTextSize(14);
        back.setTextColor(INK);
        back.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        back.setPadding(dp(14), dp(8), dp(14), dp(8));
        back.setBackground(pill(0x14ffffff, 0x22ffffff, 12));
        back.setOnClickListener(v -> showSettings(false));
        header.addView(back, new LinearLayout.LayoutParams(-2, -2));

        TextView title = label(header, "Settings", 17, INK, true);
        LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(-2, -2);
        tlp.leftMargin = dp(14);
        title.setLayoutParams(tlp);

        settingsScroll = new ScrollView(this);
        settingsContent = new LinearLayout(this);
        settingsContent.setOrientation(LinearLayout.VERTICAL);
        settingsContent.setPadding(dp(16), dp(6), dp(16), dp(28));
        settingsScroll.addView(settingsContent);
        settingsPage.addView(settingsScroll, new LinearLayout.LayoutParams(-1, 0, 1f));

        // Card 1: Protection & Automation
        LinearLayout autoCard = card("Protection & sync");
        addSwitch(autoCard, "VPN only", "vpn", true);
        addSwitch(autoCard, "GPS, Network & Fused mock", "mock", true);
        mockDetail = label(autoCard, "", 12, MUTED, false);
        mockDetail.setPadding(0, 0, 0, dp(6));
        addSwitch(autoCard, "Time zone & synced clock", "zone", true);
        addSwitch(autoCard, "System clock sync (rooted devices)", "root_tz", false);
        addSwitch(autoCard, "Regional date formats", "region", true);
        actionBtn(autoCard, "Add Quick Settings tile", false, this::addTile);

        // Card 2: Stay active when closed (Background survival)
        LinearLayout bgCard = card("Stay active when closed");
        batteryStatus = label(bgCard, "", 13, MINT, true);
        label(bgCard, "Meridian runs as a persistent foreground service with swipe-away revival and boot recovery. Disable battery optimization so your phone never stops it.", 12, MUTED, false)
            .setPadding(0, dp(4), 0, dp(4));
        batteryBtn = actionBtn(bgCard, "Allow unrestricted background", false, this::requestBatteryExemption);

        // Card 3: Network & Direct IP (Iran)
        LinearLayout netCard = card("Network & Iran direct IP");
        dnsInfo = label(netCard, "", 13, MUTED, false);
        iranNotice = label(netCard, "Check direct IP via api.ipmyp.ir without Cloudflare DNS. Display only.", 12, MUTED, false);
        iranNotice.setPadding(0, dp(6), 0, 0);
        iranBtn = actionBtn(netCard, "Check via IPMYP · Iran", false, this::checkIran);
        actionBtn(netCard, "VPN settings", false, () -> openIntent(new Intent(Settings.ACTION_VPN_SETTINGS)));
        actionBtn(netCard, "Network & Private DNS", false, () -> openIntent(new Intent(Settings.ACTION_WIRELESS_SETTINGS)));

        // Card 4: Android system controls
        LinearLayout devCard = card("Device controls");
        sysInfo = label(devCard, "", 13, INK, false);
        label(devCard, "Select Meridian in Developer options so GPS, Network and Fused providers lock cleanly in the background.", 12, MUTED, false)
            .setPadding(0, dp(4), 0, dp(4));
        actionBtn(devCard, "Developer options (Mock app)", false, () -> openIntent(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)));
        actionBtn(devCard, "Date & time", false, () -> openIntent(new Intent(Settings.ACTION_DATE_SETTINGS)));
        actionBtn(devCard, "Language & region", false, () -> openIntent(new Intent(Settings.ACTION_LOCALE_SETTINGS)));
        actionBtn(devCard, "Location services", false, () -> openIntent(new Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS)));

        // Card 5: In-App Updates
        LinearLayout updCard = card("In-app updates");
        releaseInfo = label(updCard, updateMessage, 14, INK, false);
        addSwitch(updCard, "Automatic update checks", "daily", true);
        checkBtn = actionBtn(updCard, "Check for updates", false, this::checkUpdates);
        installBtn = actionBtn(updCard, "Update in app", true, this::installUpdateInApp);
        installBtn.setVisibility(View.GONE);
        try {
            String ver = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
            label(updCard, "Meridian v" + ver + " · Downloads verify SHA-256 before installing", 12, MUTED, false)
                .setPadding(0, dp(8), 0, 0);
        } catch (android.content.pm.PackageManager.NameNotFoundException ignored) {}
    }

    private boolean isBatteryUnrestricted() {
        PowerManager pm = getSystemService(PowerManager.class);
        return pm != null && pm.isIgnoringBatteryOptimizations(getPackageName());
    }

    private void requestBatteryExemption() {
        if (isBatteryUnrestricted()) {
            Toast.makeText(this, "Background activity is already unrestricted.", Toast.LENGTH_SHORT).show();
            return;
        }
        try {
            startActivity(new Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                Uri.parse("package:" + getPackageName())));
        } catch (ActivityNotFoundException | SecurityException e) {
            openIntent(new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS));
        }
    }

    private void showSettings(boolean show) {
        settingsPage.setVisibility(show ? View.VISIBLE : View.GONE);
        render();
    }

    @Override public void onBackPressed() {
        if (settingsPage.getVisibility() == View.VISIBLE) {
            showSettings(false);
            return;
        }
        super.onBackPressed();
    }

    private void onMasterToggle() {
        boolean currentlyOn = prefs.getBoolean(AUTO, false);
        if (currentlyOn) {
            turnOffToNormal();
            return;
        }
        if (prefs.getBoolean("mock", true) && !MockLocationEngine.canMock(this)) {
            promptMockPermission(true);
            return;
        }
        activateNow();
    }

    private void promptMockPermission(boolean activateAfter) {
        if (dialog != null && dialog.isShowing()) dialog.dismiss();
        pendingActivate = activateAfter;
        android.app.AlertDialog.Builder b = new android.app.AlertDialog.Builder(this)
            .setTitle("Enable GPS protection")
            .setMessage("To keep your real location hidden in Maps, Chrome and other apps, open Developer options → Select mock location app → Meridian, then press Back.")
            .setPositiveButton("Developer options", (d, w) ->
                openIntent(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)))
            .setNegativeButton("Cancel", (d, w) -> pendingActivate = false);
        if (activateAfter) {
            b.setNeutralButton("Without GPS mock", (d, w) -> {
                pendingActivate = false;
                prefs.edit().putBoolean("mock", false).apply();
                Switch mockSw = switches.get("mock");
                if (mockSw != null) mockSw.setChecked(false);
                activateNow();
            });
        }
        dialog = b.show();
    }

    private void activateNow() {
        pendingActivate = false;
        if (Build.VERSION.SDK_INT >= 33 && !askedNotif
            && checkSelfPermission("android.permission.POST_NOTIFICATIONS") != 0) {
            askedNotif = true;
            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 26);
        }
        prefs.edit().putBoolean(AUTO, true).apply();
        sendService(MonitorService.ACTION_START);
        updateTile();
        render();
    }

    private void turnOffToNormal() {
        pendingActivate = false;
        showIp = false;
        prefs.edit().putBoolean(AUTO, false).apply();
        sendService(MonitorService.ACTION_STOP);
        MonitorService.clearLive(prefs);
        updateTile();
        render();
    }

    private void sendService(String action) {
        Intent intent = new Intent(this, MonitorService.class).setAction(action);
        try {
            if (MonitorService.ACTION_STOP.equals(action)) {
                startService(intent);
            } else {
                startForegroundService(intent);
            }
        } catch (IllegalStateException | SecurityException e) {
            try { startService(intent); } catch (RuntimeException ignored) {}
        }
    }

    private void updateTile() {
        try {
            TileService.requestListeningState(this, new ComponentName(this, MeridianTile.class));
        } catch (RuntimeException ignored) {}
    }

    @Override public void onRequestPermissionsResult(int code, String[] p, int[] g) {
        super.onRequestPermissionsResult(code, p, g);
        if (code == 26 && prefs.getBoolean(AUTO, false) && !MonitorService.running) {
            sendService(MonitorService.ACTION_START);
        }
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        handleTileIntent(intent);
    }

    private void handleTileIntent(Intent intent) {
        if (intent != null && MeridianTile.ENABLE.equals(intent.getAction())) {
            intent.setAction(null);
            if (!prefs.getBoolean(AUTO, false)) onMasterToggle();
        }
    }

    private void render() {
        if (!visible) return;
        boolean isOn = prefs.getBoolean(AUTO, false);
        Network n = cm.getActiveNetwork();
        boolean tunnel = vpn(cm, n);
        boolean eligible = allowed(cm, prefs, n);
        String liveState = prefs.getString(MonitorService.K_STATE, "off");
        boolean checking = prefs.getBoolean(MonitorService.K_CHECKING, false);

        routeBadge.setText(n == null ? "● Offline" : tunnel ? "● VPN" : "● Direct");
        routeBadge.setTextColor(tunnel ? MINT : MUTED);
        routeBadge.setBackground(pill(tunnel ? 0x1a6cf0c6 : 0x10ffffff,
            tunnel ? 0x386cf0c6 : 0x18ffffff, 99));

        int globeMode = !isOn ? GlobeView.MODE_OFF
            : checking ? GlobeView.MODE_BUSY
            : "waiting".equals(liveState) || !eligible ? GlobeView.MODE_WAITING
            : GlobeView.MODE_ON;

        String latS = prefs.getString(MonitorService.K_LAT, null);
        String lonS = prefs.getString(MonitorService.K_LON, null);
        boolean hasCoords = isOn && latS != null && lonS != null;
        double lat = 0, lon = 0;
        if (hasCoords) {
            try { lat = Double.parseDouble(latS); lon = Double.parseDouble(lonS); }
            catch (NumberFormatException e) { hasCoords = false; }
        }
        globeView.setGlobeState(globeMode, hasCoords, lat, lon);
        orbView.setOrbMode(globeMode);

        if (!isOn) {
            eyebrow.setText("STANDBY · NORMAL");
            eyebrow.setTextColor(MUTED);
            eyebrow.setBackground(pill(0x10ffffff, 0x1affffff, 99));
        } else if (checking) {
            eyebrow.setText("SCANNING NETWORK");
            eyebrow.setTextColor(LILAC);
            eyebrow.setBackground(pill(0x22b89eff, 0x48b89eff, 99));
        } else if (globeMode == GlobeView.MODE_WAITING) {
            eyebrow.setText("WAITING FOR VPN");
            eyebrow.setTextColor(AMBER);
            eyebrow.setBackground(pill(0x1cf0c982, 0x44f0c982, 99));
        } else {
            eyebrow.setText("PROTECTED · SYNCED");
            eyebrow.setTextColor(MINT);
            eyebrow.setBackground(pill(0x1a6cf0c6, 0x446cf0c6, 99));
        }

        String city = prefs.getString(MonitorService.K_CITY, "");
        String country = prefs.getString(MonitorService.K_COUNTRY, "");
        String zone = prefs.getString(MonitorService.K_ZONE, "");
        String localeTag = prefs.getString(MonitorService.K_LOCALE, "");
        String ip = prefs.getString(MonitorService.K_IP, "");
        String err = prefs.getString(MonitorService.K_ERROR, null);
        String mockStatus = prefs.getString(MonitorService.K_MOCK_STATUS, "");

        if (!isOn) {
            headline.setText("Meridian");
            subline.setText(TimeZone.getDefault().getID() + "  ·  " + Locale.getDefault().toLanguageTag());
            subline.setTextColor(MUTED);
            activeMeta.setVisibility(View.GONE);
            orbCaption.setText("OFF · Tap to sync to IP");
        } else if (globeMode == GlobeView.MODE_WAITING) {
            headline.setText(n == null ? "No connection" : "Connect your VPN");
            subline.setText(n == null ? "Waiting for network…" : "Tap here to check direct IP instead");
            subline.setTextColor(LILAC);
            activeMeta.setVisibility(View.GONE);
            orbCaption.setText("ON · Waiting for tunnel");
        } else if (country.isEmpty()) {
            headline.setText(err != null ? "Check failed" : "Locating exit…");
            subline.setText(err != null ? err : "Verifying IP, timezone & coordinates");
            subline.setTextColor(err != null ? 0xffffa6b0 : MUTED);
            activeMeta.setVisibility(View.GONE);
            orbCaption.setText("Checking…");
        } else {
            String place = city.isEmpty() ? country : city + ", " + country;
            headline.setText(place);

            String clockText = zone + "  ·  " + localeTag;
            boolean zoneOn = prefs.getBoolean("zone", true);
            boolean regionOn = prefs.getBoolean("region", true);
            if (zoneOn || regionOn) {
                Locale loc = regionOn ? Locale.forLanguageTag(localeTag) : Locale.getDefault();
                TimeZone tz = zoneOn ? TimeZone.getTimeZone(zone) : TimeZone.getDefault();
                DateFormat df = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT, loc);
                df.setTimeZone(tz);
                clockText = df.format(new Date()) + "  ·  " + zone;
            }
            subline.setText(clockText);
            subline.setTextColor(0xffd7d6ee);

            activeMeta.setVisibility(View.VISIBLE);
            ipChip.setText(showIp ? ip + "  ·  Hide" : "•••.•••.•••.•••  ·  Reveal IP");

            boolean mockOk = mockStatus.contains("locked");
            mockChip.setText(mockStatus.isEmpty() ? "GPS mock ready" : (mockOk ? "● " : "○ ") + mockStatus);
            mockChip.setTextColor(mockOk ? MINT : AMBER);
            mockChip.setBackground(pill(mockOk ? 0x186cf0c6 : 0x18f0c982,
                mockOk ? 0x386cf0c6 : 0x38f0c982, 99));

            boolean sysMatches = TimeZone.getDefault().getID().equals(zone);
            if (zoneOn && !zone.isEmpty() && !sysMatches) {
                tzFixChip.setText("Match device clock → " + zone);
                tzFixChip.setVisibility(View.VISIBLE);
            } else {
                tzFixChip.setVisibility(View.GONE);
            }

            orbCaption.setText(checking ? "Syncing…" : "ON · Tap to return to normal");
        }

        // Settings details
        boolean unrestricted = isBatteryUnrestricted();
        batteryStatus.setText(unrestricted
            ? "● Unrestricted · Stays active after swiping away"
            : "○ Battery restricted · Allow unrestricted to keep running");
        batteryStatus.setTextColor(unrestricted ? MINT : AMBER);
        batteryBtn.setVisibility(unrestricted ? View.GONE : View.VISIBLE);

        sysInfo.setText("Device clock: " + TimeZone.getDefault().getID() + "  ·  " + Locale.getDefault().toLanguageTag());
        mockDetail.setText(!MockLocationEngine.isLocationEnabled(this)
            ? "Android Location is off — enable it to allow GPS simulation."
            : !MockLocationEngine.canMock(this)
                ? "Not authorized — select Meridian in Developer options."
                : "Authorized — locks GPS, Network & Fused providers continuously.");
        LinkProperties lp = n == null ? null : cm.getLinkProperties(n);
        dnsInfo.setText(lp == null ? "Private DNS status unavailable"
            : lp.isPrivateDnsActive() ? "Private DNS active" : "Private DNS not active on this network");
        int iranVis = (n != null && !tunnel) ? View.VISIBLE : View.GONE;
        iranBtn.setVisibility(iranVis);
        iranNotice.setVisibility(iranVis);
        checkBtn.setEnabled(eligible && !updating && !installingUpdate);
        checkBtn.setAlpha(checkBtn.isEnabled() ? 1f : 0.5f);
        releaseInfo.setText(updateMessage);

        boolean hasUpdate = updateUrl != null;
        updateDot.setVisibility(hasUpdate ? View.VISIBLE : View.GONE);
        if (hasUpdate && updateTag != null) {
            updatePill.setText("● Update " + updateTag);
            updatePill.setVisibility(View.VISIBLE);
        } else {
            updatePill.setVisibility(View.GONE);
        }
        installBtn.setVisibility(hasUpdate ? View.VISIBLE : View.GONE);
        installBtn.setEnabled(!installingUpdate && eligible);
        installBtn.setAlpha(installBtn.isEnabled() ? 1f : 0.55f);
        installBtn.setText(installingUpdate ? "Updating…"
            : updateCanInstall ? "Update in app" : "View release");

        long now = SystemClock.elapsedRealtime();
        if (eligible && prefs.getBoolean("daily", true) && !updating && !installingUpdate && now >= nextUpdate) {
            checkUpdates();
        }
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

    private void checkUpdates() {
        Network n = cm.getActiveNetwork();
        if (!allowed(cm, prefs, n) || updating || installingUpdate) return;
        updating = true;
        updateMessage = "Checking GitHub…";
        render();
        worker.execute(() -> {
            JSONObject res = fetch(cm, prefs, n, true);
            main.post(() -> {
                updating = false;
                String err = res.optString("error", null);
                long now = SystemClock.elapsedRealtime();
                nextUpdate = now + (err != null ? 3600000L : 86400000L);
                if (err != null) {
                    updateUrl = null;
                    updateChecksumsUrl = null;
                    updateTag = null;
                    updateCanInstall = false;
                    updateMessage = err;
                } else {
                    updateUrl = res.optString("url", null);
                    updateChecksumsUrl = res.optString("checksums", null);
                    updateTag = res.optString("tag", null);
                    updateCanInstall = res.optBoolean("canInstall", false);
                    updateMessage = updateUrl == null ? "You’re up to date."
                        : "Available: Meridian " + updateTag + " · Verified in-app update ready";
                }
                render();
            });
        });
    }

    private void installUpdateInApp() {
        if (updateUrl == null || installingUpdate) return;
        Network n = cm.getActiveNetwork();
        if (!allowed(cm, prefs, n)) return;
        if (!updateCanInstall || updateChecksumsUrl == null) {
            openIntent(new Intent(Intent.ACTION_VIEW, Uri.parse(updateUrl)));
            return;
        }
        installingUpdate = true;
        updateMessage = "Fetching SHA-256 checksums…";
        render();
        final String sumsUrl = updateChecksumsUrl;
        final String apkUrl = updateUrl;
        worker.execute(() -> {
            File target = ApkProvider.apkFile(this);
            try {
                String sumsBody = downloadTextHttps(n, sumsUrl, 8192);
                String expected = findExpectedSha256(sumsBody, ApkProvider.APK_NAME);
                if (expected == null) throw new IOException("APK checksum missing in SHA256SUMS.");

                String actual = downloadFileHttpsWithSha256(n, apkUrl, target, 30 * 1024 * 1024);
                if (!expected.equals(actual)) {
                    target.delete();
                    throw new IOException("SHA-256 verification failed. Update aborted.");
                }
                main.post(() -> {
                    installingUpdate = false;
                    updateMessage = "Verified " + updateTag + " · Ready to install";
                    render();
                    launchApkInstaller();
                });
            } catch (IOException | SecurityException e) {
                target.delete();
                String msg = e.getMessage() == null ? "Update download failed." : e.getMessage();
                main.post(() -> {
                    installingUpdate = false;
                    updateMessage = msg;
                    render();
                });
            }
        });
    }

    private void launchApkInstaller() {
        File file = ApkProvider.apkFile(this);
        if (!file.isFile()) return;
        if (!getPackageManager().canRequestPackageInstalls()) {
            pendingInstallApk = true;
            Toast.makeText(this, "Allow Meridian to install updates, then press Back.", Toast.LENGTH_LONG).show();
            openIntent(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:" + getPackageName())));
            return;
        }
        pendingInstallApk = false;
        Intent install = new Intent(Intent.ACTION_VIEW);
        install.setDataAndType(ApkProvider.apkUri(), "application/vnd.android.package-archive");
        install.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
        openIntent(install);
    }

    private HttpsURLConnection openHttpsFollowingRedirects(Network n, String startUrl) throws IOException {
        String current = startUrl;
        for (int hops = 0; hops < 5; hops++) {
            if (!current.startsWith("https://")) throw new IOException("Blocked non-HTTPS redirect.");
            HttpsURLConnection c = (HttpsURLConnection) n.openConnection(new java.net.URL(current));
            c.setInstanceFollowRedirects(false);
            c.setConnectTimeout(10000);
            c.setReadTimeout(20000);
            c.setUseCaches(false);
            c.setRequestProperty("User-Agent", "Meridian-Android-Updater");
            int code = c.getResponseCode();
            if (code == 301 || code == 302 || code == 303 || code == 307 || code == 308) {
                String loc = c.getHeaderField("Location");
                c.disconnect();
                if (loc == null || !loc.startsWith("https://")) throw new IOException("Invalid update redirect.");
                current = loc;
                continue;
            }
            if (code != 200) {
                c.disconnect();
                throw new IOException("Download failed (HTTP " + code + ").");
            }
            return c;
        }
        throw new IOException("Too many redirects.");
    }

    private String downloadTextHttps(Network n, String url, int maxBytes) throws IOException {
        HttpsURLConnection c = openHttpsFollowingRedirects(n, url);
        try (InputStream in = c.getInputStream(); ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            byte[] buf = new byte[4096];
            for (int r; (r = in.read(buf)) != -1;) {
                if (out.size() + r > maxBytes) throw new IOException("Checksums file too large.");
                out.write(buf, 0, r);
            }
            return new String(out.toByteArray(), StandardCharsets.UTF_8);
        } finally {
            c.disconnect();
        }
    }

    private String downloadFileHttpsWithSha256(Network n, String url, File dest, int maxBytes) throws IOException {
        HttpsURLConnection c = openHttpsFollowingRedirects(n, url);
        try {
            long totalLen = c.getContentLengthLong();
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            File tmp = new File(dest.getParentFile(), dest.getName() + ".part");
            try (InputStream in = c.getInputStream(); FileOutputStream fos = new FileOutputStream(tmp)) {
                byte[] buf = new byte[8192];
                long got = 0;
                int lastPct = -1;
                for (int r; (r = in.read(buf)) != -1;) {
                    got += r;
                    if (got > maxBytes) throw new IOException("APK exceeds maximum size.");
                    fos.write(buf, 0, r);
                    md.update(buf, 0, r);
                    if (totalLen > 0) {
                        int pct = (int) Math.min(100, (got * 100) / totalLen);
                        if (pct != lastPct && pct % 4 == 0) {
                            lastPct = pct;
                            final int p = pct;
                            main.post(() -> {
                                updateMessage = "Downloading update… " + p + "%";
                                releaseInfo.setText(updateMessage);
                            });
                        }
                    }
                }
                fos.getFD().sync();
            }
            if (dest.exists()) dest.delete();
            if (!tmp.renameTo(dest)) throw new IOException("Could not stage APK.");
            byte[] dig = md.digest();
            StringBuilder sb = new StringBuilder(64);
            for (byte b : dig) sb.append(String.format(Locale.US, "%02x", b & 0xff));
            return sb.toString();
        } catch (java.security.NoSuchAlgorithmException e) {
            throw new IOException("SHA-256 unavailable.");
        } finally {
            c.disconnect();
        }
    }

    private static String findExpectedSha256(String sums, String filename) {
        for (String line : sums.split("\\r?\\n")) {
            String trimmed = line.trim();
            if (trimmed.isEmpty()) continue;
            String[] parts = trimmed.split("\\s+");
            if (parts.length >= 2) {
                String name = parts[1].startsWith("*") ? parts[1].substring(1) : parts[1];
                if (filename.equals(name) && parts[0].length() == 64) {
                    return parts[0].toLowerCase(Locale.US);
                }
            }
        }
        return null;
    }

    private void checkIran() {
        Network n = cm.getActiveNetwork();
        if (n == null || vpn(cm, n)) { render(); return; }
        iranBtn.setEnabled(false);
        worker.execute(() -> {
            JSONObject result = fetch(cm, prefs, n, false, true);
            main.post(() -> {
                if (!visible) return;
                iranBtn.setEnabled(true);
                new android.app.AlertDialog.Builder(this)
                    .setTitle("Direct IP · IPMYP")
                    .setMessage(result.optString("ip", result.optString("error")))
                    .setPositiveButton("Close", null)
                    .show();
            });
        });
    }

    private void openIntent(Intent intent) {
        try { startActivity(intent); }
        catch (ActivityNotFoundException | SecurityException e) {
            Toast.makeText(this, "Unable to open this settings screen.", Toast.LENGTH_LONG).show();
        }
    }

    static boolean vpn(ConnectivityManager cm, Network n) {
        NetworkCapabilities caps = n == null ? null : cm.getNetworkCapabilities(n);
        return caps != null && caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
    }

    static boolean allowed(ConnectivityManager cm, SharedPreferences prefs, Network n) {
        return n != null && (!prefs.getBoolean("vpn", true) || vpn(cm, n));
    }

    private static JSONObject failure(String message) {
        return new JSONObject(Collections.singletonMap("error", message));
    }

    static JSONObject fetch(ConnectivityManager cm, SharedPreferences prefs, Network network, boolean update) {
        return fetch(cm, prefs, network, update, false);
    }

    private static JSONObject fetch(ConnectivityManager cm, SharedPreferences prefs, Network network, boolean update, boolean domestic) {
        HttpsURLConnection c = null;
        try {
            if (!network.equals(cm.getActiveNetwork()) || (domestic ? vpn(cm, network) : !allowed(cm, prefs, network))) {
                return failure("Network changed. Try again.");
            }
            c = (HttpsURLConnection) network.openConnection(new java.net.URL(
                domestic ? "https://api.ipmyp.ir/" : update ? API : "https://ipwho.is/"));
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
                    if (data.size() + count > (domestic ? 64 : update ? 262144 : 16384)) {
                        return failure("Response too large.");
                    }
                    data.write(buf, 0, count);
                }
                String body = new String(data.toByteArray(), StandardCharsets.UTF_8);
                if (domestic) {
                    String ip = body.trim();
                    int family = ip.contains(":") ? android.system.OsConstants.AF_INET6 : android.system.OsConstants.AF_INET;
                    java.net.InetAddress parsed = android.system.Os.inet_pton(family, ip);
                    return parsed == null ? failure("Invalid IPMYP response.")
                        : new JSONObject().put("ip", parsed.getHostAddress());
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

    private final SharedPreferences.OnSharedPreferenceChangeListener prefListener = (p, key) -> main.post(this::render);

    private final ConnectivityManager.NetworkCallback netCallback = new ConnectivityManager.NetworkCallback() {
        @Override public void onAvailable(Network n) { main.post(MainActivity.this::render); }
        @Override public void onLost(Network n) { main.post(MainActivity.this::render); }
        @Override public void onCapabilitiesChanged(Network n, NetworkCapabilities caps) { main.post(MainActivity.this::render); }
    };

    private final Runnable uiClock = new Runnable() {
        @Override public void run() {
            if (!visible) return;
            render();
            main.postDelayed(this, 10000L);
        }
    };

    @Override protected void onStart() {
        super.onStart();
        visible = true;
        globeView.setAnimating(true);
        orbView.setAnimating(true);
        prefs.registerOnSharedPreferenceChangeListener(prefListener);
        cm.registerDefaultNetworkCallback(netCallback, main);
        if (pendingInstallApk && getPackageManager().canRequestPackageInstalls()) {
            launchApkInstaller();
        }
        if (pendingActivate && MockLocationEngine.canMock(this)) {
            prefs.edit().putBoolean("mock", true).apply();
            Switch mockSw = switches.get("mock");
            if (mockSw != null) mockSw.setChecked(true);
            activateNow();
            return;
        }
        // Only start MonitorService if AUTO is ON and service isn't already alive
        if (prefs.getBoolean(AUTO, false) && !MonitorService.running) {
            sendService(MonitorService.ACTION_START);
        }
        uiClock.run();
    }

    @Override protected void onStop() {
        visible = false;
        globeView.setAnimating(false);
        orbView.setAnimating(false);
        prefs.unregisterOnSharedPreferenceChangeListener(prefListener);
        cm.unregisterNetworkCallback(netCallback);
        main.removeCallbacks(uiClock);
        super.onStop();
    }

    @Override protected void onDestroy() {
        if (dialog != null) dialog.dismiss();
        worker.shutdownNow();
        super.onDestroy();
    }
}
