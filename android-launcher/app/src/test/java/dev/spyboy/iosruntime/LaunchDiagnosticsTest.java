package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class LaunchDiagnosticsTest {

    @Test
    public void captionNamesExactStageAndRetry() {
        String diagnostics = "scene connected but no window was created "
                + "(executed true, fatal None, main_return None)\n"
                + "window: handle=0x0 app_addr=0x0 guest_addr=0x0 host_root=false";
        assertEquals(
                "App UI not running yet: scene connected but no window was created "
                        + "(executed true, fatal None, main_return None)\n"
                        + "Tap to retry launch",
                LaunchDiagnostics.caption(diagnostics));
        assertTrue(LaunchDiagnostics.isPlaceholder(diagnostics));
    }

    @Test
    public void captionFallsBackWithoutDiagnostics() {
        assertEquals("App UI not running yet\nTap to retry launch",
                LaunchDiagnostics.caption(""));
        assertEquals("App UI not running yet\nTap to retry launch",
                LaunchDiagnostics.caption(null));
        assertFalse(LaunchDiagnostics.isPlaceholder(""));
        assertFalse(LaunchDiagnostics.isPlaceholder(
                "guest window live: handle=0x1 root=Hosting (0x2)"));
    }

    @Test
    public void tapDiagSectionExtractsTrailLines() {
        String trail = "stage home shown\nTAPDIAG touch down guest=(1,2)\n"
                + "LAUNCHDIAG guestWindow=false scene connected\nother";
        String section = LaunchDiagnostics.tapDiagSection(trail);
        assertTrue(section.contains("TAPDIAG touch down"));
        assertTrue(section.contains("LAUNCHDIAG guestWindow=false"));
        assertFalse(section.contains("stage home"));
        assertEquals("", LaunchDiagnostics.tapDiagSection(null));
    }

    @Test
    public void importReportSectionWrapsNativeReport() {
        String report = "bundle\tcom.example.app\tExample\t1.0\n"
                + "imports\t10 resolved\t2 unresolved\t1 bulk-trap\n"
                + "unresolved\tobjc-class\t_OBJC_CLASS_$_Foo\n";
        String section = LaunchDiagnostics.importReportSection(report);
        assertTrue(section.startsWith("\nImport report\nbundle\t"));
        assertTrue(section.contains("unresolved\tobjc-class\t_OBJC_CLASS_$_Foo\n"));
        assertEquals("", LaunchDiagnostics.importReportSection(""));
        assertEquals("", LaunchDiagnostics.importReportSection(null));
    }

    @Test
    public void shareTextCarriesFullEvidence() {
        String text = LaunchDiagnostics.shareText(
                "Example", "Placeholder", "stage line\nwindow: handle=0x0");
        assertTrue(text.contains("App: Example"));
        assertTrue(text.contains("Status: Placeholder"));
        assertTrue(text.contains("window: handle=0x0"));
    }
}
