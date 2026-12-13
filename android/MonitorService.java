package app.meridian.mobile;

import android.app.*;
import android.content.*;
import android.net.*;
import android.os.*;
import java.util.concurrent.*;
import org.json.JSONObject;

public final class MonitorService extends Service {
    static final String BACKGROUND = "background";
    private static final String CHANNEL = "network-monitor";
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private ConnectivityManager cm;
    private SharedPreferences prefs;
    private volatile int generation;
    private static boolean visible;
    private static MonitorService instance;

    static void visible(boolean value) {
        visible = value;
        if (instance != null) instance.schedule();
    }

    private Notification notification(String status) {
        PendingIntent open = PendingIntent.getActivity(this, 0,
            new Intent(this, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE);
        PendingIntent stop = PendingIntent.getService(this, 1,
            new Intent(this, MonitorService.class).setAction("stop"), PendingIntent.FLAG_IMMUTABLE);
        return new Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.tile).setContentTitle("Meridian · Auto-apply")
            .setContentText(status).setContentIntent(open).setOngoing(true)
            .setOnlyAlertOnce(true).setVisibility(Notification.VISIBILITY_SECRET)
            .addAction(new Notification.Action.Builder(null, "Stop", stop).build()).build();
    }

    private boolean enabled() {
        return prefs.getBoolean(MainActivity.AUTO, false) && prefs.getBoolean(BACKGROUND, false);
    }

    private void schedule() {
        generation++;
        main.removeCallbacksAndMessages(null);
        if (!enabled()) {
            stopSelf();
            return;
        }
        if (visible) {
            startForeground(26, notification("Monitoring in the app"));
        } else {
            startForeground(26, notification("Checking connection…"));
            main.postDelayed(this::lookup, 1500);
        }
    }

    private void lookup() {
        Network network = cm.getActiveNetwork();
        if (!enabled() || visible) return;
        if (!MainActivity.allowed(cm, prefs, network)) {
            startForeground(26, notification(network == null ? "Offline" : "Waiting for VPN"));
            return;
        }
        int token = generation;
        worker.execute(() -> {
            if (token != generation || !enabled()) return;
            JSONObject result = MainActivity.fetch(cm, prefs, network, false);
            main.post(() -> {
                if (token != generation || !enabled() || visible) return;
                if (!network.equals(cm.getActiveNetwork()) || !MainActivity.allowed(cm, prefs, network)) {
                    schedule();
                    return;
                }
                String status = result.has("error") ? "Check failed · Retrying in 3 minutes"
                    : result.optString("zone") + " · " + result.optString("locale");
                startForeground(26, notification(status));
                main.postDelayed(this::lookup, 180000);
            });
        });
    }

    private final ConnectivityManager.NetworkCallback changes = new ConnectivityManager.NetworkCallback() {
        @Override public void onAvailable(Network n) { schedule(); }
        @Override public void onLost(Network n) { schedule(); }
    };
    private final SharedPreferences.OnSharedPreferenceChangeListener listener = (p, key) -> schedule();

    @Override public void onCreate() {
        super.onCreate();
        instance = this;
        prefs = getSharedPreferences("MainActivity", MODE_PRIVATE);
        cm = getSystemService(ConnectivityManager.class);
        getSystemService(NotificationManager.class).createNotificationChannel(
            new NotificationChannel(CHANNEL, "Network monitoring", NotificationManager.IMPORTANCE_LOW));
        startForeground(26, notification("Starting…"));
        prefs.registerOnSharedPreferenceChangeListener(listener);
        cm.registerDefaultNetworkCallback(changes, main);
    }

    @Override public int onStartCommand(Intent intent, int flags, int id) {
        if (intent != null && "stop".equals(intent.getAction())) {
            prefs.edit().putBoolean(MainActivity.AUTO, false).apply();
        }
        schedule();
        return START_NOT_STICKY;
    }

    @Override public IBinder onBind(Intent intent) { return null; }

    @Override public void onDestroy() {
        instance = null;
        generation++;
        prefs.unregisterOnSharedPreferenceChangeListener(listener);
        cm.unregisterNetworkCallback(changes);
        main.removeCallbacksAndMessages(null);
        worker.shutdownNow();
        super.onDestroy();
    }
}
