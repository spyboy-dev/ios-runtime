package dev.spyboy.iosruntime;

/**
 * Placeholder launch diagnostics formatting: the native
 * side records the exact stage that stopped short of a
 * guest window (first line) plus evidence lines. The
 * placeholder caption shows the stage and the retry
 * affordance; Settings and the share export carry the
 * full text.
 */
public final class LaunchDiagnostics {

    private LaunchDiagnostics() {
    }

    /** First diagnostics line, or the generic caption. */
    public static String caption(String diagnostics) {
        String first = firstLine(diagnostics);
        if (first.isEmpty()) {
            return "App UI not running yet\nTap to retry launch";
        }
        return "App UI not running yet: " + first + "\nTap to retry launch";
    }

    /** True when diagnostics describe a placeholder fallback. */
    public static boolean isPlaceholder(String diagnostics) {
        return diagnostics != null && !diagnostics.isEmpty()
                && !diagnostics.startsWith("guest window live");
    }

    /** Share/settings body: status plus full diagnostics. */
    public static String shareText(String appName, String status, String diagnostics) {
        StringBuilder out = new StringBuilder();
        out.append("iOS Runtime launch diagnostics\n\n");
        if (appName != null && !appName.isEmpty()) {
            out.append("App: ").append(appName).append("\n");
        }
        if (status != null && !status.isEmpty()) {
            out.append("Status: ").append(status).append("\n");
        }
        out.append("\n").append(
                diagnostics == null || diagnostics.isEmpty()
                        ? "(no launch diagnostics recorded)"
                        : diagnostics);
        out.append("\n");
        return out.toString();
    }

    /**
     * Import report section for the share export: the
     * native tab-separated report verbatim under a header,
     * or empty when no load reached binding.
     */
    public static String importReportSection(String report) {
        if (report == null || report.trim().isEmpty()) {
            return "";
        }
        String body = report.endsWith("\n") ? report : report + "\n";
        return "\nImport report\n" + body;
    }

    /** TAPDIAG/LAUNCHDIAG lines extracted from the startup trail. */
    public static String tapDiagSection(String trail) {
        if (trail == null || trail.isEmpty()) {
            return "";
        }
        StringBuilder out = new StringBuilder();
        for (String line : trail.split("\n")) {
            if (line.contains("TAPDIAG") || line.contains("LAUNCHDIAG")) {
                out.append(line.trim()).append("\n");
            }
        }
        return out.toString();
    }

    private static String firstLine(String text) {
        if (text == null) {
            return "";
        }
        String trimmed = text.trim();
        int newline = trimmed.indexOf('\n');
        return newline < 0 ? trimmed : trimmed.substring(0, newline).trim();
    }
}
