package app.meridian.mobile;

import android.app.AlarmManager;
import android.app.AppOpsManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.location.Criteria;
import android.location.Location;
import android.location.LocationManager;
import android.location.provider.ProviderProperties;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.Process;
import android.os.SystemClock;
import java.util.ArrayList;
import java.util.List;
import java.util.TimeZone;

final class MockLocationEngine {
    static final String ORIG_TZ = "origSystemTz";
    private final Context ctx;
    private final LocationManager lm;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final List<String> activeProviders = new ArrayList<>();
    private double targetLat, targetLon;
    private boolean running;
    private int tickCount;

    MockLocationEngine(Context context) {
        this.ctx = context.getApplicationContext();
        this.lm = ctx.getSystemService(LocationManager.class);
    }

    static boolean canMock(Context context) {
        try {
            AppOpsManager ops = context.getSystemService(AppOpsManager.class);
            if (ops == null) return false;
            int mode = Build.VERSION.SDK_INT >= 29
                ? ops.unsafeCheckOpNoThrow(AppOpsManager.OPSTR_MOCK_LOCATION, Process.myUid(), context.getPackageName())
                : ops.checkOpNoThrow(AppOpsManager.OPSTR_MOCK_LOCATION, Process.myUid(), context.getPackageName());
            return mode == AppOpsManager.MODE_ALLOWED;
        } catch (RuntimeException e) {
            return false;
        }
    }

    static boolean isLocationEnabled(Context context) {
        LocationManager manager = context.getSystemService(LocationManager.class);
        return manager != null && manager.isLocationEnabled();
    }

    static boolean hasSystemTimezonePermission(Context context) {
        return context.checkSelfPermission("android.permission.SET_TIME_ZONE") == PackageManager.PERMISSION_GRANTED;
    }

    private static boolean validTzId(String tzId) {
        if (tzId == null || tzId.isEmpty() || tzId.length() > 64) return false;
        for (int i = 0; i < tzId.length(); i++) {
            char c = tzId.charAt(i);
            if (!((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9')
                || c == '/' || c == '_' || c == '-' || c == '+')) return false;
        }
        return TimeZone.getTimeZone(tzId).getID().equals(tzId);
    }

    private static boolean runSu(String command) {
        java.lang.Process p = null;
        try {
            p = new ProcessBuilder("su", "-c", command).redirectErrorStream(true).start();
            return p.waitFor() == 0;
        } catch (Exception e) {
            return false;
        } finally {
            if (p != null) p.destroy();
        }
    }

    static boolean applySystemTimezone(Context context, SharedPreferences prefs, String tzId) {
        if (!validTzId(tzId)) return false;
        if (hasSystemTimezonePermission(context)) {
            try {
                if (!prefs.contains(ORIG_TZ)) {
                    prefs.edit().putString(ORIG_TZ, TimeZone.getDefault().getID()).apply();
                }
                AlarmManager am = context.getSystemService(AlarmManager.class);
                if (am != null) {
                    am.setTimeZone(tzId);
                    return TimeZone.getDefault().getID().equals(tzId);
                }
            } catch (SecurityException | IllegalArgumentException ignored) {}
        }
        if (prefs.getBoolean("root_tz", false)) {
            if (!prefs.contains(ORIG_TZ)) {
                prefs.edit().putString(ORIG_TZ, TimeZone.getDefault().getID()).apply();
            }
            if (runSu("cmd time_zone_detector set_auto_detection_enabled false && cmd time_zone_detector suggest_manual_time_zone --zone_id " + tzId)) {
                return true;
            }
        }
        return false;
    }

    static void restoreSystemTimezone(Context context, SharedPreferences prefs) {
        String orig = prefs.getString(ORIG_TZ, null);
        if (orig == null || orig.isEmpty()) return;
        if (hasSystemTimezonePermission(context)) {
            try {
                AlarmManager am = context.getSystemService(AlarmManager.class);
                if (am != null) am.setTimeZone(orig);
            } catch (SecurityException | IllegalArgumentException ignored) {}
        } else if (prefs.getBoolean("root_tz", false) && validTzId(orig)) {
            runSu("cmd time_zone_detector suggest_manual_time_zone --zone_id " + orig + " && cmd time_zone_detector set_auto_detection_enabled true");
        }
        prefs.edit().remove(ORIG_TZ).apply();
    }

    private String[] targetProviders() {
        if (Build.VERSION.SDK_INT >= 31) {
            return new String[]{
                LocationManager.GPS_PROVIDER,
                LocationManager.NETWORK_PROVIDER,
                LocationManager.FUSED_PROVIDER
            };
        }
        return new String[]{
            LocationManager.GPS_PROVIDER,
            LocationManager.NETWORK_PROVIDER
        };
    }

    private boolean registerProvider(String name) {
        try {
            try { lm.removeTestProvider(name); } catch (IllegalArgumentException | SecurityException ignored) {}
            if (Build.VERSION.SDK_INT >= 31) {
                ProviderProperties props = new ProviderProperties.Builder()
                    .setHasNetworkRequirement(false)
                    .setHasSatelliteRequirement(LocationManager.GPS_PROVIDER.equals(name))
                    .setHasCellRequirement(false)
                    .setHasMonetaryCost(false)
                    .setHasAltitudeSupport(true)
                    .setHasSpeedSupport(true)
                    .setHasBearingSupport(true)
                    .setPowerUsage(ProviderProperties.POWER_USAGE_LOW)
                    .setAccuracy(ProviderProperties.ACCURACY_FINE)
                    .build();
                lm.addTestProvider(name, props);
            } else {
                lm.addTestProvider(name, false, false, false, false, true, true, true,
                    Criteria.POWER_LOW, Criteria.ACCURACY_FINE);
            }
            lm.setTestProviderEnabled(name, true);
            return true;
        } catch (SecurityException | IllegalArgumentException e) {
            return false;
        }
    }

    private void pushOnce() {
        if (!running || activeProviders.isEmpty()) return;
        if (!canMock(ctx)) {
            stop();
            return;
        }
        tickCount++;
        // Tiny realistic sub-2m drift so apps do not discard frozen coordinates
        double phase = tickCount * 0.65;
        double lat = targetLat + Math.sin(phase) * 0.000012;
        double lon = targetLon + Math.cos(phase) * 0.000012;
        long nowMs = System.currentTimeMillis();
        long elapsedNanos = SystemClock.elapsedRealtimeNanos();

        for (String provider : activeProviders) {
            try {
                Location loc = new Location(provider);
                loc.setLatitude(lat);
                loc.setLongitude(lon);
                loc.setAltitude(18.0);
                loc.setAccuracy(3.2f);
                loc.setSpeed(0.0f);
                loc.setBearing(0.0f);
                loc.setTime(nowMs);
                loc.setElapsedRealtimeNanos(elapsedNanos);
                if (Build.VERSION.SDK_INT >= 26) {
                    loc.setVerticalAccuracyMeters(3.0f);
                    loc.setSpeedAccuracyMetersPerSecond(0.4f);
                    loc.setBearingAccuracyDegrees(1.0f);
                }
                lm.setTestProviderEnabled(provider, true);
                lm.setTestProviderLocation(provider, loc);
            } catch (SecurityException | IllegalArgumentException ignored) {}
        }
    }

    private final Runnable heartbeat = new Runnable() {
        @Override public void run() {
            if (!running) return;
            pushOnce();
            handler.postDelayed(this, 1000L);
        }
    };

    synchronized String start(double lat, double lon) {
        this.targetLat = lat;
        this.targetLon = lon;
        if (lm == null) return "Location service unavailable";
        if (!isLocationEnabled(ctx)) {
            stop();
            return "Enable Android Location for GPS mock";
        }
        if (!canMock(ctx)) {
            stop();
            return "Select Meridian in Developer options";
        }
        if (!running || activeProviders.isEmpty()) {
            activeProviders.clear();
            for (String p : targetProviders()) {
                if (registerProvider(p)) activeProviders.add(p);
            }
            if (activeProviders.isEmpty()) {
                running = false;
                return "Mock location blocked by Android";
            }
            running = true;
            handler.removeCallbacks(heartbeat);
            pushOnce();
            handler.postDelayed(heartbeat, 1000L);
        } else {
            // Already running: update coordinates immediately
            pushOnce();
        }
        return "GPS, Network & Fused locked";
    }

    synchronized boolean isRunning() {
        return running && !activeProviders.isEmpty();
    }

    synchronized void stop() {
        running = false;
        handler.removeCallbacks(heartbeat);
        if (lm != null) {
            for (String p : targetProviders()) {
                try { lm.setTestProviderEnabled(p, false); } catch (SecurityException | IllegalArgumentException ignored) {}
                try { lm.removeTestProvider(p); } catch (SecurityException | IllegalArgumentException ignored) {}
            }
        }
        activeProviders.clear();
    }
}
