// libservo host for webengine-bench. Same contract as harness/cef/main.cc:
//   Env: BENCH_URL, BENCH_OUT (dir), BENCH_SHOT_AFTER_MS (0 = no screenshot)
//   Writes: $BENCH_OUT/host.json {first_frame_epoch_ms, paints[], frame_size}, shot.bgra + shot.size
//   Exits when $BENCH_OUT/stop exists.
//   Control files (polled every 100 ms): shot.req (content = stem) -> <stem>.bgra + <stem>.size; eval.req (content = JS
//   expression) -> eval.out (JSON string of the result, or {"error":...}). Used by construct.py.
// Args: [--headless] [--size WxH] [--pref name=value]... [URL]
//   default   = a plain winit window owned by this process, frames presented by us (no toolbar, no tabs)
//   --headless = software offscreen rendering context, no window
// A "paint" is one frame that Servo reported ready (notify_new_frame_ready) and that this host then painted.
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use euclid::Scale;
use servo::{
    DeviceIntSize, DevicePoint, InputEvent, KeyState, Location, Modifiers, MouseButton, MouseButtonAction, MouseButtonEvent,
    MouseMoveEvent, WebViewPoint, WheelDelta, WheelEvent, WheelMode, EventLoopWaker, PrefValue, RefreshDriver, RenderingContext, Servo, ServoBuilder,
    SoftwareRenderingContext, WebView, WebViewBuilder, WebViewDelegate, WindowRenderingContext,
};
use glow::HasContext;
use url::Url;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WKey, ModifiersState, NamedKey as WNamed, PhysicalKey};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
mod sdl_host;
mod zerocopy;
mod appserver;
use winit::window::{Window, WindowId};

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0
}

struct Config {
    url: String,
    out: PathBuf,
    shot_after_ms: u64,
    headless: bool,
    gl_present: bool, // --present gl: render offscreen, blit into our own GL window, call the platform swap ourselves
    size: (u32, u32),
    hz: Option<f64>, // --hz N (fixed refresh rate); None = the window's monitor refresh rate
    prefs: Vec<(String, PrefValue)>,
}

fn parse_pref(s: &str) -> (String, PrefValue) {
    let (k, v) = s.split_once('=').unwrap_or((s, "true"));
    let val = match v {
        "true" => PrefValue::Bool(true),
        "false" => PrefValue::Bool(false),
        _ => match v.parse::<i64>() {
            Ok(i) => PrefValue::Int(i),
            Err(_) => PrefValue::Str(v.to_string()),
        },
    };
    (k.to_string(), val)
}

fn config() -> Config {
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_string());
    let mut c = Config {
        url: env("BENCH_URL", ""),
        out: PathBuf::from(env("BENCH_OUT", ".")),
        shot_after_ms: env("BENCH_SHOT_AFTER_MS", "0").parse().unwrap_or(0),
        headless: env("BENCH_HEADLESS", "0") == "1",
        gl_present: true,
        size: (800, 600),
        hz: None,
        // Web APIs games commonly need that Servo 0.8 ships disabled; later --pref args override these.
        // dom_offscreen_canvas_enabled is NOT on: it leaves poli-survivors stuck at a 300x150 canvas (bisected).
        prefs: ["dom_indexeddb_enabled", "dom_storage_manager_api_enabled"].iter().map(|n| parse_pref(&format!("{n}=true"))).collect(),
    };
    let mut app: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--app" => app = args.next().map(PathBuf::from),
            "--headless" => c.headless = true,
            "--present" => c.gl_present = args.next().as_deref() != Some("surfman"),
            "--size" => {
                let s = args.next().unwrap_or_default();
                if let Some((w, h)) = s.split_once('x') {
                    c.size = (w.parse().unwrap_or(800), h.parse().unwrap_or(600));
                }
            },
            "--hz" => c.hz = args.next().and_then(|v| v.parse().ok()).filter(|h: &f64| *h > 0.0),
            "--pref" => c.prefs.push(parse_pref(&args.next().unwrap_or_default())),
            _ if a.starts_with("--pref=") => c.prefs.push(parse_pref(&a[7..])),
            _ if !a.starts_with("--") => c.url = a,
            other => eprintln!("servohost: ignoring unknown argument {other}"),
        }
    }
    // No explicit URL: serve the game (`--app DIR`, ./app next to the exe or cwd, or the embedded app/) over loopback HTTP
    if c.url.is_empty() {
        match appserver::Source::locate(app.clone()) {
            Some(src) => match appserver::serve(src) {
                Ok(u) => { eprintln!("servohost: serving the app at {u}"); c.url = u }
                Err(e) => { eprintln!("servohost: cannot start the app server: {e}"); std::process::exit(1) }
            },
            None => {
                eprintln!("servohost: no app found. Put your game in ./app (with an index.html), pass --app DIR, or give a URL.");
                std::process::exit(2)
            }
        }
    }
    c
}

/// Wakes the host's event loop from any thread (winit proxy or SDL custom event).
#[derive(Clone)]
struct Waker(Arc<dyn Fn() + Send + Sync>);
impl EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(self.clone())
    }
    fn wake(&self) {
        (self.0)()
    }
}

/// Paces Servo's animation frames (requestAnimationFrame) at a fixed rate on a fixed time grid, instead of Servo's
/// default 120 Hz timer. The window's real refresh rate is used by default, so the page sees the monitor's rate
/// without depending on the swap blocking (which stalls ~1 s per frame when the compositor does not show the window).
struct HzRefreshDriver {
    tx: Mutex<Sender<Box<dyn Fn() + Send + 'static>>>,
}
impl HzRefreshDriver {
    fn new(hz: f64) -> Arc<Self> {
        let (tx, rx) = channel::<Box<dyn Fn() + Send + 'static>>();
        let period = Duration::from_secs_f64(1.0 / hz);
        std::thread::Builder::new()
            .name("refresh-driver".into())
            .spawn(move || {
                let mut next = Instant::now();
                while let Ok(first) = rx.recv() {
                    // wait for the next tick of the grid, then fire every callback registered by then
                    next += period;
                    let now = Instant::now();
                    if next > now { std::thread::sleep(next - now) } else { next = now } // fell behind: resync
                    let mut cbs = vec![first];
                    while let Ok(cb) = rx.try_recv() { cbs.push(cb) }
                    for cb in cbs { cb() }
                }
            })
            .expect("refresh driver thread");
        Arc::new(Self { tx: Mutex::new(tx) })
    }
}
impl RefreshDriver for HzRefreshDriver {
    fn observe_next_frame(&self, cb: Box<dyn Fn() + Send + 'static>) {
        let _ = self.tx.lock().unwrap().send(cb);
    }
}
struct RcDriver(Arc<HzRefreshDriver>);
impl RefreshDriver for RcDriver {
    fn observe_next_frame(&self, cb: Box<dyn Fn() + Send + 'static>) { self.0.observe_next_frame(cb) }
}

struct Delegate {
    window: Option<Rc<Window>>,
    frame_ready: Cell<bool>,
    scale: Cell<f64>,
    /// The `<select>` Servo asked us to present. Servo draws no popup of its own, so the host injects one into the page
    /// (which applies the choice to the focused <select> itself: Servo dismisses the request on the click, before any answer could be read back).
    select: RefCell<Option<servo::SelectElement>>,
    /// Fullscreen state the page asked for (Fullscreen API); the host applies it to its window.
    fullscreen_req: Cell<Option<bool>>,
}

fn js_str(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

const SELECT_CLOSE_JS: &str = "(()=>{for(const i of ['__sh_sel','__sh_bd']){const e=document.getElementById(i);if(e)e.remove()}})()";

fn select_popup_js(se: &servo::SelectElement, scale: f64) -> String {
    use servo::SelectElementOptionOrOptgroup as G;
    let sel = se.selected_options();
    let mut items: Vec<String> = Vec::new();
    let fmt = |o: &servo::SelectElementOption, group: bool| {
        format!("{{id:{},label:{},disabled:{},sel:{},group:{}}}", o.id, js_str(&o.label), o.is_disabled, sel.contains(&o.id), group)
    };
    for g in se.options() {
        match g {
            G::Option(o) => items.push(fmt(o, false)),
            G::Optgroup { label, options } => {
                items.push(format!("{{id:-2,label:{},disabled:true,sel:false,header:true}}", js_str(label)));
                for o in options { items.push(fmt(o, true)); }
            },
        }
    }
    let r = se.position();
    let (x, y, w, h) = (r.min.x as f64 / scale, r.min.y as f64 / scale, r.width() as f64 / scale, r.height() as f64 / scale);
    format!(
        "(()=>{{{close};const tgt=document.activeElement;const bd=document.createElement('div');bd.id='__sh_bd';bd.style.cssText='position:fixed;left:0;top:0;right:0;bottom:0;z-index:2147483646;background:transparent';bd.onmousedown=ev=>{{ev.stopPropagation();{close}}};
const d=document.createElement('div');d.id='__sh_sel';d.style.cssText='position:fixed;z-index:2147483647;left:{x}px;top:{top}px;min-width:{w}px;max-height:50vh;overflow:auto;background:#fff;color:#111;border:1px solid #777;border-radius:3px;font:14px/1.5 sans-serif;box-shadow:0 3px 10px rgba(0,0,0,.45);text-align:left;box-sizing:border-box';
for(const o of [{items}]){{const e=document.createElement('div');e.textContent=o.label;e.style.cssText='padding:2px 10px;white-space:nowrap;cursor:default;'+(o.header?'font-weight:bold;color:#555':'')+(o.group?'padding-left:22px;':'')+(o.disabled&&!o.header?'color:#999;':'')+(o.sel?'background:#cde;':'');
if(!o.disabled){{e.onmouseenter=()=>{{e.style.background='#38f';e.style.color='#fff'}};e.onmouseleave=()=>{{e.style.background=o.sel?'#cde':'';e.style.color=''}};e.onmousedown=ev=>{{ev.stopPropagation();ev.preventDefault();if(tgt&&tgt.options&&tgt.options[o.id]){{if(tgt.multiple){{tgt.options[o.id].selected=!tgt.options[o.id].selected}}else{{tgt.selectedIndex=o.id}}tgt.dispatchEvent(new Event('input',{{bubbles:true}}));tgt.dispatchEvent(new Event('change',{{bubbles:true}}))}}{close}}};}}d.appendChild(e)}}
document.body.appendChild(bd);document.body.appendChild(d)}})()",
        close = "(()=>{for(const i of ['__sh_sel','__sh_bd']){const e=document.getElementById(i);if(e)e.remove()}})()",
        x = x, top = y + h, w = w, items = items.join(",")
    )
}
impl WebViewDelegate for Delegate {
    fn show_console_message(&self, _: WebView, level: servo::ConsoleLogLevel, message: String) {
        if std::env::var_os("BENCH_CONSOLE").is_some() { eprintln!("[console {level:?}] {message}"); }
    }
    fn notify_crashed(&self, _: WebView, reason: String, backtrace: Option<String>) {
        eprintln!("[crashed] {reason} {}", backtrace.unwrap_or_default());
    }
    fn show_embedder_control(&self, webview: WebView, control: servo::EmbedderControl) {
        if let servo::EmbedderControl::SelectElement(se) = control {
            webview.evaluate_javascript(select_popup_js(&se, self.scale.get()), |_| {});
            *self.select.borrow_mut() = Some(se);
        }
    }
    fn hide_embedder_control(&self, webview: WebView, _: servo::EmbedderControlId) {
        if self.select.borrow_mut().take().is_some() {
            webview.evaluate_javascript(SELECT_CLOSE_JS.to_string(), |_| {});
        }
    }
    fn notify_fullscreen_state_changed(&self, _: WebView, is_fullscreen: bool) {
        self.fullscreen_req.set(Some(is_fullscreen));
    }
    fn notify_new_frame_ready(&self, _: WebView) {
        self.frame_ready.set(true);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}


/// Own GL window + the platform swap call. Servo renders offscreen; each frame is read back, drawn as a textured quad
/// and swapped with `glXSwapBuffers` (Linux/X11), `SwapBuffers` (Windows/WGL) or `flushBuffer` (macOS/CGL), which is the
/// call overlays (Steam, RTSS, Discord...) hook. The host owns the window and the Present call.
/// What the blit needs from a window system: a current GL context on a window, its pixel size, and the platform swap.
/// The SDL backend (sdl_host.rs) calls `SDL_GL_SwapWindow`, i.e. `glXSwapBuffers` / `SwapBuffers` (WGL) / CGL flush,
/// which are the calls overlays hook.
trait GlBackend {
    fn make_current(&self) -> Result<(), String>;
    /// Release the context from this thread (Servo's own EGL context must be current for its paint).
    fn release(&self);
    fn swap(&self);
    fn no_vsync(&self);
    /// Drawable size in pixels.
    fn size(&self) -> (u32, u32);
}

/// Servo renders offscreen; each frame is read back, drawn as a textured quad in the host's own GL window and swapped
/// by the host. The host owns the window and the Present call.
struct Blit {
    backend: Box<dyn GlBackend>,
    gl: glow::Context,
    program: glow::Program,
    vao: glow::VertexArray,
    tex: glow::Texture,
    tex_size: Cell<(u32, u32)>,
    /// zero-copy path: a second texture bound to Servo's frame through an EGLImage
    tex2: glow::Texture,
    importer: Option<zerocopy::Importer>,
    pending_image: RefCell<Option<(u64, Option<zerocopy::DmaBuf>, u32, u32)>>,
    shared_tex: RefCell<std::collections::HashMap<u64, glow::Texture>>,
    shared_key: Cell<u64>,
    last_shared: Cell<bool>,
    /// Swap period (1 / refresh rate) and time of the last swap: overlays (Steam...) only redraw when the app swaps, so the
    /// host keeps swapping at the refresh rate even when the page produced no new frame.
    period: Cell<Duration>,
    last_swap: Cell<Instant>,
    /// Next scheduled swap (accumulated deadline: does not drift with processing time).
    next: Cell<Instant>,
}

impl Blit {
    fn backend_release(&self) { self.backend.release() }

    /// `gl` must belong to the backend's context, which must be current.
    fn new(gl: glow::Context, backend: Box<dyn GlBackend>, importer: Option<zerocopy::Importer>) -> Blit {
        let (program, vao, tex, tex2) = unsafe {
            let sh = |kind, src: &str| {
                let s = gl.create_shader(kind).unwrap();
                gl.shader_source(s, src);
                gl.compile_shader(s);
                assert!(gl.get_shader_compile_status(s), "shader: {}", gl.get_shader_info_log(s));
                s
            };
            let vs = sh(glow::VERTEX_SHADER, "#version 330 core\nout vec2 uv;uniform float flip;\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2, gl_VertexID&2);uv=vec2(p.x,mix(1.0-p.y,p.y,flip));gl_Position=vec4(p*2.0-1.0,0.0,1.0);}");
            let fs = sh(glow::FRAGMENT_SHADER, "#version 330 core\nin vec2 uv;out vec4 c;uniform sampler2D t;void main(){c=vec4(texture(t,uv).rgb,1.0);}");
            let program = gl.create_program().unwrap();
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);
            assert!(gl.get_program_link_status(program), "link: {}", gl.get_program_info_log(program));
            let vao = gl.create_vertex_array().unwrap();
            let tex = gl.create_texture().unwrap();
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            let tex2 = gl.create_texture().unwrap();
            gl.bind_texture(glow::TEXTURE_2D, Some(tex2));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            (program, vao, tex, tex2)
        };
        Blit { backend, gl, program, vao, tex, tex2, importer, pending_image: RefCell::new(None), shared_tex: RefCell::new(Default::default()), shared_key: Cell::new(0), last_shared: Cell::new(false), tex_size: Cell::new((0, 0)), period: Cell::new(Duration::from_millis(16)), last_swap: Cell::new(Instant::now()), next: Cell::new(Instant::now()) }
    }

    /// Draw a frame and call the platform swap. `img` = a new frame to upload; `None` = redraw the last one.
    fn present(&self, img: Option<&servo::RgbaImage>) {
        if img.is_none() && self.tex_size.get() == (0, 0) && self.pending_image.borrow().is_none() { return; }
        if let Err(e) = self.backend.make_current() { eprintln!("servohost: GL make_current failed: {e}"); return; }
        let win = { let (w, h) = self.backend.size(); PhysicalSize::new(w, h) };
        unsafe {
            let gl = &self.gl;
            let dbg = |what: &str| { if std::env::var_os("BENCH_BLIT_DUMP").is_some() { let e = gl.get_error(); if e != 0 { eprintln!("servohost: GL error 0x{e:x} after {what}"); } } };
            dbg("(before blit)");
            let pending = self.pending_image.borrow_mut().take();
            if let (Some((key, dmabuf, w, h)), Some(imp)) = (pending, &self.importer) {
                if let Some(d) = dmabuf {
                    let t = gl.create_texture().unwrap();
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    let ok = imp.import(gl, &d);
                    eprintln!("servohost: dma-buf import {}", if ok { "ok" } else { "FAILED" });
                    self.shared_tex.borrow_mut().insert(key, t);
                }
                self.shared_key.set(key);
                self.tex_size.set((w, h));
                self.last_shared.set(true);
            } else {
                self.last_shared.set(img.is_none() && self.last_shared.get());
            }
            gl.bind_texture(glow::TEXTURE_2D, Some(if self.last_shared.get() { self.shared_tex.borrow().get(&self.shared_key.get()).copied().unwrap_or(self.tex2) } else { self.tex }));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            dbg("pixel_store");
            if let Some(img) = img {
                let (w, h) = (img.width(), img.height());
                if self.tex_size.get() != (w, h) {
                    gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w as i32, h as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(img.as_raw())));
                    self.tex_size.set((w, h));
                } else {
                    gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, w as i32, h as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(img.as_raw())));
                }
            }
            dbg("texture upload");
            gl.viewport(0, 0, win.width as i32, win.height as i32);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            dbg("viewport/state");
            gl.use_program(Some(self.program));
            gl.uniform_1_f32(gl.get_uniform_location(self.program, "flip").as_ref(), if self.last_shared.get() { 1.0 } else { 0.0 });
            dbg("use_program");
            gl.bind_vertex_array(Some(self.vao));
            dbg("bind_vertex_array");
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            if let Some(dir) = std::env::var_os("BENCH_BLIT_DUMP") {
                // debug: dump the window's back buffer once (what the platform swap is about to present)
                thread_local!(static N: Cell<u32> = Cell::new(0));
                let n = N.with(|c| { c.set(c.get() + 1); c.get() });
                let err = gl.get_error();
                if n == 1 || err != 0 { eprintln!("servohost: blit frame {n}, GL error 0x{err:x}"); }
                if n == 90 {
                    let mut px = vec![0u8; (win.width * win.height * 4) as usize];
                    gl.read_pixels(0, 0, win.width as i32, win.height as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
                    let _ = std::fs::write(std::path::PathBuf::from(dir).join("blit.rgba"), &px);
                    let _ = std::fs::write(std::path::PathBuf::from(std::env::var_os("BENCH_BLIT_DUMP").unwrap()).join("blit.size"), format!("{} {}", win.width, win.height));
                }
            }
        }
        let t_swap = Instant::now();
        self.backend.swap();
        if t_swap.elapsed() > Duration::from_millis(250) {
            // e.g. the compositor stopped sending frame callbacks (window hidden): do not stall the whole host
            eprintln!("servohost: swap blocked {:.0} ms, turning vsync off", t_swap.elapsed().as_secs_f64() * 1e3);
            self.backend.no_vsync();
        }
        self.last_swap.set(Instant::now());
        self.next.set(Instant::now() + self.period.get());
        if std::env::var_os("BENCH_TRACE").is_some() {
            thread_local!(static SW: Cell<(u32, Option<Instant>)> = Cell::new((0, None)));
            SW.with(|c| { let (n, t0) = c.get(); let t0 = t0.unwrap_or_else(Instant::now); let n = n + 1;
                if t0.elapsed() >= Duration::from_secs(2) { eprintln!("swaps/s {:.1}", n as f64 / t0.elapsed().as_secs_f64()); c.set((0, Some(Instant::now()))); } else { c.set((n, Some(t0))); } });
        }
        self.backend.release();
    }
}


struct Running {
    servo: Servo,
    webview: WebView,
    ctx: Rc<dyn RenderingContext>,
    window_ctx: Option<Rc<WindowRenderingContext>>,
    delegate: Rc<Delegate>,
    started: Instant,
    paints: RefCell<Vec<f64>>,
    first_frame: Cell<f64>,
    shot_requested: Cell<bool>,
    blit: Option<Blit>,
    zc: Option<zerocopy::ZeroCopy>,
    cursor: Cell<(f32, f32)>,
    mods: Cell<ModifiersState>,
}

struct App {
    cfg: Config,
    waker: Waker,
    run: Option<Running>,
}

fn save_shot(out: PathBuf, stem: String) -> impl FnOnce(Result<servo::RgbaImage, servo::ScreenshotCaptureError>) + 'static {
    move |res| match res {
        Ok(img) => {
            let (w, h) = (img.width(), img.height());
            let mut bgra = img.into_raw();
            for px in bgra.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
            let _ = std::fs::write(out.join(format!("{stem}.bgra")), bgra);
            let _ = std::fs::write(out.join(format!("{stem}.size")), format!("{w} {h}"));
        },
        Err(e) => eprintln!("servohost: screenshot failed: {e:?}"),
    }
}

fn js_to_json(v: &servo::JSValue) -> String {
    use servo::JSValue::*;
    match v {
        String(s) => s.clone(),
        Boolean(b) => b.to_string(),
        Number(n) => n.to_string(),
        other => format!("{other:?}"),
    }
}

impl Running {
    fn point(&self) -> WebViewPoint {
        let (x, y) = self.cursor.get();
        WebViewPoint::Device(DevicePoint::new(x, y))
    }
    fn paint(&self) {
        let t0 = Instant::now();
        self.webview.paint();
        let t1 = Instant::now();
        if let Some(w) = &self.window_ctx {
            w.present();
        }
        if let Some(b) = &self.blit {
            let sz = self.ctx.size();
            if let Some(zc) = &self.zc {
                self.ctx.prepare_for_rendering();
                if let Some((key, dmabuf)) = zc.export(&self.ctx.glow_gl_api(), sz.width, sz.height) {
                    self.ctx.make_not_current();
                    *b.pending_image.borrow_mut() = Some((key, dmabuf, sz.width, sz.height));
                    b.present(None);
                    self.after_paint(t0, t1);
                    return;
                }
            }
            if let Some(img) = self.ctx.read_to_image(servo::DeviceIntRect::from_size(servo::DeviceIntSize::new(sz.width as i32, sz.height as i32))) {
                self.ctx.make_not_current();
                b.present(Some(&img));
            }
        }
        self.after_paint(t0, t1);
    }

    fn after_paint(&self, t0: Instant, t1: Instant) {
        if std::env::var_os("BENCH_TRACE").is_some() {
            eprintln!("paint {:.1} ms, present {:.1} ms", (t1 - t0).as_secs_f64() * 1e3, t1.elapsed().as_secs_f64() * 1e3);
        }
        let t = now_ms();
        if self.first_frame.get() == 0.0 {
            self.first_frame.set(t);
        }
        self.paints.borrow_mut().push(t);
    }

    fn write_host_json(&self, out: &PathBuf) {
        let s = self.webview.size();
        let paints = self.paints.borrow().iter().map(|p| format!("{p:.2}")).collect::<Vec<_>>().join(",");
        let json = format!(
            "{{\"first_frame_epoch_ms\":{:.3},\"frame_size\":[{},{}],\"paints\":[{}]}}",
            self.first_frame.get(), s.width as i64, s.height as i64, paints
        );
        let _ = std::fs::write(out.join("host.json.tmp"), json);
        let _ = std::fs::rename(out.join("host.json.tmp"), out.join("host.json"));
    }
}

impl ApplicationHandler<()> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.run.is_some() {
            return;
        }
        let size = PhysicalSize::new(self.cfg.size.0, self.cfg.size.1);
        let (window, ctx, window_ctx, blit): (Option<Rc<Window>>, Rc<dyn RenderingContext>, Option<Rc<WindowRenderingContext>>, Option<Blit>) =
            if self.cfg.headless {
                let c = SoftwareRenderingContext::new(size).expect("software rendering context");
                (None, Rc::new(c), None, None)
            } else {
                let attrs = Window::default_attributes().with_title("servohost").with_inner_size(size);
                let w = Rc::new(el.create_window(attrs).expect("window"));
                let hz = self.cfg.hz.or_else(|| {
                    w.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map(|mhz| mhz as f64 / 1000.0)
                }).unwrap_or(60.0);
                eprintln!("servohost: refresh driver at {hz:.2} Hz");
                let c = Rc::new(
                    WindowRenderingContext::new_with_refresh_driver(
                        el.display_handle().expect("display handle"),
                        w.window_handle().expect("window handle"),
                        w.inner_size(),
                        Rc::new(RcDriver(HzRefreshDriver::new(hz))),
                    )
                    .expect("window rendering context"),
                );
                (Some(w), c.clone() as Rc<dyn RenderingContext>, Some(c), None)
            };
        let _ = ctx.make_current();
        let servo = ServoBuilder::default().event_loop_waker(Box::new(self.waker.clone())).build();
        for (k, v) in self.cfg.prefs.drain(..) {
            servo.set_preference(&k, v);
        }
        let delegate = Rc::new(Delegate { window: window.clone(), frame_ready: Cell::new(false), scale: Cell::new(1.0), select: RefCell::new(None), fullscreen_req: Cell::new(None) });
        let scale = window.as_ref().map(|w| w.scale_factor() as f32).unwrap_or(1.0);
        delegate.scale.set(scale as f64);
        let webview = WebViewBuilder::new(&servo, ctx.clone())
            .url(Url::parse(&self.cfg.url).expect("BENCH_URL"))
            .hidpi_scale_factor(Scale::new(scale))
            .delegate(delegate.clone())
            .build();
        self.run = Some(Running {
            servo, webview, ctx, window_ctx, blit, zc: None, delegate, started: Instant::now(),
            paints: RefCell::new(vec![]), first_frame: Cell::new(0.0), shot_requested: Cell::new(false),
            cursor: Cell::new((0.0, 0.0)), mods: Cell::new(ModifiersState::empty()),
        });
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100)));
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: ()) {
        if let Some(r) = &self.run {
            r.servo.spin_event_loop();
            // headless: there is no RedrawRequested, paint as soon as Servo says a frame is ready
            if r.window_ctx.is_none() && r.blit.is_none() && r.delegate.frame_ready.replace(false) {
                r.paint();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        let Some(r) = &self.run else { return };
        r.servo.spin_event_loop();
        match ev {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => {
                // only paint frames Servo reported ready (winit also sends redraws for expose/focus; those are not new frames)
                if r.delegate.frame_ready.replace(false) {
                    r.paint();
                }
            },
            WindowEvent::Resized(s) => {
                r.webview.resize(s)
            },
            // Input: the host forwards winit events to the page (a game needs keyboard, mouse and wheel).
            WindowEvent::CursorMoved { position, .. } => {
                r.cursor.set((position.x as f32, position.y as f32));
                r.webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(r.point())));
            },
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    winit::event::MouseButton::Left => MouseButton::Primary,
                    winit::event::MouseButton::Right => MouseButton::Secondary,
                    winit::event::MouseButton::Middle => MouseButton::Auxiliary,
                    winit::event::MouseButton::Back => MouseButton::Back,
                    winit::event::MouseButton::Forward => MouseButton::Forward,
                    winit::event::MouseButton::Other(n) => MouseButton::Other(n),
                };
                let a = if state == ElementState::Pressed { MouseButtonAction::Down } else { MouseButtonAction::Up };
                r.webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(a, b, r.point())));
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y, mode) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64 * 76.0, y as f64 * 76.0, WheelMode::DeltaPixel),
                    MouseScrollDelta::PixelDelta(d) => (d.x, d.y, WheelMode::DeltaPixel),
                };
                let _ = mode;
                r.webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(WheelDelta { x, y, z: 0.0, mode }, r.point())));
            },
            WindowEvent::ModifiersChanged(m) => r.mods.set(m.state()),
            WindowEvent::KeyboardInput { event, .. } => {
                let key = match &event.logical_key {
                    WKey::Character(c) => servo::Key::Character(c.to_string()),
                    WKey::Named(WNamed::Space) => servo::Key::Character(" ".into()),
                    WKey::Named(n) => format!("{n:?}").parse::<servo::NamedKey>().map(servo::Key::Named).unwrap_or(servo::Key::Named(servo::NamedKey::Unidentified)),
                    _ => servo::Key::Named(servo::NamedKey::Unidentified),
                };
                let code = match event.physical_key {
                    PhysicalKey::Code(c) => format!("{c:?}").parse::<servo::Code>().unwrap_or(servo::Code::Unidentified),
                    _ => servo::Code::Unidentified,
                };
                let m = r.mods.get();
                let mut modifiers = Modifiers::empty();
                if m.shift_key() { modifiers |= Modifiers::SHIFT; }
                if m.control_key() { modifiers |= Modifiers::CONTROL; }
                if m.alt_key() { modifiers |= Modifiers::ALT; }
                if m.super_key() { modifiers |= Modifiers::META; }
                let location = match event.location {
                    winit::keyboard::KeyLocation::Left => Location::Left,
                    winit::keyboard::KeyLocation::Right => Location::Right,
                    winit::keyboard::KeyLocation::Numpad => Location::Numpad,
                    _ => Location::Standard,
                };
                let ke = keyboard_types::KeyboardEvent {
                    state: if event.state == ElementState::Pressed { KeyState::Down } else { KeyState::Up },
                    key, code, location, modifiers, repeat: event.repeat, is_composing: false,
                };
                r.webview.notify_input_event(InputEvent::Keyboard(servo::KeyboardEvent::new(ke)));
            },
            _ => {},
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(r) = &self.run else { return };
        r.servo.spin_event_loop();
        if r.poll_controls(&self.cfg) {
            el.exit();
            return;
        }
        let mut wake = Duration::from_millis(100);
        if let Some(b) = &r.blit {
            // keep the platform swap going at exactly the refresh rate (overlays only redraw on swap)
            let now = Instant::now();
            if now >= b.next.get() {
                let planned = b.next.get();
                r.ctx.make_not_current();
                b.present(None);
                let mut nn = planned + b.period.get();
                if nn <= Instant::now() { nn = Instant::now() + b.period.get(); }
                b.next.set(nn);
            }
            wake = wake.min(b.next.get().saturating_duration_since(Instant::now()));
        }
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + wake));
    }
}

impl Running {
    /// Control files written by construct.py / tests; returns true when the host should exit (a `stop` file appeared).
    fn poll_controls(&self, cfg: &Config) -> bool {
        self.servo.spin_event_loop();
        if self.cfg_stop(&cfg.out) {
            self.write_host_json(&cfg.out);
            return true;
        }
        if cfg.shot_after_ms > 0 && !self.shot_requested.get() && self.started.elapsed() >= Duration::from_millis(cfg.shot_after_ms) {
            self.shot_requested.set(true);
            self.webview.take_screenshot(None, save_shot(cfg.out.clone(), "shot".into()));
        }
        // control files from construct.py
        let req = cfg.out.join("shot.req");
        if let Ok(stem) = std::fs::read_to_string(&req) {
            let _ = std::fs::remove_file(&req);
            self.webview.take_screenshot(None, save_shot(cfg.out.clone(), stem.trim().to_string()));
        }
        // test hook: input.req = "click X Y" (device pixels) sends a real mouse click through the same input path as the window
        if let Ok(txt) = std::fs::read_to_string(cfg.out.join("input.req")) {
            let _ = std::fs::remove_file(cfg.out.join("input.req"));
            let p: Vec<&str> = txt.split_whitespace().collect();
            if let ["click", x, y] = p.as_slice() {
                if let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) {
                    let pt = WebViewPoint::Device(DevicePoint::new(x, y));
                    self.webview.notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(pt)));
                    self.webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(MouseButtonAction::Down, MouseButton::Primary, pt)));
                    self.webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(MouseButtonAction::Up, MouseButton::Primary, pt)));
                }
            }
        }
        let req = cfg.out.join("eval.req");
        if let Ok(js) = std::fs::read_to_string(&req) {
            let _ = std::fs::remove_file(&req);
            let out = cfg.out.clone();
            self.webview.evaluate_javascript(js, move |res| {
                let body = match res {
                    Ok(v) => js_to_json(&v),
                    Err(e) => format!("{{\"error\":{:?}}}", format!("{e:?}")),
                };
                let _ = std::fs::write(out.join("eval.tmp"), body);
                let _ = std::fs::rename(out.join("eval.tmp"), out.join("eval.out"));
            });
        }
        false
    }
}

impl Running {
    fn cfg_stop(&self, out: &PathBuf) -> bool {
        out.join("stop").exists()
    }
}

fn main() {
    rustls::crypto::aws_lc_rs::default_provider().install_default().expect("crypto provider");
    let cfg = config();
    // windowed (default): SDL3 window + GL blit, so the host owns the window and the swap call and overlays (Steam)
    // can hook the swap and read input through Xlib. --headless and --present surfman use the winit path below.
    if !cfg.headless && cfg.gl_present {
        sdl_host::run(cfg);
        return;
    }
    // The refresh driver is the pacer; do not let Mesa's vsync make Present block (it stalls ~1 s/frame when the
    // compositor is not showing the window). Respect an explicit user setting.
    if std::env::var_os("vblank_mode").is_none() { unsafe { std::env::set_var("vblank_mode", "0") } }
    let _ = DeviceIntSize::new(0, 0); // keep the re-export linked for API checks
    let el = EventLoop::<()>::with_user_event().build().expect("event loop");
    let proxy = el.create_proxy();
    let mut app = App { waker: Waker(Arc::new(move || { let _ = proxy.send_event(()); })), cfg, run: None };
    el.run_app(&mut app).expect("run");
}
