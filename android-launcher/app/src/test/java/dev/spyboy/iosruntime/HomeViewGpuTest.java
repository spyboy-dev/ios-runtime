package dev.spyboy.iosruntime;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.content.Context;
import android.graphics.Rect;
import android.view.View;
import android.view.ViewGroup;
import android.widget.TextView;

import org.junit.Test;
import org.junit.runner.RunWith;
import org.robolectric.RobolectricTestRunner;
import org.robolectric.RuntimeEnvironment;
import org.robolectric.annotation.Config;

import java.util.List;

@RunWith(RobolectricTestRunner.class)
@Config(sdk = 34)
public class HomeViewGpuTest {

    private static class Listener implements HomeView.Listener {
        boolean rechecked;

        @Override
        public void onLaunch(HomeView.Item item, Rect iconBounds) {
        }

        @Override
        public void onInstall() {
        }

        @Override
        public void onSettings() {
        }

        @Override
        public void onRemove(HomeView.Item item) {
        }

        @Override
        public void onOrderChanged(List<String> gridIds, List<String> dockIds) {
        }

        @Override
        public void onGpuRecheck() {
            rechecked = true;
        }
    }

    private static TextView findText(View root, String text) {
        if (root instanceof TextView
                && text.contentEquals(((TextView) root).getText())) {
            return (TextView) root;
        }
        if (root instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) root;
            for (int i = 0; i < group.getChildCount(); i++) {
                TextView hit = findText(group.getChildAt(i), text);
                if (hit != null) {
                    return hit;
                }
            }
        }
        return null;
    }

    private static View findByDescription(View root, String description) {
        if (description.equals(String.valueOf(root.getContentDescription()))) {
            return root;
        }
        if (root instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) root;
            for (int i = 0; i < group.getChildCount(); i++) {
                View hit = findByDescription(group.getChildAt(i), description);
                if (hit != null) {
                    return hit;
                }
            }
        }
        return null;
    }

    @Test
    public void gpuCardShowsVerdictAndRechecksOnTap() {
        Context context = RuntimeEnvironment.getApplication();
        Listener listener = new Listener();
        HomeView home = new HomeView(context, listener);

        // Before any check lands the card says so plainly.
        assertNotNull(findText(home, "GPU check unavailable"));

        home.setGpuResult(GpuCheck.parse(
                "device=Adreno 830;vulkan=1.3;d32=1;verdict=ready"));
        assertNotNull(findText(home, "GPU ready"));

        home.setGpuResult(GpuCheck.parse(
                "device=Mali-G720;vulkan=1.3;d32=0;verdict=limited"));
        assertNotNull(findText(home, "GPU limited \u00b7 details in Settings"));

        View card = findByDescription(home,
                "GPU limited: Metal apps use CPU rendering. "
                        + "Mali-G720 \u00b7 Vulkan 1.3");
        assertNotNull(card);
        assertTrue(card.performClick());
        assertEquals(true, listener.rechecked);
    }

    @Test
    public void gpuCardKeepsTechDetailOffHome() {
        Context context = RuntimeEnvironment.getApplication();
        HomeView home = new HomeView(context, new Listener());
        home.setGpuResult(GpuCheck.parse(
                "device=Adreno 618;vulkan=1.1;d32=1;verdict=ready;"
                        + "depth=D32_SFLOAT;"
                        + "floor=small:shaderOutputLayer,shaderOutputViewportIndex;"
                        + "tier=small;driver=system;timing=untimed"));
        // One short line on home; the device/depth/tier/
        // missing detail lives in Settings, not here.
        assertNotNull(findText(home, "GPU ready"));
        assertNull(findText(home,
                "Adreno 618 \u00b7 Vulkan 1.1 \u00b7 depth D32_SFLOAT \u00b7 tier small"
                        + " \u00b7 missing shaderOutputLayer, shaderOutputViewportIndex"));
    }

    @Test
    public void gpuCardKeepsTouchHeightAndNoticeKeepsSideMargins() {
        Context context = RuntimeEnvironment.getApplication();
        HomeView home = new HomeView(context, new Listener());
        float density = context.getResources().getDisplayMetrics().density;
        int width = Math.round(390 * density);
        int height = Math.round(844 * density);
        home.measure(
                View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY),
                View.MeasureSpec.makeMeasureSpec(height, View.MeasureSpec.EXACTLY));
        home.layout(0, 0, width, height);

        // The GPU card is the recheck tap target: at least
        // 48dp tall, not just its 13sp text line.
        View card = findByDescription(home, "GPU check unavailable");
        assertNotNull(card);
        assertTrue(card.getHeight() >= Math.round(48 * density));

        // Long notices wrap inside the capsule with side
        // margins instead of running edge to edge.
        home.showNotice("App installed. Metal apps use CPU rendering on this GPU.");
        TextView notice = findText(home,
                "App installed. Metal apps use CPU rendering on this GPU.");
        assertNotNull(notice);
        ViewGroup.MarginLayoutParams params =
                (ViewGroup.MarginLayoutParams) notice.getLayoutParams();
        assertEquals(Math.round(16 * density), params.leftMargin);
        assertEquals(Math.round(16 * density), params.rightMargin);
    }
}
