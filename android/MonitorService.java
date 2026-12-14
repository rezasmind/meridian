package app.meridian.mobile;

import android.app.*;
import android.content.*;
import android.net.*;
import android.os.*;
import android.service.quicksettings.TileService;
import java.util.concurrent.*;
import org.json.JSONObject;

public final class MonitorService extends Service {
    static final String ACTION_START = "app.meridian.mobile.START";
    static final String ACTION_CHECK_NOW = "app.meridian.mobile.CHECK_NOW";
    static final String ACTION_STOP = "app.meridian.mobile.STOP";

    static final String K_IP = "live_ip";
    static final String K_CITY = "live_city";
    static final String K_COUNTRY = "live_country";
    static final String K_ZONE = "live_zone";
    static final String K_LOCALE = "live_locale";
    static final String K_LAT = "live_lat";
    static final String K_LON = "live_lon";
    static final String K_ERROR = "live_error";
    static final String K_MOCK_STATUS = "live_mock_status";
    static final String K_CHECKING = "live_checking";
    static final String K_STATE = "live_state"; // off | checking | waiting | synced

    static volatile boolean running;

    private static final String CHANNEL = "network-monitor";
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private ConnectivityManager cm;
    private SharedPreferences prefs;
    private MockLocationEngine mockEngine;
    private volatile int generation;
    private boolean userStopped;
    private Network lastNetwork;
    private boolean lastVpn;

    private Notification buildNotification(String status) {
        PendingIntent open = PendingIntent.getActivity(this, 0,
            new Intent(this, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE);
        PendingIntent stop = PendingIntent.getService(this, 1,
            new Intent(this, MonitorService.class).setAction(ACTION_STOP),
            PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        return new Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.tile)
            .setContentTitle("Meridian · Active")
            .setContentText(status)
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setVisibility(Notification.VISIBILITY_SECRET)
            .addAction(new Notification.Action.Builder(null, "Turn off", stop).build())
            .build();
    }

    private void notifyStatus(String text) {
        try {
            startForeground(26, buildNotification(text));
        } catch (RuntimeException ignored) {}
    }

    private boolean enabled() {
        return prefs.getBoolean(MainActivity.AUTO, false);
    }

    static void clearLive(SharedPreferences prefs) {
        prefs.edit()
            .remove(K_IP).remove(K_CITY).remove(K_COUNTRY).remove(K_ZONE)
            .remove(K_LOCALE).remove(K_LAT).remove(K_LON).remove(K_ERROR)
            .putBoolean(K_CHECKING, false)
            .putString(K_MOCK_STATUS, "Off")
            .putString(K_STATE, "off")
            .apply();
    }

    private void scheduleRevival(long delayMs) {
        if (!enabled() || userStopped) return;
        try {
            AlarmManager am = getSystemService(AlarmManager.class);
            if (am == null) return;
            PendingIntent pi = PendingIntent.getBroadcast(
                this, 31,
                new Intent(this, ReviveReceiver.class).setAction(ReviveReceiver.ACTION_REVIVE),
                PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
            am.set(AlarmManager.ELAPSED_REALTIME_WAKEUP, SystemClock.elapsedRealtime() + delayMs, pi);
        } catch (RuntimeException ignored) {}
    }

    private void cancelRevival() {
        try {
            AlarmManager am = getSystemService(AlarmManager.class);
            if (am == null) return;
            PendingIntent pi = PendingIntent.getBroadcast(
                this, 31,
                new Intent(this, ReviveReceiver.class).setAction(ReviveReceiver.ACTION_REVIVE),
                PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_NO_CREATE);
            if (pi != null) am.cancel(pi);
        } catch (RuntimeException ignored) {}
    }

    private void restoreSavedMockLock() {
        if (!enabled() || !prefs.getBoolean("mock", true)) return;
        String latS = prefs.getString(K_LAT, null);
        String lonS = prefs.getString(K_LON, null);
        if (latS == null || lonS == null) return;
        try {
            double lat = Double.parseDouble(latS);
            double lon = Double.parseDouble(lonS);
            String msg = mockEngine.start(lat, lon);
            prefs.edit().putString(K_MOCK_STATUS, msg).apply();
        } catch (NumberFormatException ignored) {}
    }

    private void shutdownToNormal() {
        userStopped = true;
        running = false;
        generation++;
        main.removeCallbacksAndMessages(null);
        cancelRevival();
        if (mockEngine != null) mockEngine.stop();
        MockLocationEngine.restoreSystemTimezone(this, prefs);
        prefs.edit().putBoolean(MainActivity.AUTO, false).apply();
        clearLive(prefs);
        try {
            TileService.requestListeningState(this, new ComponentName(this, MeridianTile.class));
        } catch (RuntimeException ignored) {}
        stopForeground(STOP_FOREGROUND_REMOVE);
        stopSelf();
    }

    private void schedule(long delayMs) {
        generation++;
        main.removeCallbacksAndMessages(null);
        if (!enabled()) {
            shutdownToNormal();
            return;
        }
        Network n = cm.getActiveNetwork();
        boolean tunnel = MainActivity.vpn(cm, n);
        lastNetwork = n;
        lastVpn = tunnel;
        if (!MainActivity.allowed(cm, prefs, n)) {
            String msg = n == null ? "Offline" : "Waiting for VPN";
            prefs.edit()
                .remove(K_IP).remove(K_CITY).remove(K_COUNTRY).remove(K_ZONE)
                .remove(K_LOCALE).remove(K_ERROR)
                .putBoolean(K_CHECKING, false)
                .putString(K_STATE, "waiting")
                .apply();
            notifyStatus(mockEngine.isRunning() ? msg + " · GPS lock held" : msg);
            return;
        }
        prefs.edit()
            .putBoolean(K_CHECKING, true)
            .putString(K_STATE, "checking")
            .remove(K_ERROR)
            .apply();
        notifyStatus("Checking network location…");
        main.postDelayed(this::lookup, delayMs);
    }

    private void lookup() {
        if (!enabled()) {
            shutdownToNormal();
            return;
        }
        Network network = cm.getActiveNetwork();
        if (!MainActivity.allowed(cm, prefs, network)) {
            schedule(0);
            return;
        }
        final int token = generation;
        prefs.edit().putBoolean(K_CHECKING, true).putString(K_STATE, "checking").remove(K_ERROR).apply();
        worker.execute(() -> {
            if (token != generation || !enabled()) return;
            JSONObject result = MainActivity.fetch(cm, prefs, network, false);
            main.post(() -> {
                if (token != generation || !enabled()) return;
                if (!network.equals(cm.getActiveNetwork()) || !MainActivity.allowed(cm, prefs, network)) {
                    schedule(500);
                    return;
                }
                if (result.has("error")) {
                    String err = result.optString("error", "Check failed");
                    prefs.edit()
                        .putBoolean(K_CHECKING, false)
                        .putString(K_ERROR, err)
                        .putString(K_STATE, prefs.contains(K_ZONE) ? "synced" : "waiting")
                        .apply();
                    notifyStatus(err + " · Retrying in 3 min");
                } else {
                    String ip = result.optString("ip", "");
                    String city = result.optString("city", "");
                    String country = result.optString("country", "");
                    String zone = result.optString("zone", "");
                    String locale = result.optString("locale", "");
                    boolean hasCoords = result.has("latitude") && result.has("longitude");
                    double lat = result.optDouble("latitude", 0.0);
                    double lon = result.optDouble("longitude", 0.0);

                    String mockMsg = "GPS mock off";
                    if (prefs.getBoolean("mock", true)) {
                        if (hasCoords) {
                            mockMsg = mockEngine.start(lat, lon);
                        } else {
                            mockMsg = "No coordinates returned";
                        }
                    } else {
                        mockEngine.stop();
                    }

                    if (prefs.getBoolean("zone", true)) {
                        MockLocationEngine.applySystemTimezone(this, prefs, zone);
                    }

                    SharedPreferences.Editor ed = prefs.edit()
                        .putBoolean(K_CHECKING, false)
                        .remove(K_ERROR)
                        .putString(K_IP, ip)
                        .putString(K_CITY, city)
                        .putString(K_COUNTRY, country)
                        .putString(K_ZONE, zone)
                        .putString(K_LOCALE, locale)
                        .putString(K_MOCK_STATUS, mockMsg)
                        .putString(K_STATE, "synced");
                    if (hasCoords) {
                        ed.putString(K_LAT, String.valueOf(lat)).putString(K_LON, String.valueOf(lon));
                    } else {
                        ed.remove(K_LAT).remove(K_LON);
                    }
                    ed.apply();

                    String place = city.isEmpty() ? country : city + ", " + country;
                    notifyStatus(place + " · " + zone + (mockEngine.isRunning() ? " · GPS locked" : ""));
                }
                main.postDelayed(this::lookup, 180000L);
            });
        });
    }

    private final ConnectivityManager.NetworkCallback netCallback = new ConnectivityManager.NetworkCallback() {
        @Override public void onAvailable(Network n) { onNetworkEvent(); }
        @Override public void onLost(Network n) { onNetworkEvent(); }
        @Override public void onCapabilitiesChanged(Network n, NetworkCapabilities caps) { onNetworkEvent(); }
    };

    private void onNetworkEvent() {
        if (!enabled()) return;
        Network n = cm.getActiveNetwork();
        boolean tunnel = MainActivity.vpn(cm, n);
        if (!java.util.Objects.equals(n, lastNetwork) || tunnel != lastVpn) {
            schedule(900);
        }
    }

    private final SharedPreferences.OnSharedPreferenceChangeListener prefListener = (p, key) -> {
        if (MainActivity.AUTO.equals(key)) {
            if (!enabled()) shutdownToNormal();
            else schedule(150);
        } else if ("vpn".equals(key) || "mock".equals(key) || "zone".equals(key) || "root_tz".equals(key)) {
            if (enabled()) schedule(150);
        }
    };

    @Override public void onCreate() {
        super.onCreate();
        running = true;
        userStopped = false;
        prefs = getSharedPreferences("MainActivity", MODE_PRIVATE);
        cm = getSystemService(ConnectivityManager.class);
        mockEngine = new MockLocationEngine(this);
        getSystemService(NotificationManager.class).createNotificationChannel(
            new NotificationChannel(CHANNEL, "Meridian active protection", NotificationManager.IMPORTANCE_LOW));
        String savedCity = prefs.getString(K_CITY, "");
        String savedZone = prefs.getString(K_ZONE, "");
        notifyStatus(!savedCity.isEmpty() ? savedCity + " · " + savedZone + " · Active" : "Starting Meridian…");
        // Immediately restore last verified mock lock before network lookup completes
        restoreSavedMockLock();
        prefs.registerOnSharedPreferenceChangeListener(prefListener);
        cm.registerDefaultNetworkCallback(netCallback, main);
    }

    @Override public int onStartCommand(Intent intent, int flags, int id) {
        String action = intent == null ? ACTION_START : intent.getAction();
        if (ACTION_STOP.equals(action) || !enabled()) {
            shutdownToNormal();
            return START_NOT_STICKY;
        }
        userStopped = false;
        running = true;
        cancelRevival();
        if (ACTION_CHECK_NOW.equals(action)) {
            schedule(50);
        } else {
            schedule(120);
        }
        return START_STICKY;
    }

    @Override public void onTaskRemoved(Intent rootIntent) {
        // Keep Meridian active when the user swipes the app away from Recents!
        if (enabled() && !userStopped) {
            String city = prefs.getString(K_CITY, "");
            String zone = prefs.getString(K_ZONE, "");
            notifyStatus(!city.isEmpty()
                ? city + " · " + zone + (mockEngine.isRunning() ? " · GPS locked" : "")
                : "Running in background");
            scheduleRevival(1200L);
        }
        super.onTaskRemoved(rootIntent);
    }

    @Override public IBinder onBind(Intent intent) { return null; }

    @Override public void onDestroy() {
        running = false;
        generation++;
        boolean keepAlive = enabled() && !userStopped;
        if (mockEngine != null && !keepAlive) mockEngine.stop();
        try { prefs.unregisterOnSharedPreferenceChangeListener(prefListener); } catch (RuntimeException ignored) {}
        try { cm.unregisterNetworkCallback(netCallback); } catch (RuntimeException ignored) {}
        main.removeCallbacksAndMessages(null);
        worker.shutdownNow();
        if (keepAlive) scheduleRevival(1000L);
        super.onDestroy();
    }
}
