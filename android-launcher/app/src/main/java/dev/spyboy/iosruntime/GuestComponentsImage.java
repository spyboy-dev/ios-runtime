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
import java.util.HashSet;
import java.util.List;
import java.util.Set;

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
 *
 * The overlay records every file it installs in
 * {@code .components-files}. Without that record an
 * update could only write, never remove: a component
 * file dropped or renamed in a newer image stayed in
 * the installed root and remained loadable next to the
 * new SwiftUI/Combine, and a build packaged without
 * components left the whole previous overlay in place,
 * mismatched against the new host patch tables (the
 * pinned-image check in the APK build exists because
 * exactly that mismatch crashed the SwiftUI fixture).
 * With the record, an update deletes files the new
 * image no longer carries, an absent build removes the
 * previous overlay, and a same-stamp launch whose
 * recorded files are missing reinstalls instead of
 * trusting the stamp alone. A removed file that
 * shadowed a guest-system file (Combine) is restored
 * from the packaged system tree rather than deleted,
 * so the root matches a fresh install of the same APK.
 */
final class GuestComponentsImage {

    static final String ASSET_ROOT = "guest-components";
    static final String ASSET_STAMP = "guest-components-stamp.txt";
    static final String STAMP_FILE = ".components-stamp";
    static final String FILES_FILE = ".components-files";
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
            stamp = ABSENT_STAMP;
        }
        if (stamp.isEmpty() || ABSENT_STAMP.equals(stamp)) {
            return removeOverlay(targetRoot, assets);
        }
        List<String> installed = readInstalledFiles(targetRoot);
        if (stamp.equals(readInstalledStamp(targetRoot))
                && installed != null && allPresent(targetRoot, installed)) {
            return new Result(true, false, false, 0, 0, stamp, "");
        }
        List<String> paths = new ArrayList<>();
        try {
            collect(assets, ASSET_ROOT, paths);
        } catch (IOException e) {
            return Result.failure("The guest components image could not be read: "
                    + e.getMessage());
        }
        // A stamp with no tree behind it is broken packaging,
        // not an absent image: collect() reports the bare
        // root as one file, which has no relative path.
        if (paths.isEmpty()
                || (paths.size() == 1 && ASSET_ROOT.equals(paths.get(0)))) {
            return Result.failure("The guest components image is missing from this build.");
        }
        List<String> relatives = new ArrayList<>(paths.size());
        long bytes = 0;
        try {
            for (int i = 0; i < paths.size(); i++) {
                String assetPath = paths.get(i);
                String relative = assetPath.substring(ASSET_ROOT.length() + 1);
                relatives.add(relative);
                bytes += copyAsset(assets, assetPath, new File(targetRoot, relative));
                if (progress != null) {
                    progress.onProgress(i + 1, paths.size());
                }
            }
            if (installed != null) {
                Set<String> keep = new HashSet<>(relatives);
                for (String stale : installed) {
                    if (!keep.contains(stale)) {
                        removeOrRestore(targetRoot, assets, stale);
                    }
                }
            }
            // File record first, stamp last: the stamp is the
            // commit marker an interrupted overlay retries on.
            Files.write(new File(targetRoot, FILES_FILE).toPath(),
                    String.join("\n", relatives).getBytes(StandardCharsets.UTF_8));
            Files.write(new File(targetRoot, STAMP_FILE).toPath(),
                    stamp.getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) {
            return Result.failure("The guest components image could not be installed: "
                    + e.getMessage());
        }
        return new Result(true, false, true, paths.size(), bytes, stamp, "");
    }

    /**
     * The packaged build carries no components: remove a
     * previous overlay so no stale SwiftUI/Combine stays
     * loadable against this build. The file record is
     * deleted last, so an interrupted removal retries.
     */
    private static Result removeOverlay(File targetRoot,
                                        GuestSystemImage.AssetSource assets) {
        List<String> installed = readInstalledFiles(targetRoot);
        if (installed == null) {
            return Result.absent();
        }
        try {
            for (String relative : installed) {
                removeOrRestore(targetRoot, assets, relative);
            }
            Files.deleteIfExists(new File(targetRoot, STAMP_FILE).toPath());
            Files.deleteIfExists(new File(targetRoot, FILES_FILE).toPath());
        } catch (IOException e) {
            return Result.failure("The guest components image could not be removed: "
                    + e.getMessage());
        }
        return Result.absent();
    }

    /**
     * Delete one recorded overlay file, restoring the
     * guest-system file it shadowed when the packaged
     * system tree carries the same relative path.
     */
    private static void removeOrRestore(File targetRoot,
                                        GuestSystemImage.AssetSource assets,
                                        String relative) throws IOException {
        if (!isSafeRelative(relative)) {
            return;
        }
        File out = new File(targetRoot, relative);
        try {
            copyAsset(assets, GuestSystemImage.ASSET_ROOT + "/" + relative, out);
            return;
        } catch (IOException e) {
            // No system file at this path; the overlay file
            // is simply removed below.
        }
        Files.deleteIfExists(out.toPath());
        pruneEmptyParents(targetRoot, out.getParentFile());
    }

    private static long copyAsset(GuestSystemImage.AssetSource assets,
                                  String assetPath, File out) throws IOException {
        File parent = out.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IOException("cannot create " + parent.getName());
        }
        long bytes = 0;
        try (InputStream in = assets.open(assetPath);
             OutputStream stream = new FileOutputStream(out)) {
            byte[] buffer = new byte[64 * 1024];
            int read;
            while ((read = in.read(buffer)) != -1) {
                stream.write(buffer, 0, read);
                bytes += read;
            }
        }
        return bytes;
    }

    private static void pruneEmptyParents(File targetRoot, File dir) {
        while (dir != null && !dir.equals(targetRoot)) {
            String[] names = dir.list();
            if (names == null || names.length > 0 || !dir.delete()) {
                return;
            }
            dir = dir.getParentFile();
        }
    }

    private static boolean allPresent(File targetRoot, List<String> relatives) {
        for (String relative : relatives) {
            if (!isSafeRelative(relative)
                    || !new File(targetRoot, relative).isFile()) {
                return false;
            }
        }
        return true;
    }

    private static boolean isSafeRelative(String relative) {
        return !relative.isEmpty() && !relative.startsWith("/")
                && !relative.contains("..");
    }

    /** Recorded overlay files, or null when no record exists. */
    private static List<String> readInstalledFiles(File targetRoot) {
        File filesFile = new File(targetRoot, FILES_FILE);
        if (!filesFile.isFile()) {
            return null;
        }
        try (InputStream in = new FileInputStream(filesFile)) {
            String text = new String(in.readAllBytes(), StandardCharsets.UTF_8);
            List<String> relatives = new ArrayList<>();
            for (String line : text.split("\n")) {
                String relative = line.trim();
                if (!relative.isEmpty()) {
                    relatives.add(relative);
                }
            }
            return relatives;
        } catch (IOException e) {
            return null;
        }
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
