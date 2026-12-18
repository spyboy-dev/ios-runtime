package dev.spyboy.iosruntime;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ShortcutInfo;
import android.content.pm.ShortcutManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.drawable.Icon;

import java.io.File;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Android home-screen shortcuts for imported apps.
 *
 * Pinning is user driven from home edit mode; the launcher
 * also publishes the newest apps as dynamic shortcuts on
 * the iOS Runtime icon. Both forms carry only the bundle id:
 * MainActivity resolves it against the app library at tap
 * time, so a shortcut for a removed app disables itself
 * instead of launching a stale path. Sync keeps pinned
 * labels and icons current after a re-import and disables
 * pinned shortcuts whose app is gone (Android gives apps
 * no way to delete a pinned shortcut; the launcher owns it).
 */
final class AppShortcuts {
    static final String ACTION_LAUNCH_APP =
            "dev.spyboy.iosruntime.LAUNCH_APP";
    static final String EXTRA_BUNDLE_ID = "bundleId";
    private static final String ID_PREFIX = "app:";
    private static final int ICON_SIZE = 256;

    enum PinResult {REQUESTED, UPDATED, UNSUPPORTED}

    private AppShortcuts() {
    }

    static String shortcutId(String bundleId) {
        return ID_PREFIX + bundleId;
    }

    static boolean isAppShortcutId(String id) {
        return id != null && id.startsWith(ID_PREFIX)
                && id.length() > ID_PREFIX.length();
    }

    static String bundleIdFromShortcutId(String id) {
        return isAppShortcutId(id) ? id.substring(ID_PREFIX.length()) : null;
    }

    static String labelFor(String name, String bundleId) {
        return name == null || name.trim().isEmpty() ? bundleId : name.trim();
    }

    /** Dynamic shortcuts never exceed the per-activity cap. */
    static int dynamicCount(int maxPerActivity, int appCount) {
        if (maxPerActivity <= 0 || appCount <= 0) {
            return 0;
        }
        return Math.min(maxPerActivity, appCount);
    }

    static Intent launchIntent(Context context, AppLibrary.Entry entry) {
        return new Intent(context, MainActivity.class)
                .setAction(ACTION_LAUNCH_APP)
                .putExtra(EXTRA_BUNDLE_ID, entry.bundleId)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK
                        | Intent.FLAG_ACTIVITY_CLEAR_TOP
                        | Intent.FLAG_ACTIVITY_SINGLE_TOP);
    }

    static ShortcutInfo buildInfo(Context context, AppLibrary.Entry entry) {
        String label = labelFor(entry.name, entry.bundleId);
        return new ShortcutInfo.Builder(context, shortcutId(entry.bundleId))
                .setShortLabel(label)
                .setLongLabel(label)
                .setIcon(Icon.createWithBitmap(iconBitmap(entry)))
                .setIntent(launchIntent(context, entry))
                .build();
    }

    private static Bitmap iconBitmap(AppLibrary.Entry entry) {
        File iconFile = entry.iconFile();
        if (iconFile.isFile()) {
            Bitmap source = BitmapFactory.decodeFile(iconFile.getPath());
            if (source != null) {
                return IconFactory.squircle(source, ICON_SIZE);
            }
        }
        return IconFactory.generatedIcon(entry.bundleId, entry.name, ICON_SIZE);
    }

    /**
     * Asks the launcher to pin this app. An already pinned
     * shortcut is refreshed in place instead of pinning a
     * duplicate.
     */
    static PinResult pin(Activity activity, AppLibrary.Entry entry) {
        ShortcutManager manager =
                activity.getSystemService(ShortcutManager.class);
        if (manager == null || !manager.isRequestPinShortcutSupported()) {
            return PinResult.UNSUPPORTED;
        }
        try {
            String id = shortcutId(entry.bundleId);
            for (ShortcutInfo pinned : manager.getPinnedShortcuts()) {
                if (id.equals(pinned.getId())) {
                    manager.updateShortcuts(Collections.singletonList(
                            buildInfo(activity, entry)));
                    if (!pinned.isEnabled()) {
                        manager.enableShortcuts(Collections.singletonList(id));
                    }
                    return PinResult.UPDATED;
                }
            }
            return manager.requestPinShortcut(buildInfo(activity, entry), null)
                    ? PinResult.REQUESTED : PinResult.UNSUPPORTED;
        } catch (RuntimeException e) {
            return PinResult.UNSUPPORTED;
        }
    }

    /**
     * Publishes dynamic shortcuts for the newest apps and
     * reconciles pinned ones with the current library.
     * Runs on the worker thread; icon decoding stays off UI.
     */
    static void sync(Context context, List<AppLibrary.Entry> entries) {
        try {
            ShortcutManager manager =
                    context.getSystemService(ShortcutManager.class);
            if (manager == null) {
                return;
            }
            int count = dynamicCount(
                    manager.getMaxShortcutCountPerActivity(), entries.size());
            List<ShortcutInfo> dynamic = new ArrayList<>(count);
            for (int i = 0; i < count; i++) {
                dynamic.add(buildInfo(context, entries.get(i)));
            }
            manager.setDynamicShortcuts(dynamic);

            Map<String, AppLibrary.Entry> byId = new HashMap<>();
            for (AppLibrary.Entry entry : entries) {
                byId.put(shortcutId(entry.bundleId), entry);
            }
            List<ShortcutInfo> updates = new ArrayList<>();
            List<String> reEnable = new ArrayList<>();
            List<String> gone = new ArrayList<>();
            for (ShortcutInfo pinned : manager.getPinnedShortcuts()) {
                if (!isAppShortcutId(pinned.getId())) {
                    continue;
                }
                AppLibrary.Entry entry = byId.get(pinned.getId());
                if (entry != null) {
                    updates.add(buildInfo(context, entry));
                    if (!pinned.isEnabled()) {
                        reEnable.add(pinned.getId());
                    }
                } else if (pinned.isEnabled()) {
                    gone.add(pinned.getId());
                }
            }
            if (!updates.isEmpty()) {
                manager.updateShortcuts(updates);
            }
            if (!reEnable.isEmpty()) {
                manager.enableShortcuts(reEnable);
            }
            if (!gone.isEmpty()) {
                manager.disableShortcuts(gone, "App removed");
            }
        } catch (RuntimeException ignored) {
            // Shortcuts are a launcher convenience; a launcher
            // that rejects them must not break the home screen.
        }
    }

    /** Drops the dynamic shortcut and disables any pinned copy. */
    static void remove(Context context, String bundleId) {
        if (bundleId == null || bundleId.isEmpty()) {
            return;
        }
        try {
            ShortcutManager manager =
                    context.getSystemService(ShortcutManager.class);
            if (manager == null) {
                return;
            }
            List<String> ids = Collections.singletonList(shortcutId(bundleId));
            manager.removeDynamicShortcuts(ids);
            manager.disableShortcuts(ids, "App removed");
        } catch (RuntimeException ignored) {
        }
    }

    static void reportUsed(Context context, String bundleId) {
        try {
            ShortcutManager manager =
                    context.getSystemService(ShortcutManager.class);
            if (manager != null) {
                manager.reportShortcutUsed(shortcutId(bundleId));
            }
        } catch (RuntimeException ignored) {
        }
    }
}
