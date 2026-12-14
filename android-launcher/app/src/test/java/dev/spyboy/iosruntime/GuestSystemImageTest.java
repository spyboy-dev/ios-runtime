package dev.spyboy.iosruntime;

import static org.junit.Assert.assertArrayEquals;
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
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

@RunWith(RobolectricTestRunner.class)
@Config(sdk = 34)
public class GuestSystemImageTest {

    /** In-memory APK assets: path to bytes, directories derived. */
    private static final class FakeAssets implements GuestSystemImage.AssetSource {
        final Map<String, byte[]> files = new LinkedHashMap<>();

        FakeAssets with(String path, String text) {
            files.put(path, text.getBytes(StandardCharsets.UTF_8));
            return this;
        }

        @Override
        public String[] list(String path) {
            Set<String> names = new LinkedHashSet<>();
            for (String file : files.keySet()) {
                if (file.startsWith(path + "/")) {
                    String rest = file.substring(path.length() + 1);
                    names.add(rest.split("/")[0]);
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

    private static FakeAssets image(String stamp, String uikitBytes) {
        return new FakeAssets()
                .with(GuestSystemImage.ASSET_STAMP, stamp + "\n")
                .with("guest-system/System/Library/Frameworks/UIKit.framework/UIKit",
                        uikitBytes)
                .with("guest-system/System/Library/Frameworks/UIKit.framework/Info.plist",
                        "plist")
                .with("guest-system/usr/lib/libdemo.dylib", "demo");
    }

    @Test
    public void firstLaunchExtractsTreeAndStamp() throws Exception {
        File filesDir = Files.createTempDirectory("guest-image").toFile();
        List<String> progress = new ArrayList<>();
        GuestSystemImage.Result result = GuestSystemImage.install(
                filesDir, image("stamp-1", "uikit-v1"),
                (done, total) -> progress.add(done + "/" + total));
        assertTrue(result.ok);
        assertTrue(result.extracted);
        assertEquals(3, result.files);
        assertEquals("stamp-1", result.stamp);
        File installed = GuestSystemImage.installedDir(filesDir);
        assertArrayEquals("uikit-v1".getBytes(StandardCharsets.UTF_8),
                Files.readAllBytes(new File(installed,
                        "System/Library/Frameworks/UIKit.framework/UIKit").toPath()));
        assertTrue(new File(installed, "usr/lib/libdemo.dylib").isFile());
        assertEquals("3/3", progress.get(progress.size() - 1));
        assertFalse(new File(filesDir, "guest-system.installing").exists());
    }

    @Test
    public void matchingStampSkipsExtraction() throws Exception {
        File filesDir = Files.createTempDirectory("guest-image").toFile();
        assertTrue(GuestSystemImage.install(filesDir, image("stamp-1", "uikit-v1"),
                null).ok);
        GuestSystemImage.Result second = GuestSystemImage.install(
                filesDir, image("stamp-1", "uikit-changed"), null);
        assertTrue(second.ok);
        assertFalse(second.extracted);
        File installed = GuestSystemImage.installedDir(filesDir);
        assertArrayEquals("uikit-v1".getBytes(StandardCharsets.UTF_8),
                Files.readAllBytes(new File(installed,
                        "System/Library/Frameworks/UIKit.framework/UIKit").toPath()));
    }

    @Test
    public void newStampReplacesInstalledImage() throws Exception {
        File filesDir = Files.createTempDirectory("guest-image").toFile();
        assertTrue(GuestSystemImage.install(filesDir, image("stamp-1", "uikit-v1"),
                null).ok);
        GuestSystemImage.Result updated = GuestSystemImage.install(
                filesDir, image("stamp-2", "uikit-v2"), null);
        assertTrue(updated.ok);
        assertTrue(updated.extracted);
        File installed = GuestSystemImage.installedDir(filesDir);
        assertArrayEquals("uikit-v2".getBytes(StandardCharsets.UTF_8),
                Files.readAllBytes(new File(installed,
                        "System/Library/Frameworks/UIKit.framework/UIKit").toPath()));
        assertFalse(new File(filesDir, "guest-system.previous").exists());
    }

    @Test
    public void missingImageIsTypedFailure() throws Exception {
        File filesDir = Files.createTempDirectory("guest-image").toFile();
        GuestSystemImage.Result result = GuestSystemImage.install(
                filesDir, new FakeAssets(), null);
        assertFalse(result.ok);
        assertTrue(result.error.contains("missing"));
        assertFalse(GuestSystemImage.installedDir(filesDir).exists());
    }
}
