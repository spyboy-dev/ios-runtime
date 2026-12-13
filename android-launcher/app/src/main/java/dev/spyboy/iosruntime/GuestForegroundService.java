package dev.spyboy.iosruntime;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.IBinder;
import android.util.Log;

/**
 * Keeps the process alive while a guest app is running.
 *
 * Without a foreground service Android kills the process
 * soon after the launcher leaves the screen, ending the
 * guest's timers, notifications and audio with it. The
 * service runs only for the length of a guest session:
 * started from the runner while the activity is in the
 * foreground, stopped when the activity is destroyed.
 *
 * The channel is IMPORTANCE_LOW: visible in the shade
 * without sound or a heads-up. IMPORTANCE_MIN would make
 * the system post a louder notice of its own instead.
 */
public class GuestForegroundService extends Service {

    private static final String TAG = "GuestForegroundService";
    private static final String CHANNEL_ID = "guest-session";
    private static final int NOTIFICATION_ID = 1;
    private static final String EXTRA_APP_NAME = "appName";

    /**
     * Starts the service for a running guest session. Must
     * be called while the app is in the foreground; a
     * background start is refused by the system, logged,
     * and otherwise changes nothing.
     */
    public static void start(Context context, String appName) {
        Intent intent = new Intent(context, GuestForegroundService.class);
        intent.putExtra(EXTRA_APP_NAME, appName);
        try {
            context.startForegroundService(intent);
        } catch (IllegalStateException e) {
            // ForegroundServiceStartNotAllowedException
            // (background start) is an IllegalStateException.
            Log.w(TAG, "Foreground service start refused", e);
        }
    }

    /** Stops the service; a no-op when it is not running. */
    public static void stop(Context context) {
        context.stopService(new Intent(context, GuestForegroundService.class));
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String appName = intent == null
                ? null : intent.getStringExtra(EXTRA_APP_NAME);
        NotificationManager manager =
                getSystemService(NotificationManager.class);
        manager.createNotificationChannel(new NotificationChannel(
                CHANNEL_ID, "Guest app", NotificationManager.IMPORTANCE_LOW));

        Intent open = new Intent(this, MainActivity.class);
        PendingIntent content = PendingIntent.getActivity(
                this, 0, open,
                PendingIntent.FLAG_UPDATE_CURRENT
                        | PendingIntent.FLAG_IMMUTABLE);
        Notification notification = new Notification.Builder(this, CHANNEL_ID)
                .setSmallIcon(R.mipmap.ic_launcher)
                .setContentTitle(appName == null || appName.isEmpty()
                        ? "Guest app is running" : appName + " is running")
                .setContentText("Tap to return to the app.")
                .setContentIntent(content)
                .setOngoing(true)
                .build();
        // mediaPlayback: guest audio (AudioOutput) runs for
        // the whole session; timers and notifications ride
        // along with the process it keeps alive.
        startForeground(NOTIFICATION_ID, notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        // A killed session is gone; never resurrect the
        // service (and its notification) on its own.
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
