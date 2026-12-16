package dev.spyboy.iosruntime;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;

/**
 * The guest components image packaged in the APK assets
 * ({@code guest-components/} tree plus
 * {@code guest-components-stamp.txt}, both generated at
 * build time from the staged P2 guest image: SwiftUI,
 * swift-foundation, the Swift runtime, ICU, sqlite,
 * libxml2).
 *
 * The components tree mirrors the system layout, so the
 * launcher overlays it onto the installed guest system
 * root: the runtime then resolves both images from the
 * one installed directory, exactly as the merged-root
 * probes do. The overlay stamp is written last inside
 * the root, so an interrupted overlay retries on the
 * next launch. When the build packaged no components
 * (stamp {@code absent}, or no stamp asset at all), the
 * overlay is skipped and the guest system image stands
 * alone. A failed overlay is reported by the caller but
 * does not block the system image: UIKit-class apps run
 * without it.
 */
final class GuestComponentsImage {

    static final String ASSET_ROOT = "guest-components";
    static final String ASSET_STAMP = "guest-components-stamp.txt";
    static final String STAMP_FILE = ".components-stamp";
    static final String ABSENT_STAMP = "absent";

    static final class Result {
        final boolean ok;
        final boolean absent;
        final boolean extracted;
        final int files;
        final long bytes;
        final String stamp;
        final String error;

        private Result(boolean ok, boolean absent, boolean extracted, int files,
                       long bytes, String stamp, String error) {
            this.ok = ok;
            this.absent = absent;
            this.extracted = extracted;
            this.files = files;
            this.bytes = bytes;
            this.stamp = stamp;
            this.error = error;
        }

        static Result failure(String error) {
            return new Result(false, false, false, 0, 0, "", error);
        }

        static Result absent() {
            return new Result(true, true, false, 0, 0, "", "");
        }
    }

    private GuestComponentsImage() {
    }

    /**
     * Overlay the packaged components onto the installed
     * guest system root. Returns the overlay state;
     * {@code ok == false} carries a user-facing error.
     */
    static Result install(File targetRoot, GuestSystemImage.AssetSource assets,
                          GuestSystemImage.Progress progress) {
        String stamp;
        try {
            stamp = readAssetText(assets, ASSET_STAMP).trim();
        } catch (IOException e) {
            // Builds before components packaging carry no
            // stamp asset; that is the absent case, not an error.
            return Result.absent();
        }
        if (stamp.isEmpty() || ABSENT_STAMP.equals(stamp)) {
            return Result.absent();
        }
        if (stamp.equals(readInstalledStamp(targetRoot))) {
            return new Result(true, false, false, 0, 0, stamp, "");
        }
        List<String> paths = new ArrayList<>();
        try {
            collect(assets, ASSET_ROOT, paths);
        } catch (IOException e) {
            return Result.failure("The guest components image could not be read: "
                    + e.getMessage());
        }
        if (paths.isEmpty()) {
            return Result.absent();
        }
        long bytes = 0;
        try {
            for (int i = 0; i < paths.size(); i++) {
                String assetPath = paths.get(i);
                String relative = assetPath.substring(ASSET_ROOT.length() + 1);
                File out = new File(targetRoot, relative);
                File parent = out.getParentFile();
                if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
                    throw new IOException("cannot create " + parent.getName());
                }
                try (InputStream in = assets.open(assetPath);
                     OutputStream stream = new FileOutputStream(out)) {
                    byte[] buffer = new byte[64 * 1024];
                    int read;
                    while ((read = in.read(buffer)) != -1) {
                        stream.write(buffer, 0, read);
                        bytes += read;
                    }
                }
                if (progress != null) {
                    progress.onProgress(i + 1, paths.size());
                }
            }
            Files.write(new File(targetRoot, STAMP_FILE).toPath(),
                    stamp.getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) {
            return Result.failure("The guest components image could not be installed: "
                    + e.getMessage());
        }
        return new Result(true, false, true, paths.size(), bytes, stamp, "");
    }

    private static void collect(GuestSystemImage.AssetSource assets, String path,
                                List<String> out) throws IOException {
        String[] names = assets.list(path);
        if (names == null || names.length == 0) {
            out.add(path);
            return;
        }
        for (String name : names) {
            collect(assets, path + "/" + name, out);
        }
    }

    private static String readAssetText(GuestSystemImage.AssetSource assets,
                                        String path) throws IOException {
        try (InputStream in = assets.open(path)) {
            return new String(in.readAllBytes(), StandardCharsets.UTF_8);
        }
    }

    private static String readInstalledStamp(File targetRoot) {
        File stampFile = new File(targetRoot, STAMP_FILE);
        if (!stampFile.isFile()) {
            return "";
        }
        try (InputStream in = new FileInputStream(stampFile)) {
            return new String(in.readAllBytes(), StandardCharsets.UTF_8).trim();
        } catch (IOException e) {
            return "";
        }
    }
}
