//! The launcher's one window: how it opens, what its page is told of it, and how it rests while a game runs.
//!
//! It is on the screen at once, in the colour of HYPED MODE, before WebView2 has loaded anything into it: the first start
//! on a PC, when WebView2 makes its own files, takes seconds, and somebody who sees nothing opens it again.
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder, WindowEvent};

const MAIN: &str = "main";
// This launcher has one main window for its entire lifetime.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// The design's own size (logical pixels): the window first opens in its shape.
const DESIGN: (f64, f64) = (1585.0, 992.0);
/// The least the window goes to: the design at 980 x 613.
const LEAST: f64 = 980.0 / 1585.0;
/// How much of the screen's free room the window takes where the design does not fit whole.
const SHARE: f64 = 0.92;

/// The window's first size and its least, in logical pixels, on a screen with so much room beside the taskbar: the
/// design's own where it fits, else the largest of its shape that leaves a margin. The page scales itself to the
/// window (`min(width / 1585, height / 992)`); the shape is not held while the player resizes it.
fn sizes(room: (f64, f64)) -> ((f64, f64), (f64, f64)) {
    let fits = room.0 >= DESIGN.0 && room.1 >= DESIGN.1;
    let scale = if fits { 1.0 } else { (SHARE * room.0 / DESIGN.0).min(SHARE * room.1 / DESIGN.1) };
    let of = |scale: f64| ((DESIGN.0 * scale).round(), (DESIGN.1 * scale).round());
    (of(scale), of(scale.min(LEAST)))
}

/// What the page was last told of its window: 1 in sight (not minimized), 2 with the keyboard.
static SEEN: AtomicU8 = AtomicU8::new(1);

/// What the page is told of its window (the event "window"), whenever either changes: it draws less without the
/// keyboard and nothing out of sight.
#[derive(Clone, Copy, serde::Serialize)]
struct Seen {
    visible: bool,
    focused: bool,
}

/// The window was minimized, brought back, or took or lost the keyboard (`focused`, where the event says it: the
/// window itself cannot be asked, its page holds the keyboard and not it). A minimized window's page is hidden from
/// WebView2 itself (`ICoreWebView2Controller::IsVisible`), which minimizing does not do alone: it draws nothing, with
/// a game open or without, and what the program tells it still arrives.
fn look(main: &tauri::WebviewWindow, focused: Option<bool>) {
    let before = SEEN.load(Ordering::Acquire);
    let visible = !main.is_minimized().unwrap_or(false);
    let focused = visible && focused.unwrap_or(before & 2 != 0);
    let now = u8::from(visible) | u8::from(focused) << 1;
    if before == now {
        return;
    }
    SEEN.store(now, Ordering::Release);
    if (before ^ now) & 1 != 0 {
        let page: &tauri::Webview = main.as_ref();
        let _ = if visible { page.show() } else { page.hide() };
    }
    let _ = main.emit("window", Seen { visible, focused });
    if RESTING.load(Ordering::Acquire) {
        if visible { settle(main) } else { sleep(main) }
    }
}

/// A game that Suspect Boost made room for is being played.
static RESTING: AtomicBool = AtomicBool::new(false);

/// The page gives back what it can while the game runs: it keeps less memory and, out of sight, is suspended.
pub(super) fn rest(app: &AppHandle) {
    if let Some(main) = app.get_webview_window(MAIN) {
        if !RESTING.swap(true, Ordering::AcqRel) {
            sleep(&main);
        }
    }
}

/// The game is over, however it ended. The page is awake again, and a window that was minimized for
/// the game comes back.
pub(super) fn wake(app: &AppHandle) {
    let (true, Some(main)) = (RESTING.swap(false, Ordering::AcqRel), app.get_webview_window(MAIN)) else {
        return;
    };
    settle(&main);
    if main.is_minimized().unwrap_or(false) && crate::home::Home::find().is_ok_and(|home| crate::home::Config::load(&home).close_to_game) {
        let _ = main.unminimize();
    }
}

/// In a moment, and twice more: a page that still lets a song fade out is not suspended.
fn sleep(main: &tauri::WebviewWindow) {
    let main = main.clone();
    std::thread::spawn(move || {
        for wait in [3, 7, 10] {
            std::thread::sleep(Duration::from_secs(wait));
            if !RESTING.load(Ordering::Acquire) {
                return;
            }
            settle(&main);
        }
    });
}

/// Out of sight the page is suspended; in sight it only keeps less memory. One or the other, as Microsoft asks: a
/// suspended page has the low level by itself, and one that Windows shows again is resumed by itself.
fn settle(main: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use webview2_com::{Microsoft::Web::WebView2::Win32::*, TrySuspendCompletedHandler};
        use windows::core::{Interface, BOOL};
        // SAFETY: the page's own interfaces, on the thread they belong to. One that a WebView2 lacks is left alone.
        let _ = main.with_webview(move |page| unsafe {
            // (Read here and not before: the window may have changed on the way to its thread.)
            let (resting, visible) = (RESTING.load(Ordering::Acquire), SEEN.load(Ordering::Acquire) & 1 != 0);
            let Ok(core) = page.controller().CoreWebView2() else { return };
            if let Ok(sleeper) = core.cast::<ICoreWebView2_3>() {
                let mut asleep = BOOL(0);
                let asleep = sleeper.IsSuspended(&mut asleep).is_ok() && asleep.as_bool();
                if resting && !visible {
                    if !asleep {
                        let _ = sleeper.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))));
                    }
                    return;
                }
                if asleep {
                    let _ = sleeper.Resume();
                }
            }
            if let Ok(core) = core.cast::<ICoreWebView2_19>() {
                let level = if resting { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
                let _ = core.SetMemoryUsageTargetLevel(level);
            }
        });
    }
}

/// Gives a window the program's icon as it is drawn for the two sizes Windows shows it in at this scale (its title
/// and the taskbar, Alt+Tab): Tauri gives it one alone, of 32 pixels, which Windows then resizes for the rest.
#[cfg(windows)]
fn icons(window: tauri::Result<windows::Win32::Foundation::HWND>, scale: f64) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::{HiDpi::GetSystemMetricsForDpi, WindowsAndMessaging::*};
    /// The ones loaded so far, by their size: they are kept, for a window uses them as long as it is there.
    static LOADED: std::sync::Mutex<Vec<(i32, isize)>> = std::sync::Mutex::new(Vec::new());
    let (Ok(window), Ok(mut loaded)) = (window, LOADED.lock()) else {
        return;
    };
    // SAFETY: a window and the resources of this process; the icons are never destroyed.
    unsafe {
        for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let size = GetSystemMetricsForDpi(metric, (scale * 96.0).round() as u32);
            let known = loaded.iter().find(|(s, _)| *s == size).map(|(_, icon)| *icon);
            let icon = known.or_else(|| {
                // The number tauri-build writes the icon under. (Not LR_SHARED: it may answer with one of another size.)
                let name = PCWSTR(tauri::utils::platform::WINDOWS_APP_ICON_RESOURCE_ID as usize as *const u16);
                let icon = LoadImageW(Some(GetModuleHandleW(None).ok()?.into()), name, IMAGE_ICON, size, size, LR_DEFAULTCOLOR).ok()?;
                loaded.push((size, icon.0 as isize));
                Some(icon.0 as isize)
            });
            if let Some(icon) = icon {
                SendMessageW(window, WM_SETICON, Some(WPARAM(kind as usize)), Some(LPARAM(icon)));
            }
        }
    }
}

/// The colours of the levels (`--field` of base.css): the window has the one in force before its page does.
fn colour(heat: &str) -> tauri::window::Color {
    match heat {
        crate::hyped::TURBO => tauri::window::Color(0xff, 0x8a, 0x1f, 0xff),
        crate::hyped::MAX => tauri::window::Color(0xff, 0xd5, 0x2e, 0xff),
        crate::hyped::LOW => tauri::window::Color(0x6c, 0xc9, 0xff, 0xff),
        _ => tauri::window::Color(0xf2, 0x45, 0x2d, 0xff),
    }
}

/// [`sizes`] for a screen: what is free of it, in logical pixels.
fn sizes_on(screen: &tauri::Monitor) -> ((f64, f64), (f64, f64)) {
    let (room, scale) = (screen.work_area().size, screen.scale_factor());
    sizes((f64::from(room.width) / scale, f64::from(room.height) / scale))
}

pub(super) fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let app = app.handle();
    let home = crate::home::Home::find().ok();
    if let Some(home) = &home {
        crate::boost::recover(home);
    }
    crate::read_ahead();
    let config = app.config().app.windows.iter().find(|w| w.label == MAIN)
        .ok_or("missing launcher window configuration")?;
    let heat = home.as_ref().map_or(crate::hyped::OFF, crate::hyped::heat);
    // Sized before it is there, for the screen it most likely opens on: the config's size is the design's, which a scaled
    // 1080p screen has no room for.
    let likely = app.primary_monitor().ok().flatten().map(|screen| sizes_on(&screen));
    let mut window = WebviewWindowBuilder::from_config(app, config)?
        .visible(true)
        .background_color(colour(heat))
        // (heat.js puts it on the page before anything of it is drawn.)
        .initialization_script(format!("window.HYPED_HEAT = {heat:?};"));
    if let Some(((width, height), (least_width, least_height))) = likely {
        window = window.inner_size(width, height).min_inner_size(least_width, least_height).center();
    }
    let main = window.build()?;
    SHOWN.store(true, Ordering::Release);
    // Windows opened it on another screen, with other room.
    if let Some(sizes) = main.current_monitor().ok().flatten().map(|screen| sizes_on(&screen)).filter(|sizes| Some(*sizes) != likely) {
        let ((width, height), (least_width, least_height)) = sizes;
        let _ = main.set_min_size(Some(tauri::LogicalSize::new(least_width, least_height)));
        let _ = main.set_size(tauri::LogicalSize::new(width, height));
        let _ = main.center();
    }
    #[cfg(windows)]
    icons(main.hwnd(), main.scale_factor().unwrap_or(1.0));
    let _ = main.set_focus();
    Ok(())
}

pub(super) fn window_event(window: &tauri::Window, event: &WindowEvent) {
    // (Not while it is being made.)
    if matches!(event, WindowEvent::Resized(_) | WindowEvent::Focused(_)) && window.label() == MAIN && SHOWN.load(Ordering::Acquire) {
        if let Some(main) = window.app_handle().get_webview_window(MAIN) {
            look(&main, if let WindowEvent::Focused(focused) = event { Some(*focused) } else { None });
        }
    }
    #[cfg(windows)]
    if let WindowEvent::ScaleFactorChanged { scale_factor, .. } = event {
        icons(window.hwnd(), *scale_factor);
    }
}

/// The page drew its first page, or says that it could not (`failed`): whether this version works.
pub(super) fn ready(window: &tauri::WebviewWindow, failed: bool) -> bool {
    window.label() == MAIN && !failed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_in_the_designs_shape_on_any_screen() {
        // 1920 x 1080 at 100 %, beside a taskbar of 48: the design's own size.
        assert_eq!(sizes((1920.0, 1032.0)), ((1585.0, 992.0), (980.0, 613.0)));
        assert_eq!(sizes((2560.0, 1392.0)).0, (1585.0, 992.0), "never larger than the design by itself");
        // The same screen at 125 %, 150 % and a small laptop's: all of it on the screen, with room around it.
        for room in [(1536.0, 816.0), (1280.0, 672.0), (1093.0, 566.0), (800.0, 560.0), (600.0, 900.0)] {
            let ((width, height), (least_width, least_height)) = sizes(room);
            assert!(width <= room.0 * SHARE + 1.0 && height <= room.1 * SHARE + 1.0, "{room:?}: {width} x {height}");
            assert!((width / height - DESIGN.0 / DESIGN.1).abs() < 0.004, "{room:?}: {width} x {height}");
            assert!(width >= room.0 * SHARE - 1.0 || height >= room.1 * SHARE - 1.0, "{room:?}: the largest that fits");
            // The least is the design at 980 x 613, and never more than the window opens with.
            assert!(least_width <= width && least_height <= height && least_width <= 980.0, "{room:?}: {least_width} x {least_height}");
        }
        assert_eq!(sizes((1536.0, 816.0)), ((1199.0, 751.0), (980.0, 613.0)));
        assert_eq!(sizes((1093.0, 566.0)), ((832.0, 521.0), (832.0, 521.0)), "a screen with less room than the least");
    }
}
