package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.content.Intent;
import android.content.pm.ShortcutInfo;


import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;

import java.io.File;

@RunWith(RobolectricTestRunner.class)
@Config(sdk = 34)
public class AppShortcutsTest {

    private static AppLibrary.Entry entry(String bundleId, String name) {
        return new AppLibrary.Entry(bundleId, name, "1.0", 1L,
                new File("/tmp/" + bundleId));
    }

    @Test
    public void shortcutIdRoundTripsBundleId() {
        String id = AppShortcuts.shortcutId("com.example.notes");
        assertTrue(AppShortcuts.isAppShortcutId(id));
        assertEquals("com.example.notes",
                AppShortcuts.bundleIdFromShortcutId(id));
        assertFalse(AppShortcuts.isAppShortcutId("settings"));
        assertFalse(AppShortcuts.isAppShortcutId("app:"));
        assertNull(AppShortcuts.bundleIdFromShortcutId(null));
    }

    @Test
    public void labelFallsBackToBundleId() {
        assertEquals("Notes", AppShortcuts.labelFor(" Notes ", "com.example"));
        assertEquals("com.example", AppShortcuts.labelFor("", "com.example"));
        assertEquals("com.example", AppShortcuts.labelFor(null, "com.example"));
    }

    @Test
    public void dynamicCountRespectsCap() {
        assertEquals(3, AppShortcuts.dynamicCount(4, 3));
        assertEquals(4, AppShortcuts.dynamicCount(4, 9));
        assertEquals(0, AppShortcuts.dynamicCount(0, 9));
        assertEquals(0, AppShortcuts.dynamicCount(4, 0));
    }

    @Test
    public void shortcutIntentCarriesBundleIdOnly() {
        Context context = RuntimeEnvironment.getApplication();
        AppLibrary.Entry entry = entry("com.example.notes", "Notes");
        ShortcutInfo info = AppShortcuts.buildInfo(context, entry);
        assertEquals(AppShortcuts.shortcutId("com.example.notes"), info.getId());
        assertEquals("Notes", info.getShortLabel());
        Intent intent = info.getIntent();
        assertEquals(AppShortcuts.ACTION_LAUNCH_APP, intent.getAction());
        assertEquals("com.example.notes",
                intent.getStringExtra(AppShortcuts.EXTRA_BUNDLE_ID));
        assertEquals(MainActivity.class.getName(),
                intent.getComponent().getClassName());
    }
}
