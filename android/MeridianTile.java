package app.meridian.mobile;

import android.app.PendingIntent;
import android.content.*;
import android.os.Build;
import android.service.quicksettings.*;

public final class MeridianTile extends TileService {
    static final String ENABLE = "app.meridian.mobile.ENABLE";

    private SharedPreferences prefs() {
        return getSharedPreferences("MainActivity", MODE_PRIVATE);
    }

    @Override public void onStartListening() {
        Tile tile = getQsTile();
        if (tile == null) return;
        boolean on = prefs().getBoolean(MainActivity.AUTO, false);
        tile.setState(on ? Tile.STATE_ACTIVE : Tile.STATE_INACTIVE);
        if (Build.VERSION.SDK_INT >= 29) {
            String city = prefs().getString(MonitorService.K_CITY, "");
            String country = prefs().getString(MonitorService.K_COUNTRY, "");
            String sub = !on ? "Off · Normal" : !city.isEmpty() ? city : !country.isEmpty() ? country : "Active";
            tile.setSubtitle(sub);
        }
        tile.updateTile();
    }

    @Override public void onClick() {
        if (isLocked()) unlockAndRun(this::toggle);
        else toggle();
    }

    private void toggle() {
        if (prefs().getBoolean(MainActivity.AUTO, false)) {
            prefs().edit().putBoolean(MainActivity.AUTO, false).apply();
            Intent stop = new Intent(this, MonitorService.class).setAction(MonitorService.ACTION_STOP);
            try { startService(stop); } catch (RuntimeException ignored) {}
            onStartListening();
            return;
        }
        Intent intent = new Intent(this, MainActivity.class).setAction(ENABLE)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        if (Build.VERSION.SDK_INT >= 34) {
            startActivityAndCollapse(PendingIntent.getActivity(this, 0, intent,
                PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT));
        } else {
            startActivityAndCollapse(intent);
        }
    }
}
