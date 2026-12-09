## How to read the table above

Rows tagged with extra switches are the **same engine, same build**, re-run with those switches. They exist because the first
numbers are dominated by *which software rasterizer ran*, not by the engine:

- Default switches (`--use-angle=swiftshader`, as the brief specifies) put CEF and Electron on **SwiftShader (Vulkan)**: 5–9 fps at N=1000.
- **Qt WebEngine and Servo ran on Mesa llvmpipe** (Qt cannot be forced onto SwiftShader here; Servo uses the system GL). They look 4× faster,
  but when CEF and Electron are forced onto llvmpipe too (`--use-angle=gl --disable-gpu-compositing`) they reach 54 fps at N=1000,
  14 / 7 / 3.6 fps at 5000 / 10000 / 20000 — the same as, or better than, Qt (35 / 13 / 6.6 / 3.5) and Servo (34 / 12 / 6 / 3.4). *(measured here)*
- Consequence: **in software mode the engines are within noise of each other once the rasterizer is equal; do not read the first rows as "CEF is slow".**
  Which engine is faster on a real GPU is *unknown* until `./run.sh --mode gpu` is run on a GPU machine.
- With the llvmpipe configuration the host received as many frames as the page produced (CEF `OnPaint` 54.1/s vs 54.1 fps in page; at N=10000 7.2 vs 7.1)
  and CEF's in-page fps equals the plain-window Chromium baseline (54.1 vs 54.4 at N=1000): **no off-screen rendering overhead is visible in software mode**. *(measured here; the readback cost on a GPU path (`OnAcceleratedPaint`) is not measured)*

## Evidence summary (measured here)

| engine | started + loaded the page | WebGL2 | host-side screenshots probe / N=1000 / N=10000 |
|---|---|---|---|
| CEF 158.0.7 (C++ windowless host) | yes (`[cefhost] loaded …`, first `OnPaint` 800x600) | yes, ANGLE/SwiftShader or llvmpipe | all three non-blank (see Evidence table) |
| Servo 0.8.0 | yes (page request + first rAF logged) | **off by default** (`getContext('webgl2')` returns null; Pixi falls back to WebGL1). With `--pref=dom_webgl2_enabled=true` WebGL2 works and the full matrix was re-run (`servo.software-webgl2.json`) — WebGL2 is still an open feature-tracking item upstream with known missing pieces (servo/servo#41394) | all three non-blank in both configurations, taken through Servo's WebDriver |
| Qt WebEngine 6.12.1 (Chromium 140) | yes (`[qthost] loaded …`) | yes, ANGLE/llvmpipe | all three non-blank (needed `--disable-gpu-compositing`; without it the grab was a blank image and the browser process crashed with SIGTRAP) |
| Chromium baseline (Electron 45.6.2, Chromium 156) | yes | yes | all three non-blank, via `capturePage()` |
| WPE WebKit 2.54.4 (MiniBrowser bundle, `--headless`, WebDriver) | yes | yes (`WebGL 2.0`; renderer strings are masked by WebKit) | all three non-blank, 800x600 over WebDriver |

No engine produced a blank or failed run (see "Failed runs": none). Observations worth knowing: CEF helper processes print
`*** stack smashing detected ***` while shutting down although the host exits with code 0 (cause not investigated; it is possibly an artefact of building the
host with this machine's GCC 16 hardening flags); CEF needs `--no-sandbox` (the `chrome-sandbox` helper cannot be made setuid without root).

## Ranking against our criteria

| criterion | CEF (OSR) | Qt WebEngine | Servo | notes |
|---|---|---|---|---|
| (a) renders Construct-style WebGL/2D games correctly | **1st** — WebGL2, Canvas2D, Pixi bunnymark correct on the host-side pixels *(measured)* | **2nd/tie** — same, with caveats: needs software compositing here; frames come from `grab()` polling, not a paint callback *(measured)* | **3rd** — WebGL2 is off by default; with the experimental pref it runs the bunnymark in WebGL2 at the same speed as WebGL1 *(measured)*, but upstream lists missing pieces (servo/servo#41394), so completeness for real games is unproven; the real export was not tried | Chromium-based engines run the same JS/GL stack as the baseline, so compatibility with Chromium-targeted games is expected *(documentation/inference, not measured on a Construct export)* |
| (b) multi-platform | Linux x64 **verified**. Windows/macOS/Linux builds and shared-texture OSR (`OnAcceleratedPaint`) are documented by CEF *(assumed, header comments read)* | Linux **verified**. Windows/macOS/Linux builds are documented by Qt *(assumed)* | Linux x64 **verified**. Release assets exist for Windows, macOS, Linux (x64/arm64), Android, OHOS *(verified from the release listing, not run)*. Embedding is via libservo; servoshell has no per-frame host callback *(measured: none)* | Windows/macOS were **not** run |
| (c) small | 516 MB (libcef alone 483 MB stripped) — **largest**; manifest validated by a staged run | 306 MB (Qt libs + QtWebEngineProcess + resources; Python/PySide excluded) | **132 MB** + ~15 MB GStreamer shared libs (system-provided on most desktops; an earlier revision said 32 MB because symlinks were double-counted) — **smallest** | Electron baseline: 261 MB. Manifests are file lists; only the CEF one was verified by running from a staged copy |

### WPE WebKit (the non-Chromium engine added later)

| criterion | WPE WebKit 2.54.4 | notes |
|---|---|---|
| (a) renders WebGL2 / Canvas2D games | **works** — WebGL 2.0, Pixi BunnyMark correct on host-side pixels, 3/3 runs in every cell *(measured)* | speed in the table above; only comparable to the others once the rasterizer is equal, which WebKit does not let us confirm (renderer string masked) |
| (b) multi-platform | Linux x64 **verified** (official bundle). WPE targets Linux/embedded; **no Windows/macOS WPE**. On macOS the equivalent is WKWebView, on Windows WebView2 (Chromium) *(documentation, not run)* | a Linux-only answer to a cross-platform question |
| (c) small | **787 MB** as shipped (core `libWPEWebKit` ~140 MB; the rest is a bundled libc/Mesa/ICU that a system install would not carry) — **largest bundle**; a distro install would be ~150 MB (Arch `wpewebkit` package listing, not measured) | not directly comparable with the file-list manifests above |
| host frame access | WPE has a headless backend that exports frames (documented, WebKit sources read); **not exercised here** — this benchmark drove MiniBrowser over WebDriver | so no host frames/s and no demonstration that a host can own Present |

## Real Construct games (`./construct.sh`; headless VPS, no sound device — see `results/*/*/construct/REPORT-construct.md`)

Three public Construct 3 exports (MinicraftJS, Helmet Piggy, Poli Survivors) loaded in each engine, screenshots at 10 / 25 / 45 s, compared by eye with the Chromium (Electron) control. *(measured here; no input sent, no fps, so "renders" is not "playable")*

| game | Servo default | Servo `webgl2` pref | Servo other prefs | WPE WebKit | Chromium control |
|---|---|---|---|---|---|
| Helmet Piggy | renders | **blank** | renders | renders | renders |
| Poli Survivors | renders | renders | **blank** (blob worker blocked as mixed content) | renders | renders |
| MinicraftJS | **stuck on loading bar** (`AudioContext` creation fails: no sound device here) | same | same | reaches the username screen | reaches the username screen |

- **Do not enable Servo's experimental prefs for Construct**: each broke a different game, so there is no safe combination here; the default settings were best.
- **WPE WebKit ran all three**, including MinicraftJS (where its `AudioContext` is created in a `suspended` state without a device). Servo's MinicraftJS stall cannot be attributed to Servo vs this VPS until it is re-run with `./construct.sh --headed` on a machine with a sound device.
- Servo default renders Poli Survivors with ~2870 distinct colours versus 51–59 for WPE, Chromium and Servo-with-WebGL2 on the same frame size, although the screenshots look alike at a glance: Servo's default (WebGL1) path produces different pixels (texture filtering?). Cause not investigated.
- Poli Survivors shows `Vida:` without a value on Servo default in two captures (Chromium shows `Vida: 10`); game states differed, so not claimed as a bug.
- Servo ranks above its earlier position **for page support** (two of three games fine by default), but the audio/loading question and the pref sensitivity are open.

## Which engine I would pick

**CEF in off-screen mode**, for this use case, with the caveat that size is its cost.

- It is the only candidate where everything the host needs was measured here: WebGL2 + Canvas2D correct, a real per-frame host callback
  (`OnPaint`, and a documented shared-texture path for GPU frames) so the host can own the window and Present, and no visible off-screen overhead against plain Chromium.
- Qt WebEngine gets the same web platform (an older Chromium, 140) but wraps it in a large Qt dependency, needed a non-default flag to work off-screen,
  and exposes frames through polled `grab()` rather than a paint callback — a worse fit for "host owns Present".
- WPE WebKit proves a non-Chromium engine with WebGL2 can run the page, but it is Linux-only and its frame export was not tested; keep it as the fallback to watch if Chromium must be avoided.
- Servo is the smallest and fastest to start, and WebGL2 is available behind an experimental pref (incomplete upstream), but its shell offers no frame callback and
  embedding means libservo; it is worth re-evaluating later, not now.
- This is a ranking from **software-rendering evidence on one 2-core machine**. It should be confirmed with `--mode gpu` (especially the `OnAcceleratedPaint` path) before committing.

## What this does not prove

| claim | status |
|---|---|
| Frame rates on a GPU, or any GPU/driver behaviour | **not measured** — software only (SwiftShader and llvmpipe), no `/dev/dri`. The `--mode gpu` path is implemented but **untested** |
| Absolute performance | measured on **2 cores of a shared VM**; background CPU per engine is listed in "Run noise" (the very first CEF pass, default switches, ran with a median 44 % background load — its numbers are the least reliable) |
| Windows / macOS | **not run**; multi-platform support is taken from documentation |
| Steam overlay hooking, Steamworks | **out of scope**, not tested; "host owns Present" is an argument from the API shape, not a demonstration |
| Real Construct exports | **not tested** — only PixiJS 7.4.3 BunnyMark and a Canvas2D equivalent |
| CEF via `cef-rs` | **not attempted** (a C++ host was used instead); rust-binding behaviour is unknown |
| Host frames/s comparability | CEF = paint callbacks, Qt = grab count capped near 62/s, Servo/WPE/Electron = none; not like-for-like |
| Memory | RSS sums count shared pages once per process (PSS is given); engines have different process models (CEF 11 processes, Electron 6, Qt 4, WPE 4, Servo 1) |
| Size on disk | file-list estimates; verified by a staged run only for CEF; Qt excludes Python/PySide; Servo excludes GStreamer (listed separately); WPE counts its whole bundle incl. bundled libc/Mesa/ICU |
| Stability over long sessions | only 13-second runs were made |

Documentation-sourced (not measured here): cross-platform availability of all engines, CEF's shared-texture OSR on Windows/macOS/Linux, Qt WebEngine's platform support.
