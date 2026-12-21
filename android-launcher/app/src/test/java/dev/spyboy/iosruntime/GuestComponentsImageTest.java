package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.annotation.Config;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;

@RunWith(RobolectricTestRunner.class)
@Config(sdk = 34)
public class GuestComponentsImageTest {

    /** In-memory APK assets: path to bytes, directories derived. */
    private static final class FakeAssets implements GuestSystemImage.AssetSource {
        final Map<String, byte[]> files = new LinkedHashMap<>();

        FakeAssets with(String path, String text) {
            files.put(path, text.getBytes(StandardCharsets.UTF_8));
            return this;
        }

        @Override
        public String[] list(String path) {
            Set<String> names = new TreeSet<>();
            String prefix = path + "/";
            for (String file : files.keySet()) {
                if (file.startsWith(prefix)) {
                    String rest = file.substring(prefix.length());
                    int slash = rest.indexOf('/');
                    names.add(slash < 0 ? rest : rest.substring(0, slash));
                }
            }
            return names.toArray(new String[0]);
        }

        @Override
        public InputStream open(String path) throws IOException {
            byte[] bytes = files.get(path);
            if (bytes == null) {
                throw new IOException("no asset " + path);
            }
            return new ByteArrayInputStream(bytes);
        }
    }

    private static FakeAssets components(String stamp) {
        return new FakeAssets()
                .with(GuestComponentsImage.ASSET_STAMP, stamp + "\n")
                .with("guest-components/System/Library/Frameworks/SwiftUI.framework/SwiftUI",
                        "swiftui-bytes")
                .with("guest-components/usr/lib/swift/libswiftCore.dylib", "core-bytes")
                .with("guest-components/usr/share/icu/icudt76l.dat", "icu-bytes");
    }


    private static String readText(File file) throws IOException {
        return new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
    }

    private static File newRoot() throws IOException {
        File root = Files.createTempDirectory("guest-components-test").toFile();
        // A pre-existing guest system file the overlay must keep.
        File uikit = new File(root,
                "System/Library/Frameworks/UIKit.framework/UIKit");
        uikit.getParentFile().mkdirs();
        Files.write(uikit.toPath(), "uikit-bytes".getBytes(StandardCharsets.UTF_8));
        return root;
    }

    @Test
    public void absentStampSkipsOverlay() throws IOException {
        File root = newRoot();
        GuestComponentsImage.Result result = GuestComponentsImage.install(
                root, components(GuestComponentsImage.ABSENT_STAMP), null);
        assertTrue(result.ok);
        assertTrue(result.absent);
        assertFalse(new File(root, "usr/lib/swift/libswiftCore.dylib").exists());
    }

    @Test
    public void missingStampAssetSkipsOverlay() throws IOException {
        File root = newRoot();
        FakeAssets assets = components("stamp-1");
        assets.files.remove(GuestComponentsImage.ASSET_STAMP);
        GuestComponentsImage.Result result = GuestComponentsImage.install(
                root, assets, null);
        assertTrue(result.ok);
        assertTrue(result.absent);
    }

    @Test
    public void overlayInstallsAndKeepsSystemFiles() throws IOException {
        File root = newRoot();
        GuestComponentsImage.Result result = GuestComponentsImage.install(
                root, components("stamp-1"), null);
        assertTrue(result.ok);
        assertFalse(result.absent);
        assertTrue(result.extracted);
        assertEquals(3, result.files);
        assertEquals("swiftui-bytes", readText(new File(root, "System/Library/Frameworks/SwiftUI.framework/SwiftUI")));
        assertEquals("core-bytes", readText(new File(root, "usr/lib/swift/libswiftCore.dylib")));
        assertEquals("icu-bytes", readText(new File(root, "usr/share/icu/icudt76l.dat")));
        assertEquals("uikit-bytes", readText(new File(root, "System/Library/Frameworks/UIKit.framework/UIKit")));
        assertEquals("stamp-1", readText(new File(root, GuestComponentsImage.STAMP_FILE)));
    }

    @Test
    public void sameStampIsNoopAndNewStampReinstalls() throws IOException {
        File root = newRoot();
        GuestComponentsImage.install(root, components("stamp-1"), null);

        GuestComponentsImage.Result again = GuestComponentsImage.install(
                root, components("stamp-1"), null);
        assertTrue(again.ok);
        assertFalse(again.extracted);

        FakeAssets updated = components("stamp-2");
        updated.with("guest-components/usr/lib/swift/libswiftCore.dylib", "core-v2");
        GuestComponentsImage.Result refreshed = GuestComponentsImage.install(
                root, updated, null);
        assertTrue(refreshed.ok);
        assertTrue(refreshed.extracted);
        assertEquals("core-v2", readText(new File(root, "usr/lib/swift/libswiftCore.dylib")));
        assertEquals("stamp-2", readText(new File(root, GuestComponentsImage.STAMP_FILE)));
    }

    @Test
    public void updateRemovesFilesTheNewImageDropped() throws IOException {
        File root = newRoot();
        GuestComponentsImage.install(root, components("stamp-1"), null);
        assertTrue(new File(root, "usr/share/icu/icudt76l.dat").isFile());

        FakeAssets updated = components("stamp-2");
        updated.files.remove("guest-components/usr/share/icu/icudt76l.dat");
        GuestComponentsImage.Result refreshed = GuestComponentsImage.install(
                root, updated, null);
        assertTrue(refreshed.ok);
        assertTrue(refreshed.extracted);
        assertFalse(new File(root, "usr/share/icu/icudt76l.dat").exists());
        assertEquals("swiftui-bytes", readText(new File(root,
                "System/Library/Frameworks/SwiftUI.framework/SwiftUI")));
        assertEquals("uikit-bytes", readText(new File(root,
                "System/Library/Frameworks/UIKit.framework/UIKit")));
    }

    @Test
    public void absentStampRemovesPreviousOverlayAndRestoresShadowedSystemFile()
            throws IOException {
        File root = newRoot();
        FakeAssets withCombine = components("stamp-1")
                .with("guest-components/System/Library/Frameworks/Combine.framework/Combine",
                        "real-combine");
        GuestComponentsImage.install(root, withCombine, null);
        assertEquals("real-combine", readText(new File(root,
                "System/Library/Frameworks/Combine.framework/Combine")));

        FakeAssets absent = components(GuestComponentsImage.ABSENT_STAMP)
                .with("guest-system/System/Library/Frameworks/Combine.framework/Combine",
                        "stub-combine");
        GuestComponentsImage.Result result = GuestComponentsImage.install(
                root, absent, null);
        assertTrue(result.ok);
        assertTrue(result.absent);
        assertFalse(new File(root,
                "System/Library/Frameworks/SwiftUI.framework/SwiftUI").exists());
        assertFalse(new File(root, "usr/lib/swift/libswiftCore.dylib").exists());
        assertEquals("stub-combine", readText(new File(root,
                "System/Library/Frameworks/Combine.framework/Combine")));
        assertEquals("uikit-bytes", readText(new File(root,
                "System/Library/Frameworks/UIKit.framework/UIKit")));
        assertFalse(new File(root, GuestComponentsImage.STAMP_FILE).exists());
        assertFalse(new File(root, GuestComponentsImage.FILES_FILE).exists());
    }

    @Test
    public void sameStampReinstallsWhenRecordedFileIsMissing() throws IOException {
        File root = newRoot();
        GuestComponentsImage.install(root, components("stamp-1"), null);
        File core = new File(root, "usr/lib/swift/libswiftCore.dylib");
        assertTrue(core.delete());

        GuestComponentsImage.Result again = GuestComponentsImage.install(
                root, components("stamp-1"), null);
        assertTrue(again.ok);
        assertTrue(again.extracted);
        assertEquals("core-bytes", readText(core));
    }

    @Test
    public void stampWithoutTreeIsFailureNotCrash() throws IOException {
        File root = newRoot();
        FakeAssets broken = new FakeAssets()
                .with(GuestComponentsImage.ASSET_STAMP, "stamp-1\n");
        GuestComponentsImage.Result result = GuestComponentsImage.install(
                root, broken, null);
        assertFalse(result.ok);
    }
}
