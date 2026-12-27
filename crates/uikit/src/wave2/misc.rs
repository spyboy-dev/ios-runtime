//! Framework Wave 2, misc: application, device, screen,
//! traits, pasteboard, gestures, menus, scenes, appearance
//! proxies, motion effects, feedback, visual effects,
//! constraints and anchors, compositional layout objects,
//! animations, graphics contexts, bezier paths, printing.

use super::containers;
#[allow(unused_imports)]
use super::controls;
use super::text;
use super::*;
use crate::*;
use coregraphics::CGImage;

pub const APP_HANDLE: u64 = 0x5ca1_0001;
pub const DEVICE_HANDLE: u64 = 0x5ca1_0002;
pub const GENERAL_PASTEBOARD_HANDLE: u64 = 0x5ca1_0003;
pub const ACCELEROMETER_HANDLE: u64 = 0x5ca1_0004;

fn dv_int(v: i64) -> DispatchValue {
    DispatchValue::Int(v as u64)
}

fn ref_arg(args: &[DispatchArg], i: usize) -> ObjRef {
    match args.get(i) {
        Some(DispatchArg::Guest(g)) => ObjRef::guest(*g),
        Some(DispatchArg::Object(o)) => ObjRef::handle(*o),
        _ => ObjRef::default(),
    }
}

fn ref_value(r: ObjRef) -> DispatchValue {
    if r.guest {
        DispatchValue::Guest(r.id)
    } else {
        DispatchValue::Object(r.id)
    }
}

fn text_arg(args: &[DispatchArg], i: usize) -> String {
    match args.get(i) {
        Some(DispatchArg::Text(t)) => t.clone(),
        _ => String::new(),
    }
}

fn int_arg(args: &[DispatchArg], i: usize) -> i64 {
    match args.get(i) {
        Some(DispatchArg::Int(v)) => *v,
        Some(DispatchArg::Number(v)) => *v as i64,
        Some(DispatchArg::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}

fn float_arg(args: &[DispatchArg], i: usize) -> f64 {
    match args.get(i) {
        Some(DispatchArg::Number(v)) => *v,
        Some(DispatchArg::Int(v)) => *v as f64,
        Some(DispatchArg::Date(v)) => *v,
        _ => 0.0,
    }
}

fn bool_arg(args: &[DispatchArg], i: usize) -> bool {
    match args.get(i) {
        Some(DispatchArg::Bool(b)) => *b,
        Some(DispatchArg::Int(v)) => *v != 0,
        _ => false,
    }
}

fn object_arg(args: &[DispatchArg], i: usize) -> u64 {
    match args.get(i) {
        Some(DispatchArg::Object(o)) => *o,
        Some(DispatchArg::Guest(g)) => *g,
        _ => 0,
    }
}

fn objects_arg(args: &[DispatchArg], i: usize) -> Vec<u64> {
    match args.get(i) {
        Some(DispatchArg::Objects(o)) => o.clone(),
        _ => Vec::new(),
    }
}

fn texts_arg(args: &[DispatchArg], i: usize) -> Vec<String> {
    match args.get(i) {
        Some(DispatchArg::Texts(t)) => t.clone(),
        _ => Vec::new(),
    }
}

fn point_arg(args: &[DispatchArg], i: usize) -> CGPoint {
    match args.get(i) {
        Some(DispatchArg::Point(p)) => *p,
        _ => CGPoint::new(0.0, 0.0),
    }
}

fn rect_arg(args: &[DispatchArg], i: usize) -> CGRect {
    match args.get(i) {
        Some(DispatchArg::Rect(r)) => *r,
        _ => CGRect::new(0.0, 0.0, 0.0, 0.0),
    }
}


// ---------------------------------------------------------------
// UIApplication
// ---------------------------------------------------------------

fn app_dispatch(rt: &mut UIKitRuntime, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "delegate" => ref_value(rt.wave2.app.delegate),
        "setDelegate:" => {
            rt.wave2.app.delegate = ref_arg(args, 0);
            DispatchValue::Void
        }
        "applicationState" => dv_int(rt.wave2.app.state),
        "applicationIconBadgeNumber" => dv_int(rt.wave2.app.badge),
        "setApplicationIconBadgeNumber:" => {
            rt.wave2.app.badge = int_arg(args, 0);
            DispatchValue::Void
        }
        "keyWindow" => DispatchValue::Object(rt.wave2.key_window),
        "windows" => DispatchValue::Objects(
            rt.windows.keys().map(|w| w.0 as u64).collect(),
        ),
        "statusBarStyle" => dv_int(rt.wave2.app.status_bar_style),
        "setStatusBarStyle:" | "setStatusBarStyle:animated:" => {
            rt.wave2.app.status_bar_style = int_arg(args, 0);
            DispatchValue::Void
        }
        "isStatusBarHidden" => dv_int(i64::from(rt.wave2.app.status_bar_hidden)),
        "setStatusBarHidden:" | "setStatusBarHidden:withAnimation:" => {
            rt.wave2.app.status_bar_hidden = bool_arg(args, 0);
            DispatchValue::Void
        }
        "statusBarOrientation" => dv_int(rt.wave2.app.status_bar_orientation),
        "statusBarFrame" => {
            let bounds = main_screen_bounds();
            DispatchValue::Rect(CGRect::new(0.0, 0.0, bounds.size.width, 47.0))
        }
        "isNetworkActivityIndicatorVisible" => dv_int(i64::from(rt.wave2.app.network_indicator)),
        "setNetworkActivityIndicatorVisible:" => {
            rt.wave2.app.network_indicator = bool_arg(args, 0);
            DispatchValue::Void
        }
        "isIdleTimerDisabled" => dv_int(i64::from(rt.wave2.app.idle_timer.is_disabled())),
        "setIdleTimerDisabled:" => {
            rt.wave2.app.idle_timer.set_disabled(bool_arg(args, 0));
            DispatchValue::Void
        }
        "openURL:" => {
            let url = text_arg(args, 0);
            let opened = can_open_url(rt, &url);
            if opened {
                rt.wave2.app.opened_urls.push(url);
            }
            dv_int(i64::from(opened))
        }
        "openURL:options:completionHandler:" => {
            let url = text_arg(args, 0);
            let opened = can_open_url(rt, &url);
            if opened {
                rt.wave2.app.opened_urls.push(url);
            }
            let completion = object_arg(args, 2);
            if completion != 0 {
                rt.wave2.pending_events.push(Wave2Event::Animate {
                    block: 0,
                    completion,
                    duration: 0.0,
                });
            }
            DispatchValue::Void
        }
        "canOpenURL:" => dv_int(i64::from(can_open_url(rt, &text_arg(args, 0)))),
        "beginIgnoringInteractionEvents" => {
            rt.wave2.app.ignoring_events = true;
            DispatchValue::Void
        }
        "endIgnoringInteractionEvents" => {
            rt.wave2.app.ignoring_events = false;
            DispatchValue::Void
        }
        "isIgnoringInteractionEvents" => dv_int(i64::from(rt.wave2.app.ignoring_events)),
        "beginBackgroundTaskWithName:expirationHandler:" | "beginBackgroundTaskWithExpirationHandler:" => {
            let handler = if selector == "beginBackgroundTaskWithName:expirationHandler:" {
                object_arg(args, 1)
            } else {
                object_arg(args, 0)
            };
            rt.wave2.app.next_task_id += 1;
            let id = rt.wave2.app.next_task_id;
            rt.wave2.app.background_tasks.insert(id, handler);
            DispatchValue::Object(id)
        }
        "endBackgroundTask:" => {
            rt.wave2.app.background_tasks.remove(&object_arg(args, 0));
            DispatchValue::Void
        }
        "backgroundTimeRemaining" => DispatchValue::Double(180.0),
        "registerForRemoteNotifications" => {
            rt.wave2.app.registered_remote = true;
            DispatchValue::Void
        }
        "unregisterForRemoteNotifications" => {
            rt.wave2.app.registered_remote = false;
            DispatchValue::Void
        }
        "isRegisteredForRemoteNotifications" => dv_int(i64::from(rt.wave2.app.registered_remote)),
        "setMinimumBackgroundFetchInterval:" => {
            rt.wave2.app.min_fetch_interval = float_arg(args, 0);
            DispatchValue::Void
        }
        "shortcutItems" => DispatchValue::Objects(rt.wave2.app.shortcut_items.clone()),
        "setShortcutItems:" => {
            rt.wave2.app.shortcut_items = objects_arg(args, 0);
            DispatchValue::Void
        }
        "applicationSupportsShakeToEdit" => dv_int(i64::from(rt.wave2.app.shake_to_edit)),
        "setApplicationSupportsShakeToEdit:" => {
            rt.wave2.app.shake_to_edit = bool_arg(args, 0);
            DispatchValue::Void
        }
        "backgroundRefreshStatus" => dv_int(rt.wave2.app.background_refresh_status),
        "preferredContentSizeCategory" => {
            let category = rt.wave2.app.content_size_category.clone();
            DispatchValue::Text(if category.is_empty() {
                "UICTContentSizeCategoryL".to_string()
            } else {
                category
            })
        }
        "userInterfaceLayoutDirection" => dv_int(rt.wave2.app.layout_direction),
        "supportsMultipleScenes" => dv_int(i64::from(rt.wave2.app.supports_multiple_scenes)),
        "connectedScenes" => DispatchValue::Objects(vec![default_scene(rt)]),
        "openSessions" => DispatchValue::Objects(Vec::new()),
        "requestSceneSessionActivation:userActivity:options:errorHandler:" => DispatchValue::Void,
        "requestSceneSessionDestruction:options:errorHandler:" => DispatchValue::Void,
        "sendEvent:" => DispatchValue::Void,
        "sendAction:to:from:forEvent:" => {
            let action = text_arg(args, 0);
            let target = ref_arg(args, 1);
            let sender = object_arg(args, 2);
            if target.id != 0 {
                rt.wave2.pending_events.push(Wave2Event::Action {
                    sender: ViewId(sender as u32),
                    target: target.id,
                    action,
                });
                dv_int(1)
            } else {
                dv_int(0)
            }
        }
        "targetForAction:withSender:" => {
            let action = text_arg(args, 0);
            DispatchValue::Object(rt.target_for_action(APP_HANDLE, &action))
        }
        "endBackgroundTaskWithIdentifier:" => {
            rt.wave2.app.background_tasks.remove(&(int_arg(args, 0) as u64));
            DispatchValue::Void
        }
        "currentEvent" => {
            let event = rt.alloc_aux("UIEvent");
            rt.setup_aux_state(event, "UIEvent");
            DispatchValue::Object(event)
        }
        "exclusiveTouch" => dv_int(i64::from(rt.wave2.app.exclusive_touch)),
        "setExclusiveTouch:" => {
            rt.wave2.app.exclusive_touch = bool_arg(args, 0);
            DispatchValue::Void
        }
        "currentUserNotificationSettings" => DispatchValue::Object(0),
        "scheduledLocalNotifications" => DispatchValue::Objects(Vec::new()),
        "cancelAllLocalNotifications" => DispatchValue::Void,
        "scheduleLocalNotification:" => DispatchValue::Void,
        "cancelLocalNotification:" => DispatchValue::Void,
        "presentLocalNotificationNow:" => DispatchValue::Void,
        "registerUserNotificationSettings:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

/// Whether a URL can be opened: web URLs, mail/tel/sms, the
/// app's own bundle schemes, and settings.
fn can_open_url(rt: &UIKitRuntime, url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else {
        return false;
    };
    let scheme = scheme.to_lowercase();
    if matches!(
        scheme.as_str(),
        "http" | "https" | "mailto" | "tel" | "sms" | "facetime" | "app-settings" | "maps" | "music"
    ) {
        return true;
    }
    rt.wave2
        .app
        .bundle_schemes
        .iter()
        .any(|s| s.eq_ignore_ascii_case(&scheme))
}

// ---------------------------------------------------------------
// UIDevice
// ---------------------------------------------------------------

fn device_dispatch(rt: &mut UIKitRuntime, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "name" => DispatchValue::Text("iPhone".to_string()),
        "systemName" => DispatchValue::Text("iOS".to_string()),
        "systemVersion" => DispatchValue::Text("17.0".to_string()),
        "model" => DispatchValue::Text("iPhone".to_string()),
        "localizedModel" => DispatchValue::Text("iPhone".to_string()),
        "userInterfaceIdiom" => dv_int(0),
        "identifierForVendor" => {
            let identifier = rt.wave2.app.vendor_identifier.clone();
            DispatchValue::Text(if identifier.is_empty() {
                "00000000-0000-0000-0000-000000000001".to_string()
            } else {
                identifier
            })
        }
        "isMultitaskingSupported" => dv_int(1),
        "isBatteryMonitoringEnabled" => dv_int(i64::from(rt.wave2.device.battery_monitoring)),
        "setBatteryMonitoringEnabled:" => {
            rt.wave2.device.battery_monitoring = bool_arg(args, 0);
            DispatchValue::Void
        }
        "batteryLevel" => DispatchValue::Double(0.85),
        "batteryState" => dv_int(2),
        "isProximityMonitoringEnabled" => dv_int(i64::from(rt.wave2.device.proximity_monitoring)),
        "setProximityMonitoringEnabled:" => {
            rt.wave2.device.proximity_monitoring = bool_arg(args, 0);
            DispatchValue::Void
        }
        "proximityState" => dv_int(i64::from(rt.wave2.device.proximity_state)),
        "orientation" => dv_int(rt.wave2.device.orientation),
        "isGeneratingDeviceOrientationNotifications" => {
            dv_int(i64::from(rt.wave2.device.generating_orientation))
        }
        "beginGeneratingDeviceOrientationNotifications" => {
            rt.wave2.device.generating_orientation = true;
            DispatchValue::Void
        }
        "endGeneratingDeviceOrientationNotifications" => {
            rt.wave2.device.generating_orientation = false;
            DispatchValue::Void
        }
        "playInputClick" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// UIScreen
// ---------------------------------------------------------------

fn screen_dispatch(rt: &mut UIKitRuntime, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let bounds = main_screen_bounds();
    let result = match selector {
        "bounds" => DispatchValue::Rect(bounds),
        "applicationFrame" => DispatchValue::Rect(CGRect::new(
            0.0,
            47.0,
            bounds.size.width,
            bounds.size.height - 47.0,
        )),
        "scale" => DispatchValue::Double(3.0),
        "nativeScale" => DispatchValue::Double(3.0),
        "nativeBounds" => DispatchValue::Rect(CGRect::new(
            0.0,
            0.0,
            bounds.size.width * 3.0,
            bounds.size.height * 3.0,
        )),
        "brightness" => DispatchValue::Double(rt.wave2.screen.brightness),
        "setBrightness:" => {
            rt.wave2.screen.brightness = float_arg(args, 0).clamp(0.0, 1.0);
            DispatchValue::Void
        }
        "isCaptured" => dv_int(i64::from(rt.wave2.screen.captured)),
        "wantsSoftwareDimming" => dv_int(i64::from(rt.wave2.screen.wants_dimming)),
        "setWantsSoftwareDimming:" => {
            rt.wave2.screen.wants_dimming = bool_arg(args, 0);
            DispatchValue::Void
        }
        "overscanCompensation" => dv_int(rt.wave2.screen.overscan),
        "setOverscanCompensation:" => {
            rt.wave2.screen.overscan = int_arg(args, 0);
            DispatchValue::Void
        }
        "maximumFramesPerSecond" => dv_int(rt.wave2.screen.maximum_frames_per_second),
        "traitCollection" => DispatchValue::Object(current_traits(rt)),
        "coordinateSpace" => DispatchValue::Object(coordinate_space_for(rt, MAIN_SCREEN_HANDLE)),
        "fixedCoordinateSpace" => DispatchValue::Object(coordinate_space_for(rt, MAIN_SCREEN_HANDLE)),
        "availableModes" => DispatchValue::Objects(Vec::new()),
        "preferredMode" => DispatchValue::Object(0),
        "currentMode" => DispatchValue::Object(0),
        "setCurrentMode:" => DispatchValue::Void,
        "mirroredScreen" => DispatchValue::Object(0),
        "focusSystem" => DispatchValue::Object(rt.alloc_aux("UIFocusSystem")),
        "snapshotViewAfterScreenUpdates:" => {
            let view = rt.alloc_view("UIView").unwrap_or(ViewId(0));
            let _ = rt.init_with_frame(view, bounds);
            DispatchValue::Object(view.0 as u64)
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// UITraitCollection
// ---------------------------------------------------------------

/// The current trait collection object, created on demand.
pub fn current_traits(rt: &mut UIKitRuntime) -> u64 {
    if rt.wave2.current_traits != 0 {
        return rt.wave2.current_traits;
    }
    let bounds = main_screen_bounds();
    let handle = rt.alloc_aux("UITraitCollection");
    rt.wave2.trait_objects.insert(
        handle,
        TraitState {
            style: 1,
            horizontal_size: if bounds.size.width >= 768.0 { 2 } else { 1 },
            vertical_size: 2,
            display_scale: 3.0,
            idiom: 0,
            layout_direction: rt.wave2.app.layout_direction,
            ..Default::default()
        },
    );
    rt.wave2.current_traits = handle;
    handle
}

fn trait_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let state = rt.wave2.trait_objects.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "userInterfaceStyle" => dv_int(state.style),
        "horizontalSizeClass" => dv_int(state.horizontal_size),
        "verticalSizeClass" => dv_int(state.vertical_size),
        "displayScale" => DispatchValue::Double(state.display_scale),
        "userInterfaceIdiom" => dv_int(state.idiom),
        "layoutDirection" => dv_int(state.layout_direction),
        "preferredContentSizeCategory" => DispatchValue::Text(state.content_size_category.clone()),
        "accessibilityContrast" => dv_int(state.accessibility_contrast),
        "legibilityWeight" => dv_int(state.legibility_weight),
        "userInterfaceLevel" => dv_int(state.interface_level),
        "forceTouchCapability" => dv_int(state.force_touch),
        "displayGamut" => dv_int(state.display_gamut),
        "imageConfiguration" => {
            let config = rt.alloc_aux("UIImageSymbolConfiguration");
            rt.setup_aux_state(config, "UIImageSymbolConfiguration");
            DispatchValue::Object(config)
        }
        "activeAppearance" => dv_int(state.active_appearance),
        "containsTraitsInCollection:" => {
            let other = object_arg(args, 0);
            let other_state = rt.wave2.trait_objects.get(&other).cloned().unwrap_or_default();
            let contains = (other_state.style == 0 || other_state.style == state.style)
                && (other_state.horizontal_size == 0 || other_state.horizontal_size == state.horizontal_size)
                && (other_state.vertical_size == 0 || other_state.vertical_size == state.vertical_size)
                && (other_state.idiom == -1 || other_state.idiom == state.idiom);
            dv_int(i64::from(contains))
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "traitCollectionByModifyingTraits:" => {
            let copy = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(copy, state.clone());
            let block = object_arg(args, 0);
            if block != 0 {
                rt.wave2.pending_events.push(Wave2Event::Animate {
                    block,
                    completion: copy,
                    duration: 0.0,
                });
            }
            DispatchValue::Object(copy)
        }
        "initWithUserInterfaceStyle:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.style = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithHorizontalSizeClass:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.horizontal_size = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithVerticalSizeClass:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.vertical_size = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithDisplayScale:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.display_scale = float_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithUserInterfaceIdiom:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.idiom = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithLayoutDirection:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.layout_direction = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithPreferredContentSizeCategory:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.content_size_category = text_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithAccessibilityContrast:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.accessibility_contrast = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithLegibilityWeight:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.legibility_weight = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithUserInterfaceLevel:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.interface_level = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithForceTouchCapability:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.force_touch = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithDisplayGamut:" => {
            if let Some(s) = rt.wave2.trait_objects.get_mut(&handle) {
                s.display_gamut = int_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithTraitsFromCollections:" => {
            let list = objects_arg(args, 0);
            let mut merged = TraitState::default();
            for item in list {
                if let Some(s) = rt.wave2.trait_objects.get(&item) {
                    if s.style != 0 {
                        merged.style = s.style;
                    }
                    if s.horizontal_size != 0 {
                        merged.horizontal_size = s.horizontal_size;
                    }
                    if s.vertical_size != 0 {
                        merged.vertical_size = s.vertical_size;
                    }
                    if s.display_scale != 0.0 {
                        merged.display_scale = s.display_scale;
                    }
                    merged.idiom = s.idiom;
                    merged.layout_direction = s.layout_direction;
                    if !s.content_size_category.is_empty() {
                        merged.content_size_category = s.content_size_category.clone();
                    }
                    merged.accessibility_contrast = s.accessibility_contrast;
                    merged.legibility_weight = s.legibility_weight;
                    merged.interface_level = s.interface_level;
                    merged.force_touch = s.force_touch;
                    merged.display_gamut = s.display_gamut;
                }
            }
            rt.wave2.trait_objects.insert(handle, merged);
            DispatchValue::Object(handle)
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// UIPasteboard
// ---------------------------------------------------------------

fn pasteboard_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    if !rt.wave2.pasteboards.contains_key(&handle) {
        rt.wave2.pasteboards.insert(
            handle,
            PasteboardState {
                name: if handle == GENERAL_PASTEBOARD_HANDLE {
                    "com.apple.UIKit.pboard.general".to_string()
                } else {
                    String::new()
                },
                ..Default::default()
            },
        );
    }
    let result = match selector {
        "name" => DispatchValue::Text(
            rt.wave2.pasteboards.get(&handle).map(|p| p.name.clone()).unwrap_or_default(),
        ),
        "isPersistent" => dv_int(i64::from(
            rt.wave2.pasteboards.get(&handle).map(|p| p.persistent).unwrap_or(false),
        )),
        "setPersistent:" => {
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.persistent = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "changeCount" => dv_int(
            rt.wave2.pasteboards.get(&handle).map(|p| p.change_count).unwrap_or(0),
        ),
        "numberOfItems" => dv_int(
            rt.wave2.pasteboards.get(&handle).map(|p| p.items.len() as i64).unwrap_or(0),
        ),
        "string" => {
            let string = rt
                .wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .and_then(|i| i.string.clone())
                .unwrap_or_default();
            if string.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(string)
            }
        }
        "setString:" => {
            let string = text_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = vec![PasteboardItem {
                    string: Some(string),
                    ..Default::default()
                }];
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "strings" => DispatchValue::Texts(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().filter_map(|i| i.string.clone()).collect())
                .unwrap_or_default(),
        ),
        "setStrings:" => {
            let strings = texts_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = strings
                    .into_iter()
                    .map(|s| PasteboardItem {
                        string: Some(s),
                        ..Default::default()
                    })
                    .collect();
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "hasStrings" => dv_int(i64::from(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().any(|i| i.string.is_some()))
                .unwrap_or(false),
        )),
        "image" => DispatchValue::Object(
            rt.wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .map(|i| i.image)
                .unwrap_or(0),
        ),
        "setImage:" => {
            let image = object_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = vec![PasteboardItem {
                    image,
                    ..Default::default()
                }];
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "images" => DispatchValue::Objects(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().map(|i| i.image).filter(|i| *i != 0).collect())
                .unwrap_or_default(),
        ),
        "setImages:" => {
            let images = objects_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = images
                    .into_iter()
                    .map(|image| PasteboardItem {
                        image,
                        ..Default::default()
                    })
                    .collect();
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "hasImages" => dv_int(i64::from(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().any(|i| i.image != 0))
                .unwrap_or(false),
        )),
        "URL" => {
            let url = rt
                .wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .map(|i| i.url.clone())
                .unwrap_or_default();
            if url.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(url)
            }
        }
        "setURL:" => {
            let url = text_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = vec![PasteboardItem {
                    url,
                    ..Default::default()
                }];
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "URLs" => DispatchValue::Texts(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().map(|i| i.url.clone()).filter(|u| !u.is_empty()).collect())
                .unwrap_or_default(),
        ),
        "setURLs:" => {
            let urls = texts_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = urls
                    .into_iter()
                    .map(|url| PasteboardItem {
                        url,
                        ..Default::default()
                    })
                    .collect();
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "hasColors" => dv_int(i64::from(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().any(|i| i.color != 0))
                .unwrap_or(false),
        )),
        "pasteboardTypesForItemSet:" => {
            let types = rt
                .wave2
                .pasteboards
                .get(&handle)
                .map(|p| {
                    let mut types = Vec::new();
                    for item in &p.items {
                        if item.string.is_some() {
                            types.push("public.utf8-plain-text".to_string());
                        }
                        if item.image != 0 {
                            types.push("public.png".to_string());
                        }
                        if !item.url.is_empty() {
                            types.push("public.url".to_string());
                        }
                        for key in item.data.keys() {
                            types.push(key.clone());
                        }
                    }
                    types.sort();
                    types.dedup();
                    types
                })
                .unwrap_or_default();
            DispatchValue::Texts(types)
        }
        "hasURLs" => dv_int(i64::from(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().any(|i| !i.url.is_empty()))
                .unwrap_or(false),
        )),
        "color" => DispatchValue::Object(
            rt.wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .map(|i| i.color)
                .unwrap_or(0),
        ),
        "setColor:" => {
            let color = object_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = vec![PasteboardItem {
                    color,
                    ..Default::default()
                }];
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "colors" => DispatchValue::Objects(
            rt.wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.iter().map(|i| i.color).filter(|c| *c != 0).collect())
                .unwrap_or_default(),
        ),
        "setColors:" => {
            let colors = objects_arg(args, 0);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = colors
                    .into_iter()
                    .map(|color| PasteboardItem {
                        color,
                        ..Default::default()
                    })
                    .collect();
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "dataForPasteboardType:" => {
            let kind = text_arg(args, 0);
            let data = rt
                .wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .and_then(|i| i.data.get(&kind).cloned())
                .unwrap_or_default();
            DispatchValue::Data(data)
        }
        "setData:forPasteboardType:" => {
            let data = match args.first() {
                Some(DispatchArg::Data(d)) => d.clone(),
                _ => Vec::new(),
            };
            let kind = text_arg(args, 1);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                if p.items.is_empty() {
                    p.items.push(PasteboardItem::default());
                }
                p.items[0].data.insert(kind, data);
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "valueForPasteboardType:" => {
            let kind = text_arg(args, 0);
            let item = rt
                .wave2
                .pasteboards
                .get(&handle)
                .and_then(|p| p.items.first())
                .cloned()
                .unwrap_or_default();
            if kind.contains("plain-text") || kind.contains("utf8") {
                match item.string {
                    Some(s) => DispatchValue::Text(s),
                    None => DispatchValue::Object(0),
                }
            } else if kind.contains("url") {
                if item.url.is_empty() {
                    DispatchValue::Object(0)
                } else {
                    DispatchValue::Text(item.url)
                }
            } else {
                DispatchValue::Data(item.data.get(&kind).cloned().unwrap_or_default())
            }
        }
        "setValue:forPasteboardType:" => {
            let kind = text_arg(args, 1);
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                if p.items.is_empty() {
                    p.items.push(PasteboardItem::default());
                }
                match args.first() {
                    Some(DispatchArg::Text(t)) => {
                        if kind.contains("url") {
                            p.items[0].url = t.clone();
                        } else {
                            p.items[0].string = Some(t.clone());
                        }
                    }
                    Some(DispatchArg::Data(d)) => {
                        p.items[0].data.insert(kind, d.clone());
                    }
                    Some(DispatchArg::Object(o)) => {
                        p.items[0].image = *o;
                    }
                    _ => {}
                }
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "pasteboardTypes" => {
            let mut types = Vec::new();
            if let Some(p) = rt.wave2.pasteboards.get(&handle) {
                for item in &p.items {
                    if item.string.is_some() {
                        types.push("public.utf8-plain-text".to_string());
                    }
                    if item.image != 0 {
                        types.push("public.png".to_string());
                    }
                    if !item.url.is_empty() {
                        types.push("public.url".to_string());
                    }
                    for key in item.data.keys() {
                        types.push(key.clone());
                    }
                }
            }
            types.sort();
            types.dedup();
            DispatchValue::Texts(types)
        }
        "containsPasteboardTypes:" => {
            let wanted = texts_arg(args, 0);
            let have = rt
                .wave2
                .pasteboards
                .get(&handle)
                .map(|p| {
                    p.items.iter().any(|i| {
                        i.string.is_some() || i.image != 0 || !i.url.is_empty() || !i.data.is_empty()
                    })
                })
                .unwrap_or(false);
            dv_int(i64::from(have && !wanted.is_empty()))
        }
        "items" => {
            let count = rt
                .wave2
                .pasteboards
                .get(&handle)
                .map(|p| p.items.len())
                .unwrap_or(0);
            DispatchValue::Objects((0..count).map(|i| i as u64).collect())
        }
        "setItems:" => {
            let count = objects_arg(args, 0).len();
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                p.items = (0..count).map(|_| PasteboardItem::default()).collect();
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        "addItems:" => {
            let count = objects_arg(args, 0).len();
            if let Some(p) = rt.wave2.pasteboards.get_mut(&handle) {
                for _ in 0..count {
                    p.items.push(PasteboardItem::default());
                }
                p.change_count += 1;
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}


// ---------------------------------------------------------------
// Gestures
// ---------------------------------------------------------------

fn gesture_key(handle: u64) -> GestureId {
    GestureId(handle as u32)
}

/// Attach a gesture recognizer to a view.
pub fn attach_gesture(rt: &mut UIKitRuntime, view: ViewId, gesture: u64) -> Result<(), UIKitError> {
    let key = gesture_key(gesture);
    rt.wave2.gesture_ext.entry(key).or_insert_with(GestureExt::default);
    if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
        ext.view_handle = view.0 as u64;
    }
    if let Some(state) = rt.gestures.get_mut(&key) {
        state.view = view;
    }
    let ext = rt.view_ext_mut(view);
    if !ext.gestures.contains(&gesture) {
        ext.gestures.push(gesture);
    }
    Ok(())
}

/// Detach a gesture recognizer from a view.
pub fn detach_gesture(rt: &mut UIKitRuntime, view: ViewId, gesture: u64) {
    rt.view_ext_mut(view).gestures.retain(|g| *g != gesture);
    if let Some(ext) = rt.wave2.gesture_ext.get_mut(&gesture_key(gesture)) {
        if ext.view_handle == view.0 as u64 {
            ext.view_handle = 0;
        }
        ext.state = 0;
        ext.active_touch_handles.clear();
        ext.touch_count = 0;
    }
}

fn gesture_class(rt: &UIKitRuntime, handle: u64) -> String {
    rt.wave2
        .aux_class
        .get(&handle)
        .cloned()
        .unwrap_or_else(|| "UIGestureRecognizer".to_string())
}

fn fire_gesture(rt: &mut UIKitRuntime, handle: u64) {
    let key = gesture_key(handle);
    // Snapshot the firing state first: discrete recognizers
    // reset to possible right after firing, and the bridge
    // syncs guest state from this snapshot at drain time.
    if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
        // Continuous recognizers track internally as
        // changed (2); the first fire of a sequence is
        // delivered as began (1), as in UIKit.
        ext.fired_state = if ext.state == 2 && !ext.begun_fired {
            1
        } else {
            ext.state
        };
        if ext.state == 1 || ext.state == 2 {
            ext.begun_fired = true;
        }
        ext.fired_translation = ext.translation;
        ext.fired_velocity = ext.velocity;
        ext.fired_scale = ext.scale;
        ext.fired_rotation = ext.rotation;
        ext.fired_scale_velocity = ext.scale_velocity;
        ext.fired_rotation_velocity = ext.rotation_velocity;
        ext.fired_location = ext.location;
        ext.fired_touch_count = ext.active_touch_handles.len();
    }
    rt.wave2.pending_events.push(Wave2Event::GestureFired { gesture: key });
    let targets = rt
        .wave2
        .gesture_ext
        .get(&key)
        .map(|e| e.targets.clone())
        .unwrap_or_default();
    for (target, action) in targets {
        if target.id != 0 && !action.is_empty() {
            rt.wave2.pending_events.push(Wave2Event::Action {
                sender: ViewId(handle as u32),
                target: target.id,
                action,
            });
        }
    }
}

/// Touch began on a view: arm its gesture recognizers.
pub fn gesture_touch_began(rt: &mut UIKitRuntime, view: ViewId, point: CGPoint, ms: u64, touch_handle: u64) {
    let gestures = rt.view_ext(view).gestures.clone();
    let view_frame = rt.view(view).map(|v| v.frame).unwrap_or_default();
    for handle in gestures {
        let key = gesture_key(handle);
        let class = gesture_class(rt, handle);
        let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) else {
            continue;
        };
        if !ext.enabled {
            continue;
        }
        if touch_handle != 0 && !ext.active_touch_handles.contains(&touch_handle) {
            ext.active_touch_handles.push(touch_handle);
        }
        ext.touch_count = ext.active_touch_handles.len();
        ext.location = (point.x, point.y);
        ext.last_location = (point.x, point.y);
        ext.start_location = (point.x, point.y);
        ext.start_ms = ms;
        ext.last_ms = ms;
        ext.translation = (0.0, 0.0);
        ext.velocity = (0.0, 0.0);
        ext.begun_fired = false;
        if class == "UIPanGestureRecognizer" {
            ext.state = 1;
        }
        if class == "UIScreenEdgePanGestureRecognizer" {
            // Arm only when the touch starts within 20 pt of
            // a configured edge (edges: 1 top, 2 left,
            // 4 bottom, 8 right).
            let near = (ext.edges & 2 != 0 && point.x <= 20.0)
                || (ext.edges & 8 != 0 && point.x >= view_frame.width() - 20.0)
                || (ext.edges & 1 != 0 && point.y <= 20.0)
                || (ext.edges & 4 != 0 && point.y >= view_frame.height() - 20.0);
            if near {
                ext.state = 1;
            }
        }
        if class == "UILongPressGestureRecognizer" {
            ext.state = 1;
        }
    }
}

/// Remove one touch from every recognizer on a view after
/// Ended/Cancelled delivery and handler drain complete.
pub fn gesture_touch_cleanup(rt: &mut UIKitRuntime, view: ViewId, touch_handle: u64) {
    let gestures = rt.view_ext(view).gestures.clone();
    for handle in gestures {
        if let Some(ext) = rt.wave2.gesture_ext.get_mut(&gesture_key(handle)) {
            ext.active_touch_handles.retain(|h| *h != touch_handle);
            ext.touch_count = ext.active_touch_handles.len();
        }
    }
}

/// Touch moved: pan/swipe tracking, long-press cancel.
pub fn gesture_touch_moved(rt: &mut UIKitRuntime, view: ViewId, point: CGPoint, ms: u64) {
    let gestures = rt.view_ext(view).gestures.clone();
    for handle in gestures {
        let key = gesture_key(handle);
        let class = gesture_class(rt, handle);
        let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) else {
            continue;
        };
        if !ext.enabled || ext.touch_count == 0 {
            continue;
        }
        let dt = (ms.saturating_sub(ext.last_ms)) as f32 / 1000.0;
        if dt > 0.0 {
            ext.velocity = (
                (point.x - ext.last_location.0) / dt,
                (point.y - ext.last_location.1) / dt,
            );
        }
        ext.last_location = (point.x, point.y);
        ext.location = (point.x, point.y);
        ext.last_ms = ms;
        let dx = point.x - ext.start_location.0;
        let dy = point.y - ext.start_location.1;
        match class.as_str() {
            "UIPanGestureRecognizer" | "UIScreenEdgePanGestureRecognizer" => {
                ext.translation = (dx, dy);
                if ext.state == 1 && (dx.abs() > 4.0 || dy.abs() > 4.0) {
                    ext.state = 2;
                }
                if ext.state == 2 {
                    fire_gesture(rt, handle);
                }
            }
            "UILongPressGestureRecognizer" => {
                if ext.state == 1 && (dx * dx + dy * dy).sqrt() > ext.allowable_movement {
                    ext.state = 5;
                }
            }
            "UISwipeGestureRecognizer" => {
                ext.translation = (dx, dy);
            }
            _ => {}
        }
    }
}

/// Touch ended: taps, swipes, long presses resolve.
/// State cases are UIGestureRecognizerState raw values:
/// possible 0, began 1, changed 2, ended 3, cancelled 4,
/// failed 5. A cancelled touch cancels a begun recognizer;
/// a recognizer that never recognized fails.
pub fn gesture_touch_ended(rt: &mut UIKitRuntime, view: ViewId, point: CGPoint, ms: u64, cancelled: bool, _touch_handle: u64) {
    let gestures = rt.view_ext(view).gestures.clone();
    for handle in gestures {
        let key = gesture_key(handle);
        let class = gesture_class(rt, handle);
        let taps_required = rt.gestures.get(&key).map(|g| g.taps_required).unwrap_or(1);
        let should_fire = {
            let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) else {
                continue;
            };
            if !ext.enabled {
                continue;
            }
            // Preserve the active touch through Ended
            // delivery and fired-handler drain; the bridge
            // removes it in gesture_touch_cleanup after.
            ext.touch_count = ext.active_touch_handles.len();
            ext.location = (point.x, point.y);
            let dx = point.x - ext.start_location.0;
            let dy = point.y - ext.start_location.1;
            let distance = (dx * dx + dy * dy).sqrt();
            let duration = ms.saturating_sub(ext.start_ms);
            let mut fire = false;
            match class.as_str() {
                "UITapGestureRecognizer" => {
                    ext.last_tap_ms = ms;
                    if !cancelled && distance < 20.0 && duration < 500 {
                        ext.tap_count += 1;
                        if ext.tap_count >= taps_required {
                            ext.state = 3;
                            ext.tap_count = 0;
                            fire = true;
                        }
                    }
                }
                "UILongPressGestureRecognizer" => {
                    if ext.state == 2 {
                        ext.state = if cancelled { 4 } else { 3 };
                        fire = true;
                    } else if ext.state == 1 {
                        ext.state = 5;
                    }
                }
                "UIPanGestureRecognizer" | "UIScreenEdgePanGestureRecognizer" => {
                    if ext.state == 2 {
                        ext.state = if cancelled { 4 } else { 3 };
                        fire = true;
                    } else {
                        ext.state = 0;
                    }
                }
                "UISwipeGestureRecognizer" => {
                    if !cancelled && distance > 40.0 {
                        let direction = ext.direction;
                        let matched = if direction & 1 != 0 && dx > 40.0 && dx.abs() > dy.abs() {
                            true
                        } else if direction & 2 != 0 && dx < -40.0 && dx.abs() > dy.abs() {
                            true
                        } else if direction & 4 != 0 && dy < -40.0 && dy.abs() > dx.abs() {
                            true
                        } else {
                            direction & 8 != 0 && dy > 40.0 && dy.abs() > dx.abs()
                        };
                        if matched {
                            ext.state = 3;
                            fire = true;
                        }
                    }
                }
                "UIPinchGestureRecognizer" | "UIRotationGestureRecognizer" => {
                    if ext.state == 2 {
                        ext.state = if cancelled { 4 } else { 3 };
                        fire = true;
                    }
                }
                _ => {}
            }
            fire
        };
        // Failure requirements: a recognizer that must wait
        // for another to fail defers its fire until the
        // double-tap window closes (gesture_tick releases
        // it), and fails outright if the blocker recognizes.
        let mut fire_now = should_fire;
        if should_fire {
            let blockers: Vec<u64> = rt
                .wave2
                .gesture_ext
                .get(&key)
                .map(|ext| {
                    ext.fail_requirements
                        .iter()
                        .copied()
                        .filter(|other| {
                            rt.wave2
                                .gesture_ext
                                .get(&gesture_key(*other))
                                .map(|o| o.view_handle == ext.view_handle && o.enabled)
                                .unwrap_or(false)
                        })
                        .collect()
                })
                .unwrap_or_default();
            if !blockers.is_empty() {
                fire_now = false;
                rt.wave2.pending_tap_failures.push((key, ms));
            }
        }
        if fire_now {
            fire_gesture(rt, handle);
            // This recognition fails every pending tap that
            // was waiting on it.
            let mut kept = Vec::new();
            for (pending, at) in rt.wave2.pending_tap_failures.drain(..) {
                let waits = rt
                    .wave2
                    .gesture_ext
                    .get(&pending)
                    .map(|ext| {
                        ext.fail_requirements
                            .iter()
                            .any(|h| gesture_key(*h) == key)
                    })
                    .unwrap_or(false);
                if waits {
                    if let Some(ext) = rt.wave2.gesture_ext.get_mut(&pending) {
                        ext.state = 5;
                    }
                } else {
                    kept.push((pending, at));
                }
            }
            rt.wave2.pending_tap_failures = kept;
        }
        // A deferred tap keeps state 3 until gesture_tick
        // releases or fails it.
        let deferred = rt
            .wave2
            .pending_tap_failures
            .iter()
            .any(|(pending, _)| *pending == key);
        if !deferred {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                if ext.state == 3 || ext.state == 4 || ext.state == 5 {
                    ext.state = 0;
                    ext.begun_fired = false;
                }
            }
        }
    }
}

/// Long-press timer check (bridge calls on its clock ticks).
pub fn gesture_tick(rt: &mut UIKitRuntime, ms: u64) {
    // Deferred taps fire once the 350 ms double-tap window
    // closes without their blocker recognizing; stale
    // multi-tap counts expire on the same window.
    let mut kept = Vec::new();
    let pending_taps = std::mem::take(&mut rt.wave2.pending_tap_failures);
    for (pending, at) in pending_taps {
        if ms.saturating_sub(at) >= 350 {
            let waiting = rt
                .wave2
                .gesture_ext
                .get(&pending)
                .map(|ext| ext.state == 3)
                .unwrap_or(false);
            if waiting {
                fire_gesture(rt, pending.0 as u64);
                if let Some(ext) = rt.wave2.gesture_ext.get_mut(&pending) {
                    ext.state = 0;
                }
            }
        } else {
            kept.push((pending, at));
        }
    }
    rt.wave2.pending_tap_failures = kept;
    let stale: Vec<GestureId> = rt
        .wave2
        .gesture_ext
        .iter()
        .filter(|(_, e)| e.tap_count > 0 && ms.saturating_sub(e.last_tap_ms) >= 350)
        .map(|(id, _)| *id)
        .collect();
    for id in stale {
        if let Some(ext) = rt.wave2.gesture_ext.get_mut(&id) {
            ext.tap_count = 0;
        }
    }
    let handles: Vec<u64> = rt
        .wave2
        .gesture_ext
        .iter()
        .filter(|(_, e)| e.state == 1 && e.view_handle != 0)
        .map(|(id, _)| id.0 as u64)
        .collect();
    for handle in handles {
        let key = gesture_key(handle);
        let class = gesture_class(rt, handle);
        if class != "UILongPressGestureRecognizer" {
            continue;
        }
        let fire = rt
            .wave2
            .gesture_ext
            .get(&key)
            .map(|e| {
                e.state == 1 && ms.saturating_sub(e.start_ms) >= (e.minimum_press_duration * 1000.0) as u64
            })
            .unwrap_or(false);
        if fire {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.state = 2;
            }
            fire_gesture(rt, handle);
        }
    }
}

/// Two-touch pinch/rotation update.
pub fn gesture_two_touch(rt: &mut UIKitRuntime, view: ViewId, scale: f64, rotation: f64) {
    let gestures = rt.view_ext(view).gestures.clone();
    for handle in gestures {
        let key = gesture_key(handle);
        let class = gesture_class(rt, handle);
        let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) else {
            continue;
        };
        match class.as_str() {
            "UIPinchGestureRecognizer" => {
                ext.scale_velocity = scale - ext.scale;
                ext.scale = scale;
                ext.state = 2;
                fire_gesture(rt, handle);
            }
            "UIRotationGestureRecognizer" => {
                ext.rotation_velocity = rotation - ext.rotation;
                ext.rotation = rotation;
                ext.state = 2;
                fire_gesture(rt, handle);
            }
            _ => {}
        }
    }
}

fn gesture_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let key = gesture_key(handle);
    rt.wave2.gesture_ext.entry(key).or_insert_with(GestureExt::default);
    let class = gesture_class(rt, handle);
    let result = match selector {
        "initWithTarget:action:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.targets = vec![(ref_arg(args, 0), text_arg(args, 1))];
            }
            DispatchValue::Object(handle)
        }
        "addTarget:action:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                let entry = (ref_arg(args, 0), text_arg(args, 1));
                if !ext.targets.contains(&entry) {
                    ext.targets.push(entry);
                }
            }
            DispatchValue::Void
        }
        "removeTarget:action:" => {
            let target = ref_arg(args, 0);
            let action = text_arg(args, 1);
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.targets.retain(|(t, a)| {
                    !(t.id == target.id && (action.is_empty() || *a == action))
                });
            }
            DispatchValue::Void
        }
        "state" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.state).unwrap_or(0),
        ),
        // Guest recognizer subclasses drive their own state
        // machine through super.setState:; dropping the write
        // left state at possible forever, so SwiftUI's event
        // bridge mapped every touch to a failed phase.
        "setState:" => {
            let new_state = int_arg(args, 0);
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.state = new_state;
            }
            // UIKit fires target actions when a subclass drives
            // the recognizer into began/changed/ended; without
            // this the SwiftUI event bridge never sees the
            // ended phase and the tap action never enqueues.
            if matches!(new_state, 1 | 2 | 3) {
                fire_gesture(rt, handle);
            }
            DispatchValue::Void
        }
        "view" => DispatchValue::Object(
            rt.wave2.gesture_ext.get(&key).map(|e| e.view_handle).unwrap_or(0),
        ),
        "delegate" => ref_value(
            rt.wave2.gesture_ext.get(&key).map(|e| e.delegate).unwrap_or_default(),
        ),
        "setDelegate:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.delegate = ref_arg(args, 0);
            }
            DispatchValue::Void
        }
        "isEnabled" => dv_int(i64::from(
            rt.wave2.gesture_ext.get(&key).map(|e| e.enabled).unwrap_or(true),
        )),
        "setEnabled:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.enabled = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "cancelsTouchesInView" => dv_int(i64::from(
            rt.wave2.gesture_ext.get(&key).map(|e| e.cancels_touches).unwrap_or(true),
        )),
        "setCancelsTouchesInView:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.cancels_touches = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "delaysTouchesBegan" => dv_int(i64::from(
            rt.wave2.gesture_ext.get(&key).map(|e| e.delays_began).unwrap_or(false),
        )),
        "setDelaysTouchesBegan:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.delays_began = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "delaysTouchesEnded" => dv_int(i64::from(
            rt.wave2.gesture_ext.get(&key).map(|e| e.delays_ended).unwrap_or(true),
        )),
        "setDelaysTouchesEnded:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.delays_ended = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "requiresExclusiveTouchType" => dv_int(i64::from(
            rt.wave2.gesture_ext.get(&key).map(|e| e.requires_exclusive).unwrap_or(false),
        )),
        "setRequiresExclusiveTouchType:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.requires_exclusive = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "name" => {
            let name = rt.wave2.gesture_ext.get(&key).map(|e| e.name.clone()).unwrap_or_default();
            if name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(name)
            }
        }
        "setName:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.name = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "locationInView:" => {
            let view = object_arg(args, 0);
            let (x, y) = rt
                .wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.location)
                .unwrap_or((0.0, 0.0));
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), CGPoint::new(x, y)))
            } else {
                DispatchValue::Point(CGPoint::new(x, y))
            }
        }
        "locationOfTouch:inView:" => {
            let view = object_arg(args, 1);
            let (x, y) = rt
                .wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.location)
                .unwrap_or((0.0, 0.0));
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), CGPoint::new(x, y)))
            } else {
                DispatchValue::Point(CGPoint::new(x, y))
            }
        }
        "numberOfTouches" => dv_int(
            rt.wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.active_touch_handles.len() as i64)
                .unwrap_or(0),
        ),
        "touchAtIndex:" => DispatchValue::Object(
            rt.wave2
                .gesture_ext
                .get(&key)
                .and_then(|e| e.active_touch_handles.get(int_arg(args, 0).max(0) as usize))
                .copied()
                .unwrap_or(0),
        ),
        "requireGestureRecognizerToFail:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.fail_requirements.push(object_arg(args, 0));
            }
            DispatchValue::Void
        }
        "canPreventGestureRecognizer:" => dv_int(1),
        "canBePreventedByGestureRecognizer:" => dv_int(1),
        "shouldRequireFailureOfGestureRecognizer:" => dv_int(0),
        "shouldBeRequiredToFailByGestureRecognizer:" => dv_int(0),
        "allowedTouchTypes" => DispatchValue::Objects(
            rt.wave2
                .gesture_ext
                .get(&gesture_key(handle))
                .map(|e| e.allowed_touch_types.iter().map(|t| *t as u64).collect())
                .unwrap_or_else(|| vec![0]),
        ),
        "setAllowedTouchTypes:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&gesture_key(handle)) {
                ext.allowed_touch_types = objects_arg(args, 0).iter().map(|t| *t as i64).collect();
            }
            DispatchValue::Void
        }
        "allowedPressTypes" => DispatchValue::Objects(
            rt.wave2
                .gesture_ext
                .get(&gesture_key(handle))
                .map(|e| e.allowed_press_types.iter().map(|t| *t as u64).collect())
                .unwrap_or_default(),
        ),
        "setAllowedPressTypes:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&gesture_key(handle)) {
                ext.allowed_press_types = objects_arg(args, 0).iter().map(|t| *t as i64).collect();
            }
            DispatchValue::Void
        }
        "reset" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.state = 0;
                ext.active_touch_handles.clear();
                ext.touch_count = 0;
                ext.tap_count = 0;
            }
            DispatchValue::Void
        }
        "numberOfTapsRequired" => dv_int(
            rt.gestures.get(&key).map(|g| g.taps_required as i64).unwrap_or(1),
        ),
        "setNumberOfTapsRequired:" => {
            if let Some(state) = rt.gestures.get_mut(&key) {
                state.taps_required = int_arg(args, 0).max(1) as u32;
            }
            DispatchValue::Void
        }
        "numberOfTouchesRequired" => dv_int(
            rt.wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.number_of_touches_required)
                .unwrap_or(1),
        ),
        "setNumberOfTouchesRequired:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.number_of_touches_required = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "buttonMask" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.button_mask as i64).unwrap_or(0),
        ),
        "setButtonMask:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.button_mask = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "translationInView:" => {
            let (x, y) = rt
                .wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.translation)
                .unwrap_or((0.0, 0.0));
            DispatchValue::Point(CGPoint::new(x, y))
        }
        "setTranslation:inView:" => {
            let point = point_arg(args, 0);
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.translation = (point.x, point.y);
                ext.start_location = (ext.location.0 - point.x, ext.location.1 - point.y);
            }
            DispatchValue::Void
        }
        "velocityInView:" => {
            let (x, y) = rt
                .wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.velocity)
                .unwrap_or((0.0, 0.0));
            DispatchValue::Point(CGPoint::new(x, y))
        }
        "minimumNumberOfTouches" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.minimum_touches).unwrap_or(1),
        ),
        "setMinimumNumberOfTouches:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.minimum_touches = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "maximumNumberOfTouches" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.maximum_touches).unwrap_or(0),
        ),
        "setMaximumNumberOfTouches:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.maximum_touches = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "direction" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.direction as i64).unwrap_or(1),
        ),
        "setDirection:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.direction = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "minimumPressDuration" => DispatchValue::Double(
            rt.wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.minimum_press_duration)
                .unwrap_or(0.5),
        ),
        "setMinimumPressDuration:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.minimum_press_duration = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "allowableMovement" => DispatchValue::Double(
            rt.wave2
                .gesture_ext
                .get(&key)
                .map(|e| e.allowable_movement)
                .unwrap_or(10.0) as f64,
        ),
        "setAllowableMovement:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.allowable_movement = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "scale" => DispatchValue::Double(
            rt.wave2.gesture_ext.get(&key).map(|e| e.scale).unwrap_or(1.0),
        ),
        "setScale:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.scale = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "rotation" => DispatchValue::Double(
            rt.wave2.gesture_ext.get(&key).map(|e| e.rotation).unwrap_or(0.0),
        ),
        "setRotation:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.rotation = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "velocity" => {
            let value = if class == "UIRotationGestureRecognizer" {
                rt.wave2.gesture_ext.get(&key).map(|e| e.velocity.0 as f64).unwrap_or(0.0)
            } else {
                rt.wave2.gesture_ext.get(&key).map(|e| e.velocity.0 as f64).unwrap_or(0.0)
            };
            DispatchValue::Double(value)
        }
        "edges" => dv_int(
            rt.wave2.gesture_ext.get(&key).map(|e| e.edges as i64).unwrap_or(0),
        ),
        "setEdges:" => {
            if let Some(ext) = rt.wave2.gesture_ext.get_mut(&key) {
                ext.edges = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Menus, actions, commands
// ---------------------------------------------------------------

fn menu_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithTitle:image:identifier:options:children:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.kind = 1;
                menu.title = text_arg(args, 0);
                menu.image = object_arg(args, 1);
                menu.identifier = text_arg(args, 2);
                menu.options = int_arg(args, 3) as u64;
                menu.children = objects_arg(args, 4);
            }
            DispatchValue::Object(handle)
        }
        "initWithTitle:image:identifier:handler:" => {
            if let Some(action) = rt.wave2.menu_elements.get_mut(&handle) {
                action.kind = 0;
                action.title = text_arg(args, 0);
                action.image = object_arg(args, 1);
                action.identifier = text_arg(args, 2);
                action.handler_block = object_arg(args, 3);
            }
            DispatchValue::Object(handle)
        }
        "initWithTitle:subtitle:image:identifier:attributes:state:handler:" => {
            if let Some(action) = rt.wave2.menu_elements.get_mut(&handle) {
                action.kind = 0;
                action.title = text_arg(args, 0);
                action.subtitle = text_arg(args, 1);
                action.image = object_arg(args, 2);
                action.identifier = text_arg(args, 3);
                action.attributes = int_arg(args, 4) as u64;
                action.state = int_arg(args, 5);
                action.handler_block = object_arg(args, 6);
            }
            DispatchValue::Object(handle)
        }
        "initWithTitle:image:action:propertyList:" => {
            if let Some(command) = rt.wave2.menu_elements.get_mut(&handle) {
                command.kind = 3;
                command.title = text_arg(args, 0);
                command.image = object_arg(args, 1);
                command.action = text_arg(args, 2);
            }
            DispatchValue::Object(handle)
        }
        "initWithInput:modifierFlags:action:" => {
            if let Some(command) = rt.wave2.menu_elements.get_mut(&handle) {
                command.kind = 4;
                command.input = text_arg(args, 0);
                command.modifier_flags = int_arg(args, 1) as u64;
                command.action = text_arg(args, 2);
            }
            DispatchValue::Object(handle)
        }
        "initWithTitle:input:modifierFlags:action:" => {
            if let Some(command) = rt.wave2.menu_elements.get_mut(&handle) {
                command.kind = 4;
                command.title = text_arg(args, 0);
                command.input = text_arg(args, 1);
                command.modifier_flags = int_arg(args, 2) as u64;
                command.action = text_arg(args, 3);
            }
            DispatchValue::Object(handle)
        }
        "initWithElementProvider:" => {
            if let Some(deferred) = rt.wave2.menu_elements.get_mut(&handle) {
                deferred.kind = 2;
                deferred.provider_block = object_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithIdentifier:previewProvider:actionProvider:" => {
            if let Some(config) = rt.wave2.menu_elements.get_mut(&handle) {
                config.kind = 5;
                config.identifier = text_arg(args, 0);
                config.provider_block = object_arg(args, 1);
                config.handler_block = object_arg(args, 2);
            }
            DispatchValue::Object(handle)
        }
        "title" => {
            let title = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.title.clone())
                .unwrap_or_default();
            DispatchValue::Text(title)
        }
        "setTitle:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.title = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "subtitle" => {
            let subtitle = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.subtitle.clone())
                .unwrap_or_default();
            if subtitle.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(subtitle)
            }
        }
        "setSubtitle:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.subtitle = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "image" => DispatchValue::Object(
            rt.wave2.menu_elements.get(&handle).map(|m| m.image).unwrap_or(0),
        ),
        "setImage:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.image = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        "identifier" => {
            let identifier = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.identifier.clone())
                .unwrap_or_default();
            if identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(identifier)
            }
        }
        "attributes" => dv_int(
            rt.wave2.menu_elements.get(&handle).map(|m| m.attributes as i64).unwrap_or(0),
        ),
        "setAttributes:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.attributes = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "state" => dv_int(
            rt.wave2.menu_elements.get(&handle).map(|m| m.state).unwrap_or(0),
        ),
        "setState:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.state = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "children" => DispatchValue::Objects(
            rt.wave2.menu_elements.get(&handle).map(|m| m.children.clone()).unwrap_or_default(),
        ),
        "setChildren:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.children = objects_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setIdentifier:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.identifier = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "options" => dv_int(
            rt.wave2.menu_elements.get(&handle).map(|m| m.options as i64).unwrap_or(0),
        ),
        "setOptions:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.options = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "initWithHandler:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.kind = 0;
                menu.handler_block = object_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "setHandler:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.handler_block = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        "elementProvider" => DispatchValue::Object(
            rt.wave2.menu_elements.get(&handle).map(|m| m.provider_block).unwrap_or(0),
        ),
        "setElementProvider:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.provider_block = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAction:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.action = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setInput:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.input = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setModifierFlags:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.modifier_flags = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "previewProvider" => DispatchValue::Object(
            rt.wave2.menu_elements.get(&handle).map(|m| m.provider_block).unwrap_or(0),
        ),
        "actionProvider" => DispatchValue::Object(
            rt.wave2.menu_elements.get(&handle).map(|m| m.handler_block).unwrap_or(0),
        ),
        "action" => {
            let action = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.action.clone())
                .unwrap_or_default();
            if action.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(action)
            }
        }
        "input" => {
            let input = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.input.clone())
                .unwrap_or_default();
            if input.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(input)
            }
        }
        "modifierFlags" => dv_int(
            rt.wave2.menu_elements.get(&handle).map(|m| m.modifier_flags as i64).unwrap_or(0),
        ),
        "discoverabilityTitle" => {
            let title = rt
                .wave2
                .menu_elements
                .get(&handle)
                .map(|m| m.discoverability.clone())
                .unwrap_or_default();
            if title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(title)
            }
        }
        "setDiscoverabilityTitle:" => {
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.discoverability = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "alternates" => DispatchValue::Objects(Vec::new()),
        "wantsPriorityOverSystemBehavior" => dv_int(0),
        "setWantsPriorityOverSystemBehavior:" => DispatchValue::Void,
        "handler" => DispatchValue::Object(
            rt.wave2.menu_elements.get(&handle).map(|m| m.handler_block).unwrap_or(0),
        ),
        "performWithSender:target:" => {
            let menu = rt.wave2.menu_elements.get(&handle).cloned().unwrap_or_default();
            let sender = object_arg(args, 0);
            let target = ref_arg(args, 1);
            if menu.handler_block != 0 {
                rt.wave2.pending_events.push(Wave2Event::MenuActionChosen { action: handle });
            } else if !menu.action.is_empty() {
                let target_id = if target.id != 0 {
                    target.id
                } else {
                    rt.target_for_action(sender, &menu.action)
                };
                if target_id != 0 {
                    rt.wave2.pending_events.push(Wave2Event::Action {
                        sender: ViewId(sender as u32),
                        target: target_id,
                        action: menu.action.clone(),
                    });
                }
            }
            DispatchValue::Void
        }
        "menuByReplacingChildren:" => {
            let copy = rt.alloc_aux("UIMenu");
            let mut state = rt.wave2.menu_elements.get(&handle).cloned().unwrap_or_default();
            state.children = objects_arg(args, 0);
            rt.wave2.menu_elements.insert(copy, state);
            DispatchValue::Object(copy)
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Scenes and coordinate spaces
// ---------------------------------------------------------------

/// The default window scene, created on demand.
pub fn default_scene(rt: &mut UIKitRuntime) -> u64 {
    if rt.wave2.default_scene != 0 {
        return rt.wave2.default_scene;
    }
    let handle = rt.alloc_aux("UIWindowScene");
    let windows: Vec<u64> = rt.windows.keys().map(|w| w.0 as u64).collect();
    let session = rt.alloc_aux("UISceneSession");
    rt.wave2.scenes.insert(
        handle,
        SceneState {
            activation_state: 0,
            windows,
            session,
            ..Default::default()
        },
    );
    rt.wave2.default_scene = handle;
    handle
}

/// A coordinate space object for a view/window/screen.
pub fn coordinate_space_for(rt: &mut UIKitRuntime, object: u64) -> u64 {
    if let Some(space) = rt
        .wave2
        .coordinate_spaces
        .iter()
        .find(|(_, owner)| **owner == object)
        .map(|(space, _)| *space)
    {
        return space;
    }
    let space = rt.alloc_aux("UICoordinateSpace");
    rt.wave2.coordinate_spaces.insert(space, object);
    space
}

fn space_bounds(rt: &UIKitRuntime, space: u64) -> CGRect {
    let owner = rt.wave2.coordinate_spaces.get(&space).copied().unwrap_or(0);
    if owner == MAIN_SCREEN_HANDLE || owner == 0 {
        return main_screen_bounds();
    }
    let view = ViewId(owner as u32);
    if rt.windows.contains_key(&WindowId(owner as u32)) {
        return rt
            .windows
            .get(&WindowId(owner as u32))
            .map(|w| CGRect::new(0.0, 0.0, w.frame.size.width, w.frame.size.height))
            .unwrap_or(main_screen_bounds());
    }
    rt.views
        .get(&view)
        .map(|v| v.bounds())
        .unwrap_or(main_screen_bounds())
}

fn space_convert(rt: &UIKitRuntime, space: u64, point: CGPoint, to: bool) -> CGPoint {
    let owner = rt.wave2.coordinate_spaces.get(&space).copied().unwrap_or(0);
    if owner == MAIN_SCREEN_HANDLE || owner == 0 {
        return point;
    }
    let view = ViewId(owner as u32);
    if !rt.views.contains_key(&view) {
        return point;
    }
    if to {
        rt.point_to_window(view, point)
    } else {
        rt.point_from_window(view, point)
    }
}

fn scene_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "activationState" => dv_int(
            rt.wave2.scenes.get(&handle).map(|s| s.activation_state).unwrap_or(0),
        ),
        "session" => DispatchValue::Object(
            rt.wave2.scenes.get(&handle).map(|s| s.session).unwrap_or(0),
        ),
        "delegate" => ref_value(
            rt.wave2.scenes.get(&handle).map(|s| s.delegate).unwrap_or_default(),
        ),
        "setDelegate:" => {
            if let Some(scene) = rt.wave2.scenes.get_mut(&handle) {
                scene.delegate = ref_arg(args, 0);
            }
            DispatchValue::Void
        }
        "title" => {
            let title = rt.wave2.scenes.get(&handle).map(|s| s.title.clone()).unwrap_or_default();
            if title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(title)
            }
        }
        "setTitle:" => {
            if let Some(scene) = rt.wave2.scenes.get_mut(&handle) {
                scene.title = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "subtitle" => {
            let subtitle = rt
                .wave2
                .scenes
                .get(&handle)
                .map(|s| s.subtitle.clone())
                .unwrap_or_default();
            if subtitle.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(subtitle)
            }
        }
        "setSubtitle:" => {
            if let Some(scene) = rt.wave2.scenes.get_mut(&handle) {
                scene.subtitle = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "windows" => DispatchValue::Objects(
            rt.wave2.scenes.get(&handle).map(|s| s.windows.clone()).unwrap_or_default(),
        ),
        "keyWindow" => DispatchValue::Object(rt.wave2.key_window),
        "interfaceOrientation" => dv_int(
            rt.wave2.scenes.get(&handle).map(|s| s.interface_orientation).unwrap_or(1),
        ),
        "traitCollection" => DispatchValue::Object(current_traits(rt)),
        "screen" => DispatchValue::Object(MAIN_SCREEN_HANDLE),
        "coordinateSpace" => DispatchValue::Object(coordinate_space_for(rt, MAIN_SCREEN_HANDLE)),
        "fixedCoordinateSpace" => DispatchValue::Object(coordinate_space_for(rt, MAIN_SCREEN_HANDLE)),
        "sizeRestrictions" => DispatchValue::Object(
            rt.wave2.scenes.get(&handle).map(|s| s.size_restrictions).unwrap_or(0),
        ),
        "windowingBehaviors" => DispatchValue::Object(
            rt.wave2.scenes.get(&handle).map(|s| s.windowing_behaviors).unwrap_or(0),
        ),
        "requestGeometryUpdateWithPreferences:errorHandler:" => DispatchValue::Void,
        "scene" => {
            let found = rt
                .wave2
                .scenes
                .iter()
                .find(|(_, scene)| scene.session == handle)
                .map(|(h, _)| *h);
            match found {
                Some(scene) => DispatchValue::Object(scene),
                None => {
                    let scene = rt.alloc_aux("UIWindowScene");
                    rt.wave2.scenes.insert(
                        scene,
                        SceneState {
                            session: handle,
                            ..SceneState::default()
                        },
                    );
                    DispatchValue::Object(scene)
                }
            }
        }
        "role" => DispatchValue::Text("UIWindowSceneSessionRoleApplication".to_string()),
        "persistentIdentifier" => DispatchValue::Text(format!("scene-{handle}")),
        "configuration" => DispatchValue::Object(
            rt.wave2
                .scenes
                .values()
                .find(|s| s.session == handle)
                .map(|s| s.configuration)
                .unwrap_or(0),
        ),
        "userInfo" => DispatchValue::Object(0),
        "setUserInfo:" => DispatchValue::Void,
        "stateRestorationActivity" => DispatchValue::Object(0),
        "setStateRestorationActivity:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithName:sessionRole:" => {
            rt.wave2.scene_configurations.insert(
                handle,
                SceneConfigurationState {
                    name: text_arg(args, 0),
                    role: text_arg(args, 1),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "init" => {
            rt.wave2
                .scene_configurations
                .entry(handle)
                .or_default();
            DispatchValue::Object(handle)
        }
        "name" => {
            let name = rt
                .wave2
                .scene_configurations
                .get(&handle)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            if name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(name)
            }
        }
        "role" => {
            let role = rt
                .wave2
                .scene_configurations
                .get(&handle)
                .map(|c| c.role.clone())
                .unwrap_or_default();
            if role.is_empty() {
                DispatchValue::Text("UIWindowSceneSessionRoleApplication".to_string())
            } else {
                DispatchValue::Text(role)
            }
        }
        "delegateClass" => {
            let class = rt
                .wave2
                .scene_configurations
                .get(&handle)
                .map(|c| c.delegate_class.clone())
                .unwrap_or_default();
            if class.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Class(class)
            }
        }
        "setDelegateClass:" => {
            if let Some(config) = rt.wave2.scene_configurations.get_mut(&handle) {
                config.delegate_class = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "storyboard" => DispatchValue::Object(0),
        "setStoryboard:" => {
            if let Some(config) = rt.wave2.scene_configurations.get_mut(&handle) {
                config.storyboard = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn connection_options_dispatch(rt: &mut UIKitRuntime, _handle: u64, selector: &str, _args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "URLContexts" | "userActivities" => DispatchValue::Objects(Vec::new()),
        "shortcutItem" | "sourceApplication" | "notificationResponse" | "handoffUserActivityType" => {
            DispatchValue::Object(0)
        }
        _ => return None,
    };
    Some(Ok(result))
}

/// Create the default scene + session + connection options
/// for a scene-based launch. Returns (scene, session,
/// options) host handles.
pub fn make_scene_connection(rt: &mut UIKitRuntime) -> (u64, u64, u64) {
    let scene = default_scene(rt);
    let session = rt.wave2.scenes.get(&scene).map(|s| s.session).unwrap_or(0);
    let options = rt.alloc_aux("UISceneConnectionOptions");
    rt.wave2.connection_options.insert(options);
    (scene, session, options)
}

/// The scene delegate class name a configuration carries.
pub fn scene_configuration_delegate_class(rt: &UIKitRuntime, handle: u64) -> Option<String> {
    rt.wave2
        .scene_configurations
        .get(&handle)
        .map(|c| c.delegate_class.clone())
        .filter(|c| !c.is_empty())
}

/// The storyboard name a configuration carries, if any.
pub fn scene_configuration_storyboard(rt: &UIKitRuntime, handle: u64) -> Option<String> {
    rt.wave2
        .scene_configurations
        .get(&handle)
        .map(|c| c.storyboard.clone())
        .filter(|c| !c.is_empty())
}

/// Link a scene to its configuration and delegate.
pub fn scene_link(rt: &mut UIKitRuntime, scene: u64, configuration: u64, delegate_guest: u64) {
    if let Some(state) = rt.wave2.scenes.get_mut(&scene) {
        state.configuration = configuration;
        state.delegate = ObjRef::guest(delegate_guest);
        state.activation_state = 0;
    }
}

fn space_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "bounds" => DispatchValue::Rect(space_bounds(rt, handle)),
        "convertPoint:toCoordinateSpace:" => {
            let point = point_arg(args, 0);
            let other = object_arg(args, 1);
            let window_point = space_convert(rt, handle, point, true);
            DispatchValue::Point(space_convert(rt, other, window_point, false))
        }
        "convertPoint:fromCoordinateSpace:" => {
            let point = point_arg(args, 0);
            let other = object_arg(args, 1);
            let window_point = space_convert(rt, other, point, true);
            DispatchValue::Point(space_convert(rt, handle, window_point, false))
        }
        "convertRect:toCoordinateSpace:" => {
            let rect = rect_arg(args, 0);
            let other = object_arg(args, 1);
            let origin = space_convert(
                rt,
                other,
                space_convert(rt, handle, rect.origin, true),
                false,
            );
            DispatchValue::Rect(CGRect::new(origin.x, origin.y, rect.size.width, rect.size.height))
        }
        "convertRect:fromCoordinateSpace:" => {
            let rect = rect_arg(args, 0);
            let other = object_arg(args, 1);
            let origin = space_convert(
                rt,
                handle,
                space_convert(rt, other, rect.origin, true),
                false,
            );
            DispatchValue::Rect(CGRect::new(origin.x, origin.y, rect.size.width, rect.size.height))
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Constraints, anchors, guides
// ---------------------------------------------------------------

fn anchor_owner(rt: &UIKitRuntime, handle: u64) -> Option<AnchorState> {
    rt.wave2.anchors.get(&handle).copied()
}

fn make_anchor(rt: &mut UIKitRuntime, owner: AnchorOwner, attribute: i64) -> u64 {
    let handle = rt.alloc_aux("NSLayoutAnchor");
    rt.wave2.anchors.insert(handle, AnchorState { owner, attribute });
    handle
}

fn make_constraint(rt: &mut UIKitRuntime, first: AnchorState, relation: i64, second: Option<AnchorState>, multiplier: f64, constant: f64) -> u64 {
    let handle = rt.alloc_aux("NSLayoutConstraint");
    rt.wave2.constraints.insert(
        handle,
        ConstraintState {
            first,
            relation,
            second,
            multiplier,
            constant,
            priority: 1000.0,
            active: false,
            identifier: String::new(),
        },
    );
    handle
}

fn anchor_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let anchor = anchor_owner(rt, handle)?;
    let result = match selector {
        "constraintEqualToAnchor:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 0, Some(other), 1.0, 0.0))
        }
        "constraintEqualToAnchor:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 0, Some(other), 1.0, float_arg(args, 1)))
        }
        "constraintEqualToAnchor:multiplier:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 0, Some(other), float_arg(args, 1), 0.0))
        }
        "constraintEqualToAnchor:multiplier:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(
                rt,
                anchor,
                0,
                Some(other),
                float_arg(args, 1),
                float_arg(args, 2),
            ))
        }
        "constraintGreaterThanOrEqualToAnchor:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 1, Some(other), 1.0, 0.0))
        }
        "constraintGreaterThanOrEqualToAnchor:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 1, Some(other), 1.0, float_arg(args, 1)))
        }
        "constraintGreaterThanOrEqualToAnchor:multiplier:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 1, Some(other), float_arg(args, 1), 0.0))
        }
        "constraintGreaterThanOrEqualToAnchor:multiplier:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(
                rt,
                anchor,
                1,
                Some(other),
                float_arg(args, 1),
                float_arg(args, 2),
            ))
        }
        "constraintLessThanOrEqualToAnchor:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, -1, Some(other), 1.0, 0.0))
        }
        "constraintLessThanOrEqualToAnchor:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, -1, Some(other), 1.0, float_arg(args, 1)))
        }
        "constraintLessThanOrEqualToAnchor:multiplier:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, -1, Some(other), float_arg(args, 1), 0.0))
        }
        "constraintLessThanOrEqualToAnchor:multiplier:constant:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(
                rt,
                anchor,
                -1,
                Some(other),
                float_arg(args, 1),
                float_arg(args, 2),
            ))
        }
        "constraintEqualToConstant:" => {
            DispatchValue::Object(make_constraint(rt, anchor, 0, None, 1.0, float_arg(args, 0)))
        }
        "constraintGreaterThanOrEqualToConstant:" => {
            DispatchValue::Object(make_constraint(rt, anchor, 1, None, 1.0, float_arg(args, 0)))
        }
        "constraintLessThanOrEqualToConstant:" => {
            DispatchValue::Object(make_constraint(rt, anchor, -1, None, 1.0, float_arg(args, 0)))
        }
        "anchorWithOffsetToAnchor:" => {
            let other = anchor_owner(rt, object_arg(args, 0)).unwrap_or(anchor);
            DispatchValue::Object(make_constraint(rt, anchor, 0, Some(other), 1.0, 0.0))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn constraint_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithItem:attribute:relatedBy:toItem:attribute:multiplier:constant:" => {
            let first_item = object_arg(args, 0);
            let first_attr = int_arg(args, 1);
            let relation = int_arg(args, 2);
            let second_item = object_arg(args, 3);
            let second_attr = int_arg(args, 4);
            let multiplier = float_arg(args, 5);
            let constant = float_arg(args, 6);
            let first = AnchorState {
                owner: anchor_owner_for(rt, first_item),
                attribute: first_attr,
            };
            let second = if second_item != 0 {
                Some(AnchorState {
                    owner: anchor_owner_for(rt, second_item),
                    attribute: second_attr,
                })
            } else {
                None
            };
            rt.wave2.constraints.insert(
                handle,
                ConstraintState {
                    first,
                    relation,
                    second,
                    multiplier,
                    constant,
                    priority: 1000.0,
                    active: false,
                    identifier: String::new(),
                },
            );
            DispatchValue::Object(handle)
        }
        "firstItem" => {
            let owner = rt.wave2.constraints.get(&handle).map(|c| c.first.owner);
            DispatchValue::Object(owner.map(|o| owner_handle(o)).unwrap_or(0))
        }
        "firstAttribute" => dv_int(
            rt.wave2.constraints.get(&handle).map(|c| c.first.attribute).unwrap_or(0),
        ),
        "secondItem" => {
            let owner = rt
                .wave2
                .constraints
                .get(&handle)
                .and_then(|c| c.second.map(|s| s.owner));
            DispatchValue::Object(owner.map(|o| owner_handle(o)).unwrap_or(0))
        }
        "secondAttribute" => dv_int(
            rt.wave2
                .constraints
                .get(&handle)
                .and_then(|c| c.second.map(|s| s.attribute))
                .unwrap_or(0),
        ),
        "firstAnchor" => {
            let first = rt.wave2.constraints.get(&handle).map(|c| c.first);
            DispatchValue::Object(first.map(|a| make_anchor(rt, a.owner, a.attribute)).unwrap_or(0))
        }
        "secondAnchor" => {
            let second = rt.wave2.constraints.get(&handle).and_then(|c| c.second);
            DispatchValue::Object(second.map(|a| make_anchor(rt, a.owner, a.attribute)).unwrap_or(0))
        }
        "relation" => dv_int(
            rt.wave2.constraints.get(&handle).map(|c| c.relation).unwrap_or(0),
        ),
        "multiplier" => DispatchValue::Double(
            rt.wave2.constraints.get(&handle).map(|c| c.multiplier).unwrap_or(1.0),
        ),
        "constant" => DispatchValue::Double(
            rt.wave2.constraints.get(&handle).map(|c| c.constant).unwrap_or(0.0),
        ),
        "setConstant:" => {
            if let Some(c) = rt.wave2.constraints.get_mut(&handle) {
                c.constant = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "priority" => DispatchValue::Double(
            rt.wave2.constraints.get(&handle).map(|c| c.priority).unwrap_or(1000.0) as f64,
        ),
        "setPriority:" => {
            if let Some(c) = rt.wave2.constraints.get_mut(&handle) {
                c.priority = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "isActive" => dv_int(i64::from(
            rt.wave2.constraints.get(&handle).map(|c| c.active).unwrap_or(false),
        )),
        "setActive:" => {
            let active = bool_arg(args, 0);
            set_constraint_active(rt, handle, active);
            DispatchValue::Void
        }
        "identifier" => {
            let identifier = rt
                .wave2
                .constraints
                .get(&handle)
                .map(|c| c.identifier.clone())
                .unwrap_or_default();
            if identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(identifier)
            }
        }
        "setIdentifier:" => {
            if let Some(c) = rt.wave2.constraints.get_mut(&handle) {
                c.identifier = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "shouldBeArchived" => dv_int(0),
        "setShouldBeArchived:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn owner_handle(owner: AnchorOwner) -> u64 {
    match owner {
        AnchorOwner::View(v) => v.0 as u64,
        AnchorOwner::Guide(g) => g,
        AnchorOwner::Controller(c) => c.0 as u64,
    }
}

fn anchor_owner_for(rt: &UIKitRuntime, handle: u64) -> AnchorOwner {
    if rt.wave2.guides.contains_key(&handle) {
        AnchorOwner::Guide(handle)
    } else if rt.controllers.contains_key(&ControllerId(handle as u32)) {
        AnchorOwner::Controller(ControllerId(handle as u32))
    } else {
        AnchorOwner::View(ViewId(handle as u32))
    }
}

fn owner_view(rt: &UIKitRuntime, owner: AnchorOwner) -> Option<ViewId> {
    match owner {
        AnchorOwner::View(v) => Some(v),
        AnchorOwner::Guide(g) => rt.wave2.guides.get(&g).and_then(|s| s.owning_view),
        AnchorOwner::Controller(c) => rt.controllers.get(&c).and_then(|s| s.view),
    }
}

/// Activate/deactivate a constraint: registers it with the
/// common ancestor view so the layout solver sees it.
pub fn set_constraint_active(rt: &mut UIKitRuntime, handle: u64, active: bool) {
    let Some(constraint) = rt.wave2.constraints.get(&handle).cloned() else {
        return;
    };
    let host = match rt.common_ancestor(constraint.first.owner, constraint.second.map(|s| s.owner)) {
        Some(host) => host,
        None => match owner_view(rt, constraint.first.owner) {
            Some(a) => rt.views.get(&a).and_then(|v| v.superview).unwrap_or(a),
            None => return,
        },
    };
    rt.register_constraint(host, handle, active);
}

fn guide_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "owningView" => DispatchValue::Object(
            rt.wave2
                .guides
                .get(&handle)
                .and_then(|g| g.owning_view)
                .map(|v| v.0 as u64)
                .unwrap_or(0),
        ),
        "identifier" => {
            let identifier = rt
                .wave2
                .guides
                .get(&handle)
                .map(|g| g.identifier.clone())
                .unwrap_or_default();
            if identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(identifier)
            }
        }
        "setIdentifier:" => {
            if let Some(g) = rt.wave2.guides.get_mut(&handle) {
                g.identifier = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "layoutFrame" => DispatchValue::Rect(
            rt.wave2.guides.get(&handle).map(|g| g.frame).unwrap_or(CGRect::new(0.0, 0.0, 0.0, 0.0)),
        ),
        "leftAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 1)),
        "rightAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 2)),
        "topAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 3)),
        "bottomAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 4)),
        "leadingAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 5)),
        "trailingAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 6)),
        "widthAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 7)),
        "heightAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 8)),
        "centerXAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 9)),
        "centerYAnchor" => DispatchValue::Object(make_anchor(rt, AnchorOwner::Guide(handle), 10)),
        _ => return None,
    };
    Some(Ok(result))
}


// ---------------------------------------------------------------
// Compositional layout objects
// ---------------------------------------------------------------

fn layout_object_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let object = rt.wave2.layout_objects.get(&handle).cloned()?;
    let result = match (&object, selector) {
        (LayoutObjectState::Dimension { value, .. }, "dimension") => DispatchValue::Double(*value as f64),
        (LayoutObjectState::Dimension { kind, .. }, "isAbsolute") => dv_int(i64::from(*kind == 0)),
        (LayoutObjectState::Dimension { kind, .. }, "isEstimated") => dv_int(i64::from(*kind == 2)),
        (LayoutObjectState::Dimension { kind, .. }, "isFractionalWidth") => dv_int(i64::from(*kind == 1)),
        (LayoutObjectState::Dimension { kind, .. }, "isFractionalHeight") => dv_int(i64::from(*kind == 3)),
        (LayoutObjectState::Size { width, .. }, "widthDimension") => DispatchValue::Object(*width),
        (LayoutObjectState::Size { height, .. }, "heightDimension") => DispatchValue::Object(*height),
        (LayoutObjectState::Item { size, .. }, "layoutSize") => DispatchValue::Object(*size),
        (LayoutObjectState::Item { insets, .. }, "contentInsets") => {
            DispatchValue::Insets(insets.0, insets.1, insets.2, insets.3)
        }
        (LayoutObjectState::Item { supplementary, .. }, "supplementaryItems") => {
            DispatchValue::Objects(supplementary.clone())
        }
        (LayoutObjectState::Group { size, .. }, "layoutSize") => DispatchValue::Object(*size),
        (LayoutObjectState::Group { items, .. }, "subitems") => DispatchValue::Objects(items.clone()),
        (LayoutObjectState::Group { insets, .. }, "contentInsets") => {
            DispatchValue::Insets(insets.0, insets.1, insets.2, insets.3)
        }
        (LayoutObjectState::Group { spacing, .. }, "interItemSpacing") => DispatchValue::Object(*spacing),
        (LayoutObjectState::Section { group, .. }, "group") => DispatchValue::Object(*group),
        (LayoutObjectState::Section { insets, .. }, "contentInsets") => {
            DispatchValue::Insets(insets.0, insets.1, insets.2, insets.3)
        }
        (LayoutObjectState::Section { spacing, .. }, "interGroupSpacing") => {
            DispatchValue::Double(*spacing as f64)
        }
        (LayoutObjectState::Section { orthogonal, .. }, "orthogonalScrollingBehavior") => dv_int(*orthogonal),
        (LayoutObjectState::Section { supplementary, .. }, "boundarySupplementaryItems") => {
            DispatchValue::Objects(supplementary.clone())
        }
        (LayoutObjectState::Section { decoration, .. }, "decorationItems") => {
            DispatchValue::Objects(decoration.clone())
        }
        (LayoutObjectState::Supplementary { size, .. }, "layoutSize") => DispatchValue::Object(*size),
        (LayoutObjectState::Supplementary { kind, .. }, "elementKind") => DispatchValue::Text(kind.clone()),
        (LayoutObjectState::Supplementary { alignment, .. }, "alignment") => dv_int(*alignment),
        (LayoutObjectState::Supplementary { offsets, .. }, "absoluteOffset") => {
            DispatchValue::Point(CGPoint::new(offsets.0, offsets.1))
        }
        (LayoutObjectState::Anchor { edges, .. }, "edges") => dv_int(*edges as i64),
        (LayoutObjectState::Anchor { offset, .. }, "offset") => {
            DispatchValue::Point(CGPoint::new(offset.0, offset.1))
        }
        (LayoutObjectState::Spacing { kind, value }, "fixedSpacing") => {
            DispatchValue::Double(if *kind == 0 { *value as f64 } else { 0.0 })
        }
        (LayoutObjectState::Spacing { kind, value }, "flexibleSpacing") => {
            DispatchValue::Double(if *kind == 1 { *value as f64 } else { 0.0 })
        }
        (LayoutObjectState::EdgeSpacing { leading, .. }, "leading") => DispatchValue::Object(*leading),
        (LayoutObjectState::EdgeSpacing { top, .. }, "top") => DispatchValue::Object(*top),
        (LayoutObjectState::EdgeSpacing { trailing, .. }, "trailing") => DispatchValue::Object(*trailing),
        (LayoutObjectState::EdgeSpacing { bottom, .. }, "bottom") => DispatchValue::Object(*bottom),
        _ => match selector {
            "setContentInsets:" => {
                let insets = match args.first() {
                    Some(DispatchArg::Insets(t, l, b, r)) => (*t, *l, *b, *r),
                    _ => (0.0, 0.0, 0.0, 0.0),
                };
                match rt.wave2.layout_objects.get_mut(&handle) {
                    Some(LayoutObjectState::Item { insets: slot, .. }) => *slot = insets,
                    Some(LayoutObjectState::Group { insets: slot, .. }) => *slot = insets,
                    Some(LayoutObjectState::Section { insets: slot, .. }) => *slot = insets,
                    _ => {}
                }
                DispatchValue::Void
            }
            "setSupplementaryItems:" => {
                if let Some(LayoutObjectState::Item { supplementary, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *supplementary = objects_arg(args, 0);
                }
                DispatchValue::Void
            }
            "setInterItemSpacing:" => {
                if let Some(LayoutObjectState::Group { spacing, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *spacing = object_arg(args, 0);
                }
                DispatchValue::Void
            }
            "setInterGroupSpacing:" => {
                if let Some(LayoutObjectState::Section { spacing, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *spacing = float_arg(args, 0) as f32;
                }
                DispatchValue::Void
            }
            "setOrthogonalScrollingBehavior:" => {
                if let Some(LayoutObjectState::Section { orthogonal, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *orthogonal = int_arg(args, 0);
                }
                DispatchValue::Void
            }
            "setBoundarySupplementaryItems:" => {
                if let Some(LayoutObjectState::Section { supplementary, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *supplementary = objects_arg(args, 0);
                }
                DispatchValue::Void
            }
            "setDecorationItems:" => {
                if let Some(LayoutObjectState::Section { decoration, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *decoration = objects_arg(args, 0);
                }
                DispatchValue::Void
            }
            "setAbsoluteOffset:" => {
                let point = point_arg(args, 0);
                if let Some(LayoutObjectState::Supplementary { offsets, .. }) =
                    rt.wave2.layout_objects.get_mut(&handle)
                {
                    *offsets = (point.x, point.y);
                }
                DispatchValue::Void
            }
            "setEdgeSpacing:" | "setVisibleItemsInvalidationHandler:" | "setPinToVisibleBounds:"
            | "setZIndex:" => DispatchValue::Void,
            "edgeSpacing" => DispatchValue::Object(0),
            "pinToVisibleBounds" => dv_int(0),
            "zIndex" => dv_int(0),
            "visibleItemsInvalidationHandler" => DispatchValue::Object(0),
            _ => return None,
        },
    };
    Some(Ok(result))
}

fn make_dimension(rt: &mut UIKitRuntime, kind: i64, value: f64) -> u64 {
    let handle = rt.alloc_aux("NSCollectionLayoutDimension");
    rt.wave2.layout_objects.insert(
        handle,
        LayoutObjectState::Dimension {
            kind,
            value: value as f32,
        },
    );
    handle
}

fn make_size(rt: &mut UIKitRuntime, width: u64, height: u64) -> u64 {
    let handle = rt.alloc_aux("NSCollectionLayoutSize");
    rt.wave2
        .layout_objects
        .insert(handle, LayoutObjectState::Size { width, height });
    handle
}

// ---------------------------------------------------------------
// Animations
// ---------------------------------------------------------------

fn queue_animation(rt: &mut UIKitRuntime, block: u64, completion: u64, duration: f64) {
    if block == 0 && completion == 0 {
        return;
    }
    rt.wave2.pending_events.push(Wave2Event::Animate {
        block,
        completion,
        duration,
    });
}

fn view_class_dispatch(rt: &mut UIKitRuntime, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "animateWithDuration:animations:" => {
            queue_animation(rt, object_arg(args, 1), 0, float_arg(args, 0));
            DispatchValue::Void
        }
        "animateWithDuration:animations:completion:" => {
            queue_animation(rt, object_arg(args, 1), object_arg(args, 2), float_arg(args, 0));
            DispatchValue::Void
        }
        "animateWithDuration:delay:options:animations:completion:" => {
            queue_animation(rt, object_arg(args, 3), object_arg(args, 4), float_arg(args, 0));
            DispatchValue::Void
        }
        "animateWithDuration:delay:usingSpringWithDamping:initialSpringVelocity:options:animations:completion:" => {
            queue_animation(rt, object_arg(args, 5), object_arg(args, 6), float_arg(args, 0));
            DispatchValue::Void
        }
        "animateWithSpringDuration:bounce:initialSpringVelocity:delay:options:animations:completion:"
        | "animateSpringDuration:bounce:initialSpringVelocity:delay:options:animations:completion:" => {
            queue_animation(rt, object_arg(args, 5), object_arg(args, 6), float_arg(args, 0));
            DispatchValue::Void
        }
        "animateKeyframesWithDuration:delay:options:animations:completion:" => {
            queue_animation(rt, object_arg(args, 3), object_arg(args, 4), float_arg(args, 0));
            DispatchValue::Void
        }
        "addKeyframeWithRelativeStartTime:relativeDuration:animations:" => {
            queue_animation(rt, object_arg(args, 2), 0, 0.0);
            DispatchValue::Void
        }
        "transitionWithView:duration:options:animations:completion:" => {
            queue_animation(rt, object_arg(args, 3), object_arg(args, 4), float_arg(args, 1));
            DispatchValue::Void
        }
        "transitionFromView:toView:duration:options:completion:" => {
            let from = object_arg(args, 0);
            let to = object_arg(args, 1);
            let completion = object_arg(args, 4);
            if from != 0 && rt.views.contains_key(&ViewId(from as u32)) {
                let superview = rt
                    .views
                    .get(&ViewId(from as u32))
                    .and_then(|v| v.superview);
                if to != 0 && rt.views.contains_key(&ViewId(to as u32)) {
                    if let Some(superview) = superview {
                        let frame = rt
                            .views
                            .get(&ViewId(from as u32))
                            .map(|v| v.frame)
                            .unwrap_or(CGRect::new(0.0, 0.0, 0.0, 0.0));
                        let _ = rt.remove_view_from_superview(ViewId(from as u32));
                        let _ = rt.insert_subview(superview, ViewId(to as u32), i64::MAX);
                        if let Some(v) = rt.views.get_mut(&ViewId(to as u32)) {
                            v.set_frame(frame);
                        }
                    }
                }
            }
            queue_animation(rt, 0, completion, float_arg(args, 2));
            DispatchValue::Void
        }
        "beginAnimations:context:" => {
            rt.wave2.animation_contexts.push(AnimationContext {
                identifier: text_arg(args, 0),
                duration: 0.2,
                ..Default::default()
            });
            DispatchValue::Void
        }
        "commitAnimations" => {
            if let Some(context) = rt.wave2.animation_contexts.pop() {
                if context.delegate.id != 0 && !context.did_stop.is_empty() {
                    rt.wave2.pending_events.push(Wave2Event::Action {
                        sender: ViewId(0),
                        target: context.delegate.id,
                        action: context.did_stop.clone(),
                    });
                }
            }
            DispatchValue::Void
        }
        "setAnimationDuration:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.duration = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationDelay:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.delay = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationCurve:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.curve = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationRepeatCount:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.repeat_count = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "setAnimationRepeatAutoreverses:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.autoreverses = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationBeginsFromCurrentState:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.begins_from_current = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationDelegate:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.delegate = ref_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationWillStartSelector:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.will_start = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationDidStopSelector:" => {
            if let Some(context) = rt.wave2.animation_contexts.last_mut() {
                context.did_stop = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setAnimationsEnabled:" => {
            rt.wave2.app.animations_enabled = bool_arg(args, 0);
            DispatchValue::Void
        }
        "areAnimationsEnabled" => dv_int(i64::from(rt.wave2.app.animations_enabled)),
        "performWithoutAnimation:" => {
            queue_animation(rt, object_arg(args, 0), 0, 0.0);
            DispatchValue::Void
        }
        "appearance" => {
            let handle = rt.alloc_aux("UIAppearance");
            rt.wave2.appearance_proxies.insert(
                handle,
                AppearanceProxy {
                    class_name: "UIView".to_string(),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "appearanceWhenContainedInInstancesOfClasses:" => {
            let handle = rt.alloc_aux("UIAppearance");
            rt.wave2.appearance_proxies.insert(
                handle,
                AppearanceProxy {
                    class_name: "UIView".to_string(),
                    containment: objects_arg(args, 0)
                        .iter()
                        .map(|o| {
                            rt.objc
                                .class(ClassId(*o as u32))
                                .map(|c| c.name.clone())
                                .unwrap_or_default()
                        })
                        .collect(),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "appearanceForTraitCollection:" => {
            let handle = rt.alloc_aux("UIAppearance");
            rt.wave2.appearance_proxies.insert(
                handle,
                AppearanceProxy {
                    class_name: "UIView".to_string(),
                    trait_collection: object_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "appearanceForTraitCollection:whenContainedInInstancesOfClasses:" => {
            let handle = rt.alloc_aux("UIAppearance");
            rt.wave2.appearance_proxies.insert(
                handle,
                AppearanceProxy {
                    class_name: "UIView".to_string(),
                    trait_collection: object_arg(args, 0),
                    containment: objects_arg(args, 1)
                        .iter()
                        .map(|o| {
                            rt.objc
                                .class(ClassId(*o as u32))
                                .map(|c| c.name.clone())
                                .unwrap_or_default()
                        })
                        .collect(),
                },
            );
            DispatchValue::Object(handle)
        }
        "layerClass" => DispatchValue::Object(
            rt.objc
                .class_id("CALayer")
                .map(|id| id.0 as u64)
                .unwrap_or(0),
        ),
        _ => return None,
    };
    Some(Ok(result))
}

fn animator_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithDuration:curve:animations:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.duration = float_arg(args, 0);
                animator.curve = int_arg(args, 1);
                let block = object_arg(args, 2);
                if block != 0 {
                    animator.animations.push(block);
                }
            }
            DispatchValue::Object(handle)
        }
        "initWithDuration:controlPoint1:controlPoint2:animations:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.duration = float_arg(args, 0);
                let block = object_arg(args, 3);
                if block != 0 {
                    animator.animations.push(block);
                }
            }
            DispatchValue::Object(handle)
        }
        "initWithDuration:dampingRatio:animations:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.duration = float_arg(args, 0);
                animator.damping = float_arg(args, 1);
                let block = object_arg(args, 2);
                if block != 0 {
                    animator.animations.push(block);
                }
            }
            DispatchValue::Object(handle)
        }
        "addAnimations:" => {
            let block = object_arg(args, 0);
            if block != 0 {
                if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                    animator.animations.push(block);
                }
            }
            DispatchValue::Void
        }
        "addAnimations:delayFactor:" => {
            let block = object_arg(args, 0);
            if block != 0 {
                if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                    animator.animations.push(block);
                }
            }
            DispatchValue::Void
        }
        "addCompletion:" => {
            let block = object_arg(args, 0);
            if block != 0 {
                if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                    animator.completions.push(block);
                }
            }
            DispatchValue::Void
        }
        "startAnimation" => {
            let (animations, completions, duration) = rt
                .wave2
                .animators
                .get(&handle)
                .map(|a| (a.animations.clone(), a.completions.clone(), a.duration))
                .unwrap_or_default();
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.state = 1;
                animator.running = true;
                animator.fraction = 1.0;
            }
            for block in animations {
                queue_animation(rt, block, 0, duration);
            }
            for completion in completions {
                queue_animation(rt, 0, completion, duration);
            }
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.state = 2;
                animator.running = false;
            }
            DispatchValue::Void
        }
        "startAnimationAfterDelay:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.delay = float_arg(args, 0);
            }
            let _ = animator_dispatch(rt, handle, "startAnimation", &[]);
            DispatchValue::Void
        }
        "pauseAnimation" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.state = 0;
                animator.running = false;
            }
            DispatchValue::Void
        }
        "stopAnimation:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.state = 2;
                animator.running = false;
            }
            DispatchValue::Void
        }
        "finishAnimationAtPosition:" => {
            let completions = rt
                .wave2
                .animators
                .get(&handle)
                .map(|a| a.completions.clone())
                .unwrap_or_default();
            for completion in completions {
                queue_animation(rt, 0, completion, 0.0);
            }
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.state = 2;
                animator.running = false;
            }
            DispatchValue::Void
        }
        "continueAnimationWithTimingParameters:durationFactor:" => {
            let _ = animator_dispatch(rt, handle, "startAnimation", &[]);
            DispatchValue::Void
        }
        "duration" => DispatchValue::Double(
            rt.wave2.animators.get(&handle).map(|a| a.duration).unwrap_or(0.0),
        ),
        "delay" => DispatchValue::Double(
            rt.wave2.animators.get(&handle).map(|a| a.delay).unwrap_or(0.0),
        ),
        "setDelay:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.delay = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "state" => dv_int(rt.wave2.animators.get(&handle).map(|a| a.state).unwrap_or(0)),
        "isRunning" => dv_int(i64::from(
            rt.wave2.animators.get(&handle).map(|a| a.running).unwrap_or(false),
        )),
        "fractionComplete" => DispatchValue::Double(
            rt.wave2.animators.get(&handle).map(|a| a.fraction).unwrap_or(0.0),
        ),
        "setFractionComplete:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.fraction = float_arg(args, 0).clamp(0.0, 1.0);
            }
            DispatchValue::Void
        }
        "isReversed" => dv_int(i64::from(
            rt.wave2.animators.get(&handle).map(|a| a.reversed).unwrap_or(false),
        )),
        "setReversed:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.reversed = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "scrubsLinearly" => dv_int(i64::from(
            rt.wave2.animators.get(&handle).map(|a| a.scrubs_linearly).unwrap_or(false),
        )),
        "setScrubsLinearly:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.scrubs_linearly = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "isUserInteractionEnabled" => dv_int(i64::from(
            rt.wave2.animators.get(&handle).map(|a| a.user_interaction).unwrap_or(true),
        )),
        "setUserInteractionEnabled:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.user_interaction = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "pausesOnCompletion" => dv_int(i64::from(
            rt.wave2.animators.get(&handle).map(|a| a.pauses_on_completion).unwrap_or(false),
        )),
        "setPausesOnCompletion:" => {
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.pauses_on_completion = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Graphics contexts and bezier paths
// ---------------------------------------------------------------

/// Begin an image graphics context (UIGraphicsBeginImageContext).
pub fn graphics_begin_image(rt: &mut UIKitRuntime, size: CGSize, opaque: bool, scale: f32) {
    let scale = if scale == 0.0 { 3.0 } else { scale };
    let width = (size.width * scale).max(1.0) as usize;
    let height = (size.height * scale).max(1.0) as usize;
    let Ok(mut context) = CGContext::new(width, height) else {
        return;
    };
    if opaque {
        context.set_fill_color(CGColor::black());
        context.fill_rect(CGRect::new(0.0, 0.0, width as f32, height as f32));
    }
    context.scale_ctm(scale, scale);
    rt.wave2.graphics_stack.push(context);
}

/// End the top image context, returning the image handle.
pub fn graphics_end_image(rt: &mut UIKitRuntime) -> u64 {
    let Some(context) = rt.wave2.graphics_stack.pop() else {
        return 0;
    };
    let image = CGImage::from_context(&context);
    rt.register_image(ImageState {
        image,
        scale: 3.0,
        orientation: 0,
        rendering_mode: 0,
        cap_insets: (0.0, 0.0, 0.0, 0.0),
        resizing_mode: 0,
        alignment_insets: (0.0, 0.0, 0.0, 0.0),
        symbol: None,
        tint: None,
        name: String::new(),
    })
}

/// The current graphics context, if any.
/// Snapshot the current graphics context as an image
/// without popping it (UIGraphicsGetImageFromCurrentImageContext).
pub fn graphics_snapshot_image(rt: &mut UIKitRuntime) -> u64 {
    let Some(context) = rt.wave2.graphics_stack.last() else {
        return 0;
    };
    let image = CGImage::from_context(context);
    rt.register_image(ImageState {
        image,
        scale: 3.0,
        orientation: 0,
        rendering_mode: 0,
        cap_insets: (0.0, 0.0, 0.0, 0.0),
        resizing_mode: 0,
        alignment_insets: (0.0, 0.0, 0.0, 0.0),
        symbol: None,
        tint: None,
        name: String::new(),
    })
}

/// Begin a PDF graphics context (UIGraphicsBeginPDFContextToData
/// and friends).
pub fn graphics_begin_pdf(rt: &mut UIKitRuntime, to_file: String, data_target: u64, size: (f32, f32)) {
    let size = if size.0 > 0.0 { size } else { (612.0, 792.0) };
    rt.wave2.pdf_stack.push(PdfState {
        pages: Vec::new(),
        current: None,
        page_size: size,
        to_file,
        data_target,
        destinations: Vec::new(),
    });
    pdf_begin_page(rt, size);
}

/// Begin the next PDF page.
pub fn graphics_begin_pdf_page(rt: &mut UIKitRuntime, size: (f32, f32)) {
    let size = if size.0 > 0.0 {
        size
    } else {
        rt.wave2
            .pdf_stack
            .last()
            .map(|pdf| pdf.page_size)
            .unwrap_or((612.0, 792.0))
    };
    pdf_begin_page(rt, size);
}

/// The current PDF page bounds.
pub fn graphics_pdf_bounds(rt: &UIKitRuntime) -> CGRect {
    let size = rt
        .wave2
        .pdf_stack
        .last()
        .map(|pdf| pdf.page_size)
        .unwrap_or((612.0, 792.0));
    CGRect::new(0.0, 0.0, size.0, size.1)
}

/// A fresh path object for CGPath token use.
pub fn path_new(rt: &mut UIKitRuntime) -> u64 {
    let handle = rt.alloc_aux("UIBezierPath");
    rt.wave2.paths.entry(handle).or_default();
    handle
}

pub fn graphics_current(rt: &mut UIKitRuntime) -> Option<&mut CGContext> {
    rt.wave2.graphics_stack.last_mut()
}

fn bezier_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithRect:" => {
            let rect = rect_arg(args, 0);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = rect_path(rect);
            }
            DispatchValue::Object(handle)
        }
        "initWithOvalInRect:" => {
            let rect = rect_arg(args, 0);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                let mut path = coregraphics::path::CGPath::new();
                path.add_ellipse_in_rect(rect);
                state.path = path;
            }
            DispatchValue::Object(handle)
        }
        "initWithRoundedRect:cornerRadius:" => {
            let rect = rect_arg(args, 0);
            let radius = float_arg(args, 1) as f32;
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = rounded_rect_path(rect, radius);
            }
            DispatchValue::Object(handle)
        }
        "initWithRoundedRect:byRoundingCorners:cornerRadii:" => {
            let rect = rect_arg(args, 0);
            let radii = match args.get(2) {
                Some(DispatchArg::Size(s)) => s.width,
                _ => 0.0,
            };
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = rounded_rect_path(rect, radii);
            }
            DispatchValue::Object(handle)
        }
        "initWithArcCenter:radius:startAngle:endAngle:clockwise:" => {
            let center = point_arg(args, 0);
            let radius = float_arg(args, 1) as f32;
            let start = float_arg(args, 2) as f32;
            let end = float_arg(args, 3) as f32;
            let clockwise = bool_arg(args, 4);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = arc_path(center, radius, start, end, clockwise);
            }
            DispatchValue::Object(handle)
        }
        "initWithCGPath:" => DispatchValue::Object(handle),
        "moveToPoint:" => {
            let point = point_arg(args, 0);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path.move_to(point);
            }
            DispatchValue::Void
        }
        "addLineToPoint:" => {
            let point = point_arg(args, 0);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path.add_line_to(point);
            }
            DispatchValue::Void
        }
        "addCurveToPoint:controlPoint1:controlPoint2:" => {
            let end = point_arg(args, 0);
            let c1 = point_arg(args, 1);
            let c2 = point_arg(args, 2);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path.add_curve_to(c1, c2, end);
            }
            DispatchValue::Void
        }
        "addQuadCurveToPoint:controlPoint:" => {
            let end = point_arg(args, 0);
            let control = point_arg(args, 1);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path.add_curve_to(control, control, end);
            }
            DispatchValue::Void
        }
        "addArcWithCenter:radius:startAngle:endAngle:clockwise:" => {
            let center = point_arg(args, 0);
            let radius = float_arg(args, 1) as f32;
            let start = float_arg(args, 2) as f32;
            let end = float_arg(args, 3) as f32;
            let clockwise = bool_arg(args, 4);
            let arc = arc_path(center, radius, start, end, clockwise);
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                append_path(&mut state.path, &arc);
            }
            DispatchValue::Void
        }
        "closePath" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path.close();
            }
            DispatchValue::Void
        }
        "removeAllPoints" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = coregraphics::path::CGPath::new();
            }
            DispatchValue::Void
        }
        "appendPath:" => {
            let other = object_arg(args, 0);
            let other_path = rt.wave2.paths.get(&other).map(|p| p.path.clone());
            if let Some(other_path) = other_path {
                if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                    append_path(&mut state.path, &other_path);
                }
            }
            DispatchValue::Void
        }
        "applyTransform:" => {
            let transform = match args.first() {
                Some(DispatchArg::Transform(t)) => *t,
                _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            };
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.path = transform_path(&state.path, transform);
            }
            DispatchValue::Void
        }
        "isEmpty" => dv_int(i64::from(
            rt.wave2
                .paths
                .get(&handle)
                .map(|p| p.path.flattened_subpaths().is_empty())
                .unwrap_or(true),
        )),
        "bounds" => DispatchValue::Rect(
            rt.wave2
                .paths
                .get(&handle)
                .map(|p| path_bounds(&p.path))
                .unwrap_or(CGRect::new(0.0, 0.0, 0.0, 0.0)),
        ),
        "currentPoint" => DispatchValue::Point(
            rt.wave2
                .paths
                .get(&handle)
                .and_then(|p| p.path.flattened_subpaths().last().and_then(|s| s.last().copied()))
                .unwrap_or(CGPoint::new(0.0, 0.0)),
        ),
        "containsPoint:" => {
            let point = point_arg(args, 0);
            let contains = rt
                .wave2
                .paths
                .get(&handle)
                .map(|p| point_in_path(&p.path, point, p.even_odd))
                .unwrap_or(false);
            dv_int(i64::from(contains))
        }
        "lineWidth" => DispatchValue::Double(
            rt.wave2.paths.get(&handle).map(|p| p.line_width).unwrap_or(1.0) as f64,
        ),
        "setLineWidth:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.line_width = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "lineCapStyle" => dv_int(rt.wave2.paths.get(&handle).map(|p| p.line_cap).unwrap_or(0)),
        "setLineCapStyle:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.line_cap = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "lineJoinStyle" => dv_int(rt.wave2.paths.get(&handle).map(|p| p.line_join).unwrap_or(0)),
        "setLineJoinStyle:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.line_join = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "miterLimit" => DispatchValue::Double(
            rt.wave2.paths.get(&handle).map(|p| p.miter_limit).unwrap_or(10.0) as f64,
        ),
        "setMiterLimit:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.miter_limit = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "flatness" => DispatchValue::Double(
            rt.wave2.paths.get(&handle).map(|p| p.flatness).unwrap_or(0.6) as f64,
        ),
        "setFlatness:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.flatness = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "usesEvenOddFillRule" => dv_int(i64::from(
            rt.wave2.paths.get(&handle).map(|p| p.even_odd).unwrap_or(false),
        )),
        "setUsesEvenOddFillRule:" => {
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.even_odd = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setLineDash:count:phase:" => {
            let dash = match args.first() {
                Some(DispatchArg::Data(d)) => d
                    .chunks_exact(4)
                    .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                    .collect(),
                _ => Vec::new(),
            };
            if let Some(state) = rt.wave2.paths.get_mut(&handle) {
                state.dash = dash;
                state.dash_phase = float_arg(args, 2) as f32;
            }
            DispatchValue::Void
        }
        "fill" => {
            if let Some(context) = rt.wave2.graphics_stack.last_mut() {
                if let Some(state) = rt.wave2.paths.get(&handle) {
                    let path = state.path.clone();
                    let _ = coregraphics::fill_path(context, &path);
                }
            }
            DispatchValue::Void
        }
        "fillWithBlendMode:alpha:" => {
            if let Some(context) = rt.wave2.graphics_stack.last_mut() {
                if let Some(state) = rt.wave2.paths.get(&handle) {
                    let path = state.path.clone();
                    let _ = coregraphics::fill_path(context, &path);
                }
            }
            DispatchValue::Void
        }
        "stroke" => {
            if let Some(context) = rt.wave2.graphics_stack.last_mut() {
                if let Some(state) = rt.wave2.paths.get(&handle) {
                    let path = state.path.clone();
                    let width = state.line_width;
                    stroke_path(context, &path, width);
                }
            }
            DispatchValue::Void
        }
        "strokeWithBlendMode:alpha:" => {
            if let Some(context) = rt.wave2.graphics_stack.last_mut() {
                if let Some(state) = rt.wave2.paths.get(&handle) {
                    let path = state.path.clone();
                    let width = state.line_width;
                    stroke_path(context, &path, width);
                }
            }
            DispatchValue::Void
        }
        "addClip" => {
            if let Some(context) = rt.wave2.graphics_stack.last_mut() {
                if let Some(state) = rt.wave2.paths.get(&handle) {
                    let bounds = path_bounds(&state.path);
                    context.clip_to_user_rect(bounds);
                }
            }
            DispatchValue::Void
        }
        "CGPath" => DispatchValue::Object(handle),
        "bezierPathByReversingPath" => {
            let copy = rt.alloc_aux("UIBezierPath");
            let mut state = rt.wave2.paths.get(&handle).cloned().unwrap_or_default();
            state.path = reverse_path(&state.path);
            rt.wave2.paths.insert(copy, state);
            DispatchValue::Object(copy)
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn rect_path(rect: CGRect) -> coregraphics::path::CGPath {
    let mut path = coregraphics::path::CGPath::new();
    path.move_to(CGPoint::new(rect.origin.x, rect.origin.y));
    path.add_line_to(CGPoint::new(rect.origin.x + rect.size.width, rect.origin.y));
    path.add_line_to(CGPoint::new(
        rect.origin.x + rect.size.width,
        rect.origin.y + rect.size.height,
    ));
    path.add_line_to(CGPoint::new(rect.origin.x, rect.origin.y + rect.size.height));
    path.close();
    path
}

fn rounded_rect_path(rect: CGRect, radius: f32) -> coregraphics::path::CGPath {
    let r = radius.min(rect.size.width / 2.0).min(rect.size.height / 2.0).max(0.0);
    let (x, y, w, h) = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
    let k = r * 0.5523;
    let mut path = coregraphics::path::CGPath::new();
    path.move_to(CGPoint::new(x + r, y));
    path.add_line_to(CGPoint::new(x + w - r, y));
    path.add_curve_to(
        CGPoint::new(x + w - r + k, y),
        CGPoint::new(x + w, y + r - k),
        CGPoint::new(x + w, y + r),
    );
    path.add_line_to(CGPoint::new(x + w, y + h - r));
    path.add_curve_to(
        CGPoint::new(x + w, y + h - r + k),
        CGPoint::new(x + w - r + k, y + h),
        CGPoint::new(x + w - r, y + h),
    );
    path.add_line_to(CGPoint::new(x + r, y + h));
    path.add_curve_to(
        CGPoint::new(x + r - k, y + h),
        CGPoint::new(x, y + h - r + k),
        CGPoint::new(x, y + h - r),
    );
    path.add_line_to(CGPoint::new(x, y + r));
    path.add_curve_to(
        CGPoint::new(x, y + r - k),
        CGPoint::new(x + r - k, y),
        CGPoint::new(x + r, y),
    );
    path.close();
    path
}

fn arc_path(center: CGPoint, radius: f32, start: f32, end: f32, clockwise: bool) -> coregraphics::path::CGPath {
    let mut path = coregraphics::path::CGPath::new();
    let sweep = if clockwise {
        let mut s = end - start;
        while s > 0.0 {
            s -= std::f32::consts::TAU;
        }
        if s == 0.0 {
            s = -std::f32::consts::TAU;
        }
        s
    } else {
        let mut s = end - start;
        while s < 0.0 {
            s += std::f32::consts::TAU;
        }
        if s == 0.0 {
            s = std::f32::consts::TAU;
        }
        s
    };
    let steps = ((sweep.abs() / (std::f32::consts::PI / 16.0)).ceil() as usize).max(1);
    for i in 0..=steps {
        let angle = start + sweep * (i as f32 / steps as f32);
        let point = CGPoint::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        if i == 0 {
            path.move_to(point);
        } else {
            path.add_line_to(point);
        }
    }
    path
}

fn append_path(target: &mut coregraphics::path::CGPath, other: &coregraphics::path::CGPath) {
    for subpath in other.flattened_subpaths() {
        for (index, point) in subpath.iter().enumerate() {
            if index == 0 {
                target.move_to(*point);
            } else {
                target.add_line_to(*point);
            }
        }
        target.close();
    }
}

fn transform_path(path: &coregraphics::path::CGPath, t: [f64; 6]) -> coregraphics::path::CGPath {
    let mut out = coregraphics::path::CGPath::new();
    for subpath in path.flattened_subpaths() {
        for (index, point) in subpath.iter().enumerate() {
            let x = (t[0] * point.x as f64 + t[2] * point.y as f64 + t[4]) as f32;
            let y = (t[1] * point.x as f64 + t[3] * point.y as f64 + t[5]) as f32;
            if index == 0 {
                out.move_to(CGPoint::new(x, y));
            } else {
                out.add_line_to(CGPoint::new(x, y));
            }
        }
        out.close();
    }
    out
}

fn reverse_path(path: &coregraphics::path::CGPath) -> coregraphics::path::CGPath {
    let mut out = coregraphics::path::CGPath::new();
    for subpath in path.flattened_subpaths() {
        for (index, point) in subpath.iter().rev().enumerate() {
            if index == 0 {
                out.move_to(*point);
            } else {
                out.add_line_to(*point);
            }
        }
        out.close();
    }
    out
}

fn path_bounds(path: &coregraphics::path::CGPath) -> CGRect {
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for subpath in path.flattened_subpaths() {
        for point in subpath {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
    }
    if min_x == f32::MAX {
        return CGRect::new(0.0, 0.0, 0.0, 0.0);
    }
    CGRect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

fn point_in_path(path: &coregraphics::path::CGPath, point: CGPoint, even_odd: bool) -> bool {
    let mut crossings = 0i32;
    for subpath in path.flattened_subpaths() {
        if subpath.len() < 2 {
            continue;
        }
        for i in 0..subpath.len() {
            let a = subpath[i];
            let b = subpath[(i + 1) % subpath.len()];
            if (a.y > point.y) != (b.y > point.y) {
                let x = a.x + (point.y - a.y) / (b.y - a.y) * (b.x - a.x);
                if point.x < x {
                    crossings += 1;
                }
            }
        }
    }
    if even_odd {
        crossings % 2 != 0
    } else {
        crossings != 0
    }
}

fn stroke_path(context: &mut CGContext, path: &coregraphics::path::CGPath, width: f32) {
    context.set_line_width(width);
    for subpath in path.flattened_subpaths() {
        for pair in subpath.windows(2) {
            context.stroke_line(pair[0], pair[1]);
        }
    }
}


// ---------------------------------------------------------------
// Feedback, effects, motion, appearance proxies
// ---------------------------------------------------------------

fn feedback_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    use crate::haptics::{enqueue, HapticIntent, ImpactStyle, NotificationKind};
    let result = match selector {
        "initWithStyle:" => {
            rt.wave2.feedback.insert(handle, int_arg(args, 0));
            DispatchValue::Object(handle)
        }
        // Android's Vibrator has no warm-up state to prime, so
        // prepare records readiness only; the first real
        // intent plays at full strength either way.
        "prepare" => {
            rt.wave2.haptic_prepared.insert(handle);
            DispatchValue::Void
        }
        "impactOccurred" => {
            let style = ImpactStyle::from_raw(rt.wave2.feedback.get(&handle).copied().unwrap_or(1));
            enqueue(&mut rt.wave2.haptic_queue, HapticIntent::Impact { style, intensity: 1.0 });
            DispatchValue::Void
        }
        "impactOccurredWithIntensity:" | "impactOccurredIntensity:" => {
            let style = ImpactStyle::from_raw(rt.wave2.feedback.get(&handle).copied().unwrap_or(1));
            let intensity = float_arg(args, 0).clamp(0.0, 1.0) as f32;
            enqueue(&mut rt.wave2.haptic_queue, HapticIntent::Impact { style, intensity });
            DispatchValue::Void
        }
        "selectionChanged" => {
            enqueue(&mut rt.wave2.haptic_queue, HapticIntent::Selection);
            DispatchValue::Void
        }
        "notificationOccurred:" => {
            let kind = NotificationKind::from_raw(int_arg(args, 0));
            enqueue(&mut rt.wave2.haptic_queue, HapticIntent::Notification { kind });
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithBlurEffect:" => {
            let blur = object_arg(args, 0);
            let style = rt.wave2.effects.get(&blur).map(|e| e.style).unwrap_or(0);
            if let Some(effect) = rt.wave2.effects.get_mut(&handle) {
                effect.kind = 1;
                effect.style = style;
            }
            DispatchValue::Object(handle)
        }
        "style" => dv_int(rt.wave2.effects.get(&handle).map(|e| e.style).unwrap_or(0)),
        "blurEffect" => {
            let style = rt.wave2.effects.get(&handle).map(|e| e.style).unwrap_or(0);
            let blur = rt.alloc_aux("UIBlurEffect");
            rt.wave2.effects.insert(
                blur,
                EffectState {
                    kind: 0,
                    style,
                    ..Default::default()
                },
            );
            DispatchValue::Object(blur)
        }
        "tintColor" => {
            let color = rt.wave2.effects.get(&handle).and_then(|e| e.tint);
            match color {
                Some(c) => DispatchValue::Object(rt.register_color(c)),
                None => DispatchValue::Object(0),
            }
        }
        "setTintColor:" => {
            let color = rt.color(object_arg(args, 0));
            if let Some(effect) = rt.wave2.effects.get_mut(&handle) {
                effect.tint = color;
            }
            DispatchValue::Void
        }
        "isInteractive" => dv_int(0),
        "setInteractive:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn visual_effect_view_dispatch(rt: &mut UIKitRuntime, view: ViewId, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithEffect:" => {
            let effect = object_arg(args, 0);
            let state = rt.wave2.effects.get(&effect).cloned().unwrap_or_default();
            let content = rt
                .visual_effect_views
                .get(&view)
                .map(|v| v.content_view)
                .unwrap_or(ViewId(0));
            rt.visual_effect_views.insert(
                view,
                UIVisualEffectView::new(view, Some(blur_effect(state.style)), content),
            );
            DispatchValue::Object(view.0 as u64)
        }
        "effect" => {
            let effect = rt
                .visual_effect_views
                .get(&view)
                .and_then(|v| v.effect.clone());
            match effect {
                Some(effect) => {
                    let style = effect.blur_style().map(blur_style_value).unwrap_or(0);
                    let handle = rt.alloc_aux("UIBlurEffect");
                    rt.wave2.effects.insert(
                        handle,
                        EffectState {
                            kind: 0,
                            style,
                            ..Default::default()
                        },
                    );
                    DispatchValue::Object(handle)
                }
                None => DispatchValue::Object(0),
            }
        }
        "setEffect:" => {
            let effect = object_arg(args, 0);
            let state = rt.wave2.effects.get(&effect).cloned().unwrap_or_default();
            if let Some(v) = rt.visual_effect_views.get_mut(&view) {
                v.effect = if effect != 0 {
                    Some(blur_effect(state.style))
                } else {
                    None
                };
            }
            DispatchValue::Void
        }
        "contentView" => DispatchValue::Object(
            rt.visual_effect_views
                .get(&view)
                .map(|v| v.content_view.0 as u64)
                .unwrap_or(0),
        ),
        _ => return None,
    };
    Some(Ok(result))
}

fn blur_style_value(style: UIBlurEffectStyle) -> i64 {
    match style {
        UIBlurEffectStyle::ExtraLight => 0,
        UIBlurEffectStyle::Light => 1,
        UIBlurEffectStyle::Dark => 2,
        UIBlurEffectStyle::Regular => 3,
        UIBlurEffectStyle::Prominent => 4,
        UIBlurEffectStyle::SystemUltraThinMaterial => 5,
        UIBlurEffectStyle::SystemThinMaterial => 6,
        UIBlurEffectStyle::SystemMaterial => 7,
        UIBlurEffectStyle::SystemThickMaterial => 8,
        UIBlurEffectStyle::SystemChromeMaterial => 9,
    }
}

fn blur_effect(style: i64) -> UIVisualEffect {
    let style = match style {
        0 => UIBlurEffectStyle::ExtraLight,
        1 => UIBlurEffectStyle::Light,
        2 => UIBlurEffectStyle::Dark,
        4 => UIBlurEffectStyle::Prominent,
        5 => UIBlurEffectStyle::SystemUltraThinMaterial,
        6 => UIBlurEffectStyle::SystemThinMaterial,
        7 => UIBlurEffectStyle::SystemMaterial,
        8 => UIBlurEffectStyle::SystemThickMaterial,
        9 => UIBlurEffectStyle::SystemChromeMaterial,
        _ => UIBlurEffectStyle::Regular,
    };
    UIVisualEffect::Blur(UIBlurEffect::new(style))
}

fn motion_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithKeyPath:type:minimumRelativeValue:maximumRelativeValue:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.key_path = text_arg(args, 0);
                effect.effect_type = int_arg(args, 1);
                effect.minimum = float_arg(args, 2);
                effect.maximum = float_arg(args, 3);
            }
            DispatchValue::Object(handle)
        }
        "initWithMotionEffects:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.group_effects = objects_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "setKeyPath:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.key_path = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setType:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.effect_type = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "setMotionEffects:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.group_effects = objects_arg(args, 0);
            }
            DispatchValue::Void
        }
        "keyPath" => DispatchValue::Text(
            rt.wave2.motion_effects.get(&handle).map(|e| e.key_path.clone()).unwrap_or_default(),
        ),
        "type" => dv_int(
            rt.wave2.motion_effects.get(&handle).map(|e| e.effect_type).unwrap_or(0),
        ),
        "minimumRelativeValue" => DispatchValue::Double(
            rt.wave2.motion_effects.get(&handle).map(|e| e.minimum).unwrap_or(0.0),
        ),
        "setMinimumRelativeValue:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.minimum = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "maximumRelativeValue" => DispatchValue::Double(
            rt.wave2.motion_effects.get(&handle).map(|e| e.maximum).unwrap_or(0.0),
        ),
        "setMaximumRelativeValue:" => {
            if let Some(effect) = rt.wave2.motion_effects.get_mut(&handle) {
                effect.maximum = float_arg(args, 0);
            }
            DispatchValue::Void
        }
        "motionEffects" => DispatchValue::Objects(
            rt.wave2.motion_effects.get(&handle).map(|e| e.group_effects.clone()).unwrap_or_default(),
        ),
        "keyPathsAndRelativeValuesForViewerOffset:" => DispatchValue::Object(0),
        _ => return None,
    };
    Some(Ok(result))
}

/// Appearance proxy dispatch: setters record against the
/// target class and apply to existing instances.
fn appearance_proxy_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let proxy = rt.wave2.appearance_proxies.get(&handle).cloned()?;
    if selector.starts_with("set") {
        rt.wave2
            .appearance_records
            .entry(proxy.class_name.clone())
            .or_default()
            .push((selector.to_string(), args.to_vec()));
        // Apply to existing instances of the class.
        let views: Vec<ViewId> = rt
            .views
            .iter()
            .filter(|(_, v)| rt.class_inherits(&v.class_name, &proxy.class_name))
            .map(|(id, _)| *id)
            .collect();
        for view in views {
            let class = rt.views.get(&view).map(|v| v.class_name.clone()).unwrap_or_default();
            let _ = rt.wave2_dispatch_value(&class, selector, view.0 as u64, args);
        }
        return Some(Ok(DispatchValue::Void));
    }
    None
}

// ---------------------------------------------------------------
// Activities, shortcut items, responders, events
// ---------------------------------------------------------------

fn activity_object_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "activityType" => {
            let kind = rt
                .wave2
                .activity_objects
                .get(&handle)
                .map(|a| a.activity_type.clone())
                .unwrap_or_default();
            if kind.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(kind)
            }
        }
        "activityTitle" => {
            let title = rt
                .wave2
                .activity_objects
                .get(&handle)
                .map(|a| a.title.clone())
                .unwrap_or_default();
            if title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(title)
            }
        }
        "activityImage" => DispatchValue::Object(
            rt.wave2.activity_objects.get(&handle).map(|a| a.image).unwrap_or(0),
        ),
        "activityCategory" => dv_int(
            rt.wave2.activity_objects.get(&handle).map(|a| a.category).unwrap_or(0),
        ),
        "canPerformWithActivityItems:" => dv_int(1),
        "prepareWithActivityItems:" => {
            let items = objects_arg(args, 0);
            if let Some(activity) = rt.wave2.activity_objects.get_mut(&handle) {
                activity.items = items.iter().map(|o| ObjRef::handle(*o)).collect();
            }
            DispatchValue::Void
        }
        "performActivity" => {
            let kind = rt
                .wave2
                .activity_objects
                .get(&handle)
                .map(|a| a.activity_type.clone())
                .unwrap_or_default();
            let presented = rt
                .activities
                .iter()
                .find(|(_, a)| a.presented)
                .map(|(id, _)| ControllerId(id.0));
            if let Some(cid) = presented {
                containers::finish_activity(rt, cid, &kind);
            }
            DispatchValue::Void
        }
        "activityDidFinish:" => DispatchValue::Void,
        "activityViewController" => DispatchValue::Object(0),
        _ => return None,
    };
    Some(Ok(result))
}

fn cubic_curve_points(curve: i64) -> ((f64, f64), (f64, f64)) {
    // UIViewAnimationCurve named
    // curves as cubic Bezier control
    // points, matching the values
    // CAMediaTimingFunction reports
    // for the same curves.
    match curve {
        1 => ((0.42, 0.0), (1.0, 1.0)),
        2 => ((0.0, 0.0), (0.58, 1.0)),
        3 => ((0.0, 0.0), (1.0, 1.0)),
        _ => ((0.42, 0.0), (0.58, 1.0)),
    }
}

fn cubic_timing_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 188. Real curve
    // and control points held; no
    // animation is run or faked.
    // Custom points that exactly
    // match a named curve report
    // that curve; other custom
    // points keep the default
    // ease-in-out curve value.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .cubic_timings
                .insert(handle, CubicTimingState::default());
            DispatchValue::Object(handle)
        }
        "initWithAnimationCurve:" => {
            let curve = int_arg(args, 0);
            let (p1, p2) = cubic_curve_points(curve);
            rt.wave2.cubic_timings.insert(
                handle,
                CubicTimingState {
                    curve,
                    control_point1: p1,
                    control_point2: p2,
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithControlPoint1:controlPoint2:" => {
            let a = point_arg(args, 0);
            let b = point_arg(args, 1);
            let p1 = (a.x as f64, a.y as f64);
            let p2 = (b.x as f64, b.y as f64);
            let curve = (0..=3)
                .find(|c| cubic_curve_points(*c) == (p1, p2))
                .unwrap_or(0);
            rt.wave2.cubic_timings.insert(
                handle,
                CubicTimingState {
                    curve,
                    control_point1: p1,
                    control_point2: p2,
                },
            );
            DispatchValue::Object(handle)
        }
        "animationCurve" => dv_int(
            rt.wave2
                .cubic_timings
                .get(&handle)
                .map(|s| s.curve)
                .unwrap_or(0),
        ),
        "controlPoint1" => {
            let p = rt
                .wave2
                .cubic_timings
                .get(&handle)
                .map(|s| s.control_point1)
                .unwrap_or((0.42, 0.0));
            DispatchValue::Point(CGPoint::new(p.0 as f32, p.1 as f32))
        }
        "controlPoint2" => {
            let p = rt
                .wave2
                .cubic_timings
                .get(&handle)
                .map(|s| s.control_point2)
                .unwrap_or((0.58, 1.0));
            DispatchValue::Point(CGPoint::new(p.0 as f32, p.1 as f32))
        }
        "timingCurveType" => dv_int(0),
        "cubicTimingParameters" => DispatchValue::Object(handle),
        "springTimingParameters" => DispatchValue::Object(0),
        "copyWithZone:" => {
            let state = rt
                .wave2
                .cubic_timings
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            let copy = rt.alloc_aux("UICubicTimingParameters");
            rt.wave2.cubic_timings.insert(copy, state);
            DispatchValue::Object(copy)
        }
        "description" => {
            let s = rt
                .wave2
                .cubic_timings
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UICubicTimingParameters: curve={} controlPoint1=({},{}) controlPoint2=({},{})>",
                s.curve,
                s.control_point1.0,
                s.control_point1.1,
                s.control_point2.0,
                s.control_point2.1
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn spring_timing_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 189. Real spring
    // values held; only
    // initialVelocity is public on
    // iOS, the rest stay internal.
    // No spring motion is faked.
    let velocity = |args: &[DispatchArg], i: usize| {
        let v = point_arg(args, i);
        (v.x as f64, v.y as f64)
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .spring_timings
                .insert(handle, SpringTimingState::default());
            DispatchValue::Object(handle)
        }
        "initWithDampingRatio:" | "initWithDampingRatio:initialVelocity:" => {
            let ratio = float_arg(args, 0);
            let mut state = SpringTimingState {
                damping_ratio: ratio,
                initial_velocity: if selector.contains("initialVelocity") {
                    velocity(args, 1)
                } else {
                    (0.0, 0.0)
                },
                ..SpringTimingState::default()
            };
            // Keep the internal physics
            // relation damping =
            // ratio * 2 * sqrt(mass *
            // stiffness) true.
            state.damping =
                ratio * 2.0 * (state.mass * state.stiffness).sqrt();
            rt.wave2.spring_timings.insert(handle, state);
            DispatchValue::Object(handle)
        }
        "initWithMass:stiffness:damping:initialVelocity:" => {
            let mass = float_arg(args, 0);
            let stiffness = float_arg(args, 1);
            let damping = float_arg(args, 2);
            let ratio = if mass > 0.0 && stiffness > 0.0 {
                damping / (2.0 * (mass * stiffness).sqrt())
            } else {
                0.0
            };
            rt.wave2.spring_timings.insert(
                handle,
                SpringTimingState {
                    damping_ratio: ratio,
                    mass,
                    stiffness,
                    damping,
                    initial_velocity: velocity(args, 3),
                    ..SpringTimingState::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithDuration:bounce:"
        | "initWithDuration:bounce:initialVelocity:" => {
            let duration = float_arg(args, 0);
            let bounce = float_arg(args, 1);
            let ratio = if bounce >= 0.0 {
                1.0 - bounce
            } else {
                1.0 / (1.0 + bounce)
            };
            let (stiffness, damping) = if duration > 0.0 {
                let w = 2.0 * std::f64::consts::PI / duration;
                (w * w, 4.0 * std::f64::consts::PI * ratio / duration)
            } else {
                (100.0, ratio * 20.0)
            };
            rt.wave2.spring_timings.insert(
                handle,
                SpringTimingState {
                    damping_ratio: ratio,
                    stiffness,
                    damping,
                    duration,
                    bounce,
                    initial_velocity: if selector.contains("initialVelocity") {
                        velocity(args, 2)
                    } else {
                        (0.0, 0.0)
                    },
                    ..SpringTimingState::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "initialVelocity" => {
            let v = rt
                .wave2
                .spring_timings
                .get(&handle)
                .map(|s| s.initial_velocity)
                .unwrap_or((0.0, 0.0));
            DispatchValue::Point(CGPoint::new(v.0 as f32, v.1 as f32))
        }
        "timingCurveType" => dv_int(1),
        "cubicTimingParameters" => DispatchValue::Object(0),
        "springTimingParameters" => DispatchValue::Object(handle),
        "copyWithZone:" => {
            let state = rt
                .wave2
                .spring_timings
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            let copy = rt.alloc_aux("UISpringTimingParameters");
            rt.wave2.spring_timings.insert(copy, state);
            DispatchValue::Object(copy)
        }
        "description" => {
            let s = rt
                .wave2
                .spring_timings
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UISpringTimingParameters: dampingRatio={} initialVelocity=({},{})>",
                s.damping_ratio, s.initial_velocity.0, s.initial_velocity.1
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn acceleration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 190. Real
    // timestamp and x/y/z held as
    // given; no motion sample is
    // invented. The value init is
    // the internal construction
    // path a real sensor delivery
    // would use; public properties
    // stay read-only.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .accelerations
                .insert(handle, AccelerationState::default());
            DispatchValue::Object(handle)
        }
        "initWithTimestamp:x:y:z:" => {
            rt.wave2.accelerations.insert(
                handle,
                AccelerationState {
                    timestamp: float_arg(args, 0),
                    x: float_arg(args, 1),
                    y: float_arg(args, 2),
                    z: float_arg(args, 3),
                },
            );
            DispatchValue::Object(handle)
        }
        "timestamp" => DispatchValue::Double(
            rt.wave2
                .accelerations
                .get(&handle)
                .map(|s| s.timestamp)
                .unwrap_or(0.0),
        ),
        "x" => DispatchValue::Double(
            rt.wave2
                .accelerations
                .get(&handle)
                .map(|s| s.x)
                .unwrap_or(0.0),
        ),
        "y" => DispatchValue::Double(
            rt.wave2
                .accelerations
                .get(&handle)
                .map(|s| s.y)
                .unwrap_or(0.0),
        ),
        "z" => DispatchValue::Double(
            rt.wave2
                .accelerations
                .get(&handle)
                .map(|s| s.z)
                .unwrap_or(0.0),
        ),
        "description" => {
            let s = rt
                .wave2
                .accelerations
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UIAcceleration: timestamp={} x={} y={} z={}>",
                s.timestamp, s.x, s.y, s.z
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn accelerometer_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 191. Shared
    // singleton, weak-held delegate
    // and update interval held as
    // set. No sensor is read and no
    // accelerometer:didAccelerate:
    // event is faked or delivered.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .accelerometers
                .entry(handle)
                .or_insert_with(AccelerometerState::default);
            DispatchValue::Object(handle)
        }
        "delegate" => ref_value(
            rt.wave2
                .accelerometers
                .get(&handle)
                .map(|s| s.delegate)
                .unwrap_or_default(),
        ),
        "setDelegate:" => {
            rt.wave2
                .accelerometers
                .entry(handle)
                .or_insert_with(AccelerometerState::default)
                .delegate = ref_arg(args, 0);
            DispatchValue::Void
        }
        "updateInterval" => DispatchValue::Double(
            rt.wave2
                .accelerometers
                .get(&handle)
                .map(|s| s.update_interval)
                .unwrap_or(0.0),
        ),
        "setUpdateInterval:" => {
            rt.wave2
                .accelerometers
                .entry(handle)
                .or_insert_with(AccelerometerState::default)
                .update_interval = float_arg(args, 0);
            DispatchValue::Void
        }
        "description" => {
            let s = rt
                .wave2
                .accelerometers
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UIAccelerometer: updateInterval={} delegate={}>",
                s.update_interval, s.delegate.id
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn screen_mode_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 192. Real mode
    // size and pixel aspect ratio
    // held as given; no display
    // mode is invented or switched.
    // The value init is the internal
    // construction path a real
    // screen would use; public
    // properties stay read-only.
    // Invalid size or ratio raises
    // NSInvalidArgumentException
    // and the old values stay.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .screen_modes
                .insert(handle, ScreenModeState::default());
            DispatchValue::Object(handle)
        }
        "initWithSize:pixelAspectRatio:" => {
            let size = match args.first() {
                Some(DispatchArg::Size(size)) => {
                    (size.width as f64, size.height as f64)
                }
                _ => (float_arg(args, 0), float_arg(args, 1)),
            };
            let ratio = if matches!(args.first(), Some(DispatchArg::Size(_))) {
                float_arg(args, 1)
            } else {
                float_arg(args, 2)
            };
            if !size.0.is_finite()
                || !size.1.is_finite()
                || size.0 < 0.0
                || size.1 < 0.0
                || !ratio.is_finite()
                || ratio <= 0.0
            {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIScreenMode size must be finite and non-negative and pixelAspectRatio positive"
                        .to_string(),
                )));
            }
            rt.wave2.screen_modes.insert(
                handle,
                ScreenModeState {
                    size,
                    pixel_aspect_ratio: ratio,
                },
            );
            DispatchValue::Object(handle)
        }
        "size" => {
            let state = rt
                .wave2
                .screen_modes
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Size(CGSize::new(
                state.size.0 as f32,
                state.size.1 as f32,
            ))
        }
        "pixelAspectRatio" => DispatchValue::Double(
            rt.wave2
                .screen_modes
                .get(&handle)
                .map(|s| s.pixel_aspect_ratio)
                .unwrap_or(1.0),
        ),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => {
            let state = rt
                .wave2
                .screen_modes
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UIScreenMode: size={}x{} pixelAspectRatio={}>",
                state.size.0, state.size.1, state.pixel_aspect_ratio
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn dictation_phrase_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 193. Real text
    // and alternative interpretations
    // held as given; no dictation
    // is recognized or invented.
    // The value init is the internal
    // construction path a real
    // dictation delivery would use;
    // public properties stay
    // read-only. Nil text raises
    // NSInvalidArgumentException
    // and the old values stay.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .dictation_phrases
                .insert(handle, DictationPhraseState::default());
            DispatchValue::Object(handle)
        }
        "initWithText:alternativeInterpretations:" => {
            // Nil text arrives as an
            // object-zero or missing arg,
            // never as a text arg.
            let text = match args.first() {
                Some(DispatchArg::Text(text)) => text.clone(),
                _ => {
                    return Some(Err(UIKitError::InvalidState(
                        "NSInvalidArgumentException: UIDictationPhrase text must not be nil"
                            .to_string(),
                    )));
                }
            };
            rt.wave2.dictation_phrases.insert(
                handle,
                DictationPhraseState {
                    text,
                    alternatives: texts_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "text" => DispatchValue::Text(
            rt.wave2
                .dictation_phrases
                .get(&handle)
                .map(|s| s.text.clone())
                .unwrap_or_default(),
        ),
        "alternativeInterpretations" => DispatchValue::Texts(
            rt.wave2
                .dictation_phrases
                .get(&handle)
                .map(|s| s.alternatives.clone())
                .unwrap_or_default(),
        ),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => {
            let state = rt
                .wave2
                .dictation_phrases
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UIDictationPhrase: text={:?} alternatives={}>",
                state.text,
                state.alternatives.len()
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn lexicon_entry_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 194. Real user
    // input and document text held
    // as given; no lexicon is
    // loaded or invented. The value
    // init is the internal
    // construction path a real
    // supplementary lexicon would
    // use; public properties stay
    // read-only. Nil input or
    // document text raises
    // NSInvalidArgumentException
    // and the old values stay.
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .lexicon_entries
                .insert(handle, LexiconEntryState::default());
            DispatchValue::Object(handle)
        }
        "initWithUserInput:documentText:" => {
            let (Some(DispatchArg::Text(user_input)), Some(DispatchArg::Text(document_text))) =
                (args.first(), args.get(1))
            else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UILexiconEntry userInput and documentText must not be nil"
                        .to_string(),
                )));
            };
            rt.wave2.lexicon_entries.insert(
                handle,
                LexiconEntryState {
                    user_input: user_input.clone(),
                    document_text: document_text.clone(),
                },
            );
            DispatchValue::Object(handle)
        }
        "userInput" => DispatchValue::Text(
            rt.wave2
                .lexicon_entries
                .get(&handle)
                .map(|s| s.user_input.clone())
                .unwrap_or_default(),
        ),
        "documentText" => DispatchValue::Text(
            rt.wave2
                .lexicon_entries
                .get(&handle)
                .map(|s| s.document_text.clone())
                .unwrap_or_default(),
        ),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => {
            let state = rt
                .wave2
                .lexicon_entries
                .get(&handle)
                .cloned()
                .unwrap_or_default();
            DispatchValue::Text(format!(
                "<UILexiconEntry: userInput={:?} documentText={:?}>",
                state.user_input, state.document_text
            ))
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn drawing_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 195. Real
    // minimum scale factor and
    // tracking adjustment held as
    // set; actuals and total bounds
    // stay at untouched defaults
    // because no text is measured
    // or drawn here. Invalid scale
    // factor or tracking adjustment
    // raises
    // NSInvalidArgumentException
    // and the old values stay.
    // Copy clones the held values.
    let state = rt
        .wave2
        .drawing_contexts
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .drawing_contexts
                .insert(handle, DrawingContextState::default());
            DispatchValue::Object(handle)
        }
        "minimumScaleFactor" => {
            DispatchValue::Double(state.minimum_scale_factor)
        }
        "setMinimumScaleFactor:" => {
            let value = float_arg(args, 0);
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: NSStringDrawingContext minimumScaleFactor must be between 0 and 1"
                        .to_string(),
                )));
            }
            rt.wave2
                .drawing_contexts
                .entry(handle)
                .or_insert_with(DrawingContextState::default)
                .minimum_scale_factor = value;
            DispatchValue::Void
        }
        "actualScaleFactor" => {
            DispatchValue::Double(state.actual_scale_factor)
        }
        "minimumTrackingAdjustment" => {
            DispatchValue::Double(state.minimum_tracking_adjustment)
        }
        "setMinimumTrackingAdjustment:" => {
            let value = float_arg(args, 0);
            if !value.is_finite() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: NSStringDrawingContext minimumTrackingAdjustment must be finite"
                        .to_string(),
                )));
            }
            rt.wave2
                .drawing_contexts
                .entry(handle)
                .or_insert_with(DrawingContextState::default)
                .minimum_tracking_adjustment = value;
            DispatchValue::Void
        }
        "actualTrackingAdjustment" => {
            DispatchValue::Double(state.actual_tracking_adjustment)
        }
        "totalBounds" => DispatchValue::Rect(CGRect::new(
            state.total_bounds.0 as f32,
            state.total_bounds.1 as f32,
            state.total_bounds.2 as f32,
            state.total_bounds.3 as f32,
        )),
        "copyWithZone:" => {
            let copy = rt.alloc_aux("NSStringDrawingContext");
            rt.wave2.drawing_contexts.insert(copy, state);
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<NSStringDrawingContext: minimumScaleFactor={} actualScaleFactor={}>",
            state.minimum_scale_factor, state.actual_scale_factor
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn data_asset_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 196. Real name
    // held as given; data bytes and
    // type identifier held when
    // supplied through the internal
    // construction path a real asset
    // catalog would use. No catalog
    // is loaded or invented, so a
    // name-only asset holds no data
    // and no type identifier. Nil
    // name raises
    // NSInvalidArgumentException
    // and the old values stay.
    let state = rt
        .wave2
        .data_assets
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .data_assets
                .insert(handle, DataAssetState::default());
            DispatchValue::Object(handle)
        }
        "initWithName:" | "initWithName:bundle:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: NSDataAsset name must not be nil"
                        .to_string(),
                )));
            };
            rt.wave2.data_assets.insert(
                handle,
                DataAssetState {
                    name: name.clone(),
                    data: Vec::new(),
                    type_identifier: String::new(),
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithName:data:typeIdentifier:" => {
            let (Some(DispatchArg::Text(name)), Some(DispatchArg::Data(data))) =
                (args.first(), args.get(1))
            else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: NSDataAsset name and data must not be nil"
                        .to_string(),
                )));
            };
            rt.wave2.data_assets.insert(
                handle,
                DataAssetState {
                    name: name.clone(),
                    data: data.clone(),
                    type_identifier: text_arg(args, 2),
                },
            );
            DispatchValue::Object(handle)
        }
        "name" => DispatchValue::Text(state.name.clone()),
        "data" => DispatchValue::Data(state.data.clone()),
        "typeIdentifier" => {
            if state.type_identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.type_identifier.clone())
            }
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<NSDataAsset: name={:?} dataLength={}>",
            state.name,
            state.data.len()
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn menu_item_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 197. Real title
    // and action selector name held
    // as given; no menu is shown or
    // faked. Nil title raises
    // NSInvalidArgumentException
    // and the old values stay.
    let state = rt
        .wave2
        .menu_items
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .menu_items
                .insert(handle, MenuItemState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:action:" => {
            let Some(DispatchArg::Text(title)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIMenuItem title must not be nil"
                        .to_string(),
                )));
            };
            rt.wave2.menu_items.insert(
                handle,
                MenuItemState {
                    title: title.clone(),
                    action: text_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "title" => DispatchValue::Text(state.title.clone()),
        "setTitle:" => {
            let Some(DispatchArg::Text(title)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIMenuItem title must not be nil"
                        .to_string(),
                )));
            };
            rt.wave2
                .menu_items
                .entry(handle)
                .or_insert_with(MenuItemState::default)
                .title = title.clone();
            DispatchValue::Void
        }
        "action" => {
            if state.action.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.action.clone())
            }
        }
        "setAction:" => {
            rt.wave2
                .menu_items
                .entry(handle)
                .or_insert_with(MenuItemState::default)
                .action = text_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIMenuItem: title={:?} action={:?}>",
            state.title, state.action
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn custom_rotor_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 198. Real name,
    // attributed name, system
    // rotor type and item search
    // block handle held as given;
    // no accessibility search is
    // run or faked. Nil name or a
    // negative system rotor type
    // raises
    // NSInvalidArgumentException
    // and the old values stay.
    let state = rt
        .wave2
        .custom_rotors
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIAccessibilityCustomRotor {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .custom_rotors
                .insert(handle, CustomRotorState::default());
            DispatchValue::Object(handle)
        }
        "initWithName:itemSearch:" | "initWithName:itemSearchBlock:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("name must not be nil");
            };
            rt.wave2.custom_rotors.insert(
                handle,
                CustomRotorState {
                    name: name.clone(),
                    attributed_name: String::new(),
                    system_rotor_type: 0,
                    item_search_block: object_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithAttributedName:itemSearch:"
        | "initWithAttributedName:itemSearchBlock:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("attributed name must not be nil");
            };
            rt.wave2.custom_rotors.insert(
                handle,
                CustomRotorState {
                    name: name.clone(),
                    attributed_name: name.clone(),
                    system_rotor_type: 0,
                    item_search_block: object_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithSystemType:itemSearch:"
        | "initWithSystemType:itemSearchBlock:" => {
            let system_type = int_arg(args, 0);
            if system_type < 0 {
                return invalid("system rotor type must not be negative");
            }
            rt.wave2.custom_rotors.insert(
                handle,
                CustomRotorState {
                    name: String::new(),
                    attributed_name: String::new(),
                    system_rotor_type: system_type,
                    item_search_block: object_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "name" => {
            if state.name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.name.clone())
            }
        }
        "setName:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("name must not be nil");
            };
            rt.wave2
                .custom_rotors
                .entry(handle)
                .or_insert_with(CustomRotorState::default)
                .name = name.clone();
            DispatchValue::Void
        }
        "attributedName" => {
            if state.attributed_name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.attributed_name.clone())
            }
        }
        "setAttributedName:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("attributed name must not be nil");
            };
            let entry = rt
                .wave2
                .custom_rotors
                .entry(handle)
                .or_insert_with(CustomRotorState::default);
            entry.attributed_name = name.clone();
            entry.name = name.clone();
            DispatchValue::Void
        }
        "systemRotorType" => dv_int(state.system_rotor_type),
        "itemSearchBlock" => DispatchValue::Object(state.item_search_block),
        "setItemSearchBlock:" => {
            rt.wave2
                .custom_rotors
                .entry(handle)
                .or_insert_with(CustomRotorState::default)
                .item_search_block = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIAccessibilityCustomRotor: name={:?} systemRotorType={}>",
            state.name, state.system_rotor_type
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn bar_button_group_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 199. Real bar
    // button item handles,
    // representative item, hidden
    // and always available flags
    // and menu representation
    // handle held as given; no
    // toolbar is shown or faked,
    // so the representative item
    // is never reported as
    // displaying. Nil bar button
    // items raises
    // NSInvalidArgumentException
    // and the old values stay.
    let state = rt
        .wave2
        .bar_button_groups
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let invalid = || {
        Some(Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIBarButtonItemGroup bar button items must not be nil"
                .to_string(),
        )))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .bar_button_groups
                .insert(handle, BarButtonGroupState::default());
            DispatchValue::Object(handle)
        }
        "initWithBarButtonItems:representativeItem:" => {
            let Some(DispatchArg::Objects(items)) = args.first() else {
                return invalid();
            };
            rt.wave2.bar_button_groups.insert(
                handle,
                BarButtonGroupState {
                    bar_button_items: items.clone(),
                    representative_item: object_arg(args, 1),
                    hidden: false,
                    always_available: false,
                    menu_representation: 0,
                },
            );
            DispatchValue::Object(handle)
        }
        "barButtonItems" => {
            DispatchValue::Objects(state.bar_button_items.clone())
        }
        "setBarButtonItems:" => {
            let Some(DispatchArg::Objects(items)) = args.first() else {
                return invalid();
            };
            rt.wave2
                .bar_button_groups
                .entry(handle)
                .or_insert_with(BarButtonGroupState::default)
                .bar_button_items = items.clone();
            DispatchValue::Void
        }
        "representativeItem" => {
            DispatchValue::Object(state.representative_item)
        }
        "isHidden" | "hidden" => dv_int(i64::from(state.hidden)),
        "setHidden:" => {
            rt.wave2
                .bar_button_groups
                .entry(handle)
                .or_insert_with(BarButtonGroupState::default)
                .hidden = bool_arg(args, 0);
            DispatchValue::Void
        }
        "alwaysAvailable" => dv_int(i64::from(state.always_available)),
        "setAlwaysAvailable:" => {
            rt.wave2
                .bar_button_groups
                .entry(handle)
                .or_insert_with(BarButtonGroupState::default)
                .always_available = bool_arg(args, 0);
            DispatchValue::Void
        }
        "menuRepresentation" => {
            DispatchValue::Object(state.menu_representation)
        }
        "setMenuRepresentation:" => {
            rt.wave2
                .bar_button_groups
                .entry(handle)
                .or_insert_with(BarButtonGroupState::default)
                .menu_representation = object_arg(args, 0);
            DispatchValue::Void
        }
        "isDisplayingRepresentativeItem" => dv_int(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIBarButtonItemGroup: items={} hidden={}>",
            state.bar_button_items.len(),
            state.hidden
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn rotor_item_result_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 200. Real
    // target element and target
    // range handles held as
    // given, either may be nil;
    // no accessibility search is
    // run or faked.
    let state = rt
        .wave2
        .rotor_item_results
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .rotor_item_results
                .insert(handle, RotorItemResultState::default());
            DispatchValue::Object(handle)
        }
        "initWithTargetElement:targetRange:" => {
            rt.wave2.rotor_item_results.insert(
                handle,
                RotorItemResultState {
                    target_element: object_arg(args, 0),
                    target_range: object_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "targetElement" => DispatchValue::Object(state.target_element),
        "setTargetElement:" => {
            rt.wave2
                .rotor_item_results
                .entry(handle)
                .or_insert_with(RotorItemResultState::default)
                .target_element = object_arg(args, 0);
            DispatchValue::Void
        }
        "targetRange" => DispatchValue::Object(state.target_range),
        "setTargetRange:" => {
            rt.wave2
                .rotor_item_results
                .entry(handle)
                .or_insert_with(RotorItemResultState::default)
                .target_range = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIAccessibilityCustomRotorItemResult: targetElement={} targetRange={}>",
            state.target_element, state.target_range
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn rotor_search_predicate_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 201. Real
    // current item handle and
    // search direction held as
    // given; direction 1 next or
    // 2 previous, anything else
    // raises
    // NSInvalidArgumentException
    // and the old value stays. No
    // accessibility search is run
    // or faked.
    let state = rt
        .wave2
        .rotor_search_predicates
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .rotor_search_predicates
                .insert(handle, RotorSearchPredicateState::default());
            DispatchValue::Object(handle)
        }
        "currentItem" => DispatchValue::Object(state.current_item),
        "setCurrentItem:" => {
            rt.wave2
                .rotor_search_predicates
                .entry(handle)
                .or_insert_with(RotorSearchPredicateState::default)
                .current_item = object_arg(args, 0);
            DispatchValue::Void
        }
        "searchDirection" => dv_int(state.search_direction),
        "setSearchDirection:" => {
            let direction = int_arg(args, 0);
            if direction != 1 && direction != 2 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIAccessibilityCustomRotorSearchPredicate search direction must be next or previous"
                        .to_string(),
                )));
            }
            rt.wave2
                .rotor_search_predicates
                .entry(handle)
                .or_insert_with(RotorSearchPredicateState::default)
                .search_direction = direction;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIAccessibilityCustomRotorSearchPredicate: searchDirection={}>",
            state.search_direction
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn location_descriptor_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 202. Real
    // name, attributed name,
    // point and view handle held
    // as given; nil name or nil
    // attributed name raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No accessibility location
    // is announced or faked.
    let state = rt
        .wave2
        .location_descriptors
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIAccessibilityLocationDescriptor {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .location_descriptors
                .insert(handle, LocationDescriptorState::default());
            DispatchValue::Object(handle)
        }
        "initWithName:point:inView:" | "initWithName:point:in:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("name must not be nil");
            };
            rt.wave2.location_descriptors.insert(
                handle,
                LocationDescriptorState {
                    name: name.clone(),
                    attributed_name: String::new(),
                    point: point_arg(args, 1),
                    view: object_arg(args, 2),
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithAttributedName:point:inView:"
        | "initWithAttributedName:point:in:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("attributed name must not be nil");
            };
            rt.wave2.location_descriptors.insert(
                handle,
                LocationDescriptorState {
                    name: name.clone(),
                    attributed_name: name.clone(),
                    point: point_arg(args, 1),
                    view: object_arg(args, 2),
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithName:view:" => {
            let Some(DispatchArg::Text(name)) = args.first() else {
                return invalid("name must not be nil");
            };
            rt.wave2.location_descriptors.insert(
                handle,
                LocationDescriptorState {
                    name: name.clone(),
                    attributed_name: String::new(),
                    point: CGPoint::new(0.0, 0.0),
                    view: object_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        "name" => {
            if state.name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.name.clone())
            }
        }
        "attributedName" => {
            if state.attributed_name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.attributed_name.clone())
            }
        }
        "point" => DispatchValue::Point(state.point),
        "view" => DispatchValue::Object(state.view),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIAccessibilityLocationDescriptor: name={:?} point=({}, {})>",
            state.name, state.point.x, state.point.y
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn bar_minimization_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 203. Real
    // minimization, restoration
    // and safe area behaviors
    // held as given; an unknown
    // behavior raises
    // NSInvalidArgumentException
    // and the old value stays.
    // No bar is minimized or
    // faked.
    let state = rt
        .wave2
        .bar_minimizations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIBarMinimization {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .bar_minimizations
                .insert(handle, BarMinimizationState::default());
            DispatchValue::Object(handle)
        }
        "minimizationBehavior" => dv_int(state.minimization_behavior),
        "setMinimizationBehavior:" => {
            let behavior = int_arg(args, 0);
            if !(0..=3).contains(&behavior) {
                return invalid("minimization behavior is unknown");
            }
            rt.wave2
                .bar_minimizations
                .entry(handle)
                .or_insert_with(BarMinimizationState::default)
                .minimization_behavior = behavior;
            DispatchValue::Void
        }
        "restorationBehavior" => dv_int(state.restoration_behavior),
        "setRestorationBehavior:" => {
            let behavior = int_arg(args, 0);
            if !(0..=1).contains(&behavior) {
                return invalid("restoration behavior is unknown");
            }
            rt.wave2
                .bar_minimizations
                .entry(handle)
                .or_insert_with(BarMinimizationState::default)
                .restoration_behavior = behavior;
            DispatchValue::Void
        }
        "safeAreaAdjustment" => dv_int(state.safe_area_adjustment),
        "setSafeAreaAdjustment:" => {
            let adjustment = int_arg(args, 0);
            if !(0..=2).contains(&adjustment) {
                return invalid("safe area adjustment is unknown");
            }
            rt.wave2
                .bar_minimizations
                .entry(handle)
                .or_insert_with(BarMinimizationState::default)
                .safe_area_adjustment = adjustment;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIBarMinimization: minimizationBehavior={} restorationBehavior={} safeAreaAdjustment={}>",
            state.minimization_behavior,
            state.restoration_behavior,
            state.safe_area_adjustment
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn activity_items_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 204. Real
    // item provider and object
    // handles, local object and
    // supported interactions held
    // as given; a nil array or an
    // unknown interaction raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No share sheet is shown
    // or faked.
    let state = rt
        .wave2
        .activity_items_configurations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIActivityItemsConfiguration {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .activity_items_configurations
                .insert(handle, ActivityItemsConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "initWithItemProviders:" => {
            let Some(DispatchArg::Objects(providers)) = args.first() else {
                return invalid("item providers must not be nil");
            };
            rt.wave2.activity_items_configurations.insert(
                handle,
                ActivityItemsConfigurationState {
                    item_providers: providers.clone(),
                    objects: Vec::new(),
                    local_object: state.local_object,
                    supported_interactions: state.supported_interactions,
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithObjects:" => {
            let Some(DispatchArg::Objects(objects)) = args.first() else {
                return invalid("objects must not be nil");
            };
            rt.wave2.activity_items_configurations.insert(
                handle,
                ActivityItemsConfigurationState {
                    item_providers: Vec::new(),
                    objects: objects.clone(),
                    local_object: state.local_object,
                    supported_interactions: state.supported_interactions,
                },
            );
            DispatchValue::Object(handle)
        }
        "itemProviders" => DispatchValue::Objects(state.item_providers.clone()),
        "objects" => DispatchValue::Objects(state.objects.clone()),
        "localObject" => DispatchValue::Object(state.local_object),
        "setLocalObject:" => {
            rt.wave2
                .activity_items_configurations
                .entry(handle)
                .or_insert_with(ActivityItemsConfigurationState::default)
                .local_object = object_arg(args, 0);
            DispatchValue::Void
        }
        "supportedInteractions" => dv_int(state.supported_interactions),
        "setSupportedInteractions:" => {
            let interactions = int_arg(args, 0);
            if !(0..=3).contains(&interactions) {
                return invalid("supported interactions are unknown");
            }
            rt.wave2
                .activity_items_configurations
                .entry(handle)
                .or_insert_with(ActivityItemsConfigurationState::default)
                .supported_interactions = interactions;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIActivityItemsConfiguration: itemProviders={} objects={} supportedInteractions={}>",
            state.item_providers.len(),
            state.objects.len(),
            state.supported_interactions
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn bar_button_item_badge_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 205. Real
    // string value, indicator
    // flag and color and font
    // handles held as given; a
    // negative count or nil
    // string raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No badge is drawn or
    // faked.
    let state = rt
        .wave2
        .bar_button_item_badges
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .bar_button_item_badges
                .insert(handle, BarButtonItemBadgeState::default());
            DispatchValue::Object(handle)
        }
        "stringValue" => {
            if state.has_string_value {
                DispatchValue::Text(state.string_value.clone())
            } else {
                DispatchValue::Object(0)
            }
        }
        "backgroundColor" => DispatchValue::Object(state.background_color),
        "setBackgroundColor:" => {
            rt.wave2
                .bar_button_item_badges
                .entry(handle)
                .or_insert_with(BarButtonItemBadgeState::default)
                .background_color = object_arg(args, 0);
            DispatchValue::Void
        }
        "foregroundColor" => DispatchValue::Object(state.foreground_color),
        "setForegroundColor:" => {
            rt.wave2
                .bar_button_item_badges
                .entry(handle)
                .or_insert_with(BarButtonItemBadgeState::default)
                .foreground_color = object_arg(args, 0);
            DispatchValue::Void
        }
        "font" => DispatchValue::Object(state.font),
        "setFont:" => {
            rt.wave2
                .bar_button_item_badges
                .entry(handle)
                .or_insert_with(BarButtonItemBadgeState::default)
                .font = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIBarButtonItemBadge: stringValue={:?} indicator={}>",
            if state.has_string_value {
                state.string_value.as_str()
            } else {
                ""
            },
            state.is_indicator
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn band_selection_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 206. Real
    // enabled flag, state,
    // selection rect, initial
    // modifier flags and handler
    // handles held as given; a
    // nil selection handler
    // raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No band selection is run
    // or faked.
    let state = rt
        .wave2
        .band_selection_interactions
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .band_selection_interactions
                .insert(handle, BandSelectionInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithSelectionHandler:" => {
            let handler = object_arg(args, 0);
            if handler == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIBandSelectionInteraction selection handler must not be nil".to_string(),
                )));
            }
            rt.wave2.band_selection_interactions.insert(
                handle,
                BandSelectionInteractionState {
                    selection_handler: handler,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "isEnabled" | "enabled" => dv_int(i64::from(state.enabled)),
        "setEnabled:" => {
            rt.wave2
                .band_selection_interactions
                .entry(handle)
                .or_insert_with(BandSelectionInteractionState::default)
                .enabled = bool_arg(args, 0);
            DispatchValue::Void
        }
        "state" => dv_int(state.state),
        "selectionRect" => DispatchValue::Rect(state.selection_rect),
        "initialModifierFlags" => dv_int(state.initial_modifier_flags),
        "selectionHandler" => DispatchValue::Object(state.selection_handler),
        "shouldBeginHandler" => DispatchValue::Object(state.should_begin_handler),
        "setShouldBeginHandler:" => {
            rt.wave2
                .band_selection_interactions
                .entry(handle)
                .or_insert_with(BandSelectionInteractionState::default)
                .should_begin_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIBandSelectionInteraction: enabled={} state={}>",
            state.enabled, state.state
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn arrangement_view_state_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 207. Real
    // hidden flag, split axis
    // and z index held as given;
    // an unknown split axis
    // raises
    // NSInvalidArgumentException
    // and the old value stays.
    // No view is arranged or
    // faked.
    let state = rt
        .wave2
        .arrangement_view_states
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .arrangement_view_states
                .insert(handle, ArrangementViewStateState::default());
            DispatchValue::Object(handle)
        }
        "hidden" | "isHidden" => dv_int(i64::from(state.hidden)),
        "setHidden:" => {
            rt.wave2
                .arrangement_view_states
                .entry(handle)
                .or_insert_with(ArrangementViewStateState::default)
                .hidden = bool_arg(args, 0);
            DispatchValue::Void
        }
        "splitAxis" => dv_int(state.split_axis),
        "setSplitAxis:" => {
            let axis = int_arg(args, 0);
            if !(0..=1).contains(&axis) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIArrangementViewState split axis is unknown".to_string(),
                )));
            }
            rt.wave2
                .arrangement_view_states
                .entry(handle)
                .or_insert_with(ArrangementViewStateState::default)
                .split_axis = axis;
            DispatchValue::Void
        }
        "zIndex" => dv_int(state.z_index),
        "setZIndex:" => {
            rt.wave2
                .arrangement_view_states
                .entry(handle)
                .or_insert_with(ArrangementViewStateState::default)
                .z_index = int_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIArrangementViewState: hidden={} splitAxis={} zIndex={}>",
            state.hidden, state.split_axis, state.z_index
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn calendar_selection_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 208. Real
    // update count held as
    // given; each
    // updateSelectableDates
    // adds one. No calendar
    // view is attached,
    // refreshed or faked.
    let state = rt
        .wave2
        .calendar_selections
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .calendar_selections
                .insert(handle, CalendarSelectionState::default());
            DispatchValue::Object(handle)
        }
        "updateSelectableDates" => {
            rt.wave2
                .calendar_selections
                .entry(handle)
                .or_insert_with(CalendarSelectionState::default)
                .update_count += 1;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICalendarSelection: updateCount={}>",
            state.update_count
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn calendar_view_decoration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 209. Real
    // kind, color, image, size
    // and custom view provider
    // handles held as given; a
    // nil image or provider or
    // an unknown size raises
    // NSInvalidArgumentException
    // and the old values stay.
    // Color may be nil on the
    // image form. No decoration
    // is drawn or faked.
    let state = rt
        .wave2
        .calendar_view_decorations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .calendar_view_decorations
                .insert(handle, CalendarViewDecorationState::default());
            DispatchValue::Object(handle)
        }
        "initWithImage:color:size:" => {
            let image = object_arg(args, 0);
            let size = int_arg(args, 2);
            if image == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration image must not be nil".to_string(),
                )));
            }
            if !(0..=2).contains(&size) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration size is unknown".to_string(),
                )));
            }
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 2,
                    color: object_arg(args, 1),
                    image,
                    size,
                    custom_view_provider: 0,
                },
            );
            DispatchValue::Object(handle)
        }
        "initWithCustomViewProvider:" => {
            let provider = object_arg(args, 0);
            if provider == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration custom view provider must not be nil".to_string(),
                )));
            }
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 3,
                    custom_view_provider: provider,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICalendarViewDecoration: kind={} color={} image={} size={} customViewProvider={}>",
            state.kind, state.color, state.image, state.size, state.custom_view_provider
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn canvas_feedback_generator_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 210. Real
    // prepare, alignment and
    // path counts and last
    // points held as given; a
    // non-finite point raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No haptic is played or
    // faked.
    let state = rt
        .wave2
        .canvas_feedback_generators
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .canvas_feedback_generators
                .insert(handle, CanvasFeedbackGeneratorState::default());
            DispatchValue::Object(handle)
        }
        "prepare" => {
            rt.wave2
                .canvas_feedback_generators
                .entry(handle)
                .or_insert_with(CanvasFeedbackGeneratorState::default)
                .prepare_count += 1;
            DispatchValue::Void
        }
        "alignmentOccurredAt:" | "pathCompletedAt:" => {
            let point = point_arg(args, 0);
            if !point.x.is_finite() || !point.y.is_finite() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICanvasFeedbackGenerator point must be finite".to_string(),
                )));
            }
            let entry = rt
                .wave2
                .canvas_feedback_generators
                .entry(handle)
                .or_insert_with(CanvasFeedbackGeneratorState::default);
            if selector == "alignmentOccurredAt:" {
                entry.alignment_count += 1;
                entry.alignment_x = point.x as f64;
                entry.alignment_y = point.y as f64;
            } else {
                entry.path_count += 1;
                entry.path_x = point.x as f64;
                entry.path_y = point.y as f64;
            }
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICanvasFeedbackGenerator: prepareCount={} alignmentCount={} alignmentX={} alignmentY={} pathCount={} pathX={} pathY={}>",
            state.prepare_count, state.alignment_count, state.alignment_x, state.alignment_y,
            state.path_count, state.path_x, state.path_y
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn cell_accessory_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 211. Real
    // displayed state, hidden
    // flag, reserved layout
    // width and tint color
    // handle held as given; an
    // unknown displayed state
    // or a reserved width that
    // is neither automatic (-1)
    // nor finite and
    // non-negative raises
    // NSInvalidArgumentException
    // and the old values stay.
    // Tint color may be nil.
    // No accessory is drawn,
    // laid out or faked.
    let state = rt
        .wave2
        .cell_accessories
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .cell_accessories
                .insert(handle, CellAccessoryState::default());
            DispatchValue::Object(handle)
        }
        "displayedState" => dv_int(state.displayed_state),
        "setDisplayedState:" => {
            let value = int_arg(args, 0);
            if !(0..=2).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICellAccessory displayedState is unknown".to_string(),
                )));
            }
            rt.wave2
                .cell_accessories
                .entry(handle)
                .or_insert_with(CellAccessoryState::default)
                .displayed_state = value;
            DispatchValue::Void
        }
        "isHidden" | "hidden" => dv_int(i64::from(state.hidden)),
        "setHidden:" => {
            rt.wave2
                .cell_accessories
                .entry(handle)
                .or_insert_with(CellAccessoryState::default)
                .hidden = bool_arg(args, 0);
            DispatchValue::Void
        }
        "reservedLayoutWidth" => DispatchValue::Double(state.reserved_layout_width),
        "setReservedLayoutWidth:" => {
            let value = float_arg(args, 0);
            if !value.is_finite() || (value < 0.0 && value != -1.0) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICellAccessory reservedLayoutWidth is invalid".to_string(),
                )));
            }
            rt.wave2
                .cell_accessories
                .entry(handle)
                .or_insert_with(CellAccessoryState::default)
                .reserved_layout_width = value;
            DispatchValue::Void
        }
        "tintColor" => DispatchValue::Object(state.tint_color),
        "setTintColor:" => {
            rt.wave2
                .cell_accessories
                .entry(handle)
                .or_insert_with(CellAccessoryState::default)
                .tint_color = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICellAccessory: displayedState={} hidden={} reservedLayoutWidth={} tintColor={}>",
            state.displayed_state, i64::from(state.hidden), state.reserved_layout_width, state.tint_color
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_layout_list_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 212. Real
    // appearance, separators,
    // color and separator
    // handles, header and
    // footer modes, header top
    // padding and swipe and
    // separator handler handles
    // held as given; an unknown
    // appearance or mode or an
    // invalid padding raises
    // NSInvalidArgumentException
    // and the old values stay.
    // Handles may be nil. No
    // list is laid out or
    // faked.
    let state = rt
        .wave2
        .collection_layout_list_configurations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    macro_rules! entry {
        () => {
            rt.wave2
                .collection_layout_list_configurations
                .entry(handle)
                .or_insert_with(CollectionLayoutListConfigurationState::default)
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .collection_layout_list_configurations
                .insert(handle, CollectionLayoutListConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "initWithAppearance:" => {
            let value = int_arg(args, 0);
            if !(0..=4).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutListConfiguration appearance is unknown".to_string(),
                )));
            }
            let mut fresh = CollectionLayoutListConfigurationState::default();
            fresh.appearance = value;
            rt.wave2
                .collection_layout_list_configurations
                .insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "appearance" => dv_int(state.appearance),
        "showsSeparators" => dv_int(i64::from(state.shows_separators)),
        "setShowsSeparators:" => {
            entry!().shows_separators = bool_arg(args, 0);
            DispatchValue::Void
        }
        "backgroundColor" => DispatchValue::Object(state.background_color),
        "setBackgroundColor:" => {
            entry!().background_color = object_arg(args, 0);
            DispatchValue::Void
        }
        "separatorConfiguration" => DispatchValue::Object(state.separator_configuration),
        "setSeparatorConfiguration:" => {
            entry!().separator_configuration = object_arg(args, 0);
            DispatchValue::Void
        }
        "headerMode" => dv_int(state.header_mode),
        "setHeaderMode:" => {
            let value = int_arg(args, 0);
            if !(0..=2).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutListConfiguration headerMode is unknown".to_string(),
                )));
            }
            entry!().header_mode = value;
            DispatchValue::Void
        }
        "footerMode" => dv_int(state.footer_mode),
        "setFooterMode:" => {
            let value = int_arg(args, 0);
            if !(0..=2).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutListConfiguration footerMode is unknown".to_string(),
                )));
            }
            entry!().footer_mode = value;
            DispatchValue::Void
        }
        "headerTopPadding" => DispatchValue::Double(state.header_top_padding),
        "setHeaderTopPadding:" => {
            let value = float_arg(args, 0);
            if !value.is_finite() || value < 0.0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutListConfiguration headerTopPadding is invalid".to_string(),
                )));
            }
            entry!().header_top_padding = value;
            DispatchValue::Void
        }
        "leadingSwipeActionsConfigurationProvider" => {
            DispatchValue::Object(state.leading_swipe_provider)
        }
        "setLeadingSwipeActionsConfigurationProvider:" => {
            entry!().leading_swipe_provider = object_arg(args, 0);
            DispatchValue::Void
        }
        "trailingSwipeActionsConfigurationProvider" => {
            DispatchValue::Object(state.trailing_swipe_provider)
        }
        "setTrailingSwipeActionsConfigurationProvider:" => {
            entry!().trailing_swipe_provider = object_arg(args, 0);
            DispatchValue::Void
        }
        "itemSeparatorHandler" => DispatchValue::Object(state.item_separator_handler),
        "setItemSeparatorHandler:" => {
            entry!().item_separator_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionLayoutListConfiguration: appearance={} showsSeparators={} backgroundColor={} separatorConfiguration={} headerMode={} footerMode={} headerTopPadding={} leadingSwipeProvider={} trailingSwipeProvider={} itemSeparatorHandler={}>",
            state.appearance, i64::from(state.shows_separators), state.background_color,
            state.separator_configuration, state.header_mode, state.footer_mode,
            state.header_top_padding, state.leading_swipe_provider,
            state.trailing_swipe_provider, state.item_separator_handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn orthogonal_scrolling_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 213. Real
    // bounce and deceleration
    // rate held as given; an
    // unknown bounce or rate
    // raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No section is scrolled
    // or faked.
    let state = rt
        .wave2
        .orthogonal_scrolling_properties
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .orthogonal_scrolling_properties
                .insert(handle, OrthogonalScrollingPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "initWithBounce:decelerationRate:" => {
            let bounce = int_arg(args, 0);
            let rate = int_arg(args, 1);
            if !(0..=2).contains(&bounce) || !(0..=2).contains(&rate) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutSectionOrthogonalScrollingProperties bounce or decelerationRate is unknown".to_string(),
                )));
            }
            rt.wave2.orthogonal_scrolling_properties.insert(
                handle,
                OrthogonalScrollingPropertiesState {
                    bounce,
                    deceleration_rate: rate,
                },
            );
            DispatchValue::Object(handle)
        }
        "bounce" => dv_int(state.bounce),
        "setBounce:" => {
            let value = int_arg(args, 0);
            if !(0..=2).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutSectionOrthogonalScrollingProperties bounce is unknown".to_string(),
                )));
            }
            rt.wave2
                .orthogonal_scrolling_properties
                .entry(handle)
                .or_insert_with(OrthogonalScrollingPropertiesState::default)
                .bounce = value;
            DispatchValue::Void
        }
        "decelerationRate" => dv_int(state.deceleration_rate),
        "setDecelerationRate:" => {
            let value = int_arg(args, 0);
            if !(0..=2).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionLayoutSectionOrthogonalScrollingProperties decelerationRate is unknown".to_string(),
                )));
            }
            rt.wave2
                .orthogonal_scrolling_properties
                .entry(handle)
                .or_insert_with(OrthogonalScrollingPropertiesState::default)
                .deceleration_rate = value;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionLayoutSectionOrthogonalScrollingProperties: bounce={} decelerationRate={}>",
            state.bounce, state.deceleration_rate
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_cell_registration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 214. Real
    // cell class or nib and
    // configuration handler
    // handles held as given;
    // a nil class, nib or
    // handler in the factory
    // forms raises
    // NSInvalidArgumentException
    // (see dispatch_class) and
    // no registration is made.
    // No cell is registered,
    // dequeued or faked.
    let state = rt
        .wave2
        .collection_view_cell_registrations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .collection_view_cell_registrations
                .insert(handle, CollectionViewCellRegistrationState::default());
            DispatchValue::Object(handle)
        }
        "cellClass" => DispatchValue::Object(state.cell_class),
        "cellNib" => DispatchValue::Object(state.cell_nib),
        "configurationHandler" => DispatchValue::Object(state.configuration_handler),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewCellRegistration: cellClass={} cellNib={} configurationHandler={}>",
            state.cell_class, state.cell_nib, state.configuration_handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn compositional_layout_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 215. Real
    // scroll direction, inter
    // section spacing, content
    // insets reference and
    // boundary supplementary
    // item handles held as
    // given; an unknown
    // direction or reference
    // or an invalid spacing
    // raises
    // NSInvalidArgumentException
    // and the old values stay.
    // No layout is computed
    // or faked.
    let state = rt
        .wave2
        .compositional_layout_configurations
        .get(&handle)
        .cloned()
        .unwrap_or_default();
    macro_rules! entry {
        () => {
            rt.wave2
                .compositional_layout_configurations
                .entry(handle)
                .or_insert_with(CompositionalLayoutConfigurationState::default)
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2
                .compositional_layout_configurations
                .insert(handle, CompositionalLayoutConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "scrollDirection" => dv_int(state.scroll_direction),
        "setScrollDirection:" => {
            let value = int_arg(args, 0);
            if !(0..=1).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewCompositionalLayoutConfiguration scrollDirection is unknown".to_string(),
                )));
            }
            entry!().scroll_direction = value;
            DispatchValue::Void
        }
        "interSectionSpacing" => DispatchValue::Double(state.inter_section_spacing),
        "setInterSectionSpacing:" => {
            let value = float_arg(args, 0);
            if !value.is_finite() || value < 0.0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewCompositionalLayoutConfiguration interSectionSpacing is invalid".to_string(),
                )));
            }
            entry!().inter_section_spacing = value;
            DispatchValue::Void
        }
        "contentInsetsReference" => dv_int(state.content_insets_reference),
        "setContentInsetsReference:" => {
            let value = int_arg(args, 0);
            if !(0..=4).contains(&value) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewCompositionalLayoutConfiguration contentInsetsReference is unknown".to_string(),
                )));
            }
            entry!().content_insets_reference = value;
            DispatchValue::Void
        }
        "boundarySupplementaryItems" => {
            DispatchValue::Objects(state.boundary_supplementary_items.clone())
        }
        "setBoundarySupplementaryItems:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(items)) => items.clone(),
                Some(DispatchArg::Object(0)) | None => Vec::new(),
                Some(DispatchArg::Object(item)) => vec![*item],
                Some(DispatchArg::Guest(item)) => vec![*item],
                _ => Vec::new(),
            };
            entry!().boundary_supplementary_items = items;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewCompositionalLayoutConfiguration: scrollDirection={} interSectionSpacing={} contentInsetsReference={} boundarySupplementaryItems={:?}>",
            state.scroll_direction, state.inter_section_spacing,
            state.content_insets_reference, state.boundary_supplementary_items
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn diffable_data_source_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg], reference: bool) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 216+217.
    // Real collection view,
    // provider, handler and
    // applied snapshot handles
    // held as given; nil
    // collection view, cell
    // provider, snapshot or
    // section raises
    // NSInvalidArgumentException
    // and old values stay. No
    // cell is provided, no diff
    // computed, no reload or
    // completion faked, so
    // identifier lookups find
    // nothing (nil / NSNotFound).
    let class_name = if reference {
        "UICollectionViewDiffableDataSourceReference"
    } else {
        "UICollectionViewDiffableDataSource"
    };
    let state = if reference {
        rt.wave2.diffable_data_source_references.get(&handle).cloned()
    } else {
        rt.wave2.diffable_data_sources.get(&handle).cloned()
    }
    .unwrap_or_default();
    macro_rules! entry {
        () => {
            if reference {
                rt.wave2.diffable_data_source_references.entry(handle).or_insert_with(DiffableDataSourceState::default)
            } else {
                rt.wave2.diffable_data_sources.entry(handle).or_insert_with(DiffableDataSourceState::default)
            }
        };
    }
    macro_rules! invalid {
        ($msg:expr) => {
            return Some(Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {} {}",
                class_name, $msg
            ))))
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" if !reference => {
            entry!().clone_from(&DiffableDataSourceState::default());
            DispatchValue::Object(handle)
        }
        "initWithCollectionView:cellProvider:" => {
            let collection_view = object_arg(args, 0);
            let cell_provider = object_arg(args, 1);
            if collection_view == 0 || cell_provider == 0 {
                invalid!("collection view and cell provider must not be nil");
            }
            entry!().clone_from(&DiffableDataSourceState {
                collection_view,
                cell_provider,
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "collectionView" => DispatchValue::Object(state.collection_view),
        "cellProvider" => DispatchValue::Object(state.cell_provider),
        "supplementaryViewProvider" => DispatchValue::Object(state.supplementary_view_provider),
        "setSupplementaryViewProvider:" if !reference => {
            entry!().supplementary_view_provider = object_arg(args, 0);
            DispatchValue::Void
        }
        "reorderingHandlers" => DispatchValue::Object(state.reordering_handlers),
        "setReorderingHandlers:" if !reference => {
            entry!().reordering_handlers = object_arg(args, 0);
            DispatchValue::Void
        }
        "sectionSnapshotHandlers" => DispatchValue::Object(state.section_snapshot_handlers),
        "setSectionSnapshotHandlers:" if !reference => {
            entry!().section_snapshot_handlers = object_arg(args, 0);
            DispatchValue::Void
        }
        "applySnapshot:animatingDifferences:"
        | "applySnapshot:animatingDifferences:completion:"
        | "applySnapshotUsingReloadData:"
        | "applySnapshotUsingReloadData:completion:" => {
            let snapshot = object_arg(args, 0);
            if snapshot == 0 {
                invalid!("snapshot must not be nil");
            }
            let e = entry!();
            e.snapshot = snapshot;
            e.animating_differences = selector.contains("animatingDifferences") && int_arg(args, 1) != 0;
            DispatchValue::Void
        }
        "applySnapshot:toSection:animatingDifferences:"
        | "applySnapshot:toSection:animatingDifferences:completion:" => {
            let snapshot = object_arg(args, 0);
            let section = object_arg(args, 1);
            if snapshot == 0 || section == 0 {
                invalid!("snapshot and section must not be nil");
            }
            let e = entry!();
            e.section_snapshot = snapshot;
            e.section_snapshot_section = section;
            e.animating_differences = int_arg(args, 2) != 0;
            DispatchValue::Void
        }
        "snapshot" => DispatchValue::Object(state.snapshot),
        "snapshotForSection:" => {
            let section = object_arg(args, 0);
            if section == 0 {
                invalid!("section must not be nil");
            }
            DispatchValue::Object(if section == state.section_snapshot_section {
                state.section_snapshot
            } else {
                0
            })
        }
        "indexForSectionIdentifier:" => {
            if object_arg(args, 0) == 0 {
                invalid!("section identifier must not be nil");
            }
            dv_int(i64::MAX)
        }
        "indexPathForItemIdentifier:" => {
            if object_arg(args, 0) == 0 {
                invalid!("item identifier must not be nil");
            }
            DispatchValue::Object(0)
        }
        "itemIdentifierForIndexPath:" if !reference => {
            if object_arg(args, 0) == 0 {
                invalid!("index path must not be nil");
            }
            DispatchValue::Object(0)
        }
        "itemIdentifierFor:" if reference => {
            if object_arg(args, 0) == 0 {
                invalid!("index path must not be nil");
            }
            DispatchValue::Object(0)
        }
        "sectionIdentifierForIndex:" if !reference => {
            if int_arg(args, 0) < 0 {
                invalid!("section index must not be negative");
            }
            DispatchValue::Object(0)
        }
        "sectionIdentifierFor:" if reference => {
            if int_arg(args, 0) < 0 {
                invalid!("section index must not be negative");
            }
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<{}: collectionView={} cellProvider={} snapshot={}>",
            class_name, state.collection_view, state.cell_provider, state.snapshot
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn diffable_handlers_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg], section: bool) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 218+219.
    // Real handler block handles
    // held as given, settable
    // back to nil; no handler is
    // invoked and no reorder,
    // expand or collapse faked.
    let class_name = if section {
        "UICollectionViewDiffableDataSourceSectionSnapshotHandlers"
    } else {
        "UICollectionViewDiffableDataSourceReorderingHandlers"
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            if section {
                rt.wave2.diffable_section_snapshot_handlers.insert(handle, SectionSnapshotHandlersState::default());
            } else {
                rt.wave2.diffable_reordering_handlers.insert(handle, ReorderingHandlersState::default());
            }
            DispatchValue::Object(handle)
        }
        "canReorderItemHandler" if !section => DispatchValue::Object(
            rt.wave2.diffable_reordering_handlers.get(&handle).map_or(0, |s| s.can_reorder_item_handler),
        ),
        "setCanReorderItemHandler:" if !section => {
            rt.wave2.diffable_reordering_handlers.entry(handle).or_default().can_reorder_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "willReorderHandler" if !section => DispatchValue::Object(
            rt.wave2.diffable_reordering_handlers.get(&handle).map_or(0, |s| s.will_reorder_handler),
        ),
        "setWillReorderHandler:" if !section => {
            rt.wave2.diffable_reordering_handlers.entry(handle).or_default().will_reorder_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "didReorderHandler" if !section => DispatchValue::Object(
            rt.wave2.diffable_reordering_handlers.get(&handle).map_or(0, |s| s.did_reorder_handler),
        ),
        "setDidReorderHandler:" if !section => {
            rt.wave2.diffable_reordering_handlers.entry(handle).or_default().did_reorder_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "shouldExpandItemHandler" if section => DispatchValue::Object(
            rt.wave2.diffable_section_snapshot_handlers.get(&handle).map_or(0, |s| s.should_expand_item_handler),
        ),
        "setShouldExpandItemHandler:" if section => {
            rt.wave2.diffable_section_snapshot_handlers.entry(handle).or_default().should_expand_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "shouldCollapseItemHandler" if section => DispatchValue::Object(
            rt.wave2.diffable_section_snapshot_handlers.get(&handle).map_or(0, |s| s.should_collapse_item_handler),
        ),
        "setShouldCollapseItemHandler:" if section => {
            rt.wave2.diffable_section_snapshot_handlers.entry(handle).or_default().should_collapse_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "snapshotForExpandingParentItemHandler" if section => DispatchValue::Object(
            rt.wave2.diffable_section_snapshot_handlers.get(&handle).map_or(0, |s| s.snapshot_for_expanding_parent_item_handler),
        ),
        "setSnapshotForExpandingParentItemHandler:" if section => {
            rt.wave2.diffable_section_snapshot_handlers.entry(handle).or_default().snapshot_for_expanding_parent_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "willExpandItemHandler" if section => DispatchValue::Object(
            rt.wave2.diffable_section_snapshot_handlers.get(&handle).map_or(0, |s| s.will_expand_item_handler),
        ),
        "setWillExpandItemHandler:" if section => {
            rt.wave2.diffable_section_snapshot_handlers.entry(handle).or_default().will_expand_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "willCollapseItemHandler" if section => DispatchValue::Object(
            rt.wave2.diffable_section_snapshot_handlers.get(&handle).map_or(0, |s| s.will_collapse_item_handler),
        ),
        "setWillCollapseItemHandler:" if section => {
            rt.wave2.diffable_section_snapshot_handlers.entry(handle).or_default().will_collapse_item_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!("<{class_name}>")),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_placeholder_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 220. Real
    // insertion index path and
    // reuse identifier held as
    // given; nil index path or
    // empty reuse identifier in
    // the designated init raises
    // NSInvalidArgumentException
    // and old values stay. Cell
    // update handler settable
    // back to nil, never invoked.
    let state = rt.wave2.collection_view_placeholders.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_placeholders.insert(handle, CollectionViewPlaceholderState::default());
            DispatchValue::Object(handle)
        }
        "initWithInsertionIndexPath:reuseIdentifier:" => {
            let index_path = object_arg(args, 0);
            let reuse = text_arg(args, 1);
            if index_path == 0 || reuse.is_empty() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewPlaceholder insertion index path and reuse identifier must not be nil".to_string(),
                )));
            }
            rt.wave2.collection_view_placeholders.insert(handle, CollectionViewPlaceholderState {
                insertion_index_path: index_path,
                reuse_identifier: reuse,
                cell_update_handler: 0,
            });
            DispatchValue::Object(handle)
        }
        "cellUpdateHandler" => DispatchValue::Object(state.cell_update_handler),
        "setCellUpdateHandler:" => {
            rt.wave2.collection_view_placeholders.entry(handle).or_default().cell_update_handler = object_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewPlaceholder: insertionIndexPath={} reuseIdentifier={} cellUpdateHandler={}>",
            state.insertion_index_path, state.reuse_identifier, state.cell_update_handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_supplementary_registration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 221. Real
    // supplementary class or
    // nib, element kind and
    // handler held as given;
    // nil parts in the factory
    // forms raise
    // NSInvalidArgumentException
    // (see dispatch_class). No
    // view registered or faked.
    let state = rt.wave2.collection_view_supplementary_registrations.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_supplementary_registrations.insert(handle, CollectionViewSupplementaryRegistrationState::default());
            DispatchValue::Object(handle)
        }
        "supplementaryClass" => DispatchValue::Object(state.supplementary_class),
        "supplementaryNib" => DispatchValue::Object(state.supplementary_nib),
        "elementKind" => DispatchValue::Text(state.element_kind.clone()),
        "configurationHandler" => DispatchValue::Object(state.configuration_handler),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewSupplementaryRegistration: supplementaryClass={} supplementaryNib={} elementKind={} configurationHandler={}>",
            state.supplementary_class, state.supplementary_nib, state.element_kind, state.configuration_handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_update_item_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 222. Real
    // update action and
    // before/after index paths
    // held as given. Action
    // must be insert/delete/
    // reload/move/none (0-4)
    // with the index path that
    // action needs, else
    // NSInvalidArgumentException
    // and old values stay. No
    // layout update performed.
    let state = rt.wave2.collection_view_update_items.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_update_items.insert(handle, CollectionViewUpdateItemState::default());
            DispatchValue::Object(handle)
        }
        "initWithAction:forIndexPathBeforeUpdate:forIndexPathAfterUpdate:" => {
            let action = int_arg(args, 0);
            let before = object_arg(args, 1);
            let after = object_arg(args, 2);
            let shape_ok = match action {
                0 => after != 0,
                1 | 2 => before != 0,
                3 => before != 0 && after != 0,
                4 => true,
                _ => false,
            };
            if !shape_ok {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewUpdateItem action must be 0-4 with the index path that action needs".to_string(),
                )));
            }
            rt.wave2.collection_view_update_items.insert(handle, CollectionViewUpdateItemState {
                update_action: action,
                index_path_before_update: before,
                index_path_after_update: after,
            });
            DispatchValue::Object(handle)
        }
        "updateAction" => dv_int(state.update_action),
        "indexPathBeforeUpdate" => DispatchValue::Object(state.index_path_before_update),
        "indexPathAfterUpdate" => DispatchValue::Object(state.index_path_after_update),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewUpdateItem: updateAction={} indexPathBeforeUpdate={} indexPathAfterUpdate={}>",
            state.update_action, state.index_path_before_update, state.index_path_after_update
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_drop_placeholder_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 223. Real
    // preview parameters
    // provider held as given,
    // settable back to nil,
    // never invoked. Nil index
    // path or empty reuse
    // identifier in the
    // designated init raises
    // NSInvalidArgumentException
    // and old values stay;
    // inherited placeholder
    // selectors delegate to the
    // placeholder dispatch.
    let state = rt.wave2.collection_view_drop_placeholders.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_drop_placeholders.insert(handle, CollectionViewDropPlaceholderState::default());
            rt.wave2.collection_view_placeholders.insert(handle, CollectionViewPlaceholderState::default());
            DispatchValue::Object(handle)
        }
        "initWithInsertionIndexPath:reuseIdentifier:previewParametersProvider:" => {
            let index_path = object_arg(args, 0);
            let reuse = text_arg(args, 1);
            let provider = object_arg(args, 2);
            if index_path == 0 || reuse.is_empty() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewDropPlaceholder insertion index path and reuse identifier must not be nil".to_string(),
                )));
            }
            rt.wave2.collection_view_placeholders.insert(handle, CollectionViewPlaceholderState {
                insertion_index_path: index_path,
                reuse_identifier: reuse,
                cell_update_handler: 0,
            });
            rt.wave2.collection_view_drop_placeholders.insert(handle, CollectionViewDropPlaceholderState {
                preview_parameters_provider: provider,
            });
            DispatchValue::Object(handle)
        }
        "previewParametersProvider" => DispatchValue::Object(state.preview_parameters_provider),
        "setPreviewParametersProvider:" => {
            rt.wave2.collection_view_drop_placeholders.entry(handle).or_default().preview_parameters_provider = object_arg(args, 0);
            DispatchValue::Void
        }
        "description" => {
            let ph = rt.wave2.collection_view_placeholders.get(&handle).cloned().unwrap_or_default();
            DispatchValue::Text(format!(
                "<UICollectionViewDropPlaceholder: insertionIndexPath={} reuseIdentifier={} previewParametersProvider={}>",
                ph.insertion_index_path, ph.reuse_identifier, state.preview_parameters_provider
            ))
        }
        _ => return collection_view_placeholder_dispatch(rt, handle, selector, args),
    };
    Some(Ok(result))
}

fn collection_view_drop_proposal_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 224. Real
    // operation/intent held as
    // given; operation must be
    // cancel/forbidden/copy/move
    // (0-3) and intent
    // unspecified/insertAt/
    // insertInto/automatic (0-3),
    // else NSInvalidArgumentException
    // and old values stay.
    // Inherited precise and
    // prefersFullSizePreview
    // settable. No drop performed.
    let state = rt.wave2.collection_view_drop_proposals.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_drop_proposals.insert(handle, CollectionViewDropProposalState::default());
            DispatchValue::Object(handle)
        }
        "initWithOperation:" | "initWithDropOperation:" | "initWithOperation:intent:" | "initWithDropOperation:intent:" => {
            let operation = int_arg(args, 0);
            let intent = if selector.contains("intent:") { int_arg(args, 1) } else { 0 };
            if !(0..=3).contains(&operation) || !(0..=3).contains(&intent) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewDropProposal operation and intent must be 0-3".to_string(),
                )));
            }
            rt.wave2.collection_view_drop_proposals.insert(handle, CollectionViewDropProposalState {
                operation,
                intent,
                precise: false,
                prefers_full_size_preview: false,
            });
            DispatchValue::Object(handle)
        }
        "operation" => dv_int(state.operation),
        "intent" => dv_int(state.intent),
        "isPrecise" | "precise" => dv_int(i64::from(state.precise)),
        "setPrecise:" => {
            rt.wave2.collection_view_drop_proposals.entry(handle).or_default().precise = bool_arg(args, 0);
            DispatchValue::Void
        }
        "prefersFullSizePreview" => dv_int(i64::from(state.prefers_full_size_preview)),
        "setPrefersFullSizePreview:" => {
            rt.wave2.collection_view_drop_proposals.entry(handle).or_default().prefers_full_size_preview = bool_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewDropProposal: operation={} intent={} precise={} prefersFullSizePreview={}>",
            state.operation, state.intent, i64::from(state.precise), i64::from(state.prefers_full_size_preview)
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn flow_layout_invalidation_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 225. Real
    // flow flags and inherited
    // invalidation state held as
    // given. Nil/empty kind or
    // index paths and non-finite
    // adjustments raise
    // NSInvalidArgumentException
    // and old values stay. No
    // layout invalidation or
    // delegate metrics recomputed
    // or faked here.
    let state = rt.wave2.flow_layout_invalidation_contexts.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.flow_layout_invalidation_contexts.insert(handle, FlowLayoutInvalidationContextState::default());
            DispatchValue::Object(handle)
        }
        "invalidateFlowLayoutAttributes" => dv_int(i64::from(state.invalidate_flow_layout_attributes)),
        "setInvalidateFlowLayoutAttributes:" => {
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().invalidate_flow_layout_attributes = bool_arg(args, 0);
            DispatchValue::Void
        }
        "invalidateFlowLayoutDelegateMetrics" => dv_int(i64::from(state.invalidate_flow_layout_delegate_metrics)),
        "setInvalidateFlowLayoutDelegateMetrics:" => {
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().invalidate_flow_layout_delegate_metrics = bool_arg(args, 0);
            DispatchValue::Void
        }
        "invalidateEverything" => dv_int(i64::from(state.invalidate_everything)),
        "setInvalidateEverything:" => {
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().invalidate_everything = bool_arg(args, 0);
            DispatchValue::Void
        }
        "invalidateDataSourceCounts" => dv_int(i64::from(state.invalidate_data_source_counts)),
        "setInvalidateDataSourceCounts:" => {
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().invalidate_data_source_counts = bool_arg(args, 0);
            DispatchValue::Void
        }
        "contentOffsetAdjustment" => DispatchValue::Point(state.content_offset_adjustment),
        "setContentOffsetAdjustment:" => {
            let point = point_arg(args, 0);
            if !point.x.is_finite() || !point.y.is_finite() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: contentOffsetAdjustment must be finite".to_string(),
                )));
            }
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().content_offset_adjustment = point;
            DispatchValue::Void
        }
        "contentSizeAdjustment" => DispatchValue::Size(state.content_size_adjustment),
        "setContentSizeAdjustment:" => {
            let size = match args.first() {
                Some(DispatchArg::Size(s)) => *s,
                _ => CGSize::new(0.0, 0.0),
            };
            if !size.width.is_finite() || !size.height.is_finite() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: contentSizeAdjustment must be finite".to_string(),
                )));
            }
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().content_size_adjustment = size;
            DispatchValue::Void
        }
        "invalidateItemsAtIndexPaths:" => {
            let paths = objects_arg(args, 0);
            if paths.is_empty() || paths.contains(&0) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: invalidateItemsAtIndexPaths: index paths must not be nil".to_string(),
                )));
            }
            rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default().invalidated_items.extend(paths);
            DispatchValue::Void
        }
        "invalidateSupplementaryElementsOfKind:atIndexPaths:" | "invalidateDecorationElementsOfKind:atIndexPaths:" => {
            let kind = text_arg(args, 0);
            let paths = objects_arg(args, 1);
            if kind.is_empty() || paths.is_empty() || paths.contains(&0) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: element kind and index paths must not be nil".to_string(),
                )));
            }
            let entry = rt.wave2.flow_layout_invalidation_contexts.entry(handle).or_default();
            if selector.contains("Supplementary") {
                entry.invalidated_supplementary.extend(paths.into_iter().map(|p| (kind.clone(), p)));
            } else {
                entry.invalidated_decoration.extend(paths.into_iter().map(|p| (kind.clone(), p)));
            }
            DispatchValue::Void
        }
        "invalidatedItemIndexPaths" => {
            if state.invalidated_items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.invalidated_items.clone()) }
        }
        "invalidatedSupplementaryIndexPaths" => {
            let paths: Vec<u64> = state.invalidated_supplementary.iter().map(|(_, p)| *p).collect();
            if paths.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(paths) }
        }
        "invalidatedDecorationIndexPaths" => {
            let paths: Vec<u64> = state.invalidated_decoration.iter().map(|(_, p)| *p).collect();
            if paths.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(paths) }
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewFlowLayoutInvalidationContext: invalidateFlowLayoutAttributes={} invalidateFlowLayoutDelegateMetrics={} invalidateEverything={} invalidatedItems={}>",
            i64::from(state.invalidate_flow_layout_attributes),
            i64::from(state.invalidate_flow_layout_delegate_metrics),
            i64::from(state.invalidate_everything),
            state.invalidated_items.len()
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_focus_update_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 226. Real
    // previously/next focused
    // index paths and views held
    // as given, nil allowed.
    // Focus heading must be
    // none/up/down/left/right/
    // next/previous (0-6), else
    // NSInvalidArgumentException
    // and old value stays. No
    // focus update performed.
    let state = rt.wave2.collection_view_focus_update_contexts.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_focus_update_contexts.insert(handle, CollectionViewFocusUpdateContextState::default());
            DispatchValue::Object(handle)
        }
        "previouslyFocusedIndexPath" => DispatchValue::Object(state.previously_focused_index_path),
        "setPreviouslyFocusedIndexPath:" => {
            rt.wave2.collection_view_focus_update_contexts.entry(handle).or_default().previously_focused_index_path = object_arg(args, 0);
            DispatchValue::Void
        }
        "nextFocusedIndexPath" => DispatchValue::Object(state.next_focused_index_path),
        "setNextFocusedIndexPath:" => {
            rt.wave2.collection_view_focus_update_contexts.entry(handle).or_default().next_focused_index_path = object_arg(args, 0);
            DispatchValue::Void
        }
        "previouslyFocusedView" => DispatchValue::Object(state.previously_focused_view),
        "setPreviouslyFocusedView:" => {
            rt.wave2.collection_view_focus_update_contexts.entry(handle).or_default().previously_focused_view = object_arg(args, 0);
            DispatchValue::Void
        }
        "nextFocusedView" => DispatchValue::Object(state.next_focused_view),
        "setNextFocusedView:" => {
            rt.wave2.collection_view_focus_update_contexts.entry(handle).or_default().next_focused_view = object_arg(args, 0);
            DispatchValue::Void
        }
        "focusHeading" => dv_int(state.focus_heading),
        "setFocusHeading:" => {
            let heading = int_arg(args, 0);
            if !(0..=6).contains(&heading) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewFocusUpdateContext focusHeading must be 0-6".to_string(),
                )));
            }
            rt.wave2.collection_view_focus_update_contexts.entry(handle).or_default().focus_heading = heading;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewFocusUpdateContext: previouslyFocusedIndexPath={} nextFocusedIndexPath={} focusHeading={}>",
            state.previously_focused_index_path, state.next_focused_index_path, state.focus_heading
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_list_cell_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 227. Real
    // accessories, content
    // configuration and separator
    // guide handles, indentation
    // level/width and
    // indentsAccessories held as
    // given. Nil accessories,
    // negative level and negative
    // or non-finite width raise
    // NSInvalidArgumentException
    // and old values stay. No list
    // layout performed or faked.
    let state = rt.wave2.collection_view_list_cells.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" | "initWithFrame:" => {
            rt.wave2.collection_view_list_cells.insert(handle, CollectionViewListCellState::default());
            DispatchValue::Object(handle)
        }
        "accessories" => {
            if state.accessories.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.accessories.clone()) }
        }
        "setAccessories:" => {
            let accessories = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewListCell accessories must not be nil".to_string(),
                ))),
            };
            if accessories.contains(&0) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewListCell accessories must not contain nil".to_string(),
                )));
            }
            rt.wave2.collection_view_list_cells.entry(handle).or_default().accessories = accessories;
            DispatchValue::Void
        }
        "defaultContentConfiguration" => DispatchValue::Object(state.default_content_configuration),
        "setDefaultContentConfiguration:" => {
            rt.wave2.collection_view_list_cells.entry(handle).or_default().default_content_configuration = object_arg(args, 0);
            DispatchValue::Void
        }
        "separatorLayoutGuide" => DispatchValue::Object(state.separator_layout_guide),
        "setSeparatorLayoutGuide:" => {
            rt.wave2.collection_view_list_cells.entry(handle).or_default().separator_layout_guide = object_arg(args, 0);
            DispatchValue::Void
        }
        "indentationLevel" => dv_int(state.indentation_level),
        "setIndentationLevel:" => {
            let level = int_arg(args, 0);
            if level < 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewListCell indentationLevel must not be negative".to_string(),
                )));
            }
            rt.wave2.collection_view_list_cells.entry(handle).or_default().indentation_level = level;
            DispatchValue::Void
        }
        "indentationWidth" => DispatchValue::Double(state.indentation_width),
        "setIndentationWidth:" => {
            let width = float_arg(args, 0);
            if !width.is_finite() || width < 0.0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewListCell indentationWidth must be finite and not negative".to_string(),
                )));
            }
            rt.wave2.collection_view_list_cells.entry(handle).or_default().indentation_width = width;
            DispatchValue::Void
        }
        "indentsAccessories" => dv_int(i64::from(state.indents_accessories)),
        "setIndentsAccessories:" => {
            rt.wave2.collection_view_list_cells.entry(handle).or_default().indents_accessories = bool_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewListCell: accessories={} indentationLevel={} indentationWidth={} indentsAccessories={}>",
            state.accessories.len(), state.indentation_level, state.indentation_width,
            i64::from(state.indents_accessories)
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collection_view_transition_layout_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 228. Real
    // current/next layout handles,
    // transition progress and
    // animated key values held as
    // given. Nil layouts, progress
    // outside finite 0-1, non-finite
    // animated value and nil key
    // raise NSInvalidArgumentException
    // and old values stay. No layout
    // transition performed or faked.
    let state = rt.wave2.collection_view_transition_layouts.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collection_view_transition_layouts.insert(handle, CollectionViewTransitionLayoutState::default());
            DispatchValue::Object(handle)
        }
        "initWithCurrentLayout:nextLayout:" => {
            let current = object_arg(args, 0);
            let next = object_arg(args, 1);
            if current == 0 || next == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewTransitionLayout layouts must not be nil".to_string(),
                )));
            }
            rt.wave2.collection_view_transition_layouts.insert(handle, CollectionViewTransitionLayoutState {
                current_layout: current,
                next_layout: next,
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "currentLayout" => DispatchValue::Object(state.current_layout),
        "nextLayout" => DispatchValue::Object(state.next_layout),
        "transitionProgress" => DispatchValue::Double(state.transition_progress),
        "setTransitionProgress:" => {
            let progress = float_arg(args, 0);
            if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewTransitionLayout transitionProgress must be finite 0-1".to_string(),
                )));
            }
            rt.wave2.collection_view_transition_layouts.entry(handle).or_default().transition_progress = progress;
            DispatchValue::Void
        }
        "updateValue:forAnimatedKey:" => {
            let value = float_arg(args, 0);
            let key = object_arg(args, 1);
            if !value.is_finite() || key == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewTransitionLayout animated value must be finite with a non-nil key".to_string(),
                )));
            }
            let entry = rt.wave2.collection_view_transition_layouts.entry(handle).or_default();
            if let Some(pair) = entry.animated_values.iter_mut().find(|(k, _)| *k == key) {
                pair.1 = value;
            } else {
                entry.animated_values.push((key, value));
            }
            DispatchValue::Void
        }
        "valueForAnimatedKey:" => {
            let key = object_arg(args, 0);
            if key == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewTransitionLayout animated key must not be nil".to_string(),
                )));
            }
            let value = state.animated_values.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(0.0);
            DispatchValue::Double(value)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollectionViewTransitionLayout: currentLayout={} nextLayout={} transitionProgress={}>",
            state.current_layout, state.next_layout, state.transition_progress
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn collision_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 229. Real item
    // and boundary handles, collision
    // mode, delegate and reference
    // bounds translation held as
    // given. Nil item/identifier/path,
    // non-finite boundary points or
    // insets and mode outside 0-3
    // raise NSInvalidArgumentException
    // and old values stay. Re-adding
    // a boundary identifier replaces
    // it. No collision physics
    // performed or faked.
    let state = rt.wave2.collision_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UICollisionBehavior {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.collision_behaviors.insert(handle, CollisionBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "initWithItems:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return invalid("items must not be nil"),
            };
            if items.contains(&0) {
                return invalid("items must not contain nil");
            }
            let mut fresh = CollisionBehaviorState::default();
            fresh.items = items;
            rt.wave2.collision_behaviors.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "addItem:" => {
            let item = object_arg(args, 0);
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.collision_behaviors.entry(handle).or_default();
            if !entry.items.contains(&item) {
                entry.items.push(item);
            }
            DispatchValue::Void
        }
        "removeItem:" => {
            let item = object_arg(args, 0);
            rt.wave2.collision_behaviors.entry(handle).or_default().items.retain(|i| *i != item);
            DispatchValue::Void
        }
        "collisionMode" => dv_int(state.collision_mode),
        "setCollisionMode:" => {
            let mode = int_arg(args, 0);
            if !(0..=3).contains(&mode) {
                return invalid("collisionMode must be 0-3");
            }
            rt.wave2.collision_behaviors.entry(handle).or_default().collision_mode = mode;
            DispatchValue::Void
        }
        "collisionDelegate" => DispatchValue::Object(state.collision_delegate),
        "setCollisionDelegate:" => {
            rt.wave2.collision_behaviors.entry(handle).or_default().collision_delegate = object_arg(args, 0);
            DispatchValue::Void
        }
        "translatesReferenceBoundsIntoBoundary" => dv_int(i64::from(state.translates_reference_bounds)),
        "setTranslatesReferenceBoundsIntoBoundary:" => {
            rt.wave2.collision_behaviors.entry(handle).or_default().translates_reference_bounds = bool_arg(args, 0);
            DispatchValue::Void
        }
        "setTranslatesReferenceBoundsIntoBoundaryWithInsets:"
        | "setTranslatesReferenceBoundsIntoBoundaryWith:" => {
            let insets = match args.first() {
                Some(DispatchArg::Insets(t, l, b, r)) => [*t as f64, *l as f64, *b as f64, *r as f64],
                _ => return invalid("reference bounds insets must be given"),
            };
            if insets.iter().any(|v| !v.is_finite()) {
                return invalid("reference bounds insets must be finite");
            }
            let entry = rt.wave2.collision_behaviors.entry(handle).or_default();
            entry.translates_reference_bounds = true;
            entry.reference_bounds_insets = insets;
            DispatchValue::Void
        }
        "addBoundaryWithIdentifier:forPath:" => {
            let identifier = object_arg(args, 0);
            let path = object_arg(args, 1);
            if identifier == 0 || path == 0 {
                return invalid("boundary identifier and path must not be nil");
            }
            let entry = rt.wave2.collision_behaviors.entry(handle).or_default();
            entry.boundaries.retain(|b| b.identifier != identifier);
            entry.boundaries.push(CollisionBoundaryState {
                identifier,
                path,
                ..Default::default()
            });
            DispatchValue::Void
        }
        "addBoundaryWithIdentifier:fromPoint:toPoint:"
        | "addBoundaryWithIdentifier:from:to:" => {
            let identifier = object_arg(args, 0);
            let from = point_arg(args, 1);
            let to = point_arg(args, 2);
            if identifier == 0
                || !from.x.is_finite() || !from.y.is_finite()
                || !to.x.is_finite() || !to.y.is_finite()
            {
                return invalid("boundary identifier must not be nil and points must be finite");
            }
            let entry = rt.wave2.collision_behaviors.entry(handle).or_default();
            entry.boundaries.retain(|b| b.identifier != identifier);
            entry.boundaries.push(CollisionBoundaryState {
                identifier,
                path: 0,
                from: (from.x as f64, from.y as f64),
                to: (to.x as f64, to.y as f64),
                has_points: true,
            });
            DispatchValue::Void
        }
        "boundaryIdentifiers" => {
            if state.boundaries.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Objects(state.boundaries.iter().map(|b| b.identifier).collect())
            }
        }
        "boundaryWithIdentifier:" => {
            let identifier = object_arg(args, 0);
            let path = state.boundaries.iter()
                .find(|b| b.identifier == identifier)
                .map(|b| b.path)
                .unwrap_or(0);
            DispatchValue::Object(path)
        }
        "removeBoundaryWithIdentifier:" => {
            let identifier = object_arg(args, 0);
            rt.wave2.collision_behaviors.entry(handle).or_default()
                .boundaries.retain(|b| b.identifier != identifier);
            DispatchValue::Void
        }
        "removeAllBoundaries" => {
            rt.wave2.collision_behaviors.entry(handle).or_default().boundaries.clear();
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICollisionBehavior: items={} boundaries={} collisionMode={} translatesReferenceBoundsIntoBoundary={}>",
            state.items.len(), state.boundaries.len(), state.collision_mode,
            i64::from(state.translates_reference_bounds)
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn color_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 230. Real color
    // handle held as given. The
    // public color is optional, so
    // nil is valid; there is no
    // public color getter, so none
    // is invented here. No solid
    // color effect applied or faked.
    let state = rt.wave2.color_effects.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.color_effects.insert(handle, ColorEffectState::default());
            DispatchValue::Object(handle)
        }
        "initWithColor:" => {
            rt.wave2.color_effects.insert(handle, ColorEffectState {
                color: object_arg(args, 0),
            });
            DispatchValue::Object(handle)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIColorEffect: color={}>",
            state.color
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn color_picker_view_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 231. Real delegate
    // and selected color handles,
    // supportsAlpha, supportsEyedropper,
    // maximumLinearExposure and nib
    // name/bundle held as given. Nil
    // selected color and non-finite or
    // negative exposure raise
    // NSInvalidArgumentException and
    // old values stay; nil delegate
    // clears. No picking UI presented
    // or faked, delegate never called.
    // Inherited selectors fall through.
    let state = rt.wave2.color_picker_view_controllers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIColorPickerViewController {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.color_picker_view_controllers.insert(handle, ColorPickerViewControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithNibName:bundle:" => {
            let mut fresh = ColorPickerViewControllerState::default();
            fresh.nib_name = text_arg(args, 0);
            fresh.nib_bundle = object_arg(args, 1);
            rt.wave2.color_picker_view_controllers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            rt.wave2.color_picker_view_controllers.entry(handle).or_default().delegate = object_arg(args, 0);
            DispatchValue::Void
        }
        "selectedColor" => DispatchValue::Object(state.selected_color),
        "setSelectedColor:" => {
            let color = object_arg(args, 0);
            if color == 0 {
                return invalid("selectedColor must not be nil");
            }
            rt.wave2.color_picker_view_controllers.entry(handle).or_default().selected_color = color;
            DispatchValue::Void
        }
        "supportsAlpha" => dv_int(i64::from(state.supports_alpha)),
        "setSupportsAlpha:" => {
            rt.wave2.color_picker_view_controllers.entry(handle).or_default().supports_alpha = bool_arg(args, 0);
            DispatchValue::Void
        }
        "supportsEyedropper" => dv_int(i64::from(state.supports_eyedropper)),
        "setSupportsEyedropper:" => {
            rt.wave2.color_picker_view_controllers.entry(handle).or_default().supports_eyedropper = bool_arg(args, 0);
            DispatchValue::Void
        }
        "maximumLinearExposure" => DispatchValue::Double(state.maximum_linear_exposure),
        "setMaximumLinearExposure:" => {
            let exposure = float_arg(args, 0);
            if !exposure.is_finite() || exposure < 0.0 {
                return invalid("maximumLinearExposure must be finite and not negative");
            }
            rt.wave2.color_picker_view_controllers.entry(handle).or_default().maximum_linear_exposure = exposure;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIColorPickerViewController: selectedColor={} supportsAlpha={} supportsEyedropper={} maximumLinearExposure={}>",
            state.selected_color,
            i64::from(state.supports_alpha),
            i64::from(state.supports_eyedropper),
            state.maximum_linear_exposure
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn gravity_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 232. Real item
    // handles, gravity direction,
    // angle and magnitude held as
    // given. Nil items/item and
    // non-finite direction, angle or
    // magnitude and negative
    // magnitude raise
    // NSInvalidArgumentException and
    // old values stay. Setting angle
    // sets the unit direction;
    // setting direction sets angle
    // from atan2. No gravity physics
    // performed or faked.
    let state = rt.wave2.gravity_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIGravityBehavior {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.gravity_behaviors.insert(handle, GravityBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "initWithItems:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return invalid("items must not be nil"),
            };
            if items.contains(&0) {
                return invalid("items must not contain nil");
            }
            let mut fresh = GravityBehaviorState::default();
            fresh.items = items;
            rt.wave2.gravity_behaviors.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "addItem:" => {
            let item = object_arg(args, 0);
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.gravity_behaviors.entry(handle).or_default();
            if !entry.items.contains(&item) {
                entry.items.push(item);
            }
            DispatchValue::Void
        }
        "removeItem:" => {
            let item = object_arg(args, 0);
            rt.wave2.gravity_behaviors.entry(handle).or_default().items.retain(|i| *i != item);
            DispatchValue::Void
        }
        "gravityDirection" => DispatchValue::Point(coregraphics::CGPoint::new(
            state.direction.0 as f32, state.direction.1 as f32)),
        "setGravityDirection:" => {
            let v = point_arg(args, 0);
            if !v.x.is_finite() || !v.y.is_finite() {
                return invalid("gravityDirection must be finite");
            }
            let entry = rt.wave2.gravity_behaviors.entry(handle).or_default();
            entry.direction = (v.x as f64, v.y as f64);
            entry.angle = (v.y as f64).atan2(v.x as f64);
            DispatchValue::Void
        }
        "angle" => DispatchValue::Double(state.angle),
        "setAngle:" => {
            let angle = float_arg(args, 0);
            if !angle.is_finite() {
                return invalid("angle must be finite");
            }
            let entry = rt.wave2.gravity_behaviors.entry(handle).or_default();
            entry.angle = angle;
            entry.direction = (angle.cos(), angle.sin());
            DispatchValue::Void
        }
        "magnitude" => DispatchValue::Double(state.magnitude),
        "setMagnitude:" => {
            let magnitude = float_arg(args, 0);
            if !magnitude.is_finite() || magnitude < 0.0 {
                return invalid("magnitude must be finite and not negative");
            }
            rt.wave2.gravity_behaviors.entry(handle).or_default().magnitude = magnitude;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIGravityBehavior: items={} angle={} magnitude={}>",
            state.items.len(), state.angle, state.magnitude
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn push_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 233. Real item
    // handles, mode, push direction,
    // angle, magnitude and active
    // flag held as given. Nil
    // items/item, mode outside 0-1
    // and non-finite direction,
    // angle or magnitude and
    // negative magnitude raise
    // NSInvalidArgumentException and
    // old values stay. Setting angle
    // sets the unit direction;
    // setting direction sets angle
    // from atan2. No push physics
    // performed or faked.
    let state = rt.wave2.push_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIPushBehavior {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.push_behaviors.insert(handle, PushBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "initWithItems:mode:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return invalid("items must not be nil"),
            };
            if items.contains(&0) {
                return invalid("items must not contain nil");
            }
            let mode = int_arg(args, 1);
            if !(0..=1).contains(&mode) {
                return invalid("mode must be 0-1");
            }
            let mut fresh = PushBehaviorState::default();
            fresh.items = items;
            fresh.mode = mode;
            rt.wave2.push_behaviors.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "addItem:" => {
            let item = object_arg(args, 0);
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.push_behaviors.entry(handle).or_default();
            if !entry.items.contains(&item) {
                entry.items.push(item);
            }
            DispatchValue::Void
        }
        "removeItem:" => {
            let item = object_arg(args, 0);
            rt.wave2.push_behaviors.entry(handle).or_default().items.retain(|i| *i != item);
            DispatchValue::Void
        }
        "mode" => dv_int(state.mode),
        "pushDirection" => DispatchValue::Point(coregraphics::CGPoint::new(
            state.direction.0 as f32, state.direction.1 as f32)),
        "setPushDirection:" => {
            let v = point_arg(args, 0);
            if !v.x.is_finite() || !v.y.is_finite() {
                return invalid("pushDirection must be finite");
            }
            let entry = rt.wave2.push_behaviors.entry(handle).or_default();
            entry.direction = (v.x as f64, v.y as f64);
            entry.angle = (v.y as f64).atan2(v.x as f64);
            DispatchValue::Void
        }
        "angle" => DispatchValue::Double(state.angle),
        "setAngle:" => {
            let angle = float_arg(args, 0);
            if !angle.is_finite() {
                return invalid("angle must be finite");
            }
            let entry = rt.wave2.push_behaviors.entry(handle).or_default();
            entry.angle = angle;
            entry.direction = (angle.cos(), angle.sin());
            DispatchValue::Void
        }
        "magnitude" => DispatchValue::Double(state.magnitude),
        "setMagnitude:" => {
            let magnitude = float_arg(args, 0);
            if !magnitude.is_finite() || magnitude < 0.0 {
                return invalid("magnitude must be finite and not negative");
            }
            rt.wave2.push_behaviors.entry(handle).or_default().magnitude = magnitude;
            DispatchValue::Void
        }
        "isActive" | "active" => dv_int(i64::from(state.active)),
        "setActive:" => {
            rt.wave2.push_behaviors.entry(handle).or_default().active = bool_arg(args, 0);
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPushBehavior: items={} mode={} magnitude={} active={}>",
            state.items.len(), state.mode, state.magnitude,
            i64::from(state.active)
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn color_well_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 234. Real title
    // text and selected color handle
    // held as given, both optional
    // so nil clears; supportsAlpha
    // settable, supportsEyedropper
    // and maximumLinearExposure
    // read-only defaults per
    // registry. Wrong-typed title
    // or selected color raises
    // NSInvalidArgumentException and
    // old values stay. No color
    // picking UI presented or faked.
    // Inherited selectors fall
    // through.
    let state = rt.wave2.color_wells.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIColorWell {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" | "initWithFrame:" => {
            rt.wave2.color_wells.insert(handle, ColorWellState::default());
            DispatchValue::Object(handle)
        }
        "title" => {
            if state.title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.title.clone())
            }
        }
        "setTitle:" => {
            let title = match args.first() {
                Some(DispatchArg::Text(t)) => t.clone(),
                Some(DispatchArg::Object(0)) | None => String::new(),
                _ => return invalid("title must be a string or nil"),
            };
            rt.wave2.color_wells.entry(handle).or_default().title = title;
            DispatchValue::Void
        }
        "selectedColor" => DispatchValue::Object(state.selected_color),
        "setSelectedColor:" => {
            let color = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                None => 0,
                _ => return invalid("selectedColor must be a color or nil"),
            };
            rt.wave2.color_wells.entry(handle).or_default().selected_color = color;
            DispatchValue::Void
        }
        "supportsAlpha" => dv_int(i64::from(state.supports_alpha)),
        "setSupportsAlpha:" => {
            rt.wave2.color_wells.entry(handle).or_default().supports_alpha = bool_arg(args, 0);
            DispatchValue::Void
        }
        "supportsEyedropper" => dv_int(i64::from(state.supports_eyedropper)),
        "maximumLinearExposure" => DispatchValue::Double(state.maximum_linear_exposure),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIColorWell: title={} selectedColor={} supportsAlpha={}>",
            state.title,
            state.selected_color,
            i64::from(state.supports_alpha)
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn command_alternate_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 235. Real title
    // and action selector name and
    // modifier flags held as given.
    // Nil or empty title or action
    // and modifier flags outside
    // the UIKeyModifierFlags mask
    // (bits 16-23) raise
    // NSInvalidArgumentException and
    // old values stay. No command
    // performed or faked; the
    // action is never sent.
    let state = rt.wave2.command_alternates.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UICommandAlternate {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.command_alternates.insert(handle, CommandAlternateState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:action:modifierFlags:" => {
            let title = text_arg(args, 0);
            let action = text_arg(args, 1);
            let flags = int_arg(args, 2);
            if title.is_empty() {
                return invalid("title must not be nil");
            }
            if action.is_empty() {
                return invalid("action must not be nil");
            }
            if flags < 0 || flags as u64 & !0x00ff_0000u64 != 0 {
                return invalid("modifierFlags outside UIKeyModifierFlags mask");
            }
            rt.wave2.command_alternates.insert(handle, CommandAlternateState {
                title,
                action,
                modifier_flags: flags as u64,
            });
            DispatchValue::Object(handle)
        }
        "title" => {
            if state.title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.title.clone())
            }
        }
        "action" => {
            if state.action.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.action.clone())
            }
        }
        "modifierFlags" => DispatchValue::Int(state.modifier_flags),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICommandAlternate: title={} action={} modifierFlags={}>",
            state.title, state.action, state.modifier_flags
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn widen_obj_arg(args: &[DispatchArg], class: &str, what: &str) -> Result<u64, UIKitError> {
    match args.first() {
        Some(DispatchArg::Object(o)) => Ok(*o),
        Some(DispatchArg::Guest(g)) => Ok(*g),
        None => Ok(0),
        _ => Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be an object or nil"
        ))),
    }
}

fn widen_text_arg(args: &[DispatchArg], class: &str, what: &str) -> Result<String, UIKitError> {
    match args.first() {
        Some(DispatchArg::Text(t)) => Ok(t.clone()),
        Some(DispatchArg::Object(0)) | None => Ok(String::new()),
        _ => Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be a string or nil"
        ))),
    }
}

fn widen_padding_arg(args: &[DispatchArg], class: &str, what: &str) -> Result<f64, UIKitError> {
    let v = match args.first() {
        Some(DispatchArg::Number(v)) => *v,
        Some(DispatchArg::Int(v)) => *v as f64,
        _ => {
            return Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} {what} must be a number"
            )))
        }
    };
    if !v.is_finite() || v < 0.0 {
        return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be finite and non-negative"
        )));
    }
    Ok(v)
}

fn widen_enum_arg(args: &[DispatchArg], class: &str, what: &str, max: i64) -> Result<i64, UIKitError> {
    let v = match args.first() {
        Some(DispatchArg::Int(v)) => *v,
        Some(DispatchArg::Number(v)) if v.fract() == 0.0 => *v as i64,
        _ => {
            return Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} {what} must be an integer"
            )))
        }
    };
    if v < 0 || v > max {
        return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} out of range"
        )));
    }
    Ok(v)
}

fn content_unavailable_button_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 236. Real enabled
    // flag, menu and primary action
    // handles and role held as given,
    // optional parts nil clears.
    // Wrong-typed parts and a role
    // outside 0..=4 raise
    // NSInvalidArgumentException and
    // old values stay. No button is
    // shown or performed here.
    let class = "UIContentUnavailableButtonProperties";
    let state = rt.wave2.content_unavailable_button_properties.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.content_unavailable_button_properties.insert(handle, ContentUnavailableButtonPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "isEnabled" | "enabled" => dv_int(i64::from(state.enabled)),
        "setEnabled:" => {
            let enabled = match args.first() {
                Some(DispatchArg::Bool(b)) => *b,
                Some(DispatchArg::Int(v)) => *v != 0,
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} enabled must be a bool"
                )))),
            };
            rt.wave2.content_unavailable_button_properties.entry(handle).or_default().enabled = enabled;
            DispatchValue::Void
        }
        "menu" => DispatchValue::Object(state.menu),
        "setMenu:" => {
            let v = match widen_obj_arg(args, class, "menu") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_button_properties.entry(handle).or_default().menu = v;
            DispatchValue::Void
        }
        "primaryAction" => DispatchValue::Object(state.primary_action),
        "setPrimaryAction:" => {
            let v = match widen_obj_arg(args, class, "primaryAction") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_button_properties.entry(handle).or_default().primary_action = v;
            DispatchValue::Void
        }
        "role" => {
            if state.has_role_value {
                dv_int(state.role_value)
            } else {
                DispatchValue::Object(state.role_handle)
            }
        }
        "setRole:" => {
            let entry = rt.wave2.content_unavailable_button_properties.entry(handle).or_default();
            match args.first() {
                Some(DispatchArg::Int(v)) => {
                    if *v < 0 || *v > 4 {
                        return Some(Err(UIKitError::InvalidState(format!(
                            "NSInvalidArgumentException: {class} role out of range"
                        ))));
                    }
                    entry.role_value = *v;
                    entry.has_role_value = true;
                    entry.role_handle = 0;
                }
                Some(DispatchArg::Object(o)) => {
                    entry.role_handle = *o;
                    entry.has_role_value = false;
                }
                Some(DispatchArg::Guest(g)) => {
                    entry.role_handle = *g;
                    entry.has_role_value = false;
                }
                None => {
                    entry.role_handle = 0;
                    entry.has_role_value = false;
                }
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} role must be a number or nil"
                )))),
            }
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContentUnavailableButtonProperties: enabled={} menu={} primaryAction={}>",
            i64::from(state.enabled), state.menu, state.primary_action
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn content_unavailable_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 237. Real image,
    // text, secondary, button and
    // background parts, alignment,
    // axes, margins and paddings held
    // as given, optional parts nil
    // clears. Wrong-typed parts,
    // alignment or axes out of range
    // and negative or non-finite
    // paddings raise
    // NSInvalidArgumentException and
    // old values stay. No unavailable
    // view or spinner is faked here.
    let class = "UIContentUnavailableConfiguration";
    let state = rt.wave2.content_unavailable_configurations.get(&handle).cloned().unwrap_or_default();
    macro_rules! obj_field {
        ($field:ident, $what:expr) => {{
            let v = match widen_obj_arg(args, class, $what) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().$field = v;
            DispatchValue::Void
        }};
    }
    macro_rules! text_field {
        ($field:ident, $what:expr) => {{
            let v = match widen_text_arg(args, class, $what) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().$field = v;
            DispatchValue::Void
        }};
    }
    macro_rules! pad_field {
        ($field:ident, $what:expr) => {{
            let v = match widen_padding_arg(args, class, $what) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().$field = v;
            DispatchValue::Void
        }};
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.content_unavailable_configurations.insert(handle, ContentUnavailableConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "image" => DispatchValue::Object(state.image),
        "setImage:" => obj_field!(image, "image"),
        "imageProperties" => DispatchValue::Object(state.image_properties),
        "setImageProperties:" => obj_field!(image_properties, "imageProperties"),
        "text" => {
            if state.text.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Text(state.text.clone()) }
        }
        "setText:" => text_field!(text, "text"),
        "attributedText" => DispatchValue::Object(state.attributed_text),
        "setAttributedText:" => obj_field!(attributed_text, "attributedText"),
        "textProperties" => DispatchValue::Object(state.text_properties),
        "setTextProperties:" => obj_field!(text_properties, "textProperties"),
        "secondaryText" => {
            if state.secondary_text.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Text(state.secondary_text.clone()) }
        }
        "setSecondaryText:" => text_field!(secondary_text, "secondaryText"),
        "secondaryAttributedText" => DispatchValue::Object(state.secondary_attributed_text),
        "setSecondaryAttributedText:" => obj_field!(secondary_attributed_text, "secondaryAttributedText"),
        "secondaryTextProperties" => DispatchValue::Object(state.secondary_text_properties),
        "setSecondaryTextProperties:" => obj_field!(secondary_text_properties, "secondaryTextProperties"),
        "button" => DispatchValue::Object(state.button),
        "setButton:" => obj_field!(button, "button"),
        "buttonProperties" => DispatchValue::Object(state.button_properties),
        "setButtonProperties:" => obj_field!(button_properties, "buttonProperties"),
        "secondaryButton" => DispatchValue::Object(state.secondary_button),
        "setSecondaryButton:" => obj_field!(secondary_button, "secondaryButton"),
        "secondaryButtonProperties" => DispatchValue::Object(state.secondary_button_properties),
        "setSecondaryButtonProperties:" => obj_field!(secondary_button_properties, "secondaryButtonProperties"),
        "background" => DispatchValue::Object(state.background),
        "setBackground:" => obj_field!(background, "background"),
        "alignment" => dv_int(state.alignment),
        "setAlignment:" => {
            let v = match widen_enum_arg(args, class, "alignment", 1) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().alignment = v;
            DispatchValue::Void
        }
        "axesPreservingSuperviewLayoutMargins" => dv_int(state.axes),
        "setAxesPreservingSuperviewLayoutMargins:" => {
            let v = match widen_enum_arg(args, class, "axesPreservingSuperviewLayoutMargins", 3) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().axes = v;
            DispatchValue::Void
        }
        "directionalLayoutMargins" => DispatchValue::Insets(state.margins.0, state.margins.1, state.margins.2, state.margins.3),
        "setDirectionalLayoutMargins:" => {
            let m = match args.first() {
                Some(DispatchArg::Insets(a, b, c, d)) if a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite() => (*a, *b, *c, *d),
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} directionalLayoutMargins must be finite insets"
                )))),
            };
            rt.wave2.content_unavailable_configurations.entry(handle).or_default().margins = m;
            DispatchValue::Void
        }
        "imageToTextPadding" => DispatchValue::Double(state.image_to_text_padding),
        "setImageToTextPadding:" => pad_field!(image_to_text_padding, "imageToTextPadding"),
        "textToSecondaryTextPadding" => DispatchValue::Double(state.text_to_secondary_text_padding),
        "setTextToSecondaryTextPadding:" => pad_field!(text_to_secondary_text_padding, "textToSecondaryTextPadding"),
        "textToButtonPadding" => DispatchValue::Double(state.text_to_button_padding),
        "setTextToButtonPadding:" => pad_field!(text_to_button_padding, "textToButtonPadding"),
        "buttonToSecondaryButtonPadding" => DispatchValue::Double(state.button_to_secondary_button_padding),
        "setButtonToSecondaryButtonPadding:" => pad_field!(button_to_secondary_button_padding, "buttonToSecondaryButtonPadding"),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContentUnavailableConfiguration: kind={} text={} alignment={}>",
            state.kind, state.text, state.alignment
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn content_unavailable_configuration_state_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 238. Real trait
    // collection handle and search
    // text held as given, nil clears.
    // Wrong-typed parts raise
    // NSInvalidArgumentException and
    // old values stay. No unavailable
    // view or search UI is faked.
    let class = "UIContentUnavailableConfigurationState";
    let state = rt.wave2.content_unavailable_configuration_states.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.content_unavailable_configuration_states.insert(handle, ContentUnavailableConfigurationStateState::default());
            DispatchValue::Object(handle)
        }
        "initWithTraitCollection:" => {
            let v = match widen_obj_arg(args, class, "traitCollection") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = ContentUnavailableConfigurationStateState::default();
            fresh.trait_collection = v;
            rt.wave2.content_unavailable_configuration_states.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "traitCollection" => DispatchValue::Object(state.trait_collection),
        "setTraitCollection:" => {
            let v = match widen_obj_arg(args, class, "traitCollection") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configuration_states.entry(handle).or_default().trait_collection = v;
            DispatchValue::Void
        }
        "searchText" => {
            if state.search_text.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Text(state.search_text.clone()) }
        }
        "setSearchText:" => {
            let v = match widen_text_arg(args, class, "searchText") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_configuration_states.entry(handle).or_default().search_text = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContentUnavailableConfigurationState: searchText={} traitCollection={}>",
            state.search_text, state.trait_collection
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn content_unavailable_image_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 239. Real tint
    // color and symbol configuration
    // handles, maximum size, corner
    // radius and invert-colors flag
    // held as given, nil clears.
    // Wrong-typed parts and negative
    // or non-finite size or radius
    // raise NSInvalidArgumentException
    // and old values stay. No image
    // is rendered or faked here.
    let class = "UIContentUnavailableImageProperties";
    let state = rt.wave2.content_unavailable_image_properties.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.content_unavailable_image_properties.insert(handle, ContentUnavailableImagePropertiesState::default());
            DispatchValue::Object(handle)
        }
        "tintColor" => DispatchValue::Object(state.tint_color),
        "setTintColor:" => {
            let v = match widen_obj_arg(args, class, "tintColor") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_image_properties.entry(handle).or_default().tint_color = v;
            DispatchValue::Void
        }
        "preferredSymbolConfiguration" => DispatchValue::Object(state.preferred_symbol_configuration),
        "setPreferredSymbolConfiguration:" => {
            let v = match widen_obj_arg(args, class, "preferredSymbolConfiguration") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_image_properties.entry(handle).or_default().preferred_symbol_configuration = v;
            DispatchValue::Void
        }
        "maximumSize" => DispatchValue::Size(CGSize::new(state.maximum_size.0 as f32, state.maximum_size.1 as f32)),
        "setMaximumSize:" => {
            let (w, h) = match args.first() {
                Some(DispatchArg::Size(s)) => (s.width as f64, s.height as f64),
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} maximumSize must be a size"
                )))),
            };
            if !w.is_finite() || !h.is_finite() || w < 0.0 || h < 0.0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} maximumSize must be finite and non-negative"
                ))));
            }
            rt.wave2.content_unavailable_image_properties.entry(handle).or_default().maximum_size = (w, h);
            DispatchValue::Void
        }
        "cornerRadius" => DispatchValue::Double(state.corner_radius),
        "setCornerRadius:" => {
            let v = match widen_padding_arg(args, class, "cornerRadius") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_image_properties.entry(handle).or_default().corner_radius = v;
            DispatchValue::Void
        }
        "accessibilityIgnoresInvertColors" => dv_int(i64::from(state.accessibility_ignores_invert_colors)),
        "setAccessibilityIgnoresInvertColors:" => {
            let v = match args.first() {
                Some(DispatchArg::Bool(b)) => *b,
                Some(DispatchArg::Int(v)) => *v != 0,
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} accessibilityIgnoresInvertColors must be a bool"
                )))),
            };
            rt.wave2.content_unavailable_image_properties.entry(handle).or_default().accessibility_ignores_invert_colors = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContentUnavailableImageProperties: cornerRadius={} maximumSize={}x{}>",
            state.corner_radius, state.maximum_size.0, state.maximum_size.1
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn content_unavailable_text_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 240. Real font
    // and color handles, line break
    // mode, line count, flags and
    // minimum scale held as given,
    // nil clears font/color.
    // Wrong-typed parts, bad mode,
    // negative lines and scale
    // outside 0..=1 raise
    // NSInvalidArgumentException and
    // old values stay. No text is
    // laid out, drawn, or faked.
    let class = "UIContentUnavailableTextProperties";
    let state = rt.wave2.content_unavailable_text_properties.get(&handle).cloned().unwrap_or_default();
    let bool_arg = |args: &[DispatchArg], what: &str| -> Result<bool, UIKitError> {
        match args.first() {
            Some(DispatchArg::Bool(b)) => Ok(*b),
            Some(DispatchArg::Int(v)) => Ok(*v != 0),
            _ => Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} {what} must be a bool"
            ))),
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.content_unavailable_text_properties.insert(handle, ContentUnavailableTextPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "font" => DispatchValue::Object(state.font),
        "setFont:" => {
            let v = match widen_obj_arg(args, class, "font") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().font = v;
            DispatchValue::Void
        }
        "color" => DispatchValue::Object(state.color),
        "setColor:" => {
            let v = match widen_obj_arg(args, class, "color") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().color = v;
            DispatchValue::Void
        }
        "lineBreakMode" => DispatchValue::Int(state.line_break_mode as u64),
        "setLineBreakMode:" => {
            let v = match widen_enum_arg(args, class, "lineBreakMode", 5) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().line_break_mode = v;
            DispatchValue::Void
        }
        "numberOfLines" => DispatchValue::Int(state.number_of_lines as u64),
        "setNumberOfLines:" => {
            let v = match widen_enum_arg(args, class, "numberOfLines", i64::MAX) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().number_of_lines = v;
            DispatchValue::Void
        }
        "adjustsFontSizeToFitWidth" => dv_int(i64::from(state.adjusts_font_size_to_fit_width)),
        "setAdjustsFontSizeToFitWidth:" => {
            let v = match bool_arg(args, "adjustsFontSizeToFitWidth") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().adjusts_font_size_to_fit_width = v;
            DispatchValue::Void
        }
        "minimumScaleFactor" => DispatchValue::Double(state.minimum_scale_factor),
        "setMinimumScaleFactor:" => {
            let v = match widen_padding_arg(args, class, "minimumScaleFactor") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v > 1.0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} minimumScaleFactor must be at most 1"
                ))));
            }
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().minimum_scale_factor = v;
            DispatchValue::Void
        }
        "allowsDefaultTighteningForTruncation" => dv_int(i64::from(state.allows_default_tightening_for_truncation)),
        "setAllowsDefaultTighteningForTruncation:" => {
            let v = match bool_arg(args, "allowsDefaultTighteningForTruncation") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.content_unavailable_text_properties.entry(handle).or_default().allows_default_tightening_for_truncation = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContentUnavailableTextProperties: numberOfLines={} lineBreakMode={} minimumScaleFactor={}>",
            state.number_of_lines, state.line_break_mode, state.minimum_scale_factor
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn context_menu_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 241. Real
    // delegate handle and menu
    // appearance held as given, nil
    // delegate clears. Wrong-typed
    // parts and appearance outside
    // 0..=1 raise
    // NSInvalidArgumentException and
    // old values stay. Dismiss and
    // update requests are counted
    // with no menu visible; location
    // is the zero point. No context
    // menu is presented or faked.
    let class = "UIContextMenuInteraction";
    let state = rt.wave2.context_menu_interactions.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.context_menu_interactions.insert(handle, ContextMenuInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithDelegate:" => {
            let v = match widen_obj_arg(args, class, "delegate") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = ContextMenuInteractionState::default();
            fresh.delegate = v;
            rt.wave2.context_menu_interactions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let v = match widen_obj_arg(args, class, "delegate") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.context_menu_interactions.entry(handle).or_default().delegate = v;
            DispatchValue::Void
        }
        "menuAppearance" | "appearance" => DispatchValue::Int(state.menu_appearance as u64),
        "setMenuAppearance:" | "setAppearance:" => {
            let v = match widen_enum_arg(args, class, "menuAppearance", 1) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.context_menu_interactions.entry(handle).or_default().menu_appearance = v;
            DispatchValue::Void
        }
        "dismissMenu" => {
            rt.wave2.context_menu_interactions.entry(handle).or_default().dismiss_count += 1;
            DispatchValue::Void
        }
        "updateVisibleMenuWithBlock:" | "updateVisibleMenu:" => {
            let v = match widen_obj_arg(args, class, "updateVisibleMenu block") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} updateVisibleMenu block must not be nil"
                ))));
            }
            let entry = rt.wave2.context_menu_interactions.entry(handle).or_default();
            entry.update_block = v;
            entry.update_count += 1;
            DispatchValue::Void
        }
        "locationInView:" | "locationIn:" => {
            match widen_obj_arg(args, class, "location view") { Ok(_) => {}, Err(e) => return Some(Err(e)) };
            DispatchValue::Point(CGPoint::new(0.0, 0.0))
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContextMenuInteraction: delegate={} menuAppearance={} dismissals={} updates={}>",
            state.delegate, state.menu_appearance, state.dismiss_count, state.update_count
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn context_menu_system_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 242. Shared
    // instance identity held real;
    // rebuild requests counted.
    // No context menu is built,
    // presented, or faked here.
    let state = rt.wave2.context_menu_systems.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.context_menu_systems.insert(handle, ContextMenuSystemState::default());
            DispatchValue::Object(handle)
        }
        "setNeedsRebuild" => {
            rt.wave2.context_menu_systems.entry(handle).or_default().rebuild_count += 1;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContextMenuSystem: rebuilds={}>",
            state.rebuild_count
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn contextual_action_parts(args: &[DispatchArg]) -> Result<ContextualActionState, UIKitError> {
    let class = "UIContextualAction";
    let style = widen_enum_arg(args, class, "style", 1)?;
    let title = match args.get(1) {
        Some(DispatchArg::Text(t)) => t.clone(),
        Some(DispatchArg::Object(0)) | None => String::new(),
        _ => return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} title must be a string or nil"
        ))),
    };
    let handler = match args.get(2) {
        Some(DispatchArg::Object(o)) => *o,
        Some(DispatchArg::Guest(g)) => *g,
        None => 0,
        _ => return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} handler must be an object or nil"
        ))),
    };
    Ok(ContextualActionState { style, title, handler, image: 0, background_color: 0 })
}

fn contextual_action_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 243. Real style,
    // title, handler, image and
    // background color held as
    // given, nil clears title,
    // image and color. Wrong-typed
    // parts and style outside 0..=1
    // raise NSInvalidArgumentException
    // and old values stay. No swipe
    // action is shown or faked.
    let class = "UIContextualAction";
    let state = rt.wave2.contextual_actions.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.contextual_actions.insert(handle, ContextualActionState::default());
            DispatchValue::Object(handle)
        }
        "initWithStyle:title:handler:" => {
            let fresh = match contextual_action_parts(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.contextual_actions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "style" => DispatchValue::Int(state.style as u64),
        "title" => {
            if state.title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.title.clone())
            }
        }
        "setTitle:" => {
            let v = match widen_text_arg(args, class, "title") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.contextual_actions.entry(handle).or_default().title = v;
            DispatchValue::Void
        }
        "handler" => DispatchValue::Object(state.handler),
        "image" => DispatchValue::Object(state.image),
        "setImage:" => {
            let v = match widen_obj_arg(args, class, "image") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.contextual_actions.entry(handle).or_default().image = v;
            DispatchValue::Void
        }
        "backgroundColor" => DispatchValue::Object(state.background_color),
        "setBackgroundColor:" => {
            let v = match widen_obj_arg(args, class, "backgroundColor") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.contextual_actions.entry(handle).or_default().background_color = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIContextualAction: style={} title={} handler={}>",
            state.style, state.title, state.handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn conversation_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 244. Real
    // entries, participant name,
    // recipient and self identifier
    // handles and thread identifier
    // held as given, nil clears.
    // Wrong-typed parts raise
    // NSInvalidArgumentException
    // and old values stay. No
    // conversation is read or faked.
    let class = "UIConversationContext";
    let state = rt.wave2.conversation_contexts.get(&handle).cloned().unwrap_or_default();
    macro_rules! obj_prop {
        ($get:ident, $set:expr, $field:ident) => {
            match selector {
                stringify!($get) => return Some(Ok(DispatchValue::Object(state.$field))),
                $set => {
                    let v = match widen_obj_arg(args, class, stringify!($get)) { Ok(v) => v, Err(e) => return Some(Err(e)) };
                    rt.wave2.conversation_contexts.entry(handle).or_default().$field = v;
                    return Some(Ok(DispatchValue::Void));
                }
                _ => {}
            }
        };
    }
    obj_prop!(entries, "setEntries:", entries);
    obj_prop!(participantNameByIdentifier, "setParticipantNameByIdentifier:", participant_names);
    obj_prop!(responsePrimaryRecipientIdentifiers, "setResponsePrimaryRecipientIdentifiers:", response_recipients);
    obj_prop!(selfIdentifiers, "setSelfIdentifiers:", self_identifiers);
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.conversation_contexts.insert(handle, ConversationContextState::default());
            DispatchValue::Object(handle)
        }
        "threadIdentifier" => {
            if state.thread_identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.thread_identifier.clone())
            }
        }
        "setThreadIdentifier:" => {
            let v = match widen_text_arg(args, class, "threadIdentifier") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.conversation_contexts.entry(handle).or_default().thread_identifier = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIConversationContext: thread={} entries={}>",
            state.thread_identifier, state.entries
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn corner_radius_arg(args: &[DispatchArg], index: usize) -> Result<f64, UIKitError> {
    let class = "UICornerConfiguration";
    let v = match args.get(index) {
        Some(DispatchArg::Number(v)) => *v,
        Some(DispatchArg::Int(v)) => *v as f64,
        _ => return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} radius must be a number"
        ))),
    };
    if !v.is_finite() || v < 0.0 {
        return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} radius must be finite and non-negative"
        )));
    }
    Ok(v)
}

fn corner_configuration_state(selector: &str, args: &[DispatchArg]) -> Result<CornerConfigurationState, UIKitError> {
    let r = |i: usize| corner_radius_arg(args, i);
    let (kind, radii, maximum_radius) = match selector {
        "capsuleConfiguration" => (0, [0.0; 4], -1.0),
        "capsuleConfigurationWithMaximumRadius:" => (0, [0.0; 4], r(0)?),
        "configurationWithRadius:" => { let v = r(0)?; (1, [v; 4], -1.0) }
        "configurationWithTopLeftRadius:topRightRadius:bottomLeftRadius:bottomRightRadius:" =>
            (2, [r(0)?, r(1)?, r(2)?, r(3)?], -1.0),
        "configurationWithUniformBottomRadius:topLeftRadius:topRightRadius:" =>
            (3, [r(1)?, r(2)?, r(0)?, r(0)?], -1.0),
        "configurationWithUniformLeftRadius:topRightRadius:bottomRightRadius:" =>
            (4, [r(0)?, r(1)?, r(0)?, r(2)?], -1.0),
        "configurationWithUniformLeftRadius:uniformRightRadius:" =>
            (5, [r(0)?, r(1)?, r(0)?, r(1)?], -1.0),
        "configurationWithUniformRadius:" => { let v = r(0)?; (6, [v; 4], -1.0) }
        "configurationWithUniformRightRadius:topLeftRadius:bottomLeftRadius:" =>
            (7, [r(1)?, r(0)?, r(2)?, r(0)?], -1.0),
        "configurationWithUniformTopRadius:bottomLeftRadius:bottomRightRadius:" =>
            (8, [r(0)?, r(0)?, r(1)?, r(2)?], -1.0),
        "configurationWithUniformTopRadius:uniformBottomRadius:" =>
            (9, [r(0)?, r(0)?, r(1)?, r(1)?], -1.0),
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UICornerConfiguration unknown factory".into())),
    };
    Ok(CornerConfigurationState { kind, radii, maximum_radius })
}

fn corner_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 245. Real kind,
    // four corner radii and capsule
    // maximum radius held as given.
    // Negative or non-finite radii
    // raise NSInvalidArgumentException
    // and old values stay. No corner
    // is rendered or faked here.
    let state = rt.wave2.corner_configurations.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.corner_configurations.insert(handle, CornerConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "kind" => DispatchValue::Int(state.kind as u64),
        "topLeftRadius" => DispatchValue::Double(state.radii[0]),
        "topRightRadius" => DispatchValue::Double(state.radii[1]),
        "bottomLeftRadius" => DispatchValue::Double(state.radii[2]),
        "bottomRightRadius" => DispatchValue::Double(state.radii[3]),
        "maximumRadius" => DispatchValue::Double(state.maximum_radius),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICornerConfiguration: kind={} radii={}/{}/{}/{} max={}>",
            state.kind, state.radii[0], state.radii[1],
            state.radii[2], state.radii[3], state.maximum_radius
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn corner_radius_state(selector: &str, args: &[DispatchArg]) -> Result<CornerRadiusState, UIKitError> {
    // Reuse the corner radius
    // validation: finite,
    // non-negative, numeric.
    let r = |i: usize| corner_radius_arg(args, i);
    let (kind, radius, minimum_radius) = match selector {
        "fixedRadius:" | "fixed:" => (0, r(0)?, -1.0),
        "containerConcentricRadius" => (1, 0.0, -1.0),
        "containerConcentricRadiusWithMinimum:" | "containerConcentricMinimum:" => (1, 0.0, r(0)?),
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UICornerRadius unknown factory".into())),
    };
    Ok(CornerRadiusState { kind, radius, minimum_radius })
}

fn corner_radius_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 246. Real kind,
    // fixed radius and concentric
    // minimum held as given.
    // Negative or non-finite radii
    // raise NSInvalidArgumentException
    // and old values stay. No corner
    // is rendered or faked here.
    let state = rt.wave2.corner_radii.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.corner_radii.insert(handle, CornerRadiusState::default());
            DispatchValue::Object(handle)
        }
        "kind" => DispatchValue::Int(state.kind as u64),
        "radius" => DispatchValue::Double(state.radius),
        "minimumRadius" => DispatchValue::Double(state.minimum_radius),
        "isContainerConcentric" => dv_int(i64::from(state.kind == 1)),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UICornerRadius: kind={} radius={} minimum={}>",
            state.kind, state.radius, state.minimum_radius
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn document_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 247. Real URL,
    // metadata, icon flag and
    // provider handles held as
    // given, nil clears. Wrong-typed
    // parts raise
    // NSInvalidArgumentException
    // and old values stay. No
    // document is opened or faked.
    let class = "UIDocumentProperties";
    let state = rt.wave2.document_properties.get(&handle).cloned().unwrap_or_default();
    macro_rules! obj_prop {
        ($get:ident, $set:expr, $field:ident) => {
            match selector {
                stringify!($get) => return Some(Ok(DispatchValue::Object(state.$field))),
                $set => {
                    let v = match widen_obj_arg(args, class, stringify!($get)) { Ok(v) => v, Err(e) => return Some(Err(e)) };
                    rt.wave2.document_properties.entry(handle).or_default().$field = v;
                    return Some(Ok(DispatchValue::Void));
                }
                _ => {}
            }
        };
    }
    obj_prop!(metadata, "setMetadata:", metadata);
    obj_prop!(activityViewControllerProvider, "setActivityViewControllerProvider:", activity_provider);
    obj_prop!(dragItemsProvider, "setDragItemsProvider:", drag_provider);
    let url_arg = |args: &[DispatchArg]| -> Result<(u64, String), UIKitError> {
        match args.first() {
            Some(DispatchArg::Object(o)) => Ok((*o, String::new())),
            Some(DispatchArg::Guest(g)) => Ok((*g, String::new())),
            Some(DispatchArg::Text(t)) => Ok((0, t.clone())),
            None => Ok((0, String::new())),
            _ => Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} url must be an object or nil"
            ))),
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.document_properties.insert(handle, DocumentPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "initWithURL:" | "initWithUrl:" => {
            let (url, url_text) = match url_arg(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = DocumentPropertiesState::default();
            fresh.url = url;
            fresh.url_text = url_text;
            rt.wave2.document_properties.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "initWithMetadata:" => {
            let v = match widen_obj_arg(args, class, "metadata") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = DocumentPropertiesState::default();
            fresh.metadata = v;
            rt.wave2.document_properties.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "url" | "URL" => {
            if !state.url_text.is_empty() {
                DispatchValue::Text(state.url_text.clone())
            } else {
                DispatchValue::Object(state.url)
            }
        }
        "setUrl:" | "setURL:" => {
            let (url, url_text) = match url_arg(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let entry = rt.wave2.document_properties.entry(handle).or_default();
            entry.url = url;
            entry.url_text = url_text;
            DispatchValue::Void
        }
        "wantsIconRepresentation" => dv_int(i64::from(state.wants_icon)),
        "setWantsIconRepresentation:" => {
            let v = match args.first() {
                Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => *v == 1,
                Some(DispatchArg::Number(v)) if *v == 0.0 || *v == 1.0 => *v == 1.0,
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} wantsIconRepresentation must be a boolean"
                )))),
            };
            rt.wave2.document_properties.entry(handle).or_default().wants_icon = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDocumentProperties: url={} metadata={} icon={}>",
            state.url, state.metadata, state.wants_icon
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn widen_text_or_obj_arg(args: &[DispatchArg], i: usize, class: &str, what: &str) -> Result<(u64, String), UIKitError> {
    match args.get(i) {
        Some(DispatchArg::Object(o)) => Ok((*o, String::new())),
        Some(DispatchArg::Guest(g)) => Ok((*g, String::new())),
        Some(DispatchArg::Text(t)) => Ok((0, t.clone())),
        None => Ok((0, String::new())),
        _ => Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be an object or nil"
        ))),
    }
}

fn document_view_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 248. Real
    // document, options, action,
    // accessory, browser, target,
    // undo group and title handles
    // held as given, nil clears.
    // Wrong-typed parts and a nil
    // document raise
    // NSInvalidArgumentException
    // and old values stay. No
    // document opens, no action
    // is created or run here.
    let class = "UIDocumentViewController";
    let state = rt.wave2.document_view_controllers.get(&handle).cloned().unwrap_or_default();
    macro_rules! obj_prop {
        ($get:ident, $set:expr, $field:ident) => {
            match selector {
                stringify!($get) => return Some(Ok(DispatchValue::Object(state.$field))),
                $set => {
                    let v = match widen_obj_arg(args, class, stringify!($get)) { Ok(v) => v, Err(e) => return Some(Err(e)) };
                    rt.wave2.document_view_controllers.entry(handle).or_default().$field = v;
                    return Some(Ok(DispatchValue::Void));
                }
                _ => {}
            }
        };
    }
    obj_prop!(launchOptions, "setLaunchOptions:", launch_options);
    obj_prop!(primaryAction, "setPrimaryAction:", primary_action);
    obj_prop!(secondaryAction, "setSecondaryAction:", secondary_action);
    obj_prop!(backgroundAccessoryView, "setBackgroundAccessoryView:", background_accessory_view);
    obj_prop!(foregroundAccessoryView, "setForegroundAccessoryView:", foreground_accessory_view);
    obj_prop!(browserViewController, "setBrowserViewController:", browser_view_controller);
    obj_prop!(documentTargetView, "setDocumentTargetView:", document_target_view);
    obj_prop!(undoRedoItemGroup, "setUndoRedoItemGroup:", undo_redo_item_group);
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.document_view_controllers.insert(handle, DocumentViewControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithDocument:" => {
            let v = match widen_obj_arg(args, class, "document") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} document must not be nil"
                ))));
            }
            let mut fresh = DocumentViewControllerState::default();
            fresh.document = v;
            rt.wave2.document_view_controllers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "document" => DispatchValue::Object(state.document),
        "setDocument:" => {
            let v = match widen_obj_arg(args, class, "document") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.document_view_controllers.entry(handle).or_default().document = v;
            DispatchValue::Void
        }
        "title" => {
            if !state.title_text.is_empty() {
                DispatchValue::Text(state.title_text.clone())
            } else {
                DispatchValue::Object(state.title)
            }
        }
        "setTitle:" => {
            let (title, title_text) = match widen_text_or_obj_arg(args, 0, class, "title") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let entry = rt.wave2.document_view_controllers.entry(handle).or_default();
            entry.title = title;
            entry.title_text = title_text;
            DispatchValue::Void
        }
        "createDocumentActionWithIntent:" => {
            let v = match widen_obj_arg(args, class, "intent") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.document_view_controllers.entry(handle).or_default().last_intent = v;
            DispatchValue::Object(0)
        }
        "openDocumentCompletionHandler:" => {
            let v = match widen_obj_arg(args, class, "completionHandler") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.document_view_controllers.entry(handle).or_default().open_handler = v;
            DispatchValue::Void
        }
        "documentDidOpen" | "navigationItemDidUpdate" => DispatchValue::Void,
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDocumentViewController: document={} title={}>",
            state.document, state.title_text
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn drag_preview_state(selector: &str, args: &[DispatchArg]) -> Result<DragPreviewState, UIKitError> {
    let class = "UIDragPreview";
    let mut fresh = DragPreviewState::default();
    match selector {
        "previewForURL:" | "previewForUrl:" | "initWithForURL:" | "initWithFor:" => {
            let (url, url_text) = widen_text_or_obj_arg(args, 0, class, "url")?;
            if url == 0 && url_text.is_empty() {
                return Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} url must not be nil"
                )));
            }
            fresh.url = url;
            fresh.url_text = url_text;
        }
        "previewForURL:title:" | "initWithForURL:title:" | "initWithFor:title:" => {
            let (url, url_text) = widen_text_or_obj_arg(args, 0, class, "url")?;
            if url == 0 && url_text.is_empty() {
                return Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} url must not be nil"
                )));
            }
            let (title, title_text) = widen_text_or_obj_arg(args, 1, class, "title")?;
            fresh.url = url;
            fresh.url_text = url_text;
            fresh.title = title;
            fresh.title_text = title_text;
        }
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIDragPreview unknown factory".into())),
    }
    Ok(fresh)
}

fn drag_preview_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 249. Real
    // view, parameters, URL and
    // title handles held as given,
    // nil clears where allowed. A
    // nil view or URL and wrong-
    // typed parts raise
    // NSInvalidArgumentException
    // and old values stay. No
    // preview renders or lifts.
    let class = "UIDragPreview";
    let state = rt.wave2.drag_previews.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.drag_previews.insert(handle, DragPreviewState::default());
            DispatchValue::Object(handle)
        }
        "initWithView:" | "initWithView:parameters:" => {
            let view = match widen_obj_arg(args, class, "view") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if view == 0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} view must not be nil"
                ))));
            }
            let parameters = if selector == "initWithView:parameters:" {
                match widen_obj_arg(&args[1.min(args.len())..], class, "parameters") { Ok(v) => v, Err(e) => return Some(Err(e)) }
            } else { 0 };
            let mut fresh = DragPreviewState::default();
            fresh.view = view;
            fresh.parameters = parameters;
            rt.wave2.drag_previews.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "initWithForURL:" | "initWithFor:" | "initWithForURL:title:" | "initWithFor:title:" => {
            let fresh = match drag_preview_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.drag_previews.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "view" => DispatchValue::Object(state.view),
        "parameters" => DispatchValue::Object(state.parameters),
        "url" | "URL" => {
            if !state.url_text.is_empty() {
                DispatchValue::Text(state.url_text.clone())
            } else {
                DispatchValue::Object(state.url)
            }
        }
        "title" => {
            if !state.title_text.is_empty() {
                DispatchValue::Text(state.title_text.clone())
            } else {
                DispatchValue::Object(state.title)
            }
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDragPreview: view={} parameters={} url={}>",
            state.view, state.parameters, state.url
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn drag_preview_parameters_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 250. Inherited
    // UIPreviewParameters values
    // held real, nil clears.
    // Wrong-typed parts and nil
    // text line rects raise
    // NSInvalidArgumentException
    // and old values stay. No
    // preview renders or lifts.
    let class = "UIDragPreviewParameters";
    let state = rt.wave2.drag_preview_parameters.get(&handle).cloned().unwrap_or_default();
    macro_rules! obj_prop {
        ($get:ident, $set:expr, $field:ident) => {
            match selector {
                stringify!($get) => return Some(Ok(DispatchValue::Object(state.$field))),
                $set => {
                    let v = match widen_obj_arg(args, class, stringify!($get)) { Ok(v) => v, Err(e) => return Some(Err(e)) };
                    rt.wave2.drag_preview_parameters.entry(handle).or_default().$field = v;
                    return Some(Ok(DispatchValue::Void));
                }
                _ => {}
            }
        };
    }
    obj_prop!(backgroundColor, "setBackgroundColor:", background_color);
    obj_prop!(visiblePath, "setVisiblePath:", visible_path);
    obj_prop!(shadowPath, "setShadowPath:", shadow_path);
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.drag_preview_parameters.insert(handle, DragPreviewParametersState::default());
            DispatchValue::Object(handle)
        }
        "initWithTextLineRects:" => {
            let mut fresh = DragPreviewParametersState::default();
            match args.first() {
                Some(DispatchArg::Objects(list)) => fresh.text_line_rects_list = list.clone(),
                Some(DispatchArg::Object(o)) if *o != 0 => fresh.text_line_rects = *o,
                Some(DispatchArg::Guest(g)) if *g != 0 => fresh.text_line_rects = *g,
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} textLineRects must not be nil"
                )))),
            }
            rt.wave2.drag_preview_parameters.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "textLineRects" => {
            if !state.text_line_rects_list.is_empty() {
                DispatchValue::Objects(state.text_line_rects_list.clone())
            } else {
                DispatchValue::Object(state.text_line_rects)
            }
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDragPreviewParameters: backgroundColor={} visiblePath={} shadowPath={}>",
            state.background_color, state.visible_path, state.shadow_path
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn drag_preview_target_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 251. Inherited
    // UIPreviewTarget container,
    // center and transform held
    // real, identity by default.
    // A nil container and wrong-
    // typed or non-finite parts
    // raise NSInvalidArgument-
    // Exception, old values stay.
    // No preview is targeted here.
    let class = "UIDragPreviewTarget";
    let state = rt.wave2.drag_preview_targets.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.drag_preview_targets.insert(handle, DragPreviewTargetState::default());
            DispatchValue::Object(handle)
        }
        "initWithContainer:center:" | "initWithContainer:center:transform:" => {
            let container = match widen_obj_arg(args, class, "container") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if container == 0 {
                return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} container must not be nil"
                ))));
            }
            let center = match args.get(1) {
                Some(DispatchArg::Point(pt)) if pt.x.is_finite() && pt.y.is_finite() => *pt,
                _ => return Some(Err(UIKitError::InvalidState(format!(
                    "NSInvalidArgumentException: {class} center must be a finite point"
                )))),
            };
            let mut fresh = DragPreviewTargetState::default();
            fresh.container = container;
            fresh.center = center;
            if selector == "initWithContainer:center:transform:" {
                match args.get(2) {
                    Some(DispatchArg::Transform(tr)) if tr.iter().all(|v| v.is_finite()) => {
                        fresh.transform = *tr;
                    }
                    _ => return Some(Err(UIKitError::InvalidState(format!(
                        "NSInvalidArgumentException: {class} transform must be finite"
                    )))),
                }
            }
            rt.wave2.drag_preview_targets.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "container" => DispatchValue::Object(state.container),
        "center" => DispatchValue::Point(state.center),
        "transform" => DispatchValue::Transform(state.transform),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDragPreviewTarget: container={} center=({}, {})>",
            state.container, state.center.x, state.center.y
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn widen_obj_at(args: &[DispatchArg], i: usize, class: &str, what: &str) -> Result<u64, UIKitError> {
    match args.get(i) {
        Some(DispatchArg::Object(o)) => Ok(*o),
        Some(DispatchArg::Guest(g)) => Ok(*g),
        None => Ok(0),
        _ => Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be an object or nil"
        ))),
    }
}

fn widen_num_at(args: &[DispatchArg], i: usize, class: &str, what: &str) -> Result<f64, UIKitError> {
    let v = match args.get(i) {
        Some(DispatchArg::Number(v)) => *v,
        Some(DispatchArg::Int(v)) => *v as f64,
        _ => {
            return Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} {what} must be a number"
            )))
        }
    };
    if !v.is_finite() {
        return Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be finite"
        )));
    }
    Ok(v)
}

fn widen_bool_at(args: &[DispatchArg], i: usize, class: &str, what: &str) -> Result<bool, UIKitError> {
    match args.get(i) {
        Some(DispatchArg::Bool(b)) => Ok(*b),
        Some(DispatchArg::Int(0)) => Ok(false),
        Some(DispatchArg::Int(1)) => Ok(true),
        _ => Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what} must be a boolean"
        ))),
    }
}

fn dynamic_animator_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 252. Reference
    // view / layout, delegate and
    // behaviors held real. Nil
    // reference view, layout,
    // behavior or item and wrong-
    // typed parts raise
    // NSInvalidArgumentException,
    // old values stay; nil delegate
    // clears. No physics runs: not
    // running, elapsed zero, no
    // layout attributes invented.
    let class = "UIDynamicAnimator";
    let state = rt.wave2.dynamic_animators.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            for b in &state.behaviors {
                if let Some(item) = rt.wave2.dynamic_item_behaviors.get_mut(b) {
                    if item.dynamic_animator == handle {
                        item.dynamic_animator = 0;
                    }
                }
            }
            rt.wave2.dynamic_animators.insert(handle, DynamicAnimatorState::default());
            DispatchValue::Object(handle)
        }
        "initWithReferenceView:" | "initWithCollectionViewLayout:" => {
            let what = if selector == "initWithReferenceView:" { "referenceView" } else { "collectionViewLayout" };
            let v = match widen_obj_at(args, 0, class, what) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid(&format!("{what} must not be nil"));
            }
            let mut fresh = DynamicAnimatorState::default();
            if selector == "initWithReferenceView:" {
                fresh.reference_view = v;
            } else {
                fresh.collection_layout = v;
            }
            rt.wave2.dynamic_animators.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "referenceView" => DispatchValue::Object(state.reference_view),
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let v = match widen_obj_at(args, 0, class, "delegate") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.dynamic_animators.entry(handle).or_default().delegate = v;
            DispatchValue::Void
        }
        "behaviors" => {
            if state.behaviors.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.behaviors.clone()) }
        }
        "addBehavior:" => {
            let v = match widen_obj_at(args, 0, class, "behavior") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("behavior must not be nil");
            }
            let entry = rt.wave2.dynamic_animators.entry(handle).or_default();
            if !entry.behaviors.contains(&v) {
                entry.behaviors.push(v);
            }
            if let Some(item) = rt.wave2.dynamic_item_behaviors.get_mut(&v) {
                item.dynamic_animator = handle;
            }
            DispatchValue::Void
        }
        "removeBehavior:" => {
            let v = match widen_obj_at(args, 0, class, "behavior") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("behavior must not be nil");
            }
            rt.wave2.dynamic_animators.entry(handle).or_default().behaviors.retain(|b| *b != v);
            if let Some(item) = rt.wave2.dynamic_item_behaviors.get_mut(&v) {
                if item.dynamic_animator == handle {
                    item.dynamic_animator = 0;
                }
            }
            DispatchValue::Void
        }
        "removeAllBehaviors" => {
            for b in &state.behaviors {
                if let Some(item) = rt.wave2.dynamic_item_behaviors.get_mut(b) {
                    if item.dynamic_animator == handle {
                        item.dynamic_animator = 0;
                    }
                }
            }
            rt.wave2.dynamic_animators.entry(handle).or_default().behaviors.clear();
            DispatchValue::Void
        }
        "isRunning" | "running" => dv_int(0),
        "elapsedTime" => DispatchValue::Double(0.0),
        "updateItemUsingCurrentState:" => {
            let v = match widen_obj_at(args, 0, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("item must not be nil");
            }
            DispatchValue::Void
        }
        "itemsInRect:" | "itemsIn:" => {
            match args.first() {
                Some(DispatchArg::Rect(r))
                    if r.origin.x.is_finite() && r.origin.y.is_finite()
                        && r.size.width.is_finite() && r.size.height.is_finite() => {}
                _ => return invalid("rect must be finite"),
            }
            DispatchValue::Objects(Vec::new())
        }
        "layoutAttributesForCellAtIndexPath:" | "layoutAttributesForCellAt:" => {
            let v = match widen_obj_at(args, 0, class, "indexPath") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("indexPath must not be nil");
            }
            DispatchValue::Object(0)
        }
        "layoutAttributesForSupplementaryViewOfKind:atIndexPath:"
        | "layoutAttributesForSupplementaryViewOfKind:at:"
        | "layoutAttributesForDecorationViewOfKind:atIndexPath:"
        | "layoutAttributesForDecorationViewOfKind:at:" => {
            let kind_ok = matches!(args.first(), Some(DispatchArg::Text(t)) if !t.is_empty())
                || matches!(args.first(), Some(DispatchArg::Object(o)) if *o != 0)
                || matches!(args.first(), Some(DispatchArg::Guest(g)) if *g != 0);
            let v = match widen_obj_at(args, 1, class, "indexPath") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if !kind_ok || v == 0 {
                return invalid("kind and indexPath must not be nil");
            }
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDynamicAnimator: referenceView={} behaviors={} running=0>",
            state.reference_view, state.behaviors.len()
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn dynamic_item_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 253. Inherited
    // UIDynamicBehavior child
    // behaviors, animator and
    // action plus items, physical
    // properties and accumulated
    // velocities held real. Nil
    // items/item/child, wrong-typed
    // parts and out-of-range values
    // raise NSInvalidArgument-
    // Exception, old values stay;
    // nil action/animator clears.
    // No physics is performed.
    let class = "UIDynamicItemBehavior";
    let state = rt.wave2.dynamic_item_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    macro_rules! num_prop {
        ($get:expr, $set:expr, $field:ident, $check:expr) => {
            match selector {
                $get => return Some(Ok(DispatchValue::Double(state.$field))),
                $set => {
                    let v = match widen_num_at(args, 0, class, $get) { Ok(v) => v, Err(e) => return Some(Err(e)) };
                    let ok: fn(f64) -> bool = $check;
                    if !ok(v) {
                        return invalid(&format!("{} is out of range", $get));
                    }
                    rt.wave2.dynamic_item_behaviors.entry(handle).or_default().$field = v;
                    return Some(Ok(DispatchValue::Void));
                }
                _ => {}
            }
        };
    }
    num_prop!("density", "setDensity:", density, |v| v > 0.0);
    num_prop!("elasticity", "setElasticity:", elasticity, |v| (0.0..=1.0).contains(&v));
    num_prop!("friction", "setFriction:", friction, |v| (0.0..=1.0).contains(&v));
    num_prop!("resistance", "setResistance:", resistance, |v| v >= 0.0);
    num_prop!("angularResistance", "setAngularResistance:", angular_resistance, |v| v >= 0.0);
    num_prop!("charge", "setCharge:", charge, |_| true);
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.dynamic_item_behaviors.insert(handle, DynamicItemBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "initWithItems:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return invalid("items must not be nil"),
            };
            if items.contains(&0) {
                return invalid("items must not contain nil");
            }
            let mut fresh = DynamicItemBehaviorState::default();
            fresh.items = items;
            rt.wave2.dynamic_item_behaviors.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "addItem:" | "removeItem:" => {
            let v = match widen_obj_at(args, 0, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.dynamic_item_behaviors.entry(handle).or_default();
            if selector == "addItem:" {
                if !entry.items.contains(&v) {
                    entry.items.push(v);
                }
            } else {
                entry.items.retain(|i| *i != v);
            }
            DispatchValue::Void
        }
        "childBehaviors" => {
            if state.child_behaviors.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.child_behaviors.clone()) }
        }
        "addChildBehavior:" | "removeChildBehavior:" => {
            let v = match widen_obj_at(args, 0, class, "childBehavior") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if v == 0 {
                return invalid("childBehavior must not be nil");
            }
            let entry = rt.wave2.dynamic_item_behaviors.entry(handle).or_default();
            if selector == "addChildBehavior:" {
                if !entry.child_behaviors.contains(&v) {
                    entry.child_behaviors.push(v);
                }
            } else {
                entry.child_behaviors.retain(|i| *i != v);
            }
            DispatchValue::Void
        }
        "dynamicAnimator" => DispatchValue::Object(state.dynamic_animator),
        "willMoveToAnimator:" | "willMoveTo:" => {
            let v = match widen_obj_at(args, 0, class, "animator") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.dynamic_item_behaviors.entry(handle).or_default().dynamic_animator = v;
            DispatchValue::Void
        }
        "action" => DispatchValue::Object(state.action),
        "setAction:" => {
            let v = match widen_obj_at(args, 0, class, "action") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.dynamic_item_behaviors.entry(handle).or_default().action = v;
            DispatchValue::Void
        }
        "allowsRotation" => dv_int(i64::from(state.allows_rotation)),
        "setAllowsRotation:" => {
            let v = match widen_bool_at(args, 0, class, "allowsRotation") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.dynamic_item_behaviors.entry(handle).or_default().allows_rotation = v;
            DispatchValue::Void
        }
        "anchored" | "isAnchored" => dv_int(i64::from(state.anchored)),
        "setAnchored:" => {
            let v = match widen_bool_at(args, 0, class, "anchored") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            rt.wave2.dynamic_item_behaviors.entry(handle).or_default().anchored = v;
            DispatchValue::Void
        }
        "addLinearVelocity:forItem:" | "addLinearVelocity:for:" => {
            let point = match args.first() {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
                _ => return invalid("linearVelocity must be a finite point"),
            };
            let item = match widen_obj_at(args, 1, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.dynamic_item_behaviors.entry(handle).or_default();
            if let Some(slot) = entry.linear_velocities.iter_mut().find(|(i, _, _)| *i == item) {
                slot.1 += point.x as f64;
                slot.2 += point.y as f64;
            } else {
                entry.linear_velocities.push((item, point.x as f64, point.y as f64));
            }
            DispatchValue::Void
        }
        "linearVelocityForItem:" | "linearVelocityFor:" => {
            let item = match widen_obj_at(args, 0, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if item == 0 {
                return invalid("item must not be nil");
            }
            let (x, y) = state.linear_velocities.iter()
                .find(|(i, _, _)| *i == item)
                .map(|(_, x, y)| (*x, *y))
                .unwrap_or((0.0, 0.0));
            DispatchValue::Point(coregraphics::CGPoint::new(x as f32, y as f32))
        }
        "addAngularVelocity:forItem:" | "addAngularVelocity:for:" => {
            let v = match widen_num_at(args, 0, class, "angularVelocity") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let item = match widen_obj_at(args, 1, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.dynamic_item_behaviors.entry(handle).or_default();
            if let Some(slot) = entry.angular_velocities.iter_mut().find(|(i, _)| *i == item) {
                slot.1 += v;
            } else {
                entry.angular_velocities.push((item, v));
            }
            DispatchValue::Void
        }
        "angularVelocityForItem:" | "angularVelocityFor:" => {
            let item = match widen_obj_at(args, 0, class, "item") { Ok(v) => v, Err(e) => return Some(Err(e)) };
            if item == 0 {
                return invalid("item must not be nil");
            }
            DispatchValue::Double(state.angular_velocities.iter()
                .find(|(i, _)| *i == item)
                .map(|(_, v)| *v)
                .unwrap_or(0.0))
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDynamicItemBehavior: items={} density={} elasticity={}>",
            state.items.len(), state.density, state.elasticity
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn dynamic_item_group_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 254. Items and
    // UIDynamicItem bounds, center
    // and transform held real. Nil
    // items, nil item inside, and
    // wrong-typed or non-finite
    // parts raise NSInvalidArgument-
    // Exception, old values stay.
    // No physics is performed.
    let class = "UIDynamicItemGroup";
    let state = rt.wave2.dynamic_item_groups.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.dynamic_item_groups.insert(handle, DynamicItemGroupState::default());
            DispatchValue::Object(handle)
        }
        "initWithItems:" => {
            let items = match args.first() {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => return invalid("items must not be nil"),
            };
            if items.contains(&0) {
                return invalid("items must not contain nil");
            }
            let mut fresh = DynamicItemGroupState::default();
            fresh.items = items;
            rt.wave2.dynamic_item_groups.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "bounds" => DispatchValue::Rect(state.bounds),
        "setBounds:" => {
            let rect = match args.first() {
                Some(DispatchArg::Rect(r))
                    if r.origin.x.is_finite() && r.origin.y.is_finite()
                        && r.size.width.is_finite() && r.size.height.is_finite()
                        && r.size.width >= 0.0 && r.size.height >= 0.0 => *r,
                _ => return invalid("bounds must be a finite rect"),
            };
            rt.wave2.dynamic_item_groups.entry(handle).or_default().bounds = rect;
            DispatchValue::Void
        }
        "center" => DispatchValue::Point(state.center),
        "setCenter:" => {
            let point = match args.first() {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
                _ => return invalid("center must be a finite point"),
            };
            rt.wave2.dynamic_item_groups.entry(handle).or_default().center = point;
            DispatchValue::Void
        }
        "transform" => DispatchValue::Transform(state.transform),
        "setTransform:" => {
            let t = match args.first() {
                Some(DispatchArg::Transform(t)) if t.iter().all(|v| v.is_finite()) => *t,
                _ => return invalid("transform must be finite"),
            };
            rt.wave2.dynamic_item_groups.entry(handle).or_default().transform = t;
            DispatchValue::Void
        }
        "collisionBoundsType" => dv_int(0),
        "collisionBoundingPath" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIDynamicItemGroup: items={} center=({}, {})>",
            state.items.len(), state.center.x, state.center.y
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn edit_menu_configuration_state(args: &[DispatchArg]) -> Result<EditMenuConfigurationState, UIKitError> {
    let class = "UIEditMenuConfiguration";
    let (identifier, identifier_text) = match args.first() {
        Some(DispatchArg::Object(o)) if *o != 0 => (*o, String::new()),
        Some(DispatchArg::Guest(g)) if *g != 0 => (*g, String::new()),
        Some(DispatchArg::Text(t)) if !t.is_empty() => (0, t.clone()),
        _ => {
            return Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} identifier must not be nil"
            )))
        }
    };
    let source_point = match args.get(1) {
        Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
        _ => {
            return Err(UIKitError::InvalidState(format!(
                "NSInvalidArgumentException: {class} sourcePoint must be a finite point"
            )))
        }
    };
    Ok(EditMenuConfigurationState {
        identifier,
        identifier_text,
        source_point,
        preferred_arrow_direction: 0,
    })
}

fn edit_menu_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 255. Identifier,
    // source point and preferred
    // arrow direction held real.
    // Nil identifier, wrong-typed
    // or non-finite point and
    // out-of-range direction raise
    // NSInvalidArgumentException,
    // old values stay. No menu is
    // presented or faked here.
    let class = "UIEditMenuConfiguration";
    let state = rt.wave2.edit_menu_configurations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.edit_menu_configurations.insert(handle, EditMenuConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "initWithIdentifier:sourcePoint:" => {
            let fresh = match edit_menu_configuration_state(args) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            rt.wave2.edit_menu_configurations.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "identifier" => {
            if !state.identifier_text.is_empty() {
                DispatchValue::Text(state.identifier_text.clone())
            } else {
                DispatchValue::Object(state.identifier)
            }
        }
        "sourcePoint" => DispatchValue::Point(state.source_point),
        "preferredArrowDirection" => dv_int(state.preferred_arrow_direction),
        "setPreferredArrowDirection:" => {
            let v = match args.first() {
                Some(DispatchArg::Int(v)) => *v,
                Some(DispatchArg::Number(v)) if v.fract() == 0.0 => *v as i64,
                _ => return invalid("preferredArrowDirection must be an integer"),
            };
            if !(0..=4).contains(&v) {
                return invalid("preferredArrowDirection is out of range");
            }
            rt.wave2.edit_menu_configurations.entry(handle).or_default().preferred_arrow_direction = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIEditMenuConfiguration: identifier={} sourcePoint=({}, {}) arrow={}>",
            state.identifier, state.source_point.x, state.source_point.y,
            state.preferred_arrow_direction
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn attribution_part(arg: Option<&DispatchArg>) -> Option<(u64, String)> {
    match arg {
        Some(DispatchArg::Object(o)) if *o != 0 => Some((*o, String::new())),
        Some(DispatchArg::Guest(g)) if *g != 0 => Some((*g, String::new())),
        Some(DispatchArg::Text(t)) if !t.is_empty() => Some((0, t.clone())),
        _ => None,
    }
}

fn attribution_value(handle: u64, text: &str) -> DispatchValue {
    if text.is_empty() {
        DispatchValue::Object(handle)
    } else {
        DispatchValue::Text(text.to_string())
    }
}

fn event_attribution_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 256. Source
    // identifier, destination
    // URL, source description
    // and purchaser held real.
    // Nil or wrong-typed parts
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. Report endpoint is
    // system-set and stays nil;
    // nothing is reported.
    let class = "UIEventAttribution";
    let state = rt.wave2.event_attributions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.event_attributions.insert(handle, EventAttributionState::default());
            DispatchValue::Object(handle)
        }
        "initWithSourceIdentifier:destinationURL:sourceDescription:purchaser:" => {
            let parts = [
                attribution_part(args.first()),
                attribution_part(args.get(1)),
                attribution_part(args.get(2)),
                attribution_part(args.get(3)),
            ];
            if parts.iter().any(|p| p.is_none()) {
                return invalid("sourceIdentifier, destinationURL, sourceDescription and purchaser must not be nil");
            }
            let [a, b, c, d] = parts.map(|p| p.unwrap());
            rt.wave2.event_attributions.insert(handle, EventAttributionState {
                source_identifier: a.0,
                source_identifier_text: a.1,
                destination_url: b.0,
                destination_url_text: b.1,
                source_description: c.0,
                source_description_text: c.1,
                purchaser: d.0,
                purchaser_text: d.1,
            });
            DispatchValue::Object(handle)
        }
        "sourceIdentifier" => attribution_value(state.source_identifier, &state.source_identifier_text),
        "destinationURL" => attribution_value(state.destination_url, &state.destination_url_text),
        "sourceDescription" => attribution_value(state.source_description, &state.source_description_text),
        "purchaser" => attribution_value(state.purchaser, &state.purchaser_text),
        "reportEndpoint" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIEventAttribution: sourceIdentifier={} purchaser={}>",
            state.source_identifier, state.purchaser
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn field_behavior_state(selector: &str, args: &[DispatchArg]) -> Result<FieldBehaviorState, UIKitError> {
    // Kind: 1 drag, 2 electric,
    // 3 magnetic, 4 noise,
    // 5 radial gravity, 6 linear
    // gravity, 7 spring,
    // 8 turbulence, 9 velocity,
    // 10 vortex, 11 custom block.
    let class = "UIFieldBehavior";
    let err = |what: &str| UIKitError::InvalidState(format!(
        "NSInvalidArgumentException: {class} {what}"
    ));
    let mut fresh = FieldBehaviorState::default();
    let num = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 => Some(*v),
        Some(DispatchArg::Int(v)) if *v >= 0 => Some(*v as f64),
        _ => None,
    };
    let point = |i: usize| match args.get(i) {
        Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => Some(*p),
        _ => None,
    };
    match selector {
        "dragField" => fresh.kind = 1,
        "electricField" => fresh.kind = 2,
        "magneticField" => fresh.kind = 3,
        "springField" => fresh.kind = 7,
        "vortexField" => fresh.kind = 10,
        "noiseFieldSmoothness:animationSpeed:" | "noiseFieldWithSmoothness:animationSpeed:" => {
            fresh.kind = 4;
            fresh.smoothness = num(0).ok_or_else(|| err("smoothness must be finite and non-negative"))?;
            fresh.animation_speed = num(1).ok_or_else(|| err("animationSpeed must be finite and non-negative"))?;
        }
        "turbulenceFieldSmoothness:animationSpeed:" | "turbulenceFieldWithSmoothness:animationSpeed:" => {
            fresh.kind = 8;
            fresh.smoothness = num(0).ok_or_else(|| err("smoothness must be finite and non-negative"))?;
            fresh.animation_speed = num(1).ok_or_else(|| err("animationSpeed must be finite and non-negative"))?;
        }
        "radialGravityFieldPosition:" | "radialGravityFieldWithPosition:" => {
            fresh.kind = 5;
            fresh.position = point(0).ok_or_else(|| err("position must be a finite point"))?;
        }
        "linearGravityFieldDirection:" | "linearGravityFieldWithVector:" => {
            fresh.kind = 6;
            fresh.direction = point(0).ok_or_else(|| err("direction must be a finite vector"))?;
        }
        "velocityFieldDirection:" | "velocityFieldWithVector:" => {
            fresh.kind = 9;
            fresh.direction = point(0).ok_or_else(|| err("direction must be a finite vector"))?;
        }
        "fieldEvaluationBlock:" | "fieldWithEvaluationBlock:" => {
            fresh.kind = 11;
            fresh.evaluation_block = match args.first() {
                Some(DispatchArg::Object(o)) if *o != 0 => *o,
                Some(DispatchArg::Guest(g)) if *g != 0 => *g,
                _ => return Err(err("evaluation block must not be nil")),
            };
        }
        _ => return Err(err("unknown field form")),
    }
    Ok(fresh)
}

fn field_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 257. Field
    // kind, items, position,
    // region, strength, falloff,
    // minimum radius, direction,
    // smoothness, animation
    // speed and block held real.
    // Nil or wrong-typed or
    // negative/non-finite parts
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. No force evaluated.
    let class = "UIFieldBehavior";
    let state = rt.wave2.field_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let is_form = matches!(selector,
        "dragField" | "electricField" | "magneticField" | "springField" | "vortexField"
        | "noiseFieldSmoothness:animationSpeed:" | "turbulenceFieldSmoothness:animationSpeed:"
        | "radialGravityFieldPosition:" | "linearGravityFieldDirection:"
        | "velocityFieldDirection:" | "fieldEvaluationBlock:");
    if is_form {
        let fresh = match field_behavior_state(selector, args) {
            Ok(v) => v,
            Err(e) => return Some(Err(e)),
        };
        rt.wave2.field_behaviors.insert(handle, fresh);
        return Some(Ok(DispatchValue::Object(handle)));
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.field_behaviors.insert(handle, FieldBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "items" => {
            if state.items.is_empty() { DispatchValue::Object(0) } else { DispatchValue::Objects(state.items.clone()) }
        }
        "addItem:" => {
            let item = object_arg(args, 0);
            if item == 0 {
                return invalid("item must not be nil");
            }
            let entry = rt.wave2.field_behaviors.entry(handle).or_default();
            if !entry.items.contains(&item) {
                entry.items.push(item);
            }
            DispatchValue::Void
        }
        "removeItem:" => {
            let item = object_arg(args, 0);
            if item == 0 {
                return invalid("item must not be nil");
            }
            rt.wave2.field_behaviors.entry(handle).or_default().items.retain(|i| *i != item);
            DispatchValue::Void
        }
        "position" => DispatchValue::Point(state.position),
        "setPosition:" => {
            let point = match args.first() {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
                _ => return invalid("position must be a finite point"),
            };
            rt.wave2.field_behaviors.entry(handle).or_default().position = point;
            DispatchValue::Void
        }
        "direction" => DispatchValue::Point(state.direction),
        "setDirection:" => {
            let point = match args.first() {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
                _ => return invalid("direction must be a finite vector"),
            };
            rt.wave2.field_behaviors.entry(handle).or_default().direction = point;
            DispatchValue::Void
        }
        "region" => DispatchValue::Object(state.region),
        "setRegion:" => {
            let region = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                _ => return invalid("region must be an object or nil"),
            };
            rt.wave2.field_behaviors.entry(handle).or_default().region = region;
            DispatchValue::Void
        }
        "strength" => DispatchValue::Double(state.strength),
        "falloff" => DispatchValue::Double(state.falloff),
        "minimumRadius" => DispatchValue::Double(state.minimum_radius),
        "smoothness" => DispatchValue::Double(state.smoothness),
        "animationSpeed" => DispatchValue::Double(state.animation_speed),
        "setStrength:" | "setFalloff:" | "setMinimumRadius:" | "setSmoothness:" | "setAnimationSpeed:" => {
            let v = match args.first() {
                Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 => *v,
                Some(DispatchArg::Int(v)) if *v >= 0 => *v as f64,
                _ => return invalid("value must be finite and non-negative"),
            };
            let entry = rt.wave2.field_behaviors.entry(handle).or_default();
            match selector {
                "setStrength:" => entry.strength = v,
                "setFalloff:" => entry.falloff = v,
                "setMinimumRadius:" => entry.minimum_radius = v,
                "setSmoothness:" => entry.smoothness = v,
                _ => entry.animation_speed = v,
            }
            DispatchValue::Void
        }
        "fieldEvaluationBlock" => DispatchValue::Object(state.evaluation_block),
        "setFieldEvaluationBlock:" => {
            let block = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                _ => return invalid("evaluation block must be an object or nil"),
            };
            rt.wave2.field_behaviors.entry(handle).or_default().evaluation_block = block;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIFieldBehavior: kind={} items={} strength={}>",
            state.kind, state.items.len(), state.strength
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn focus_effect_state(selector: &str, args: &[DispatchArg]) -> Result<FocusEffectState, UIKitError> {
    // Kind: 1 path, 2 rect,
    // 3 rounded rect.
    let class = "UIFocusHaloEffect";
    let err = |what: &str| UIKitError::InvalidState(format!(
        "NSInvalidArgumentException: {class} {what}"
    ));
    let mut fresh = FocusEffectState::default();
    let rect = |i: usize| match args.get(i) {
        Some(DispatchArg::Rect(r))
            if r.origin.x.is_finite() && r.origin.y.is_finite()
                && r.size.width.is_finite() && r.size.height.is_finite()
                && r.size.width >= 0.0 && r.size.height >= 0.0 => Some(*r),
        _ => None,
    };
    match selector {
        "initWithPath:" | "effectWithPath:" => {
            fresh.kind = 1;
            fresh.path = match args.first() {
                Some(DispatchArg::Object(o)) if *o != 0 => *o,
                Some(DispatchArg::Guest(g)) if *g != 0 => *g,
                _ => return Err(err("path must not be nil")),
            };
        }
        "initWithRect:" | "effectWithRect:" => {
            fresh.kind = 2;
            fresh.rect = rect(0).ok_or_else(|| err("rect must be finite with non-negative size"))?;
        }
        "initWithRoundedRect:cornerRadius:curve:"
        | "effectWithRoundedRect:cornerRadius:curve:" => {
            fresh.kind = 3;
            fresh.rect = rect(0).ok_or_else(|| err("rect must be finite with non-negative size"))?;
            fresh.corner_radius = match args.get(1) {
                Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 => *v,
                Some(DispatchArg::Int(v)) if *v >= 0 => *v as f64,
                _ => return Err(err("cornerRadius must be finite and non-negative")),
            };
            fresh.curve = match args.get(2) {
                Some(DispatchArg::Int(v)) if (0..=1).contains(v) => *v,
                Some(DispatchArg::Number(v)) if *v == 0.0 || *v == 1.0 => *v as i64,
                _ => return Err(err("curve is out of range")),
            };
        }
        _ => return Err(err("unknown halo form")),
    }
    Ok(fresh)
}

fn focus_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg], halo: bool) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 258+259.
    // Halo kind, path, rect,
    // corner radius, curve,
    // container/reference views
    // and position held real.
    // Nil or wrong-typed or
    // negative/non-finite parts
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. No halo is drawn.
    let class = if halo { "UIFocusHaloEffect" } else { "UIFocusEffect" };
    let state = if halo {
        rt.wave2.focus_halo_effects.get(&handle).cloned().unwrap_or_default()
    } else {
        rt.wave2.focus_effects.get(&handle).cloned().unwrap_or_default()
    };
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    if halo && matches!(selector,
        "initWithPath:" | "initWithRect:"
        | "initWithRoundedRect:cornerRadius:curve:") {
        let fresh = match focus_effect_state(selector, args) {
            Ok(v) => v,
            Err(e) => return Some(Err(e)),
        };
        rt.wave2.focus_halo_effects.insert(handle, fresh);
        return Some(Ok(DispatchValue::Object(handle)));
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            if halo {
                rt.wave2.focus_halo_effects.insert(handle, FocusEffectState::default());
            } else {
                rt.wave2.focus_effects.insert(handle, FocusEffectState::default());
            }
            DispatchValue::Object(handle)
        }
        "effect" => DispatchValue::Object(handle),
        "path" if halo => DispatchValue::Object(state.path),
        "rect" if halo => DispatchValue::Rect(state.rect),
        "cornerRadius" if halo => DispatchValue::Double(state.corner_radius),
        "curve" if halo => dv_int(state.curve),
        "containerView" if halo => DispatchValue::Object(state.container_view),
        "referenceView" if halo => DispatchValue::Object(state.reference_view),
        "position" if halo => dv_int(state.position),
        "automatic" if halo => dv_int(0),
        "outside" if halo => dv_int(1),
        "inside" if halo => dv_int(2),
        "initWithRawValue:" if halo => {
            let v = match args.first() {
                Some(DispatchArg::Int(v)) if (0..=2).contains(v) => *v,
                Some(DispatchArg::Number(v)) if *v == 0.0 || *v == 1.0 || *v == 2.0 => *v as i64,
                _ => return invalid("position raw value is out of range"),
            };
            rt.wave2.focus_halo_effects.entry(handle).or_default().position = v;
            DispatchValue::Object(handle)
        }
        "setContainerView:" | "setReferenceView:" if halo => {
            let view = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                _ => return invalid("view must be an object or nil"),
            };
            let entry = rt.wave2.focus_halo_effects.entry(handle).or_default();
            if selector == "setContainerView:" {
                entry.container_view = view;
            } else {
                entry.reference_view = view;
            }
            DispatchValue::Void
        }
        "setPosition:" if halo => {
            let v = match args.first() {
                Some(DispatchArg::Int(v)) if (0..=2).contains(v) => *v,
                Some(DispatchArg::Number(v)) if *v == 0.0 || *v == 1.0 || *v == 2.0 => *v as i64,
                _ => return invalid("position is out of range"),
            };
            rt.wave2.focus_halo_effects.entry(handle).or_default().position = v;
            DispatchValue::Void
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<{class}: kind={} position={} cornerRadius={}>",
            state.kind, state.position, state.corner_radius
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn focus_movement_hint_state(args: &[DispatchArg]) -> Result<FocusMovementHintState, UIKitError> {
    let err = |what: &str| UIKitError::InvalidState(format!(
        "NSInvalidArgumentException: UIFocusMovementHint {what}"
    ));
    let vector = |i: usize| match args.get(i) {
        Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => Some(*p),
        _ => None,
    };
    let transform = |i: usize| match args.get(i) {
        Some(DispatchArg::Transform3D(t)) if t.iter().all(|v| v.is_finite()) => Some(*t),
        _ => None,
    };
    Ok(FocusMovementHintState {
        movement_direction: vector(0).ok_or_else(|| err("movementDirection must be a finite vector"))?,
        translation: vector(1).ok_or_else(|| err("translation must be a finite vector"))?,
        rotation: vector(2).ok_or_else(|| err("rotation must be a finite vector"))?,
        interaction_transform: transform(3).ok_or_else(|| err("interactionTransform must be finite"))?,
        perspective_transform: transform(4).ok_or_else(|| err("perspectiveTransform must be finite"))?,
    })
}

fn focus_movement_hint_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 260.
    // Vectors and transforms
    // held real; non-finite or
    // wrong-typed parts raise
    // NSInvalidArgumentException,
    // old values stay. No focus
    // move is performed.
    let state = rt.wave2.focus_movement_hints.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIFocusMovementHint {what}"
        ))))
    };
    if selector == "initWithMovementDirection:translation:rotation:interactionTransform:perspectiveTransform:" {
        let fresh = match focus_movement_hint_state(args) {
            Ok(v) => v,
            Err(e) => return Some(Err(e)),
        };
        rt.wave2.focus_movement_hints.insert(handle, fresh);
        return Some(Ok(DispatchValue::Object(handle)));
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.focus_movement_hints.insert(handle, FocusMovementHintState::default());
            DispatchValue::Object(handle)
        }
        "movementDirection" => DispatchValue::Point(state.movement_direction),
        "translation" => DispatchValue::Point(state.translation),
        "rotation" => DispatchValue::Point(state.rotation),
        "interactionTransform" => DispatchValue::Transform3D(state.interaction_transform),
        "perspectiveTransform" => DispatchValue::Transform3D(state.perspective_transform),
        "setMovementDirection:" | "setTranslation:" | "setRotation:" => {
            let v = match args.first() {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => *p,
                _ => return invalid("vector must be finite"),
            };
            let entry = rt.wave2.focus_movement_hints.entry(handle).or_default();
            match selector {
                "setMovementDirection:" => entry.movement_direction = v,
                "setTranslation:" => entry.translation = v,
                _ => entry.rotation = v,
            }
            DispatchValue::Void
        }
        "setInteractionTransform:" | "setPerspectiveTransform:" => {
            let v = match args.first() {
                Some(DispatchArg::Transform3D(t)) if t.iter().all(|x| x.is_finite()) => *t,
                _ => return invalid("transform must be finite"),
            };
            let entry = rt.wave2.focus_movement_hints.entry(handle).or_default();
            if selector == "setInteractionTransform:" {
                entry.interaction_transform = v;
            } else {
                entry.perspective_transform = v;
            }
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIFocusMovementHint");
            rt.wave2.focus_movement_hints.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIFocusMovementHint: direction=({}, {}) translation=({}, {}) rotation=({}, {})>",
            state.movement_direction.x, state.movement_direction.y,
            state.translation.x, state.translation.y,
            state.rotation.x, state.rotation.y
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn hinge_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 261.
    // Angle (radians) and
    // status held real;
    // negative/non-finite angle
    // or out-of-range status
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. No hinge hardware
    // is read or faked.
    let state = rt.wave2.hinges.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIHinge {what}"
        ))))
    };
    let angle = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 => Some(*v),
        Some(DispatchArg::Int(v)) if *v >= 0 => Some(*v as f64),
        _ => None,
    };
    let status = |i: usize| match args.get(i) {
        Some(DispatchArg::Int(v)) if (0..=3).contains(v) => Some(*v),
        Some(DispatchArg::Number(v)) if *v == 0.0 || *v == 1.0 || *v == 2.0 || *v == 3.0 => Some(*v as i64),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.hinges.insert(handle, HingeState::default());
            DispatchValue::Object(handle)
        }
        "initWithAngle:status:" => {
            let a = match angle(0) { Some(v) => v, None => return invalid("angle must be finite and non-negative") };
            let s = match status(1) { Some(v) => v, None => return invalid("status is out of range") };
            rt.wave2.hinges.insert(handle, HingeState { angle: a, status: s });
            DispatchValue::Object(handle)
        }
        "initWithRawValue:" => {
            let s = match status(0) { Some(v) => v, None => return invalid("status raw value is out of range") };
            rt.wave2.hinges.entry(handle).or_default().status = s;
            DispatchValue::Object(handle)
        }
        "angle" => DispatchValue::Double(state.angle),
        "setAngle:" => {
            let a = match angle(0) { Some(v) => v, None => return invalid("angle must be finite and non-negative") };
            rt.wave2.hinges.entry(handle).or_default().angle = a;
            DispatchValue::Void
        }
        "status" => dv_int(state.status),
        "setStatus:" => {
            let s = match status(0) { Some(v) => v, None => return invalid("status is out of range") };
            rt.wave2.hinges.entry(handle).or_default().status = s;
            DispatchValue::Void
        }
        "unknown" => dv_int(0),
        "closed" => dv_int(1),
        "partiallyOpen" => dv_int(2),
        "fullyOpen" => dv_int(3),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIHinge: angle={} status={}>", state.angle, state.status
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn hover_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg], kind: i64) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 262+263,
    // lift added 264. Kind held
    // real, fixed by class
    // (0 automatic, 1 highlight,
    // 2 lift); re-init restores
    // it. No hover is tracked
    // or drawn.
    let name = match kind {
        1 => "UIHoverHighlightEffect",
        2 => "UIHoverLiftEffect",
        _ => "UIHoverAutomaticEffect",
    };
    let state = match kind {
        1 => rt.wave2.hover_highlight_effects.get(&handle).cloned(),
        2 => rt.wave2.hover_lift_effects.get(&handle).cloned(),
        _ => rt.wave2.hover_automatic_effects.get(&handle).cloned(),
    }
    .unwrap_or(HoverEffectState { kind });
    let insert = |rt: &mut UIKitRuntime, h: u64, s: HoverEffectState| match kind {
        1 => { rt.wave2.hover_highlight_effects.insert(h, s); }
        2 => { rt.wave2.hover_lift_effects.insert(h, s); }
        _ => { rt.wave2.hover_automatic_effects.insert(h, s); }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            insert(rt, handle, HoverEffectState { kind });
            DispatchValue::Object(handle)
        }
        "kind" => dv_int(state.kind),
        "automatic" => dv_int(i64::from(state.kind == 0)),
        "highlight" => dv_int(i64::from(state.kind == 1)),
        "lift" => dv_int(i64::from(state.kind == 2)),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux(name);
            insert(rt, copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<{name}: kind={}>", state.kind
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn hover_style_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 265.
    // Effect/shape handles and
    // enabled held real; copy
    // keeps them, re-init
    // clears to automatic.
    // No hover tracked/drawn.
    let state = rt.wave2.hover_styles.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.hover_styles.insert(handle, HoverStyleState::default());
            DispatchValue::Object(handle)
        }
        "initWithEffect:shape:" => {
            rt.wave2.hover_styles.insert(handle, HoverStyleState {
                effect: object_arg(args, 0),
                shape: object_arg(args, 1),
                enabled: true,
            });
            DispatchValue::Object(handle)
        }
        "initWithShape:" => {
            rt.wave2.hover_styles.insert(handle, HoverStyleState {
                effect: 0,
                shape: object_arg(args, 0),
                enabled: true,
            });
            DispatchValue::Object(handle)
        }
        "effect" => DispatchValue::Object(state.effect),
        "shape" => DispatchValue::Object(state.shape),
        "isEnabled" => dv_int(i64::from(state.enabled)),
        "setEnabled:" => {
            let mut next = state.clone();
            next.enabled = bool_arg(args, 0);
            rt.wave2.hover_styles.insert(handle, next);
            DispatchValue::Int(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIHoverStyle");
            rt.wave2.hover_styles.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIHoverStyle: effect={} shape={} enabled={}>",
            state.effect, state.shape, state.enabled
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn hover_effect_layer_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 266.
    // Container/style handles
    // held real; copy keeps
    // them, re-init clears.
    // No layer drawn/composited.
    let state = rt.wave2.hover_effect_layers.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.hover_effect_layers.insert(handle, HoverEffectLayerState::default());
            DispatchValue::Object(handle)
        }
        "initWithContainerView:style:" => {
            rt.wave2.hover_effect_layers.insert(handle, HoverEffectLayerState {
                container_view: object_arg(args, 0),
                hover_style: object_arg(args, 1),
            });
            DispatchValue::Object(handle)
        }
        "containerView" => DispatchValue::Object(state.container_view),
        "hoverStyle" => DispatchValue::Object(state.hover_style),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIHoverEffectLayer");
            rt.wave2.hover_effect_layers.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIHoverEffectLayer: containerView={} hoverStyle={}>",
            state.container_view, state.hover_style
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn pencil_hover_pose_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 267.
    // Read-only pose values
    // held real; plain init
    // zeros, copy keeps them.
    // No pencil is tracked.
    let state = rt.wave2.pencil_hover_poses.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pencil_hover_poses.insert(handle, PencilHoverPoseState::default());
            DispatchValue::Object(handle)
        }
        "location" => DispatchValue::Point(CGPoint::new(state.location_x as f32, state.location_y as f32)),
        "zOffset" => DispatchValue::Double(state.z_offset),
        "altitudeAngle" => DispatchValue::Double(state.altitude_angle),
        "azimuthAngle" => DispatchValue::Double(state.azimuth_angle),
        "azimuthUnitVector" => DispatchValue::Point(CGPoint::new(state.azimuth_x as f32, state.azimuth_y as f32)),
        "rollAngle" => DispatchValue::Double(state.roll_angle),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPencilHoverPose");
            rt.wave2.pencil_hover_poses.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPencilHoverPose: location=({},{}) zOffset={} altitudeAngle={} azimuthAngle={} rollAngle={}>",
            state.location_x, state.location_y, state.z_offset,
            state.altitude_angle, state.azimuth_angle, state.roll_angle
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn focus_guide_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 268.
    // Enabled/preferred handles
    // held real; copy keeps
    // them, re-init resets.
    // No focus is moved.
    let state = rt.wave2.focus_guides.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.focus_guides.insert(handle, FocusGuideState::default());
            DispatchValue::Object(handle)
        }
        "enabled" | "isEnabled" => dv_int(i64::from(state.enabled)),
        "setEnabled:" => {
            rt.wave2.focus_guides.entry(handle).or_default().enabled = bool_arg(args, 0);
            DispatchValue::Void
        }
        "preferredFocusEnvironments" => DispatchValue::Object(state.preferred_focus_environments),
        "setPreferredFocusEnvironments:" => {
            rt.wave2.focus_guides.entry(handle).or_default().preferred_focus_environments = object_arg(args, 0);
            DispatchValue::Void
        }
        "preferredFocusedView" => DispatchValue::Object(state.preferred_focused_view),
        "setPreferredFocusedView:" => {
            rt.wave2.focus_guides.entry(handle).or_default().preferred_focused_view = object_arg(args, 0);
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIFocusGuide");
            rt.wave2.focus_guides.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIFocusGuide: enabled={} preferredFocusEnvironments={} preferredFocusedView={}>",
            state.enabled, state.preferred_focus_environments, state.preferred_focused_view
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn pointer_hover_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 269.
    // Tint/shadow/scale prefs
    // held real; copy keeps
    // them, re-init clears.
    // No pointer is rendered.
    let state = rt.wave2.pointer_hover_effects.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pointer_hover_effects.insert(handle, PointerHoverEffectState::default());
            DispatchValue::Object(handle)
        }
        "preferredTintMode" => dv_int(state.preferred_tint_mode),
        "setPreferredTintMode:" => {
            rt.wave2.pointer_hover_effects.entry(handle).or_default().preferred_tint_mode = int_arg(args, 0);
            DispatchValue::Void
        }
        "prefersShadow" => dv_int(i64::from(state.prefers_shadow)),
        "setPrefersShadow:" => {
            rt.wave2.pointer_hover_effects.entry(handle).or_default().prefers_shadow = bool_arg(args, 0);
            DispatchValue::Void
        }
        "prefersScaledContent" => dv_int(i64::from(state.prefers_scaled_content)),
        "setPrefersScaledContent:" => {
            rt.wave2.pointer_hover_effects.entry(handle).or_default().prefers_scaled_content = bool_arg(args, 0);
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPointerHoverEffect");
            rt.wave2.pointer_hover_effects.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPointerHoverEffect: preferredTintMode={} prefersShadow={} prefersScaledContent={}>",
            state.preferred_tint_mode, state.prefers_shadow, state.prefers_scaled_content
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn pointer_highlight_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 270.
    // Preview handle held
    // real; copy keeps it,
    // re-init clears it.
    // Nothing is highlighted.
    let state = rt.wave2.pointer_highlight_effects.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pointer_highlight_effects.insert(handle, PointerHighlightEffectState::default());
            DispatchValue::Object(handle)
        }
        "initWithPreview:" => {
            rt.wave2.pointer_highlight_effects.insert(handle, PointerHighlightEffectState { preview: object_arg(args, 0) });
            DispatchValue::Object(handle)
        }
        "preview" => DispatchValue::Object(state.preview),
        "setPreview:" => {
            rt.wave2.pointer_highlight_effects.entry(handle).or_default().preview = object_arg(args, 0);
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPointerHighlightEffect");
            rt.wave2.pointer_highlight_effects.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPointerHighlightEffect: preview={}>",
            state.preview
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn pointer_lift_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 271.
    // Preview handle held
    // real; copy keeps it,
    // re-init clears it.
    // Nothing is lifted.
    let state = rt.wave2.pointer_lift_effects.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pointer_lift_effects.insert(handle, PointerLiftEffectState::default());
            DispatchValue::Object(handle)
        }
        "initWithPreview:" => {
            rt.wave2.pointer_lift_effects.insert(handle, PointerLiftEffectState { preview: object_arg(args, 0) });
            DispatchValue::Object(handle)
        }
        "preview" => DispatchValue::Object(state.preview),
        "setPreview:" => {
            rt.wave2.pointer_lift_effects.entry(handle).or_default().preview = object_arg(args, 0);
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPointerLiftEffect");
            rt.wave2.pointer_lift_effects.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPointerLiftEffect: preview={}>",
            state.preview
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn pointer_shape_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 272.
    // Shape values held
    // real; copy keeps them,
    // re-init clears them.
    // Nothing is rendered.
    let state = rt.wave2.pointer_shapes.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pointer_shapes.insert(handle, PointerShapeState::default());
            DispatchValue::Object(handle)
        }
        "shapeKind" => dv_int(state.kind),
        "rectX" => DispatchValue::Double(state.rect_x),
        "rectY" => DispatchValue::Double(state.rect_y),
        "rectWidth" => DispatchValue::Double(state.rect_width),
        "rectHeight" => DispatchValue::Double(state.rect_height),
        "cornerRadius" => DispatchValue::Double(state.corner_radius),
        "path" => DispatchValue::Object(state.path),
        "beamLength" => DispatchValue::Double(state.beam_length),
        "axis" => dv_int(state.axis),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPointerShape");
            rt.wave2.pointer_shapes.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPointerShape: kind={} rect=({}, {}, {}, {}) cornerRadius={} path={} beamLength={} axis={}>",
            state.kind, state.rect_x, state.rect_y, state.rect_width, state.rect_height,
            state.corner_radius, state.path, state.beam_length, state.axis
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn pointer_style_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 273.
    // Effect/shape/accessory
    // handles held real;
    // copy keeps them,
    // re-init clears them.
    // Nothing is rendered.
    let state = rt.wave2.pointer_styles.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.pointer_styles.insert(handle, PointerStyleState::default());
            DispatchValue::Object(handle)
        }
        "initWithEffect:shape:" => {
            rt.wave2.pointer_styles.insert(handle, PointerStyleState {
                effect: object_arg(args, 0), shape: object_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "initWithShape:constrainedAxes:" => {
            rt.wave2.pointer_styles.insert(handle, PointerStyleState {
                shape: object_arg(args, 0), constrained_axes: int_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "effect" => DispatchValue::Object(state.effect),
        "shape" => DispatchValue::Object(state.shape),
        "constrainedAxes" => dv_int(state.constrained_axes),
        "hidden" | "isHidden" => dv_int(i64::from(state.hidden)),
        "system" | "isSystem" => dv_int(i64::from(state.system)),
        "accessories" => DispatchValue::Objects(state.accessories.clone()),
        "setAccessories:" => {
            rt.wave2.pointer_styles.entry(handle).or_default().accessories = objects_arg(args, 0);
            DispatchValue::Void
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPointerStyle");
            rt.wave2.pointer_styles.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPointerStyle: effect={} shape={} constrainedAxes={} hidden={} system={} accessories={:?}>",
            state.effect, state.shape, state.constrained_axes, state.hidden, state.system, state.accessories
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn popover_direction_arg(arg: Option<&DispatchArg>) -> Option<i64> {
    let v = match arg {
        Some(DispatchArg::Int(v)) => *v,
        Some(DispatchArg::Number(v)) if v.fract() == 0.0 && v.is_finite() => *v as i64,
        _ => return None,
    };
    if v == -1 || (0..=15).contains(&v) { Some(v) } else { None }
}

fn popover_background_view_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 274. Arrow
    // direction/offset, default
    // appearance flag and frame
    // held real. Invalid values
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. Nothing is drawn.
    let class = "UIPopoverBackgroundView";
    let state = rt.wave2.popover_background_views.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.popover_background_views.insert(handle, PopoverBackgroundViewState::default());
            DispatchValue::Object(handle)
        }
        "initWithFrame:" => {
            let r = match args.first() {
                Some(DispatchArg::Rect(r)) if r.origin.x.is_finite() && r.origin.y.is_finite()
                    && r.size.width.is_finite() && r.size.height.is_finite()
                    && r.size.width >= 0.0 && r.size.height >= 0.0 => *r,
                _ => return invalid("frame must be a finite rect with non-negative size"),
            };
            rt.wave2.popover_background_views.insert(handle, PopoverBackgroundViewState {
                frame_x: f64::from(r.origin.x), frame_y: f64::from(r.origin.y),
                frame_width: f64::from(r.size.width), frame_height: f64::from(r.size.height),
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "frame" | "bounds" => DispatchValue::Rect(CGRect::new(
            state.frame_x as f32, state.frame_y as f32,
            state.frame_width as f32, state.frame_height as f32)),
        "setFrame:" => {
            let r = match args.first() {
                Some(DispatchArg::Rect(r)) if r.origin.x.is_finite() && r.origin.y.is_finite()
                    && r.size.width.is_finite() && r.size.height.is_finite()
                    && r.size.width >= 0.0 && r.size.height >= 0.0 => *r,
                _ => return invalid("frame must be a finite rect with non-negative size"),
            };
            let e = rt.wave2.popover_background_views.entry(handle).or_default();
            e.frame_x = f64::from(r.origin.x); e.frame_y = f64::from(r.origin.y);
            e.frame_width = f64::from(r.size.width); e.frame_height = f64::from(r.size.height);
            DispatchValue::Void
        }
        "arrowDirection" => dv_int(state.arrow_direction),
        "setArrowDirection:" => {
            let v = match popover_direction_arg(args.first()) {
                Some(v) => v,
                None => return invalid("arrowDirection must be a UIPopoverArrowDirection mask or unknown"),
            };
            rt.wave2.popover_background_views.entry(handle).or_default().arrow_direction = v;
            DispatchValue::Void
        }
        "arrowOffset" => DispatchValue::Double(state.arrow_offset),
        "setArrowOffset:" => {
            let v = match args.first() {
                Some(DispatchArg::Number(v)) if v.is_finite() => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("arrowOffset must be finite"),
            };
            rt.wave2.popover_background_views.entry(handle).or_default().arrow_offset = v;
            DispatchValue::Void
        }
        "wantsDefaultContentAppearance" => dv_int(i64::from(state.wants_default_content_appearance)),
        "setWantsDefaultContentAppearance:" => {
            let v = match args.first() {
                Some(DispatchArg::Bool(b)) => *b,
                Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => *v == 1,
                _ => return invalid("wantsDefaultContentAppearance must be a boolean"),
            };
            rt.wave2.popover_background_views.entry(handle).or_default()
                .wants_default_content_appearance = v;
            DispatchValue::Void
        }
        // Subclass override points;
        // the base view claims no
        // arrow geometry of its own.
        "arrowBase" | "arrowHeight" => DispatchValue::Double(0.0),
        "contentViewInsets" => DispatchValue::Insets(0.0, 0.0, 0.0, 0.0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPopoverBackgroundView: arrowDirection={} arrowOffset={} wantsDefaultContentAppearance={}>",
            state.arrow_direction, state.arrow_offset,
            state.wants_default_content_appearance
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn popover_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 275. Content,
    // delegate, color, class,
    // passthrough views, size
    // and margins held real.
    // Nil content, wrong-typed
    // or non-finite parts raise
    // NSInvalidArgument-
    // Exception, old values
    // stay. Present/dismiss do
    // not present anything:
    // visible stays false.
    let class = "UIPopoverController";
    let state = rt.wave2.popover_controllers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let object_or_nil = |arg: Option<&DispatchArg>| -> Option<u64> {
        match arg {
            Some(DispatchArg::Object(o)) => Some(*o),
            Some(DispatchArg::Guest(g)) => Some(*g),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.popover_controllers.insert(handle, PopoverControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithContentViewController:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) if v != 0 => v,
                _ => return invalid("contentViewController must not be nil"),
            };
            rt.wave2.popover_controllers.insert(handle, PopoverControllerState {
                content_view_controller: v, ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "contentViewController" => DispatchValue::Object(state.content_view_controller),
        "setContentViewController:" | "setContentViewController:animated:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) if v != 0 => v,
                _ => return invalid("contentViewController must not be nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().content_view_controller = v;
            DispatchValue::Void
        }
        "contentView" => DispatchValue::Object(state.content_view),
        "setContentView:animated:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) if v != 0 => v,
                _ => return invalid("contentView must not be nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().content_view = v;
            DispatchValue::Void
        }
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) => v,
                None => return invalid("delegate must be an object or nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().delegate = v;
            DispatchValue::Void
        }
        "backgroundColor" => DispatchValue::Object(state.background_color),
        "setBackgroundColor:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) => v,
                None => return invalid("backgroundColor must be an object or nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().background_color = v;
            DispatchValue::Void
        }
        "popoverBackgroundViewClass" | "backgroundViewClass" =>
            DispatchValue::Object(state.background_view_class),
        "setPopoverBackgroundViewClass:" => {
            let v = match object_or_nil(args.first()) {
                Some(v) => v,
                None => return invalid("popoverBackgroundViewClass must be a class or nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().background_view_class = v;
            DispatchValue::Void
        }
        "passthroughViews" => DispatchValue::Objects(state.passthrough_views.clone()),
        "setPassthroughViews:" => {
            let v = match args.first() {
                Some(DispatchArg::Objects(v)) if v.iter().all(|o| *o != 0) => v.clone(),
                Some(DispatchArg::Object(0)) | Some(DispatchArg::Guest(0)) => Vec::new(),
                _ => return invalid("passthroughViews must be an array of views or nil"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().passthrough_views = v;
            DispatchValue::Void
        }
        "popoverContentSize" | "contentSize" =>
            DispatchValue::Size(CGSize::new(state.content_width, state.content_height)),
        "setPopoverContentSize:" | "setPopoverContentSize:animated:" | "setContentSize:animated:" => {
            let s = match args.first() {
                Some(DispatchArg::Size(s)) if s.width.is_finite() && s.height.is_finite()
                    && s.width >= 0.0 && s.height >= 0.0 => *s,
                _ => return invalid("popoverContentSize must be a finite size with non-negative parts"),
            };
            let e = rt.wave2.popover_controllers.entry(handle).or_default();
            e.content_width = s.width; e.content_height = s.height;
            DispatchValue::Void
        }
        "popoverLayoutMargins" | "layoutMargins" => DispatchValue::Insets(
            state.layout_margins.0, state.layout_margins.1,
            state.layout_margins.2, state.layout_margins.3),
        "setPopoverLayoutMargins:" => {
            let v = match args.first() {
                Some(DispatchArg::Insets(t, l, b, r))
                    if t.is_finite() && l.is_finite() && b.is_finite() && r.is_finite() =>
                    (*t, *l, *b, *r),
                _ => return invalid("popoverLayoutMargins must be finite insets"),
            };
            rt.wave2.popover_controllers.entry(handle).or_default().layout_margins = v;
            DispatchValue::Void
        }
        "popoverArrowDirection" | "arrowDirection" => dv_int(state.arrow_direction),
        "isPopoverVisible" | "popoverVisible" => dv_int(0),
        "presentPopoverFromRect:inView:permittedArrowDirections:animated:" => {
            let ok_rect = matches!(args.first(), Some(DispatchArg::Rect(r))
                if r.origin.x.is_finite() && r.origin.y.is_finite()
                    && r.size.width.is_finite() && r.size.height.is_finite());
            if !ok_rect || object_or_nil(args.get(1)).filter(|v| *v != 0).is_none()
                || popover_direction_arg(args.get(2)).is_none() {
                return invalid("present rect, view and permittedArrowDirections must be valid");
            }
            DispatchValue::Void
        }
        "presentPopoverFromBarButtonItem:permittedArrowDirections:animated:"
        | "presentFrom:permittedArrowDirections:animated:" => {
            if object_or_nil(args.first()).filter(|v| *v != 0).is_none()
                || popover_direction_arg(args.get(1)).is_none() {
                return invalid("present item and permittedArrowDirections must be valid");
            }
            DispatchValue::Void
        }
        "presentFrom:in:permittedArrowDirections:animated:" => {
            if object_or_nil(args.first()).filter(|v| *v != 0).is_none()
                || object_or_nil(args.get(1)).filter(|v| *v != 0).is_none()
                || popover_direction_arg(args.get(2)).is_none() {
                return invalid("present source, view and permittedArrowDirections must be valid");
            }
            DispatchValue::Void
        }
        "dismissPopoverAnimated:" | "dismissAnimated:" => DispatchValue::Void,
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPopoverController: contentViewController={} delegate={} popoverContentSize=({}, {}) visible=0>",
            state.content_view_controller, state.delegate,
            state.content_width, state.content_height
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn presses_event_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 276. Press
    // handles/timestamp held
    // real, type presses (3).
    // Nil recognizer raises
    // NSInvalidArgument-
    // Exception. No press is
    // synthesized or delivered.
    let class = "UIPressesEvent";
    let state = rt.wave2.presses_events.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: {class} {what}"
        ))))
    };
    let presses = if state.presses.is_empty() {
        rt.wave2.events.get(&handle).map(|e| e.press_handles.clone()).unwrap_or_default()
    } else {
        state.presses.clone()
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.presses_events.insert(handle, PressesEventState::default());
            if let Some(e) = rt.wave2.events.get_mut(&handle) {
                e.press_handles.clear();
                e.event_type = 3;
                e.subtype = 0;
                e.timestamp = 0.0;
            }
            DispatchValue::Object(handle)
        }
        "type" => dv_int(3),
        "subtype" => dv_int(0),
        "timestamp" => DispatchValue::Double(state.timestamp),
        "allPresses" => DispatchValue::Objects(presses),
        "pressesForGestureRecognizer:" | "pressesFor:" => {
            match args.first() {
                Some(DispatchArg::Object(o)) | Some(DispatchArg::Guest(o)) if *o != 0 => {}
                _ => return invalid("gesture recognizer must not be nil"),
            }
            DispatchValue::Objects(presses)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux(class);
            rt.wave2.presses_events.insert(copy, PressesEventState {
                presses: presses.clone(), timestamp: state.timestamp,
            });
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPressesEvent: type=3 subtype=0 timestamp={} allPresses={}>",
            state.timestamp, presses.len()
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn preview_action_parts(args: &[DispatchArg]) -> Result<PreviewActionState, UIKitError> {
    let title = match args.first() {
        Some(DispatchArg::Text(t)) if !t.is_empty() => t.clone(),
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewAction title must be a non-empty string".into())),
    };
    let style = match args.get(1) {
        Some(DispatchArg::Int(v)) if (0..=2).contains(v) => *v,
        Some(DispatchArg::Number(v)) if v.fract() == 0.0 && (0.0..=2.0).contains(v) => *v as i64,
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewAction style must be default, selected or destructive".into())),
    };
    let handler = match args.get(2) {
        Some(DispatchArg::Object(o)) | Some(DispatchArg::Guest(o)) if *o != 0 => *o,
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewAction handler must not be nil".into())),
    };
    Ok(PreviewActionState { title, style, handler })
}

fn preview_action_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 277. Title,
    // style and handler held
    // real. Empty title, bad
    // style or nil handler
    // raise NSInvalidArgument-
    // Exception, old values
    // stay. Handler not run.
    let state = rt.wave2.preview_actions.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.preview_actions.insert(handle, PreviewActionState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:style:handler:" => {
            let fresh = match preview_action_parts(args) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            rt.wave2.preview_actions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "title" => DispatchValue::Text(state.title.clone()),
        "style" => dv_int(state.style),
        "handler" => DispatchValue::Object(state.handler),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPreviewAction");
            rt.wave2.preview_actions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPreviewAction: title={} style={} handler={}>",
            state.title, state.style, state.handler
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn preview_action_group_parts(args: &[DispatchArg]) -> Result<PreviewActionGroupState, UIKitError> {
    let title = match args.first() {
        Some(DispatchArg::Text(t)) if !t.is_empty() => t.clone(),
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewActionGroup title must be a non-empty string".into())),
    };
    let style = match args.get(1) {
        Some(DispatchArg::Int(v)) if (0..=2).contains(v) => *v,
        Some(DispatchArg::Number(v)) if v.fract() == 0.0 && (0.0..=2.0).contains(v) => *v as i64,
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewActionGroup style must be default, selected or destructive".into())),
    };
    let actions = match args.get(2) {
        Some(DispatchArg::Objects(v)) if !v.is_empty() && v.iter().all(|o| *o != 0) => v.clone(),
        _ => return Err(UIKitError::InvalidState(
            "NSInvalidArgumentException: UIPreviewActionGroup actions must be a non-empty array".into())),
    };
    Ok(PreviewActionGroupState { title, style, actions })
}

fn preview_action_group_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 278. Title,
    // style and actions held
    // real. Empty title, bad
    // style or empty/nil
    // actions raise
    // NSInvalidArgument-
    // Exception, old values
    // stay. Actions not run.
    let state = rt.wave2.preview_action_groups.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.preview_action_groups.insert(handle, PreviewActionGroupState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:style:actions:" => {
            let fresh = match preview_action_group_parts(args) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            rt.wave2.preview_action_groups.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "title" => DispatchValue::Text(state.title.clone()),
        "style" => dv_int(state.style),
        "actions" => DispatchValue::Objects(state.actions.clone()),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPreviewActionGroup");
            rt.wave2.preview_action_groups.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPreviewActionGroup: title={} style={} actions={}>",
            state.title, state.style, state.actions.len()
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn preview_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 279. View
    // and delegate held real.
    // Nil view on init or nil
    // coordinate space raises
    // NSInvalidArgument-
    // Exception, old values
    // stay; nil delegate
    // clears. No preview is
    // started or faked, so
    // location stays zero and
    // cancel only records.
    let state = rt.wave2.preview_interactions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIPreviewInteraction {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.preview_interactions.insert(handle, PreviewInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithView:" => {
            let view = match args.first() {
                Some(DispatchArg::Object(o)) | Some(DispatchArg::Guest(o)) if *o != 0 => *o,
                _ => return invalid("view must not be nil"),
            };
            rt.wave2.preview_interactions.insert(handle, PreviewInteractionState {
                view, delegate: 0, cancelled: false,
            });
            DispatchValue::Object(handle)
        }
        "view" => DispatchValue::Object(state.view),
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let mut fresh = state.clone();
            fresh.delegate = object_arg(args, 0);
            rt.wave2.preview_interactions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "cancelInteraction" | "cancel" => {
            let mut fresh = state.clone();
            fresh.cancelled = true;
            rt.wave2.preview_interactions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "locationInCoordinateSpace:" | "locationIn:" => {
            match args.first() {
                Some(DispatchArg::Object(o)) | Some(DispatchArg::Guest(o)) if *o != 0 => {}
                _ => return invalid("coordinate space must not be nil"),
            }
            DispatchValue::Point(coregraphics::CGPoint::new(0.0, 0.0))
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPreviewInteraction");
            rt.wave2.preview_interactions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPreviewInteraction: view={} delegate={} cancelled={}>",
            state.view, state.delegate, state.cancelled
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn print_page_renderer_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 280. Heights
    // and formatters held real.
    // Negative/non-finite height,
    // nil formatter or negative
    // page index raise
    // NSInvalidArgumentException,
    // old values stay. No paper
    // assigned, rects zero, draw
    // calls record only.
    let state = rt.wave2.print_page_renderers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIPrintPageRenderer {what}"
        ))))
    };
    let height = |args: &[DispatchArg]| -> Option<f64> {
        match args.first() {
            Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 => Some(*v),
            Some(DispatchArg::Int(v)) if *v >= 0 => Some(*v as f64),
            _ => None,
        }
    };
    let page_index = |args: &[DispatchArg], i: usize| -> Option<i64> {
        match args.get(i) {
            Some(DispatchArg::Int(v)) if *v >= 0 => Some(*v),
            Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 && v.fract() == 0.0 => Some(*v as i64),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.print_page_renderers.insert(handle, PrintPageRendererState::default());
            DispatchValue::Object(handle)
        }
        "headerHeight" => DispatchValue::Double(state.header_height),
        "footerHeight" => DispatchValue::Double(state.footer_height),
        "setHeaderHeight:" => {
            let v = match height(args) { Some(v) => v, None => return invalid("headerHeight must be finite and not negative") };
            let mut fresh = state.clone(); fresh.header_height = v;
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "setFooterHeight:" => {
            let v = match height(args) { Some(v) => v, None => return invalid("footerHeight must be finite and not negative") };
            let mut fresh = state.clone(); fresh.footer_height = v;
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "paperRect" | "printableRect" => DispatchValue::Rect(CGRect::new(0.0, 0.0, 0.0, 0.0)),
        "numberOfPages" => dv_int(state.formatters.iter().map(|(_, start)| start + 1).max().unwrap_or(0)),
        "printFormatters" => DispatchValue::Objects(state.formatters.iter().map(|(f, _)| *f).collect()),
        "setPrintFormatters:" => {
            let list = match args.first() {
                Some(DispatchArg::Objects(v)) if v.iter().all(|o| *o != 0) => v.clone(),
                Some(DispatchArg::Object(0)) | Some(DispatchArg::Guest(0)) | None => Vec::new(),
                _ => return invalid("printFormatters must not contain nil"),
            };
            let mut fresh = state.clone();
            fresh.formatters = list.into_iter().map(|f| (f, 0)).collect();
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "addPrintFormatter:startingAtPageAtIndex:" | "addPrintFormatter:startingAtPageAt:" => {
            let formatter = object_arg(args, 0);
            if formatter == 0 { return invalid("print formatter must not be nil"); }
            let start = match page_index(args, 1) { Some(v) => v, None => return invalid("starting page index must not be negative") };
            let mut fresh = state.clone();
            fresh.formatters.push((formatter, start));
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "printFormattersForPageAtIndex:" | "printFormattersForPageAt:" => {
            let index = match page_index(args, 0) { Some(v) => v, None => return invalid("page index must not be negative") };
            DispatchValue::Objects(state.formatters.iter()
                .filter(|(_, start)| *start <= index).map(|(f, _)| *f).collect())
        }
        "prepareForDrawingPages:" => {
            let range = match args.first() {
                Some(DispatchArg::Range(loc, len)) => (*loc, *len),
                _ => return invalid("page range is required"),
            };
            let mut fresh = state.clone(); fresh.prepared_range = range;
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "drawPageAtIndex:inRect:" | "drawPageAt:in:"
        | "drawContentForPageAtIndex:inRect:" | "drawContentForPageAt:in:"
        | "drawHeaderForPageAtIndex:inRect:" | "drawHeaderForPageAt:in:"
        | "drawFooterForPageAtIndex:inRect:" | "drawFooterForPageAt:in:" => {
            if page_index(args, 0).is_none() { return invalid("page index must not be negative"); }
            match args.get(1) {
                Some(DispatchArg::Rect(r)) if r.origin.x.is_finite() && r.origin.y.is_finite()
                    && r.size.width.is_finite() && r.size.height.is_finite()
                    && r.size.width >= 0.0 && r.size.height >= 0.0 => {}
                _ => return invalid("draw rect must be finite with non-negative size"),
            }
            let mut fresh = state.clone(); fresh.drawn_pages += 1;
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "drawPrintFormatter:forPageAtIndex:" | "drawPrintFormatter:forPageAt:" => {
            if object_arg(args, 0) == 0 { return invalid("print formatter must not be nil"); }
            if page_index(args, 1).is_none() { return invalid("page index must not be negative"); }
            let mut fresh = state.clone(); fresh.drawn_pages += 1;
            rt.wave2.print_page_renderers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "currentRenderingQualityForRequestedRenderingQuality:"
        | "currentRenderingQualityForRequested:" => {
            match page_index(args, 0) {
                Some(v) => dv_int(v),
                None => return invalid("rendering quality must not be negative"),
            }
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrintPageRenderer");
            rt.wave2.print_page_renderers.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrintPageRenderer: headerHeight={} footerHeight={} formatters={} drawn={}>",
            state.header_height, state.footer_height, state.formatters.len(), state.drawn_pages
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn print_paper_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 281. Paper
    // size and printable rect
    // held real; plain init is
    // zero (papers come from a
    // printer, not faked here).
    let state = rt.wave2.print_papers.get(&handle).cloned().unwrap_or_default();
    let rect = CGRect::new(
        state.printable_rect.0 as f32, state.printable_rect.1 as f32,
        state.printable_rect.2 as f32, state.printable_rect.3 as f32);
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.print_papers.insert(handle, PrintPaperState::default());
            DispatchValue::Object(handle)
        }
        "paperSize" => DispatchValue::Size(CGSize::new(
            state.paper_size.0 as f32, state.paper_size.1 as f32)),
        "printableRect" | "printRect" => DispatchValue::Rect(rect),
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrintPaper");
            rt.wave2.print_papers.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrintPaper: paperSize={}x{}>",
            state.paper_size.0, state.paper_size.1
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn print_service_extension_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 282. Queries
    // recorded real; no print
    // service here, so the base
    // class returns no printer
    // destinations. Nil print
    // info raises, count stays.
    let state = rt.wave2.print_service_extensions.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.print_service_extensions.insert(handle, PrintServiceExtensionState::default());
            DispatchValue::Object(handle)
        }
        "printerDestinationsForPrintInfo:" | "printerDestinationsFor:" => {
            let info = object_arg(args, 0);
            if info == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIPrintServiceExtension print info must not be nil".into())));
            }
            let mut fresh = state.clone();
            fresh.queries += 1;
            fresh.last_print_info = info;
            rt.wave2.print_service_extensions.insert(handle, fresh);
            DispatchValue::Objects(vec![])
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrintServiceExtension");
            rt.wave2.print_service_extensions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrintServiceExtension: queries={} destinations=0>", state.queries
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn printer_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 283. URL held
    // real; display name is the
    // URL host when known.
    // Capabilities unknown until
    // contacted: NO/0/empty, and
    // contact only records, the
    // handler is never called
    // with a faked result.
    let state = rt.wave2.printers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIPrinter {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.printers.insert(handle, PrinterState::default());
            DispatchValue::Object(handle)
        }
        "initWithURL:" | "initWithUrl:" => {
            let (url, url_text) = match widen_text_or_obj_arg(args, 0, "UIPrinter", "url") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if url == 0 && url_text.trim().is_empty() {
                return invalid("url must not be nil or empty");
            }
            let mut fresh = PrinterState::default();
            fresh.url = url;
            fresh.url_text = url_text;
            rt.wave2.printers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "url" | "URL" => {
            if !state.url_text.is_empty() {
                DispatchValue::Text(state.url_text.clone())
            } else {
                DispatchValue::Object(state.url)
            }
        }
        "displayName" => {
            let host = state.url_text.split("://").nth(1)
                .unwrap_or(&state.url_text)
                .split(['/', ':', '?', '#']).next().unwrap_or("");
            DispatchValue::Text(host.to_string())
        }
        "displayLocation" | "makeAndModel" => DispatchValue::Text(String::new()),
        "supportsColor" | "supportsDuplex" => dv_int(0),
        "supportedJobTypes" => dv_int(0),
        "contactPrinter:" => {
            let mut fresh = state.clone();
            fresh.contacts += 1;
            fresh.last_contact_handler = object_arg(args, 0);
            rt.wave2.printers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrinter");
            rt.wave2.printers.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrinter: url={} contacts={}>", state.url_text, state.contacts
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn printer_destination_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 284. URL,
    // display-name override and
    // TXT record held real.
    // Nil/empty URL and wrong
    // types raise, old values
    // stay; nil name/TXT clears.
    let state = rt.wave2.printer_destinations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIPrinterDestination {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.printer_destinations.insert(handle, PrinterDestinationState::default());
            DispatchValue::Object(handle)
        }
        "initWithURL:" | "initWithUrl:" => {
            let (url, url_text) = match widen_text_or_obj_arg(args, 0, "UIPrinterDestination", "url") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if url == 0 && url_text.trim().is_empty() {
                return invalid("url must not be nil or empty");
            }
            let mut fresh = PrinterDestinationState::default();
            fresh.url = url;
            fresh.url_text = url_text;
            rt.wave2.printer_destinations.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "url" | "URL" => {
            if !state.url_text.is_empty() {
                DispatchValue::Text(state.url_text.clone())
            } else {
                DispatchValue::Object(state.url)
            }
        }
        "setURL:" | "setUrl:" => {
            let (url, url_text) = match widen_text_or_obj_arg(args, 0, "UIPrinterDestination", "url") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if url == 0 && url_text.trim().is_empty() {
                return invalid("url must not be nil or empty");
            }
            let mut fresh = state.clone();
            fresh.url = url;
            fresh.url_text = url_text;
            rt.wave2.printer_destinations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "displayName" => {
            if state.has_display_name {
                DispatchValue::Text(state.display_name.clone())
            } else {
                let host = state.url_text.split("://").nth(1)
                    .unwrap_or(&state.url_text)
                    .split(['/', ':', '?', '#']).next().unwrap_or("");
                DispatchValue::Text(host.to_string())
            }
        }
        "setDisplayName:" => {
            let (obj, text) = match widen_text_or_obj_arg(args, 0, "UIPrinterDestination", "displayName") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let mut fresh = state.clone();
            if obj == 0 && text.is_empty() {
                fresh.display_name = String::new();
                fresh.has_display_name = false;
            } else {
                fresh.display_name = text;
                fresh.has_display_name = true;
            }
            rt.wave2.printer_destinations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "txtRecord" => {
            if !state.txt_record_text.is_empty() {
                DispatchValue::Text(state.txt_record_text.clone())
            } else {
                DispatchValue::Object(state.txt_record)
            }
        }
        "setTxtRecord:" => {
            let (obj, text) = match widen_text_or_obj_arg(args, 0, "UIPrinterDestination", "txtRecord") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let mut fresh = state.clone();
            fresh.txt_record = obj;
            fresh.txt_record_text = text;
            rt.wave2.printer_destinations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrinterDestination");
            rt.wave2.printer_destinations.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrinterDestination: url={} displayName={}>",
            state.url_text,
            if state.has_display_name { state.display_name.clone() } else { String::new() }
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn printer_picker_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 285. Selected
    // printer and delegate held
    // real (nil allowed/clears).
    // Present/dismiss only
    // record; no picker UI is
    // shown and completion or
    // delegate calls never fake.
    let state = rt.wave2.printer_picker_controllers.get(&handle).cloned().unwrap_or_default();
    let present = |rt: &mut UIKitRuntime, presenter: u64, animated: bool, handler: u64| {
        let mut fresh = state.clone();
        fresh.presentations += 1;
        fresh.last_presenter = presenter;
        fresh.last_animated = animated;
        fresh.last_completion_handler = handler;
        rt.wave2.printer_picker_controllers.insert(handle, fresh);
        DispatchValue::Object(0)
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.printer_picker_controllers.insert(handle, PrinterPickerControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithInitiallySelectedPrinter:" => {
            let mut fresh = PrinterPickerControllerState::default();
            fresh.selected_printer = object_arg(args, 0);
            rt.wave2.printer_picker_controllers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "selectedPrinter" => DispatchValue::Object(state.selected_printer),
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let mut fresh = state.clone();
            fresh.delegate = object_arg(args, 0);
            rt.wave2.printer_picker_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "presentAnimated:completionHandler:" =>
            present(rt, 0, bool_arg(args, 0), object_arg(args, 1)),
        "presentFrom:animated:completionHandler:" =>
            present(rt, object_arg(args, 0), bool_arg(args, 1), object_arg(args, 2)),
        "presentFrom:in:animated:completionHandler:" =>
            present(rt, object_arg(args, 0), bool_arg(args, 2), object_arg(args, 3)),
        "presentFromBarButtonItem:animated:completionHandler:" =>
            present(rt, object_arg(args, 0), bool_arg(args, 1), object_arg(args, 2)),
        "presentFromRect:inView:animated:completionHandler:" =>
            present(rt, object_arg(args, 1), bool_arg(args, 2), object_arg(args, 3)),
        "dismissAnimated:" => {
            let mut fresh = state.clone();
            fresh.dismissals += 1;
            fresh.last_animated = bool_arg(args, 0);
            rt.wave2.printer_picker_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIPrinterPickerController");
            rt.wave2.printer_picker_controllers.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIPrinterPickerController: selectedPrinter={} presentations={} dismissals={}>",
            state.selected_printer, state.presentations, state.dismissals
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn region_contains(rt: &UIKitRuntime, handle: u64, x: f64, y: f64, depth: u32) -> bool {
    if depth > 64 {
        return false;
    }
    let Some(state) = rt.wave2.regions.get(&handle) else {
        return false;
    };
    match state.kind {
        1 => true,
        2 => x * x + y * y <= state.radius * state.radius,
        3 => x.abs() <= state.width / 2.0 && y.abs() <= state.height / 2.0,
        4 => !region_contains(rt, state.left, x, y, depth + 1),
        5 => {
            region_contains(rt, state.left, x, y, depth + 1)
                || region_contains(rt, state.right, x, y, depth + 1)
        }
        6 => {
            region_contains(rt, state.left, x, y, depth + 1)
                && region_contains(rt, state.right, x, y, depth + 1)
        }
        7 => {
            region_contains(rt, state.left, x, y, depth + 1)
                && !region_contains(rt, state.right, x, y, depth + 1)
        }
        _ => false,
    }
}

fn region_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 286. Empty,
    // infinite, circle and rect
    // regions plus inverse,
    // union, intersection and
    // difference held real;
    // containsPoint evaluates
    // the geometry. Negative or
    // non-finite radius/size,
    // wrong types and nil or
    // unknown other regions
    // raise, old values stay.
    let state = rt.wave2.regions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIRegion {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.regions.insert(handle, RegionState::default());
            DispatchValue::Object(handle)
        }
        "initWithRadius:" => {
            let radius = match args.first() {
                Some(DispatchArg::Number(v)) => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("radius must be a number"),
            };
            if !radius.is_finite() || radius < 0.0 {
                return invalid("radius must not be negative or non-finite");
            }
            let mut fresh = RegionState::default();
            fresh.kind = 2;
            fresh.radius = radius;
            rt.wave2.regions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "initWithSize:" => {
            let size = match args.first() {
                Some(DispatchArg::Size(s)) => *s,
                _ => return invalid("size must be a CGSize"),
            };
            if !size.width.is_finite() || !size.height.is_finite()
                || size.width < 0.0 || size.height < 0.0
            {
                return invalid("size must not be negative or non-finite");
            }
            let mut fresh = RegionState::default();
            fresh.kind = 3;
            fresh.width = size.width as f64;
            fresh.height = size.height as f64;
            rt.wave2.regions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "inverseRegion" | "inverse" => {
            let copy = rt.alloc_aux("UIRegion");
            let mut fresh = RegionState::default();
            fresh.kind = 4;
            fresh.left = handle;
            rt.wave2.regions.insert(copy, fresh);
            DispatchValue::Object(copy)
        }
        "regionByUnionWithRegion:" | "byUnionWith:"
        | "regionByIntersectionWithRegion:" | "byIntersectionWith:"
        | "regionByDifferenceFromRegion:" | "byDifferenceFrom:" => {
            let other = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                _ => return invalid("other region must be a UIRegion"),
            };
            if other == 0 || !rt.wave2.regions.contains_key(&other) {
                return invalid("other region must be a UIRegion");
            }
            let copy = rt.alloc_aux("UIRegion");
            let mut fresh = RegionState::default();
            fresh.kind = match selector {
                "regionByUnionWithRegion:" | "byUnionWith:" => 5,
                "regionByIntersectionWithRegion:" | "byIntersectionWith:" => 6,
                _ => 7,
            };
            fresh.left = handle;
            fresh.right = other;
            rt.wave2.regions.insert(copy, fresh);
            DispatchValue::Object(copy)
        }
        "containsPoint:" | "contains:" => {
            let point = match args.first() {
                Some(DispatchArg::Point(p)) => *p,
                _ => return invalid("point must be a CGPoint"),
            };
            if !point.x.is_finite() || !point.y.is_finite() {
                return invalid("point must not be non-finite");
            }
            dv_int(i64::from(region_contains(
                rt, handle, point.x as f64, point.y as f64, 0,
            )))
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIRegion");
            rt.wave2.regions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIRegion: kind={} radius={} width={} height={}>",
            state.kind, state.radius, state.width, state.height
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn resolved_shape_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 287. Shape
    // and path handles and the
    // bounding rect held real;
    // applying an inset returns
    // a new shape with the rect
    // really inset. Negative or
    // non-finite insets/rect
    // sizes and wrong types
    // raise, old values stay.
    // No path is drawn here.
    let state = rt.wave2.resolved_shapes.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIResolvedShape {what}"
        ))))
    };
    let obj_at = |i: usize| -> Result<u64, UIKitError> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) => Ok(*o),
            Some(DispatchArg::Guest(g)) => Ok(*g),
            None => Ok(0),
            _ => Err(UIKitError::InvalidState(
                "NSInvalidArgumentException: UIResolvedShape shape/path must be an object or nil".into(),
            )),
        }
    };
    let rect_at = |i: usize| -> Result<Option<CGRect>, UIKitError> {
        match args.get(i) {
            Some(DispatchArg::Rect(r)) => {
                if !r.origin.x.is_finite() || !r.origin.y.is_finite()
                    || !r.size.width.is_finite() || !r.size.height.is_finite()
                    || r.size.width < 0.0 || r.size.height < 0.0
                {
                    Err(UIKitError::InvalidState(
                        "NSInvalidArgumentException: UIResolvedShape boundingRect size must not be negative or non-finite".into(),
                    ))
                } else {
                    Ok(Some(*r))
                }
            }
            None => Ok(None),
            _ => Err(UIKitError::InvalidState(
                "NSInvalidArgumentException: UIResolvedShape boundingRect must be a CGRect".into(),
            )),
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.resolved_shapes.insert(handle, ResolvedShapeState::default());
            DispatchValue::Object(handle)
        }
        "initWithShape:path:boundingRect:" => {
            let shape = match obj_at(0) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let path = match obj_at(1) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let rect = match rect_at(2) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = ResolvedShapeState::default();
            fresh.shape = shape;
            fresh.path = path;
            if let Some(r) = rect {
                fresh.x = r.origin.x as f64;
                fresh.y = r.origin.y as f64;
                fresh.width = r.size.width as f64;
                fresh.height = r.size.height as f64;
            }
            rt.wave2.resolved_shapes.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "shape" => DispatchValue::Object(state.shape),
        "setShape:" => {
            let v = match obj_at(0) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = state.clone();
            fresh.shape = v;
            rt.wave2.resolved_shapes.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "path" => DispatchValue::Object(state.path),
        "setPath:" => {
            let v = match obj_at(0) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let mut fresh = state.clone();
            fresh.path = v;
            rt.wave2.resolved_shapes.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "boundingRect" => DispatchValue::Rect(CGRect::new(
            state.x as f32, state.y as f32,
            state.width as f32, state.height as f32,
        )),
        "setBoundingRect:" => {
            let rect = match rect_at(0) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let Some(r) = rect else {
                return invalid("boundingRect must be a CGRect");
            };
            let mut fresh = state.clone();
            fresh.x = r.origin.x as f64;
            fresh.y = r.origin.y as f64;
            fresh.width = r.size.width as f64;
            fresh.height = r.size.height as f64;
            rt.wave2.resolved_shapes.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "shapeByApplyingInset:" => {
            let inset = match args.first() {
                Some(DispatchArg::Number(v)) => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("inset must be a number"),
            };
            if !inset.is_finite() || inset < 0.0 {
                return invalid("inset must not be negative or non-finite");
            }
            let copy = rt.alloc_aux("UIResolvedShape");
            let mut fresh = state.clone();
            fresh.x += inset;
            fresh.y += inset;
            fresh.width = (fresh.width - 2.0 * inset).max(0.0);
            fresh.height = (fresh.height - 2.0 * inset).max(0.0);
            rt.wave2.resolved_shapes.insert(copy, fresh);
            DispatchValue::Object(copy)
        }
        "shapeByApplyingInsets:" => {
            let (top, left, bottom, right) = match args.first() {
                Some(DispatchArg::Insets(t, l, b, r)) => {
                    (*t as f64, *l as f64, *b as f64, *r as f64)
                }
                _ => return invalid("insets must be edge insets"),
            };
            if ![top, left, bottom, right].iter().all(|v| v.is_finite() && *v >= 0.0) {
                return invalid("insets must not be negative or non-finite");
            }
            let copy = rt.alloc_aux("UIResolvedShape");
            let mut fresh = state.clone();
            fresh.x += left;
            fresh.y += top;
            fresh.width = (fresh.width - left - right).max(0.0);
            fresh.height = (fresh.height - top - bottom).max(0.0);
            rt.wave2.resolved_shapes.insert(copy, fresh);
            DispatchValue::Object(copy)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UIResolvedShape");
            rt.wave2.resolved_shapes.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIResolvedShape: shape={} path={} boundingRect={},{},{},{}>",
            state.shape, state.path, state.x, state.y, state.width, state.height
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn scene_accessory_parts(args: &[DispatchArg], with_user_info: bool) -> Result<(u64, u64), UIKitError> {
    let invalid = |what: &str| UIKitError::InvalidState(format!(
        "NSInvalidArgumentException: UISceneAccessory {what}"));
    let config = match args.first() {
        Some(DispatchArg::Object(o)) => *o,
        Some(DispatchArg::Guest(g)) => *g,
        _ => return Err(invalid("sceneConfiguration must be an object")),
    };
    if config == 0 {
        return Err(invalid("sceneConfiguration must not be nil"));
    }
    let user_info = if with_user_info {
        match args.get(1) {
            Some(DispatchArg::Object(o)) => *o,
            Some(DispatchArg::Guest(g)) => *g,
            None => 0,
            _ => return Err(invalid("userInfo must be an object or nil")),
        }
    } else { 0 };
    Ok((config, user_info))
}

fn scene_accessory_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 288. Kind,
    // scene configuration and
    // userInfo held real. Nil
    // configuration and wrong
    // types raise, old values
    // stay. No scene is created.
    let state = rt.wave2.scene_accessories.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneAccessory {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_accessories.insert(handle, SceneAccessoryState::default());
            DispatchValue::Object(handle)
        }
        "initWithCameraCaptureSceneConfiguration:"
        | "initWithCameraCaptureSceneConfiguration:userInfo:"
        | "initWithExternalNonInteractiveSceneConfiguration:"
        | "initWithExternalNonInteractiveSceneConfiguration:userInfo:" => {
            let with_info = selector.ends_with("userInfo:");
            let (config, user_info) = match scene_accessory_parts(args, with_info) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let mut fresh = SceneAccessoryState::default();
            fresh.kind = if selector.contains("CameraCapture") { 1 } else { 2 };
            fresh.scene_configuration = config;
            fresh.user_info = user_info;
            rt.wave2.scene_accessories.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "kind" | "accessoryKind" => DispatchValue::Int(state.kind as u64),
        "isCameraCapture" => dv_int(i64::from(state.kind == 1)),
        "isExternalNonInteractive" => dv_int(i64::from(state.kind == 2)),
        "sceneConfiguration" => DispatchValue::Object(state.scene_configuration),
        "setSceneConfiguration:" => {
            let (config, _) = match scene_accessory_parts(args, false) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let mut fresh = state.clone();
            fresh.scene_configuration = config;
            rt.wave2.scene_accessories.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "userInfo" => DispatchValue::Object(state.user_info),
        "setUserInfo:" => {
            let user_info = match args.first() {
                Some(DispatchArg::Object(o)) => *o,
                Some(DispatchArg::Guest(g)) => *g,
                None => 0,
                _ => return invalid("userInfo must be an object or nil"),
            };
            let mut fresh = state.clone();
            fresh.user_info = user_info;
            rt.wave2.scene_accessories.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneAccessory");
            rt.wave2.scene_accessories.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneAccessory: kind={} sceneConfiguration={} userInfo={}>",
            state.kind, state.scene_configuration, state.user_info
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_accessory_registration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 289.
    // Available/enabled held
    // real; enabling while
    // unavailable raises and old
    // values stay, losing
    // availability clears enabled.
    let state = rt.wave2.scene_accessory_registrations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneAccessoryRegistration {what}"
        ))))
    };
    let bool_at = |i: usize| -> Option<bool> {
        match args.get(i) {
            Some(DispatchArg::Bool(b)) => Some(*b),
            Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_accessory_registrations.insert(handle, SceneAccessoryRegistrationState::default());
            DispatchValue::Object(handle)
        }
        "initWithAvailable:enabled:" => {
            let (Some(available), Some(enabled)) = (bool_at(0), bool_at(1)) else {
                return invalid("available and enabled must be BOOL");
            };
            if enabled && !available {
                return invalid("cannot be enabled while unavailable");
            }
            rt.wave2.scene_accessory_registrations.insert(handle,
                SceneAccessoryRegistrationState { available, enabled });
            DispatchValue::Object(handle)
        }
        "isAvailable" | "available" => dv_int(i64::from(state.available)),
        "setAvailable:" => {
            let Some(available) = bool_at(0) else {
                return invalid("available must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.available = available;
            if !available { fresh.enabled = false; }
            rt.wave2.scene_accessory_registrations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEnabled" | "enabled" => dv_int(i64::from(state.enabled)),
        "setEnabled:" => {
            let Some(enabled) = bool_at(0) else {
                return invalid("enabled must be BOOL");
            };
            if enabled && !state.available {
                return invalid("cannot be enabled while unavailable");
            }
            let mut fresh = state.clone();
            fresh.enabled = enabled;
            rt.wave2.scene_accessory_registrations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneAccessoryRegistration");
            rt.wave2.scene_accessory_registrations.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneAccessoryRegistration: available={} enabled={}>",
            state.available, state.enabled
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_activation_options_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 290.
    // Requesting scene and join
    // behavior held real; out of
    // range behavior and wrong
    // types raise, old values
    // stay. No scene activates.
    let state = rt.wave2.scene_activation_request_options.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneActivationRequestOptions {what}"
        ))))
    };
    let scene_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) => Some(*o),
            Some(DispatchArg::Guest(g)) => Some(*g),
            None => Some(0),
            _ => None,
        }
    };
    let behavior_at = |i: usize| -> Option<i64> {
        match args.get(i) {
            Some(DispatchArg::Int(v)) if (0..=2).contains(v) => Some(*v),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_activation_request_options.insert(handle, SceneActivationRequestOptionsState::default());
            DispatchValue::Object(handle)
        }
        "initWithRequestingScene:" => {
            let Some(scene) = scene_at(0) else {
                return invalid("requestingScene must be an object or nil");
            };
            let mut fresh = SceneActivationRequestOptionsState::default();
            fresh.requesting_scene = scene;
            rt.wave2.scene_activation_request_options.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "initWithRequestingScene:collectionJoinBehavior:" => {
            let (Some(scene), Some(behavior)) = (scene_at(0), behavior_at(1)) else {
                return invalid("requestingScene must be an object or nil and collectionJoinBehavior must be 0...2");
            };
            rt.wave2.scene_activation_request_options.insert(handle,
                SceneActivationRequestOptionsState { requesting_scene: scene, collection_join_behavior: behavior });
            DispatchValue::Object(handle)
        }
        "requestingScene" => DispatchValue::Object(state.requesting_scene),
        "setRequestingScene:" => {
            let Some(scene) = scene_at(0) else {
                return invalid("requestingScene must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.requesting_scene = scene;
            rt.wave2.scene_activation_request_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "collectionJoinBehavior" => DispatchValue::Int(state.collection_join_behavior as u64),
        "setCollectionJoinBehavior:" => {
            let Some(behavior) = behavior_at(0) else {
                return invalid("collectionJoinBehavior must be 0...2");
            };
            let mut fresh = state.clone();
            fresh.collection_join_behavior = behavior;
            rt.wave2.scene_activation_request_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneActivationRequestOptions");
            rt.wave2.scene_activation_request_options.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneActivationRequestOptions: requestingScene={} collectionJoinBehavior={}>",
            state.requesting_scene, state.collection_join_behavior
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_closure_confirmation_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 291. Title,
    // message and actions held
    // real; empty title, nil
    // actions and wrong types
    // raise, old values stay.
    // Nothing is presented.
    let state = rt.wave2.scene_closure_confirmations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneClosureConfirmation {what}"
        ))))
    };
    let text_at = |i: usize| -> Option<String> {
        match args.get(i) {
            Some(DispatchArg::Text(s)) => Some(s.clone()),
            _ => None,
        }
    };
    let actions_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) if *o != 0 => Some(*o),
            Some(DispatchArg::Guest(g)) if *g != 0 => Some(*g),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_closure_confirmations.insert(handle, SceneClosureConfirmationState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:message:actions:" => {
            let (Some(title), Some(message), Some(actions)) =
                (text_at(0), text_at(1), actions_at(2)) else {
                return invalid("title and message must be strings and actions must not be nil");
            };
            if title.is_empty() {
                return invalid("title must not be empty");
            }
            rt.wave2.scene_closure_confirmations.insert(handle,
                SceneClosureConfirmationState { title, message, actions });
            DispatchValue::Object(handle)
        }
        "title" => DispatchValue::Text(state.title.clone()),
        "setTitle:" => {
            let Some(title) = text_at(0) else {
                return invalid("title must be a string");
            };
            if title.is_empty() {
                return invalid("title must not be empty");
            }
            let mut fresh = state.clone();
            fresh.title = title;
            rt.wave2.scene_closure_confirmations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "message" => DispatchValue::Text(state.message.clone()),
        "setMessage:" => {
            let Some(message) = text_at(0) else {
                return invalid("message must be a string");
            };
            let mut fresh = state.clone();
            fresh.message = message;
            rt.wave2.scene_closure_confirmations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "actions" => DispatchValue::Object(state.actions),
        "setActions:" => {
            let Some(actions) = actions_at(0) else {
                return invalid("actions must not be nil");
            };
            let mut fresh = state.clone();
            fresh.actions = actions;
            rt.wave2.scene_closure_confirmations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneClosureConfirmation");
            rt.wave2.scene_closure_confirmations.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneClosureConfirmation: title={} message={} actions={}>",
            state.title, state.message, state.actions
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_destruction_condition_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 292. Kind held
    // real; equality and hash by
    // kind. No scene is removed.
    let state = rt.wave2.scene_destruction_conditions.get(&handle).cloned().unwrap_or_default();
    let name = match state.kind {
        1 => "systemDisconnection",
        2 => "userInitiatedDismissal",
        _ => "unspecified",
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_destruction_conditions.insert(handle, SceneDestructionConditionState::default());
            DispatchValue::Object(handle)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneDestructionCondition");
            rt.wave2.scene_destruction_conditions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => {
            let other = object_arg(args, 0);
            let equal = other == handle || rt.wave2.scene_destruction_conditions
                .get(&other).map(|s| s.kind == state.kind).unwrap_or(false);
            dv_int(i64::from(equal))
        }
        "hash" => DispatchValue::Int((2920 + state.kind) as u64),
        "description" => DispatchValue::Text(format!(
            "<UISceneDestructionCondition: {name}>"
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_destruction_request_options_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 293. Conditions
    // handle held real; nil and
    // wrong types raise, old value
    // stays. Nothing is destroyed.
    let state = rt.wave2.scene_destruction_request_options.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneDestructionRequestOptions {what}"
        ))))
    };
    let conditions_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) if *o != 0 => Some(*o),
            Some(DispatchArg::Guest(g)) if *g != 0 => Some(*g),
            Some(DispatchArg::Objects(v)) if !v.is_empty() => Some(v[0]),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_destruction_request_options.insert(handle, SceneDestructionRequestOptionsState::default());
            DispatchValue::Object(handle)
        }
        "initWithConditions:" => {
            let Some(conditions) = conditions_at(0) else {
                return invalid("conditions must not be nil");
            };
            rt.wave2.scene_destruction_request_options.insert(handle,
                SceneDestructionRequestOptionsState { conditions });
            DispatchValue::Object(handle)
        }
        "conditions" => DispatchValue::Object(state.conditions),
        "setConditions:" => {
            let Some(conditions) = conditions_at(0) else {
                return invalid("conditions must not be nil");
            };
            rt.wave2.scene_destruction_request_options.insert(handle,
                SceneDestructionRequestOptionsState { conditions });
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneDestructionRequestOptions");
            rt.wave2.scene_destruction_request_options.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneDestructionRequestOptions: conditions={}>",
            state.conditions
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_open_external_url_options_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 294.
    // universalLinksOnly and event
    // attribution held real; wrong
    // types raise, old values
    // stay. No URL is opened.
    let state = rt.wave2.scene_open_external_url_options.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneOpenExternalURLOptions {what}"
        ))))
    };
    let bool_at = |i: usize| -> Option<bool> {
        match args.get(i) {
            Some(DispatchArg::Bool(b)) => Some(*b),
            Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
            _ => None,
        }
    };
    let object_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) => Some(*o),
            Some(DispatchArg::Guest(g)) => Some(*g),
            None => Some(0),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_open_external_url_options.insert(handle, SceneOpenExternalURLOptionsState::default());
            DispatchValue::Object(handle)
        }
        "universalLinksOnly" => dv_int(i64::from(state.universal_links_only)),
        "setUniversalLinksOnly:" => {
            let Some(value) = bool_at(0) else {
                return invalid("universalLinksOnly must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.universal_links_only = value;
            rt.wave2.scene_open_external_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "eventAttribution" => DispatchValue::Object(state.event_attribution),
        "setEventAttribution:" => {
            let Some(value) = object_at(0) else {
                return invalid("eventAttribution must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.event_attribution = value;
            rt.wave2.scene_open_external_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneOpenExternalURLOptions");
            rt.wave2.scene_open_external_url_options.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneOpenExternalURLOptions: universalLinksOnly={} eventAttribution={}>",
            state.universal_links_only, state.event_attribution
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_open_url_options_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 295. Source
    // application, annotation,
    // openInPlace and event
    // attribution held real; wrong
    // types and empty source raise,
    // old values stay. No URL
    // opening is claimed.
    let state = rt.wave2.scene_open_url_options.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneOpenURLOptions {what}"
        ))))
    };
    let bool_at = |i: usize| -> Option<bool> {
        match args.get(i) {
            Some(DispatchArg::Bool(b)) => Some(*b),
            Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
            _ => None,
        }
    };
    let object_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(o)) => Some(*o),
            Some(DispatchArg::Guest(g)) => Some(*g),
            None => Some(0),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_open_url_options.insert(handle, SceneOpenURLOptionsState::default());
            DispatchValue::Object(handle)
        }
        "sourceApplication" => DispatchValue::Text(state.source_application.clone()),
        "setSourceApplication:" => {
            let value = match args.get(0) {
                Some(DispatchArg::Text(s)) if !s.is_empty() => s.clone(),
                Some(DispatchArg::Object(0)) | None => String::new(),
                _ => return invalid("sourceApplication must be a non-empty string or nil"),
            };
            let mut fresh = state.clone();
            fresh.source_application = value;
            rt.wave2.scene_open_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "annotation" => DispatchValue::Object(state.annotation),
        "setAnnotation:" => {
            let Some(value) = object_at(0) else {
                return invalid("annotation must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.annotation = value;
            rt.wave2.scene_open_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "openInPlace" => dv_int(i64::from(state.open_in_place)),
        "setOpenInPlace:" => {
            let Some(value) = bool_at(0) else {
                return invalid("openInPlace must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.open_in_place = value;
            rt.wave2.scene_open_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "eventAttribution" => DispatchValue::Object(state.event_attribution),
        "setEventAttribution:" => {
            let Some(value) = object_at(0) else {
                return invalid("eventAttribution must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.event_attribution = value;
            rt.wave2.scene_open_url_options.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneOpenURLOptions");
            rt.wave2.scene_open_url_options.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneOpenURLOptions: sourceApplication={} annotation={} openInPlace={} eventAttribution={}>",
            state.source_application, state.annotation,
            state.open_in_place, state.event_attribution
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_size_restrictions_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 296. Minimum
    // and maximum sizes and
    // allowsFullScreen held real;
    // negative, non-finite and
    // wrong types raise, old
    // values stay. No scene is
    // resized.
    let state = rt.wave2.scene_size_restrictions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneSizeRestrictions {what}"
        ))))
    };
    let bool_at = |i: usize| -> Option<bool> {
        match args.get(i) {
            Some(DispatchArg::Bool(b)) => Some(*b),
            Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
            _ => None,
        }
    };
    let size_at = |i: usize| -> Option<(f32, f32)> {
        match args.get(i) {
            Some(DispatchArg::Size(s))
                if s.width.is_finite() && s.height.is_finite()
                    && s.width >= 0.0 && s.height >= 0.0 =>
            {
                Some((s.width, s.height))
            }
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_size_restrictions.insert(handle, SceneSizeRestrictionsState::default());
            DispatchValue::Object(handle)
        }
        "minimumSize" => DispatchValue::Size(CGSize::new(state.minimum_width, state.minimum_height)),
        "setMinimumSize:" => {
            let Some((width, height)) = size_at(0) else {
                return invalid("minimumSize must be a finite non-negative CGSize");
            };
            let mut fresh = state.clone();
            fresh.minimum_width = width;
            fresh.minimum_height = height;
            rt.wave2.scene_size_restrictions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "maximumSize" => DispatchValue::Size(CGSize::new(state.maximum_width, state.maximum_height)),
        "setMaximumSize:" => {
            let Some((width, height)) = size_at(0) else {
                return invalid("maximumSize must be a finite non-negative CGSize");
            };
            let mut fresh = state.clone();
            fresh.maximum_width = width;
            fresh.maximum_height = height;
            rt.wave2.scene_size_restrictions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "allowsFullScreen" => dv_int(i64::from(state.allows_full_screen)),
        "setAllowsFullScreen:" => {
            let Some(value) = bool_at(0) else {
                return invalid("allowsFullScreen must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.allows_full_screen = value;
            rt.wave2.scene_size_restrictions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneSizeRestrictions");
            rt.wave2.scene_size_restrictions.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneSizeRestrictions: minimumSize={}x{} maximumSize={}x{} allowsFullScreen={}>",
            state.minimum_width, state.minimum_height,
            state.maximum_width, state.maximum_height,
            state.allows_full_screen
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scene_windowing_behaviors_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 297. Closable
    // and miniaturizable held
    // real; wrong types raise,
    // old values stay. No window
    // is closed or miniaturized.
    let state = rt.wave2.scene_windowing_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISceneWindowingBehaviors {what}"
        ))))
    };
    let bool_at = |i: usize| -> Option<bool> {
        match args.get(i) {
            Some(DispatchArg::Bool(b)) => Some(*b),
            Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scene_windowing_behaviors.insert(handle, SceneWindowingBehaviorsState::default());
            DispatchValue::Object(handle)
        }
        "isClosable" | "closable" => dv_int(i64::from(state.closable)),
        "setClosable:" => {
            let Some(value) = bool_at(0) else {
                return invalid("closable must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.closable = value;
            rt.wave2.scene_windowing_behaviors.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isMiniaturizable" | "miniaturizable" => dv_int(i64::from(state.miniaturizable)),
        "setMiniaturizable:" => {
            let Some(value) = bool_at(0) else {
                return invalid("miniaturizable must be BOOL");
            };
            let mut fresh = state.clone();
            fresh.miniaturizable = value;
            rt.wave2.scene_windowing_behaviors.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copyWithZone:" | "copy" => {
            let copy = rt.alloc_aux("UISceneWindowingBehaviors");
            rt.wave2.scene_windowing_behaviors.insert(copy, state.clone());
            DispatchValue::Object(copy)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISceneWindowingBehaviors: closable={} miniaturizable={}>",
            state.closable, state.miniaturizable
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn screenshot_service_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 298. Delegate
    // held real, windowScene nil
    // (no scene attached); wrong
    // types raise, old delegate
    // stays. No screenshot or PDF
    // is captured or generated.
    let state = rt.wave2.screenshot_services.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIScreenshotService {what}"
        ))))
    };
    let object_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(v)) => Some(*v),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.screenshot_services.insert(handle, ScreenshotServiceState::default());
            DispatchValue::Object(handle)
        }
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let Some(value) = object_at(0) else {
                return invalid("delegate must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.delegate = value;
            rt.wave2.screenshot_services.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "windowScene" => DispatchValue::Object(state.window_scene),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIScreenshotService: delegate={} windowScene={}>",
            state.delegate, state.window_scene
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scribble_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 299. Delegate
    // held real from
    // initWithDelegate:;
    // handlingWriting and
    // pencilInputExpected stay NO,
    // wrong types raise, old
    // delegate stays. No scribble
    // recognition is faked.
    let state = rt.wave2.scribble_interactions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIScribbleInteraction {what}"
        ))))
    };
    let object_at = |i: usize| -> Option<u64> {
        match args.get(i) {
            Some(DispatchArg::Object(v)) => Some(*v),
            _ => None,
        }
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scribble_interactions.insert(handle, ScribbleInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithDelegate:" => {
            let Some(value) = object_at(0) else {
                return invalid("delegate must be an object or nil");
            };
            let mut fresh = ScribbleInteractionState::default();
            fresh.delegate = value;
            rt.wave2.scribble_interactions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "delegate" => DispatchValue::Object(state.delegate),
        "isHandlingWriting" | "handlingWriting" => dv_int(i64::from(state.handling_writing)),
        "isPencilInputExpected" | "pencilInputExpected" => dv_int(i64::from(state.pencil_input_expected)),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIScribbleInteraction: delegate={} handlingWriting={} pencilInputExpected={}>",
            state.delegate, state.handling_writing, state.pencil_input_expected
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scroll_edge_effect_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 300. Style
    // (0 automatic, 1 soft,
    // 2 hard) and isHidden held
    // real; wrong types and
    // out-of-range styles raise,
    // old values stay. No scroll
    // edge effect is rendered.
    let state = rt.wave2.scroll_edge_effects.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIScrollEdgeEffect {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scroll_edge_effects.insert(handle, ScrollEdgeEffectState::default());
            DispatchValue::Object(handle)
        }
        "automatic" => dv_int(0),
        "soft" => dv_int(1),
        "hard" => dv_int(2),
        "style" => dv_int(state.style),
        "setStyle:" => {
            let value = match args.get(0) {
                Some(DispatchArg::Int(v)) if (0..=2).contains(v) => *v,
                _ => return invalid("style must be 0 automatic, 1 soft or 2 hard"),
            };
            let mut fresh = state.clone();
            fresh.style = value;
            rt.wave2.scroll_edge_effects.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isHidden" | "hidden" => dv_int(i64::from(state.is_hidden)),
        "setHidden:" | "setIsHidden:" => {
            let value = match args.get(0) {
                Some(DispatchArg::Bool(b)) => *b,
                Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => *v != 0,
                _ => return invalid("isHidden must be BOOL"),
            };
            let mut fresh = state.clone();
            fresh.is_hidden = value;
            rt.wave2.scroll_edge_effects.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIScrollEdgeEffect: style={} isHidden={}>",
            state.style, state.is_hidden
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn scroll_edge_element_container_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 301.
    // scrollView and edge
    // (UIRectEdge bits 0..=15)
    // held real from
    // initWithScrollView:edge:;
    // wrong types raise, old
    // values stay. No scroll
    // edge effect is rendered.
    let state = rt.wave2.scroll_edge_element_container_interactions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIScrollEdgeElementContainerInteraction {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.scroll_edge_element_container_interactions.insert(handle, ScrollEdgeElementContainerInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithScrollView:edge:" => {
            let scroll_view = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                _ => return invalid("scrollView must be an object or nil"),
            };
            let edge = match args.get(1) {
                Some(DispatchArg::Int(v)) if (0..=15).contains(v) => *v,
                _ => return invalid("edge must be UIRectEdge bits 0..=15"),
            };
            rt.wave2.scroll_edge_element_container_interactions.insert(handle, ScrollEdgeElementContainerInteractionState { scroll_view, edge });
            DispatchValue::Object(handle)
        }
        "scrollView" => DispatchValue::Object(state.scroll_view),
        "edge" => dv_int(state.edge),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIScrollEdgeElementContainerInteraction: scrollView={} edge={}>",
            state.scroll_view, state.edge
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn search_container_view_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 302.
    // searchController held real
    // from initWithSearchController:;
    // wrong types raise, old
    // value stays. No search UI
    // is presented or faked.
    let state = rt.wave2.search_container_view_controllers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchContainerViewController {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" | "initWithNibName:bundle:" => {
            rt.wave2.search_container_view_controllers.insert(handle, SearchContainerViewControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithSearchController:" => {
            let search_controller = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                _ => return invalid("searchController must be an object or nil"),
            };
            rt.wave2.search_container_view_controllers.insert(handle, SearchContainerViewControllerState { search_controller });
            DispatchValue::Object(handle)
        }
        "searchController" => DispatchValue::Object(state.search_controller),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchContainerViewController: searchController={}>",
            state.search_controller
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn search_display_controller_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 303.
    // searchBar, contents controller,
    // delegate, data source, results
    // delegate, title, active and
    // displays-in-nav-bar held real;
    // wrong types raise, old values
    // stay. No search UI presented.
    let state = rt.wave2.search_display_controllers.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchDisplayController {what}"
        ))))
    };
    let obj = |args: &[DispatchArg], i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        _ => None,
    };
    let boolean = |args: &[DispatchArg], i: usize| match args.get(i) {
        Some(DispatchArg::Bool(b)) => Some(*b),
        Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.search_display_controllers.insert(handle, SearchDisplayControllerState::default());
            DispatchValue::Object(handle)
        }
        "initWithSearchBar:contentsController:" => {
            let (Some(search_bar), Some(contents)) = (obj(args, 0), obj(args, 1)) else {
                return invalid("searchBar and contentsController must be objects or nil");
            };
            rt.wave2.search_display_controllers.insert(handle, SearchDisplayControllerState {
                search_bar,
                search_contents_controller: contents,
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "searchBar" => DispatchValue::Object(state.search_bar),
        "searchContentsController" => DispatchValue::Object(state.search_contents_controller),
        "navigationItem" => DispatchValue::Object(0),
        "searchResultsTableView" => DispatchValue::Object(0),
        "delegate" => DispatchValue::Object(state.delegate),
        "setDelegate:" => {
            let Some(v) = obj(args, 0) else { return invalid("delegate must be an object or nil"); };
            let mut fresh = state.clone(); fresh.delegate = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "searchResultsDataSource" => DispatchValue::Object(state.search_results_data_source),
        "setSearchResultsDataSource:" => {
            let Some(v) = obj(args, 0) else { return invalid("searchResultsDataSource must be an object or nil"); };
            let mut fresh = state.clone(); fresh.search_results_data_source = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "searchResultsDelegate" => DispatchValue::Object(state.search_results_delegate),
        "setSearchResultsDelegate:" => {
            let Some(v) = obj(args, 0) else { return invalid("searchResultsDelegate must be an object or nil"); };
            let mut fresh = state.clone(); fresh.search_results_delegate = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "searchResultsTitle" => DispatchValue::Text(state.search_results_title.clone()),
        "setSearchResultsTitle:" => {
            let title = match args.get(0) {
                Some(DispatchArg::Text(t)) => t.clone(),
                Some(DispatchArg::Object(0)) => String::new(),
                _ => return invalid("searchResultsTitle must be a string or nil"),
            };
            let mut fresh = state.clone(); fresh.search_results_title = title;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isActive" | "active" => dv_int(i64::from(state.is_active)),
        "setActive:" => {
            let Some(v) = boolean(args, 0) else { return invalid("active must be BOOL"); };
            let mut fresh = state.clone(); fresh.is_active = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "setActive:animated:" => {
            let (Some(v), Some(_animated)) = (boolean(args, 0), boolean(args, 1)) else {
                return invalid("active and animated must be BOOL");
            };
            let mut fresh = state.clone(); fresh.is_active = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "displaysSearchBarInNavigationBar" => dv_int(i64::from(state.displays_search_bar_in_navigation_bar)),
        "setDisplaysSearchBarInNavigationBar:" => {
            let Some(v) = boolean(args, 0) else { return invalid("displaysSearchBarInNavigationBar must be BOOL"); };
            let mut fresh = state.clone(); fresh.displays_search_bar_in_navigation_bar = v;
            rt.wave2.search_display_controllers.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchDisplayController: searchBar={} isActive={} searchResultsTitle={}>",
            state.search_bar, state.is_active, state.search_results_title
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn search_suggestion_item_state(selector: &str, args: &[DispatchArg]) -> Option<Result<SearchSuggestionItemState, String>> {
    // Shared init/factory parsing
    // for gate widening 304.
    let text = |i: usize| match args.get(i) {
        Some(DispatchArg::Text(v)) => Some(v.clone()),
        Some(DispatchArg::Object(0)) => Some(String::new()),
        _ => None,
    };
    let attributed = |i: usize| match args.get(i) {
        Some(DispatchArg::Attributed(v)) => Some(Some(v.clone())),
        Some(DispatchArg::Object(0)) => Some(None),
        _ => None,
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        _ => None,
    };
    let bad = |what: &str| Some(Err(format!(
        "NSInvalidArgumentException: UISearchSuggestionItem {what}"
    )));
    let state = match selector {
        "initWithLocalizedSuggestion:"
        | "suggestionWithLocalizedSuggestion:" => {
            let Some(suggestion) = text(0) else {
                return bad("localizedSuggestion must be a string or nil");
            };
            SearchSuggestionItemState {
                localized_suggestion: suggestion,
                ..Default::default()
            }
        }
        "initWithLocalizedSuggestion:localizedDescription:"
        | "suggestionWithLocalizedSuggestion:descriptionString:" => {
            let (Some(suggestion), Some(description)) = (text(0), text(1)) else {
                return bad("localizedSuggestion and localizedDescription must be strings or nil");
            };
            SearchSuggestionItemState {
                localized_suggestion: suggestion,
                localized_description: description,
                ..Default::default()
            }
        }
        "initWithLocalizedSuggestion:localizedDescription:iconImage:"
        | "suggestionWithLocalizedSuggestion:descriptionString:iconImage:" => {
            let (Some(suggestion), Some(description), Some(icon)) =
                (text(0), text(1), object(2)) else {
                return bad("localizedSuggestion and localizedDescription must be strings or nil and iconImage an object or nil");
            };
            SearchSuggestionItemState {
                localized_suggestion: suggestion,
                localized_description: description,
                icon_image: icon,
                ..Default::default()
            }
        }
        "initWithLocalizedAttributedSuggestion:"
        | "suggestionWithLocalizedAttributedSuggestion:" => {
            let Some(suggestion) = attributed(0) else {
                return bad("localizedAttributedSuggestion must be an attributed string or nil");
            };
            SearchSuggestionItemState {
                localized_attributed_suggestion: suggestion,
                ..Default::default()
            }
        }
        "initWithLocalizedAttributedSuggestion:localizedDescription:"
        | "suggestionWithLocalizedAttributedSuggestion:descriptionString:" => {
            let (Some(suggestion), Some(description)) =
                (attributed(0), text(1)) else {
                return bad("localizedAttributedSuggestion must be an attributed string or nil and localizedDescription a string or nil");
            };
            SearchSuggestionItemState {
                localized_attributed_suggestion: suggestion,
                localized_description: description,
                ..Default::default()
            }
        }
        "initWithLocalizedAttributedSuggestion:localizedDescription:iconImage:"
        | "suggestionWithLocalizedAttributedSuggestion:descriptionString:iconImage:" => {
            let (Some(suggestion), Some(description), Some(icon)) =
                (attributed(0), text(1), object(2)) else {
                return bad("localizedAttributedSuggestion must be an attributed string or nil, localizedDescription a string or nil and iconImage an object or nil");
            };
            SearchSuggestionItemState {
                localized_attributed_suggestion: suggestion,
                localized_description: description,
                icon_image: icon,
                ..Default::default()
            }
        }
        _ => return None,
    };
    Some(Ok(state))
}

fn search_suggestion_item_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 304.
    // Suggestion, attributed
    // suggestion, description,
    // icon and represented
    // object held real; wrong
    // types raise, old values
    // stay. No suggestion UI
    // is presented or faked.
    let state = rt.wave2.search_suggestion_items.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchSuggestionItem {what}"
        ))))
    };
    if selector.starts_with("initWithLocalized") {
        return match search_suggestion_item_state(selector, args) {
            Some(Ok(fresh)) => {
                rt.wave2.search_suggestion_items.insert(handle, fresh);
                Some(Ok(DispatchValue::Object(handle)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    if selector.starts_with("suggestionWithLocalized") {
        return match search_suggestion_item_state(selector, args) {
            Some(Ok(fresh)) => {
                let item = rt.alloc_aux("UISearchSuggestionItem");
                rt.wave2.search_suggestion_items.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.search_suggestion_items.insert(handle, SearchSuggestionItemState::default());
            DispatchValue::Object(handle)
        }
        "localizedSuggestion" => {
            if !state.localized_suggestion.is_empty() {
                DispatchValue::Text(state.localized_suggestion.clone())
            } else if let Some(runs) = &state.localized_attributed_suggestion {
                DispatchValue::Text(runs.iter().map(|run| run.text.as_str()).collect())
            } else {
                DispatchValue::Text(String::new())
            }
        }
        "localizedAttributedSuggestion" => match &state.localized_attributed_suggestion {
            Some(runs) => DispatchValue::Attributed(runs.clone()),
            None => DispatchValue::Object(0),
        },
        "localizedDescription" => DispatchValue::Text(state.localized_description.clone()),
        "iconImage" => DispatchValue::Object(state.icon_image),
        "representedObject" => DispatchValue::Object(state.represented_object),
        "setRepresentedObject:" => {
            let Some(v) = (match args.get(0) {
                Some(DispatchArg::Object(v)) => Some(*v),
                _ => None,
            }) else {
                return invalid("representedObject must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.represented_object = v;
            rt.wave2.search_suggestion_items.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchSuggestionItem: localizedSuggestion={} localizedDescription={} iconImage={}>",
            state.localized_suggestion, state.localized_description, state.icon_image
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn search_tab_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 305.
    // Identifier, title, image,
    // view-controller provider
    // and automatically-activates-
    // search (default true) held
    // real; wrong types raise,
    // old values stay. No tab
    // bar or search UI presented.
    let state = rt.wave2.search_tabs.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchTab {what}"
        ))))
    };
    let text = |i: usize| match args.get(i) {
        Some(DispatchArg::Text(v)) => Some(v.clone()),
        Some(DispatchArg::Object(0)) => Some(String::new()),
        _ => None,
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.search_tabs.insert(handle, SearchTabState::default());
            DispatchValue::Object(handle)
        }
        "initWithViewControllerProvider:" => {
            let Some(provider) = object(0) else {
                return invalid("viewControllerProvider must be a block or nil");
            };
            rt.wave2.search_tabs.insert(handle, SearchTabState {
                view_controller_provider: provider,
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "initWithTitle:image:identifier:viewControllerProvider:" => {
            let (Some(title), Some(image), Some(identifier), Some(provider)) =
                (text(0), object(1), text(2), object(3)) else {
                return invalid("title and identifier must be strings or nil and image and viewControllerProvider objects or nil");
            };
            rt.wave2.search_tabs.insert(handle, SearchTabState {
                identifier,
                title,
                image,
                view_controller_provider: provider,
                ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        "identifier" => DispatchValue::Text(state.identifier.clone()),
        "title" => DispatchValue::Text(state.title.clone()),
        "setTitle:" => {
            let Some(v) = text(0) else {
                return invalid("title must be a string or nil");
            };
            let mut fresh = state.clone();
            fresh.title = v;
            rt.wave2.search_tabs.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "image" => DispatchValue::Object(state.image),
        "setImage:" => {
            let Some(v) = object(0) else {
                return invalid("image must be an object or nil");
            };
            let mut fresh = state.clone();
            fresh.image = v;
            rt.wave2.search_tabs.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "automaticallyActivatesSearch" => {
            dv_int(i64::from(state.automatically_activates_search))
        }
        "setAutomaticallyActivatesSearch:" => {
            let value = match args.get(0) {
                Some(DispatchArg::Bool(b)) => *b,
                Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => *v != 0,
                _ => return invalid("automaticallyActivatesSearch must be BOOL"),
            };
            let mut fresh = state.clone();
            fresh.automatically_activates_search = value;
            rt.wave2.search_tabs.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchTab: identifier={} title={} automaticallyActivatesSearch={}>",
            state.identifier, state.title, state.automatically_activates_search
        )),
        _ => return None,
    };
    Some(Ok(result))
}


fn search_token_state(selector: &str, args: &[DispatchArg]) -> Option<Result<SearchTokenState, String>> {
    // Shared init/factory parsing
    // for gate widening 307.
    let bad = |what: &str| Some(Err(format!(
        "NSInvalidArgumentException: UISearchToken {what}"
    )));
    let state = match selector {
        "initWithIcon:text:" | "tokenWithIcon:text:" => {
            let icon = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                _ => return bad("icon must be an object or nil"),
            };
            let text = match args.get(1) {
                Some(DispatchArg::Text(v)) => v.clone(),
                Some(DispatchArg::Object(0)) => String::new(),
                _ => return bad("text must be a string or nil"),
            };
            SearchTokenState { icon, text, represented_object: 0 }
        }
        _ => return None,
    };
    Some(Ok(state))
}

fn search_text_field_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 306.
    // Tokens, suggestions, token
    // background color and copy/
    // delete flags (default true)
    // held real; wrong types and
    // out-of-range token indexes
    // raise, old values stay.
    // No search field UI shown.
    let state = rt.wave2.search_text_fields.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchTextField {what}"
        ))))
    };
    let objects = |i: usize| match args.get(i) {
        Some(DispatchArg::Objects(v)) => Some(v.clone()),
        Some(DispatchArg::Object(0)) => Some(Vec::new()),
        _ => None,
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    let index = |i: usize| match args.get(i) {
        Some(DispatchArg::Int(v)) => Some(*v),
        _ => None,
    };
    let flag = |i: usize| match args.get(i) {
        Some(DispatchArg::Bool(b)) => Some(*b),
        Some(DispatchArg::Int(v)) if *v == 0 || *v == 1 => Some(*v != 0),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.search_text_fields.insert(handle, SearchTextFieldState::default());
            DispatchValue::Object(handle)
        }
        "tokens" => DispatchValue::Objects(state.tokens.clone()),
        "setTokens:" => {
            let Some(v) = objects(0) else {
                return invalid("tokens must be an array or nil");
            };
            let mut fresh = state.clone(); fresh.tokens = v;
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "searchSuggestions" => DispatchValue::Objects(state.search_suggestions.clone()),
        "setSearchSuggestions:" => {
            let Some(v) = objects(0) else {
                return invalid("searchSuggestions must be an array or nil");
            };
            let mut fresh = state.clone(); fresh.search_suggestions = v;
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "tokenBackgroundColor" => DispatchValue::Object(state.token_background_color),
        "setTokenBackgroundColor:" => {
            let Some(v) = object(0) else {
                return invalid("tokenBackgroundColor must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.token_background_color = v;
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "allowsCopyingTokens" => dv_int(i64::from(state.allows_copying_tokens)),
        "setAllowsCopyingTokens:" => {
            let Some(v) = flag(0) else {
                return invalid("allowsCopyingTokens must be BOOL");
            };
            let mut fresh = state.clone(); fresh.allows_copying_tokens = v;
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "allowsDeletingTokens" => dv_int(i64::from(state.allows_deleting_tokens)),
        "setAllowsDeletingTokens:" => {
            let Some(v) = flag(0) else {
                return invalid("allowsDeletingTokens must be BOOL");
            };
            let mut fresh = state.clone(); fresh.allows_deleting_tokens = v;
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "insertToken:atIndex:" => {
            let (Some(token), Some(at)) = (object(0), index(1)) else {
                return invalid("token must be an object and index an integer");
            };
            if token == 0 || at < 0 || at as usize > state.tokens.len() {
                return invalid("token must be non-nil and index within tokens");
            }
            let mut fresh = state.clone();
            fresh.tokens.insert(at as usize, token);
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "removeTokenAtIndex:" => {
            let Some(at) = index(0) else {
                return invalid("index must be an integer");
            };
            if at < 0 || at as usize >= state.tokens.len() {
                return invalid("index must be within tokens");
            }
            let mut fresh = state.clone();
            fresh.tokens.remove(at as usize);
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "positionOfTokenAtIndex:" => {
            let Some(at) = index(0) else {
                return invalid("index must be an integer");
            };
            if at < 0 || at as usize >= state.tokens.len() {
                return invalid("index must be within tokens");
            }
            // No text layout exists,
            // so no position is faked.
            DispatchValue::Object(0)
        }
        "replaceTextualPortionOfRange:withToken:atIndex:" => {
            let (Some(_range), Some(token), Some(at)) =
                (object(0), object(1), index(2)) else {
                return invalid("range and token must be objects and index an integer");
            };
            if token == 0 || at < 0 || at as usize > state.tokens.len() {
                return invalid("token must be non-nil and index within tokens");
            }
            let mut fresh = state.clone();
            fresh.tokens.insert(at as usize, token);
            rt.wave2.search_text_fields.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "tokensInRange:" => {
            let Some(_range) = object(0) else {
                return invalid("range must be an object or nil");
            };
            DispatchValue::Objects(state.tokens.clone())
        }
        "textualRange" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchTextField: tokens={} searchSuggestions={} allowsCopyingTokens={} allowsDeletingTokens={}>",
            state.tokens.len(), state.search_suggestions.len(),
            state.allows_copying_tokens, state.allows_deleting_tokens
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn search_token_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 307.
    // Icon, text and represented
    // object held real; wrong
    // types raise, old values
    // stay. No token UI shown.
    let state = rt.wave2.search_tokens.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISearchToken {what}"
        ))))
    };
    if selector == "initWithIcon:text:" || selector == "tokenWithIcon:text:" {
        return match search_token_state(selector, args) {
            Some(Ok(fresh)) => {
                if selector.starts_with("tokenWith") {
                    let item = rt.alloc_aux("UISearchToken");
                    rt.wave2.search_tokens.insert(item, fresh);
                    Some(Ok(DispatchValue::Object(item)))
                } else {
                    rt.wave2.search_tokens.insert(handle, fresh);
                    Some(Ok(DispatchValue::Object(handle)))
                }
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.search_tokens.insert(handle, SearchTokenState::default());
            DispatchValue::Object(handle)
        }
        "representedObject" => DispatchValue::Object(state.represented_object),
        "setRepresentedObject:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                _ => return invalid("representedObject must be an object or nil"),
            };
            let mut fresh = state.clone();
            fresh.represented_object = v;
            rt.wave2.search_tokens.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISearchToken: text={} icon={} representedObject={}>",
            state.text, state.icon, state.represented_object
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn shadow_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 308.
    // Color, offset, opacity,
    // radius and path held real;
    // wrong types and out-of-range
    // opacity/radius raise, old
    // values stay. No shadow shown.
    let state = rt.wave2.shadow_properties.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIShadowProperties {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    let number = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() => Some(*v),
        Some(DispatchArg::Int(v)) => Some(*v as f64),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.shadow_properties.insert(handle, ShadowPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "color" => DispatchValue::Object(state.color),
        "setColor:" => {
            let Some(v) = object(0) else {
                return invalid("color must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.color = v;
            rt.wave2.shadow_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "offset" => DispatchValue::Size(CGSize::new(
            state.offset_width as f32, state.offset_height as f32)),
        "setOffset:" => {
            let (w, h) = match args.get(0) {
                Some(DispatchArg::Size(v)) => (v.width as f64, v.height as f64),
                Some(DispatchArg::Point(v)) => (v.x as f64, v.y as f64),
                _ => return invalid("offset must be a size"),
            };
            if !w.is_finite() || !h.is_finite() {
                return invalid("offset must be finite");
            }
            let mut fresh = state.clone();
            fresh.offset_width = w; fresh.offset_height = h;
            rt.wave2.shadow_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "opacity" => DispatchValue::Double(state.opacity),
        "setOpacity:" => {
            let Some(v) = number(0) else {
                return invalid("opacity must be a number");
            };
            if !(0.0..=1.0).contains(&v) {
                return invalid("opacity must be within 0 to 1");
            }
            let mut fresh = state.clone(); fresh.opacity = v;
            rt.wave2.shadow_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "radius" => DispatchValue::Double(state.radius),
        "setRadius:" => {
            let Some(v) = number(0) else {
                return invalid("radius must be a number");
            };
            if v < 0.0 {
                return invalid("radius must not be negative");
            }
            let mut fresh = state.clone(); fresh.radius = v;
            rt.wave2.shadow_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "path" => DispatchValue::Object(state.path),
        "setPath:" => {
            let Some(v) = object(0) else {
                return invalid("path must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.path = v;
            rt.wave2.shadow_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIShadowProperties: color={} offset={}x{} opacity={} radius={} path={}>",
            state.color, state.offset_width, state.offset_height,
            state.opacity, state.radius, state.path
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn shape_state(selector: &str, args: &[DispatchArg]) -> Option<Result<ShapeState, String>> {
    // Shared factory parsing
    // for gate widening 309.
    let bad = |what: &str| Some(Err(format!(
        "NSInvalidArgumentException: UIShape {what}"
    )));
    let number = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() => Some(*v),
        Some(DispatchArg::Int(v)) => Some(*v as f64),
        _ => None,
    };
    let integer = |i: usize| match args.get(i) {
        Some(DispatchArg::Int(v)) => Some(*v),
        _ => None,
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    let mut state = ShapeState::default();
    match selector {
        "capsuleShape" => state.kind = "capsule".to_string(),
        "circleShape" => state.kind = "circle".to_string(),
        "rectShape" => {}
        "rectShapeWithCornerRadius:"
        | "rectShapeWithCornerRadius:cornerCurve:"
        | "rectShapeWithCornerRadius:cornerCurve:maskedCorners:" => {
            let Some(radius) = number(0) else {
                return bad("cornerRadius must be a number");
            };
            if radius < 0.0 {
                return bad("cornerRadius must not be negative");
            }
            state.corner_radius = radius;
            if selector.contains("cornerCurve:") {
                let Some(curve) = integer(1) else {
                    return bad("cornerCurve must be an integer");
                };
                if curve != 0 && curve != 1 {
                    return bad("cornerCurve must be 0 or 1");
                }
                state.corner_curve = curve;
            }
            if selector.contains("maskedCorners:") {
                let Some(masked) = integer(2) else {
                    return bad("maskedCorners must be an integer");
                };
                if !(0..=15).contains(&masked) {
                    return bad("maskedCorners must be within 0 to 15");
                }
                state.masked_corners = masked;
            }
        }
        "fixedRectShapeWithRect:"
        | "fixedRectShapeWithRect:cornerRadius:"
        | "fixedRectShapeWithRect:cornerRadius:cornerCurve:maskedCorners:" => {
            let rect = match args.get(0) {
                Some(DispatchArg::Rect(v)) => *v,
                _ => return bad("rect must be a rect"),
            };
            state.kind = "fixedRect".to_string();
            state.rect_x = rect.origin.x as f64;
            state.rect_y = rect.origin.y as f64;
            state.rect_width = rect.size.width as f64;
            state.rect_height = rect.size.height as f64;
            if selector.contains("cornerRadius:") {
                let Some(radius) = number(1) else {
                    return bad("cornerRadius must be a number");
                };
                if radius < 0.0 {
                    return bad("cornerRadius must not be negative");
                }
                state.corner_radius = radius;
            }
            if selector.contains("cornerCurve:") {
                let Some(curve) = integer(2) else {
                    return bad("cornerCurve must be an integer");
                };
                if curve != 0 && curve != 1 {
                    return bad("cornerCurve must be 0 or 1");
                }
                state.corner_curve = curve;
            }
            if selector.contains("maskedCorners:") {
                let Some(masked) = integer(3) else {
                    return bad("maskedCorners must be an integer");
                };
                if !(0..=15).contains(&masked) {
                    return bad("maskedCorners must be within 0 to 15");
                }
                state.masked_corners = masked;
            }
        }
        "shapeWithBezierPath:" => {
            let Some(path) = object(0) else {
                return bad("bezierPath must be an object");
            };
            if path == 0 {
                return bad("bezierPath must be non-nil");
            }
            state.kind = "bezierPath".to_string();
            state.bezier_path = path;
        }
        "shapeWithProvider:" => {
            let Some(provider) = object(0) else {
                return bad("provider must be an object");
            };
            if provider == 0 {
                return bad("provider must be non-nil");
            }
            state.kind = "provider".to_string();
            state.provider = provider;
        }
        _ => return None,
    }
    Some(Ok(state))
}

fn shape_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 309.
    // Kind, corner values, fixed
    // rect, inset and path/provider
    // held real; wrong types raise,
    // old values stay. No shape shown.
    let state = rt.wave2.shapes.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIShape {what}"
        ))))
    };
    if let Some(parsed) = shape_state(selector, args) {
        return match parsed {
            Ok(fresh) => {
                let item = rt.alloc_aux("UIShape");
                rt.wave2.shapes.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Err(message) => Some(Err(UIKitError::InvalidState(message))),
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.shapes.insert(handle, ShapeState::default());
            DispatchValue::Object(handle)
        }
        "shapeByApplyingInset:" => {
            let inset = match args.get(0) {
                Some(DispatchArg::Number(v)) if v.is_finite() => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("inset must be a number"),
            };
            let mut fresh = state.clone();
            fresh.inset += inset;
            fresh.inset_top += inset;
            fresh.inset_left += inset;
            fresh.inset_bottom += inset;
            fresh.inset_right += inset;
            let item = rt.alloc_aux("UIShape");
            rt.wave2.shapes.insert(item, fresh);
            DispatchValue::Object(item)
        }
        "shapeByApplyingInsets:" => {
            let (top, left, bottom, right) = match args.get(0) {
                Some(DispatchArg::Insets(t, l, b, r)) =>
                    (*t as f64, *l as f64, *b as f64, *r as f64),
                _ => return invalid("insets must be edge insets"),
            };
            let mut fresh = state.clone();
            fresh.inset_top += top;
            fresh.inset_left += left;
            fresh.inset_bottom += bottom;
            fresh.inset_right += right;
            let item = rt.alloc_aux("UIShape");
            rt.wave2.shapes.insert(item, fresh);
            DispatchValue::Object(item)
        }
        "resolvedShapeInContext:" => {
            match args.get(0) {
                Some(DispatchArg::Object(_)) | Some(DispatchArg::Guest(_)) => {}
                _ => return invalid("context must be an object or nil"),
            }
            // No layout context exists,
            // so the stored shape is
            // returned as a copy, not
            // a faked resolved path.
            let item = rt.alloc_aux("UIShape");
            rt.wave2.shapes.insert(item, state.clone());
            DispatchValue::Object(item)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIShape: kind={} cornerRadius={} cornerCurve={} maskedCorners={} rect={},{},{}x{} inset={} bezierPath={} provider={}>",
            state.kind, state.corner_radius, state.corner_curve,
            state.masked_corners, state.rect_x, state.rect_y,
            state.rect_width, state.rect_height, state.inset,
            state.bezier_path, state.provider
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn shape_resolution_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 310.
    // Content shape held real;
    // wrong types raise, old
    // value stays. Nothing resolved.
    let state = rt.wave2.shape_resolution_contexts.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIShapeResolutionContext {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.shape_resolution_contexts.insert(handle, ShapeResolutionContextState::default());
            DispatchValue::Object(handle)
        }
        "initWithContentShape:" => {
            let Some(v) = object(0) else {
                return invalid("contentShape must be an object or nil");
            };
            rt.wave2.shape_resolution_contexts.insert(handle,
                ShapeResolutionContextState { content_shape: v });
            DispatchValue::Object(handle)
        }
        "contentShape" => DispatchValue::Object(state.content_shape),
        "setContentShape:" => {
            let Some(v) = object(0) else {
                return invalid("contentShape must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.content_shape = v;
            rt.wave2.shape_resolution_contexts.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIShapeResolutionContext: contentShape={}>",
            state.content_shape
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn slider_tick_state(selector: &str, args: &[DispatchArg]) -> Option<Result<SliderTickState, String>> {
    // Shared factory parsing
    // for gate widening 311.
    let bad = |what: &str| Some(Err(format!(
        "NSInvalidArgumentException: UISliderTick {what}"
    )));
    if selector != "tickWithPosition:title:image:"
        && selector != "initWithPosition:title:image:" {
        return None;
    }
    let position = match args.get(0) {
        Some(DispatchArg::Number(v)) if v.is_finite() => *v,
        Some(DispatchArg::Int(v)) => *v as f64,
        _ => return bad("position must be a number"),
    };
    if !(0.0..=1.0).contains(&position) {
        return bad("position must be within 0 to 1");
    }
    let title = match args.get(1) {
        Some(DispatchArg::Text(v)) => v.clone(),
        Some(DispatchArg::Object(0)) | Some(DispatchArg::Guest(0)) => String::new(),
        _ => return bad("title must be a string or nil"),
    };
    let image = match args.get(2) {
        Some(DispatchArg::Object(v)) => *v,
        Some(DispatchArg::Guest(v)) => *v,
        _ => return bad("image must be an object or nil"),
    };
    Some(Ok(SliderTickState { position, title, image }))
}

fn slider_tick_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 311.
    // Position, title and image
    // held real; wrong types and
    // out-of-range position raise,
    // old values stay. No tick shown.
    let state = rt.wave2.slider_ticks.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISliderTick {what}"
        ))))
    };
    if selector == "initWithPosition:title:image:" {
        return match slider_tick_state(selector, args) {
            Some(Ok(fresh)) => {
                rt.wave2.slider_ticks.insert(handle, fresh);
                Some(Ok(DispatchValue::Object(handle)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.slider_ticks.insert(handle, SliderTickState::default());
            DispatchValue::Object(handle)
        }
        "position" => DispatchValue::Double(state.position),
        "setPosition:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Number(v)) if v.is_finite() => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("position must be a number"),
            };
            if !(0.0..=1.0).contains(&v) {
                return invalid("position must be within 0 to 1");
            }
            let mut fresh = state.clone(); fresh.position = v;
            rt.wave2.slider_ticks.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "title" => {
            if state.title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.title.clone())
            }
        }
        "setTitle:" => {
            let title = match args.get(0) {
                Some(DispatchArg::Text(v)) => v.clone(),
                Some(DispatchArg::Object(0)) | Some(DispatchArg::Guest(0)) => String::new(),
                _ => return invalid("title must be a string or nil"),
            };
            let mut fresh = state.clone(); fresh.title = title;
            rt.wave2.slider_ticks.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "image" => DispatchValue::Object(state.image),
        "setImage:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                _ => return invalid("image must be an object or nil"),
            };
            let mut fresh = state.clone(); fresh.image = v;
            rt.wave2.slider_ticks.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISliderTick: position={} title={} image={}>",
            state.position, state.title, state.image
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn slider_track_ticks(args: &[DispatchArg]) -> Option<Vec<u64>> {
    match args.get(0) {
        Some(DispatchArg::Objects(v)) if v.iter().all(|t| *t != 0) => Some(v.clone()),
        _ => None,
    }
}

fn slider_track_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 312.
    // Ticks and values held real;
    // wrong types and inverted
    // bounds raise, old values
    // stay. No track is shown.
    let state = rt.wave2.slider_track_configurations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISliderTrackConfiguration {what}"
        ))))
    };
    let number = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() => Some(*v),
        Some(DispatchArg::Int(v)) => Some(*v as f64),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.slider_track_configurations.insert(handle, SliderTrackConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "initWithTicks:" => {
            let Some(ticks) = slider_track_ticks(args) else {
                return invalid("ticks must be an array of ticks");
            };
            let mut fresh = SliderTrackConfigurationState::default();
            fresh.ticks = ticks;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        "ticks" => DispatchValue::Objects(state.ticks.clone()),
        "setTicks:" => {
            let Some(ticks) = slider_track_ticks(args) else {
                return invalid("ticks must be an array of ticks");
            };
            let mut fresh = state.clone(); fresh.ticks = ticks;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "allowsTickValuesOnly" => dv_int(i64::from(state.allows_tick_values_only)),
        "setAllowsTickValuesOnly:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Bool(v)) => *v,
                Some(DispatchArg::Int(0)) => false,
                Some(DispatchArg::Int(1)) => true,
                _ => return invalid("allowsTickValuesOnly must be a bool"),
            };
            let mut fresh = state.clone(); fresh.allows_tick_values_only = v;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "minimumEnabledValue" => DispatchValue::Double(state.minimum_enabled_value),
        "setMinimumEnabledValue:" => {
            let Some(v) = number(0) else {
                return invalid("minimumEnabledValue must be a number");
            };
            if v > state.maximum_enabled_value {
                return invalid("minimumEnabledValue must not exceed maximumEnabledValue");
            }
            let mut fresh = state.clone(); fresh.minimum_enabled_value = v;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "maximumEnabledValue" => DispatchValue::Double(state.maximum_enabled_value),
        "setMaximumEnabledValue:" => {
            let Some(v) = number(0) else {
                return invalid("maximumEnabledValue must be a number");
            };
            if v < state.minimum_enabled_value {
                return invalid("maximumEnabledValue must not be below minimumEnabledValue");
            }
            let mut fresh = state.clone(); fresh.maximum_enabled_value = v;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "neutralValue" => DispatchValue::Double(state.neutral_value),
        "setNeutralValue:" => {
            let Some(v) = number(0) else {
                return invalid("neutralValue must be a number");
            };
            let mut fresh = state.clone(); fresh.neutral_value = v;
            rt.wave2.slider_track_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISliderTrackConfiguration: ticks={} allowsTickValuesOnly={} minimumEnabledValue={} maximumEnabledValue={} neutralValue={}>",
            state.ticks.len(), state.allows_tick_values_only,
            state.minimum_enabled_value, state.maximum_enabled_value,
            state.neutral_value
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn smart_reply_text(args: &[DispatchArg]) -> Option<String> {
    match args.get(0) {
        Some(DispatchArg::Text(v)) => Some(v.clone()),
        Some(DispatchArg::Object(0)) | Some(DispatchArg::Guest(0)) => Some(String::new()),
        _ => None,
    }
}

fn smart_reply_suggestion_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 313.
    // Reply text held real;
    // wrong types raise, old
    // value stays. No reply
    // is generated or faked.
    let state = rt.wave2.smart_reply_suggestions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISmartReplySuggestion {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.smart_reply_suggestions.insert(handle, SmartReplySuggestionState::default());
            DispatchValue::Object(handle)
        }
        "initWithSmartReply:" => {
            let Some(v) = smart_reply_text(args) else {
                return invalid("smartReply must be a string or nil");
            };
            rt.wave2.smart_reply_suggestions.insert(handle,
                SmartReplySuggestionState { smart_reply: v });
            DispatchValue::Object(handle)
        }
        "smartReply" => {
            if state.smart_reply.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(state.smart_reply.clone())
            }
        }
        "setSmartReply:" => {
            let Some(v) = smart_reply_text(args) else {
                return invalid("smartReply must be a string or nil");
            };
            let mut fresh = state.clone(); fresh.smart_reply = v;
            rt.wave2.smart_reply_suggestions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISmartReplySuggestion: smartReply={}>",
            state.smart_reply
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn snap_behavior_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 314.
    // Item, snap point and damping
    // held real; wrong types, nil
    // item and out-of-range damping
    // raise, old values stay.
    // No physics is simulated.
    let state = rt.wave2.snap_behaviors.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISnapBehavior {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.snap_behaviors.insert(handle, SnapBehaviorState::default());
            DispatchValue::Object(handle)
        }
        "initWithItem:snapTo:" | "initWithItem:snapToPoint:" => {
            let item = match args.get(0) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("item must be a non-nil object"),
            };
            let (x, y) = match args.get(1) {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => {
                    (p.x as f64, p.y as f64)
                }
                _ => return invalid("snapPoint must be a point"),
            };
            rt.wave2.snap_behaviors.insert(handle, SnapBehaviorState {
                item, snap_x: x, snap_y: y, damping: 0.5,
            });
            DispatchValue::Object(handle)
        }
        "item" => DispatchValue::Object(state.item),
        "snapPoint" => DispatchValue::Point(CGPoint::new(
            state.snap_x as f32, state.snap_y as f32)),
        "setSnapPoint:" => {
            let (x, y) = match args.get(0) {
                Some(DispatchArg::Point(p)) if p.x.is_finite() && p.y.is_finite() => {
                    (p.x as f64, p.y as f64)
                }
                _ => return invalid("snapPoint must be a point"),
            };
            let mut fresh = state.clone(); fresh.snap_x = x; fresh.snap_y = y;
            rt.wave2.snap_behaviors.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "damping" => DispatchValue::Double(state.damping),
        "setDamping:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Number(v)) if v.is_finite() => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("damping must be a number"),
            };
            if !(0.0..=1.0).contains(&v) {
                return invalid("damping must be within 0 to 1");
            }
            let mut fresh = state.clone(); fresh.damping = v;
            rt.wave2.snap_behaviors.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISnapBehavior: item={} snapPoint=({}, {}) damping={}>",
            state.item, state.snap_x, state.snap_y, state.damping
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn split_arrangement_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 315.
    // Axes and dimension objects
    // held real; wrong types and
    // invalid axes raise, old
    // values stay. No layout done.
    let state = rt.wave2.split_arrangements.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISplitArrangement {what}"
        ))))
    };
    let axes_value = |i: usize| match args.get(i) {
        Some(DispatchArg::Int(v)) if (1..=3).contains(v) => Some(*v),
        _ => None,
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) => Some(*v),
        Some(DispatchArg::Guest(v)) => Some(*v),
        _ => None,
    };
    if selector == "axes:" {
        return match axes_value(0) {
            Some(axes) => {
                let item = rt.alloc_aux("UISplitArrangement");
                let mut fresh = state.clone(); fresh.axes = axes;
                rt.wave2.split_arrangements.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            None => invalid("axes must be 1, 2 or 3"),
        };
    }
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.split_arrangements.insert(handle, SplitArrangementState::default());
            DispatchValue::Object(handle)
        }
        "axes" => DispatchValue::Int(state.axes as u64),
        "setAxes:" => {
            let Some(axes) = axes_value(0) else {
                return invalid("axes must be 1, 2 or 3");
            };
            let mut fresh = state.clone(); fresh.axes = axes;
            rt.wave2.split_arrangements.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "minimum" => DispatchValue::Object(state.minimum),
        "setMinimum:" => {
            let Some(v) = object(0) else {
                return invalid("minimum must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.minimum = v;
            rt.wave2.split_arrangements.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "preferred" => DispatchValue::Object(state.preferred),
        "setPreferred:" => {
            let Some(v) = object(0) else {
                return invalid("preferred must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.preferred = v;
            rt.wave2.split_arrangements.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "maximum" => DispatchValue::Object(state.maximum),
        "setMaximum:" => {
            let Some(v) = object(0) else {
                return invalid("maximum must be an object or nil");
            };
            let mut fresh = state.clone(); fresh.maximum = v;
            rt.wave2.split_arrangements.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISplitArrangement: axes={} minimum={} preferred={} maximum={}>",
            state.axes, state.minimum, state.preferred, state.maximum
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn split_arrangement_dimension_state(selector: &str, args: &[DispatchArg]) -> Option<Result<SplitArrangementDimensionState, String>> {
    // Gate widening 316 factory parse.
    let invalid = |what: &str| Some(Err(format!(
        "NSInvalidArgumentException: UISplitArrangementDimension {what}")));
    let number = |i: usize| match args.get(i) {
        Some(DispatchArg::Number(v)) if v.is_finite() => Some(*v),
        Some(DispatchArg::Int(v)) => Some(*v as f64),
        _ => None,
    };
    match selector {
        "automaticDimension" => Some(Ok(SplitArrangementDimensionState { kind: 0, value: 0.0 })),
        "intrinsicDimension" => Some(Ok(SplitArrangementDimensionState { kind: 3, value: 0.0 })),
        "absoluteDimension:" => match number(0) {
            Some(v) if v >= 0.0 => Some(Ok(SplitArrangementDimensionState { kind: 1, value: v })),
            _ => invalid("absolute value must be a non-negative number"),
        },
        "fractionalDimension:" => match number(0) {
            Some(v) if (0.0..=1.0).contains(&v) => Some(Ok(SplitArrangementDimensionState { kind: 2, value: v })),
            _ => invalid("fractional value must be a number within 0 to 1"),
        },
        _ => None,
    }
}

fn split_arrangement_dimension_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 316.
    // Kind and value held real;
    // wrong types and out-of-range
    // values raise, old values stay.
    // No layout is performed.
    if let Some(parsed) = split_arrangement_dimension_state(selector, args) {
        return match parsed {
            Ok(fresh) => {
                let item = rt.alloc_aux("UISplitArrangementDimension");
                rt.wave2.split_arrangement_dimensions.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Err(message) => Some(Err(UIKitError::InvalidState(message))),
        };
    }
    let state = rt.wave2.split_arrangement_dimensions.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.split_arrangement_dimensions.insert(handle, SplitArrangementDimensionState::default());
            DispatchValue::Object(handle)
        }
        "kind" => DispatchValue::Int(state.kind as u64),
        "value" => DispatchValue::Double(state.value),
        "copy" | "copyWithZone:" => {
            let item = rt.alloc_aux("UISplitArrangementDimension");
            rt.wave2.split_arrangement_dimensions.insert(item, state.clone());
            DispatchValue::Object(item)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISplitArrangementDimension: kind={} value={}>",
            state.kind, state.value
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn split_arrangement_dimension_range_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 317.
    // Dimension objects held real;
    // nil and wrong types raise,
    // old values stay. No layout.
    let state = rt.wave2.split_arrangement_dimension_ranges.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISplitArrangementDimensionRange {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) if *v != 0 => Some(*v),
        Some(DispatchArg::Guest(v)) if *v != 0 => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.split_arrangement_dimension_ranges.insert(handle, SplitArrangementDimensionRangeState::default());
            DispatchValue::Object(handle)
        }
        "minimum" => DispatchValue::Object(state.minimum),
        "setMinimum:" => {
            let Some(v) = object(0) else {
                return invalid("minimum must be a non-nil object");
            };
            let mut fresh = state.clone(); fresh.minimum = v;
            rt.wave2.split_arrangement_dimension_ranges.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "preferred" => DispatchValue::Object(state.preferred),
        "setPreferred:" => {
            let Some(v) = object(0) else {
                return invalid("preferred must be a non-nil object");
            };
            let mut fresh = state.clone(); fresh.preferred = v;
            rt.wave2.split_arrangement_dimension_ranges.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "maximum" => DispatchValue::Object(state.maximum),
        "setMaximum:" => {
            let Some(v) = object(0) else {
                return invalid("maximum must be a non-nil object");
            };
            let mut fresh = state.clone(); fresh.maximum = v;
            rt.wave2.split_arrangement_dimension_ranges.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copy" | "copyWithZone:" => {
            let item = rt.alloc_aux("UISplitArrangementDimensionRange");
            rt.wave2.split_arrangement_dimension_ranges.insert(item, state.clone());
            DispatchValue::Object(item)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISplitArrangementDimensionRange: minimum={} preferred={} maximum={}>",
            state.minimum, state.preferred, state.maximum
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn split_arrangement_view_properties_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 318.
    // Range objects and priority
    // held real; nil, wrong types
    // and out-of-range priority
    // raise, old values stay.
    let state = rt.wave2.split_arrangement_view_properties.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISplitArrangementViewProperties {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) if *v != 0 => Some(*v),
        Some(DispatchArg::Guest(v)) if *v != 0 => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.split_arrangement_view_properties.insert(handle, SplitArrangementViewPropertiesState::default());
            DispatchValue::Object(handle)
        }
        "width" => DispatchValue::Object(state.width),
        "setWidth:" => {
            let Some(v) = object(0) else {
                return invalid("width must be a non-nil object");
            };
            let mut fresh = state.clone(); fresh.width = v;
            rt.wave2.split_arrangement_view_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "height" => DispatchValue::Object(state.height),
        "setHeight:" => {
            let Some(v) = object(0) else {
                return invalid("height must be a non-nil object");
            };
            let mut fresh = state.clone(); fresh.height = v;
            rt.wave2.split_arrangement_view_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "layoutPriority" => DispatchValue::Double(state.layout_priority),
        "setLayoutPriority:" => {
            let v = match args.get(0) {
                Some(DispatchArg::Number(v)) if v.is_finite() => *v,
                Some(DispatchArg::Int(v)) => *v as f64,
                _ => return invalid("layoutPriority must be a number"),
            };
            if !(0.0..=1000.0).contains(&v) {
                return invalid("layoutPriority must be within 0 to 1000");
            }
            let mut fresh = state.clone(); fresh.layout_priority = v;
            rt.wave2.split_arrangement_view_properties.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "copy" | "copyWithZone:" => {
            let item = rt.alloc_aux("UISplitArrangementViewProperties");
            rt.wave2.split_arrangement_view_properties.insert(item, state.clone());
            DispatchValue::Object(item)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISplitArrangementViewProperties: width={} height={} layoutPriority={}>",
            state.width, state.height, state.layout_priority
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn spring_loaded_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 319.
    // Behavior, effect, handler
    // and view held real; nil and
    // wrong types raise, old
    // values stay. No spring load.
    let state = rt.wave2.spring_loaded_interactions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISpringLoadedInteraction {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) if *v != 0 => Some(*v),
        Some(DispatchArg::Guest(v)) if *v != 0 => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.spring_loaded_interactions.insert(handle, SpringLoadedInteractionState::default());
            DispatchValue::Object(handle)
        }
        "initWithActivationHandler:" => {
            let Some(handler) = object(0) else {
                return invalid("activation handler must be a non-nil object");
            };
            rt.wave2.spring_loaded_interactions.insert(handle,
                SpringLoadedInteractionState { handler, ..Default::default() });
            DispatchValue::Object(handle)
        }
        "initWithInteractionBehavior:interactionEffect:activationHandler:" => {
            let (Some(behavior), Some(effect), Some(handler)) =
                (object(0), object(1), object(2)) else {
                return invalid("behavior, effect and activation handler must be non-nil objects");
            };
            rt.wave2.spring_loaded_interactions.insert(handle,
                SpringLoadedInteractionState { behavior, effect, handler, view: 0 });
            DispatchValue::Object(handle)
        }
        "interactionBehavior" => DispatchValue::Object(state.behavior),
        "interactionEffect" => DispatchValue::Object(state.effect),
        "activationHandler" => DispatchValue::Object(state.handler),
        "view" => DispatchValue::Object(state.view),
        "willMoveToView:" => {
            let view = match args.get(0) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                _ => return invalid("view must be an object or nil"),
            };
            let mut fresh = state.clone(); fresh.view = view;
            rt.wave2.spring_loaded_interactions.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "didMoveToView" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISpringLoadedInteraction: behavior={} effect={} handler={} view={}>",
            state.behavior, state.effect, state.handler, state.view
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn standard_text_cursor_view_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 320.
    // Frame, blinking and reset
    // count held real; wrong types
    // and negative sizes raise,
    // old values stay. No caret
    // animation is performed.
    let state = rt.wave2.standard_text_cursor_views.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIStandardTextCursorView {what}"
        ))))
    };
    let valid_frame = |f: &CGRect| {
        f.origin.x.is_finite() && f.origin.y.is_finite()
            && f.size.width.is_finite() && f.size.height.is_finite()
            && f.size.width >= 0.0 && f.size.height >= 0.0
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.standard_text_cursor_views.insert(handle, StandardTextCursorViewState::default());
            DispatchValue::Object(handle)
        }
        "initWithFrame:" => {
            let frame = match args.get(0) {
                Some(DispatchArg::Rect(f)) if valid_frame(f) => *f,
                _ => return invalid("frame must be a finite rect with non-negative size"),
            };
            rt.wave2.standard_text_cursor_views.insert(handle,
                StandardTextCursorViewState { frame, ..Default::default() });
            DispatchValue::Object(handle)
        }
        "frame" => DispatchValue::Rect(state.frame),
        "setFrame:" => {
            let frame = match args.get(0) {
                Some(DispatchArg::Rect(f)) if valid_frame(f) => *f,
                _ => return invalid("frame must be a finite rect with non-negative size"),
            };
            let mut fresh = state.clone(); fresh.frame = frame;
            rt.wave2.standard_text_cursor_views.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isBlinking" => dv_int(i64::from(state.blinking)),
        "setBlinking:" => {
            let blinking = match args.get(0) {
                Some(DispatchArg::Bool(v)) => *v,
                Some(DispatchArg::Int(0)) => false,
                Some(DispatchArg::Int(1)) => true,
                _ => return invalid("blinking must be a bool"),
            };
            let mut fresh = state.clone(); fresh.blinking = blinking;
            rt.wave2.standard_text_cursor_views.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "resetBlinkAnimation" => {
            let mut fresh = state.clone();
            fresh.blink_resets = fresh.blink_resets.saturating_add(1);
            rt.wave2.standard_text_cursor_views.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIStandardTextCursorView: frame={},{},{},{} blinking={} resets={}>",
            state.frame.origin.x, state.frame.origin.y,
            state.frame.size.width, state.frame.size.height,
            state.blinking, state.blink_resets
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn status_bar_manager_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 321.
    // Read-only frame, style and
    // hidden flag held real; no
    // window scene is attached, so
    // defaults are zero/default/
    // visible and no status bar
    // is shown or faked.
    let state = rt.wave2.status_bar_managers.get(&handle).cloned().unwrap_or_default();
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.status_bar_managers.insert(handle, StatusBarManagerState::default());
            DispatchValue::Object(handle)
        }
        "statusBarFrame" => DispatchValue::Rect(state.frame),
        "statusBarStyle" => dv_int(state.style),
        "isStatusBarHidden" | "statusBarHidden" => dv_int(i64::from(state.hidden)),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIStatusBarManager: frame={},{},{},{} style={} hidden={}>",
            state.frame.origin.x, state.frame.origin.y,
            state.frame.size.width, state.frame.size.height,
            state.style, state.hidden
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn storyboard_popover_segue_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 322.
    // Identifier, source and
    // destination held real; the
    // popover controller is nil
    // because no popover is
    // presented or faked. Wrong
    // types and nil endpoints
    // raise, old values stay.
    let state = rt.wave2.storyboard_popover_segue.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIStoryboardPopoverSegue {what}"
        ))))
    };
    let object = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) if *v != 0 => Some(*v),
        Some(DispatchArg::Guest(v)) if *v != 0 => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.storyboard_popover_segue.insert(handle, StoryboardPopoverSegueState::default());
            DispatchValue::Object(handle)
        }
        "initWithIdentifier:source:destination:" => {
            let identifier = match args.get(0) {
                Some(DispatchArg::Text(v)) => Some(v.clone()),
                Some(DispatchArg::Object(0)) | Some(DispatchArg::None) => None,
                _ => return invalid("identifier must be a string or nil"),
            };
            let (Some(source), Some(destination)) = (object(1), object(2)) else {
                return invalid("source and destination must be non-nil objects");
            };
            rt.wave2.storyboard_popover_segue.insert(handle,
                StoryboardPopoverSegueState { identifier, source, destination, performs: 0 });
            DispatchValue::Object(handle)
        }
        "identifier" => match &state.identifier {
            Some(v) => DispatchValue::Text(v.clone()),
            None => DispatchValue::Object(0),
        },
        "source" | "sourceViewController" => DispatchValue::Object(state.source),
        "destination" | "destinationViewController" => DispatchValue::Object(state.destination),
        "popoverController" => DispatchValue::Object(0),
        "perform" => {
            let mut fresh = state.clone();
            fresh.performs = fresh.performs.saturating_add(1);
            rt.wave2.storyboard_popover_segue.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIStoryboardPopoverSegue: identifier={} source={} destination={} popover=0 performs={}>",
            state.identifier.as_deref().unwrap_or("(null)"),
            state.source, state.destination, state.performs
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn storyboard_unwind_segue_source_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 323.
    // Source, sender and unwind
    // action name held real; nil
    // source, wrong types and an
    // empty action raise, old
    // values stay. No unwind is
    // performed or faked.
    let state = rt.wave2.storyboard_unwind_segue_sources.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UIStoryboardUnwindSegueSource {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.storyboard_unwind_segue_sources.insert(handle, StoryboardUnwindSegueSourceState::default());
            DispatchValue::Object(handle)
        }
        "initWithSource:sender:unwindAction:" => {
            let source = match args.get(0) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("source must be a non-nil object"),
            };
            let sender = match args.get(1) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                Some(DispatchArg::None) => 0,
                _ => return invalid("sender must be an object or nil"),
            };
            let action = match args.get(2) {
                Some(DispatchArg::Text(v)) if !v.is_empty() => v.clone(),
                _ => return invalid("unwind action must be a non-empty selector name"),
            };
            rt.wave2.storyboard_unwind_segue_sources.insert(handle,
                StoryboardUnwindSegueSourceState { source, sender, unwind_action: Some(action) });
            DispatchValue::Object(handle)
        }
        "source" | "sourceViewController" => DispatchValue::Object(state.source),
        "sender" => DispatchValue::Object(state.sender),
        "unwindAction" => match &state.unwind_action {
            Some(v) => DispatchValue::Text(v.clone()),
            None => DispatchValue::Object(0),
        },
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UIStoryboardUnwindSegueSource: source={} sender={} action={}>",
            state.source, state.sender,
            state.unwind_action.as_deref().unwrap_or("(null)")
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn swipe_actions_configuration_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 324.
    // Actions and full-swipe flag
    // held real, default true;
    // wrong types and nil actions
    // raise, old values stay. No
    // swipe is performed or faked.
    let state = rt.wave2.swipe_actions_configurations.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISwipeActionsConfiguration {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.swipe_actions_configurations.insert(handle, SwipeActionsConfigurationState::default());
            DispatchValue::Object(handle)
        }
        "initWithActions:" | "configurationWithActions:" => {
            let actions = match args.get(0) {
                Some(DispatchArg::Objects(v)) if v.iter().all(|a| *a != 0) => v.clone(),
                _ => return invalid("actions must be an array of non-nil objects"),
            };
            rt.wave2.swipe_actions_configurations.insert(handle,
                SwipeActionsConfigurationState { actions, ..Default::default() });
            DispatchValue::Object(handle)
        }
        "actions" => DispatchValue::Objects(state.actions.clone()),
        "performsFirstActionWithFullSwipe" =>
            dv_int(i64::from(state.performs_first_action_with_full_swipe)),
        "setPerformsFirstActionWithFullSwipe:" => {
            let value = match args.get(0) {
                Some(DispatchArg::Bool(v)) => *v,
                Some(DispatchArg::Int(0)) => false,
                Some(DispatchArg::Int(1)) => true,
                _ => return invalid("performsFirstActionWithFullSwipe must be a bool"),
            };
            let mut fresh = state.clone();
            fresh.performs_first_action_with_full_swipe = value;
            rt.wave2.swipe_actions_configurations.insert(handle, fresh);
            DispatchValue::Object(0)
        }
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISwipeActionsConfiguration: actions={} fullSwipe={}>",
            state.actions.len(), state.performs_first_action_with_full_swipe
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn symbol_content_transition_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 325.
    // Content transition and
    // options held real; nil
    // content and wrong types
    // raise, old values stay. No
    // symbol transition is run.
    let state = rt.wave2.symbol_content_transitions.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISymbolContentTransition {what}"
        ))))
    };
    let content = |i: usize| match args.get(i) {
        Some(DispatchArg::Object(v)) if *v != 0 => Some(*v),
        Some(DispatchArg::Guest(v)) if *v != 0 => Some(*v),
        _ => None,
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.symbol_content_transitions.insert(handle, SymbolContentTransitionState::default());
            DispatchValue::Object(handle)
        }
        "initWithContentTransition:" | "transitionWithContentTransition:" => {
            let Some(content_transition) = content(0) else {
                return invalid("content transition must be a non-nil object");
            };
            rt.wave2.symbol_content_transitions.insert(handle,
                SymbolContentTransitionState { content_transition, options: 0 });
            DispatchValue::Object(handle)
        }
        "initWithContentTransition:options:" | "transitionWithContentTransition:options:" => {
            let Some(content_transition) = content(0) else {
                return invalid("content transition must be a non-nil object");
            };
            let options = match args.get(1) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                Some(DispatchArg::None) => 0,
                _ => return invalid("options must be an object or nil"),
            };
            rt.wave2.symbol_content_transitions.insert(handle,
                SymbolContentTransitionState { content_transition, options });
            DispatchValue::Object(handle)
        }
        "contentTransition" => DispatchValue::Object(state.content_transition),
        "options" => DispatchValue::Object(state.options),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISymbolContentTransition: content={} options={}>",
            state.content_transition, state.options
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn symbol_effect_completion_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 326.
    // Effect, sender and finished
    // flag held real; nil effect
    // and wrong types raise, old
    // values stay. No symbol
    // effect is performed/faked.
    let state = rt.wave2.symbol_effect_completion_contexts.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UISymbolEffectCompletionContext {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.symbol_effect_completion_contexts.insert(handle, SymbolEffectCompletionContextState::default());
            DispatchValue::Object(handle)
        }
        "initWithEffect:sender:isFinished:" | "contextWithEffect:sender:isFinished:" => {
            let effect = match args.get(0) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("effect must be a non-nil object"),
            };
            let sender = match args.get(1) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                Some(DispatchArg::None) => 0,
                _ => return invalid("sender must be an object or nil"),
            };
            let is_finished = match args.get(2) {
                Some(DispatchArg::Bool(v)) => *v,
                Some(DispatchArg::Int(0)) => false,
                Some(DispatchArg::Int(1)) => true,
                _ => return invalid("isFinished must be a bool"),
            };
            rt.wave2.symbol_effect_completion_contexts.insert(handle,
                SymbolEffectCompletionContextState { effect, sender, is_finished });
            DispatchValue::Object(handle)
        }
        "effect" => DispatchValue::Object(state.effect),
        "sender" => DispatchValue::Object(state.sender),
        "isFinished" => dv_int(i64::from(state.is_finished)),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UISymbolEffectCompletionContext: effect={} sender={} finished={}>",
            state.effect, state.sender, state.is_finished
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn tab_accessory_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 327.
    // Content view held real; nil
    // content view and wrong types
    // raise, old value stays.
    // unspecified is the
    // Environment.unspecified value
    // 0. No accessory is presented.
    let state = rt.wave2.tab_accessories.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UITabAccessory {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.tab_accessories.insert(handle, TabAccessoryState::default());
            DispatchValue::Object(handle)
        }
        "initWithContentView:" | "accessoryWithContentView:" => {
            let content_view = match args.get(0) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("contentView must be a non-nil object"),
            };
            rt.wave2.tab_accessories.insert(handle, TabAccessoryState { content_view });
            DispatchValue::Object(handle)
        }
        "contentView" => DispatchValue::Object(state.content_view),
        "unspecified" => dv_int(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UITabAccessory: contentView={}>", state.content_view
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn tab_group_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 328.
    // Title, image, identifier,
    // children and provider held
    // real; nil/empty title or
    // identifier, nil children and
    // wrong types raise, old
    // values stay. No tab group
    // or sidebar is presented.
    let state = rt.wave2.tab_groups.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UITabGroup {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.tab_groups.insert(handle, TabGroupState::default());
            DispatchValue::Object(handle)
        }
        "initWithTitle:image:identifier:children:viewControllerProvider:" => {
            let title = match args.get(0) {
                Some(DispatchArg::Text(v)) if !v.is_empty() => v.clone(),
                _ => return invalid("title must be a non-empty string"),
            };
            let image = match args.get(1) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                Some(DispatchArg::None) => 0,
                _ => return invalid("image must be an object or nil"),
            };
            let identifier = match args.get(2) {
                Some(DispatchArg::Text(v)) if !v.is_empty() => v.clone(),
                _ => return invalid("identifier must be a non-empty string"),
            };
            let children = match args.get(3) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("children must be a non-nil object"),
            };
            let view_controller_provider = match args.get(4) {
                Some(DispatchArg::Object(v)) => *v,
                Some(DispatchArg::Guest(v)) => *v,
                Some(DispatchArg::None) => 0,
                _ => return invalid("viewControllerProvider must be an object or nil"),
            };
            rt.wave2.tab_groups.insert(handle, TabGroupState {
                title, image, identifier, children, view_controller_provider,
            });
            DispatchValue::Object(handle)
        }
        "title" => DispatchValue::Text(state.title.clone()),
        "image" => DispatchValue::Object(state.image),
        "identifier" => DispatchValue::Text(state.identifier.clone()),
        "children" => DispatchValue::Object(state.children),
        "selectedChild" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UITabGroup: title={} identifier={} children={}>",
            state.title, state.identifier, state.children
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn tab_sidebar_item_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // Gate widening 329.
    // Request held real; nil
    // request and wrong types
    // raise, old value stays.
    // tab/action/accessories nil
    // with no sidebar presented.
    let state = rt.wave2.tab_sidebar_items.get(&handle).cloned().unwrap_or_default();
    let invalid = |what: &str| {
        Some(Err(UIKitError::InvalidState(format!(
            "NSInvalidArgumentException: UITabSidebarItem {what}"
        ))))
    };
    let result = match selector {
        "init" | "initWithCoder:" => {
            rt.wave2.tab_sidebar_items.insert(handle, TabSidebarItemState::default());
            DispatchValue::Object(handle)
        }
        "initWithRequest:" => {
            let request = match args.get(0) {
                Some(DispatchArg::Object(v)) if *v != 0 => *v,
                Some(DispatchArg::Guest(v)) if *v != 0 => *v,
                _ => return invalid("request must be a non-nil object"),
            };
            rt.wave2.tab_sidebar_items.insert(handle, TabSidebarItemState { request });
            DispatchValue::Object(handle)
        }
        "request" => DispatchValue::Object(state.request),
        "tab" => DispatchValue::Object(0),
        "action" => DispatchValue::Object(0),
        "accessories" => DispatchValue::Object(0),
        "isEqual:" => dv_int(i64::from(object_arg(args, 0) == handle)),
        "hash" => DispatchValue::Int(handle),
        "description" => DispatchValue::Text(format!(
            "<UITabSidebarItem: request={}>", state.request
        )),
        _ => return None,
    };
    Some(Ok(result))
}

fn shortcut_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithType:localizedTitle:localizedSubtitle:icon:userInfo:" => {
            if let Some(item) = rt.wave2.shortcut_items.get_mut(&handle) {
                item.item_type = text_arg(args, 0);
                item.title = text_arg(args, 1);
                item.subtitle = text_arg(args, 2);
                item.icon = object_arg(args, 3);
            }
            DispatchValue::Object(handle)
        }
        "type" => DispatchValue::Text(
            rt.wave2.shortcut_items.get(&handle).map(|i| i.item_type.clone()).unwrap_or_default(),
        ),
        "localizedTitle" => DispatchValue::Text(
            rt.wave2.shortcut_items.get(&handle).map(|i| i.title.clone()).unwrap_or_default(),
        ),
        "localizedSubtitle" => {
            let subtitle = rt
                .wave2
                .shortcut_items
                .get(&handle)
                .map(|i| i.subtitle.clone())
                .unwrap_or_default();
            if subtitle.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(subtitle)
            }
        }
        "icon" => DispatchValue::Object(
            rt.wave2.shortcut_items.get(&handle).map(|i| i.icon).unwrap_or(0),
        ),
        "userInfo" => DispatchValue::Object(0),
        _ => return None,
    };
    Some(Ok(result))
}

fn responder_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "nextResponder" => DispatchValue::Object(0),
        "canBecomeFirstResponder" => dv_int(0),
        "becomeFirstResponder" => dv_int(i64::from(rt.become_first_responder_object(handle))),
        "canResignFirstResponder" => dv_int(1),
        "resignFirstResponder" => dv_int(i64::from(rt.resign_first_responder_object(handle))),
        "isFirstResponder" => dv_int(i64::from(rt.is_first_responder_object(handle))),
        "inputView" => ref_value(
            rt.wave2
                .responder_objects
                .get(&handle)
                .map(|r| r.input_view)
                .unwrap_or_default(),
        ),
        "inputAccessoryView" => ref_value(
            rt.wave2
                .responder_objects
                .get(&handle)
                .map(|r| r.input_accessory_view)
                .unwrap_or_default(),
        ),
        "undoManager" => DispatchValue::Object(0),
        "textInputContextIdentifier" => DispatchValue::Object(0),
        "textInputMode" => DispatchValue::Object(0),
        "inputAssistantItem" => DispatchValue::Object(0),
        "targetForAction:withSender:" => {
            let action = text_arg(args, 0);
            DispatchValue::Object(rt.target_for_action(handle, &action))
        }
        "canPerformAction:withSender:" => {
            let action = text_arg(args, 0);
            dv_int(i64::from(rt.can_perform_action(handle, &action)))
        }
        "touchesBegan:withEvent:" | "touchesMoved:withEvent:" | "touchesEnded:withEvent:"
        | "touchesCancelled:withEvent:" | "motionBegan:withEvent:" | "motionEnded:withEvent:"
        | "motionCancelled:withEvent:" | "pressesBegan:withEvent:" | "pressesChanged:withEvent:"
        | "pressesEnded:withEvent:" | "pressesCancelled:withEvent:"
        | "remoteControlReceivedWithEvent:" | "buildMenuWithBuilder:" | "validateCommand:"
        | "reloadInputViews" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn event_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, _args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "type" => dv_int(rt.wave2.events.get(&handle).map(|e| e.event_type).unwrap_or(0)),
        "subtype" => dv_int(rt.wave2.events.get(&handle).map(|e| e.subtype).unwrap_or(0)),
        "timestamp" => DispatchValue::Double(
            rt.wave2.events.get(&handle).map(|e| e.timestamp).unwrap_or(0.0),
        ),
        "allTouches" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.touch_handles.clone()).unwrap_or_default(),
        ),
        "touchesForView:" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.touch_handles.clone()).unwrap_or_default(),
        ),
        "touchesForWindow:" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.touch_handles.clone()).unwrap_or_default(),
        ),
        "touchesForGestureRecognizer:" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.touch_handles.clone()).unwrap_or_default(),
        ),
        "allPresses" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.press_handles.clone()).unwrap_or_default(),
        ),
        "pressesForGestureRecognizer:" => DispatchValue::Objects(
            rt.wave2.events.get(&handle).map(|e| e.press_handles.clone()).unwrap_or_default(),
        ),
        "buttonMask" => dv_int(
            rt.wave2.events.get(&handle).map(|e| e.button_mask as i64).unwrap_or(0),
        ),
        "modifierFlags" => dv_int(
            rt.wave2.events.get(&handle).map(|e| e.modifier_flags as i64).unwrap_or(0),
        ),
        _ => return None,
    };
    Some(Ok(result))
}

fn touch_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let touch = rt.wave2.touches.get(&handle).cloned()?;
    let result = match selector {
        "phase" => dv_int(touch.phase),
        "tapCount" => dv_int(touch.tap_count as i64),
        "timestamp" => DispatchValue::Double(touch.timestamp),
        "view" => DispatchValue::Object(touch.view.map(|v| v.0 as u64).unwrap_or(0)),
        "window" => DispatchValue::Object(touch.window.map(|v| v.0 as u64).unwrap_or(0)),
        "gestureRecognizers" => DispatchValue::Objects(touch.gesture_handles.clone()),
        "type" => dv_int(touch.touch_type),
        "key" => DispatchValue::Object(0),
        "majorRadius" => DispatchValue::Double(touch.major_radius as f64),
        "locationInView:" => {
            let view = object_arg(args, 0);
            let point = CGPoint::new(touch.location.0, touch.location.1);
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), point))
            } else {
                DispatchValue::Point(point)
            }
        }
        "previousLocationInView:" => {
            let view = object_arg(args, 0);
            let point = CGPoint::new(touch.previous_location.0, touch.previous_location.1);
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), point))
            } else {
                DispatchValue::Point(point)
            }
        }
        "preciseLocationInView:" => {
            let view = object_arg(args, 0);
            let point = CGPoint::new(touch.location.0, touch.location.1);
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), point))
            } else {
                DispatchValue::Point(point)
            }
        }
        "precisePreviousLocationInView:" => {
            let view = object_arg(args, 0);
            let point = CGPoint::new(touch.previous_location.0, touch.previous_location.1);
            if view != 0 && rt.views.contains_key(&ViewId(view as u32)) {
                DispatchValue::Point(rt.point_from_window(ViewId(view as u32), point))
            } else {
                DispatchValue::Point(point)
            }
        }
        "azimuthAngleInView:" => DispatchValue::Double(0.0),
        "azimuthUnitVectorInView:" => DispatchValue::Point(CGPoint::new(0.0, 0.0)),
        "altitudeAngle" => DispatchValue::Double(0.0),
        "estimatedProperties" => dv_int(0),
        "estimatedPropertiesExpectingUpdates" => dv_int(0),
        "force" => DispatchValue::Double(1.0),
        "maximumPossibleForce" => DispatchValue::Double(6.67),
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Printing and document interaction
// ---------------------------------------------------------------

fn print_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let print_id = PrintInteractionId(handle as u32);
    let result = match selector {
        "printInfo" => {
            let existing = rt
                .wave2
                .print_infos
                .iter()
                .find(|(_, info)| info.owner == handle)
                .map(|(h, _)| *h)
                .unwrap_or(0);
            if existing != 0 {
                DispatchValue::Object(existing)
            } else {
                let info = rt.alloc_aux("UIPrintInfo");
                rt.wave2.print_infos.insert(
                    info,
                    PrintInfoState {
                        owner: handle,
                        ..Default::default()
                    },
                );
                DispatchValue::Object(info)
            }
        }
        "setPrintInfo:" => DispatchValue::Void,
        "printingItem" => DispatchValue::Object(0),
        "setPrintingItem:" => DispatchValue::Void,
        "printingItems" => DispatchValue::Objects(Vec::new()),
        "setPrintingItems:" => DispatchValue::Void,
        "printFormatter" => DispatchValue::Object(0),
        "setPrintFormatter:" => DispatchValue::Void,
        "printPageRenderer" => DispatchValue::Object(0),
        "setPrintPageRenderer:" => DispatchValue::Void,
        "showsPageRange" => dv_int(i64::from(
            rt.print_interactions.get(&print_id).map(|p| p.shows_page_range).unwrap_or(false),
        )),
        "setShowsPageRange:" => {
            if let Some(p) = rt.print_interactions.get_mut(&print_id) {
                p.shows_page_range = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "showsNumberOfCopies" => dv_int(1),
        "setShowsNumberOfCopies:" => DispatchValue::Void,
        "showsPaperSelectionForLoadedPapers" => dv_int(1),
        "setShowsPaperSelectionForLoadedPapers:" => DispatchValue::Void,
        "delegate" => DispatchValue::Object(0),
        "setDelegate:" => DispatchValue::Void,
        "presentAnimated:completionHandler:" => {
            let completion = object_arg(args, 1);
            if completion != 0 {
                rt.wave2.pending_events.push(Wave2Event::Animate {
                    block: 0,
                    completion,
                    duration: 0.0,
                });
            }
            dv_int(1)
        }
        "presentFromRect:inView:animated:completionHandler:" => {
            let completion = object_arg(args, 3);
            if completion != 0 {
                rt.wave2.pending_events.push(Wave2Event::Animate {
                    block: 0,
                    completion,
                    duration: 0.0,
                });
            }
            dv_int(1)
        }
        "presentFromBarButtonItem:animated:completionHandler:" => {
            let completion = object_arg(args, 2);
            if completion != 0 {
                rt.wave2.pending_events.push(Wave2Event::Animate {
                    block: 0,
                    completion,
                    duration: 0.0,
                });
            }
            dv_int(1)
        }
        "dismissAnimated:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn print_info_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "printerID" => {
            let id = rt
                .wave2
                .print_infos
                .get(&handle)
                .map(|p| p.printer_id.clone())
                .unwrap_or_default();
            if id.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(id)
            }
        }
        "setPrinterID:" => {
            if let Some(info) = rt.wave2.print_infos.get_mut(&handle) {
                info.printer_id = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "jobName" => {
            let name = rt.wave2.print_infos.get(&handle).map(|i| i.job_name.clone()).unwrap_or_default();
            if name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(name)
            }
        }
        "setJobName:" => {
            if let Some(info) = rt.wave2.print_infos.get_mut(&handle) {
                info.job_name = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "outputType" => dv_int(
            rt.wave2.print_infos.get(&handle).map(|i| i.output_type).unwrap_or(0),
        ),
        "setOutputType:" => {
            if let Some(info) = rt.wave2.print_infos.get_mut(&handle) {
                info.output_type = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "orientation" => dv_int(
            rt.wave2.print_infos.get(&handle).map(|i| i.orientation).unwrap_or(0),
        ),
        "setOrientation:" => {
            if let Some(info) = rt.wave2.print_infos.get_mut(&handle) {
                info.orientation = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "duplex" => dv_int(rt.wave2.print_infos.get(&handle).map(|i| i.duplex).unwrap_or(0)),
        "setDuplex:" => {
            if let Some(info) = rt.wave2.print_infos.get_mut(&handle) {
                info.duplex = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn formatter_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithText:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.kind = 0;
                formatter.text = text_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithMarkupText:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.kind = 1;
                formatter.text = text_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "initWithView:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.kind = 2;
                formatter.view = object_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "text" => DispatchValue::Text(
            rt.wave2.print_formatters.get(&handle).map(|f| f.text.clone()).unwrap_or_default(),
        ),
        "setText:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.text = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "markupText" => DispatchValue::Text(
            rt.wave2.print_formatters.get(&handle).map(|f| f.text.clone()).unwrap_or_default(),
        ),
        "setMarkupText:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.text = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "view" => DispatchValue::Object(
            rt.wave2.print_formatters.get(&handle).map(|f| f.view).unwrap_or(0),
        ),
        "font" => DispatchValue::Object(
            rt.wave2.print_formatters.get(&handle).map(|f| f.font_handle).unwrap_or(0),
        ),
        "setFont:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.font_handle = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        "color" => {
            let color = rt.wave2.print_formatters.get(&handle).and_then(|f| f.color);
            match color {
                Some(c) => DispatchValue::Object(rt.register_color(c)),
                None => DispatchValue::Object(rt.register_color(CGColor::black())),
            }
        }
        "setColor:" => {
            let color = rt.color(object_arg(args, 0));
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.color = color;
            }
            DispatchValue::Void
        }
        "textAlignment" => dv_int(
            rt.wave2.print_formatters.get(&handle).map(|f| f.alignment).unwrap_or(0),
        ),
        "setTextAlignment:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.alignment = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "contentInsets" => {
            let (t, l, b, r) = rt
                .wave2
                .print_formatters
                .get(&handle)
                .map(|f| f.content_insets)
                .unwrap_or((0.0, 0.0, 0.0, 0.0));
            DispatchValue::Insets(t, l, b, r)
        }
        "setContentInsets:" => {
            let insets = match args.first() {
                Some(DispatchArg::Insets(t, l, b, r)) => (*t, *l, *b, *r),
                _ => (0.0, 0.0, 0.0, 0.0),
            };
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.content_insets = insets;
            }
            DispatchValue::Void
        }
        "maximumContentWidth" => DispatchValue::Double(
            rt.wave2.print_formatters.get(&handle).map(|f| f.maximum_content_width).unwrap_or(0.0) as f64,
        ),
        "setMaximumContentWidth:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.maximum_content_width = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "maximumContentHeight" => DispatchValue::Double(
            rt.wave2.print_formatters.get(&handle).map(|f| f.maximum_content_height).unwrap_or(0.0) as f64,
        ),
        "setMaximumContentHeight:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.maximum_content_height = float_arg(args, 0) as f32;
            }
            DispatchValue::Void
        }
        "startPage" => dv_int(
            rt.wave2.print_formatters.get(&handle).map(|f| f.start_page).unwrap_or(0),
        ),
        "setStartPage:" => {
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.start_page = int_arg(args, 0);
            }
            DispatchValue::Void
        }
        "perPageContentInsets" => {
            let (t, l, b, r) = rt
                .wave2
                .print_formatters
                .get(&handle)
                .map(|f| f.per_page_content_insets)
                .unwrap_or((0.0, 0.0, 0.0, 0.0));
            DispatchValue::Insets(t, l, b, r)
        }
        "setPerPageContentInsets:" => {
            let insets = match args.first() {
                Some(DispatchArg::Insets(t, l, b, r)) => (*t, *l, *b, *r),
                _ => (0.0, 0.0, 0.0, 0.0),
            };
            if let Some(formatter) = rt.wave2.print_formatters.get_mut(&handle) {
                formatter.per_page_content_insets = insets;
            }
            DispatchValue::Void
        }
        "pageCount" => {
            let formatter = rt.wave2.print_formatters.get(&handle).cloned().unwrap_or_default();
            let pages = if formatter.text.is_empty() {
                0
            } else {
                let font = CGFont::styled(".SFUI-Regular", 12.0, 0.0, false, false, false);
                let lines = text::wrap_text(&formatter.text, &font, 468.0);
                (lines.len() as i64 + 44) / 45
            };
            dv_int(pages.max(0))
        }
        "rectForPageAtIndex:" => DispatchValue::Rect(CGRect::new(72.0, 72.0, 468.0, 648.0)),
        "drawInRect:forPageAtIndex:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn doc_interaction_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let doc_id = DocumentInteractionId(handle as u32);
    let result = match selector {
        "initWithURL:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.url = text_arg(args, 0);
                doc.name = doc
                    .url
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_string();
            }
            DispatchValue::Object(handle)
        }
        "URL" => DispatchValue::Text(
            rt.document_interactions.get(&doc_id).map(|d| d.url.clone()).unwrap_or_default(),
        ),
        "setURL:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.url = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "UTI" => {
            let uti = rt
                .wave2
                .doc_interactions
                .get(&handle)
                .map(|d| d.uti.clone())
                .unwrap_or_default();
            if uti.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(uti)
            }
        }
        "setUTI:" => {
            if let Some(doc) = rt.wave2.doc_interactions.get_mut(&handle) {
                doc.uti = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "name" => {
            let name = rt.document_interactions.get(&doc_id).map(|d| d.name.clone()).unwrap_or_default();
            if name.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(name)
            }
        }
        "setName:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.name = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "delegate" => ref_value(
            rt.wave2.doc_interactions.get(&handle).map(|d| d.delegate).unwrap_or_default(),
        ),
        "setDelegate:" => {
            if let Some(doc) = rt.wave2.doc_interactions.get_mut(&handle) {
                doc.delegate = ref_arg(args, 0);
            }
            DispatchValue::Void
        }
        "annotation" => DispatchValue::Object(0),
        "setAnnotation:" => DispatchValue::Void,
        "presentPreviewAnimated:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.preview_shown = true;
            }
            dv_int(1)
        }
        "presentOpenInMenu" => {
            if let Some(state) = rt.document_interactions.get_mut(&DocumentInteractionId(handle as u32)) {
                state.open_in_shown = true;
            }
            dv_int(1)
        }
        "presentOpenInMenuFromRect:inView:animated:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.open_in_shown = true;
            }
            dv_int(1)
        }
        "presentOpenInMenuFromBarButtonItem:animated:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.open_in_shown = true;
            }
            dv_int(1)
        }
        "presentOptionsMenuFromRect:inView:animated:" => dv_int(1),
        "presentOptionsMenuFromBarButtonItem:animated:" => dv_int(1),
        "dismissPreviewAnimated:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.preview_shown = false;
            }
            DispatchValue::Void
        }
        "dismissMenuAnimated:" => {
            if let Some(doc) = rt.document_interactions.get_mut(&doc_id) {
                doc.open_in_shown = false;
            }
            DispatchValue::Void
        }
        "icons" => DispatchValue::Objects(Vec::new()),
        "gestureRecognizers" => DispatchValue::Objects(Vec::new()),
        _ => return None,
    };
    Some(Ok(result))
}

fn misc_controller_dispatch(rt: &mut UIKitRuntime, cid: ControllerId, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithTerm:" => {
            if let Some(state) = rt.reference_libraries.get_mut(&ReferenceLibraryId(cid.0)) {
                state.term = text_arg(args, 0);
            }
            DispatchValue::Object(cid.0 as u64)
        }
        "term" => {
            let term = rt
                .reference_libraries
                .get(&ReferenceLibraryId(cid.0))
                .map(|s| s.term.clone())
                .unwrap_or_default();
            if term.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(term)
            }
        }
        "initWithPreparationHandler:" => DispatchValue::Object(cid.0 as u64),
        "available" => dv_int(i64::from(
            rt.cloud_sharing.get(&CloudSharingId(cid.0)).map(|s| s.available).unwrap_or(true),
        )),
        "shareTitle" => {
            let title = rt
                .cloud_sharing
                .get(&CloudSharingId(cid.0))
                .map(|s| s.share_title.clone())
                .unwrap_or_default();
            if title.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(title)
            }
        }
        "setShareTitle:" => {
            if let Some(state) = rt.cloud_sharing.get_mut(&CloudSharingId(cid.0)) {
                state.share_title = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "delegate" => ref_value(rt.controller_ext(cid).misc_delegate),
        "setDelegate:" => {
            rt.controller_ext_mut(cid).misc_delegate = ref_arg(args, 0);
            DispatchValue::Void
        }
        "initForOpeningContentTypes:" => {
            if let Some(browser) = rt.document_browsers.get_mut(&DocumentBrowserId(cid.0)) {
                browser.allowed_types = texts_arg(args, 0);
            }
            DispatchValue::Object(cid.0 as u64)
        }
        "allowsDocumentCreation" => dv_int(i64::from(
            rt.document_browsers
                .get(&DocumentBrowserId(cid.0))
                .map(|b| b.allows_create)
                .unwrap_or(false),
        )),
        "setAllowsDocumentCreation:" => {
            if let Some(browser) = rt.document_browsers.get_mut(&DocumentBrowserId(cid.0)) {
                browser.allows_create = bool_arg(args, 0);
            }
            DispatchValue::Void
        }
        "allowsPickingMultipleItems" => dv_int(0),
        "setAllowsPickingMultipleItems:" => DispatchValue::Void,
        "browserUserInterfaceStyle" => dv_int(0),
        "setBrowserUserInterfaceStyle:" => DispatchValue::Void,
        "shouldShowFileExtensions" => dv_int(0),
        "setShouldShowFileExtensions:" => DispatchValue::Void,
        "directoryURL" => DispatchValue::Object(0),
        "setDirectoryURL:" => DispatchValue::Void,
        "additionalLeadingNavigationBarButtonItems" => DispatchValue::Objects(Vec::new()),
        "setAdditionalLeadingNavigationBarButtonItems:" => DispatchValue::Void,
        "additionalTrailingNavigationBarButtonItems" => DispatchValue::Objects(Vec::new()),
        "setAdditionalTrailingNavigationBarButtonItems:" => DispatchValue::Void,
        "customActions" => DispatchValue::Objects(Vec::new()),
        "setCustomActions:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}


// ---------------------------------------------------------------
// Renderers (image / PDF)
// ---------------------------------------------------------------

/// Begin an image renderer context; returns the context
/// handle the actions block receives.
pub fn image_renderer_begin(rt: &mut UIKitRuntime, renderer: u64) -> u64 {
    let state = rt.wave2.renderers.get(&renderer).cloned().unwrap_or_default();
    let size = if state.size.0 > 0.0 {
        CGSize::new(state.size.0, state.size.1)
    } else {
        CGSize::new(100.0, 100.0)
    };
    graphics_begin_image(rt, size, state.opaque, state.scale);
    rt.alloc_aux("UIGraphicsImageRendererContext")
}

/// Finish an image renderer context into an image handle.
pub fn image_renderer_finish(rt: &mut UIKitRuntime) -> u64 {
    graphics_end_image(rt)
}

/// Begin a PDF renderer context.
pub fn pdf_renderer_begin(rt: &mut UIKitRuntime, renderer: u64) -> u64 {
    let state = rt.wave2.renderers.get(&renderer).cloned().unwrap_or_default();
    let size = if state.size.0 > 0.0 {
        state.size
    } else {
        (612.0, 792.0)
    };
    rt.wave2.pdf_stack.push(PdfState {
        pages: Vec::new(),
        current: None,
        page_size: size,
        to_file: String::new(),
        data_target: 0,
        destinations: Vec::new(),
    });
    pdf_begin_page(rt, size);
    rt.alloc_aux("UIGraphicsPDFRendererContext")
}

fn pdf_begin_page(rt: &mut UIKitRuntime, size: (f32, f32)) {
    if let Some(pdf) = rt.wave2.pdf_stack.last_mut() {
        if let Some(current) = pdf.current.take() {
            pdf.pages.push(current);
        }
        pdf.page_size = size;
        if let Ok(mut context) = CGContext::new(size.0 as usize, size.1 as usize) {
            context.set_fill_color(CGColor::white());
            context.fill_rect(CGRect::new(0.0, 0.0, size.0, size.1));
            pdf.current = Some(context);
        }
    }
}

/// Finish a PDF renderer context into PDF bytes (each page
/// embedded as a JPEG image).
pub fn pdf_renderer_finish(rt: &mut UIKitRuntime) -> Vec<u8> {
    let Some(mut pdf) = rt.wave2.pdf_stack.pop() else {
        return Vec::new();
    };
    if let Some(current) = pdf.current.take() {
        pdf.pages.push(current);
    }
    write_pdf(&pdf.pages, pdf.page_size)
}

fn write_pdf(pages: &[CGContext], page_size: (f32, f32)) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut offsets: Vec<usize> = Vec::new();
    let push_obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", offsets.len()).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    out.extend_from_slice(b"%PDF-1.4\n");
    // Object 1: catalog; 2: pages; then per page: page, content, image.
    let page_count = pages.len();
    let kids: Vec<String> = (0..page_count).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
    push_obj(&mut out, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(
        &mut out,
        &mut offsets,
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), page_count).as_bytes(),
    );
    for (index, page) in pages.iter().enumerate() {
        let page_obj = 3 + index * 3;
        let content_obj = page_obj + 1;
        let image_obj = page_obj + 2;
        push_obj(
            &mut out,
            &mut offsets,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R /Resources << /XObject << /Im{} {} 0 R >> >> >>",
                page_size.0 as i64, page_size.1 as i64, content_obj, index, image_obj
            )
            .as_bytes(),
        );
        let content = format!(
            "q {} 0 0 {} 0 0 cm /Im{} Do Q",
            page_size.0 as i64, page_size.1 as i64, index
        );
        push_obj(
            &mut out,
            &mut offsets,
            format!("<< /Length {} >>\nstream\n{}\nendstream", content.len(), content).as_bytes(),
        );
        let jpeg = CGImage::from_context(page).to_jpeg_bytes(0.9);
        let mut image_obj_body = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            page.width,
            page.height,
            jpeg.len()
        )
        .into_bytes();
        image_obj_body.extend_from_slice(&jpeg);
        image_obj_body.extend_from_slice(b"\nendstream");
        push_obj(&mut out, &mut offsets, &image_obj_body);
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n", offsets.len() + 1).as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for offset in &offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            offsets.len() + 1,
            xref
        )
        .as_bytes(),
    );
    out
}

fn renderer_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithSize:" => {
            let size = match args.first() {
                Some(DispatchArg::Size(s)) => *s,
                _ => CGSize::new(0.0, 0.0),
            };
            if let Some(renderer) = rt.wave2.renderers.get_mut(&handle) {
                renderer.size = (size.width, size.height);
                renderer.scale = 3.0;
            }
            DispatchValue::Object(handle)
        }
        "initWithBounds:" => {
            let bounds = rect_arg(args, 0);
            if let Some(renderer) = rt.wave2.renderers.get_mut(&handle) {
                renderer.size = (bounds.size.width, bounds.size.height);
                renderer.scale = 3.0;
            }
            DispatchValue::Object(handle)
        }
        "initWithSize:format:" | "initWithBounds:format:" => {
            let size = match args.first() {
                Some(DispatchArg::Size(s)) => (s.width, s.height),
                Some(DispatchArg::Rect(r)) => (r.size.width, r.size.height),
                _ => (0.0, 0.0),
            };
            if let Some(renderer) = rt.wave2.renderers.get_mut(&handle) {
                renderer.size = size;
                renderer.scale = 3.0;
            }
            DispatchValue::Object(handle)
        }
        "format" => {
            let format = rt.alloc_aux("UIGraphicsImageRendererFormat");
            DispatchValue::Object(format)
        }
        "imageWithActions:" => {
            // The bridge runs the actions block between begin
            // and finish; host-only calls produce the blank
            // image the context holds.
            let context = image_renderer_begin(rt, handle);
            let block = object_arg(args, 0);
            if block != 0 {
                rt.wave2.pending_events.push(Wave2Event::BlockWithArg {
                    block,
                    arg: context,
                });
            }
            DispatchValue::Object(image_renderer_finish(rt))
        }
        "pdfDataWithActions:" => {
            let context = pdf_renderer_begin(rt, handle);
            let block = object_arg(args, 0);
            if block != 0 {
                rt.wave2.pending_events.push(Wave2Event::BlockWithArg {
                    block,
                    arg: context,
                });
            }
            DispatchValue::Data(pdf_renderer_finish(rt))
        }
        "runDrawingActions:" => {
            let context = image_renderer_begin(rt, handle);
            let block = object_arg(args, 0);
            if block != 0 {
                rt.wave2.pending_events.push(Wave2Event::BlockWithArg {
                    block,
                    arg: context,
                });
            }
            let _ = image_renderer_finish(rt);
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn renderer_context_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "cgContext" => DispatchValue::Object(handle),
        "currentImage" => {
            let snapshot = rt
                .wave2
                .graphics_stack
                .last()
                .map(CGImage::from_context);
            let image = match snapshot {
                Some(image) => rt.register_image(ImageState {
                    image,
                    scale: 3.0,
                    orientation: 0,
                    rendering_mode: 0,
                    cap_insets: (0.0, 0.0, 0.0, 0.0),
                    resizing_mode: 0,
                    alignment_insets: (0.0, 0.0, 0.0, 0.0),
                    symbol: None,
                    tint: None,
                    name: String::new(),
                }),
                None => 0,
            };
            DispatchValue::Object(image)
        }
        "format" => DispatchValue::Object(rt.alloc_aux("UIGraphicsImageRendererFormat")),
        "beginPage" => {
            let size = rt
                .wave2
                .pdf_stack
                .last()
                .map(|p| p.page_size)
                .unwrap_or((612.0, 792.0));
            pdf_begin_page(rt, size);
            DispatchValue::Void
        }
        "beginPageWithBounds:pageInfo:" => {
            let bounds = rect_arg(args, 0);
            pdf_begin_page(rt, (bounds.size.width, bounds.size.height));
            DispatchValue::Void
        }
        "setURL:forRect:" => DispatchValue::Void,
        "addDestinationNamed:atPoint:" => {
            let name = text_arg(args, 0);
            let point = point_arg(args, 1);
            if let Some(pdf) = rt.wave2.pdf_stack.last_mut() {
                pdf.destinations.push((name, point.x, point.y));
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

fn renderer_format_dispatch(_rt: &mut UIKitRuntime, _handle: u64, selector: &str, _args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "scale" => DispatchValue::Double(3.0),
        "setScale:" => DispatchValue::Void,
        "opaque" => dv_int(0),
        "setOpaque:" => DispatchValue::Void,
        "preferredRange" => dv_int(0),
        "setPreferredRange:" => DispatchValue::Void,
        "bounds" => DispatchValue::Rect(main_screen_bounds()),
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Accessibility elements and actions
// ---------------------------------------------------------------

fn accessibility_element_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithAccessibilityContainer:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.container = object_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        "accessibilityContainer" => DispatchValue::Object(
            rt.wave2.accessibility_elements.get(&handle).map(|e| e.container).unwrap_or(0),
        ),
        "setAccessibilityContainer:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.container = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityFrame" => DispatchValue::Rect(
            rt.wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.frame)
                .unwrap_or(CGRect::new(0.0, 0.0, 0.0, 0.0)),
        ),
        "setAccessibilityFrame:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.frame = rect_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityLabel" => {
            let label = rt
                .wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.label.clone())
                .unwrap_or_default();
            if label.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(label)
            }
        }
        "setAccessibilityLabel:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.label = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityValue" => {
            let value = rt
                .wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.value.clone())
                .unwrap_or_default();
            if value.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(value)
            }
        }
        "setAccessibilityValue:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.value = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityTraits" => dv_int(
            rt.wave2.accessibility_elements.get(&handle).map(|e| e.traits as i64).unwrap_or(0),
        ),
        "setAccessibilityTraits:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.traits = int_arg(args, 0) as u64;
            }
            DispatchValue::Void
        }
        "accessibilityHint" => {
            let hint = rt
                .wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.hint.clone())
                .unwrap_or_default();
            if hint.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(hint)
            }
        }
        "setAccessibilityHint:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.hint = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityIdentifier" => {
            let identifier = rt
                .wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.identifier.clone())
                .unwrap_or_default();
            if identifier.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(identifier)
            }
        }
        "setAccessibilityIdentifier:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.identifier = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityLanguage" => {
            let language = rt
                .wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.language.clone())
                .unwrap_or_default();
            if language.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(language)
            }
        }
        "setAccessibilityLanguage:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.language = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityCustomActions" => DispatchValue::Objects(
            rt.wave2
                .accessibility_elements
                .get(&handle)
                .map(|e| e.custom_actions.clone())
                .unwrap_or_default(),
        ),
        "setAccessibilityCustomActions:" => {
            if let Some(element) = rt.wave2.accessibility_elements.get_mut(&handle) {
                element.custom_actions = objects_arg(args, 0);
            }
            DispatchValue::Void
        }
        "accessibilityActivate" => dv_int(0),
        "accessibilityIncrement" | "accessibilityDecrement" => DispatchValue::Void,
        "accessibilityScroll:" => dv_int(0),
        "accessibilityPerformEscape" => dv_int(0),
        "accessibilityPerformMagicTap" => dv_int(0),
        "accessibilityElementDidBecomeFocused" | "accessibilityElementDidLoseFocus" => {
            DispatchValue::Void
        }
        "isAccessibilityElement" => dv_int(1),
        "setIsAccessibilityElement:" => DispatchValue::Void,
        "accessibilityElementsHidden" => dv_int(0),
        "setAccessibilityElementsHidden:" => DispatchValue::Void,
        "shouldGroupAccessibilityChildren" => dv_int(0),
        "setShouldGroupAccessibilityChildren:" => DispatchValue::Void,
        "accessibilityNavigationStyle" => dv_int(0),
        "setAccessibilityNavigationStyle:" => DispatchValue::Void,
        "accessibilityActivationPoint" => DispatchValue::Point(CGPoint::new(0.0, 0.0)),
        "setAccessibilityActivationPoint:" => DispatchValue::Void,
        "accessibilityPath" => DispatchValue::Object(0),
        "setAccessibilityPath:" => DispatchValue::Void,
        _ => return None,
    };
    Some(Ok(result))
}

fn accessibility_action_dispatch(rt: &mut UIKitRuntime, handle: u64, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    let result = match selector {
        "initWithName:target:selector:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.name = text_arg(args, 0);
                action.target = ref_arg(args, 1);
                action.action = text_arg(args, 2);
            }
            DispatchValue::Object(handle)
        }
        "initWithName:actionHandler:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.name = text_arg(args, 0);
                action.handler_block = object_arg(args, 1);
            }
            DispatchValue::Object(handle)
        }
        "name" => DispatchValue::Text(
            rt.wave2.accessibility_actions.get(&handle).map(|a| a.name.clone()).unwrap_or_default(),
        ),
        "setName:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.name = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "target" => ref_value(
            rt.wave2.accessibility_actions.get(&handle).map(|a| a.target).unwrap_or_default(),
        ),
        "setTarget:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.target = ref_arg(args, 0);
            }
            DispatchValue::Void
        }
        "selector" => {
            let action = rt
                .wave2
                .accessibility_actions
                .get(&handle)
                .map(|a| a.action.clone())
                .unwrap_or_default();
            if action.is_empty() {
                DispatchValue::Object(0)
            } else {
                DispatchValue::Text(action)
            }
        }
        "setSelector:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.action = text_arg(args, 0);
            }
            DispatchValue::Void
        }
        "actionHandler" => DispatchValue::Object(
            rt.wave2.accessibility_actions.get(&handle).map(|a| a.handler_block).unwrap_or(0),
        ),
        "setActionHandler:" => {
            if let Some(action) = rt.wave2.accessibility_actions.get_mut(&handle) {
                action.handler_block = object_arg(args, 0);
            }
            DispatchValue::Void
        }
        _ => return None,
    };
    Some(Ok(result))
}

// ---------------------------------------------------------------
// Setup and entry points
// ---------------------------------------------------------------

pub fn setup_view_state(rt: &mut UIKitRuntime, view: ViewId, class_name: &str) {
    // Gate widening 227: list cells
    // alloc as views, so their aux
    // state is set up here, not in
    // setup_aux_state.
    if rt.class_inherits(class_name, "UICollectionViewListCell") {
        rt.wave2
            .collection_view_list_cells
            .entry(view.0 as u64)
            .or_insert_with(CollectionViewListCellState::default);
    }
    if rt.class_inherits(class_name, "UIColorWell") {
        rt.wave2
            .color_wells
            .entry(view.0 as u64)
            .or_insert_with(ColorWellState::default);
    }
    if rt.class_inherits(class_name, "UIVisualEffectView") {
        if !rt.visual_effect_views.contains_key(&view) {
            let content = rt.alloc_view("UIView").unwrap_or(ViewId(0));
            let _ = rt.insert_subview(view, content, i64::MAX);
            rt.visual_effect_views
                .insert(view, UIVisualEffectView::new(view, None, content));
        }
    }
}

pub fn setup_aux_state(rt: &mut UIKitRuntime, handle: u64, class_name: &str) {
    if rt.class_inherits(class_name, "UIGestureRecognizer") {
        rt.wave2
            .gesture_ext
            .entry(gesture_key(handle))
            .or_insert_with(GestureExt::default);
    }
    if rt.class_inherits(class_name, "UIMenuElement") {
        rt.wave2
            .menu_elements
            .entry(handle)
            .or_insert_with(MenuElementState::default);
    }
    if rt.class_inherits(class_name, "UIContextMenuConfiguration") {
        rt.wave2.menu_elements.entry(handle).or_insert(MenuElementState {
            kind: 5,
            ..MenuElementState::default()
        });
    }
    if rt.class_inherits(class_name, "UITraitCollection") {
        rt.wave2.trait_objects.entry(handle).or_insert_with(TraitState::default);
    }
    if rt.class_inherits(class_name, "UIPasteboard") {
        rt.wave2.pasteboards.entry(handle).or_insert_with(PasteboardState::default);
    }
    if rt.class_inherits(class_name, "UIBezierPath") {
        rt.wave2.paths.entry(handle).or_insert_with(PathState::default);
    }
    if rt.class_inherits(class_name, "NSLayoutConstraint") {
        rt.wave2.constraints.entry(handle).or_insert(ConstraintState {
            first: AnchorState {
                owner: AnchorOwner::View(ViewId(0)),
                attribute: 0,
            },
            relation: 0,
            second: None,
            multiplier: 1.0,
            constant: 0.0,
            priority: 1000.0,
            active: false,
            identifier: String::new(),
        });
    }
    if rt.class_inherits(class_name, "UILayoutGuide") {
        rt.wave2.guides.entry(handle).or_insert_with(GuideState::default);
    }
    if rt.class_inherits(class_name, "NSLayoutAnchor") {
        rt.wave2.anchors.entry(handle).or_insert(AnchorState {
            owner: AnchorOwner::View(ViewId(0)),
            attribute: 0,
        });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutDimension") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::Dimension { kind: 0, value: 0.0 });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutSize") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::Size { width: 0, height: 0 });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutGroup") {
        rt.wave2.layout_objects.entry(handle).or_insert(LayoutObjectState::Group {
            direction: 0,
            size: 0,
            items: Vec::new(),
            count: 0,
            spacing: 0,
            insets: (0.0, 0.0, 0.0, 0.0),
        });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutSupplementaryItem") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::Supplementary {
                size: 0,
                kind: String::new(),
                alignment: 0,
                offsets: (0.0, 0.0),
            });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutItem") {
        rt.wave2.layout_objects.entry(handle).or_insert(LayoutObjectState::Item {
            size: 0,
            insets: (0.0, 0.0, 0.0, 0.0),
            supplementary: Vec::new(),
        });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutSection") {
        rt.wave2.layout_objects.entry(handle).or_insert(LayoutObjectState::Section {
            group: 0,
            insets: (0.0, 0.0, 0.0, 0.0),
            spacing: 0.0,
            supplementary: Vec::new(),
            decoration: Vec::new(),
            orthogonal: 0,
        });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutAnchor") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::Anchor {
                edges: 0,
                offset: (0.0, 0.0),
            });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutSpacing") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::Spacing { kind: 0, value: 0.0 });
    }
    if rt.class_inherits(class_name, "NSCollectionLayoutEdgeSpacing") {
        rt.wave2
            .layout_objects
            .entry(handle)
            .or_insert(LayoutObjectState::EdgeSpacing {
                leading: 0,
                top: 0,
                trailing: 0,
                bottom: 0,
            });
    }
    if rt.class_inherits(class_name, "UITouch") {
        rt.wave2.touches.entry(handle).or_insert_with(TouchState::default);
    }
    if rt.class_inherits(class_name, "UIPress") {
        rt.wave2.touches.entry(handle).or_insert(TouchState {
            touch_type: 3,
            ..TouchState::default()
        });
    }
    if rt.class_inherits(class_name, "UISceneSession") {
        rt.wave2.scenes.entry(handle).or_insert_with(SceneState::default);
    }
    if rt.class_inherits(class_name, "UIResponder") {
        rt.wave2
            .responder_objects
            .entry(handle)
            .or_insert_with(ResponderState::default);
    }
    if rt.class_inherits(class_name, "UIEvent") {
        rt.wave2.events.entry(handle).or_insert_with(EventState::default);
    }
    if rt.class_inherits(class_name, "UIFeedbackGenerator") {
        rt.wave2.feedback.entry(handle).or_insert(0);
    }
    if rt.class_inherits(class_name, "UIVisualEffect") {
        let kind = if rt.class_inherits(class_name, "UIVibrancyEffect") {
            1
        } else if rt.class_inherits(class_name, "UIGlassEffect") {
            2
        } else {
            0
        };
        rt.wave2.effects.entry(handle).or_insert(EffectState {
            kind,
            ..Default::default()
        });
    }
    if rt.class_inherits(class_name, "UIMotionEffect") {
        rt.wave2
            .motion_effects
            .entry(handle)
            .or_insert_with(MotionEffectState::default);
    }
    if rt.class_inherits(class_name, "UIViewPropertyAnimator") {
        rt.wave2.animators.entry(handle).or_insert_with(AnimatorState::default);
    }
    if rt.class_inherits(class_name, "UIActivity") {
        rt.wave2
            .activity_objects
            .entry(handle)
            .or_insert_with(ActivityObjectState::default);
    }
    if rt.class_inherits(class_name, "UICubicTimingParameters") {
        rt.wave2
            .cubic_timings
            .entry(handle)
            .or_insert_with(CubicTimingState::default);
    }
    if rt.class_inherits(class_name, "UISpringTimingParameters") {
        rt.wave2
            .spring_timings
            .entry(handle)
            .or_insert_with(SpringTimingState::default);
    }
    if rt.class_inherits(class_name, "UIAcceleration") {
        rt.wave2
            .accelerations
            .entry(handle)
            .or_insert_with(AccelerationState::default);
    }
    if rt.class_inherits(class_name, "UIAccelerometer") {
        rt.wave2
            .accelerometers
            .entry(handle)
            .or_insert_with(AccelerometerState::default);
    }
    if rt.class_inherits(class_name, "UIScreenMode") {
        rt.wave2
            .screen_modes
            .entry(handle)
            .or_insert_with(ScreenModeState::default);
    }
    if rt.class_inherits(class_name, "UIDictationPhrase") {
        rt.wave2
            .dictation_phrases
            .entry(handle)
            .or_insert_with(DictationPhraseState::default);
    }
    if rt.class_inherits(class_name, "UILexiconEntry") {
        rt.wave2
            .lexicon_entries
            .entry(handle)
            .or_insert_with(LexiconEntryState::default);
    }
    if rt.class_inherits(class_name, "NSStringDrawingContext") {
        rt.wave2
            .drawing_contexts
            .entry(handle)
            .or_insert_with(DrawingContextState::default);
    }
    if rt.class_inherits(class_name, "NSDataAsset") {
        rt.wave2
            .data_assets
            .entry(handle)
            .or_insert_with(DataAssetState::default);
    }
    if rt.class_inherits(class_name, "UIMenuItem") {
        rt.wave2
            .menu_items
            .entry(handle)
            .or_insert_with(MenuItemState::default);
    }
    if rt.class_inherits(class_name, "UIAccessibilityCustomRotor") {
        rt.wave2
            .custom_rotors
            .entry(handle)
            .or_insert_with(CustomRotorState::default);
    }
    if rt.class_inherits(class_name, "UIBarButtonItemGroup") {
        rt.wave2
            .bar_button_groups
            .entry(handle)
            .or_insert_with(BarButtonGroupState::default);
    }
    if rt.class_inherits(class_name, "UIAccessibilityCustomRotorItemResult") {
        rt.wave2
            .rotor_item_results
            .entry(handle)
            .or_insert_with(RotorItemResultState::default);
    }
    if rt.class_inherits(class_name, "UIAccessibilityCustomRotorSearchPredicate") {
        rt.wave2
            .rotor_search_predicates
            .entry(handle)
            .or_insert_with(RotorSearchPredicateState::default);
    }
    if rt.class_inherits(class_name, "UIAccessibilityLocationDescriptor") {
        rt.wave2
            .location_descriptors
            .entry(handle)
            .or_insert_with(LocationDescriptorState::default);
    }
    if rt.class_inherits(class_name, "UIBarMinimization") {
        rt.wave2
            .bar_minimizations
            .entry(handle)
            .or_insert_with(BarMinimizationState::default);
    }
    if rt.class_inherits(class_name, "UIActivityItemsConfiguration") {
        rt.wave2
            .activity_items_configurations
            .entry(handle)
            .or_insert_with(ActivityItemsConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UIBarButtonItemBadge") {
        rt.wave2
            .bar_button_item_badges
            .entry(handle)
            .or_insert_with(BarButtonItemBadgeState::default);
    }
    if rt.class_inherits(class_name, "UIBandSelectionInteraction") {
        rt.wave2
            .band_selection_interactions
            .entry(handle)
            .or_insert_with(BandSelectionInteractionState::default);
    }
    if rt.class_inherits(class_name, "UIArrangementViewState") {
        rt.wave2
            .arrangement_view_states
            .entry(handle)
            .or_insert_with(ArrangementViewStateState::default);
    }
    if rt.class_inherits(class_name, "UICalendarSelection") {
        rt.wave2
            .calendar_selections
            .entry(handle)
            .or_insert_with(CalendarSelectionState::default);
    }
    if rt.class_inherits(class_name, "UICalendarViewDecoration") {
        rt.wave2
            .calendar_view_decorations
            .entry(handle)
            .or_insert_with(CalendarViewDecorationState::default);
    }
    if rt.class_inherits(class_name, "UICanvasFeedbackGenerator") {
        rt.wave2
            .canvas_feedback_generators
            .entry(handle)
            .or_insert_with(CanvasFeedbackGeneratorState::default);
    }
    if rt.class_inherits(class_name, "UICellAccessory") {
        rt.wave2
            .cell_accessories
            .entry(handle)
            .or_insert_with(CellAccessoryState::default);
    }
    if rt.class_inherits(class_name, "UICollectionLayoutListConfiguration") {
        rt.wave2
            .collection_layout_list_configurations
            .entry(handle)
            .or_insert_with(CollectionLayoutListConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UICollectionLayoutSectionOrthogonalScrollingProperties") {
        rt.wave2
            .orthogonal_scrolling_properties
            .entry(handle)
            .or_insert_with(OrthogonalScrollingPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewCellRegistration") {
        rt.wave2
            .collection_view_cell_registrations
            .entry(handle)
            .or_insert_with(CollectionViewCellRegistrationState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewCompositionalLayoutConfiguration") {
        rt.wave2
            .compositional_layout_configurations
            .entry(handle)
            .or_insert_with(CompositionalLayoutConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewDiffableDataSourceReference") {
        rt.wave2
            .diffable_data_source_references
            .entry(handle)
            .or_insert_with(DiffableDataSourceState::default);
    } else if rt.class_inherits(class_name, "UICollectionViewDiffableDataSource") {
        rt.wave2
            .diffable_data_sources
            .entry(handle)
            .or_insert_with(DiffableDataSourceState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewDiffableDataSourceReorderingHandlers") {
        rt.wave2
            .diffable_reordering_handlers
            .entry(handle)
            .or_insert_with(ReorderingHandlersState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewDiffableDataSourceSectionSnapshotHandlers") {
        rt.wave2
            .diffable_section_snapshot_handlers
            .entry(handle)
            .or_insert_with(SectionSnapshotHandlersState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewPlaceholder") {
        rt.wave2
            .collection_view_placeholders
            .entry(handle)
            .or_insert_with(CollectionViewPlaceholderState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewSupplementaryRegistration") {
        rt.wave2
            .collection_view_supplementary_registrations
            .entry(handle)
            .or_insert_with(CollectionViewSupplementaryRegistrationState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewUpdateItem") {
        rt.wave2
            .collection_view_update_items
            .entry(handle)
            .or_insert_with(CollectionViewUpdateItemState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewDropPlaceholder") {
        rt.wave2
            .collection_view_drop_placeholders
            .entry(handle)
            .or_insert_with(CollectionViewDropPlaceholderState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewDropProposal") {
        rt.wave2
            .collection_view_drop_proposals
            .entry(handle)
            .or_insert_with(CollectionViewDropProposalState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewFlowLayoutInvalidationContext") {
        rt.wave2
            .flow_layout_invalidation_contexts
            .entry(handle)
            .or_insert_with(FlowLayoutInvalidationContextState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewFocusUpdateContext") {
        rt.wave2
            .collection_view_focus_update_contexts
            .entry(handle)
            .or_insert_with(CollectionViewFocusUpdateContextState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewListCell") {
        rt.wave2
            .collection_view_list_cells
            .entry(handle)
            .or_insert_with(CollectionViewListCellState::default);
    }
    if rt.class_inherits(class_name, "UICollectionViewTransitionLayout") {
        rt.wave2
            .collection_view_transition_layouts
            .entry(handle)
            .or_insert_with(CollectionViewTransitionLayoutState::default);
    }
    if rt.class_inherits(class_name, "UICollisionBehavior") {
        rt.wave2
            .collision_behaviors
            .entry(handle)
            .or_insert_with(CollisionBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UIColorEffect") {
        rt.wave2
            .color_effects
            .entry(handle)
            .or_insert_with(ColorEffectState::default);
    }
    if rt.class_inherits(class_name, "UIColorPickerViewController") {
        rt.wave2
            .color_picker_view_controllers
            .entry(handle)
            .or_insert_with(ColorPickerViewControllerState::default);
    }
    if rt.class_inherits(class_name, "UIGravityBehavior") {
        rt.wave2
            .gravity_behaviors
            .entry(handle)
            .or_insert_with(GravityBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UIPushBehavior") {
        rt.wave2
            .push_behaviors
            .entry(handle)
            .or_insert_with(PushBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UIColorWell") {
        rt.wave2
            .color_wells
            .entry(handle)
            .or_insert_with(ColorWellState::default);
    }
    if rt.class_inherits(class_name, "UICommandAlternate") {
        rt.wave2
            .command_alternates
            .entry(handle)
            .or_insert_with(CommandAlternateState::default);
    }
    if rt.class_inherits(class_name, "UIContentUnavailableButtonProperties") {
        rt.wave2
            .content_unavailable_button_properties
            .entry(handle)
            .or_insert_with(ContentUnavailableButtonPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UIContentUnavailableConfiguration") {
        rt.wave2
            .content_unavailable_configurations
            .entry(handle)
            .or_insert_with(ContentUnavailableConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UIContentUnavailableConfigurationState") {
        rt.wave2
            .content_unavailable_configuration_states
            .entry(handle)
            .or_insert_with(ContentUnavailableConfigurationStateState::default);
    }
    if rt.class_inherits(class_name, "UIContentUnavailableImageProperties") {
        rt.wave2
            .content_unavailable_image_properties
            .entry(handle)
            .or_insert_with(ContentUnavailableImagePropertiesState::default);
    }
    if rt.class_inherits(class_name, "UIContentUnavailableTextProperties") {
        rt.wave2
            .content_unavailable_text_properties
            .entry(handle)
            .or_insert_with(ContentUnavailableTextPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UIContextMenuInteraction") {
        rt.wave2
            .context_menu_interactions
            .entry(handle)
            .or_insert_with(ContextMenuInteractionState::default);
    }
    if rt.class_inherits(class_name, "UIContextMenuSystem") {
        rt.wave2
            .context_menu_systems
            .entry(handle)
            .or_insert_with(ContextMenuSystemState::default);
    }
    if rt.class_inherits(class_name, "UIContextualAction") {
        rt.wave2
            .contextual_actions
            .entry(handle)
            .or_insert_with(ContextualActionState::default);
    }
    if rt.class_inherits(class_name, "UIConversationContext") {
        rt.wave2
            .conversation_contexts
            .entry(handle)
            .or_insert_with(ConversationContextState::default);
    }
    if rt.class_inherits(class_name, "UICornerConfiguration") {
        rt.wave2
            .corner_configurations
            .entry(handle)
            .or_insert_with(CornerConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UICornerRadius") {
        rt.wave2
            .corner_radii
            .entry(handle)
            .or_insert_with(CornerRadiusState::default);
    }
    if rt.class_inherits(class_name, "UIDocumentProperties") {
        rt.wave2
            .document_properties
            .entry(handle)
            .or_insert_with(DocumentPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UIDocumentViewController") {
        rt.wave2
            .document_view_controllers
            .entry(handle)
            .or_insert_with(DocumentViewControllerState::default);
    }
    if rt.class_inherits(class_name, "UIDragPreview") {
        rt.wave2
            .drag_previews
            .entry(handle)
            .or_insert_with(DragPreviewState::default);
    }
    if rt.class_inherits(class_name, "UIDragPreviewParameters") {
        rt.wave2
            .drag_preview_parameters
            .entry(handle)
            .or_insert_with(DragPreviewParametersState::default);
    }
    if rt.class_inherits(class_name, "UIDragPreviewTarget") {
        rt.wave2
            .drag_preview_targets
            .entry(handle)
            .or_insert_with(DragPreviewTargetState::default);
    }
    if rt.class_inherits(class_name, "UIDynamicAnimator") {
        rt.wave2
            .dynamic_animators
            .entry(handle)
            .or_insert_with(DynamicAnimatorState::default);
    }
    if rt.class_inherits(class_name, "UIDynamicItemBehavior") {
        rt.wave2
            .dynamic_item_behaviors
            .entry(handle)
            .or_insert_with(DynamicItemBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UIDynamicItemGroup") {
        rt.wave2
            .dynamic_item_groups
            .entry(handle)
            .or_insert_with(DynamicItemGroupState::default);
    }
    if rt.class_inherits(class_name, "UIEditMenuConfiguration") {
        rt.wave2
            .edit_menu_configurations
            .entry(handle)
            .or_insert_with(EditMenuConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UIEventAttribution") {
        rt.wave2
            .event_attributions
            .entry(handle)
            .or_insert_with(EventAttributionState::default);
    }
    if rt.class_inherits(class_name, "UIFieldBehavior") {
        rt.wave2
            .field_behaviors
            .entry(handle)
            .or_insert_with(FieldBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UIFocusHaloEffect") {
        rt.wave2
            .focus_halo_effects
            .entry(handle)
            .or_insert_with(FocusEffectState::default);
    } else if rt.class_inherits(class_name, "UIFocusEffect") {
        rt.wave2
            .focus_effects
            .entry(handle)
            .or_insert_with(FocusEffectState::default);
    }
    if rt.class_inherits(class_name, "UIFocusMovementHint") {
        rt.wave2
            .focus_movement_hints
            .entry(handle)
            .or_insert_with(FocusMovementHintState::default);
    }
    if rt.class_inherits(class_name, "UIHinge") {
        rt.wave2
            .hinges
            .entry(handle)
            .or_insert_with(HingeState::default);
    }
    if rt.class_inherits(class_name, "UIHoverAutomaticEffect") {
        rt.wave2
            .hover_automatic_effects
            .entry(handle)
            .or_insert_with(HoverEffectState::default);
    }
    if rt.class_inherits(class_name, "UIHoverHighlightEffect") {
        rt.wave2
            .hover_highlight_effects
            .entry(handle)
            .or_insert_with(|| HoverEffectState { kind: 1 });
    }
    if rt.class_inherits(class_name, "UIHoverLiftEffect") {
        rt.wave2
            .hover_lift_effects
            .entry(handle)
            .or_insert_with(|| HoverEffectState { kind: 2 });
    }
    if rt.class_inherits(class_name, "UIHoverStyle") {
        rt.wave2
            .hover_styles
            .entry(handle)
            .or_insert_with(HoverStyleState::default);
    }
    if rt.class_inherits(class_name, "UIHoverEffectLayer") {
        rt.wave2
            .hover_effect_layers
            .entry(handle)
            .or_insert_with(HoverEffectLayerState::default);
    }
    if rt.class_inherits(class_name, "UIPencilHoverPose") {
        rt.wave2
            .pencil_hover_poses
            .entry(handle)
            .or_insert_with(PencilHoverPoseState::default);
    }
    if rt.class_inherits(class_name, "UIFocusGuide") {
        rt.wave2
            .focus_guides
            .entry(handle)
            .or_insert_with(FocusGuideState::default);
    }
    if rt.class_inherits(class_name, "UIPointerHoverEffect") {
        rt.wave2
            .pointer_hover_effects
            .entry(handle)
            .or_insert_with(PointerHoverEffectState::default);
    }
    if rt.class_inherits(class_name, "UIPointerHighlightEffect") {
        rt.wave2
            .pointer_highlight_effects
            .entry(handle)
            .or_insert_with(PointerHighlightEffectState::default);
    }
    if rt.class_inherits(class_name, "UIPointerLiftEffect") {
        rt.wave2
            .pointer_lift_effects
            .entry(handle)
            .or_insert_with(PointerLiftEffectState::default);
    }
    if rt.class_inherits(class_name, "UIPointerShape") {
        rt.wave2
            .pointer_shapes
            .entry(handle)
            .or_insert_with(PointerShapeState::default);
    }
    if rt.class_inherits(class_name, "UIPointerStyle") {
        rt.wave2
            .pointer_styles
            .entry(handle)
            .or_insert_with(PointerStyleState::default);
    }
    if rt.class_inherits(class_name, "UIPopoverBackgroundView") {
        rt.wave2
            .popover_background_views
            .entry(handle)
            .or_insert_with(PopoverBackgroundViewState::default);
    }
    if rt.class_inherits(class_name, "UIPopoverController") {
        rt.wave2
            .popover_controllers
            .entry(handle)
            .or_insert_with(PopoverControllerState::default);
    }
    if rt.class_inherits(class_name, "UIPressesEvent") {
        rt.wave2
            .presses_events
            .entry(handle)
            .or_insert_with(PressesEventState::default);
    }
    if rt.class_inherits(class_name, "UIPreviewAction") {
        rt.wave2
            .preview_actions
            .entry(handle)
            .or_insert_with(PreviewActionState::default);
    }
    if rt.class_inherits(class_name, "UIPreviewActionGroup") {
        rt.wave2
            .preview_action_groups
            .entry(handle)
            .or_insert_with(PreviewActionGroupState::default);
    }
    if rt.class_inherits(class_name, "UIPreviewInteraction") {
        rt.wave2
            .preview_interactions
            .entry(handle)
            .or_insert_with(PreviewInteractionState::default);
    }
    if rt.class_inherits(class_name, "UIPrintPageRenderer") {
        rt.wave2
            .print_page_renderers
            .entry(handle)
            .or_insert_with(PrintPageRendererState::default);
    }
    if rt.class_inherits(class_name, "UIPrintPaper") {
        rt.wave2
            .print_papers
            .entry(handle)
            .or_insert_with(PrintPaperState::default);
    }
    if rt.class_inherits(class_name, "UIPrintServiceExtension") {
        rt.wave2
            .print_service_extensions
            .entry(handle)
            .or_insert_with(PrintServiceExtensionState::default);
    }
    if rt.class_inherits(class_name, "UIPrinter") {
        rt.wave2
            .printers
            .entry(handle)
            .or_insert_with(PrinterState::default);
    }
    if rt.class_inherits(class_name, "UIPrinterDestination") {
        rt.wave2
            .printer_destinations
            .entry(handle)
            .or_insert_with(PrinterDestinationState::default);
    }
    if rt.class_inherits(class_name, "UIPrinterPickerController") {
        rt.wave2
            .printer_picker_controllers
            .entry(handle)
            .or_insert_with(PrinterPickerControllerState::default);
    }
    if rt.class_inherits(class_name, "UIRegion") {
        rt.wave2
            .regions
            .entry(handle)
            .or_insert_with(RegionState::default);
    }
    if rt.class_inherits(class_name, "UIResolvedShape") {
        rt.wave2
            .resolved_shapes
            .entry(handle)
            .or_insert_with(ResolvedShapeState::default);
    }
    if rt.class_inherits(class_name, "UISceneAccessory") {
        rt.wave2
            .scene_accessories
            .entry(handle)
            .or_insert_with(SceneAccessoryState::default);
    }
    if rt.class_inherits(class_name, "UISceneAccessoryRegistration") {
        rt.wave2
            .scene_accessory_registrations
            .entry(handle)
            .or_insert_with(SceneAccessoryRegistrationState::default);
    }
    if rt.class_inherits(class_name, "UISceneActivationRequestOptions") {
        rt.wave2
            .scene_activation_request_options
            .entry(handle)
            .or_insert_with(SceneActivationRequestOptionsState::default);
    }
    if rt.class_inherits(class_name, "UISceneClosureConfirmation") {
        rt.wave2
            .scene_closure_confirmations
            .entry(handle)
            .or_insert_with(SceneClosureConfirmationState::default);
    }
    if rt.class_inherits(class_name, "UISceneDestructionCondition") {
        rt.wave2
            .scene_destruction_conditions
            .entry(handle)
            .or_insert_with(SceneDestructionConditionState::default);
    }
    if rt.class_inherits(class_name, "UISceneDestructionRequestOptions") {
        rt.wave2
            .scene_destruction_request_options
            .entry(handle)
            .or_insert_with(SceneDestructionRequestOptionsState::default);
    }
    if rt.class_inherits(class_name, "UISceneOpenExternalURLOptions") {
        rt.wave2
            .scene_open_external_url_options
            .entry(handle)
            .or_insert_with(SceneOpenExternalURLOptionsState::default);
    }
    if rt.class_inherits(class_name, "UISceneOpenURLOptions") {
        rt.wave2
            .scene_open_url_options
            .entry(handle)
            .or_insert_with(SceneOpenURLOptionsState::default);
    }
    if rt.class_inherits(class_name, "UISceneSizeRestrictions") {
        rt.wave2
            .scene_size_restrictions
            .entry(handle)
            .or_insert_with(SceneSizeRestrictionsState::default);
    }
    if rt.class_inherits(class_name, "UISceneWindowingBehaviors") {
        rt.wave2
            .scene_windowing_behaviors
            .entry(handle)
            .or_insert_with(SceneWindowingBehaviorsState::default);
    }
    if rt.class_inherits(class_name, "UIScreenshotService") {
        rt.wave2
            .screenshot_services
            .entry(handle)
            .or_insert_with(ScreenshotServiceState::default);
    }
    if rt.class_inherits(class_name, "UIScribbleInteraction") {
        rt.wave2
            .scribble_interactions
            .entry(handle)
            .or_insert_with(ScribbleInteractionState::default);
    }
    if rt.class_inherits(class_name, "UIScrollEdgeEffect") {
        rt.wave2
            .scroll_edge_effects
            .entry(handle)
            .or_insert_with(ScrollEdgeEffectState::default);
    }
    if rt.class_inherits(class_name, "UIScrollEdgeElementContainerInteraction") {
        rt.wave2
            .scroll_edge_element_container_interactions
            .entry(handle)
            .or_insert_with(ScrollEdgeElementContainerInteractionState::default);
    }
    if rt.class_inherits(class_name, "UISearchContainerViewController") {
        rt.wave2
            .search_container_view_controllers
            .entry(handle)
            .or_insert_with(SearchContainerViewControllerState::default);
    }
    if rt.class_inherits(class_name, "UISearchDisplayController") {
        rt.wave2
            .search_display_controllers
            .entry(handle)
            .or_insert_with(SearchDisplayControllerState::default);
    }
    if rt.class_inherits(class_name, "UISearchSuggestionItem") {
        rt.wave2
            .search_suggestion_items
            .entry(handle)
            .or_insert_with(SearchSuggestionItemState::default);
    }
    if rt.class_inherits(class_name, "UISearchTab") {
        rt.wave2
            .search_tabs
            .entry(handle)
            .or_insert_with(SearchTabState::default);
    }
    if rt.class_inherits(class_name, "UISearchTextField") {
        rt.wave2
            .search_text_fields
            .entry(handle)
            .or_insert_with(SearchTextFieldState::default);
    }
    if rt.class_inherits(class_name, "UISearchToken") {
        rt.wave2
            .search_tokens
            .entry(handle)
            .or_insert_with(SearchTokenState::default);
    }
    if rt.class_inherits(class_name, "UIShadowProperties") {
        rt.wave2
            .shadow_properties
            .entry(handle)
            .or_insert_with(ShadowPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UIShape") {
        rt.wave2
            .shapes
            .entry(handle)
            .or_insert_with(ShapeState::default);
    }
    if rt.class_inherits(class_name, "UIShapeResolutionContext") {
        rt.wave2
            .shape_resolution_contexts
            .entry(handle)
            .or_insert_with(ShapeResolutionContextState::default);
    }
    if rt.class_inherits(class_name, "UISliderTick") {
        rt.wave2
            .slider_ticks
            .entry(handle)
            .or_insert_with(SliderTickState::default);
    }
    if rt.class_inherits(class_name, "UISliderTrackConfiguration") {
        rt.wave2
            .slider_track_configurations
            .entry(handle)
            .or_insert_with(SliderTrackConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UISmartReplySuggestion") {
        rt.wave2
            .smart_reply_suggestions
            .entry(handle)
            .or_insert_with(SmartReplySuggestionState::default);
    }
    if rt.class_inherits(class_name, "UISnapBehavior") {
        rt.wave2
            .snap_behaviors
            .entry(handle)
            .or_insert_with(SnapBehaviorState::default);
    }
    if rt.class_inherits(class_name, "UISplitArrangement") {
        rt.wave2
            .split_arrangements
            .entry(handle)
            .or_insert_with(SplitArrangementState::default);
    }
    if rt.class_inherits(class_name, "UISplitArrangementDimension") {
        rt.wave2
            .split_arrangement_dimensions
            .entry(handle)
            .or_insert_with(SplitArrangementDimensionState::default);
    }
    if rt.class_inherits(class_name, "UISplitArrangementDimensionRange") {
        rt.wave2
            .split_arrangement_dimension_ranges
            .entry(handle)
            .or_insert_with(SplitArrangementDimensionRangeState::default);
    }
    if rt.class_inherits(class_name, "UISplitArrangementViewProperties") {
        rt.wave2
            .split_arrangement_view_properties
            .entry(handle)
            .or_insert_with(SplitArrangementViewPropertiesState::default);
    }
    if rt.class_inherits(class_name, "UISpringLoadedInteraction") {
        rt.wave2
            .spring_loaded_interactions
            .entry(handle)
            .or_insert_with(SpringLoadedInteractionState::default);
    }
    if rt.class_inherits(class_name, "UIStandardTextCursorView") {
        rt.wave2
            .standard_text_cursor_views
            .entry(handle)
            .or_insert_with(StandardTextCursorViewState::default);
    }
    if rt.class_inherits(class_name, "UIStatusBarManager") {
        rt.wave2
            .status_bar_managers
            .entry(handle)
            .or_insert_with(StatusBarManagerState::default);
    }
    if rt.class_inherits(class_name, "UIStoryboardPopoverSegue") {
        rt.wave2
            .storyboard_popover_segue
            .entry(handle)
            .or_insert_with(StoryboardPopoverSegueState::default);
    }
    if rt.class_inherits(class_name, "UIStoryboardUnwindSegueSource") {
        rt.wave2
            .storyboard_unwind_segue_sources
            .entry(handle)
            .or_insert_with(StoryboardUnwindSegueSourceState::default);
    }
    if rt.class_inherits(class_name, "UISwipeActionsConfiguration") {
        rt.wave2
            .swipe_actions_configurations
            .entry(handle)
            .or_insert_with(SwipeActionsConfigurationState::default);
    }
    if rt.class_inherits(class_name, "UISymbolContentTransition") {
        rt.wave2
            .symbol_content_transitions
            .entry(handle)
            .or_insert_with(SymbolContentTransitionState::default);
    }
    if rt.class_inherits(class_name, "UISymbolEffectCompletionContext") {
        rt.wave2
            .symbol_effect_completion_contexts
            .entry(handle)
            .or_insert_with(SymbolEffectCompletionContextState::default);
    }
    if rt.class_inherits(class_name, "UITabAccessory") {
        rt.wave2
            .tab_accessories
            .entry(handle)
            .or_insert_with(TabAccessoryState::default);
    }
    if rt.class_inherits(class_name, "UITabGroup") {
        rt.wave2
            .tab_groups
            .entry(handle)
            .or_insert_with(TabGroupState::default);
    }
    if rt.class_inherits(class_name, "UITabSidebarItem") {
        rt.wave2
            .tab_sidebar_items
            .entry(handle)
            .or_insert_with(TabSidebarItemState::default);
    }
    if rt.class_inherits(class_name, "UIApplicationShortcutItem") {
        rt.wave2
            .shortcut_items
            .entry(handle)
            .or_insert_with(ShortcutItemState::default);
    }
    if rt.class_inherits(class_name, "UIPrintInfo") {
        rt.wave2.print_infos.entry(handle).or_insert_with(PrintInfoState::default);
    }
    if rt.class_inherits(class_name, "UIPrintFormatter") {
        rt.wave2
            .print_formatters
            .entry(handle)
            .or_insert_with(FormatterState::default);
    }
    if rt.class_inherits(class_name, "UIGraphicsRenderer") {
        let kind = if rt.class_inherits(class_name, "UIGraphicsPDFRenderer") {
            1
        } else {
            0
        };
        rt.wave2.renderers.entry(handle).or_insert(RendererState {
            kind,
            scale: 3.0,
            ..Default::default()
        });
    }
    if rt.class_inherits(class_name, "UIAccessibilityElement") {
        rt.wave2
            .accessibility_elements
            .entry(handle)
            .or_insert_with(AccessibilityElementState::default);
    }
    if rt.class_inherits(class_name, "UIAccessibilityCustomAction") {
        rt.wave2
            .accessibility_actions
            .entry(handle)
            .or_insert_with(AccessibilityActionState::default);
    }
    if rt.class_inherits(class_name, "UIScene") {
        rt.wave2.scenes.entry(handle).or_insert_with(SceneState::default);
    }
}

pub fn dispatch_class(rt: &mut UIKitRuntime, class_name: &str, selector: &str, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    // UIView class methods (animations, appearance).
    if rt.class_inherits(class_name, "UIView") {
        if let Some(result) = view_class_dispatch(rt, selector, args) {
            return Some(result);
        }
        // Appearance proxies for any view class.
        if selector == "appearance"
            || selector == "appearanceWhenContainedInInstancesOfClasses:"
            || selector == "appearanceForTraitCollection:"
            || selector == "appearanceForTraitCollection:whenContainedInInstancesOfClasses:"
        {
            let handle = rt.alloc_aux("UIAppearance");
            rt.wave2.appearance_proxies.insert(
                handle,
                AppearanceProxy {
                    class_name: class_name.to_string(),
                    trait_collection: if selector.contains("TraitCollection") {
                        object_arg(args, 0)
                    } else {
                        0
                    },
                    containment: Vec::new(),
                },
            );
            return Some(Ok(DispatchValue::Object(handle)));
        }
    }
    if class_name == "UISearchSuggestionItem"
        && selector.starts_with("suggestionWithLocalized")
    {
        return match search_suggestion_item_state(selector, args) {
            Some(Ok(fresh)) => {
                let item = rt.alloc_aux("UISearchSuggestionItem");
                rt.wave2.search_suggestion_items.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    if class_name == "UISearchToken" && selector == "tokenWithIcon:text:" {
        return match search_token_state(selector, args) {
            Some(Ok(fresh)) => {
                let item = rt.alloc_aux("UISearchToken");
                rt.wave2.search_tokens.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    if class_name == "UIShape" {
        if let Some(parsed) = shape_state(selector, args) {
            return match parsed {
                Ok(fresh) => {
                    let item = rt.alloc_aux("UIShape");
                    rt.wave2.shapes.insert(item, fresh);
                    Some(Ok(DispatchValue::Object(item)))
                }
                Err(message) => Some(Err(UIKitError::InvalidState(message))),
            };
        }
    }
    if class_name == "UISliderTick" && selector == "tickWithPosition:title:image:" {
        return match slider_tick_state(selector, args) {
            Some(Ok(fresh)) => {
                let item = rt.alloc_aux("UISliderTick");
                rt.wave2.slider_ticks.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            Some(Err(message)) => Some(Err(UIKitError::InvalidState(message))),
            None => None,
        };
    }
    if class_name == "UISliderTrackConfiguration" && selector == "configurationWithTicks:" {
        return match slider_track_ticks(args) {
            Some(ticks) => {
                let item = rt.alloc_aux("UISliderTrackConfiguration");
                let mut fresh = SliderTrackConfigurationState::default();
                fresh.ticks = ticks;
                rt.wave2.slider_track_configurations.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            None => Some(Err(UIKitError::InvalidState(
                "NSInvalidArgumentException: UISliderTrackConfiguration ticks must be an array of ticks".into(),
            ))),
        };
    }
    if class_name == "UISliderTrackConfiguration" && selector == "configurationWithNumberOfTicks:" {
        let count = match args.get(0) {
            Some(DispatchArg::Int(v)) if *v >= 0 => Some(*v),
            Some(DispatchArg::Number(v)) if v.is_finite() && *v >= 0.0 && v.fract() == 0.0 => Some(*v as i64),
            _ => None,
        };
        return match count {
            Some(count) => {
                let mut ticks = Vec::new();
                for i in 0..count {
                    let position = if count <= 1 { 0.0 } else { i as f64 / (count - 1) as f64 };
                    let tick = rt.alloc_aux("UISliderTick");
                    rt.wave2.slider_ticks.insert(tick, SliderTickState {
                        position, title: String::new(), image: 0,
                    });
                    ticks.push(tick);
                }
                let item = rt.alloc_aux("UISliderTrackConfiguration");
                let mut fresh = SliderTrackConfigurationState::default();
                fresh.ticks = ticks;
                rt.wave2.slider_track_configurations.insert(item, fresh);
                Some(Ok(DispatchValue::Object(item)))
            }
            None => Some(Err(UIKitError::InvalidState(
                "NSInvalidArgumentException: UISliderTrackConfiguration numberOfTicks must be a non-negative integer".into(),
            ))),
        };
    }
    if class_name == "UISmartReplySuggestion" && selector == "suggestionWithSmartReply:" {
        return match smart_reply_text(args) {
            Some(v) => {
                let item = rt.alloc_aux("UISmartReplySuggestion");
                rt.wave2.smart_reply_suggestions.insert(item,
                    SmartReplySuggestionState { smart_reply: v });
                Some(Ok(DispatchValue::Object(item)))
            }
            None => Some(Err(UIKitError::InvalidState(
                "NSInvalidArgumentException: UISmartReplySuggestion smartReply must be a string or nil".into(),
            ))),
        };
    }
    if class_name == "UISplitArrangementDimension" {
        if let Some(parsed) = split_arrangement_dimension_state(selector, args) {
            return match parsed {
                Ok(fresh) => {
                    let item = rt.alloc_aux("UISplitArrangementDimension");
                    rt.wave2.split_arrangement_dimensions.insert(item, fresh);
                    Some(Ok(DispatchValue::Object(item)))
                }
                Err(message) => Some(Err(UIKitError::InvalidState(message))),
            };
        }
    }
    let result = match (class_name, selector) {
        ("UIHoverStyle", "automaticStyle") => {
            let handle = rt.alloc_aux("UIHoverStyle");
            rt.wave2.hover_styles.insert(handle, HoverStyleState::default());
            DispatchValue::Object(handle)
        }
        ("UIHoverStyle", "styleWithEffect:shape:") => {
            let handle = rt.alloc_aux("UIHoverStyle");
            rt.wave2.hover_styles.insert(handle, HoverStyleState {
                effect: object_arg(args, 0),
                shape: object_arg(args, 1),
                enabled: true,
            });
            DispatchValue::Object(handle)
        }
        ("UIHoverStyle", "styleWithShape:") => {
            let handle = rt.alloc_aux("UIHoverStyle");
            rt.wave2.hover_styles.insert(handle, HoverStyleState {
                effect: 0,
                shape: object_arg(args, 0),
                enabled: true,
            });
            DispatchValue::Object(handle)
        }
        ("UIPreviewAction", "actionWithTitle:style:handler:") => {
            let fresh = match preview_action_parts(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIPreviewAction");
            rt.wave2.preview_actions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIPreviewActionGroup", "actionGroupWithTitle:style:actions:") => {
            let fresh = match preview_action_group_parts(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIPreviewActionGroup");
            rt.wave2.preview_action_groups.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIPrintPaper", "bestPaperForPageSize:withPapersFromArray:")
        | ("UIPrintPaper", "bestPaperForPageSize:withPapersFrom:") => {
            // Smallest paper that fits
            // the page size, else the
            // largest paper; nil/empty
            // list gives nil. Bad size
            // raises.
            let want = match args.first() {
                Some(DispatchArg::Size(s)) if s.width.is_finite() && s.height.is_finite()
                    && s.width >= 0.0 && s.height >= 0.0 => (s.width as f64, s.height as f64),
                _ => return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIPrintPaper page size must be finite and not negative".into()))),
            };
            let papers = match args.get(1) {
                Some(DispatchArg::Objects(v)) => v.clone(),
                _ => Vec::new(),
            };
            let sized: Vec<(u64, (f64, f64))> = papers.into_iter().filter(|p| *p != 0)
                .map(|p| (p, rt.wave2.print_papers.get(&p)
                    .map(|s| s.paper_size).unwrap_or((0.0, 0.0))))
                .collect();
            let fitting = sized.iter()
                .filter(|(_, s)| s.0 >= want.0 && s.1 >= want.1)
                .min_by(|a, b| (a.1.0 * a.1.1).partial_cmp(&(b.1.0 * b.1.1))
                    .unwrap_or(std::cmp::Ordering::Equal));
            let best = fitting.or_else(|| sized.iter()
                .max_by(|a, b| (a.1.0 * a.1.1).partial_cmp(&(b.1.0 * b.1.1))
                    .unwrap_or(std::cmp::Ordering::Equal)));
            DispatchValue::Object(best.map(|(p, _)| *p).unwrap_or(0))
        }
        ("UIPrinter", "printerWithURL:") | ("UIPrinter", "printerWithUrl:") => {
            let (url, url_text) = match widen_text_or_obj_arg(args, 0, "UIPrinter", "url") {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if url == 0 && url_text.trim().is_empty() {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIPrinter url must not be nil or empty".into())));
            }
            let handle = rt.alloc_aux("UIPrinter");
            let mut fresh = PrinterState::default();
            fresh.url = url;
            fresh.url_text = url_text;
            rt.wave2.printers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIPrinterPickerController", "printerPickerControllerWithInitiallySelectedPrinter:") => {
            let handle = rt.alloc_aux("UIPrinterPickerController");
            let mut fresh = PrinterPickerControllerState::default();
            fresh.selected_printer = object_arg(args, 0);
            rt.wave2.printer_picker_controllers.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIRegion", "infiniteRegion") | ("UIRegion", "infinite") => {
            let handle = rt.alloc_aux("UIRegion");
            let mut fresh = RegionState::default();
            fresh.kind = 1;
            rt.wave2.regions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UISceneAccessory", "cameraCaptureSceneConfiguration:")
        | ("UISceneAccessory", "cameraCaptureSceneConfiguration:userInfo:")
        | ("UISceneAccessory", "externalNonInteractiveSceneConfiguration:")
        | ("UISceneAccessory", "externalNonInteractiveSceneConfiguration:userInfo:") => {
            let with_info = selector.ends_with("userInfo:");
            let (config, user_info) = match scene_accessory_parts(args, with_info) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let handle = rt.alloc_aux("UISceneAccessory");
            let mut fresh = SceneAccessoryState::default();
            fresh.kind = if selector.starts_with("cameraCapture") { 1 } else { 2 };
            fresh.scene_configuration = config;
            fresh.user_info = user_info;
            rt.wave2.scene_accessories.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UISceneDestructionCondition", "systemDisconnection")
        | ("UISceneDestructionCondition", "userInitiatedDismissal") => {
            let handle = rt.alloc_aux("UISceneDestructionCondition");
            let kind = if selector == "systemDisconnection" { 1 } else { 2 };
            rt.wave2.scene_destruction_conditions.insert(handle,
                SceneDestructionConditionState { kind });
            DispatchValue::Object(handle)
        }
        ("UIContextMenuSystem", "shared") => {
            if rt.wave2.context_menu_system_shared == 0 {
                let handle = rt.alloc_aux("UIContextMenuSystem");
                rt.wave2.context_menu_systems.insert(handle, ContextMenuSystemState::default());
                rt.wave2.context_menu_system_shared = handle;
            }
            DispatchValue::Object(rt.wave2.context_menu_system_shared)
        }
        ("UIContextualAction", "contextualActionWithStyle:title:handler:") => {
            let fresh = match contextual_action_parts(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIContextualAction");
            rt.wave2.contextual_actions.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UICornerConfiguration", "capsuleConfiguration")
        | ("UICornerConfiguration", "capsuleConfigurationWithMaximumRadius:")
        | ("UICornerConfiguration", "configurationWithRadius:")
        | ("UICornerConfiguration", "configurationWithTopLeftRadius:topRightRadius:bottomLeftRadius:bottomRightRadius:")
        | ("UICornerConfiguration", "configurationWithUniformBottomRadius:topLeftRadius:topRightRadius:")
        | ("UICornerConfiguration", "configurationWithUniformLeftRadius:topRightRadius:bottomRightRadius:")
        | ("UICornerConfiguration", "configurationWithUniformLeftRadius:uniformRightRadius:")
        | ("UICornerConfiguration", "configurationWithUniformRadius:")
        | ("UICornerConfiguration", "configurationWithUniformRightRadius:topLeftRadius:bottomLeftRadius:")
        | ("UICornerConfiguration", "configurationWithUniformTopRadius:bottomLeftRadius:bottomRightRadius:")
        | ("UICornerConfiguration", "configurationWithUniformTopRadius:uniformBottomRadius:") => {
            let fresh = match corner_configuration_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UICornerConfiguration");
            rt.wave2.corner_configurations.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UICornerRadius", "fixedRadius:")
        | ("UICornerRadius", "fixed:")
        | ("UICornerRadius", "containerConcentricRadius")
        | ("UICornerRadius", "containerConcentricRadiusWithMinimum:")
        | ("UICornerRadius", "containerConcentricMinimum:") => {
            let fresh = match corner_radius_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UICornerRadius");
            rt.wave2.corner_radii.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIPointerHighlightEffect", "effectWithPreview:") => {
            let handle = rt.alloc_aux("UIPointerHighlightEffect");
            rt.wave2.pointer_highlight_effects.insert(handle, PointerHighlightEffectState { preview: object_arg(args, 0) });
            DispatchValue::Object(handle)
        }
        ("UIPointerLiftEffect", "effectWithPreview:") => {
            let handle = rt.alloc_aux("UIPointerLiftEffect");
            rt.wave2.pointer_lift_effects.insert(handle, PointerLiftEffectState { preview: object_arg(args, 0) });
            DispatchValue::Object(handle)
        }
        ("UIPointerShape", "shapeWithRoundedRect:") => {
            let r = rect_arg(args, 0);
            let handle = rt.alloc_aux("UIPointerShape");
            rt.wave2.pointer_shapes.insert(handle, PointerShapeState {
                kind: 1, rect_x: f64::from(r.origin.x), rect_y: f64::from(r.origin.y),
                rect_width: f64::from(r.size.width), rect_height: f64::from(r.size.height),
                corner_radius: 10.0, ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIPointerShape", "shapeWithRoundedRect:cornerRadius:") => {
            let r = rect_arg(args, 0);
            let handle = rt.alloc_aux("UIPointerShape");
            rt.wave2.pointer_shapes.insert(handle, PointerShapeState {
                kind: 1, rect_x: f64::from(r.origin.x), rect_y: f64::from(r.origin.y),
                rect_width: f64::from(r.size.width), rect_height: f64::from(r.size.height),
                corner_radius: float_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIPointerShape", "shapeWithPath:") => {
            let handle = rt.alloc_aux("UIPointerShape");
            rt.wave2.pointer_shapes.insert(handle, PointerShapeState {
                kind: 2, path: object_arg(args, 0), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIPointerShape", "beamWithPreferredLength:axis:") => {
            let handle = rt.alloc_aux("UIPointerShape");
            rt.wave2.pointer_shapes.insert(handle, PointerShapeState {
                kind: 3, beam_length: float_arg(args, 0), axis: int_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIPointerStyle", "systemPointerStyle") => {
            let handle = rt.alloc_aux("UIPointerStyle");
            rt.wave2.pointer_styles.insert(handle, PointerStyleState { system: true, ..Default::default() });
            DispatchValue::Object(handle)
        }
        ("UIPointerStyle", "hiddenPointerStyle") => {
            let handle = rt.alloc_aux("UIPointerStyle");
            rt.wave2.pointer_styles.insert(handle, PointerStyleState { hidden: true, ..Default::default() });
            DispatchValue::Object(handle)
        }
        ("UIPointerStyle", "styleWithEffect:shape:") => {
            let handle = rt.alloc_aux("UIPointerStyle");
            rt.wave2.pointer_styles.insert(handle, PointerStyleState {
                effect: object_arg(args, 0), shape: object_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIPointerStyle", "styleWithShape:constrainedAxes:") => {
            let handle = rt.alloc_aux("UIPointerStyle");
            rt.wave2.pointer_styles.insert(handle, PointerStyleState {
                shape: object_arg(args, 0), constrained_axes: int_arg(args, 1), ..Default::default()
            });
            DispatchValue::Object(handle)
        }
        ("UIEditMenuConfiguration", "configurationWithIdentifier:sourcePoint:") => {
            let fresh = match edit_menu_configuration_state(args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIEditMenuConfiguration");
            rt.wave2.edit_menu_configurations.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIFieldBehavior", "dragField")
        | ("UIFieldBehavior", "electricField")
        | ("UIFieldBehavior", "magneticField")
        | ("UIFieldBehavior", "springField")
        | ("UIFieldBehavior", "vortexField")
        | ("UIFieldBehavior", "noiseFieldWithSmoothness:animationSpeed:")
        | ("UIFieldBehavior", "turbulenceFieldWithSmoothness:animationSpeed:")
        | ("UIFieldBehavior", "radialGravityFieldWithPosition:")
        | ("UIFieldBehavior", "linearGravityFieldWithVector:")
        | ("UIFieldBehavior", "velocityFieldWithVector:")
        | ("UIFieldBehavior", "fieldWithEvaluationBlock:") => {
            let fresh = match field_behavior_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIFieldBehavior");
            rt.wave2.field_behaviors.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIFocusEffect", "effect") => {
            let handle = rt.alloc_aux("UIFocusEffect");
            rt.wave2.focus_effects.insert(handle, FocusEffectState::default());
            DispatchValue::Object(handle)
        }
        ("UIFocusHaloEffect", "effectWithPath:")
        | ("UIFocusHaloEffect", "effectWithRect:")
        | ("UIFocusHaloEffect", "effectWithRoundedRect:cornerRadius:curve:") => {
            let fresh = match focus_effect_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIFocusHaloEffect");
            rt.wave2.focus_halo_effects.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIDragPreview", "previewForURL:")
        | ("UIDragPreview", "previewForUrl:")
        | ("UIDragPreview", "previewForURL:title:") => {
            let fresh = match drag_preview_state(selector, args) { Ok(v) => v, Err(e) => return Some(Err(e)) };
            let handle = rt.alloc_aux("UIDragPreview");
            rt.wave2.drag_previews.insert(handle, fresh);
            DispatchValue::Object(handle)
        }
        ("UIActivityItemsConfiguration", "activityItemsConfigurationWithItemProviders:") => {
            let Some(DispatchArg::Objects(providers)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIActivityItemsConfiguration item providers must not be nil".to_string(),
                )));
            };
            let handle = rt.alloc_aux("UIActivityItemsConfiguration");
            rt.wave2.activity_items_configurations.insert(
                handle,
                ActivityItemsConfigurationState {
                    item_providers: providers.clone(),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIActivityItemsConfiguration", "activityItemsConfigurationWithObjects:") => {
            let Some(DispatchArg::Objects(objects)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIActivityItemsConfiguration objects must not be nil".to_string(),
                )));
            };
            let handle = rt.alloc_aux("UIActivityItemsConfiguration");
            rt.wave2.activity_items_configurations.insert(
                handle,
                ActivityItemsConfigurationState {
                    objects: objects.clone(),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIBarButtonItemBadge", "badgeWithCount:") => {
            let count = int_arg(args, 0);
            if count < 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIBarButtonItemBadge count must not be negative".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UIBarButtonItemBadge");
            rt.wave2.bar_button_item_badges.insert(
                handle,
                BarButtonItemBadgeState {
                    string_value: count.to_string(),
                    has_string_value: true,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIBarButtonItemBadge", "badgeWithString:") => {
            let Some(DispatchArg::Text(string)) = args.first() else {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UIBarButtonItemBadge string must not be nil".to_string(),
                )));
            };
            let handle = rt.alloc_aux("UIBarButtonItemBadge");
            rt.wave2.bar_button_item_badges.insert(
                handle,
                BarButtonItemBadgeState {
                    string_value: string.clone(),
                    has_string_value: true,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIBarButtonItemBadge", "indicatorBadge") => {
            let handle = rt.alloc_aux("UIBarButtonItemBadge");
            rt.wave2.bar_button_item_badges.insert(
                handle,
                BarButtonItemBadgeState {
                    is_indicator: true,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICalendarViewDecoration", "decorationWithColor:size:") => {
            let color = object_arg(args, 0);
            let size = int_arg(args, 1);
            if color == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration color must not be nil".to_string(),
                )));
            }
            if !(0..=2).contains(&size) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration size is unknown".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICalendarViewDecoration");
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 1,
                    color,
                    size,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICalendarViewDecoration", "decorationWithImage:") => {
            let image = object_arg(args, 0);
            if image == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration image must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICalendarViewDecoration");
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 2,
                    image,
                    size: 1,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICalendarViewDecoration", "decorationWithImage:color:size:") => {
            let image = object_arg(args, 0);
            let size = int_arg(args, 2);
            if image == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration image must not be nil".to_string(),
                )));
            }
            if !(0..=2).contains(&size) {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration size is unknown".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICalendarViewDecoration");
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 2,
                    color: object_arg(args, 1),
                    image,
                    size,
                    custom_view_provider: 0,
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICalendarViewDecoration", "decorationWithCustomViewProvider:") => {
            let provider = object_arg(args, 0);
            if provider == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICalendarViewDecoration custom view provider must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICalendarViewDecoration");
            rt.wave2.calendar_view_decorations.insert(
                handle,
                CalendarViewDecorationState {
                    kind: 3,
                    custom_view_provider: provider,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICollectionViewCellRegistration", "registrationWithCellClass:configurationHandler:") => {
            let cell_class = object_arg(args, 0);
            let handler = object_arg(args, 1);
            if cell_class == 0 || handler == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewCellRegistration cell class and configuration handler must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICollectionViewCellRegistration");
            rt.wave2.collection_view_cell_registrations.insert(
                handle,
                CollectionViewCellRegistrationState {
                    cell_class,
                    cell_nib: 0,
                    configuration_handler: handler,
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICollectionViewCellRegistration", "registrationWithCellNib:configurationHandler:") => {
            let cell_nib = object_arg(args, 0);
            let handler = object_arg(args, 1);
            if cell_nib == 0 || handler == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewCellRegistration cell nib and configuration handler must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICollectionViewCellRegistration");
            rt.wave2.collection_view_cell_registrations.insert(
                handle,
                CollectionViewCellRegistrationState {
                    cell_class: 0,
                    cell_nib,
                    configuration_handler: handler,
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICollectionViewSupplementaryRegistration", "registrationWithSupplementaryClass:elementKind:configurationHandler:") => {
            let supplementary_class = object_arg(args, 0);
            let element_kind = text_arg(args, 1);
            let handler = object_arg(args, 2);
            if supplementary_class == 0 || element_kind.is_empty() || handler == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewSupplementaryRegistration supplementary class, element kind and configuration handler must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICollectionViewSupplementaryRegistration");
            rt.wave2.collection_view_supplementary_registrations.insert(
                handle,
                CollectionViewSupplementaryRegistrationState {
                    supplementary_class,
                    supplementary_nib: 0,
                    element_kind,
                    configuration_handler: handler,
                },
            );
            DispatchValue::Object(handle)
        }
        ("UICollectionViewSupplementaryRegistration", "registrationWithSupplementaryNib:elementKind:configurationHandler:") => {
            let supplementary_nib = object_arg(args, 0);
            let element_kind = text_arg(args, 1);
            let handler = object_arg(args, 2);
            if supplementary_nib == 0 || element_kind.is_empty() || handler == 0 {
                return Some(Err(UIKitError::InvalidState(
                    "NSInvalidArgumentException: UICollectionViewSupplementaryRegistration supplementary nib, element kind and configuration handler must not be nil".to_string(),
                )));
            }
            let handle = rt.alloc_aux("UICollectionViewSupplementaryRegistration");
            rt.wave2.collection_view_supplementary_registrations.insert(
                handle,
                CollectionViewSupplementaryRegistrationState {
                    supplementary_class: 0,
                    supplementary_nib,
                    element_kind,
                    configuration_handler: handler,
                },
            );
            DispatchValue::Object(handle)
        }
        ("UISceneConfiguration", "configurationWithName:sessionRole:") => {
            let handle = rt.alloc_aux("UISceneConfiguration");
            rt.wave2.scene_configurations.insert(
                handle,
                SceneConfigurationState {
                    name: text_arg(args, 0),
                    role: text_arg(args, 1),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIApplication", "sharedApplication") => DispatchValue::Object(APP_HANDLE),
        ("UIDevice", "currentDevice") => DispatchValue::Object(DEVICE_HANDLE),
        ("UIScreen", "mainScreen") => DispatchValue::Object(MAIN_SCREEN_HANDLE),
        ("UIScreen", "screens") => DispatchValue::Objects(vec![MAIN_SCREEN_HANDLE]),
        ("UIPasteboard", "generalPasteboard") => DispatchValue::Object(GENERAL_PASTEBOARD_HANDLE),
        ("UIAccelerometer", "sharedAccelerometer") => {
            rt.wave2
                .accelerometers
                .entry(ACCELEROMETER_HANDLE)
                .or_insert_with(AccelerometerState::default);
            DispatchValue::Object(ACCELEROMETER_HANDLE)
        }
        ("UIPasteboard", "pasteboardWithName:create:") => {
            let name = text_arg(args, 0);
            let existing = rt
                .wave2
                .pasteboards
                .iter()
                .find(|(_, p)| p.name == name)
                .map(|(h, _)| *h);
            match existing {
                Some(handle) => DispatchValue::Object(handle),
                None => {
                    if bool_arg(args, 1) {
                        let handle = rt.alloc_aux("UIPasteboard");
                        rt.wave2.pasteboards.insert(
                            handle,
                            PasteboardState {
                                name,
                                ..Default::default()
                            },
                        );
                        DispatchValue::Object(handle)
                    } else {
                        DispatchValue::Object(0)
                    }
                }
            }
        }
        ("UIPasteboard", "pasteboardWithUniqueName") => {
            let handle = rt.alloc_aux("UIPasteboard");
            rt.wave2.pasteboards.insert(
                handle,
                PasteboardState {
                    name: format!("unique-{handle}"),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIPasteboard", "removePasteboardWithName:") => {
            let name = text_arg(args, 0);
            rt.wave2.pasteboards.retain(|_, p| p.name != name);
            DispatchValue::Void
        }
        ("UITraitCollection", "currentTraitCollection") => DispatchValue::Object(current_traits(rt)),
        ("UITraitCollection", "systemTraitsAffectingColorAppearance") => {
            DispatchValue::Object(current_traits(rt))
        }
        ("UITraitCollection", "traitCollectionWithUserInterfaceStyle:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    style: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithHorizontalSizeClass:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    horizontal_size: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithVerticalSizeClass:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    vertical_size: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithDisplayScale:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    display_scale: float_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithUserInterfaceIdiom:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    idiom: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithLayoutDirection:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    layout_direction: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithPreferredContentSizeCategory:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    content_size_category: text_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithAccessibilityContrast:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    accessibility_contrast: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithLegibilityWeight:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    legibility_weight: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithUserInterfaceLevel:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    interface_level: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithForceTouchCapability:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    force_touch: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithDisplayGamut:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.wave2.trait_objects.insert(
                handle,
                TraitState {
                    display_gamut: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UITraitCollection", "traitCollectionWithTraitsFromCollections:") => {
            let handle = rt.alloc_aux("UITraitCollection");
            rt.setup_aux_state(handle, "UITraitCollection");
            let _ = trait_dispatch(rt, handle, "initWithTraitsFromCollections:", args);
            DispatchValue::Object(handle)
        }
        ("UIMenu", "menuWithTitle:children:") => {
            let handle = rt.alloc_aux("UIMenu");
            rt.setup_aux_state(handle, "UIMenu");
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.kind = 1;
                menu.title = text_arg(args, 0);
                menu.children = objects_arg(args, 1);
            }
            DispatchValue::Object(handle)
        }
        ("UIMenu", "menuWithTitle:image:identifier:options:children:") => {
            let handle = rt.alloc_aux("UIMenu");
            rt.setup_aux_state(handle, "UIMenu");
            let _ = menu_dispatch(rt, handle, "initWithTitle:image:identifier:options:children:", args);
            DispatchValue::Object(handle)
        }
        ("UIMenu", "menuWithChildren:") => {
            let handle = rt.alloc_aux("UIMenu");
            rt.setup_aux_state(handle, "UIMenu");
            if let Some(menu) = rt.wave2.menu_elements.get_mut(&handle) {
                menu.kind = 1;
                menu.children = objects_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        ("UIAction", "actionWithTitle:image:identifier:handler:") => {
            let handle = rt.alloc_aux("UIAction");
            rt.setup_aux_state(handle, "UIAction");
            let _ = menu_dispatch(rt, handle, "initWithTitle:image:identifier:handler:", args);
            DispatchValue::Object(handle)
        }
        ("UIAction", "actionWithHandler:") => {
            let handle = rt.alloc_aux("UIAction");
            rt.setup_aux_state(handle, "UIAction");
            if let Some(action) = rt.wave2.menu_elements.get_mut(&handle) {
                action.kind = 0;
                action.handler_block = object_arg(args, 0);
            }
            DispatchValue::Object(handle)
        }
        ("UICommand", "commandWithTitle:image:action:propertyList:") => {
            let handle = rt.alloc_aux("UICommand");
            rt.setup_aux_state(handle, "UICommand");
            let _ = menu_dispatch(rt, handle, "initWithTitle:image:action:propertyList:", args);
            DispatchValue::Object(handle)
        }
        ("UICommand", "commandWithTitle:action:") => {
            let handle = rt.alloc_aux("UICommand");
            rt.setup_aux_state(handle, "UICommand");
            if let Some(command) = rt.wave2.menu_elements.get_mut(&handle) {
                command.kind = 3;
                command.title = text_arg(args, 0);
                command.action = text_arg(args, 1);
            }
            DispatchValue::Object(handle)
        }
        ("UIKeyCommand", "keyCommandWithInput:modifierFlags:action:") => {
            let handle = rt.alloc_aux("UIKeyCommand");
            rt.setup_aux_state(handle, "UIKeyCommand");
            let _ = menu_dispatch(rt, handle, "initWithInput:modifierFlags:action:", args);
            DispatchValue::Object(handle)
        }
        ("UIKeyCommand", "keyCommandWithTitle:input:modifierFlags:action:") => {
            let handle = rt.alloc_aux("UIKeyCommand");
            rt.setup_aux_state(handle, "UIKeyCommand");
            let _ = menu_dispatch(rt, handle, "initWithTitle:input:modifierFlags:action:", args);
            DispatchValue::Object(handle)
        }
        ("UIDeferredMenuElement", "deferredMenuElementWithProvider:") => {
            let handle = rt.alloc_aux("UIDeferredMenuElement");
            rt.setup_aux_state(handle, "UIDeferredMenuElement");
            let _ = menu_dispatch(rt, handle, "initWithElementProvider:", args);
            DispatchValue::Object(handle)
        }
        ("UIContextMenuConfiguration", "configurationWithIdentifier:previewProvider:actionProvider:") => {
            let handle = rt.alloc_aux("UIContextMenuConfiguration");
            rt.setup_aux_state(handle, "UIContextMenuConfiguration");
            let _ = menu_dispatch(rt, handle, "initWithIdentifier:previewProvider:actionProvider:", args);
            DispatchValue::Object(handle)
        }
        ("NSLayoutConstraint", "constraintWithItem:attribute:relatedBy:toItem:attribute:multiplier:constant:") => {
            let handle = rt.alloc_aux("NSLayoutConstraint");
            rt.setup_aux_state(handle, "NSLayoutConstraint");
            let _ = constraint_dispatch(rt, handle, selector, args);
            DispatchValue::Object(handle)
        }
        ("NSLayoutConstraint", "activateConstraints:") => {
            for handle in objects_arg(args, 0) {
                set_constraint_active(rt, handle, true);
            }
            DispatchValue::Void
        }
        ("NSLayoutConstraint", "deactivateConstraints:") => {
            for handle in objects_arg(args, 0) {
                set_constraint_active(rt, handle, false);
            }
            DispatchValue::Void
        }
        ("NSLayoutConstraint", "constraintsWithVisualFormat:options:metrics:views:") => {
            let format = text_arg(args, 0);
            let views = objects_arg(args, 3);
            let names = texts_arg(args, 3);
            DispatchValue::Objects(parse_visual_format(rt, &format, &names, &views))
        }
        ("NSCollectionLayoutDimension", "absoluteDimension:") => {
            DispatchValue::Object(make_dimension(rt, 0, float_arg(args, 0)))
        }
        ("NSCollectionLayoutDimension", "fractionalWidthDimension:") => {
            DispatchValue::Object(make_dimension(rt, 1, float_arg(args, 0)))
        }
        ("NSCollectionLayoutDimension", "fractionalHeightDimension:") => {
            DispatchValue::Object(make_dimension(rt, 3, float_arg(args, 0)))
        }
        ("NSCollectionLayoutDimension", "estimatedDimension:") => {
            DispatchValue::Object(make_dimension(rt, 2, float_arg(args, 0)))
        }
        ("NSCollectionLayoutSize", "sizeWithWidthDimension:heightDimension:") => {
            DispatchValue::Object(make_size(rt, object_arg(args, 0), object_arg(args, 1)))
        }
        ("NSCollectionLayoutItem", "itemWithLayoutSize:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutItem");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Item {
                    size: object_arg(args, 0),
                    insets: (0.0, 0.0, 0.0, 0.0),
                    supplementary: Vec::new(),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutItem", "itemWithLayoutSize:supplementaryItems:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutItem");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Item {
                    size: object_arg(args, 0),
                    insets: (0.0, 0.0, 0.0, 0.0),
                    supplementary: objects_arg(args, 1),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutGroup", "horizontalGroupWithLayoutSize:subitems:")
        | ("NSCollectionLayoutGroup", "verticalGroupWithLayoutSize:subitems:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutGroup");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Group {
                    direction: i64::from(selector.starts_with("vertical")),
                    size: object_arg(args, 0),
                    items: objects_arg(args, 1),
                    count: 0,
                    spacing: 0,
                    insets: (0.0, 0.0, 0.0, 0.0),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutGroup", "horizontalGroupWithLayoutSize:repeatingSubitem:count:")
        | ("NSCollectionLayoutGroup", "verticalGroupWithLayoutSize:repeatingSubitem:count:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutGroup");
            let item = object_arg(args, 1);
            let count = int_arg(args, 2);
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Group {
                    direction: i64::from(selector.starts_with("vertical")),
                    size: object_arg(args, 0),
                    items: vec![item],
                    count,
                    spacing: 0,
                    insets: (0.0, 0.0, 0.0, 0.0),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutSection", "sectionWithGroup:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutSection");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Section {
                    group: object_arg(args, 0),
                    insets: (0.0, 0.0, 0.0, 0.0),
                    spacing: 0.0,
                    supplementary: Vec::new(),
                    decoration: Vec::new(),
                    orthogonal: 0,
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutSupplementaryItem", "supplementaryItemWithLayoutSize:elementKind:containerAnchor:")
        | ("NSCollectionLayoutSupplementaryItem", "supplementaryItemWithLayoutSize:elementKind:itemAnchor:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutSupplementaryItem");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Supplementary {
                    size: object_arg(args, 0),
                    kind: text_arg(args, 1),
                    alignment: 0,
                    offsets: (0.0, 0.0),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutAnchor", "layoutAnchorWithEdges:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutAnchor");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Anchor {
                    edges: int_arg(args, 0) as u64,
                    offset: (0.0, 0.0),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutAnchor", "layoutAnchorWithEdges:absoluteOffset:")
        | ("NSCollectionLayoutAnchor", "layoutAnchorWithEdges:fractionalOffset:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutAnchor");
            let point = point_arg(args, 1);
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Anchor {
                    edges: int_arg(args, 0) as u64,
                    offset: (point.x, point.y),
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutSpacing", "fixedSpacing:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutSpacing");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Spacing {
                    kind: 0,
                    value: float_arg(args, 0) as f32,
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutSpacing", "flexibleSpacing:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutSpacing");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::Spacing {
                    kind: 1,
                    value: float_arg(args, 0) as f32,
                },
            );
            DispatchValue::Object(handle)
        }
        ("NSCollectionLayoutEdgeSpacing", "edgeSpacingForLeading:top:trailing:bottom:") => {
            let handle = rt.alloc_aux("NSCollectionLayoutEdgeSpacing");
            rt.wave2.layout_objects.insert(
                handle,
                LayoutObjectState::EdgeSpacing {
                    leading: object_arg(args, 0),
                    top: object_arg(args, 1),
                    trailing: object_arg(args, 2),
                    bottom: object_arg(args, 3),
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIViewPropertyAnimator", "runningPropertyAnimatorWithDuration:delay:options:animations:completion:") => {
            let handle = rt.alloc_aux("UIViewPropertyAnimator");
            rt.setup_aux_state(handle, "UIViewPropertyAnimator");
            if let Some(animator) = rt.wave2.animators.get_mut(&handle) {
                animator.duration = float_arg(args, 0);
                animator.delay = float_arg(args, 1);
                let block = object_arg(args, 3);
                if block != 0 {
                    animator.animations.push(block);
                }
                let completion = object_arg(args, 4);
                if completion != 0 {
                    animator.completions.push(completion);
                }
            }
            let _ = animator_dispatch(rt, handle, "startAnimation", &[]);
            DispatchValue::Object(handle)
        }
        ("UIViewPropertyAnimator", "propertyAnimatorWithDuration:curve:animations:") => {
            let handle = rt.alloc_aux("UIViewPropertyAnimator");
            rt.setup_aux_state(handle, "UIViewPropertyAnimator");
            let _ = animator_dispatch(rt, handle, "initWithDuration:curve:animations:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPath") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithRect:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            let _ = bezier_dispatch(rt, handle, "initWithRect:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithOvalInRect:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            let _ = bezier_dispatch(rt, handle, "initWithOvalInRect:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithRoundedRect:cornerRadius:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            let _ = bezier_dispatch(rt, handle, "initWithRoundedRect:cornerRadius:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithRoundedRect:byRoundingCorners:cornerRadii:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            let _ = bezier_dispatch(rt, handle, "initWithRoundedRect:byRoundingCorners:cornerRadii:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithArcCenter:radius:startAngle:endAngle:clockwise:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            let _ = bezier_dispatch(rt, handle, "initWithArcCenter:radius:startAngle:endAngle:clockwise:", args);
            DispatchValue::Object(handle)
        }
        ("UIBezierPath", "bezierPathWithCGPath:") => {
            let handle = rt.alloc_aux("UIBezierPath");
            rt.setup_aux_state(handle, "UIBezierPath");
            DispatchValue::Object(handle)
        }
        ("UIBlurEffect", "effectWithStyle:") => {
            let handle = rt.alloc_aux("UIBlurEffect");
            rt.wave2.effects.insert(
                handle,
                EffectState {
                    kind: 0,
                    style: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIVibrancyEffect", "effectForBlurEffect:") => {
            let blur = object_arg(args, 0);
            let style = rt.wave2.effects.get(&blur).map(|e| e.style).unwrap_or(0);
            let handle = rt.alloc_aux("UIVibrancyEffect");
            rt.wave2.effects.insert(
                handle,
                EffectState {
                    kind: 1,
                    style,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIVibrancyEffect", "effectForBlurEffect:style:") => {
            let blur = object_arg(args, 0);
            let style = rt.wave2.effects.get(&blur).map(|e| e.style).unwrap_or(0);
            let handle = rt.alloc_aux("UIVibrancyEffect");
            rt.wave2.effects.insert(
                handle,
                EffectState {
                    kind: 1,
                    style,
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIGlassEffect", "effectWithStyle:") => {
            let handle = rt.alloc_aux("UIGlassEffect");
            rt.wave2.effects.insert(
                handle,
                EffectState {
                    kind: 2,
                    style: int_arg(args, 0),
                    ..Default::default()
                },
            );
            DispatchValue::Object(handle)
        }
        ("UIColorEffect", "effectWithColor:") => {
            let handle = rt.alloc_aux("UIColorEffect");
            rt.setup_aux_state(handle, "UIColorEffect");
            let _ = color_effect_dispatch(rt, handle, "initWithColor:", args);
            DispatchValue::Object(handle)
        }
        ("UICommandAlternate", "alternateWithTitle:action:modifierFlags:") => {
            let handle = rt.alloc_aux("UICommandAlternate");
            rt.setup_aux_state(handle, "UICommandAlternate");
            match command_alternate_dispatch(rt, handle, "initWithTitle:action:modifierFlags:", args) {
                Some(Ok(_)) => DispatchValue::Object(handle),
                Some(Err(e)) => return Some(Err(e)),
                None => DispatchValue::Object(0),
            }
        }
        ("UIContentUnavailableConfiguration", "emptyConfiguration")
        | ("UIContentUnavailableConfiguration", "loadingConfiguration")
        | ("UIContentUnavailableConfiguration", "searchConfiguration") => {
            let handle = rt.alloc_aux("UIContentUnavailableConfiguration");
            rt.setup_aux_state(handle, "UIContentUnavailableConfiguration");
            let kind = selector.trim_end_matches("Configuration").to_string();
            rt.wave2
                .content_unavailable_configurations
                .entry(handle)
                .or_default()
                .kind = kind;
            DispatchValue::Object(handle)
        }
        ("UIPrintInteractionController", "sharedPrintController") => {
            let handle = rt.alloc_object("UIPrintInteractionController").unwrap_or(0);
            DispatchValue::Object(handle)
        }
        ("UIPrintInteractionController", "isPrintingAvailable") => dv_int(1),
        ("UIPrintInfo", "printInfo") => {
            let handle = rt.alloc_aux("UIPrintInfo");
            rt.setup_aux_state(handle, "UIPrintInfo");
            DispatchValue::Object(handle)
        }
        ("UIDocumentInteractionController", "interactionControllerWithURL:") => {
            let handle = rt.alloc_object("UIDocumentInteractionController").unwrap_or(0);
            let _ = doc_interaction_dispatch(rt, handle, "initWithURL:", args);
            DispatchValue::Object(handle)
        }
        ("UIReferenceLibraryViewController", "dictionaryHasDefinitionForTerm:") => dv_int(0),
        ("UIFocusSystem", "focusSystemForEnvironment:") => {
            let handle = rt.alloc_aux("UIFocusSystem");
            DispatchValue::Object(handle)
        }
        ("UIGraphicsImageRendererFormat", "defaultFormat") => {
            DispatchValue::Object(rt.alloc_aux("UIGraphicsImageRendererFormat"))
        }
        ("UIGraphicsImageRendererFormat", "formatForTraitCollection:") => {
            DispatchValue::Object(rt.alloc_aux("UIGraphicsImageRendererFormat"))
        }
        ("UIGraphicsPDFRendererFormat", "defaultFormat") => {
            DispatchValue::Object(rt.alloc_aux("UIGraphicsPDFRendererFormat"))
        }
        ("UIGraphicsPDFRendererFormat", "formatForTraitCollection:") => {
            DispatchValue::Object(rt.alloc_aux("UIGraphicsPDFRendererFormat"))
        }
        _ => return None,
    };
    Some(Ok(result))
}

/// A Visual Format Language subset: "H:|-8-[a(==50)]-8-[b]-|"
/// and "V:" forms with superview edges, spacings, and size
/// predicates. Relations >= and <= map to the constraint
/// relations; priorities in parentheses are ignored.
fn parse_visual_format(rt: &mut UIKitRuntime, format: &str, names: &[String], views: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    let horizontal = !format.starts_with("V:");
    let body = format.trim_start_matches("H:").trim_start_matches("V:");
    let view_for = |name: &str| -> Option<ViewId> {
        names
            .iter()
            .position(|n| n == name)
            .and_then(|i| views.get(i).copied())
            .map(|v| ViewId(v as u32))
    };
    // Tokenize: |, -N-, [name(pred)], -.
    #[derive(Debug, Clone)]
    enum Token {
        Edge,
        Space(f64),
        View(String, Option<(i64, f64)>),
    }
    let mut tokens: Vec<Token> = Vec::new();
    let chars: Vec<char> = body.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '|' => {
                tokens.push(Token::Edge);
                i += 1;
            }
            '-' => {
                i += 1;
                let mut number = String::new();
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    number.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() && chars[i] == '-' {
                    i += 1;
                }
                tokens.push(Token::Space(number.parse().unwrap_or(8.0)));
            }
            '[' => {
                i += 1;
                let mut name = String::new();
                while i < chars.len() && chars[i] != ']' && chars[i] != '(' {
                    name.push(chars[i]);
                    i += 1;
                }
                let mut predicate = None;
                if i < chars.len() && chars[i] == '(' {
                    i += 1;
                    let mut inner = String::new();
                    while i < chars.len() && chars[i] != ')' {
                        inner.push(chars[i]);
                        i += 1;
                    }
                    i += 1;
                    let relation = if inner.starts_with(">=") {
                        1
                    } else if inner.starts_with("<=") {
                        -1
                    } else {
                        0
                    };
                    let digits: String = inner
                        .chars()
                        .filter(|c| c.is_ascii_digit() || *c == '.')
                        .collect();
                    if let Ok(value) = digits.parse::<f64>() {
                        predicate = Some((relation, value));
                    }
                }
                while i < chars.len() && chars[i] != ']' {
                    i += 1;
                }
                i += 1;
                tokens.push(Token::View(name, predicate));
            }
            _ => {
                i += 1;
            }
        }
    }
    let (leading, trailing, size_attr) = if horizontal {
        (1, 2, 7)
    } else {
        (3, 4, 8)
    };
    let mut previous: Option<ViewId> = None;
    let mut pending_space = 0.0f64;
    let mut leading_edge = false;
    for token in tokens {
        match token {
            Token::Edge => {
                if let Some(view) = previous {
                    // view.trailing == superview.trailing - space
                    if let Some(superview) = rt.views.get(&view).and_then(|v| v.superview) {
                        let constraint = make_constraint(
                            rt,
                            AnchorState {
                                owner: AnchorOwner::View(view),
                                attribute: trailing,
                            },
                            0,
                            Some(AnchorState {
                                owner: AnchorOwner::View(superview),
                                attribute: trailing,
                            }),
                            1.0,
                            -pending_space,
                        );
                        out.push(constraint);
                    }
                } else {
                    leading_edge = true;
                }
                pending_space = 0.0;
            }
            Token::Space(space) => {
                pending_space = space;
            }
            Token::View(name, predicate) => {
                let Some(view) = view_for(&name) else {
                    continue;
                };
                if leading_edge {
                    if let Some(superview) = rt.views.get(&view).and_then(|v| v.superview) {
                        let constraint = make_constraint(
                            rt,
                            AnchorState {
                                owner: AnchorOwner::View(view),
                                attribute: leading,
                            },
                            0,
                            Some(AnchorState {
                                owner: AnchorOwner::View(superview),
                                attribute: leading,
                            }),
                            1.0,
                            pending_space,
                        );
                        out.push(constraint);
                    }
                    leading_edge = false;
                } else if let Some(previous) = previous {
                    let constraint = make_constraint(
                        rt,
                        AnchorState {
                            owner: AnchorOwner::View(view),
                            attribute: leading,
                        },
                        0,
                        Some(AnchorState {
                            owner: AnchorOwner::View(previous),
                            attribute: trailing,
                        }),
                        1.0,
                        pending_space,
                    );
                    out.push(constraint);
                }
                if let Some((relation, value)) = predicate {
                    let constraint = make_constraint(
                        rt,
                        AnchorState {
                            owner: AnchorOwner::View(view),
                            attribute: size_attr,
                        },
                        relation,
                        None,
                        1.0,
                        value,
                    );
                    out.push(constraint);
                }
                previous = Some(view);
                pending_space = 0.0;
            }
        }
    }
    out
}

/// Gate widenings whose superclass
/// has its own dispatch (list cell
/// is a collection cell, transition
/// layout is a layout): try their
/// selectors before the superclass
/// modules, fall through on None so
/// inherited selectors still work.
pub fn widened_dispatch(rt: &mut UIKitRuntime, selector: &str, object: u64, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    if rt.wave2.collection_view_list_cells.contains_key(&object) {
        if let Some(result) = collection_view_list_cell_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.collection_view_transition_layouts.contains_key(&object) {
        if let Some(result) = collection_view_transition_layout_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.collision_behaviors.contains_key(&object) {
        if let Some(result) = collision_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.color_effects.contains_key(&object) {
        if let Some(result) = color_effect_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    // Color picker is a view controller: containers
    // dispatch intercepts delegate/setDelegate:, so
    // route picker selectors first, fall through on
    // inherited selectors.
    if rt.wave2.color_picker_view_controllers.contains_key(&object) {
        if let Some(result) = color_picker_view_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.gravity_behaviors.contains_key(&object) {
        if let Some(result) = gravity_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.push_behaviors.contains_key(&object) {
        if let Some(result) = push_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    // Color well is a control: route its selectors
    // before controls/containers title handling,
    // fall through on inherited selectors.
    if rt.wave2.color_wells.contains_key(&object) {
        if let Some(result) = color_well_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.command_alternates.contains_key(&object) {
        if let Some(result) = command_alternate_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.content_unavailable_button_properties.contains_key(&object) {
        if let Some(result) = content_unavailable_button_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.content_unavailable_configurations.contains_key(&object) {
        if let Some(result) = content_unavailable_configuration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.content_unavailable_configuration_states.contains_key(&object) {
        if let Some(result) = content_unavailable_configuration_state_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.content_unavailable_image_properties.contains_key(&object) {
        if let Some(result) = content_unavailable_image_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.content_unavailable_text_properties.contains_key(&object) {
        if let Some(result) = content_unavailable_text_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.context_menu_interactions.contains_key(&object) {
        if let Some(result) = context_menu_interaction_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.context_menu_systems.contains_key(&object) {
        if let Some(result) = context_menu_system_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.contextual_actions.contains_key(&object) {
        if let Some(result) = contextual_action_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.conversation_contexts.contains_key(&object) {
        if let Some(result) = conversation_context_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.corner_configurations.contains_key(&object) {
        if let Some(result) = corner_configuration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.corner_radii.contains_key(&object) {
        if let Some(result) = corner_radius_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.document_properties.contains_key(&object) {
        if let Some(result) = document_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.document_view_controllers.contains_key(&object) {
        if let Some(result) = document_view_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.drag_previews.contains_key(&object) {
        if let Some(result) = drag_preview_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.drag_preview_parameters.contains_key(&object) {
        if let Some(result) = drag_preview_parameters_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.drag_preview_targets.contains_key(&object) {
        if let Some(result) = drag_preview_target_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.dynamic_animators.contains_key(&object) {
        if let Some(result) = dynamic_animator_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.dynamic_item_behaviors.contains_key(&object) {
        if let Some(result) = dynamic_item_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.dynamic_item_groups.contains_key(&object) {
        if let Some(result) = dynamic_item_group_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.edit_menu_configurations.contains_key(&object) {
        if let Some(result) = edit_menu_configuration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.event_attributions.contains_key(&object) {
        if let Some(result) = event_attribution_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.field_behaviors.contains_key(&object) {
        if let Some(result) = field_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.focus_halo_effects.contains_key(&object) {
        if let Some(result) = focus_effect_dispatch(rt, object, selector, args, true) {
            return Some(result);
        }
    }
    if rt.wave2.focus_effects.contains_key(&object) {
        if let Some(result) = focus_effect_dispatch(rt, object, selector, args, false) {
            return Some(result);
        }
    }
    if rt.wave2.focus_movement_hints.contains_key(&object) {
        if let Some(result) = focus_movement_hint_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.hinges.contains_key(&object) {
        if let Some(result) = hinge_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.hover_automatic_effects.contains_key(&object) {
        if let Some(result) = hover_effect_dispatch(rt, object, selector, args, 0) {
            return Some(result);
        }
    }
    if rt.wave2.hover_highlight_effects.contains_key(&object) {
        if let Some(result) = hover_effect_dispatch(rt, object, selector, args, 1) {
            return Some(result);
        }
    }
    if rt.wave2.hover_lift_effects.contains_key(&object) {
        if let Some(result) = hover_effect_dispatch(rt, object, selector, args, 2) {
            return Some(result);
        }
    }
    if rt.wave2.hover_styles.contains_key(&object) {
        if let Some(result) = hover_style_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.hover_effect_layers.contains_key(&object) {
        if let Some(result) = hover_effect_layer_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pencil_hover_poses.contains_key(&object) {
        if let Some(result) = pencil_hover_pose_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.focus_guides.contains_key(&object) {
        if let Some(result) = focus_guide_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pointer_hover_effects.contains_key(&object) {
        if let Some(result) = pointer_hover_effect_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pointer_highlight_effects.contains_key(&object) {
        if let Some(result) = pointer_highlight_effect_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pointer_lift_effects.contains_key(&object) {
        if let Some(result) = pointer_lift_effect_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pointer_shapes.contains_key(&object) {
        if let Some(result) = pointer_shape_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.pointer_styles.contains_key(&object) {
        if let Some(result) = pointer_style_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.popover_background_views.contains_key(&object) {
        if let Some(result) = popover_background_view_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.popover_controllers.contains_key(&object) {
        if let Some(result) = popover_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.presses_events.contains_key(&object) {
        if let Some(result) = presses_event_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.preview_actions.contains_key(&object) {
        if let Some(result) = preview_action_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.preview_action_groups.contains_key(&object) {
        if let Some(result) = preview_action_group_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.preview_interactions.contains_key(&object) {
        if let Some(result) = preview_interaction_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.print_page_renderers.contains_key(&object) {
        if let Some(result) = print_page_renderer_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.print_papers.contains_key(&object) {
        if let Some(result) = print_paper_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.print_service_extensions.contains_key(&object) {
        if let Some(result) = print_service_extension_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.printers.contains_key(&object) {
        if let Some(result) = printer_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.printer_destinations.contains_key(&object) {
        if let Some(result) = printer_destination_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.printer_picker_controllers.contains_key(&object) {
        if let Some(result) = printer_picker_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.regions.contains_key(&object) {
        if let Some(result) = region_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.resolved_shapes.contains_key(&object) {
        if let Some(result) = resolved_shape_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_accessories.contains_key(&object) {
        if let Some(result) = scene_accessory_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_accessory_registrations.contains_key(&object) {
        if let Some(result) = scene_accessory_registration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_activation_request_options.contains_key(&object) {
        if let Some(result) = scene_activation_options_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_closure_confirmations.contains_key(&object) {
        if let Some(result) = scene_closure_confirmation_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_destruction_conditions.contains_key(&object) {
        if let Some(result) = scene_destruction_condition_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_destruction_request_options.contains_key(&object) {
        if let Some(result) = scene_destruction_request_options_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_open_external_url_options.contains_key(&object) {
        if let Some(result) = scene_open_external_url_options_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_open_url_options.contains_key(&object) {
        if let Some(result) = scene_open_url_options_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_size_restrictions.contains_key(&object) {
        if let Some(result) = scene_size_restrictions_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scene_windowing_behaviors.contains_key(&object) {
        if let Some(result) = scene_windowing_behaviors_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.screenshot_services.contains_key(&object) {
        if let Some(result) = screenshot_service_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scribble_interactions.contains_key(&object) {
        if let Some(result) = scribble_interaction_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scroll_edge_effects.contains_key(&object) {
        if let Some(result) = scroll_edge_effect_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.scroll_edge_element_container_interactions.contains_key(&object) {
        if let Some(result) = scroll_edge_element_container_interaction_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_container_view_controllers.contains_key(&object) {
        if let Some(result) = search_container_view_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_display_controllers.contains_key(&object) {
        if let Some(result) = search_display_controller_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_suggestion_items.contains_key(&object) {
        if let Some(result) = search_suggestion_item_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_tabs.contains_key(&object) {
        if let Some(result) = search_tab_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_text_fields.contains_key(&object) {
        if let Some(result) = search_text_field_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.search_tokens.contains_key(&object) {
        if let Some(result) = search_token_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.shadow_properties.contains_key(&object) {
        if let Some(result) = shadow_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.shapes.contains_key(&object) {
        if let Some(result) = shape_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.shape_resolution_contexts.contains_key(&object) {
        if let Some(result) = shape_resolution_context_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.slider_ticks.contains_key(&object) {
        if let Some(result) = slider_tick_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.slider_track_configurations.contains_key(&object) {
        if let Some(result) = slider_track_configuration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.smart_reply_suggestions.contains_key(&object) {
        if let Some(result) = smart_reply_suggestion_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.snap_behaviors.contains_key(&object) {
        if let Some(result) = snap_behavior_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.split_arrangements.contains_key(&object) {
        if let Some(result) = split_arrangement_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.split_arrangement_dimensions.contains_key(&object) {
        if let Some(result) = split_arrangement_dimension_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.split_arrangement_dimension_ranges.contains_key(&object) {
        if let Some(result) = split_arrangement_dimension_range_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.split_arrangement_view_properties.contains_key(&object) {
        if let Some(result) = split_arrangement_view_properties_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.spring_loaded_interactions.contains_key(&object) {
        if let Some(result) = spring_loaded_interaction_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.standard_text_cursor_views.contains_key(&object) {
        if let Some(result) = standard_text_cursor_view_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.status_bar_managers.contains_key(&object) {
        if let Some(result) = status_bar_manager_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.storyboard_popover_segue.contains_key(&object) {
        if let Some(result) = storyboard_popover_segue_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.storyboard_unwind_segue_sources.contains_key(&object) {
        if let Some(result) = storyboard_unwind_segue_source_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.swipe_actions_configurations.contains_key(&object) {
        if let Some(result) = swipe_actions_configuration_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.symbol_content_transitions.contains_key(&object) {
        if let Some(result) = symbol_content_transition_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.symbol_effect_completion_contexts.contains_key(&object) {
        if let Some(result) = symbol_effect_completion_context_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.tab_accessories.contains_key(&object) {
        if let Some(result) = tab_accessory_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.tab_groups.contains_key(&object) {
        if let Some(result) = tab_group_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    if rt.wave2.tab_sidebar_items.contains_key(&object) {
        if let Some(result) = tab_sidebar_item_dispatch(rt, object, selector, args) {
            return Some(result);
        }
    }
    None
}

pub fn dispatch_value(rt: &mut UIKitRuntime, class_name: &str, selector: &str, object: u64, args: &[DispatchArg]) -> Option<Result<DispatchValue, UIKitError>> {
    if object == APP_HANDLE {
        return app_dispatch(rt, selector, args);
    }
    if object == DEVICE_HANDLE {
        return device_dispatch(rt, selector, args);
    }
    if object == MAIN_SCREEN_HANDLE {
        return screen_dispatch(rt, selector, args);
    }
    if rt.wave2.trait_objects.contains_key(&object) {
        return trait_dispatch(rt, object, selector, args);
    }
    if object == GENERAL_PASTEBOARD_HANDLE || rt.wave2.pasteboards.contains_key(&object) {
        return pasteboard_dispatch(rt, object, selector, args);
    }
    // Guest subclass instances (SwiftUI gesture recognizers)
    // have no host aux_class entry; the walk class reaching
    // UIGestureRecognizer is enough to route host gesture
    // state keyed by the guest address handle.
    if rt.class_inherits(class_name, "UIGestureRecognizer")
        || (rt.wave2.gesture_ext.contains_key(&gesture_key(object))
            && rt.wave2.aux_class.get(&object).map(|c| rt.class_inherits(c, "UIGestureRecognizer")).unwrap_or(false))
    {
        return gesture_dispatch(rt, object, selector, args);
    }
    if rt.wave2.menu_elements.contains_key(&object) {
        return menu_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scenes.contains_key(&object)
        || rt.wave2.scenes.values().any(|s| s.session == object)
        || rt
            .wave2
            .aux_class
            .get(&object)
            .map(|c| c == "UISceneSession")
            .unwrap_or(false)
    {
        return scene_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_configurations.contains_key(&object)
        || rt.wave2.aux_class.get(&object).map(|c| c == "UISceneConfiguration").unwrap_or(false)
    {
        return scene_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.connection_options.contains(&object)
        || rt.wave2.aux_class.get(&object).map(|c| c == "UISceneConnectionOptions").unwrap_or(false)
    {
        return connection_options_dispatch(rt, object, selector, args);
    }
    if rt.wave2.coordinate_spaces.contains_key(&object) {
        return space_dispatch(rt, object, selector, args);
    }
    if rt.wave2.anchors.contains_key(&object) {
        return anchor_dispatch(rt, object, selector, args);
    }
    if rt.wave2.constraints.contains_key(&object) {
        return constraint_dispatch(rt, object, selector, args);
    }
    if rt.wave2.guides.contains_key(&object) {
        return guide_dispatch(rt, object, selector, args);
    }
    if rt.wave2.layout_objects.contains_key(&object) {
        return layout_object_dispatch(rt, object, selector, args);
    }
    if rt.wave2.animators.contains_key(&object) {
        return animator_dispatch(rt, object, selector, args);
    }
    if rt.wave2.paths.contains_key(&object) {
        return bezier_dispatch(rt, object, selector, args);
    }
    if rt.wave2.renderers.contains_key(&object) {
        return renderer_dispatch(rt, object, selector, args);
    }
    if rt.wave2.canvas_feedback_generators.contains_key(&object) {
        return canvas_feedback_generator_dispatch(rt, object, selector, args);
    }
    if rt.wave2.cell_accessories.contains_key(&object) {
        return cell_accessory_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_layout_list_configurations.contains_key(&object) {
        return collection_layout_list_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.orthogonal_scrolling_properties.contains_key(&object) {
        return orthogonal_scrolling_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_cell_registrations.contains_key(&object) {
        return collection_view_cell_registration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.compositional_layout_configurations.contains_key(&object) {
        return compositional_layout_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.diffable_data_sources.contains_key(&object) {
        return diffable_data_source_dispatch(rt, object, selector, args, false);
    }
    if rt.wave2.diffable_data_source_references.contains_key(&object) {
        return diffable_data_source_dispatch(rt, object, selector, args, true);
    }
    if rt.wave2.diffable_reordering_handlers.contains_key(&object) {
        return diffable_handlers_dispatch(rt, object, selector, args, false);
    }
    if rt.wave2.diffable_section_snapshot_handlers.contains_key(&object) {
        return diffable_handlers_dispatch(rt, object, selector, args, true);
    }
    if rt.wave2.collection_view_drop_proposals.contains_key(&object) {
        return collection_view_drop_proposal_dispatch(rt, object, selector, args);
    }
    if rt.wave2.flow_layout_invalidation_contexts.contains_key(&object) {
        return flow_layout_invalidation_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_focus_update_contexts.contains_key(&object) {
        return collection_view_focus_update_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_list_cells.contains_key(&object) {
        return collection_view_list_cell_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_transition_layouts.contains_key(&object) {
        return collection_view_transition_layout_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collision_behaviors.contains_key(&object) {
        return collision_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.color_effects.contains_key(&object) {
        return color_effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.color_picker_view_controllers.contains_key(&object) {
        return color_picker_view_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.gravity_behaviors.contains_key(&object) {
        return gravity_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.push_behaviors.contains_key(&object) {
        return push_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.color_wells.contains_key(&object) {
        return color_well_dispatch(rt, object, selector, args);
    }
    if rt.wave2.command_alternates.contains_key(&object) {
        return command_alternate_dispatch(rt, object, selector, args);
    }
    if rt.wave2.content_unavailable_button_properties.contains_key(&object) {
        return content_unavailable_button_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.content_unavailable_configurations.contains_key(&object) {
        return content_unavailable_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.content_unavailable_configuration_states.contains_key(&object) {
        return content_unavailable_configuration_state_dispatch(rt, object, selector, args);
    }
    if rt.wave2.content_unavailable_image_properties.contains_key(&object) {
        return content_unavailable_image_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.content_unavailable_text_properties.contains_key(&object) {
        return content_unavailable_text_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.context_menu_interactions.contains_key(&object) {
        return context_menu_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.context_menu_systems.contains_key(&object) {
        return context_menu_system_dispatch(rt, object, selector, args);
    }
    if rt.wave2.contextual_actions.contains_key(&object) {
        return contextual_action_dispatch(rt, object, selector, args);
    }
    if rt.wave2.conversation_contexts.contains_key(&object) {
        return conversation_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.corner_configurations.contains_key(&object) {
        return corner_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.corner_radii.contains_key(&object) {
        return corner_radius_dispatch(rt, object, selector, args);
    }
    if rt.wave2.document_properties.contains_key(&object) {
        return document_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.document_view_controllers.contains_key(&object) {
        return document_view_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.drag_previews.contains_key(&object) {
        return drag_preview_dispatch(rt, object, selector, args);
    }
    if rt.wave2.drag_preview_parameters.contains_key(&object) {
        return drag_preview_parameters_dispatch(rt, object, selector, args);
    }
    if rt.wave2.drag_preview_targets.contains_key(&object) {
        return drag_preview_target_dispatch(rt, object, selector, args);
    }
    if rt.wave2.dynamic_animators.contains_key(&object) {
        return dynamic_animator_dispatch(rt, object, selector, args);
    }
    if rt.wave2.dynamic_item_behaviors.contains_key(&object) {
        return dynamic_item_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.dynamic_item_groups.contains_key(&object) {
        return dynamic_item_group_dispatch(rt, object, selector, args);
    }
    if rt.wave2.edit_menu_configurations.contains_key(&object) {
        return edit_menu_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.event_attributions.contains_key(&object) {
        return event_attribution_dispatch(rt, object, selector, args);
    }
    if rt.wave2.field_behaviors.contains_key(&object) {
        return field_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.focus_halo_effects.contains_key(&object) {
        return focus_effect_dispatch(rt, object, selector, args, true);
    }
    if rt.wave2.focus_effects.contains_key(&object) {
        return focus_effect_dispatch(rt, object, selector, args, false);
    }
    if rt.wave2.focus_movement_hints.contains_key(&object) {
        return focus_movement_hint_dispatch(rt, object, selector, args);
    }
    if rt.wave2.hinges.contains_key(&object) {
        return hinge_dispatch(rt, object, selector, args);
    }
    if rt.wave2.hover_automatic_effects.contains_key(&object) {
        return hover_effect_dispatch(rt, object, selector, args, 0);
    }
    if rt.wave2.hover_highlight_effects.contains_key(&object) {
        return hover_effect_dispatch(rt, object, selector, args, 1);
    }
    if rt.wave2.hover_lift_effects.contains_key(&object) {
        return hover_effect_dispatch(rt, object, selector, args, 2);
    }
    if rt.wave2.hover_styles.contains_key(&object) {
        return hover_style_dispatch(rt, object, selector, args);
    }
    if rt.wave2.hover_effect_layers.contains_key(&object) {
        return hover_effect_layer_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pencil_hover_poses.contains_key(&object) {
        return pencil_hover_pose_dispatch(rt, object, selector, args);
    }
    if rt.wave2.focus_guides.contains_key(&object) {
        return focus_guide_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pointer_hover_effects.contains_key(&object) {
        return pointer_hover_effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pointer_highlight_effects.contains_key(&object) {
        return pointer_highlight_effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pointer_lift_effects.contains_key(&object) {
        return pointer_lift_effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pointer_shapes.contains_key(&object) {
        return pointer_shape_dispatch(rt, object, selector, args);
    }
    if rt.wave2.pointer_styles.contains_key(&object) {
        return pointer_style_dispatch(rt, object, selector, args);
    }
    if rt.wave2.popover_background_views.contains_key(&object) {
        return popover_background_view_dispatch(rt, object, selector, args);
    }
    if rt.wave2.popover_controllers.contains_key(&object) {
        return popover_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.presses_events.contains_key(&object) {
        return presses_event_dispatch(rt, object, selector, args);
    }
    if rt.wave2.preview_actions.contains_key(&object) {
        return preview_action_dispatch(rt, object, selector, args);
    }
    if rt.wave2.preview_action_groups.contains_key(&object) {
        return preview_action_group_dispatch(rt, object, selector, args);
    }
    if rt.wave2.preview_interactions.contains_key(&object) {
        return preview_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.print_page_renderers.contains_key(&object) {
        return print_page_renderer_dispatch(rt, object, selector, args);
    }
    if rt.wave2.print_papers.contains_key(&object) {
        return print_paper_dispatch(rt, object, selector, args);
    }
    if rt.wave2.print_service_extensions.contains_key(&object) {
        return print_service_extension_dispatch(rt, object, selector, args);
    }
    if rt.wave2.printers.contains_key(&object) {
        return printer_dispatch(rt, object, selector, args);
    }
    if rt.wave2.printer_destinations.contains_key(&object) {
        return printer_destination_dispatch(rt, object, selector, args);
    }
    if rt.wave2.printer_picker_controllers.contains_key(&object) {
        return printer_picker_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.regions.contains_key(&object) {
        return region_dispatch(rt, object, selector, args);
    }
    if rt.wave2.resolved_shapes.contains_key(&object) {
        return resolved_shape_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_accessories.contains_key(&object) {
        return scene_accessory_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_accessory_registrations.contains_key(&object) {
        return scene_accessory_registration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_activation_request_options.contains_key(&object) {
        return scene_activation_options_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_closure_confirmations.contains_key(&object) {
        return scene_closure_confirmation_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_destruction_conditions.contains_key(&object) {
        return scene_destruction_condition_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_destruction_request_options.contains_key(&object) {
        return scene_destruction_request_options_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_open_external_url_options.contains_key(&object) {
        return scene_open_external_url_options_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_open_url_options.contains_key(&object) {
        return scene_open_url_options_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_size_restrictions.contains_key(&object) {
        return scene_size_restrictions_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scene_windowing_behaviors.contains_key(&object) {
        return scene_windowing_behaviors_dispatch(rt, object, selector, args);
    }
    if rt.wave2.screenshot_services.contains_key(&object) {
        return screenshot_service_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scribble_interactions.contains_key(&object) {
        return scribble_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scroll_edge_effects.contains_key(&object) {
        return scroll_edge_effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.scroll_edge_element_container_interactions.contains_key(&object) {
        return scroll_edge_element_container_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_container_view_controllers.contains_key(&object) {
        return search_container_view_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_display_controllers.contains_key(&object) {
        return search_display_controller_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_suggestion_items.contains_key(&object) {
        return search_suggestion_item_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_tabs.contains_key(&object) {
        return search_tab_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_text_fields.contains_key(&object) {
        return search_text_field_dispatch(rt, object, selector, args);
    }
    if rt.wave2.search_tokens.contains_key(&object) {
        return search_token_dispatch(rt, object, selector, args);
    }
    if rt.wave2.shadow_properties.contains_key(&object) {
        return shadow_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.shapes.contains_key(&object) {
        return shape_dispatch(rt, object, selector, args);
    }
    if rt.wave2.shape_resolution_contexts.contains_key(&object) {
        return shape_resolution_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.slider_ticks.contains_key(&object) {
        return slider_tick_dispatch(rt, object, selector, args);
    }
    if rt.wave2.slider_track_configurations.contains_key(&object) {
        return slider_track_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.smart_reply_suggestions.contains_key(&object) {
        return smart_reply_suggestion_dispatch(rt, object, selector, args);
    }
    if rt.wave2.snap_behaviors.contains_key(&object) {
        return snap_behavior_dispatch(rt, object, selector, args);
    }
    if rt.wave2.split_arrangements.contains_key(&object) {
        return split_arrangement_dispatch(rt, object, selector, args);
    }
    if rt.wave2.split_arrangement_dimensions.contains_key(&object) {
        return split_arrangement_dimension_dispatch(rt, object, selector, args);
    }
    if rt.wave2.split_arrangement_dimension_ranges.contains_key(&object) {
        return split_arrangement_dimension_range_dispatch(rt, object, selector, args);
    }
    if rt.wave2.split_arrangement_view_properties.contains_key(&object) {
        return split_arrangement_view_properties_dispatch(rt, object, selector, args);
    }
    if rt.wave2.spring_loaded_interactions.contains_key(&object) {
        return spring_loaded_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.standard_text_cursor_views.contains_key(&object) {
        return standard_text_cursor_view_dispatch(rt, object, selector, args);
    }
    if rt.wave2.status_bar_managers.contains_key(&object) {
        return status_bar_manager_dispatch(rt, object, selector, args);
    }
    if rt.wave2.storyboard_popover_segue.contains_key(&object) {
        return storyboard_popover_segue_dispatch(rt, object, selector, args);
    }
    if rt.wave2.storyboard_unwind_segue_sources.contains_key(&object) {
        return storyboard_unwind_segue_source_dispatch(rt, object, selector, args);
    }
    if rt.wave2.swipe_actions_configurations.contains_key(&object) {
        return swipe_actions_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.symbol_content_transitions.contains_key(&object) {
        return symbol_content_transition_dispatch(rt, object, selector, args);
    }
    if rt.wave2.symbol_effect_completion_contexts.contains_key(&object) {
        return symbol_effect_completion_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.tab_accessories.contains_key(&object) {
        return tab_accessory_dispatch(rt, object, selector, args);
    }
    if rt.wave2.tab_groups.contains_key(&object) {
        return tab_group_dispatch(rt, object, selector, args);
    }
    if rt.wave2.tab_sidebar_items.contains_key(&object) {
        return tab_sidebar_item_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_drop_placeholders.contains_key(&object) {
        return collection_view_drop_placeholder_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_update_items.contains_key(&object) {
        return collection_view_update_item_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_placeholders.contains_key(&object) {
        return collection_view_placeholder_dispatch(rt, object, selector, args);
    }
    if rt.wave2.collection_view_supplementary_registrations.contains_key(&object) {
        return collection_view_supplementary_registration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.feedback.contains_key(&object) {
        return feedback_dispatch(rt, object, selector, args);
    }
    if rt.wave2.effects.contains_key(&object) {
        return effect_dispatch(rt, object, selector, args);
    }
    if rt.wave2.motion_effects.contains_key(&object) {
        return motion_dispatch(rt, object, selector, args);
    }
    if rt.wave2.activity_objects.contains_key(&object) {
        return activity_object_dispatch(rt, object, selector, args);
    }
    if rt.wave2.cubic_timings.contains_key(&object) {
        return cubic_timing_dispatch(rt, object, selector, args);
    }
    if rt.wave2.spring_timings.contains_key(&object) {
        return spring_timing_dispatch(rt, object, selector, args);
    }
    if rt.wave2.accelerations.contains_key(&object) {
        return acceleration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.accelerometers.contains_key(&object) {
        return accelerometer_dispatch(rt, object, selector, args);
    }
    if rt.wave2.screen_modes.contains_key(&object) {
        return screen_mode_dispatch(rt, object, selector, args);
    }
    if rt.wave2.dictation_phrases.contains_key(&object) {
        return dictation_phrase_dispatch(rt, object, selector, args);
    }
    if rt.wave2.lexicon_entries.contains_key(&object) {
        return lexicon_entry_dispatch(rt, object, selector, args);
    }
    if rt.wave2.drawing_contexts.contains_key(&object) {
        return drawing_context_dispatch(rt, object, selector, args);
    }
    if rt.wave2.data_assets.contains_key(&object) {
        return data_asset_dispatch(rt, object, selector, args);
    }
    if rt.wave2.menu_items.contains_key(&object) {
        return menu_item_dispatch(rt, object, selector, args);
    }
    if rt.wave2.custom_rotors.contains_key(&object) {
        return custom_rotor_dispatch(rt, object, selector, args);
    }
    if rt.wave2.bar_button_groups.contains_key(&object) {
        return bar_button_group_dispatch(rt, object, selector, args);
    }
    if rt.wave2.rotor_item_results.contains_key(&object) {
        return rotor_item_result_dispatch(rt, object, selector, args);
    }
    if rt.wave2.rotor_search_predicates.contains_key(&object) {
        return rotor_search_predicate_dispatch(rt, object, selector, args);
    }
    if rt.wave2.location_descriptors.contains_key(&object) {
        return location_descriptor_dispatch(rt, object, selector, args);
    }
    if rt.wave2.bar_minimizations.contains_key(&object) {
        return bar_minimization_dispatch(rt, object, selector, args);
    }
    if rt.wave2.activity_items_configurations.contains_key(&object) {
        return activity_items_configuration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.bar_button_item_badges.contains_key(&object) {
        return bar_button_item_badge_dispatch(rt, object, selector, args);
    }
    if rt.wave2.band_selection_interactions.contains_key(&object) {
        return band_selection_interaction_dispatch(rt, object, selector, args);
    }
    if rt.wave2.arrangement_view_states.contains_key(&object) {
        return arrangement_view_state_dispatch(rt, object, selector, args);
    }
    if rt.wave2.calendar_selections.contains_key(&object) {
        return calendar_selection_dispatch(rt, object, selector, args);
    }
    if rt.wave2.calendar_view_decorations.contains_key(&object) {
        return calendar_view_decoration_dispatch(rt, object, selector, args);
    }
    if rt.wave2.shortcut_items.contains_key(&object) {
        return shortcut_dispatch(rt, object, selector, args);
    }
    if rt.wave2.print_infos.contains_key(&object) {
        return print_info_dispatch(rt, object, selector, args);
    }
    if rt.wave2.print_formatters.contains_key(&object) {
        return formatter_dispatch(rt, object, selector, args);
    }
    if rt.wave2.accessibility_elements.contains_key(&object) {
        return accessibility_element_dispatch(rt, object, selector, args);
    }
    if rt.wave2.accessibility_actions.contains_key(&object) {
        return accessibility_action_dispatch(rt, object, selector, args);
    }
    if rt.wave2.appearance_proxies.contains_key(&object) {
        return appearance_proxy_dispatch(rt, object, selector, args);
    }
    if rt.wave2.touches.contains_key(&object) {
        return touch_dispatch(rt, object, selector, args);
    }
    if rt.wave2.events.contains_key(&object) {
        return event_dispatch(rt, object, selector, args);
    }
    if rt.print_interactions.contains_key(&PrintInteractionId(object as u32)) {
        return print_dispatch(rt, object, selector, args);
    }
    if rt.document_interactions.contains_key(&DocumentInteractionId(object as u32)) {
        rt.wave2
            .doc_interactions
            .entry(object)
            .or_insert_with(DocInteractionState::default);
        return doc_interaction_dispatch(rt, object, selector, args);
    }
    let view = ViewId(object as u32);
    if rt.visual_effect_views.contains_key(&view) {
        return visual_effect_view_dispatch(rt, view, selector, args);
    }
    // Renderer contexts and formats are aux objects without
    // dedicated state maps.
    if let Some(class) = rt.wave2.aux_class.get(&object).cloned() {
        if rt.class_inherits(&class, "UIGraphicsRendererContext") {
            return renderer_context_dispatch(rt, object, selector, args);
        }
        if rt.class_inherits(&class, "UIGraphicsRendererFormat") {
            return renderer_format_dispatch(rt, object, selector, args);
        }
        if rt.class_inherits(&class, "UIFocusSystem") {
            return Some(Ok(match selector {
                "focusedItem" => DispatchValue::Object(0),
                "requestFocusUpdateToEnvironment:" | "updateFocusIfNeeded" => DispatchValue::Void,
                _ => return None,
            }));
        }
        if rt.class_inherits(&class, "UIResponder") && !rt.views.contains_key(&view) {
            rt.wave2
                .responder_objects
                .entry(object)
                .or_insert_with(ResponderState::default);
            return responder_dispatch(rt, object, selector, args);
        }
    }
    if let Some(cid) = containers::ensure_controller(rt, object) {
        let class = rt
            .controllers
            .get(&cid)
            .map(|c| c.class_name.clone())
            .unwrap_or_default();
        if rt.class_inherits(&class, "UIReferenceLibraryViewController")
            || rt.class_inherits(&class, "UICloudSharingController")
            || rt.class_inherits(&class, "UIDocumentBrowserViewController")
        {
            return misc_controller_dispatch(rt, cid, selector, args);
        }
    }
    None
}


pub fn declared_methods(class_name: &str) -> Vec<(&'static str, &'static str)> {
    match class_name {
        "UIApplication" => vec![
            ("sharedApplication", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("applicationState", "q@:"),
            ("applicationIconBadgeNumber", "q@:"),
            ("setApplicationIconBadgeNumber:", "v@:q"),
            ("keyWindow", "@@:"),
            ("windows", "@@:"),
            ("statusBarStyle", "q@:"),
            ("setStatusBarStyle:", "v@:q"),
            ("setStatusBarStyle:animated:", "v@:qB"),
            ("isStatusBarHidden", "B@:"),
            ("setStatusBarHidden:", "v@:B"),
            ("setStatusBarHidden:withAnimation:", "v@:Bq"),
            ("statusBarOrientation", "q@:"),
            ("statusBarFrame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("isNetworkActivityIndicatorVisible", "B@:"),
            ("setNetworkActivityIndicatorVisible:", "v@:B"),
            ("isIdleTimerDisabled", "B@:"),
            ("setIdleTimerDisabled:", "v@:B"),
            ("openURL:", "B@:@"),
            ("openURL:options:completionHandler:", "v@:@@@"),
            ("canOpenURL:", "B@:@"),
            ("beginIgnoringInteractionEvents", "v@:"),
            ("endIgnoringInteractionEvents", "v@:"),
            ("isIgnoringInteractionEvents", "B@:"),
            ("beginBackgroundTaskWithName:expirationHandler:", "Q@:@ @"),
            ("beginBackgroundTaskWithExpirationHandler:", "Q@:@"),
            ("endBackgroundTask:", "v@:Q"),
            ("backgroundTimeRemaining", "d@:"),
            ("registerForRemoteNotifications", "v@:"),
            ("unregisterForRemoteNotifications", "v@:"),
            ("isRegisteredForRemoteNotifications", "B@:"),
            ("setMinimumBackgroundFetchInterval:", "v@:d"),
            ("shortcutItems", "@@:"),
            ("setShortcutItems:", "v@:@"),
            ("applicationSupportsShakeToEdit", "B@:"),
            ("setApplicationSupportsShakeToEdit:", "v@:B"),
            ("backgroundRefreshStatus", "q@:"),
            ("preferredContentSizeCategory", "@@:"),
            ("userInterfaceLayoutDirection", "q@:"),
            ("supportsMultipleScenes", "B@:"),
            ("connectedScenes", "@@:"),
            ("openSessions", "@@:"),
            ("requestSceneSessionActivation:userActivity:options:errorHandler:", "v@:@ @ @ @"),
            ("requestSceneSessionDestruction:options:errorHandler:", "v@:@ @ @"),
            ("sendEvent:", "v@:@"),
            ("sendAction:to:from:forEvent:", "B@:@ @ @ @"),
            ("targetForAction:withSender:", "@@::@"),
            ("currentUserNotificationSettings", "@@:"),
            ("scheduledLocalNotifications", "@@:"),
            ("cancelAllLocalNotifications", "v@:"),
            ("scheduleLocalNotification:", "v@:@"),
            ("cancelLocalNotification:", "v@:@"),
            ("presentLocalNotificationNow:", "v@:@"),
            ("registerUserNotificationSettings:", "v@:@"),
            ("endBackgroundTaskWithIdentifier:", "v@:Q"),
            ("currentEvent", "@@:"),
            ("exclusiveTouch", "B@:"),
            ("setExclusiveTouch:", "v@:B"),
        ],
        "UIDevice" => vec![
            ("currentDevice", "@@:"),
            ("name", "@@:"),
            ("systemName", "@@:"),
            ("systemVersion", "@@:"),
            ("model", "@@:"),
            ("localizedModel", "@@:"),
            ("userInterfaceIdiom", "q@:"),
            ("identifierForVendor", "@@:"),
            ("isMultitaskingSupported", "B@:"),
            ("isBatteryMonitoringEnabled", "B@:"),
            ("setBatteryMonitoringEnabled:", "v@:B"),
            ("batteryLevel", "f@:"),
            ("batteryState", "q@:"),
            ("isProximityMonitoringEnabled", "B@:"),
            ("setProximityMonitoringEnabled:", "v@:B"),
            ("proximityState", "B@:"),
            ("orientation", "q@:"),
            ("beginGeneratingDeviceOrientationNotifications", "v@:"),
            ("endGeneratingDeviceOrientationNotifications", "v@:"),
            ("isGeneratingDeviceOrientationNotifications", "B@:"),
            ("playInputClick", "v@:"),
        ],
        "UIScreen" => vec![
            ("mainScreen", "@@:"),
            ("screens", "@@:"),
            ("bounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("applicationFrame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("scale", "d@:"),
            ("nativeScale", "d@:"),
            ("nativeBounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("brightness", "d@:"),
            ("setBrightness:", "v@:d"),
            ("isCaptured", "B@:"),
            ("wantsSoftwareDimming", "B@:"),
            ("setWantsSoftwareDimming:", "v@:B"),
            ("overscanCompensation", "q@:"),
            ("setOverscanCompensation:", "v@:q"),
            ("maximumFramesPerSecond", "q@:"),
            ("traitCollection", "@@:"),
            ("coordinateSpace", "@@:"),
            ("fixedCoordinateSpace", "@@:"),
            ("availableModes", "@@:"),
            ("preferredMode", "@@:"),
            ("currentMode", "@@:"),
            ("setCurrentMode:", "v@:@"),
            ("mirroredScreen", "@@:"),
            ("snapshotViewAfterScreenUpdates:", "@@:B"),
            ("focusSystem", "@@:"),
        ],
        "UITraitCollection" => vec![
            ("currentTraitCollection", "@@:"),
            ("systemTraitsAffectingColorAppearance", "@@:"),
            ("traitCollectionWithUserInterfaceStyle:", "@@:q"),
            ("traitCollectionWithHorizontalSizeClass:", "@@:q"),
            ("traitCollectionWithVerticalSizeClass:", "@@:q"),
            ("traitCollectionWithDisplayScale:", "@@:d"),
            ("traitCollectionWithUserInterfaceIdiom:", "@@:q"),
            ("traitCollectionWithLayoutDirection:", "@@:q"),
            ("traitCollectionWithPreferredContentSizeCategory:", "@@:@"),
            ("traitCollectionWithAccessibilityContrast:", "@@:q"),
            ("traitCollectionWithLegibilityWeight:", "@@:q"),
            ("traitCollectionWithUserInterfaceLevel:", "@@:q"),
            ("traitCollectionWithForceTouchCapability:", "@@:q"),
            ("traitCollectionWithDisplayGamut:", "@@:q"),
            ("traitCollectionWithTraitsFromCollections:", "@@:@"),
            ("initWithUserInterfaceStyle:", "@@:q"),
            ("initWithHorizontalSizeClass:", "@@:q"),
            ("initWithVerticalSizeClass:", "@@:q"),
            ("initWithDisplayScale:", "@@:d"),
            ("initWithUserInterfaceIdiom:", "@@:q"),
            ("initWithLayoutDirection:", "@@:q"),
            ("initWithPreferredContentSizeCategory:", "@@:@"),
            ("initWithAccessibilityContrast:", "@@:q"),
            ("initWithLegibilityWeight:", "@@:q"),
            ("initWithUserInterfaceLevel:", "@@:q"),
            ("initWithForceTouchCapability:", "@@:q"),
            ("initWithDisplayGamut:", "@@:q"),
            ("initWithTraitsFromCollections:", "@@:@"),
            ("userInterfaceStyle", "q@:"),
            ("horizontalSizeClass", "q@:"),
            ("verticalSizeClass", "q@:"),
            ("displayScale", "d@:"),
            ("userInterfaceIdiom", "q@:"),
            ("layoutDirection", "q@:"),
            ("preferredContentSizeCategory", "@@:"),
            ("accessibilityContrast", "q@:"),
            ("legibilityWeight", "q@:"),
            ("userInterfaceLevel", "q@:"),
            ("forceTouchCapability", "q@:"),
            ("displayGamut", "q@:"),
            ("containsTraitsInCollection:", "B@:@"),
            ("isEqual:", "B@:@"),
            ("traitCollectionByModifyingTraits:", "@@:@"),
            ("activeAppearance", "q@:"),
            ("imageConfiguration", "@@:"),
        ],
        "UIPasteboard" => vec![
            ("generalPasteboard", "@@:"),
            ("pasteboardWithName:create:", "@@:@B"),
            ("pasteboardWithUniqueName", "@@:"),
            ("removePasteboardWithName:", "v@:@"),
            ("name", "@@:"),
            ("isPersistent", "B@:"),
            ("setPersistent:", "v@:B"),
            ("changeCount", "q@:"),
            ("numberOfItems", "q@:"),
            ("string", "@@:"),
            ("setString:", "v@:@"),
            ("strings", "@@:"),
            ("setStrings:", "v@:@"),
            ("hasStrings", "B@:"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("images", "@@:"),
            ("setImages:", "v@:@"),
            ("hasImages", "B@:"),
            ("URL", "@@:"),
            ("setURL:", "v@:@"),
            ("URLs", "@@:"),
            ("setURLs:", "v@:@"),
            ("hasURLs", "B@:"),
            ("color", "@@:"),
            ("setColor:", "v@:@"),
            ("colors", "@@:"),
            ("setColors:", "v@:@"),
            ("hasColors", "B@:"),
            ("dataForPasteboardType:", "@@:@"),
            ("setData:forPasteboardType:", "v@:@ @"),
            ("valueForPasteboardType:", "@@:@"),
            ("setValue:forPasteboardType:", "v@:@ @"),
            ("pasteboardTypes", "@@:"),
            ("pasteboardTypesForItemSet:", "@@:@"),
            ("containsPasteboardTypes:", "B@:@"),
            ("items", "@@:"),
            ("setItems:", "v@:@"),
            ("addItems:", "v@:@"),
        ],
        "UIGestureRecognizer" => vec![
            ("initWithTarget:action:", "@@:@ @"),
            ("addTarget:action:", "v@:@ @"),
            ("removeTarget:action:", "v@:@ @"),
            ("state", "q@:"),
            ("view", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("isEnabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("cancelsTouchesInView", "B@:"),
            ("setCancelsTouchesInView:", "v@:B"),
            ("delaysTouchesBegan", "B@:"),
            ("setDelaysTouchesBegan:", "v@:B"),
            ("delaysTouchesEnded", "B@:"),
            ("setDelaysTouchesEnded:", "v@:B"),
            ("requiresExclusiveTouchType", "B@:"),
            ("setRequiresExclusiveTouchType:", "v@:B"),
            ("name", "@@:"),
            ("setName:", "v@:@"),
            ("locationInView:", "{CGPoint=dd}@:@"),
            ("locationOfTouch:inView:", "{CGPoint=dd}@:Q @"),
            ("numberOfTouches", "Q@:"),
            ("requireGestureRecognizerToFail:", "v@:@"),
            ("canPreventGestureRecognizer:", "B@:@"),
            ("canBePreventedByGestureRecognizer:", "B@:@"),
            ("shouldRequireFailureOfGestureRecognizer:", "B@:@"),
            ("shouldBeRequiredToFailByGestureRecognizer:", "B@:@"),
            ("reset", "v@:"),
            ("allowedTouchTypes", "@@:"),
            ("setAllowedTouchTypes:", "v@:@"),
            ("allowedPressTypes", "@@:"),
            ("setAllowedPressTypes:", "v@:@"),
        ],
        "UITapGestureRecognizer" => vec![
            ("numberOfTapsRequired", "Q@:"),
            ("setNumberOfTapsRequired:", "v@:Q"),
            ("numberOfTouchesRequired", "Q@:"),
            ("setNumberOfTouchesRequired:", "v@:Q"),
            ("buttonMask", "Q@:"),
            ("setButtonMask:", "v@:Q"),
        ],
        "UILongPressGestureRecognizer" => vec![
            ("minimumPressDuration", "d@:"),
            ("setMinimumPressDuration:", "v@:d"),
            ("numberOfTouchesRequired", "Q@:"),
            ("setNumberOfTouchesRequired:", "v@:Q"),
            ("numberOfTapsRequired", "Q@:"),
            ("setNumberOfTapsRequired:", "v@:Q"),
            ("allowableMovement", "d@:"),
            ("setAllowableMovement:", "v@:d"),
            ("buttonMask", "Q@:"),
            ("setButtonMask:", "v@:Q"),
        ],
        "UIPanGestureRecognizer" => vec![
            ("translationInView:", "{CGPoint=dd}@:@"),
            ("setTranslation:inView:", "v@:{CGPoint=dd}@"),
            ("velocityInView:", "{CGPoint=dd}@:@"),
            ("minimumNumberOfTouches", "Q@:"),
            ("setMinimumNumberOfTouches:", "v@:Q"),
            ("maximumNumberOfTouches", "Q@:"),
            ("setMaximumNumberOfTouches:", "v@:Q"),
            ("buttonMask", "Q@:"),
            ("setButtonMask:", "v@:Q"),
        ],
        "UISwipeGestureRecognizer" => vec![
            ("direction", "Q@:"),
            ("setDirection:", "v@:Q"),
            ("numberOfTouchesRequired", "Q@:"),
            ("setNumberOfTouchesRequired:", "v@:Q"),
        ],
        "UIPinchGestureRecognizer" => vec![
            ("scale", "d@:"),
            ("setScale:", "v@:d"),
            ("velocity", "d@:"),
        ],
        "UIRotationGestureRecognizer" => vec![
            ("rotation", "d@:"),
            ("setRotation:", "v@:d"),
            ("velocity", "d@:"),
        ],
        "UIScreenEdgePanGestureRecognizer" => vec![
            ("edges", "Q@:"),
            ("setEdges:", "v@:Q"),
            ("translationInView:", "{CGPoint=dd}@:@"),
            ("setTranslation:inView:", "v@:{CGPoint=dd}@"),
            ("velocityInView:", "{CGPoint=dd}@:@"),
        ],
        "UIHoverGestureRecognizer" => vec![
            ("buttonMask", "Q@:"),
            ("setButtonMask:", "v@:Q"),
        ],
        "UIMenuElement" => vec![
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("subtitle", "@@:"),
            ("setSubtitle:", "v@:@"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("identifier", "@@:"),
            ("setIdentifier:", "v@:@"),
            ("attributes", "Q@:"),
            ("setAttributes:", "v@:Q"),
            ("state", "q@:"),
            ("setState:", "v@:q"),
        ],
        "UIMenu" => vec![
            ("menuWithTitle:children:", "@@:@ @"),
            ("menuWithTitle:image:identifier:options:children:", "@@:@ @ @ Q @"),
            ("menuWithChildren:", "@@:@"),
            ("initWithTitle:image:identifier:options:children:", "@@:@ @ @ Q @"),
            ("children", "@@:"),
            ("setChildren:", "v@:@"),
            ("options", "Q@:"),
            ("setOptions:", "v@:Q"),
            ("menuByReplacingChildren:", "@@:@"),
        ],
        "UIAction" => vec![
            ("actionWithTitle:image:identifier:handler:", "@@:@ @ @ @"),
            ("actionWithHandler:", "@@:@"),
            ("initWithTitle:image:identifier:handler:", "@@:@ @ @ @"),
            ("initWithHandler:", "@@:@"),
            ("handler", "@@:"),
            ("setHandler:", "v@:@"),
            ("performWithSender:target:", "v@:@ @"),
        ],
        "UICommand" => vec![
            ("commandWithTitle:image:action:propertyList:", "@@:@ @ : @"),
            ("commandWithTitle:action:", "@@:@ :"),
            ("initWithTitle:image:action:propertyList:", "@@:@ @ : @"),
            ("action", ":@:"),
            ("setAction:", "v@::"),
            ("input", "@@:"),
            ("setInput:", "v@:@"),
            ("modifierFlags", "q@:"),
            ("setModifierFlags:", "v@:q"),
            ("discoverabilityTitle", "@@:"),
            ("setDiscoverabilityTitle:", "v@:@"),
            ("alternates", "@@:"),
            ("wantsPriorityOverSystemBehavior", "B@:"),
            ("performWithSender:target:", "v@:@ @"),
        ],
        "UIKeyCommand" => vec![
            ("keyCommandWithInput:modifierFlags:action:", "@@:@ q :"),
            ("keyCommandWithTitle:input:modifierFlags:action:", "@@:@ @ q :"),
            ("initWithInput:modifierFlags:action:", "@@:@ q :"),
            ("initWithTitle:input:modifierFlags:action:", "@@:@ @ q :"),
            ("wantsPriorityOverSystemBehavior", "B@:"),
        ],
        "UIDeferredMenuElement" => vec![
            ("deferredMenuElementWithProvider:", "@@:@"),
            ("initWithElementProvider:", "@@:@"),
            ("elementProvider", "@@:"),
            ("setElementProvider:", "v@:@"),
        ],
        "UIContextMenuConfiguration" => vec![
            ("configurationWithIdentifier:previewProvider:actionProvider:", "@@:@ @ @"),
            ("initWithIdentifier:previewProvider:actionProvider:", "@@:@ @ @"),
            ("identifier", "@@:"),
            ("previewProvider", "@@:"),
            ("actionProvider", "@@:"),
        ],
        "UIScene" => vec![
            ("activationState", "q@:"),
            ("session", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("subtitle", "@@:"),
            ("setSubtitle:", "v@:@"),
        ],
        "UIWindowScene" => vec![
            ("windows", "@@:"),
            ("keyWindow", "@@:"),
            ("interfaceOrientation", "q@:"),
            ("traitCollection", "@@:"),
            ("screen", "@@:"),
            ("coordinateSpace", "@@:"),
            ("fixedCoordinateSpace", "@@:"),
            ("sizeRestrictions", "@@:"),
            ("windowingBehaviors", "@@:"),
            ("requestGeometryUpdateWithPreferences:errorHandler:", "v@:@ @"),
        ],
        "UISceneSession" => vec![
            ("role", "@@:"),
            ("persistentIdentifier", "@@:"),
            ("configuration", "@@:"),
            ("userInfo", "@@:"),
            ("setUserInfo:", "v@:@"),
            ("stateRestorationActivity", "@@:"),
            ("setStateRestorationActivity:", "v@:@"),
            ("scene", "@@:"),
        ],
        "UISceneConfiguration" => vec![
            ("configurationWithName:sessionRole:", "@@:@ @"),
            ("initWithName:sessionRole:", "@@:@ @"),
            ("name", "@@:"),
            ("role", "@@:"),
            ("delegateClass", "#@:"),
            ("setDelegateClass:", "v@:#"),
            ("storyboard", "@@:"),
            ("setStoryboard:", "v@:@"),
        ],
        "UISceneConnectionOptions" => vec![
            ("URLContexts", "@@:"),
            ("userActivities", "@@:"),
            ("shortcutItem", "@@:"),
            ("sourceApplication", "@@:"),
            ("notificationResponse", "@@:"),
            ("handoffUserActivityType", "@@:"),
        ],
        "NSLayoutConstraint" => vec![
            ("constraintWithItem:attribute:relatedBy:toItem:attribute:multiplier:constant:", "@@:@ q q @ q d d"),
            ("constraintsWithVisualFormat:options:metrics:views:", "@@:@ Q @ @"),
            ("activateConstraints:", "v@:@"),
            ("deactivateConstraints:", "v@:@"),
            ("initWithItem:attribute:relatedBy:toItem:attribute:multiplier:constant:", "@@:@ q q @ q d d"),
            ("firstItem", "@@:"),
            ("firstAttribute", "q@:"),
            ("secondItem", "@@:"),
            ("secondAttribute", "q@:"),
            ("relation", "q@:"),
            ("multiplier", "d@:"),
            ("constant", "d@:"),
            ("setConstant:", "v@:d"),
            ("priority", "f@:"),
            ("setPriority:", "v@:f"),
            ("isActive", "B@:"),
            ("setActive:", "v@:B"),
            ("identifier", "@@:"),
            ("setIdentifier:", "v@:@"),
            ("shouldBeArchived", "B@:"),
            ("setShouldBeArchived:", "v@:B"),
            ("firstAnchor", "@@:"),
            ("secondAnchor", "@@:"),
        ],
        "NSLayoutAnchor" | "NSLayoutXAxisAnchor" | "NSLayoutYAxisAnchor" | "NSLayoutDimension" => vec![
            ("constraintEqualToAnchor:", "@@:@"),
            ("constraintEqualToAnchor:constant:", "@@:@ d"),
            ("constraintEqualToAnchor:multiplier:", "@@:@ d"),
            ("constraintEqualToAnchor:multiplier:constant:", "@@:@ d d"),
            ("constraintGreaterThanOrEqualToAnchor:", "@@:@"),
            ("constraintGreaterThanOrEqualToAnchor:constant:", "@@:@ d"),
            ("constraintGreaterThanOrEqualToAnchor:multiplier:", "@@:@ d"),
            ("constraintGreaterThanOrEqualToAnchor:multiplier:constant:", "@@:@ d d"),
            ("constraintLessThanOrEqualToAnchor:", "@@:@"),
            ("constraintLessThanOrEqualToAnchor:constant:", "@@:@ d"),
            ("constraintLessThanOrEqualToAnchor:multiplier:", "@@:@ d"),
            ("constraintLessThanOrEqualToAnchor:multiplier:constant:", "@@:@ d d"),
            ("constraintEqualToConstant:", "@@:d"),
            ("constraintGreaterThanOrEqualToConstant:", "@@:d"),
            ("constraintLessThanOrEqualToConstant:", "@@:d"),
            ("anchorWithOffsetToAnchor:", "@@:@"),
        ],
        "UILayoutGuide" => vec![
            ("owningView", "@@:"),
            ("identifier", "@@:"),
            ("setIdentifier:", "v@:@"),
            ("layoutFrame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("leftAnchor", "@@:"),
            ("rightAnchor", "@@:"),
            ("topAnchor", "@@:"),
            ("bottomAnchor", "@@:"),
            ("leadingAnchor", "@@:"),
            ("trailingAnchor", "@@:"),
            ("widthAnchor", "@@:"),
            ("heightAnchor", "@@:"),
            ("centerXAnchor", "@@:"),
            ("centerYAnchor", "@@:"),
        ],
        "NSCollectionLayoutDimension" => vec![
            ("absoluteDimension:", "@@:d"),
            ("fractionalWidthDimension:", "@@:d"),
            ("fractionalHeightDimension:", "@@:d"),
            ("estimatedDimension:", "@@:d"),
            ("dimension", "d@:"),
            ("isAbsolute", "B@:"),
            ("isEstimated", "B@:"),
            ("isFractionalWidth", "B@:"),
            ("isFractionalHeight", "B@:"),
        ],
        "NSCollectionLayoutSize" => vec![
            ("sizeWithWidthDimension:heightDimension:", "@@:@ @"),
            ("widthDimension", "@@:"),
            ("heightDimension", "@@:"),
        ],
        "NSCollectionLayoutItem" => vec![
            ("itemWithLayoutSize:", "@@:@"),
            ("itemWithLayoutSize:supplementaryItems:", "@@:@ @"),
            ("layoutSize", "@@:"),
            ("contentInsets", "{NSDirectionalEdgeInsets=dddd}@:"),
            ("setContentInsets:", "v@:{NSDirectionalEdgeInsets=dddd}"),
            ("supplementaryItems", "@@:"),
            ("setSupplementaryItems:", "v@:@"),
            ("edgeSpacing", "@@:"),
            ("setEdgeSpacing:", "v@:@"),
        ],
        "NSCollectionLayoutGroup" => vec![
            ("horizontalGroupWithLayoutSize:subitems:", "@@:@ @"),
            ("verticalGroupWithLayoutSize:subitems:", "@@:@ @"),
            ("horizontalGroupWithLayoutSize:repeatingSubitem:count:", "@@:@ @ q"),
            ("verticalGroupWithLayoutSize:repeatingSubitem:count:", "@@:@ @ q"),
            ("layoutSize", "@@:"),
            ("subitems", "@@:"),
            ("contentInsets", "{NSDirectionalEdgeInsets=dddd}@:"),
            ("setContentInsets:", "v@:{NSDirectionalEdgeInsets=dddd}"),
            ("interItemSpacing", "@@:"),
            ("setInterItemSpacing:", "v@:@"),
            ("edgeSpacing", "@@:"),
            ("setEdgeSpacing:", "v@:@"),
        ],
        "NSCollectionLayoutSection" => vec![
            ("sectionWithGroup:", "@@:@"),
            ("group", "@@:"),
            ("contentInsets", "{NSDirectionalEdgeInsets=dddd}@:"),
            ("setContentInsets:", "v@:{NSDirectionalEdgeInsets=dddd}"),
            ("interGroupSpacing", "d@:"),
            ("setInterGroupSpacing:", "v@:d"),
            ("orthogonalScrollingBehavior", "q@:"),
            ("setOrthogonalScrollingBehavior:", "v@:q"),
            ("boundarySupplementaryItems", "@@:"),
            ("setBoundarySupplementaryItems:", "v@:@"),
            ("decorationItems", "@@:"),
            ("setDecorationItems:", "v@:@"),
            ("visibleItemsInvalidationHandler", "@@:"),
            ("setVisibleItemsInvalidationHandler:", "v@:@"),
        ],
        "NSCollectionLayoutSupplementaryItem" => vec![
            ("supplementaryItemWithLayoutSize:elementKind:containerAnchor:", "@@:@ @ @"),
            ("supplementaryItemWithLayoutSize:elementKind:itemAnchor:", "@@:@ @ @"),
            ("layoutSize", "@@:"),
            ("elementKind", "@@:"),
            ("alignment", "Q@:"),
            ("absoluteOffset", "{CGPoint=dd}@:"),
            ("setAbsoluteOffset:", "v@:{CGPoint=dd}"),
            ("pinToVisibleBounds", "B@:"),
            ("setPinToVisibleBounds:", "v@:B"),
            ("zIndex", "q@:"),
            ("setZIndex:", "v@:q"),
        ],
        "NSCollectionLayoutAnchor" => vec![
            ("layoutAnchorWithEdges:", "@@:Q"),
            ("layoutAnchorWithEdges:absoluteOffset:", "@@:Q {CGPoint=dd}"),
            ("layoutAnchorWithEdges:fractionalOffset:", "@@:Q {CGPoint=dd}"),
            ("edges", "Q@:"),
            ("offset", "{CGPoint=dd}@:"),
        ],
        "NSCollectionLayoutSpacing" => vec![
            ("fixedSpacing:", "@@:d"),
            ("flexibleSpacing:", "@@:d"),
            ("fixedSpacing", "d@:"),
            ("flexibleSpacing", "d@:"),
        ],
        "NSCollectionLayoutEdgeSpacing" => vec![
            ("edgeSpacingForLeading:top:trailing:bottom:", "@@:@ @ @ @"),
            ("leading", "@@:"),
            ("top", "@@:"),
            ("trailing", "@@:"),
            ("bottom", "@@:"),
        ],
        "UIBezierPath" => vec![
            ("bezierPath", "@@:"),
            ("bezierPathWithRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("bezierPathWithOvalInRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("bezierPathWithRoundedRect:cornerRadius:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}d"),
            ("bezierPathWithRoundedRect:byRoundingCorners:cornerRadii:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}Q{CGSize=dd}"),
            ("bezierPathWithArcCenter:radius:startAngle:endAngle:clockwise:", "@@:{CGPoint=dd}dd d B"),
            ("bezierPathWithCGPath:", "@@:^{CGPath=}"),
            ("initWithRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("initWithOvalInRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("initWithRoundedRect:cornerRadius:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}d"),
            ("initWithRoundedRect:byRoundingCorners:cornerRadii:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}Q{CGSize=dd}"),
            ("initWithArcCenter:radius:startAngle:endAngle:clockwise:", "@@:{CGPoint=dd}dd d B"),
            ("initWithCGPath:", "@@:^{CGPath=}"),
            ("moveToPoint:", "v@:{CGPoint=dd}"),
            ("addLineToPoint:", "v@:{CGPoint=dd}"),
            ("addCurveToPoint:controlPoint1:controlPoint2:", "v@:{CGPoint=dd}{CGPoint=dd}{CGPoint=dd}"),
            ("addQuadCurveToPoint:controlPoint:", "v@:{CGPoint=dd}{CGPoint=dd}"),
            ("addArcWithCenter:radius:startAngle:endAngle:clockwise:", "v@:{CGPoint=dd}dd d B"),
            ("closePath", "v@:"),
            ("removeAllPoints", "v@:"),
            ("appendPath:", "v@:@"),
            ("applyTransform:", "v@:{CGAffineTransform=dddddd}"),
            ("isEmpty", "B@:"),
            ("bounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("currentPoint", "{CGPoint=dd}@:"),
            ("containsPoint:", "B@:{CGPoint=dd}"),
            ("lineWidth", "d@:"),
            ("setLineWidth:", "v@:d"),
            ("lineCapStyle", "q@:"),
            ("setLineCapStyle:", "v@:q"),
            ("lineJoinStyle", "q@:"),
            ("setLineJoinStyle:", "v@:q"),
            ("miterLimit", "d@:"),
            ("setMiterLimit:", "v@:d"),
            ("flatness", "d@:"),
            ("setFlatness:", "v@:d"),
            ("usesEvenOddFillRule", "B@:"),
            ("setUsesEvenOddFillRule:", "v@:B"),
            ("setLineDash:count:phase:", "v@:r^dq d"),
            ("fill", "v@:"),
            ("fillWithBlendMode:alpha:", "v@:q d"),
            ("stroke", "v@:"),
            ("strokeWithBlendMode:alpha:", "v@:q d"),
            ("addClip", "v@:"),
            ("CGPath", "^{CGPath=}@:"),
            ("bezierPathByReversingPath", "@@:"),
        ],
        "UIBlurEffect" => vec![
            ("effectWithStyle:", "@@:q"),
            ("style", "q@:"),
        ],
        "UIVibrancyEffect" => vec![
            ("effectForBlurEffect:", "@@:@"),
            ("effectForBlurEffect:style:", "@@:@ q"),
            ("initWithBlurEffect:", "@@:@"),
            ("blurEffect", "@@:"),
        ],
        "UIGlassEffect" => vec![
            ("effectWithStyle:", "@@:q"),
            ("tintColor", "@@:"),
            ("setTintColor:", "v@:@"),
            ("isInteractive", "B@:"),
            ("setInteractive:", "v@:B"),
        ],
        "UIVisualEffectView" => vec![
            ("initWithEffect:", "@@:@"),
            ("effect", "@@:"),
            ("setEffect:", "v@:@"),
            ("contentView", "@@:"),
        ],
        "UIFeedbackGenerator" => vec![
            ("prepare", "v@:"),
        ],
        "UIImpactFeedbackGenerator" => vec![
            ("initWithStyle:", "@@:q"),
            ("impactOccurred", "v@:"),
            ("impactOccurredWithIntensity:", "v@:d"),
            ("impactOccurredIntensity:", "v@:d"),
        ],
        "UISelectionFeedbackGenerator" => vec![
            ("selectionChanged", "v@:"),
        ],
        "UINotificationFeedbackGenerator" => vec![
            ("notificationOccurred:", "v@:q"),
        ],
        "UIMotionEffect" => vec![
            ("keyPathsAndRelativeValuesForViewerOffset:", "@@:{UIOffset=dd}"),
        ],
        "UIInterpolatingMotionEffect" => vec![
            ("initWithKeyPath:type:minimumRelativeValue:maximumRelativeValue:", "@@:@ q @ @"),
            ("keyPath", "@@:"),
            ("setKeyPath:", "v@:@"),
            ("type", "q@:"),
            ("setType:", "v@:q"),
            ("minimumRelativeValue", "@@:"),
            ("setMinimumRelativeValue:", "v@:@"),
            ("maximumRelativeValue", "@@:"),
            ("setMaximumRelativeValue:", "v@:@"),
        ],
        "UIMotionEffectGroup" => vec![
            ("initWithMotionEffects:", "@@:@"),
            ("motionEffects", "@@:"),
            ("setMotionEffects:", "v@:@"),
        ],
        "UIViewPropertyAnimator" => vec![
            ("runningPropertyAnimatorWithDuration:delay:options:animations:completion:", "@@:d d Q @ @"),
            ("propertyAnimatorWithDuration:curve:animations:", "@@:d q @"),
            ("initWithDuration:curve:animations:", "@@:d q @"),
            ("initWithDuration:timingParameters:", "@@:d @"),
            ("initWithDuration:controlPoint1:controlPoint2:animations:", "@@:d {CGPoint=dd} {CGPoint=dd} @"),
            ("initWithDuration:dampingRatio:animations:", "@@:d d @"),
            ("addAnimations:", "v@:@"),
            ("addAnimations:delayFactor:", "v@:@ d"),
            ("addCompletion:", "v@:@"),
            ("startAnimation", "v@:"),
            ("startAnimationAfterDelay:", "v@:d"),
            ("pauseAnimation", "v@:"),
            ("stopAnimation:", "v@:B"),
            ("finishAnimationAtPosition:", "v@:q"),
            ("continueAnimationWithTimingParameters:durationFactor:", "v@:@ d"),
            ("duration", "d@:"),
            ("delay", "d@:"),
            ("setDelay:", "v@:d"),
            ("state", "q@:"),
            ("isRunning", "B@:"),
            ("fractionComplete", "d@:"),
            ("setFractionComplete:", "v@:d"),
            ("isReversed", "B@:"),
            ("setReversed:", "v@:B"),
            ("scrubsLinearly", "B@:"),
            ("setScrubsLinearly:", "v@:B"),
            ("isUserInteractionEnabled", "B@:"),
            ("setUserInteractionEnabled:", "v@:B"),
            ("pausesOnCompletion", "B@:"),
            ("setPausesOnCompletion:", "v@:B"),
        ],
        "UIGraphicsRenderer" => vec![
            ("format", "@@:"),
        ],
        "UIGraphicsImageRenderer" => vec![
            ("initWithSize:", "@@:{CGSize=dd}"),
            ("initWithSize:format:", "@@:{CGSize=dd}@"),
            ("imageWithActions:", "@@:@"),
            ("pngDataWithActions:", "@@:@"),
            ("jpegDataWithCompressionQuality:actions:", "@@:d @"),
            ("runDrawingActions:", "v@:@"),
        ],
        "UIGraphicsPDFRenderer" => vec![
            ("initWithBounds:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("initWithBounds:format:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}@"),
            ("pdfDataWithActions:", "@@:@"),
            ("writePDFToURL:withActions:", "B@:@ @"),
            ("writePDFToFile:withActions:", "B@:@ @"),
        ],
        "UIGraphicsRendererContext" => vec![
            ("cgContext", "^{CGContext=}@:"),
            ("format", "@@:"),
        ],
        "UIGraphicsImageRendererContext" => vec![
            ("currentImage", "@@:"),
        ],
        "UIGraphicsPDFRendererContext" => vec![
            ("pdfContextBounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("beginPage", "v@:"),
            ("beginPageWithBounds:pageInfo:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}@"),
            ("setURL:forRect:", "v@:@ {CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("addDestinationNamed:atPoint:", "v@:@ {CGPoint=dd}"),
        ],
        "UIGraphicsImageRendererFormat" => vec![
            ("defaultFormat", "@@:"),
            ("formatForTraitCollection:", "@@:@"),
            ("scale", "d@:"),
            ("setScale:", "v@:d"),
            ("opaque", "B@:"),
            ("setOpaque:", "v@:B"),
            ("preferredRange", "q@:"),
            ("setPreferredRange:", "v@:q"),
            ("bounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
        ],
        "UIGraphicsPDFRendererFormat" => vec![
            ("defaultFormat", "@@:"),
            ("formatForTraitCollection:", "@@:@"),
            ("documentInfo", "@@:"),
            ("setDocumentInfo:", "v@:@"),
        ],
        "UIPrintInteractionController" => vec![
            ("sharedPrintController", "@@:"),
            ("isPrintingAvailable", "B@:"),
            ("printInfo", "@@:"),
            ("setPrintInfo:", "v@:@"),
            ("printingItem", "@@:"),
            ("setPrintingItem:", "v@:@"),
            ("printingItems", "@@:"),
            ("setPrintingItems:", "v@:@"),
            ("printFormatter", "@@:"),
            ("setPrintFormatter:", "v@:@"),
            ("printPageRenderer", "@@:"),
            ("setPrintPageRenderer:", "v@:@"),
            ("showsPageRange", "B@:"),
            ("setShowsPageRange:", "v@:B"),
            ("showsNumberOfCopies", "B@:"),
            ("setShowsNumberOfCopies:", "v@:B"),
            ("showsPaperSelectionForLoadedPapers", "B@:"),
            ("setShowsPaperSelectionForLoadedPapers:", "v@:B"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("presentAnimated:completionHandler:", "B@:B @"),
            ("presentFromRect:inView:animated:completionHandler:", "B@:{CGRect={CGPoint=dd}{CGSize=dd}}@ B @"),
            ("presentFromBarButtonItem:animated:completionHandler:", "B@:@ B @"),
            ("dismissAnimated:", "v@:B"),
        ],
        "UIPrintInfo" => vec![
            ("printInfo", "@@:"),
            ("jobName", "@@:"),
            ("setJobName:", "v@:@"),
            ("outputType", "q@:"),
            ("setOutputType:", "v@:q"),
            ("orientation", "q@:"),
            ("setOrientation:", "v@:q"),
            ("duplex", "q@:"),
            ("setDuplex:", "v@:q"),
            ("printerID", "@@:"),
            ("setPrinterID:", "v@:@"),
        ],
        "UIPrintFormatter" => vec![
            ("contentInsets", "{UIEdgeInsets=dddd}@:"),
            ("setContentInsets:", "v@:{UIEdgeInsets=dddd}"),
            ("maximumContentWidth", "d@:"),
            ("setMaximumContentWidth:", "v@:d"),
            ("maximumContentHeight", "d@:"),
            ("setMaximumContentHeight:", "v@:d"),
            ("startPage", "q@:"),
            ("setStartPage:", "v@:q"),
            ("perPageContentInsets", "{UIEdgeInsets=dddd}@:"),
            ("setPerPageContentInsets:", "v@:{UIEdgeInsets=dddd}"),
            ("pageCount", "q@:"),
            ("rectForPageAtIndex:", "{CGRect={CGPoint=dd}{CGSize=dd}}@:q"),
            ("drawInRect:forPageAtIndex:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}q"),
        ],
        "UISimpleTextPrintFormatter" => vec![
            ("initWithText:", "@@:@"),
            ("text", "@@:"),
            ("setText:", "v@:@"),
            ("font", "@@:"),
            ("setFont:", "v@:@"),
            ("color", "@@:"),
            ("setColor:", "v@:@"),
            ("textAlignment", "q@:"),
            ("setTextAlignment:", "v@:q"),
        ],
        "UIMarkupTextPrintFormatter" => vec![
            ("initWithMarkupText:", "@@:@"),
            ("markupText", "@@:"),
            ("setMarkupText:", "v@:@"),
        ],
        "UIViewPrintFormatter" => vec![
            ("initWithView:", "@@:@"),
            ("view", "@@:"),
        ],
        "UIDocumentInteractionController" => vec![
            ("interactionControllerWithURL:", "@@:@"),
            ("initWithURL:", "@@:@"),
            ("URL", "@@:"),
            ("setURL:", "v@:@"),
            ("name", "@@:"),
            ("setName:", "v@:@"),
            ("UTI", "@@:"),
            ("setUTI:", "v@:@"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("annotation", "@@:"),
            ("setAnnotation:", "v@:@"),
            ("presentPreviewAnimated:", "B@:B"),
            ("presentOpenInMenuFromRect:inView:animated:", "B@:{CGRect={CGPoint=dd}{CGSize=dd}}@ B"),
            ("presentOptionsMenuFromRect:inView:animated:", "B@:{CGRect={CGPoint=dd}{CGSize=dd}}@ B"),
            ("dismissPreviewAnimated:", "v@:B"),
            ("dismissMenuAnimated:", "v@:B"),
            ("icons", "@@:"),
            ("gestureRecognizers", "@@:"),
        ],
        "UIReferenceLibraryViewController" => vec![
            ("initWithTerm:", "@@:@"),
            ("term", "@@:"),
            ("dictionaryHasDefinitionForTerm:", "B@:@"),
        ],
        "UICloudSharingController" => vec![
            ("initWithPreparationHandler:", "@@:@"),
            ("available", "B@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
        ],
        "UIDocumentBrowserViewController" => vec![
            ("initForOpeningContentTypes:", "@@:@"),
            ("allowsDocumentCreation", "B@:"),
            ("setAllowsDocumentCreation:", "v@:B"),
            ("allowsPickingMultipleItems", "B@:"),
            ("setAllowsPickingMultipleItems:", "v@:B"),
            ("browserUserInterfaceStyle", "q@:"),
            ("setBrowserUserInterfaceStyle:", "v@:q"),
            ("shouldShowFileExtensions", "B@:"),
            ("setShouldShowFileExtensions:", "v@:B"),
            ("directoryURL", "@@:"),
            ("setDirectoryURL:", "v@:@"),
            ("additionalLeadingNavigationBarButtonItems", "@@:"),
            ("setAdditionalLeadingNavigationBarButtonItems:", "v@:@"),
            ("additionalTrailingNavigationBarButtonItems", "@@:"),
            ("setAdditionalTrailingNavigationBarButtonItems:", "v@:@"),
            ("customActions", "@@:"),
            ("setCustomActions:", "v@:@"),
        ],
        "UIActivity" => vec![
            ("activityType", "@@:"),
            ("activityTitle", "@@:"),
            ("activityImage", "@@:"),
            ("activityCategory", "q@:"),
            ("canPerformWithActivityItems:", "B@:@"),
            ("prepareWithActivityItems:", "v@:@"),
            ("performActivity", "v@:"),
            ("activityDidFinish:", "v@:B"),
            ("activityViewController", "@@:"),
        ],
        "UIApplicationShortcutItem" => vec![
            ("initWithType:localizedTitle:localizedSubtitle:icon:userInfo:", "@@:@ @ @ @ @"),
            ("type", "@@:"),
            ("localizedTitle", "@@:"),
            ("localizedSubtitle", "@@:"),
            ("icon", "@@:"),
            ("userInfo", "@@:"),
        ],
        "UICubicTimingParameters" => vec![
            ("init", "@@:"),
            ("initWithAnimationCurve:", "@@:q"),
            ("initWithControlPoint1:controlPoint2:", "@@:{CGPoint=dd}{CGPoint=dd}"),
            ("initWithCoder:", "@@:@"),
            ("animationCurve", "q@:"),
            ("controlPoint1", "{CGPoint=dd}@:"),
            ("controlPoint2", "{CGPoint=dd}@:"),
            ("timingCurveType", "q@:"),
            ("cubicTimingParameters", "@@:"),
            ("springTimingParameters", "@@:"),
            ("copyWithZone:", "@@:^v"),
            ("description", "@@:"),
        ],
        "UISpringTimingParameters" => vec![
            ("init", "@@:"),
            ("initWithDampingRatio:", "@@:d"),
            ("initWithDampingRatio:initialVelocity:", "@@:d{CGVector=dd}"),
            ("initWithMass:stiffness:damping:initialVelocity:", "@@:ddd{CGVector=dd}"),
            ("initWithDuration:bounce:", "@@:dd"),
            ("initWithDuration:bounce:initialVelocity:", "@@:dd{CGVector=dd}"),
            ("initWithCoder:", "@@:@"),
            ("initialVelocity", "{CGVector=dd}@:"),
            ("timingCurveType", "q@:"),
            ("cubicTimingParameters", "@@:"),
            ("springTimingParameters", "@@:"),
            ("copyWithZone:", "@@:^v"),
            ("description", "@@:"),
        ],
        "UIAcceleration" => vec![
            ("init", "@@:"),
            ("initWithTimestamp:x:y:z:", "@@:dddd"),
            ("initWithCoder:", "@@:@"),
            ("timestamp", "d@:"),
            ("x", "d@:"),
            ("y", "d@:"),
            ("z", "d@:"),
            ("description", "@@:"),
        ],
        "UIAccelerometer" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("sharedAccelerometer", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("updateInterval", "d@:"),
            ("setUpdateInterval:", "v@:d"),
            ("description", "@@:"),
        ],
        "UIScreenMode" => vec![
            ("init", "@@:"),
            ("initWithSize:pixelAspectRatio:", "@@:{CGSize=dd}d"),
            ("initWithCoder:", "@@:@"),
            ("size", "{CGSize=dd}@:"),
            ("pixelAspectRatio", "d@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDictationPhrase" => vec![
            ("init", "@@:"),
            ("initWithText:alternativeInterpretations:", "@@:@ @"),
            ("initWithCoder:", "@@:@"),
            ("text", "@@:"),
            ("alternativeInterpretations", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UILexiconEntry" => vec![
            ("init", "@@:"),
            ("initWithUserInput:documentText:", "@@:@ @"),
            ("initWithCoder:", "@@:@"),
            ("userInput", "@@:"),
            ("documentText", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "NSStringDrawingContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("minimumScaleFactor", "d@:"),
            ("setMinimumScaleFactor:", "v@:d"),
            ("actualScaleFactor", "d@:"),
            ("minimumTrackingAdjustment", "d@:"),
            ("setMinimumTrackingAdjustment:", "v@:d"),
            ("actualTrackingAdjustment", "d@:"),
            ("totalBounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("copyWithZone:", "@@:^v"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "NSDataAsset" => vec![
            ("init", "@@:"),
            ("initWithName:", "@@:@"),
            ("initWithName:bundle:", "@@:@ @"),
            ("initWithName:data:typeIdentifier:", "@@:@ @ @"),
            ("initWithCoder:", "@@:@"),
            ("name", "@@:"),
            ("data", "@@:"),
            ("typeIdentifier", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIMenuItem" => vec![
            ("init", "@@:"),
            ("initWithTitle:action:", "@@:@ :"),
            ("initWithCoder:", "@@:@"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("action", ":@:"),
            ("setAction:", "v@::"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIAccessibilityCustomRotor" => vec![
            ("init", "@@:"),
            ("initWithName:itemSearch:", "@@:@ @?"),
            ("initWithName:itemSearchBlock:", "@@:@ @?"),
            ("initWithAttributedName:itemSearch:", "@@:@ @?"),
            ("initWithAttributedName:itemSearchBlock:", "@@:@ @?"),
            ("initWithSystemType:itemSearch:", "@@:q @?"),
            ("initWithSystemType:itemSearchBlock:", "@@:q @?"),
            ("initWithCoder:", "@@:@"),
            ("name", "@@:"),
            ("setName:", "v@:@"),
            ("attributedName", "@@:"),
            ("setAttributedName:", "v@:@"),
            ("systemRotorType", "q@:"),
            ("itemSearchBlock", "@?@:"),
            ("setItemSearchBlock:", "v@:@?"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIBarButtonItemGroup" => vec![
            ("init", "@@:"),
            ("initWithBarButtonItems:representativeItem:", "@@:@ @"),
            ("initWithCoder:", "@@:@"),
            ("barButtonItems", "@@:"),
            ("setBarButtonItems:", "v@:@"),
            ("representativeItem", "@@:"),
            ("isHidden", "B@:"),
            ("hidden", "B@:"),
            ("setHidden:", "v@:B"),
            ("alwaysAvailable", "B@:"),
            ("setAlwaysAvailable:", "v@:B"),
            ("menuRepresentation", "@@:"),
            ("setMenuRepresentation:", "v@:@"),
            ("isDisplayingRepresentativeItem", "B@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIAccessibilityCustomRotorItemResult" => vec![
            ("init", "@@:"),
            ("initWithTargetElement:targetRange:", "@@:@ @"),
            ("initWithCoder:", "@@:@"),
            ("targetElement", "@@:"),
            ("setTargetElement:", "v@:@"),
            ("targetRange", "@@:"),
            ("setTargetRange:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIAccessibilityCustomRotorSearchPredicate" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("currentItem", "@@:"),
            ("setCurrentItem:", "v@:@"),
            ("searchDirection", "q@:"),
            ("setSearchDirection:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIAccessibilityLocationDescriptor" => vec![
            ("init", "@@:"),
            ("initWithName:point:inView:", "@@:@{CGPoint}@"),
            ("initWithAttributedName:point:inView:", "@@:@{CGPoint}@"),
            ("initWithName:view:", "@@:@ @"),
            ("initWithCoder:", "@@:@"),
            ("name", "@@:"),
            ("attributedName", "@@:"),
            ("point", "{CGPoint}@:"),
            ("view", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIBarMinimization" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("minimizationBehavior", "q@:"),
            ("setMinimizationBehavior:", "v@:q"),
            ("restorationBehavior", "q@:"),
            ("setRestorationBehavior:", "v@:q"),
            ("safeAreaAdjustment", "q@:"),
            ("setSafeAreaAdjustment:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIActivityItemsConfiguration" => vec![
            ("init", "@@:"),
            ("initWithItemProviders:", "@@:@"),
            ("initWithObjects:", "@@:@"),
            ("initWithCoder:", "@@:@"),
            ("activityItemsConfigurationWithItemProviders:", "@@:@"),
            ("activityItemsConfigurationWithObjects:", "@@:@"),
            ("itemProviders", "@@:"),
            ("objects", "@@:"),
            ("localObject", "@@:"),
            ("setLocalObject:", "v@:@"),
            ("supportedInteractions", "Q@:"),
            ("setSupportedInteractions:", "v@:Q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIBarButtonItemBadge" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("badgeWithCount:", "@@:q"),
            ("badgeWithString:", "@@:@"),
            ("indicatorBadge", "@@:"),
            ("stringValue", "@@:"),
            ("backgroundColor", "@@:"),
            ("setBackgroundColor:", "v@:@"),
            ("foregroundColor", "@@:"),
            ("setForegroundColor:", "v@:@"),
            ("font", "@@:"),
            ("setFont:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIBandSelectionInteraction" => vec![
            ("init", "@@:"),
            ("initWithSelectionHandler:", "@@:@"),
            ("initWithCoder:", "@@:@"),
            ("isEnabled", "B@:"),
            ("enabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("state", "q@:"),
            ("selectionRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("initialModifierFlags", "Q@:"),
            ("selectionHandler", "@@:"),
            ("shouldBeginHandler", "@@:"),
            ("setShouldBeginHandler:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIArrangementViewState" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("hidden", "B@:"),
            ("isHidden", "B@:"),
            ("setHidden:", "v@:B"),
            ("splitAxis", "q@:"),
            ("setSplitAxis:", "v@:q"),
            ("zIndex", "q@:"),
            ("setZIndex:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICalendarSelection" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("updateSelectableDates", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICalendarViewDecoration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithImage:color:size:", "@@:@@q"),
            ("initWithCustomViewProvider:", "@@:@"),
            ("decorationWithColor:size:", "@@:@q"),
            ("decorationWithImage:", "@@:@"),
            ("decorationWithImage:color:size:", "@@:@@q"),
            ("decorationWithCustomViewProvider:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICanvasFeedbackGenerator" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("prepare", "v@:"),
            ("alignmentOccurredAt:", "v@:{CGPoint=dd}"),
            ("pathCompletedAt:", "v@:{CGPoint=dd}"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICellAccessory" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("displayedState", "q@:"),
            ("setDisplayedState:", "v@:q"),
            ("isHidden", "B@:"),
            ("hidden", "B@:"),
            ("setHidden:", "v@:B"),
            ("reservedLayoutWidth", "d@:"),
            ("setReservedLayoutWidth:", "v@:d"),
            ("tintColor", "@@:"),
            ("setTintColor:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionLayoutListConfiguration" => vec![
            ("init", "@@:"),
            ("initWithAppearance:", "@@:q"),
            ("initWithCoder:", "@@:@"),
            ("appearance", "q@:"),
            ("showsSeparators", "B@:"),
            ("setShowsSeparators:", "v@:B"),
            ("backgroundColor", "@@:"),
            ("setBackgroundColor:", "v@:@"),
            ("separatorConfiguration", "@@:"),
            ("setSeparatorConfiguration:", "v@:@"),
            ("headerMode", "q@:"),
            ("setHeaderMode:", "v@:q"),
            ("footerMode", "q@:"),
            ("setFooterMode:", "v@:q"),
            ("headerTopPadding", "d@:"),
            ("setHeaderTopPadding:", "v@:d"),
            ("leadingSwipeActionsConfigurationProvider", "@@:"),
            ("setLeadingSwipeActionsConfigurationProvider:", "v@:@"),
            ("trailingSwipeActionsConfigurationProvider", "@@:"),
            ("setTrailingSwipeActionsConfigurationProvider:", "v@:@"),
            ("itemSeparatorHandler", "@@:"),
            ("setItemSeparatorHandler:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionLayoutSectionOrthogonalScrollingProperties" => vec![
            ("init", "@@:"),
            ("initWithBounce:decelerationRate:", "@@:qq"),
            ("initWithCoder:", "@@:@"),
            ("bounce", "q@:"),
            ("setBounce:", "v@:q"),
            ("decelerationRate", "q@:"),
            ("setDecelerationRate:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewCellRegistration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("registrationWithCellClass:configurationHandler:", "@@:@@"),
            ("registrationWithCellNib:configurationHandler:", "@@:@@"),
            ("cellClass", "#@:"),
            ("cellNib", "@@:"),
            ("configurationHandler", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewCompositionalLayoutConfiguration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("scrollDirection", "q@:"),
            ("setScrollDirection:", "v@:q"),
            ("interSectionSpacing", "d@:"),
            ("setInterSectionSpacing:", "v@:d"),
            ("contentInsetsReference", "q@:"),
            ("setContentInsetsReference:", "v@:q"),
            ("boundarySupplementaryItems", "@@:"),
            ("setBoundarySupplementaryItems:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDiffableDataSource" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithCollectionView:cellProvider:", "@@:@@"),
            ("collectionView", "@@:"),
            ("cellProvider", "@@:"),
            ("supplementaryViewProvider", "@@:"),
            ("setSupplementaryViewProvider:", "v@:@"),
            ("reorderingHandlers", "@@:"),
            ("setReorderingHandlers:", "v@:@"),
            ("sectionSnapshotHandlers", "@@:"),
            ("setSectionSnapshotHandlers:", "v@:@"),
            ("applySnapshot:animatingDifferences:", "v@:@B"),
            ("applySnapshot:animatingDifferences:completion:", "v@:@B@"),
            ("applySnapshot:toSection:animatingDifferences:", "v@:@@B"),
            ("applySnapshot:toSection:animatingDifferences:completion:", "v@:@@B@"),
            ("applySnapshotUsingReloadData:", "v@:@"),
            ("applySnapshotUsingReloadData:completion:", "v@:@@"),
            ("snapshot", "@@:"),
            ("snapshotForSection:", "@@:@"),
            ("indexForSectionIdentifier:", "q@:@"),
            ("indexPathForItemIdentifier:", "@@:@"),
            ("itemIdentifierForIndexPath:", "@@:@"),
            ("sectionIdentifierForIndex:", "@@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDiffableDataSourceReference" => vec![
            ("initWithCollectionView:cellProvider:", "@@:@@"),
            ("collectionView", "@@:"),
            ("cellProvider", "@@:"),
            ("supplementaryViewProvider", "@@:"),
            ("reorderingHandlers", "@@:"),
            ("sectionSnapshotHandlers", "@@:"),
            ("applySnapshot:animatingDifferences:", "v@:@B"),
            ("applySnapshot:animatingDifferences:completion:", "v@:@B@"),
            ("applySnapshot:toSection:animatingDifferences:", "v@:@@B"),
            ("applySnapshot:toSection:animatingDifferences:completion:", "v@:@@B@"),
            ("applySnapshotUsingReloadData:", "v@:@"),
            ("applySnapshotUsingReloadData:completion:", "v@:@@"),
            ("snapshot", "@@:"),
            ("snapshotForSection:", "@@:@"),
            ("indexForSectionIdentifier:", "q@:@"),
            ("indexPathForItemIdentifier:", "@@:@"),
            ("itemIdentifierFor:", "@@:@"),
            ("sectionIdentifierFor:", "@@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDiffableDataSourceReorderingHandlers" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("canReorderItemHandler", "@@:"),
            ("setCanReorderItemHandler:", "v@:@"),
            ("willReorderHandler", "@@:"),
            ("setWillReorderHandler:", "v@:@"),
            ("didReorderHandler", "@@:"),
            ("setDidReorderHandler:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDiffableDataSourceSectionSnapshotHandlers" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("shouldExpandItemHandler", "@@:"),
            ("setShouldExpandItemHandler:", "v@:@"),
            ("shouldCollapseItemHandler", "@@:"),
            ("setShouldCollapseItemHandler:", "v@:@"),
            ("snapshotForExpandingParentItemHandler", "@@:"),
            ("setSnapshotForExpandingParentItemHandler:", "v@:@"),
            ("willExpandItemHandler", "@@:"),
            ("setWillExpandItemHandler:", "v@:@"),
            ("willCollapseItemHandler", "@@:"),
            ("setWillCollapseItemHandler:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewPlaceholder" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithInsertionIndexPath:reuseIdentifier:", "@@:@@"),
            ("cellUpdateHandler", "@@:"),
            ("setCellUpdateHandler:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewSupplementaryRegistration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("registrationWithSupplementaryClass:elementKind:configurationHandler:", "@@:@@@"),
            ("registrationWithSupplementaryNib:elementKind:configurationHandler:", "@@:@@@"),
            ("supplementaryClass", "#@:"),
            ("supplementaryNib", "@@:"),
            ("elementKind", "@@:"),
            ("configurationHandler", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewUpdateItem" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithAction:forIndexPathBeforeUpdate:forIndexPathAfterUpdate:", "@@:q@@"),
            ("updateAction", "q@:"),
            ("indexPathBeforeUpdate", "@@:"),
            ("indexPathAfterUpdate", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDropPlaceholder" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithInsertionIndexPath:reuseIdentifier:", "@@:@@"),
            ("initWithInsertionIndexPath:reuseIdentifier:previewParametersProvider:", "@@:@@@"),
            ("cellUpdateHandler", "@@:"),
            ("setCellUpdateHandler:", "v@:@"),
            ("previewParametersProvider", "@@:"),
            ("setPreviewParametersProvider:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewDropProposal" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithOperation:", "@@:q"),
            ("initWithDropOperation:", "@@:q"),
            ("initWithOperation:intent:", "@@:qq"),
            ("initWithDropOperation:intent:", "@@:qq"),
            ("operation", "q@:"),
            ("intent", "q@:"),
            ("isPrecise", "B@:"),
            ("precise", "B@:"),
            ("setPrecise:", "v@:B"),
            ("prefersFullSizePreview", "B@:"),
            ("setPrefersFullSizePreview:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewFlowLayoutInvalidationContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("invalidateFlowLayoutAttributes", "B@:"),
            ("setInvalidateFlowLayoutAttributes:", "v@:B"),
            ("invalidateFlowLayoutDelegateMetrics", "B@:"),
            ("setInvalidateFlowLayoutDelegateMetrics:", "v@:B"),
            ("invalidateEverything", "B@:"),
            ("setInvalidateEverything:", "v@:B"),
            ("invalidateDataSourceCounts", "B@:"),
            ("setInvalidateDataSourceCounts:", "v@:B"),
            ("contentOffsetAdjustment", "{CGPoint}@:"),
            ("setContentOffsetAdjustment:", "v@:{CGPoint}"),
            ("contentSizeAdjustment", "{CGSize}@:"),
            ("setContentSizeAdjustment:", "v@:{CGSize}"),
            ("invalidateItemsAtIndexPaths:", "v@:@"),
            ("invalidateSupplementaryElementsOfKind:atIndexPaths:", "v@:@@"),
            ("invalidateDecorationElementsOfKind:atIndexPaths:", "v@:@@"),
            ("invalidatedItemIndexPaths", "@@:"),
            ("invalidatedSupplementaryIndexPaths", "@@:"),
            ("invalidatedDecorationIndexPaths", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewFocusUpdateContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("previouslyFocusedIndexPath", "@@:"),
            ("setPreviouslyFocusedIndexPath:", "v@:@"),
            ("nextFocusedIndexPath", "@@:"),
            ("setNextFocusedIndexPath:", "v@:@"),
            ("previouslyFocusedView", "@@:"),
            ("setPreviouslyFocusedView:", "v@:@"),
            ("nextFocusedView", "@@:"),
            ("setNextFocusedView:", "v@:@"),
            ("focusHeading", "q@:"),
            ("setFocusHeading:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewListCell" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithFrame:", "@@:{CGRect}"),
            ("accessories", "@@:"),
            ("setAccessories:", "v@:@"),
            ("defaultContentConfiguration", "@@:"),
            ("setDefaultContentConfiguration:", "v@:@"),
            ("separatorLayoutGuide", "@@:"),
            ("setSeparatorLayoutGuide:", "v@:@"),
            ("indentationLevel", "q@:"),
            ("setIndentationLevel:", "v@:q"),
            ("indentationWidth", "d@:"),
            ("setIndentationWidth:", "v@:d"),
            ("indentsAccessories", "B@:"),
            ("setIndentsAccessories:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollectionViewTransitionLayout" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithCurrentLayout:nextLayout:", "@@:@@"),
            ("currentLayout", "@@:"),
            ("nextLayout", "@@:"),
            ("transitionProgress", "d@:"),
            ("setTransitionProgress:", "v@:d"),
            ("updateValue:forAnimatedKey:", "v@:d@"),
            ("valueForAnimatedKey:", "d@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICollisionBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItems:", "@@:@"),
            ("items", "@@:"),
            ("addItem:", "v@:@"),
            ("removeItem:", "v@:@"),
            ("collisionMode", "Q@:"),
            ("setCollisionMode:", "v@:Q"),
            ("collisionDelegate", "@@:"),
            ("setCollisionDelegate:", "v@:@"),
            ("translatesReferenceBoundsIntoBoundary", "B@:"),
            ("setTranslatesReferenceBoundsIntoBoundary:", "v@:B"),
            ("setTranslatesReferenceBoundsIntoBoundaryWithInsets:", "v@:{UIEdgeInsets}"),
            ("setTranslatesReferenceBoundsIntoBoundaryWith:", "v@:{UIEdgeInsets}"),
            ("addBoundaryWithIdentifier:forPath:", "v@:@@"),
            ("addBoundaryWithIdentifier:fromPoint:toPoint:", "v@:@{CGPoint}{CGPoint}"),
            ("addBoundaryWithIdentifier:from:to:", "v@:@{CGPoint}{CGPoint}"),
            ("boundaryIdentifiers", "@@:"),
            ("boundaryWithIdentifier:", "@@:@"),
            ("removeBoundaryWithIdentifier:", "v@:@"),
            ("removeAllBoundaries", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIColorEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithColor:", "@@:@"),
            ("effectWithColor:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIColorPickerViewController" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithNibName:bundle:", "@@:@@"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("selectedColor", "@@:"),
            ("setSelectedColor:", "v@:@"),
            ("supportsAlpha", "B@:"),
            ("setSupportsAlpha:", "v@:B"),
            ("supportsEyedropper", "B@:"),
            ("setSupportsEyedropper:", "v@:B"),
            ("maximumLinearExposure", "d@:"),
            ("setMaximumLinearExposure:", "v@:d"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIGravityBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItems:", "@@:@"),
            ("items", "@@:"),
            ("addItem:", "v@:@"),
            ("removeItem:", "v@:@"),
            ("gravityDirection", "{CGVector=dd}@:"),
            ("setGravityDirection:", "v@:{CGVector=dd}"),
            ("angle", "d@:"),
            ("setAngle:", "v@:d"),
            ("magnitude", "d@:"),
            ("setMagnitude:", "v@:d"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPushBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItems:mode:", "@@:@Q"),
            ("items", "@@:"),
            ("addItem:", "v@:@"),
            ("removeItem:", "v@:@"),
            ("mode", "Q@:"),
            ("pushDirection", "{CGVector=dd}@:"),
            ("setPushDirection:", "v@:{CGVector=dd}"),
            ("angle", "d@:"),
            ("setAngle:", "v@:d"),
            ("magnitude", "d@:"),
            ("setMagnitude:", "v@:d"),
            ("isActive", "B@:"),
            ("active", "B@:"),
            ("setActive:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIColorWell" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithFrame:", "@@:{CGRect}"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("selectedColor", "@@:"),
            ("setSelectedColor:", "v@:@"),
            ("supportsAlpha", "B@:"),
            ("setSupportsAlpha:", "v@:B"),
            ("supportsEyedropper", "B@:"),
            ("maximumLinearExposure", "d@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICommandAlternate" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTitle:action:modifierFlags:", "@@:@@Q"),
            ("alternateWithTitle:action:modifierFlags:", "@@:@@Q"),
            ("title", "@@:"),
            ("action", "@@:"),
            ("modifierFlags", "Q@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContentUnavailableButtonProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("isEnabled", "B@:"),
            ("enabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("menu", "@@:"),
            ("setMenu:", "v@:@"),
            ("primaryAction", "@@:"),
            ("setPrimaryAction:", "v@:@"),
            ("role", "@@:"),
            ("setRole:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContentUnavailableConfiguration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("emptyConfiguration", "@@:"),
            ("loadingConfiguration", "@@:"),
            ("searchConfiguration", "@@:"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("imageProperties", "@@:"),
            ("setImageProperties:", "v@:@"),
            ("attributedText", "@@:"),
            ("setAttributedText:", "v@:@"),
            ("textProperties", "@@:"),
            ("setTextProperties:", "v@:@"),
            ("secondaryAttributedText", "@@:"),
            ("setSecondaryAttributedText:", "v@:@"),
            ("secondaryTextProperties", "@@:"),
            ("setSecondaryTextProperties:", "v@:@"),
            ("button", "@@:"),
            ("setButton:", "v@:@"),
            ("buttonProperties", "@@:"),
            ("setButtonProperties:", "v@:@"),
            ("secondaryButton", "@@:"),
            ("setSecondaryButton:", "v@:@"),
            ("secondaryButtonProperties", "@@:"),
            ("setSecondaryButtonProperties:", "v@:@"),
            ("background", "@@:"),
            ("setBackground:", "v@:@"),
            ("text", "@@:"),
            ("setText:", "v@:@"),
            ("secondaryText", "@@:"),
            ("setSecondaryText:", "v@:@"),
            ("alignment", "q@:"),
            ("setAlignment:", "v@:q"),
            ("axesPreservingSuperviewLayoutMargins", "Q@:"),
            ("setAxesPreservingSuperviewLayoutMargins:", "v@:Q"),
            ("directionalLayoutMargins", "{NSDirectionalEdgeInsets=dddd}@:"),
            ("setDirectionalLayoutMargins:", "v@:{NSDirectionalEdgeInsets=dddd}"),
            ("imageToTextPadding", "d@:"),
            ("setImageToTextPadding:", "v@:d"),
            ("textToSecondaryTextPadding", "d@:"),
            ("setTextToSecondaryTextPadding:", "v@:d"),
            ("textToButtonPadding", "d@:"),
            ("setTextToButtonPadding:", "v@:d"),
            ("buttonToSecondaryButtonPadding", "d@:"),
            ("setButtonToSecondaryButtonPadding:", "v@:d"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContentUnavailableConfigurationState" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTraitCollection:", "@@:@"),
            ("traitCollection", "@@:"),
            ("setTraitCollection:", "v@:@"),
            ("searchText", "@@:"),
            ("setSearchText:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContentUnavailableImageProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("tintColor", "@@:"),
            ("setTintColor:", "v@:@"),
            ("preferredSymbolConfiguration", "@@:"),
            ("setPreferredSymbolConfiguration:", "v@:@"),
            ("maximumSize", "{CGSize=dd}@:"),
            ("setMaximumSize:", "v@:{CGSize=dd}"),
            ("cornerRadius", "d@:"),
            ("setCornerRadius:", "v@:d"),
            ("accessibilityIgnoresInvertColors", "B@:"),
            ("setAccessibilityIgnoresInvertColors:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContentUnavailableTextProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("font", "@@:"),
            ("setFont:", "v@:@"),
            ("color", "@@:"),
            ("setColor:", "v@:@"),
            ("lineBreakMode", "q@:"),
            ("setLineBreakMode:", "v@:q"),
            ("numberOfLines", "q@:"),
            ("setNumberOfLines:", "v@:q"),
            ("adjustsFontSizeToFitWidth", "B@:"),
            ("setAdjustsFontSizeToFitWidth:", "v@:B"),
            ("minimumScaleFactor", "d@:"),
            ("setMinimumScaleFactor:", "v@:d"),
            ("allowsDefaultTighteningForTruncation", "B@:"),
            ("setAllowsDefaultTighteningForTruncation:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContextMenuInteraction" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithDelegate:", "@@:@"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("menuAppearance", "q@:"),
            ("setMenuAppearance:", "v@:q"),
            ("appearance", "q@:"),
            ("setAppearance:", "v@:q"),
            ("dismissMenu", "v@:"),
            ("updateVisibleMenuWithBlock:", "v@:@"),
            ("updateVisibleMenu:", "v@:@"),
            ("locationInView:", "{CGPoint=dd}@:@"),
            ("locationIn:", "{CGPoint=dd}@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContextMenuSystem" => vec![
            ("shared", "@@:"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("setNeedsRebuild", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIContextualAction" => vec![
            ("contextualActionWithStyle:title:handler:", "@@:q@@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithStyle:title:handler:", "@@:q@@"),
            ("style", "q@:"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("handler", "@@:"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("backgroundColor", "@@:"),
            ("setBackgroundColor:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIConversationContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("entries", "@@:"),
            ("setEntries:", "v@:@"),
            ("participantNameByIdentifier", "@@:"),
            ("setParticipantNameByIdentifier:", "v@:@"),
            ("responsePrimaryRecipientIdentifiers", "@@:"),
            ("setResponsePrimaryRecipientIdentifiers:", "v@:@"),
            ("selfIdentifiers", "@@:"),
            ("setSelfIdentifiers:", "v@:@"),
            ("threadIdentifier", "@@:"),
            ("setThreadIdentifier:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICornerConfiguration" => vec![
            ("capsuleConfiguration", "@@:"),
            ("capsuleConfigurationWithMaximumRadius:", "@@:d"),
            ("configurationWithRadius:", "@@:d"),
            ("configurationWithTopLeftRadius:topRightRadius:bottomLeftRadius:bottomRightRadius:", "@@:dddd"),
            ("configurationWithUniformBottomRadius:topLeftRadius:topRightRadius:", "@@:ddd"),
            ("configurationWithUniformLeftRadius:topRightRadius:bottomRightRadius:", "@@:ddd"),
            ("configurationWithUniformLeftRadius:uniformRightRadius:", "@@:dd"),
            ("configurationWithUniformRadius:", "@@:d"),
            ("configurationWithUniformRightRadius:topLeftRadius:bottomLeftRadius:", "@@:ddd"),
            ("configurationWithUniformTopRadius:bottomLeftRadius:bottomRightRadius:", "@@:ddd"),
            ("configurationWithUniformTopRadius:uniformBottomRadius:", "@@:dd"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("kind", "q@:"),
            ("topLeftRadius", "d@:"),
            ("topRightRadius", "d@:"),
            ("bottomLeftRadius", "d@:"),
            ("bottomRightRadius", "d@:"),
            ("maximumRadius", "d@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UICornerRadius" => vec![
            ("fixedRadius:", "@@:d"),
            ("fixed:", "@@:d"),
            ("containerConcentricRadius", "@@:"),
            ("containerConcentricRadiusWithMinimum:", "@@:d"),
            ("containerConcentricMinimum:", "@@:d"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("kind", "q@:"),
            ("radius", "d@:"),
            ("minimumRadius", "d@:"),
            ("isContainerConcentric", "B@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDocumentProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithURL:", "@@:@"),
            ("initWithUrl:", "@@:@"),
            ("initWithMetadata:", "@@:@"),
            ("url", "@@:"),
            ("URL", "@@:"),
            ("setUrl:", "v@:@"),
            ("setURL:", "v@:@"),
            ("metadata", "@@:"),
            ("setMetadata:", "v@:@"),
            ("wantsIconRepresentation", "B@:"),
            ("setWantsIconRepresentation:", "v@:B"),
            ("activityViewControllerProvider", "@@:"),
            ("setActivityViewControllerProvider:", "v@:@"),
            ("dragItemsProvider", "@@:"),
            ("setDragItemsProvider:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDocumentViewController" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithDocument:", "@@:@"),
            ("document", "@@:"),
            ("setDocument:", "v@:@"),
            ("launchOptions", "@@:"),
            ("setLaunchOptions:", "v@:@"),
            ("primaryAction", "@@:"),
            ("setPrimaryAction:", "v@:@"),
            ("secondaryAction", "@@:"),
            ("setSecondaryAction:", "v@:@"),
            ("backgroundAccessoryView", "@@:"),
            ("setBackgroundAccessoryView:", "v@:@"),
            ("foregroundAccessoryView", "@@:"),
            ("setForegroundAccessoryView:", "v@:@"),
            ("browserViewController", "@@:"),
            ("setBrowserViewController:", "v@:@"),
            ("documentTargetView", "@@:"),
            ("setDocumentTargetView:", "v@:@"),
            ("undoRedoItemGroup", "@@:"),
            ("setUndoRedoItemGroup:", "v@:@"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("createDocumentActionWithIntent:", "@@:@"),
            ("openDocumentCompletionHandler:", "v@:@"),
            ("documentDidOpen", "v@:"),
            ("navigationItemDidUpdate", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDragPreview" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithView:", "@@:@"),
            ("initWithView:parameters:", "@@:@@"),
            ("initWithForURL:", "@@:@"),
            ("initWithFor:", "@@:@"),
            ("initWithForURL:title:", "@@:@@"),
            ("initWithFor:title:", "@@:@@"),
            ("previewForURL:", "@@:@"),
            ("previewForUrl:", "@@:@"),
            ("previewForURL:title:", "@@:@@"),
            ("view", "@@:"),
            ("parameters", "@@:"),
            ("url", "@@:"),
            ("URL", "@@:"),
            ("title", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDragPreviewParameters" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTextLineRects:", "@@:@"),
            ("textLineRects", "@@:"),
            ("backgroundColor", "@@:"),
            ("setBackgroundColor:", "v@:@"),
            ("visiblePath", "@@:"),
            ("setVisiblePath:", "v@:@"),
            ("shadowPath", "@@:"),
            ("setShadowPath:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDragPreviewTarget" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContainer:center:", "@@:@{CGPoint=dd}"),
            ("initWithContainer:center:transform:", "@@:@{CGPoint=dd}{CGAffineTransform=dddddd}"),
            ("container", "@@:"),
            ("center", "{CGPoint=dd}@:"),
            ("transform", "{CGAffineTransform=dddddd}@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDynamicAnimator" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithReferenceView:", "@@:@"),
            ("initWithCollectionViewLayout:", "@@:@"),
            ("referenceView", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("behaviors", "@@:"),
            ("addBehavior:", "v@:@"),
            ("removeBehavior:", "v@:@"),
            ("removeAllBehaviors", "v@:"),
            ("isRunning", "B@:"),
            ("running", "B@:"),
            ("elapsedTime", "d@:"),
            ("updateItemUsingCurrentState:", "v@:@"),
            ("itemsInRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("itemsIn:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("layoutAttributesForCellAtIndexPath:", "@@:@"),
            ("layoutAttributesForCellAt:", "@@:@"),
            ("layoutAttributesForSupplementaryViewOfKind:atIndexPath:", "@@:@@"),
            ("layoutAttributesForSupplementaryViewOfKind:at:", "@@:@@"),
            ("layoutAttributesForDecorationViewOfKind:atIndexPath:", "@@:@@"),
            ("layoutAttributesForDecorationViewOfKind:at:", "@@:@@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDynamicItemBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItems:", "@@:@"),
            ("items", "@@:"),
            ("addItem:", "v@:@"),
            ("removeItem:", "v@:@"),
            ("childBehaviors", "@@:"),
            ("addChildBehavior:", "v@:@"),
            ("removeChildBehavior:", "v@:@"),
            ("dynamicAnimator", "@@:"),
            ("willMoveToAnimator:", "v@:@"),
            ("willMoveTo:", "v@:@"),
            ("action", "@@:"),
            ("setAction:", "v@:@"),
            ("allowsRotation", "B@:"),
            ("setAllowsRotation:", "v@:B"),
            ("anchored", "B@:"),
            ("isAnchored", "B@:"),
            ("setAnchored:", "v@:B"),
            ("density", "d@:"),
            ("setDensity:", "v@:d"),
            ("elasticity", "d@:"),
            ("setElasticity:", "v@:d"),
            ("friction", "d@:"),
            ("setFriction:", "v@:d"),
            ("resistance", "d@:"),
            ("setResistance:", "v@:d"),
            ("angularResistance", "d@:"),
            ("setAngularResistance:", "v@:d"),
            ("charge", "d@:"),
            ("setCharge:", "v@:d"),
            ("addLinearVelocity:forItem:", "v@:{CGVector=dd}@"),
            ("addLinearVelocity:for:", "v@:{CGVector=dd}@"),
            ("linearVelocityForItem:", "{CGVector=dd}@:@"),
            ("linearVelocityFor:", "{CGVector=dd}@:@"),
            ("addAngularVelocity:forItem:", "v@:d@"),
            ("addAngularVelocity:for:", "v@:d@"),
            ("angularVelocityForItem:", "d@:@"),
            ("angularVelocityFor:", "d@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIDynamicItemGroup" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItems:", "@@:@"),
            ("items", "@@:"),
            ("bounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("setBounds:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("center", "{CGPoint=dd}@:"),
            ("setCenter:", "v@:{CGPoint=dd}"),
            ("transform", "{CGAffineTransform=dddddd}@:"),
            ("setTransform:", "v@:{CGAffineTransform=dddddd}"),
            ("collisionBoundsType", "q@:"),
            ("collisionBoundingPath", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIEditMenuConfiguration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithIdentifier:sourcePoint:", "@@:@@"),
            ("configurationWithIdentifier:sourcePoint:", "@@:@@"),
            ("identifier", "@@:"),
            ("sourcePoint", "{CGPoint=dd}@:"),
            ("preferredArrowDirection", "q@:"),
            ("setPreferredArrowDirection:", "v@:q"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIEventAttribution" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithSourceIdentifier:destinationURL:sourceDescription:purchaser:", "@@:@@@@"),
            ("sourceIdentifier", "@@:"),
            ("destinationURL", "@@:"),
            ("sourceDescription", "@@:"),
            ("purchaser", "@@:"),
            ("reportEndpoint", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIFieldBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("dragField", "@@:"),
            ("electricField", "@@:"),
            ("magneticField", "@@:"),
            ("springField", "@@:"),
            ("vortexField", "@@:"),
            ("noiseFieldSmoothness:animationSpeed:", "@@:dd"),
            ("noiseFieldWithSmoothness:animationSpeed:", "@@:dd"),
            ("turbulenceFieldSmoothness:animationSpeed:", "@@:dd"),
            ("turbulenceFieldWithSmoothness:animationSpeed:", "@@:dd"),
            ("radialGravityFieldPosition:", "@@:{CGPoint=dd}"),
            ("radialGravityFieldWithPosition:", "@@:{CGPoint=dd}"),
            ("linearGravityFieldDirection:", "@@:{CGVector=dd}"),
            ("linearGravityFieldWithVector:", "@@:{CGVector=dd}"),
            ("velocityFieldDirection:", "@@:{CGVector=dd}"),
            ("velocityFieldWithVector:", "@@:{CGVector=dd}"),
            ("fieldEvaluationBlock:", "@@:@"),
            ("fieldWithEvaluationBlock:", "@@:@"),
            ("items", "@@:"),
            ("addItem:", "v@:@"),
            ("removeItem:", "v@:@"),
            ("position", "{CGPoint=dd}@:"),
            ("setPosition:", "v@:{CGPoint=dd}"),
            ("direction", "{CGVector=dd}@:"),
            ("setDirection:", "v@:{CGVector=dd}"),
            ("region", "@@:"),
            ("setRegion:", "v@:@"),
            ("strength", "d@:"),
            ("setStrength:", "v@:d"),
            ("falloff", "d@:"),
            ("setFalloff:", "v@:d"),
            ("minimumRadius", "d@:"),
            ("setMinimumRadius:", "v@:d"),
            ("smoothness", "d@:"),
            ("setSmoothness:", "v@:d"),
            ("animationSpeed", "d@:"),
            ("setAnimationSpeed:", "v@:d"),
            ("fieldEvaluationBlock", "@@:"),
            ("setFieldEvaluationBlock:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIFocusEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("effect", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIFocusHaloEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("effect", "@@:"),
            ("initWithPath:", "@@:@"),
            ("initWithRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("initWithRoundedRect:cornerRadius:curve:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}dq"),
            ("effectWithPath:", "@@:@"),
            ("effectWithRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("effectWithRoundedRect:cornerRadius:curve:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}dq"),
            ("initWithRawValue:", "@@:q"),
            ("path", "@@:"),
            ("rect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("cornerRadius", "d@:"),
            ("curve", "q@:"),
            ("containerView", "@@:"),
            ("setContainerView:", "v@:@"),
            ("referenceView", "@@:"),
            ("setReferenceView:", "v@:@"),
            ("position", "q@:"),
            ("setPosition:", "v@:q"),
            ("automatic", "q@:"),
            ("outside", "q@:"),
            ("inside", "q@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIFocusMovementHint" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithMovementDirection:translation:rotation:interactionTransform:perspectiveTransform:", "@@:{CGVector=dd}{CGVector=dd}{CGVector=dd}{CATransform3D=dddddddddddddddd}{CATransform3D=dddddddddddddddd}"),
            ("movementDirection", "{CGVector=dd}@:"),
            ("setMovementDirection:", "v@:{CGVector=dd}"),
            ("translation", "{CGVector=dd}@:"),
            ("setTranslation:", "v@:{CGVector=dd}"),
            ("rotation", "{CGVector=dd}@:"),
            ("setRotation:", "v@:{CGVector=dd}"),
            ("interactionTransform", "{CATransform3D=dddddddddddddddd}@:"),
            ("setInteractionTransform:", "v@:{CATransform3D=dddddddddddddddd}"),
            ("perspectiveTransform", "{CATransform3D=dddddddddddddddd}@:"),
            ("setPerspectiveTransform:", "v@:{CATransform3D=dddddddddddddddd}"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIHinge" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithAngle:status:", "@@:dq"),
            ("initWithRawValue:", "@@:q"),
            ("angle", "d@:"),
            ("setAngle:", "v@:d"),
            ("status", "q@:"),
            ("setStatus:", "v@:q"),
            ("unknown", "q@:"),
            ("closed", "q@:"),
            ("partiallyOpen", "q@:"),
            ("fullyOpen", "q@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIHoverAutomaticEffect" | "UIHoverHighlightEffect" | "UIHoverLiftEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("kind", "q@:"),
            ("automatic", "B@:"),
            ("highlight", "B@:"),
            ("lift", "B@:"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIHoverStyle" => vec![
            ("automaticStyle", "@@:"),
            ("styleWithEffect:shape:", "@@:@@"),
            ("styleWithShape:", "@@:@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithEffect:shape:", "@@:@@"),
            ("initWithShape:", "@@:@"),
            ("effect", "@@:"),
            ("shape", "@@:"),
            ("isEnabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIHoverEffectLayer" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContainerView:style:", "@@:@@"),
            ("containerView", "@@:"),
            ("hoverStyle", "@@:"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPencilHoverPose" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("location", "{CGPoint=dd}@:"),
            ("zOffset", "d@:"),
            ("altitudeAngle", "d@:"),
            ("azimuthAngle", "d@:"),
            ("azimuthUnitVector", "{CGPoint=dd}@:"),
            ("rollAngle", "d@:"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIFocusGuide" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("enabled", "B@:"),
            ("isEnabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("preferredFocusEnvironments", "@@:"),
            ("setPreferredFocusEnvironments:", "v@:@"),
            ("preferredFocusedView", "@@:"),
            ("setPreferredFocusedView:", "v@:@"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPointerHoverEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("preferredTintMode", "q@:"),
            ("setPreferredTintMode:", "v@:q"),
            ("prefersShadow", "B@:"),
            ("setPrefersShadow:", "v@:B"),
            ("prefersScaledContent", "B@:"),
            ("setPrefersScaledContent:", "v@:B"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPointerHighlightEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithPreview:", "@@:@"),
            ("effectWithPreview:", "@@:@"),
            ("preview", "@@:"),
            ("setPreview:", "v@:@"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPointerLiftEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithPreview:", "@@:@"),
            ("effectWithPreview:", "@@:@"),
            ("preview", "@@:"),
            ("setPreview:", "v@:@"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPointerShape" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("shapeWithRoundedRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("shapeWithRoundedRect:cornerRadius:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}d"),
            ("shapeWithPath:", "@@:@"),
            ("beamWithPreferredLength:axis:", "@@:dq"),
            ("shapeKind", "q@:"),
            ("rectX", "d@:"),
            ("rectY", "d@:"),
            ("rectWidth", "d@:"),
            ("rectHeight", "d@:"),
            ("cornerRadius", "d@:"),
            ("path", "@@:"),
            ("beamLength", "d@:"),
            ("axis", "q@:"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPointerStyle" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithEffect:shape:", "@@:@@"),
            ("initWithShape:constrainedAxes:", "@@:@q"),
            ("systemPointerStyle", "@@:"),
            ("hiddenPointerStyle", "@@:"),
            ("styleWithEffect:shape:", "@@:@@"),
            ("styleWithShape:constrainedAxes:", "@@:@q"),
            ("effect", "@@:"),
            ("shape", "@@:"),
            ("constrainedAxes", "q@:"),
            ("hidden", "B@:"),
            ("isHidden", "B@:"),
            ("system", "B@:"),
            ("isSystem", "B@:"),
            ("accessories", "@@:"),
            ("setAccessories:", "v@:@"),
            ("copyWithZone:", "@@:^v"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPopoverBackgroundView" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithFrame:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("frame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("setFrame:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("bounds", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("arrowDirection", "Q@:"),
            ("setArrowDirection:", "v@:Q"),
            ("arrowOffset", "d@:"),
            ("setArrowOffset:", "v@:d"),
            ("wantsDefaultContentAppearance", "B@:"),
            ("setWantsDefaultContentAppearance:", "v@:B"),
            ("arrowBase", "d@:"),
            ("arrowHeight", "d@:"),
            ("contentViewInsets", "{UIEdgeInsets=dddd}@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPopoverController" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContentViewController:", "@@:@"),
            ("contentViewController", "@@:"),
            ("setContentViewController:", "v@:@"),
            ("setContentViewController:animated:", "v@:@B"),
            ("contentView", "@@:"),
            ("setContentView:animated:", "v@:@B"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("backgroundColor", "@@:"),
            ("setBackgroundColor:", "v@:@"),
            ("popoverBackgroundViewClass", "#@:"),
            ("backgroundViewClass", "#@:"),
            ("setPopoverBackgroundViewClass:", "v@:#"),
            ("passthroughViews", "@@:"),
            ("setPassthroughViews:", "v@:@"),
            ("popoverContentSize", "{CGSize=dd}@:"),
            ("contentSize", "{CGSize=dd}@:"),
            ("setPopoverContentSize:", "v@:{CGSize=dd}"),
            ("setPopoverContentSize:animated:", "v@:{CGSize=dd}B"),
            ("setContentSize:animated:", "v@:{CGSize=dd}B"),
            ("popoverLayoutMargins", "{UIEdgeInsets=dddd}@:"),
            ("layoutMargins", "{UIEdgeInsets=dddd}@:"),
            ("setPopoverLayoutMargins:", "v@:{UIEdgeInsets=dddd}"),
            ("popoverArrowDirection", "Q@:"),
            ("arrowDirection", "Q@:"),
            ("isPopoverVisible", "B@:"),
            ("popoverVisible", "B@:"),
            ("presentPopoverFromRect:inView:permittedArrowDirections:animated:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}@QB"),
            ("presentPopoverFromBarButtonItem:permittedArrowDirections:animated:", "v@:@QB"),
            ("presentFrom:permittedArrowDirections:animated:", "v@:@QB"),
            ("presentFrom:in:permittedArrowDirections:animated:", "v@:@@QB"),
            ("dismissPopoverAnimated:", "v@:B"),
            ("dismissAnimated:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPressesEvent" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("type", "q@:"),
            ("subtype", "q@:"),
            ("timestamp", "d@:"),
            ("allPresses", "@@:"),
            ("pressesForGestureRecognizer:", "@@:@"),
            ("pressesFor:", "@@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPreviewAction" => vec![
            ("actionWithTitle:style:handler:", "@@:@q@?"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTitle:style:handler:", "@@:@q@?"),
            ("title", "@@:"),
            ("style", "q@:"),
            ("handler", "@@:"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPreviewActionGroup" => vec![
            ("actionGroupWithTitle:style:actions:", "@@:@q@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTitle:style:actions:", "@@:@q@"),
            ("title", "@@:"),
            ("style", "q@:"),
            ("actions", "@@:"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPreviewInteraction" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithView:", "@@:@"),
            ("view", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("cancelInteraction", "v@:"),
            ("cancel", "v@:"),
            ("locationInCoordinateSpace:", "{CGPoint=dd}@:@"),
            ("locationIn:", "{CGPoint=dd}@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrintPageRenderer" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("headerHeight", "d@:"),
            ("setHeaderHeight:", "v@:d"),
            ("footerHeight", "d@:"),
            ("setFooterHeight:", "v@:d"),
            ("paperRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("printableRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("numberOfPages", "q@:"),
            ("printFormatters", "@@:"),
            ("setPrintFormatters:", "v@:@"),
            ("addPrintFormatter:startingAtPageAtIndex:", "v@:@q"),
            ("addPrintFormatter:startingAtPageAt:", "v@:@q"),
            ("printFormattersForPageAtIndex:", "@@:q"),
            ("printFormattersForPageAt:", "@@:q"),
            ("prepareForDrawingPages:", "v@:{_NSRange=QQ}"),
            ("drawPageAtIndex:inRect:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawPageAt:in:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawContentForPageAtIndex:inRect:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawContentForPageAt:in:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawHeaderForPageAtIndex:inRect:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawHeaderForPageAt:in:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawFooterForPageAtIndex:inRect:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawFooterForPageAt:in:", "v@:q{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("drawPrintFormatter:forPageAtIndex:", "v@:@q"),
            ("drawPrintFormatter:forPageAt:", "v@:@q"),
            ("currentRenderingQualityForRequestedRenderingQuality:", "q@:q"),
            ("currentRenderingQualityForRequested:", "q@:q"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrintPaper" => vec![
            ("bestPaperForPageSize:withPapersFromArray:", "@@:{CGSize=dd}@"),
            ("bestPaperForPageSize:withPapersFrom:", "@@:{CGSize=dd}@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("paperSize", "{CGSize=dd}@:"),
            ("printableRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("printRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrintServiceExtension" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("printerDestinationsForPrintInfo:", "@@:@"),
            ("printerDestinationsFor:", "@@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrinter" => vec![
            ("printerWithURL:", "@@:@"),
            ("printerWithUrl:", "@@:@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithURL:", "@@:@"),
            ("initWithUrl:", "@@:@"),
            ("url", "@@:"),
            ("URL", "@@:"),
            ("displayName", "@@:"),
            ("displayLocation", "@@:"),
            ("makeAndModel", "@@:"),
            ("supportsColor", "B@:"),
            ("supportsDuplex", "B@:"),
            ("supportedJobTypes", "Q@:"),
            ("contactPrinter:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrinterDestination" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithURL:", "@@:@"),
            ("initWithUrl:", "@@:@"),
            ("url", "@@:"),
            ("URL", "@@:"),
            ("setURL:", "v@:@"),
            ("setUrl:", "v@:@"),
            ("displayName", "@@:"),
            ("setDisplayName:", "v@:@"),
            ("txtRecord", "@@:"),
            ("setTxtRecord:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIPrinterPickerController" => vec![
            ("printerPickerControllerWithInitiallySelectedPrinter:", "@@:@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithInitiallySelectedPrinter:", "@@:@"),
            ("selectedPrinter", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("presentAnimated:completionHandler:", "v@:B@"),
            ("presentFrom:animated:completionHandler:", "v@:@B@"),
            ("presentFrom:in:animated:completionHandler:", "v@:@@B@"),
            ("presentFromBarButtonItem:animated:completionHandler:", "v@:@B@"),
            ("presentFromRect:inView:animated:completionHandler:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}@B@"),
            ("dismissAnimated:", "v@:B"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIRegion" => vec![
            ("infiniteRegion", "@@:"),
            ("infinite", "@@:"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithRadius:", "@@:d"),
            ("initWithSize:", "@@:{CGSize=dd}"),
            ("inverseRegion", "@@:"),
            ("inverse", "@@:"),
            ("regionByUnionWithRegion:", "@@:@"),
            ("byUnionWith:", "@@:@"),
            ("regionByIntersectionWithRegion:", "@@:@"),
            ("byIntersectionWith:", "@@:@"),
            ("regionByDifferenceFromRegion:", "@@:@"),
            ("byDifferenceFrom:", "@@:@"),
            ("containsPoint:", "B@:{CGPoint=dd}"),
            ("contains:", "B@:{CGPoint=dd}"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIResolvedShape" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithShape:path:boundingRect:", "@@:@@{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("shape", "@@:"),
            ("setShape:", "v@:@"),
            ("path", "@@:"),
            ("setPath:", "v@:@"),
            ("boundingRect", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("setBoundingRect:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("shapeByApplyingInset:", "@@:d"),
            ("shapeByApplyingInsets:", "@@:{NSDirectionalEdgeInsets=dddd}"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneAccessory" => vec![
            ("cameraCaptureSceneConfiguration:", "@@:@"),
            ("cameraCaptureSceneConfiguration:userInfo:", "@@:@@"),
            ("externalNonInteractiveSceneConfiguration:", "@@:@"),
            ("externalNonInteractiveSceneConfiguration:userInfo:", "@@:@@"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithCameraCaptureSceneConfiguration:", "@@:@"),
            ("initWithCameraCaptureSceneConfiguration:userInfo:", "@@:@@"),
            ("initWithExternalNonInteractiveSceneConfiguration:", "@@:@"),
            ("initWithExternalNonInteractiveSceneConfiguration:userInfo:", "@@:@@"),
            ("kind", "q@:"),
            ("accessoryKind", "q@:"),
            ("isCameraCapture", "B@:"),
            ("isExternalNonInteractive", "B@:"),
            ("sceneConfiguration", "@@:"),
            ("setSceneConfiguration:", "v@:@"),
            ("userInfo", "@@:"),
            ("setUserInfo:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneAccessoryRegistration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithAvailable:enabled:", "@@:BB"),
            ("isAvailable", "B@:"),
            ("available", "B@:"),
            ("setAvailable:", "v@:B"),
            ("isEnabled", "B@:"),
            ("enabled", "B@:"),
            ("setEnabled:", "v@:B"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneActivationRequestOptions" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithRequestingScene:", "@@:@"),
            ("initWithRequestingScene:collectionJoinBehavior:", "@@:@q"),
            ("requestingScene", "@@:"),
            ("setRequestingScene:", "v@:@"),
            ("collectionJoinBehavior", "q@:"),
            ("setCollectionJoinBehavior:", "v@:q"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneClosureConfirmation" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTitle:message:actions:", "@@:@@@"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("message", "@@:"),
            ("setMessage:", "v@:@"),
            ("actions", "@@:"),
            ("setActions:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneDestructionCondition" => vec![
            ("systemDisconnection", "@@:"),
            ("userInitiatedDismissal", "@@:"),
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneDestructionRequestOptions" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithConditions:", "@@:@"),
            ("conditions", "@@:"),
            ("setConditions:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneOpenExternalURLOptions" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("universalLinksOnly", "B@:"),
            ("setUniversalLinksOnly:", "v@:B"),
            ("eventAttribution", "@@:"),
            ("setEventAttribution:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneOpenURLOptions" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("sourceApplication", "@@:"),
            ("setSourceApplication:", "v@:@"),
            ("annotation", "@@:"),
            ("setAnnotation:", "v@:@"),
            ("openInPlace", "B@:"),
            ("setOpenInPlace:", "v@:B"),
            ("eventAttribution", "@@:"),
            ("setEventAttribution:", "v@:@"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneSizeRestrictions" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("minimumSize", "{CGSize=dd}@:"),
            ("setMinimumSize:", "v@:{CGSize=dd}"),
            ("maximumSize", "{CGSize=dd}@:"),
            ("setMaximumSize:", "v@:{CGSize=dd}"),
            ("allowsFullScreen", "B@:"),
            ("setAllowsFullScreen:", "v@:B"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISceneWindowingBehaviors" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("isClosable", "B@:"),
            ("closable", "B@:"),
            ("setClosable:", "v@:B"),
            ("isMiniaturizable", "B@:"),
            ("miniaturizable", "B@:"),
            ("setMiniaturizable:", "v@:B"),
            ("copyWithZone:", "@@:"),
            ("copy", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIScreenshotService" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("windowScene", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIScribbleInteraction" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithDelegate:", "@@:@"),
            ("delegate", "@@:"),
            ("isHandlingWriting", "B@:"),
            ("handlingWriting", "B@:"),
            ("isPencilInputExpected", "B@:"),
            ("pencilInputExpected", "B@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIScrollEdgeEffect" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("automatic", "q@:"),
            ("soft", "q@:"),
            ("hard", "q@:"),
            ("style", "q@:"),
            ("setStyle:", "v@:q"),
            ("isHidden", "B@:"),
            ("hidden", "B@:"),
            ("setHidden:", "v@:B"),
            ("setIsHidden:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIScrollEdgeElementContainerInteraction" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithScrollView:edge:", "@@:@Q"),
            ("scrollView", "@@:"),
            ("edge", "Q@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchContainerViewController" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithNibName:bundle:", "@@:@@"),
            ("initWithSearchController:", "@@:@"),
            ("searchController", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchDisplayController" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithSearchBar:contentsController:", "@@:@@"),
            ("searchBar", "@@:"),
            ("searchContentsController", "@@:"),
            ("navigationItem", "@@:"),
            ("searchResultsTableView", "@@:"),
            ("delegate", "@@:"),
            ("setDelegate:", "v@:@"),
            ("searchResultsDataSource", "@@:"),
            ("setSearchResultsDataSource:", "v@:@"),
            ("searchResultsDelegate", "@@:"),
            ("setSearchResultsDelegate:", "v@:@"),
            ("searchResultsTitle", "@@:"),
            ("setSearchResultsTitle:", "v@:@"),
            ("isActive", "B@:"),
            ("active", "B@:"),
            ("setActive:", "v@:B"),
            ("setActive:animated:", "v@:BB"),
            ("displaysSearchBarInNavigationBar", "B@:"),
            ("setDisplaysSearchBarInNavigationBar:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchSuggestionItem" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithLocalizedSuggestion:", "@@:@"),
            ("initWithLocalizedSuggestion:localizedDescription:", "@@:@@"),
            ("initWithLocalizedSuggestion:localizedDescription:iconImage:", "@@:@@@"),
            ("initWithLocalizedAttributedSuggestion:", "@@:@"),
            ("initWithLocalizedAttributedSuggestion:localizedDescription:", "@@:@@"),
            ("initWithLocalizedAttributedSuggestion:localizedDescription:iconImage:", "@@:@@@"),
            ("suggestionWithLocalizedSuggestion:", "@@:@"),
            ("suggestionWithLocalizedSuggestion:descriptionString:", "@@:@@"),
            ("suggestionWithLocalizedSuggestion:descriptionString:iconImage:", "@@:@@@"),
            ("suggestionWithLocalizedAttributedSuggestion:", "@@:@"),
            ("suggestionWithLocalizedAttributedSuggestion:descriptionString:", "@@:@@"),
            ("suggestionWithLocalizedAttributedSuggestion:descriptionString:iconImage:", "@@:@@@"),
            ("localizedSuggestion", "@@:"),
            ("localizedAttributedSuggestion", "@@:"),
            ("localizedDescription", "@@:"),
            ("iconImage", "@@:"),
            ("representedObject", "@@:"),
            ("setRepresentedObject:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchTab" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithViewControllerProvider:", "@@:@?"),
            ("initWithTitle:image:identifier:viewControllerProvider:", "@@:@@@?"),
            ("identifier", "@@:"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("automaticallyActivatesSearch", "B@:"),
            ("setAutomaticallyActivatesSearch:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchTextField" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("tokens", "@@:"),
            ("setTokens:", "v@:@"),
            ("searchSuggestions", "@@:"),
            ("setSearchSuggestions:", "v@:@"),
            ("tokenBackgroundColor", "@@:"),
            ("setTokenBackgroundColor:", "v@:@"),
            ("allowsCopyingTokens", "B@:"),
            ("setAllowsCopyingTokens:", "v@:B"),
            ("allowsDeletingTokens", "B@:"),
            ("setAllowsDeletingTokens:", "v@:B"),
            ("insertToken:atIndex:", "v@:@q"),
            ("removeTokenAtIndex:", "v@:q"),
            ("positionOfTokenAtIndex:", "@@:q"),
            ("replaceTextualPortionOfRange:withToken:atIndex:", "v@:@@q"),
            ("tokensInRange:", "@@:@"),
            ("textualRange", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISearchToken" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithIcon:text:", "@@:@@"),
            ("tokenWithIcon:text:", "@@:@@"),
            ("representedObject", "@@:"),
            ("setRepresentedObject:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIShadowProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("color", "@@:"),
            ("setColor:", "v@:@"),
            ("offset", "{CGSize=dd}@:"),
            ("setOffset:", "v@:{CGSize=dd}"),
            ("opacity", "d@:"),
            ("setOpacity:", "v@:d"),
            ("radius", "d@:"),
            ("setRadius:", "v@:d"),
            ("path", "@@:"),
            ("setPath:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIShape" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("capsuleShape", "@@:"),
            ("circleShape", "@@:"),
            ("rectShape", "@@:"),
            ("rectShapeWithCornerRadius:", "@@:d"),
            ("rectShapeWithCornerRadius:cornerCurve:", "@@:dq"),
            ("rectShapeWithCornerRadius:cornerCurve:maskedCorners:", "@@:dqq"),
            ("fixedRectShapeWithRect:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("fixedRectShapeWithRect:cornerRadius:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}d"),
            ("fixedRectShapeWithRect:cornerRadius:cornerCurve:maskedCorners:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}dqq"),
            ("shapeWithBezierPath:", "@@:@"),
            ("shapeWithProvider:", "@@:@"),
            ("shapeByApplyingInset:", "@@:d"),
            ("shapeByApplyingInsets:", "@@:{UIEdgeInsets=dddd}"),
            ("resolvedShapeInContext:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIShapeResolutionContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContentShape:", "@@:@"),
            ("contentShape", "@@:"),
            ("setContentShape:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISliderTick" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithPosition:title:image:", "@@:d@@"),
            ("tickWithPosition:title:image:", "@@:d@@"),
            ("position", "d@:"),
            ("setPosition:", "v@:d"),
            ("title", "@@:"),
            ("setTitle:", "v@:@"),
            ("image", "@@:"),
            ("setImage:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
                "UISliderTrackConfiguration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTicks:", "@@:@"),
            ("configurationWithTicks:", "@@:@"),
            ("configurationWithNumberOfTicks:", "@@:q"),
            ("ticks", "@@:"),
            ("setTicks:", "v@:@"),
            ("allowsTickValuesOnly", "B@:"),
            ("setAllowsTickValuesOnly:", "v@:B"),
            ("minimumEnabledValue", "f@:"),
            ("setMinimumEnabledValue:", "v@:f"),
            ("maximumEnabledValue", "f@:"),
            ("setMaximumEnabledValue:", "v@:f"),
            ("neutralValue", "f@:"),
            ("setNeutralValue:", "v@:f"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISmartReplySuggestion" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithSmartReply:", "@@:@"),
            ("suggestionWithSmartReply:", "@@:@"),
            ("smartReply", "@@:"),
            ("setSmartReply:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
                "UISnapBehavior" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithItem:snapTo:", "@@:@@"),
            ("initWithItem:snapToPoint:", "@@:@@"),
            ("item", "@@:"),
            ("snapPoint", "{CGPoint=dd}@:"),
            ("setSnapPoint:", "v@:{CGPoint=dd}"),
            ("damping", "d@:"),
            ("setDamping:", "v@:d"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISplitArrangement" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("axes", "q@:"),
            ("axes:", "@@:q"),
            ("setAxes:", "v@:q"),
            ("minimum", "@@:"),
            ("setMinimum:", "v@:@"),
            ("preferred", "@@:"),
            ("setPreferred:", "v@:@"),
            ("maximum", "@@:"),
            ("setMaximum:", "v@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISplitArrangementDimension" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("automaticDimension", "@@:"),
            ("intrinsicDimension", "@@:"),
            ("absoluteDimension:", "@@:d"),
            ("fractionalDimension:", "@@:d"),
            ("kind", "q@:"),
            ("value", "d@:"),
            ("copy", "@@:"),
            ("copyWithZone:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISplitArrangementDimensionRange" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("minimum", "@@:"),
            ("setMinimum:", "v@:@"),
            ("preferred", "@@:"),
            ("setPreferred:", "v@:@"),
            ("maximum", "@@:"),
            ("setMaximum:", "v@:@"),
            ("copy", "@@:"),
            ("copyWithZone:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISplitArrangementViewProperties" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("width", "@@:"),
            ("setWidth:", "v@:@"),
            ("height", "@@:"),
            ("setHeight:", "v@:@"),
            ("layoutPriority", "d@:"),
            ("setLayoutPriority:", "v@:d"),
            ("copy", "@@:"),
            ("copyWithZone:", "@@:@"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISpringLoadedInteraction" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithActivationHandler:", "@@:@"),
            ("initWithInteractionBehavior:interactionEffect:activationHandler:", "@@:@@@"),
            ("interactionBehavior", "@@:"),
            ("interactionEffect", "@@:"),
            ("activationHandler", "@@:"),
            ("view", "@@:"),
            ("willMoveToView:", "v@:@"),
            ("didMoveToView", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIStandardTextCursorView" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithFrame:", "@@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("frame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("setFrame:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("isBlinking", "B@:"),
            ("setBlinking:", "v@:B"),
            ("resetBlinkAnimation", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIStatusBarManager" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("statusBarFrame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("statusBarStyle", "q@:"),
            ("isStatusBarHidden", "B@:"),
            ("statusBarHidden", "B@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIStoryboardPopoverSegue" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithIdentifier:source:destination:", "@@:@@@"),
            ("identifier", "@@:"),
            ("source", "@@:"),
            ("sourceViewController", "@@:"),
            ("destination", "@@:"),
            ("destinationViewController", "@@:"),
            ("popoverController", "@@:"),
            ("perform", "v@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIStoryboardUnwindSegueSource" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithSource:sender:unwindAction:", "@@:@@:"),
            ("source", "@@:"),
            ("sourceViewController", "@@:"),
            ("sender", "@@:"),
            ("unwindAction", ":@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISwipeActionsConfiguration" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithActions:", "@@:@"),
            ("configurationWithActions:", "@@:@"),
            ("actions", "@@:"),
            ("performsFirstActionWithFullSwipe", "B@:"),
            ("setPerformsFirstActionWithFullSwipe:", "v@:B"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISymbolContentTransition" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContentTransition:", "@@:@"),
            ("initWithContentTransition:options:", "@@:@@"),
            ("transitionWithContentTransition:", "@@:@"),
            ("transitionWithContentTransition:options:", "@@:@@"),
            ("contentTransition", "@@:"),
            ("options", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UISymbolEffectCompletionContext" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithEffect:sender:isFinished:", "@@:@@B"),
            ("contextWithEffect:sender:isFinished:", "@@:@@B"),
            ("effect", "@@:"),
            ("sender", "@@:"),
            ("isFinished", "B@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UITabAccessory" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithContentView:", "@@:@"),
            ("accessoryWithContentView:", "@@:@"),
            ("contentView", "@@:"),
            ("unspecified", "q@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UITabGroup" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithTitle:image:identifier:children:viewControllerProvider:", "@@:@@@@@"),
            ("title", "@@:"),
            ("image", "@@:"),
            ("identifier", "@@:"),
            ("children", "@@:"),
            ("selectedChild", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UITabSidebarItem" => vec![
            ("init", "@@:"),
            ("initWithCoder:", "@@:@"),
            ("initWithRequest:", "@@:@"),
            ("request", "@@:"),
            ("tab", "@@:"),
            ("action", "@@:"),
            ("accessories", "@@:"),
            ("isEqual:", "B@:@"),
            ("hash", "Q@:"),
            ("description", "@@:"),
        ],
        "UIEvent" => vec![
            ("type", "q@:"),
            ("subtype", "q@:"),
            ("timestamp", "d@:"),
            ("allTouches", "@@:"),
            ("touchesForView:", "@@:@"),
            ("touchesForWindow:", "@@:@"),
            ("touchesForGestureRecognizer:", "@@:@"),
            ("allPresses", "@@:"),
            ("pressesForGestureRecognizer:", "@@:@"),
            ("buttonMask", "Q@:"),
            ("modifierFlags", "q@:"),
        ],
        "UITouch" => vec![
            ("phase", "q@:"),
            ("tapCount", "Q@:"),
            ("timestamp", "d@:"),
            ("view", "@@:"),
            ("window", "@@:"),
            ("gestureRecognizers", "@@:"),
            ("type", "q@:"),
            ("majorRadius", "d@:"),
            ("locationInView:", "{CGPoint=dd}@:@"),
            ("previousLocationInView:", "{CGPoint=dd}@:@"),
            ("preciseLocationInView:", "{CGPoint=dd}@:@"),
            ("precisePreviousLocationInView:", "{CGPoint=dd}@:@"),
            ("azimuthAngleInView:", "d@:@"),
            ("azimuthUnitVectorInView:", "{CGVector=dd}@:@"),
            ("altitudeAngle", "d@:"),
            ("estimatedProperties", "Q@:"),
            ("force", "d@:"),
            ("maximumPossibleForce", "d@:"),
        ],
        "UIPress" => vec![
            ("phase", "q@:"),
            ("timestamp", "d@:"),
            ("view", "@@:"),
            ("window", "@@:"),
            ("locationInView:", "{CGPoint=dd}@:@"),
            ("key", "@@:"),
            ("type", "q@:"),
            ("force", "d@:"),
        ],
        "UIFocusSystem" => vec![
            ("focusSystemForEnvironment:", "@@:@"),
            ("focusedItem", "@@:"),
            ("requestFocusUpdateToEnvironment:", "v@:@"),
            ("updateFocusIfNeeded", "v@:"),
        ],
        "UIAccessibilityElement" => vec![
            ("initWithAccessibilityContainer:", "@@:@"),
            ("accessibilityContainer", "@@:"),
            ("setAccessibilityContainer:", "v@:@"),
            ("accessibilityFrame", "{CGRect={CGPoint=dd}{CGSize=dd}}@:"),
            ("setAccessibilityFrame:", "v@:{CGRect={CGPoint=dd}{CGSize=dd}}"),
            ("accessibilityLabel", "@@:"),
            ("setAccessibilityLabel:", "v@:@"),
            ("accessibilityValue", "@@:"),
            ("setAccessibilityValue:", "v@:@"),
            ("accessibilityTraits", "Q@:"),
            ("setAccessibilityTraits:", "v@:Q"),
            ("accessibilityHint", "@@:"),
            ("setAccessibilityHint:", "v@:@"),
            ("accessibilityIdentifier", "@@:"),
            ("setAccessibilityIdentifier:", "v@:@"),
            ("accessibilityLanguage", "@@:"),
            ("setAccessibilityLanguage:", "v@:@"),
            ("accessibilityCustomActions", "@@:"),
            ("setAccessibilityCustomActions:", "v@:@"),
            ("accessibilityActivate", "B@:"),
            ("accessibilityIncrement", "v@:"),
            ("accessibilityDecrement", "v@:"),
            ("accessibilityScroll:", "B@:q"),
            ("accessibilityPerformEscape", "B@:"),
            ("accessibilityPerformMagicTap", "B@:"),
            ("accessibilityElementDidBecomeFocused", "v@:"),
            ("accessibilityElementDidLoseFocus", "v@:"),
            ("isAccessibilityElement", "B@:"),
            ("setIsAccessibilityElement:", "v@:B"),
            ("accessibilityElementsHidden", "B@:"),
            ("setAccessibilityElementsHidden:", "v@:B"),
            ("shouldGroupAccessibilityChildren", "B@:"),
            ("setShouldGroupAccessibilityChildren:", "v@:B"),
            ("accessibilityNavigationStyle", "q@:"),
            ("setAccessibilityNavigationStyle:", "v@:q"),
            ("accessibilityActivationPoint", "{CGPoint=dd}@:"),
            ("setAccessibilityActivationPoint:", "v@:{CGPoint=dd}"),
            ("accessibilityPath", "@@:"),
            ("setAccessibilityPath:", "v@:@"),
        ],
        "UIAccessibilityCustomAction" => vec![
            ("initWithName:target:selector:", "@@:@ @ :"),
            ("initWithName:actionHandler:", "@@:@ @"),
            ("name", "@@:"),
            ("setName:", "v@:@"),
            ("target", "@@:"),
            ("setTarget:", "v@:@"),
            ("selector", ":@:"),
            ("setSelector:", "v@::"),
            ("actionHandler", "@@:"),
            ("setActionHandler:", "v@:@"),
        ],
        _ => Vec::new(),
    }
}


#[cfg(test)]
mod gesture_ended_tests {
    use super::*;

    fn recognizer(rt: &mut UIKitRuntime, view: ViewId, class: &str) -> u64 {
        let handle = rt.alloc_aux(class);
        attach_gesture(rt, view, handle).unwrap();
        handle
    }

    #[test]
    fn plain_recognizer_ended_neither_fires_nor_resets() {
        // SwiftUI's subclass-driven recognizer mirror is
        // reclassed plain: its graph set state began (1)
        // on touchesBegan, and the host machine must not
        // fire it as a tap or reset it before the guest
        // touchesEnded reads state.
        let mut rt = UIKitRuntime::new();
        let view = rt
            .create_view("UIView", CGRect::new(0.0, 0.0, 390.0, 844.0))
            .unwrap();
        let plain = recognizer(&mut rt, view, "UIGestureRecognizer");
        gesture_touch_began(&mut rt, view, CGPoint::new(164.0, 449.0), 16, 1);
        rt.wave2
            .gesture_ext
            .get_mut(&gesture_key(plain))
            .unwrap()
            .state = 1;
        gesture_touch_ended(&mut rt, view, CGPoint::new(164.0, 449.0), 32, false, 1);
        let ext = &rt.wave2.gesture_ext[&gesture_key(plain)];
        assert_eq!(ext.state, 1, "began state survives host touch ended");
        assert_eq!(ext.active_touch_handles, vec![1], "active touch preserved through ended");
        assert_eq!(ext.touch_count, 1);
        gesture_touch_cleanup(&mut rt, view, 1);
        let ext = &rt.wave2.gesture_ext[&gesture_key(plain)];
        assert!(ext.active_touch_handles.is_empty());
        assert_eq!(ext.touch_count, 0);
        assert!(
            rt.wave2.pending_events.is_empty(),
            "plain recognizer does not fire: {:?}",
            rt.wave2.pending_events
        );
    }

    #[test]
    fn tap_recognizer_ended_still_fires() {
        let mut rt = UIKitRuntime::new();
        let view = rt
            .create_view("UIView", CGRect::new(0.0, 0.0, 390.0, 844.0))
            .unwrap();
        let tap = recognizer(&mut rt, view, "UITapGestureRecognizer");
        gesture_touch_began(&mut rt, view, CGPoint::new(100.0, 100.0), 16, 1);
        gesture_touch_ended(&mut rt, view, CGPoint::new(100.0, 100.0), 32, false, 1);
        assert!(
            rt.wave2
                .pending_events
                .iter()
                .any(|e| matches!(e, Wave2Event::GestureFired { gesture } if *gesture == gesture_key(tap))),
            "tap recognizer fires on ended: {:?}",
            rt.wave2.pending_events
        );
    }
}
