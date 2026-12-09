# webengine-bench

Off-screen rendering benchmark for embeddable web engines (CEF, Qt WebEngine, Servo, WPE WebKit, plus an Electron baseline), built to answer one question: **which light,
cross-platform engine can host HTML5 (Construct-style, WebGL/Canvas2D) games when the host process owns the
window and the Present call?** (so a host-side overlay can hook it).

| id | engine | how it is driven |
|---|---|---|
| `cef` | CEF 158 in windowless (off-screen) mode | small C++ host (`harness/cef`), frames counted in `OnPaint` |
| `servo` | Servo 0.8.0 (`servoshell`, published binary) | `--headless`, screenshots over its WebDriver |
| `qt` | Qt WebEngine 6.12 (PySide6 6.12.1) | `QWebEngineView` under `QT_QPA_PLATFORM=offscreen`, `grab()` on a timer |
| `wpe` | WPE WebKit 2.54.4 (official stable MiniBrowser bundle, non-Chromium) | `WPEWebDriver` launches `MiniBrowser --headless --size=800x600`; page + screenshots over WebDriver |
| `chromium` | baseline: Chromium in Electron 45 under Xvfb | plain window, same page, same switches |

The results of the first run (software rendering on a 2-core VM, no GPU) are in [`REPORT.md`](REPORT.md).
**Read the limits at the bottom before drawing conclusions.** The repo exists so the same run can be repeated on a
machine with a GPU and the two compared.

## What it measures

One static page (`page/`, served by a local HTTP server — never `file://`; PixiJS 7.4.3 is vendored, no CDN):

- **BunnyMark**, N = 1000 / 5000 / 10000 / 20000 bunnies, 3 s warm-up + 10 s measured, fixed 800x600 viewport,
  fixed RNG seed, same sprite. Two variants: **WebGL** (Pixi) and **Canvas2D** (plain `drawImage`; Pixi 7 has no
  canvas renderer, the simulation is identical).
- A **WebGL2 probe** (`probe.html`): `RENDERER`, `VERSION`, unmasked renderer, user agent, and a drawn triangle.

The page POSTs one JSON result per run to a collector (no JS eval needed), and the harness adds, per engine / variant / N,
**3 runs (fresh process each), reported as the median**:

- in-page `requestAnimationFrame` fps: mean, p5 low, frame-time p95;
- host-side frames per second (CEF `OnPaint`; Qt = number of successful `grab()` calls; Servo / Electron have no
  per-frame host callback → `–`);
- peak RSS (sum of VmRSS) and peak PSS of the whole process tree, mean CPU % — sampled once per second from `/proc`;
- time from process start to the first frame;
- size on disk of the minimal shippable runtime (`harness/manifests/*.txt`, debug symbols stripped, en-US locale only);
- **evidence**: per engine, three *host-side* screenshots (the pixels the host received, not an Xvfb capture):
  probe page, N=1000, N=10000. Each is checked for blankness; a blank image is reported as a failure.
- **machine noise**: machine-wide CPU not used by the engine and the load average, per run, so a noisy run is visible.

## Quick start (this is what the first run used: software rendering, no GPU)

Prerequisites (no root needed): `python3` ≥ 3.9, `curl`, `tar`, `unzip`, `sha256sum`, `g++` (for the CEF host),
`Xvfb`. `cmake` and `ninja` are taken from the system or installed with pip into `.tools/venv`.
Disk: about 4 GB free during setup/build (≈ 2.2 GB of engines + the CEF build tree), ~1 GB of archives are deleted after unpacking.

```bash
./setup.sh                 # downloads into engines/ (git-ignored), verifies every SHA-256 in versions.lock
./run.sh                   # all engines, --mode software, 3 runs  (≈ 45 min on 2 cores)
./run.sh --engine qt --quick   # one engine, 1 run, 2 sizes — a smoke test
```

`./run.sh [--engine cef|servo|qt|chromium|wpe|all] [--mode software|gpu] [--runs N] [--quick] [--extra-flags "..." --tag name]`

- `--mode software`: Chromium switches `--use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader
  --ignore-gpu-blocklist`, and its own Xvfb when there is no display. (`--no-sandbox` is passed to CEF/Electron/Qt
  because the downloaded `chrome-sandbox` helper is not setuid without root.)
- `--mode gpu`: no software-GL switches (`--ignore-gpu-blocklist --enable-gpu-rasterization` only), uses your real
  display (`DISPLAY`/`WAYLAND_DISPLAY` must be set), and records `nvidia-smi` / `glxinfo -B` / `vulkaninfo --summary`
  (when installed) into `machine.json` so a GPU run is distinguishable from a software one. CEF additionally
  enables the shared-texture path and counts `OnAcceleratedPaint` frames.
- It fails early, with a message naming the missing prerequisite and the command that fixes it.


## Real Construct games (`./construct.sh`)

The BunnyMark measures raw rendering. To check that an engine runs an *existing Construct 3 game page*, `construct.sh` loads real, public Construct 3 exports
(`harness/construct-games.txt`: name|url, hosted by their authors on GitHub Pages; nothing is copied into this repo), checks each URL is still a Construct export
(`generator: Scirra Construct`, `scripts/c3runtime.js`, content hashes are recorded), then screenshots it host-side at 10 / 25 / 45 s and records page state and engine log errors.

```bash
./setup.sh servo && ./setup.sh chromium && ./setup.sh wpe   # setup.sh takes one engine at a time (or ./setup.sh for all)
./construct.sh                              # Servo (default / webgl2 / other-prefs), Chromium control, WPE; writes results/<machine>/<date>/construct/
./construct.sh --headed --engine servo      # on a normal computer: real window, real GL/GPU and sound device
./construct.sh --engine servo --servo-variants default --shots 10,30 --games my-games.txt
```

Output: `construct.json`, `REPORT-construct.md` (generated) and `screenshots/` + `logs/` (git-ignored: the games are other people's work, so the screenshots are not published).
**A non-blank screenshot is not proof the game is playable**: no input is sent and no fps is measured; compare the screenshots with the Chromium control by eye.
On a headless VPS there is no sound device, so `AudioContext` creation fails in Servo and a game that waits on audio can stall on its loading screen; use `--headed` on a desktop to rule that out.

## Running it on a GPU machine (exact commands)

```bash
git clone https://github.com/<owner>/webengine-bench.git && cd webengine-bench
./setup.sh
DISPLAY=:0 ./run.sh --mode gpu          # a real X11/XWayland desktop session, GPU driver installed
# optional control passes used in the first report (same engine, other switches; results get a -<tag> suffix):
./run.sh --engine cef --extra-flags "--use-gl=angle --use-angle=gl --disable-gpu-compositing" --tag llvmpipe   # software mode only
```

Results are written to `results/<machine-id>/<UTC date>/`:

```
machine.json                  cpu / gpu / os / ram + nvidia-smi, glxinfo, vulkaninfo output when present
<engine>.<mode>[-tag].json    raw per-run results, medians, probe output, screenshot checks, log tail, exact command
screenshots/*.png             host-side screenshots (≈ 30–200 KB each)
REPORT-<mode>.md              generated tables
```

`<machine-id>` = first 12 hex chars of SHA-256 over `CPU model | GPU model | OS`. No host name, user name, IP or
home path is stored (paths in logs are scrubbed).

**Adding a results folder to the repo:** `git add results/<machine-id>/<date> && git commit -m "Add results for <describe machine>" && git push`.

## Comparing two machines

```bash
./compare.sh results/<machine-a>[/<date>] results/<machine-b>[/<date>]
```

prints, per engine / mode / variant / N: in-page fps on A and B, the B/A ratio, host frames/s and peak RSS. If
you pass a machine directory the newest date is used. A software run vs a GPU run is a different regime — the table
says which mode each side is.

Regenerate the committed report from raw JSON (never edited by hand; the analysis text lives in `REPORT-notes.md`):

```bash
python3 harness/report.py results/<machine-id>/<date> --image-prefix results/<machine-id>/<date>/ --notes REPORT-notes.md > REPORT.md
```

## Pinned dependencies

`versions.lock` lists every downloaded archive with its exact version, URL and SHA-256; `setup.sh` refuses to unpack on a
mismatch. CEF `158.0.7+g8900448+chromium-158.0.8127.108` (linux64 minimal, Spotify CDN), Servo `v0.8.0`, Electron
`45.6.2`, PySide6 / Shiboken6 / Addons / WebEngine wheels, PixiJS `7.4.3` (vendored into `page/vendor/`, licence included).
`locks/servo-gst.explicit.txt` pins (URL + md5, as emitted by micromamba) the conda-forge GStreamer libraries that the
Servo binary links against — they are needed because there is no root to install system GStreamer; on a normal
Linux desktop they are normally already installed.

## Layout

```
run.sh  setup.sh  build-cef-host.sh  compare.sh  versions.lock  locks/
page/                  bench.html bench.js probe.html bunny.png vendor/pixi.min.js
harness/bench.py       orchestrator (one engine, one mode)   harness/collector.py   result collector + static server
harness/sampler.py     1 Hz process-tree RSS/PSS/CPU          harness/report.py      tables from JSON
harness/cef/ qt/ electron/    the three hosts                 harness/manifests/     shippable-runtime file lists
results/<machine>/<date>/     committed raw results, screenshots, generated report
```

## Limits and honest deviations

- **First run = software rendering only, 2 cores, Linux only.** No GPU number exists in this repo until someone runs `--mode gpu`.
- **CEF host is C++, not `cef-rs`.** The brief preferred `cef-rs`; it was not attempted (time box) — a plain C++ host against the
  same CEF build was used. Rust-binding overhead is not part of these numbers.
- **Qt needs `--disable-gpu-compositing` in software mode** (recorded as a flag in its result file): with GPU compositing,
  Qt WebEngine under the `offscreen` platform crashed (SIGTRAP) in this environment, and `grab()` returns no web pixels.
  Qt also picks llvmpipe (Mesa GL) instead of SwiftShader. Hence the extra `swcomp` (software compositing) and `llvmpipe` (`--use-angle=gl`, the rasterizer Qt and Servo used) passes for CEF and Electron: without them the engines are not compared on the same rasterizer.
- **Host frames/s are not the same thing across engines** (CEF: real paint callbacks; Qt: grab count on a timer; Servo/WPE/Electron: none).
- **WPE WebKit** hides its GPU/renderer strings (`Apple GPU`, spoofed), so which rasterizer ran is inferred (no GPU here, so Mesa software). The stable bundle URL in `versions.lock` is retired by Igalia after a while: bump the pin if `./setup.sh wpe` 404s. The bundle ships its own libc/Mesa/ICU (`sys/`, 641 MB); the size column counts the whole bundle.
- **Servo 0.8.0 has WebGL2 off by default** (the default run uses WebGL1; incomplete upstream, servo/servo#41394). The `webgl2` pass re-runs it with `--pref=dom_webgl2_enabled=true`:
  `./run.sh --engine servo --extra-flags "--pref=dom_webgl2_enabled=true" --tag webgl2` (for Servo, `--extra-flags` are servoshell arguments, for the others Chromium switches).
- Size on disk comes from manifests; a staged "run from only these files" check was done for CEF only (it passed).
- `--mode gpu` is implemented but **untested** (no GPU on the first machine).
- No Steam, no overlay, no Steamworks, no real Construct export, no Windows/macOS runs.
- The machine used for the first run was shared with other workloads; the report lists background CPU per engine.

## License

MIT (see `LICENSE`). Vendored PixiJS keeps its own MIT licence (`page/vendor/PIXI-LICENSE`).
