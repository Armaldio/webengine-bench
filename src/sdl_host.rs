//! Windowed host on SDL3: the host owns the window and the swap call.
//!
//! Why SDL and not winit: overlays (the Steam overlay, RTSS, ...) hook the platform swap (`glXSwapBuffers` on Linux/X11)
//! *and* read input through Xlib (`XNextEvent`, `XPending`, ...). winit reads X11 events over XCB, which the Steam overlay
//! does not hook, so hover worked but clicks never reached the overlay. SDL's X11 backend uses Xlib, as the overlay expects.
//!
//! Servo renders offscreen (GPU), each frame is read back, drawn into the SDL GL window and swapped with
//! `SDL_GL_SwapWindow`. The same loop forwards keyboard / mouse / wheel to the page, applies the page's Fullscreen API
//! requests to the window, and emulates the Pointer Lock API (Servo 0.8 has none) with a small injected script plus SDL's
//! relative mouse mode.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use euclid::Scale;
use sdl3::event::{Event, WindowEvent as SWin};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::mouse::MouseButton as SMouse;
use sdl3::video::{GLProfile, SwapInterval as SSwap, Window as SWindow};
use servo::{
    DevicePoint, InputEvent, KeyState, Location, Modifiers, MouseButton, MouseButtonAction, MouseButtonEvent, MouseMoveEvent,
    ServoBuilder, SoftwareRenderingContext, UserContentManager, UserScript, WebViewBuilder, WebViewPoint, WheelDelta, WheelEvent,
    WheelMode,
};
use url::Url;
use winit::dpi::PhysicalSize;
use winit::keyboard::ModifiersState;

use super::{Blit, Config, Delegate, GlBackend, HzRefreshDriver, RcDriver, Running, Waker};

/// Pointer Lock API polyfill: Servo 0.8 does not implement `requestPointerLock`. The page-visible API is emulated here;
/// the host watches `window.__shLock` (to turn SDL's relative mouse mode on/off) and feeds mouse deltas through
/// `window.__shMove(dx, dy)`, which dispatches `mousemove` events with `movementX/Y` on the locked element.
const POINTER_LOCK_JS: &str = r#"(function(){
 if (Element.prototype.requestPointerLock) return;
 var locked = null;
 function fire(){ document.dispatchEvent(new Event('pointerlockchange')); }
 Element.prototype.requestPointerLock = function(){ locked = this; window.__shLock = true; setTimeout(fire, 0); };
 document.exitPointerLock = function(){ if (!locked) return; locked = null; window.__shLock = false; setTimeout(fire, 0); };
 Object.defineProperty(Document.prototype, 'pointerLockElement', { get: function(){ return locked; }, configurable: true });
 window.__shMove = function(dx, dy){
   if (!locked) return;
   var init = { bubbles: true, cancelable: true, view: window, clientX: innerWidth / 2, clientY: innerHeight / 2 };
   var evs = [];
   try { evs.push(new PointerEvent('pointermove', Object.assign({ pointerId: 1, pointerType: 'mouse', isPrimary: true }, init))); } catch (e) {}
   evs.push(new MouseEvent('mousemove', init));
   evs.forEach(function(e){
     Object.defineProperty(e, 'movementX', { value: dx });
     Object.defineProperty(e, 'movementY', { value: dy });
     locked.dispatchEvent(e);
   });
 };
})();"#;

/// SERVOHOST_GLPROF=1: wraps every WebGL method, counts calls and time per method, logs the top ones every 2 s.
const GL_PROFILER_JS: &str = r#"(function(){
 var stats = {}, t0 = performance.now(), frames = 0;
 function wrap(proto, tag){
   Object.getOwnPropertyNames(proto).forEach(function(k){
     var d = Object.getOwnPropertyDescriptor(proto, k);
     if (!d || typeof d.value !== 'function' || k === 'constructor') return;
     var f = d.value;
     proto[k] = function(){ var a = performance.now(); try { return f.apply(this, arguments); } finally { var s = stats[k] || (stats[k] = [0, 0]); s[0]++; s[1] += performance.now() - a; } };
   });
 }
 if (window.WebGLRenderingContext) wrap(WebGLRenderingContext.prototype);
 if (window.WebGL2RenderingContext) wrap(WebGL2RenderingContext.prototype);
 var raf = window.requestAnimationFrame.bind(window);
 (function loop(){ frames++; raf(loop); })();
 setInterval(function(){
   var dt = (performance.now() - t0) / 1000, rows = Object.keys(stats).map(function(k){ return [k, stats[k][0], stats[k][1]]; });
   rows.sort(function(a, b){ return b[2] - a[2]; });
   console.log('GLPROF rAF/s=' + (frames / dt).toFixed(1) + ' | ' + rows.slice(0, 7).map(function(r){ return r[0] + ' x' + r[1] + ' ' + r[2].toFixed(0) + 'ms'; }).join(', '));
   stats = {}; frames = 0; t0 = performance.now();
 }, 2000);
})();"#;

struct SdlBackend {
    window: SWindow,
    _gl_ctx: sdl3::video::GLContext,
    video: sdl3::VideoSubsystem,
}

impl GlBackend for SdlBackend {
    fn make_current(&self) -> Result<(), String> {
        self.window.gl_make_current(&self._gl_ctx).map_err(|e| e.to_string())
    }
    fn release(&self) {
        // Servo's own (EGL) context must be current for its paint; two APIs cannot both be current on one thread
        unsafe { sdl3::sys::video::SDL_GL_MakeCurrent(self.window.raw(), std::ptr::null_mut()); }
    }
    fn swap(&self) {
        self.window.gl_swap_window();
    }
    fn no_vsync(&self) {
        let _ = self.video.gl_set_swap_interval(SSwap::Immediate);
    }
    fn size(&self) -> (u32, u32) {
        self.window.size_in_pixels()
    }
}

fn w3c_named(name: &str) -> Option<&'static str> {
    Some(match name {
        "Return" | "KpEnter" => "Enter",
        "Escape" => "Escape",
        "Backspace" => "Backspace",
        "Tab" => "Tab",
        "Delete" => "Delete",
        "Insert" => "Insert",
        "Home" => "Home",
        "End" => "End",
        "PageUp" => "PageUp",
        "PageDown" => "PageDown",
        "Up" => "ArrowUp",
        "Down" => "ArrowDown",
        "Left" => "ArrowLeft",
        "Right" => "ArrowRight",
        "LShift" | "RShift" => "Shift",
        "LCtrl" | "RCtrl" => "Control",
        "LAlt" | "RAlt" => "Alt",
        "LGui" | "RGui" => "Meta",
        "CapsLock" => "CapsLock",
        "F1" => "F1", "F2" => "F2", "F3" => "F3", "F4" => "F4", "F5" => "F5", "F6" => "F6",
        "F7" => "F7", "F8" => "F8", "F9" => "F9", "F10" => "F10", "F11" => "F11", "F12" => "F12",
        _ => return None,
    })
}

fn logical_key(kc: Option<Keycode>, sc: Option<Scancode>, m: Mod) -> servo::Key {
    // SDL can apply the modifiers to the keycode ("key_event"), so shift+1 gives "!" on a US layout
    let kc = sc.and_then(|s| Keycode::from_scancode(s, m, true)).or(kc);
    let Some(kc) = kc else { return servo::Key::Named(servo::NamedKey::Unidentified) };
    let v = kc as u32;
    if (0x20..0x7f).contains(&v) {
        let mut ch = v as u8 as char;
        let shift = m.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        if ch.is_ascii_lowercase() && (shift ^ m.contains(Mod::CAPSMOD)) {
            ch = ch.to_ascii_uppercase();
        }
        return servo::Key::Character(ch.to_string());
    }
    let name = format!("{kc:?}");
    if let Some(w3c) = w3c_named(&name) {
        if let Ok(n) = w3c.parse::<servo::NamedKey>() {
            return servo::Key::Named(n);
        }
    }
    // keypad keys are scancode-masked keycodes, not ASCII
    let kp = match name.as_str() {
        "Kp0" => "0", "Kp1" => "1", "Kp2" => "2", "Kp3" => "3", "Kp4" => "4", "Kp5" => "5", "Kp6" => "6", "Kp7" => "7",
        "Kp8" => "8", "Kp9" => "9", "KpPlus" => "+", "KpMinus" => "-", "KpMultiply" => "*", "KpDivide" => "/", "KpPeriod" => ".",
        _ => "",
    };
    if !kp.is_empty() {
        return servo::Key::Character(kp.to_string());
    }
    servo::Key::Named(servo::NamedKey::Unidentified)
}

fn physical_code(sc: Option<Scancode>) -> servo::Code {
    let Some(sc) = sc else { return servo::Code::Unidentified };
    let n = format!("{sc:?}");
    let s: String = match n.as_str() {
        x if x.len() == 1 && x.as_bytes()[0].is_ascii_uppercase() => format!("Key{x}"),
        x if x.len() == 2 && x.starts_with('_') => format!("Digit{}", &x[1..]),
        "Return" => "Enter".into(),
        "LeftBracket" => "BracketLeft".into(),
        "RightBracket" => "BracketRight".into(),
        "Apostrophe" => "Quote".into(),
        "Grave" => "Backquote".into(),
        "Right" => "ArrowRight".into(),
        "Left" => "ArrowLeft".into(),
        "Down" => "ArrowDown".into(),
        "Up" => "ArrowUp".into(),
        "LCtrl" => "ControlLeft".into(),
        "RCtrl" => "ControlRight".into(),
        "LShift" => "ShiftLeft".into(),
        "RShift" => "ShiftRight".into(),
        "LAlt" => "AltLeft".into(),
        "RAlt" => "AltRight".into(),
        "LGui" => "MetaLeft".into(),
        "RGui" => "MetaRight".into(),
        "KpEnter" => "NumpadEnter".into(),
        "KpPlus" => "NumpadAdd".into(),
        "KpMinus" => "NumpadSubtract".into(),
        "KpMultiply" => "NumpadMultiply".into(),
        "KpDivide" => "NumpadDivide".into(),
        "KpPeriod" => "NumpadDecimal".into(),
        x if x.starts_with("Kp") && x.len() == 3 => format!("Numpad{}", &x[2..]),
        x => x.to_string(), // Escape, Backspace, Tab, Space, Minus, Equals, Backslash, Semicolon, Comma, Period, Slash, CapsLock, F1..F12, Insert, Home, ...
    };
    s.parse::<servo::Code>().unwrap_or(servo::Code::Unidentified)
}

fn key_event(down: bool, kc: Option<Keycode>, sc: Option<Scancode>, m: Mod, repeat: bool) -> InputEvent {
    let mut modifiers = Modifiers::empty();
    if m.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD) { modifiers |= Modifiers::SHIFT; }
    if m.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) { modifiers |= Modifiers::CONTROL; }
    if m.intersects(Mod::LALTMOD | Mod::RALTMOD) { modifiers |= Modifiers::ALT; }
    if m.intersects(Mod::LGUIMOD | Mod::RGUIMOD) { modifiers |= Modifiers::META; }
    if m.contains(Mod::CAPSMOD) { modifiers |= Modifiers::CAPS_LOCK; }
    let name = sc.map(|s| format!("{s:?}")).unwrap_or_default();
    let location = if name.starts_with('L') && name.len() > 2 && w3c_named(&name).is_some() {
        Location::Left
    } else if name.starts_with('R') && name.len() > 2 && w3c_named(&name).is_some() && name != "Return" {
        Location::Right
    } else if name.starts_with("Kp") {
        Location::Numpad
    } else {
        Location::Standard
    };
    let ke = keyboard_types::KeyboardEvent {
        state: if down { KeyState::Down } else { KeyState::Up },
        key: logical_key(kc, sc, m),
        code: physical_code(sc),
        location,
        modifiers,
        repeat,
        is_composing: false,
    };
    InputEvent::Keyboard(servo::KeyboardEvent::new(ke))
}

pub fn run(cfg: Config) {
    // The Steam overlay (and most overlays) only work on X11/GLX: use XWayland under a Wayland session
    #[cfg(target_os = "linux")]
    if std::env::var_os("SERVOHOST_WAYLAND").is_none() && std::env::var_os("SDL_VIDEO_DRIVER").is_none() {
        unsafe { std::env::set_var("SDL_VIDEO_DRIVER", "x11") }
    }
    let sdl = sdl3::init().expect("SDL init");
    let video = sdl.video().expect("SDL video");
    {
        let a = video.gl_attr();
        a.set_context_version(3, 3);
        a.set_context_profile(GLProfile::Core);
        a.set_double_buffer(true);
    }
    let mut window = video
        .window("servohost", cfg.size.0, cfg.size.1)
        .opengl()
        .resizable()
        .high_pixel_density()
        .build()
        .expect("SDL window");
    let gl_ctx = window.gl_create_context().expect("GL context");
    let vsync = std::env::var_os("SERVOHOST_NOVSYNC").is_none();
    let _ = video.gl_set_swap_interval(if vsync { SSwap::VSync } else { SSwap::Immediate });
    let gl = unsafe {
        glow::Context::from_loader_function(|n| video.gl_get_proc_address(n).map_or(std::ptr::null(), |f| f as *const _))
    };
    let density = window.pixel_density() as f64;
    let hz = cfg
        .hz
        .or_else(|| window.get_display().ok().and_then(|d| d.get_mode().ok()).map(|m| m.refresh_rate as f64).filter(|h| *h > 1.0))
        .unwrap_or(60.0);
    let (pw, ph) = window.size_in_pixels();
    let driver = Rc::new(RcDriver(HzRefreshDriver::new(hz)));
    let backend = SdlBackend { window: window.clone(), _gl_ctx: gl_ctx, video: video.clone() };
    let importer = crate::zerocopy::Importer::load(|n| video.gl_get_proc_address(n).map(|f| f as *const std::ffi::c_void));
    let has_importer = importer.is_some();
    let blit = Blit::new(gl, Box::new(backend), importer);
    blit.period.set(Duration::from_secs_f64(1.0 / hz));
    eprintln!("servohost: SDL3 window, GL present via {}, refresh driver at {hz:.2} Hz, pixel density {density}", video.current_video_driver());
    blit.backend_release();

    // Servo renders offscreen on the GPU; it wakes this loop through an SDL custom event
    let ev_sys = sdl.event().expect("SDL events");
    ev_sys.register_custom_event::<()>().ok();
    let sender = Mutex::new(ev_sys.event_sender());
    let waker = Waker(Arc::new(move || { let _ = sender.lock().unwrap().push_custom_event(()); }));
    let ctx = SoftwareRenderingContext::new_offscreen(PhysicalSize::new(pw, ph), true, Some(driver)).expect("offscreen rendering context");
    let ctx: Rc<dyn servo::RenderingContext> = Rc::new(ctx);
    let _ = ctx.make_current();
    let servo = ServoBuilder::default().event_loop_waker(Box::new(waker)).build();
    for (k, v) in cfg.prefs.clone() {
        servo.set_preference(&k, v);
    }
    let delegate = Rc::new(Delegate {
        window: None,
        frame_ready: Cell::new(false),
        scale: Cell::new(density),
        select: RefCell::new(None),
        fullscreen_req: Cell::new(None),
    });
    let ucm = Rc::new(UserContentManager::new(&servo));
    ucm.add_script(Rc::new(UserScript::new(POINTER_LOCK_JS.to_string(), None)));
    if std::env::var_os("SERVOHOST_GLPROF").is_some() {
        ucm.add_script(Rc::new(UserScript::new(GL_PROFILER_JS.to_string(), None)));
    }
    let webview = WebViewBuilder::new(&servo, ctx.clone())
        .url(Url::parse(&cfg.url).expect("BENCH_URL"))
        .hidpi_scale_factor(Scale::new(density as f32))
        .delegate(delegate.clone())
        .user_content_manager(ucm)
        .build();
    let r = Running {
        servo,
        webview,
        ctx,
        window_ctx: None,
        blit: Some(blit),
        zc: if has_importer { crate::zerocopy::ZeroCopy::new() } else { None },
        delegate,
        started: Instant::now(),
        paints: RefCell::new(vec![]),
        first_frame: Cell::new(0.0),
        shot_requested: Cell::new(false),
        cursor: Cell::new((0.0, 0.0)),
        mods: Cell::new(ModifiersState::empty()),
    };

    let mouse = sdl.mouse();
    let mut pump = sdl.event_pump().expect("event pump");
    let locked = Rc::new(Cell::new(false)); // page holds the (emulated) pointer lock
    let mut relative = false;
    let (mut acc_x, mut acc_y) = (0.0f32, 0.0f32);
    let mut last_lock_poll = Instant::now();
    let blit = r.blit.as_ref().unwrap();

    'main: loop {
        let wait = blit.next.get().saturating_duration_since(Instant::now()).min(Duration::from_millis(100));
        let mut ev = pump.wait_event_timeout(wait);
        while let Some(e) = ev {
            match e {
                Event::Quit { .. } => break 'main,
                Event::Window { win_event: SWin::CloseRequested, .. } => break 'main,
                Event::Window { win_event: SWin::PixelSizeChanged(w, h), .. } if w > 0 && h > 0 => {
                    r.webview.resize(PhysicalSize::new(w as u32, h as u32));
                }
                Event::MouseMotion { x, y, xrel, yrel, .. } => {
                    if relative {
                        acc_x += xrel;
                        acc_y += yrel;
                    } else {
                        r.cursor.set((x * density as f32, y * density as f32));
                        r.webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(r.point())));
                    }
                }
                Event::MouseButtonDown { mouse_btn, x, y, .. } | Event::MouseButtonUp { mouse_btn, x, y, .. } => {
                    let down = matches!(e, Event::MouseButtonDown { .. });
                    if !relative {
                        r.cursor.set((x * density as f32, y * density as f32));
                    }
                    let b = match mouse_btn {
                        SMouse::Left => MouseButton::Primary,
                        SMouse::Middle => MouseButton::Auxiliary,
                        SMouse::Right => MouseButton::Secondary,
                        SMouse::X1 => MouseButton::Back,
                        SMouse::X2 => MouseButton::Forward,
                        _ => MouseButton::None,
                    };
                    let a = if down { MouseButtonAction::Down } else { MouseButtonAction::Up };
                    r.webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(a, b, r.point())));
                }
                Event::MouseWheel { x, y, .. } => {
                    let d = WheelDelta { x: x as f64 * 76.0, y: y as f64 * 76.0, z: 0.0, mode: WheelMode::DeltaPixel };
                    r.webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(d, r.point())));
                }
                Event::KeyDown { keycode, scancode, keymod, repeat, .. } => {
                    if locked.get() && keycode == Some(Keycode::Escape) {
                        // like a browser: Escape leaves pointer lock
                        r.webview.evaluate_javascript("document.exitPointerLock()".to_string(), |_| {});
                    }
                    r.webview.notify_input_event(key_event(true, keycode, scancode, keymod, repeat));
                }
                Event::KeyUp { keycode, scancode, keymod, .. } => {
                    r.webview.notify_input_event(key_event(false, keycode, scancode, keymod, false));
                }
                _ => {}
            }
            ev = pump.poll_event();
        }
        r.servo.spin_event_loop();

        // Fullscreen API: apply what the page asked for
        if let Some(fs) = r.delegate.fullscreen_req.take() {
            let _ = window.set_fullscreen(fs);
        }
        // Pointer Lock emulation: poll the page's flag ~10x/s, switch SDL's relative mouse mode, feed deltas back
        if last_lock_poll.elapsed() >= Duration::from_millis(100) {
            last_lock_poll = Instant::now();
            let l = locked.clone();
            r.webview.evaluate_javascript("window.__shLock === true".to_string(), move |res| {
                if let Ok(servo::JSValue::Boolean(b)) = res {
                    l.set(b);
                }
            });
        }
        if locked.get() != relative {
            relative = locked.get();
            mouse.set_relative_mouse_mode(&window, relative);
        }
        if relative && (acc_x != 0.0 || acc_y != 0.0) {
            r.webview.evaluate_javascript(format!("window.__shMove&&window.__shMove({acc_x},{acc_y})"), |_| {});
            acc_x = 0.0;
            acc_y = 0.0;
        }

        // present: a new Servo frame, or (to keep overlays alive) a re-draw of the last one at the refresh rate
        if r.delegate.frame_ready.replace(false) {
            r.paint();
        } else if Instant::now() >= blit.next.get() {
            let planned = blit.next.get();
            r.ctx.make_not_current();
            blit.present(None);
            let mut nn = planned + blit.period.get();
            if nn <= Instant::now() {
                nn = Instant::now() + blit.period.get();
            }
            blit.next.set(nn);
        }
        if r.poll_controls(&cfg) {
            break 'main;
        }
    }
    // drop order: Servo before the SDL window / GL context
    drop(r);
}
