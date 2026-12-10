# servohost

A small host for [Servo](https://servo.org) (`libservo` 0.8) that owns the window and the Present call, so overlays
(Steam, RTSS, ...) can hook it. Servo renders offscreen; each frame is drawn into the host's own SDL3 OpenGL window and
swapped by the host (`glXSwapBuffers` on Linux/X11, WGL / CGL elsewhere).

## Build

    cargo build --profile small      # ~24 MiB compressed, 4-7 min (fat LTO)
    cargo build --profile dbg        # fast iteration, symbols

Needs SDL3 (3.4+), cmake and GStreamer development packages. Binary: `target/small/servohost`.

## Use it as a template

Put your HTML game in `app/` (it needs an `index.html`; a placeholder is there). `servohost` serves it to Servo over a
loopback HTTP server (127.0.0.1, random port): web games need a real origin for fetch, ES modules, IndexedDB, service
workers and media range requests, which `file://` does not give.

The app is found in this order: `--app DIR`, `app/` next to the executable, `./app`, then the copy baked into the binary.

    target/small/servohost                       # runs ./app
    target/small/servohost --app path/to/game    # another folder
    target/small/servohost https://example.com   # or any URL (also BENCH_URL=...)

Single-file distribution: `cargo build --profile small --features embed` bakes `app/` into the executable.
Without `embed`, ship the `app/` folder next to the binary.

Steam overlay test (Linux): add `SteamAppId=480 SteamGameId=480 LD_PRELOAD=$HOME/.local/share/Steam/ubuntu12_64/gameoverlayrenderer.so`.

Options: `--size WxH`, `--hz N` (swap / refresh rate, default: the display's), `--pref name=value` (Servo preference,
e.g. `dom_webgl2_enabled=true`), `--headless`, `--present surfman` (winit window, Servo presents directly).

Defaults: IndexedDB, Storage API, media (GStreamer) on. WebGL2 and OffscreenCanvas off (enable per game).

## What the host does

- SDL3 window + GL blit, Xlib-based events (the Steam overlay reads input through Xlib, not XCB).
- Keyboard, mouse, wheel forwarding; `<select>` popup; Fullscreen API (`F` in games).
- Pointer Lock emulation (Servo 0.8 has none): injected script + SDL relative mouse mode.
- Refresh pacing: swaps at the display's rate even when the page is idle, so overlays keep redrawing.

## Debug / experimental

- `BENCH_TRACE=1` per-frame timings and swaps/s; `BENCH_CONSOLE=1` page console on stderr.
- `SERVOHOST_GLPROF=1` logs WebGL calls per second (with `BENCH_CONSOLE=1`).
- `SERVOHOST_ZEROCOPY=1` dma-buf frame sharing instead of CPU read-back: AMD only, needs
  `AMD_DEBUG=nodcc,notiling` (the tiled buffer cannot be imported). Off by default.
- `BENCH_OUT=DIR` control files: `shot.req` (screenshot), `input.req` (`click X Y`), `eval.req` (JS), `stop`.

## Patches

`patches/` holds two patched crates (see `patches/README.md`): `drawImage(<WebGL canvas>)` support and an offscreen
GPU rendering context.
