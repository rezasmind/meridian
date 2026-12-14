package app.meridian.mobile;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;

public final class ReviveReceiver extends BroadcastReceiver {
    static final String ACTION_REVIVE = "app.meridian.mobile.REVIVE";

    @Override public void onReceive(Context context, Intent intent) {
        SharedPreferences prefs = context.getSharedPreferences("MainActivity", Context.MODE_PRIVATE);
        if (!prefs.getBoolean(MainActivity.AUTO, false)) return;
        Intent svc = new Intent(context, MonitorService.class).setAction(MonitorService.ACTION_START);
        try {
            context.startForegroundService(svc);
        } catch (IllegalStateException | SecurityException ignored) {}
    }
}
