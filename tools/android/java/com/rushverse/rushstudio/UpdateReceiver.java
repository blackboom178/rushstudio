package com.rushverse.rushstudio;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInstaller;
import android.os.Build;
import android.util.Log;

import java.io.File;

/**
 * Hears from Android how installing an update goes, and says so once the new
 * version is in place: the update closes the app, and nothing else would tell.
 * Only Android and this app can reach it (it is not exported).
 */
public class UpdateReceiver extends BroadcastReceiver {
    static final String ACTION = "com.rushverse.rushstudio.INSTALL_STATUS";
    /** Lies in the app's files while an update it asked for is on its way. */
    static final String MARK = "updating";
    private static final String TAG = "RushStudioUpdate";
    private static final String CHANNEL_ID = "rushstudio_updates";
    private static final int NOTIF_ID = 41011;

    /** The install that counts; answers about earlier ones are ignored. */
    static volatile int session = -1;
    /** "" while Android works, "asking", "done", or why it didn't work. */
    static volatile String status = "";

    @Override
    public void onReceive(Context context, Intent intent) {
        if (Intent.ACTION_MY_PACKAGE_REPLACED.equals(intent.getAction())) {
            File mark = new File(context.getFilesDir(), MARK);
            if (mark.delete()) {
                sayItsDone(context);
            }
            return;
        }
        if (!ACTION.equals(intent.getAction())
            || intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -2) != session) {
            return;
        }
        int code = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        Log.i(TAG, "status " + code + " " + intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
        switch (code) {
            case PackageInstaller.STATUS_PENDING_USER_ACTION:
                @SuppressWarnings("deprecation")
                Intent ask = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                if (ask == null) {
                    status = "refused";
                    return;
                }
                status = "asking";
                try {
                    ask.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                    context.startActivity(ask);
                } catch (Exception e) {
                    Log.w(TAG, "can't ask", e);
                    status = "refused";
                }
                break;
            case PackageInstaller.STATUS_SUCCESS:
                status = "done";
                break;
            case PackageInstaller.STATUS_FAILURE_ABORTED:
                status = "cancelled";
                break;
            case PackageInstaller.STATUS_FAILURE_STORAGE:
                status = "full";
                break;
            case PackageInstaller.STATUS_FAILURE_INVALID:
                status = "damaged";
                break;
            default:
                status = "refused";
        }
    }

    private static void sayItsDone(Context c) {
        try {
            NotificationManager nm = (NotificationManager) c.getSystemService(Context.NOTIFICATION_SERVICE);
            nm.createNotificationChannel(new NotificationChannel(CHANNEL_ID, "Updates", NotificationManager.IMPORTANCE_DEFAULT));
            Intent open = new Intent(c, RushStudioActivity.class);
            open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            PendingIntent tap = PendingIntent.getActivity(c, 3, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
            nm.notify(NOTIF_ID, new Notification.Builder(c, CHANNEL_ID)
                .setSmallIcon(c.getApplicationInfo().icon)
                .setContentTitle("RushStudio is updated")
                .setContentText("Tap to open it. Your games are where you left them.")
                .setContentIntent(tap)
                .setAutoCancel(true)
                .build());
        } catch (Exception e) {
            // Notifications are off: they open the app themselves.
            Log.w(TAG, "no notification", e);
        }
    }
}
