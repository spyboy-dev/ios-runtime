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
 * The guest system image packaged in the APK assets
 * ({@code guest-system/} tree plus {@code guest-system-stamp.txt},
 * both generated at build time from
 * {@code tools/guest-dylib/guest-system}).
 *
 * On first launch, and whenever the packaged stamp differs
 * from the installed one, the tree is extracted to
 * {@code filesDir/guest-system} and the runtime is pointed
 * at it, so guest dylibs execute on device. Extraction goes
 * to a staging directory and swaps in only when complete;
 * a failure is a typed error the preparation screen shows,
 * never a silent host-only fallback.
 */
final class GuestSystemImage {

    static final String ASSET_ROOT = "guest-system";
    static final String ASSET_STAMP = "guest-system-stamp.txt";
    static final String INSTALLED_DIR = "guest-system";
    static final String STAMP_FILE = ".stamp";

    /** Asset access, abstracted so tests run without an APK. */
    interface AssetSource {
        /** Names directly under {@code path}; empty for a file. */
        String[] list(String path) throws IOException;

        InputStream open(String path) throws IOException;
    }

    interface Progress {
        void onProgress(int filesDone, int filesTotal);
    }

    static final class Result {
        final boolean ok;
        final boolean extracted;
        final int files;
        final long bytes;
        final String stamp;
        final String error;

        private Result(boolean ok, boolean extracted, int files, long bytes,
                       String stamp, String error) {
            this.ok = ok;
            this.extracted = extracted;
            this.files = files;
            this.bytes = bytes;
            this.stamp = stamp;
            this.error = error;
        }

        static Result failure(String error) {
            return new Result(false, false, 0, 0, "", error);
        }
    }

    private GuestSystemImage() {
    }

    static File installedDir(File filesDir) {
        return new File(filesDir, INSTALLED_DIR);
    }

    /**
     * Install or refresh the image. Returns the installed
     * state; {@code ok == false} carries a user-facing error.
     */
    static Result install(File filesDir, AssetSource assets, Progress progress) {
        String stamp;
        try {
            stamp = readAssetText(assets, ASSET_STAMP).trim();
        } catch (IOException e) {
            return Result.failure("The guest system image is missing from this build.");
        }
        if (stamp.isEmpty()) {
            return Result.failure("The guest system image is missing from this build.");
        }
        File target = installedDir(filesDir);
        if (stamp.equals(readInstalledStamp(target))) {
            return new Result(true, false, countFiles(target), directoryBytes(target),
                    stamp, "");
        }
        List<String> paths = new ArrayList<>();
        try {
            collect(assets, ASSET_ROOT, paths);
        } catch (IOException e) {
            return Result.failure("The guest system image could not be read: "
                    + e.getMessage());
        }
        if (paths.isEmpty()) {
            return Result.failure("The guest system image is missing from this build.");
        }
        File staging = new File(filesDir, INSTALLED_DIR + ".installing");
        deleteTree(staging);
        long bytes = 0;
        try {
            for (int i = 0; i < paths.size(); i++) {
                String assetPath = paths.get(i);
                String relative = assetPath.substring(ASSET_ROOT.length() + 1);
                File out = new File(staging, relative);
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
            Files.write(new File(staging, STAMP_FILE).toPath(),
                    stamp.getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) {
            deleteTree(staging);
            return Result.failure("The guest system image could not be installed: "
                    + e.getMessage());
        }
        File previous = new File(filesDir, INSTALLED_DIR + ".previous");
        deleteTree(previous);
        if (target.exists() && !target.renameTo(previous)) {
            deleteTree(staging);
            return Result.failure("The guest system image could not be updated.");
        }
        if (!staging.renameTo(target)) {
            // Put the previous image back rather than none.
            if (previous.exists()) {
                previous.renameTo(target);
            }
            deleteTree(staging);
            return Result.failure("The guest system image could not be installed.");
        }
        deleteTree(previous);
        return new Result(true, true, paths.size(), bytes, stamp, "");
    }

    private static void collect(AssetSource assets, String path, List<String> out)
            throws IOException {
        String[] names = assets.list(path);
        if (names == null || names.length == 0) {
            out.add(path);
            return;
        }
        for (String name : names) {
            collect(assets, path + "/" + name, out);
        }
    }

    private static String readAssetText(AssetSource assets, String path) throws IOException {
        try (InputStream in = assets.open(path)) {
            return new String(in.readAllBytes(), StandardCharsets.UTF_8);
        }
    }

    private static String readInstalledStamp(File target) {
        File stampFile = new File(target, STAMP_FILE);
        if (!stampFile.isFile()) {
            return "";
        }
        try (InputStream in = new FileInputStream(stampFile)) {
            return new String(in.readAllBytes(), StandardCharsets.UTF_8).trim();
        } catch (IOException e) {
            return "";
        }
    }

    private static int countFiles(File dir) {
        File[] files = dir.listFiles();
        if (files == null) {
            return 0;
        }
        int total = 0;
        for (File file : files) {
            total += file.isDirectory() ? countFiles(file) : 1;
        }
        return total;
    }

    private static long directoryBytes(File dir) {
        File[] files = dir.listFiles();
        if (files == null) {
            return 0;
        }
        long total = 0;
        for (File file : files) {
            total += file.isDirectory() ? directoryBytes(file) : file.length();
        }
        return total;
    }

    private static void deleteTree(File file) {
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) {
                deleteTree(child);
            }
        }
        file.delete();
    }
}
