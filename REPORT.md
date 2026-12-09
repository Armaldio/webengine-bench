# Off-screen web engines benchmark — SOFTWARE rendering

**Mode: software** · **machine id: `88d7c35ccb2e`** · date (UTC): 2026-12-08

Machine: AMD EPYC 9354P 32-Core Processor · 2 cores · 7931 MB RAM · GPU: none · Arch Linux kernel 7.3.4-arch1-1 · rendering: **software (SwiftShader/llvmpipe, no GPU)**

> ⚠ **Everything below was rendered in software (SwiftShader / llvmpipe), with no GPU.** Absolute fps are CPU-bound numbers for a 2-core machine and say nothing about GPU performance; compare engines with each other, not with GPU figures.

Config: viewport 800x600, BunnyMark seed 1, 3 s warm-up + 10 s measured, 3 runs per cell (fresh process each), **median** of runs. Engines ran one at a time.

## Summary (WebGL variant)

| engine | version | WebGL2 | size on disk | fps @1000 | fps @5000 | fps @10000 | fps @20000 | host frames/s @1000 / @10000 | peak RSS @10000 (MB) | start → first frame (s) |
|---|---|---|---|---|---|---|---|---|---|---|
| CEF (OSR, C++ host) | 158.0.7+g8900448+chromium-158.0.8127.108 | yes | 516 MB | 5.5 | 1.0 | 0.5 | 0.3 | 3.0 / 0.6 | 1128 | 0.55 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 158.0.7+g8900448+chromium-158.0.8127.108 | yes | 516 MB | 54.1 | 14.1 | 7.1 | 3.6 | 54.1 / 7.2 | 1012 | 0.43 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 158.0.7+g8900448+chromium-158.0.8127.108 | yes | 516 MB | 8.9 | 1.8 | 0.8 | 0.5 | 9.0 / 0.9 | 959 | 0.39 |
| Servo (servoshell, headless) | Servo 0.8.0 (servoshell 0.8.0-4e136d8ef) | off by default (WebGL1 only) | 132 MB (+15 MB GStreamer) | 33.8 | 12.1 | 6.2 | 3.4 | – (no host callback) | 329 | 0.31 (page rAF) |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | Servo 0.8.0 (servoshell 0.8.0-4e136d8ef) | yes, behind an experimental pref | 132 MB (+15 MB GStreamer) | 34.0 | 12.5 | 7.2 | 3.6 | – (no host callback) | 331 | 0.31 (page rAF) |
| Qt WebEngine (PySide6, offscreen) | PySide6 6.12.1 / Qt 6.12.1 | yes | 306 MB | 35.2 | 13.1 | 6.6 | 3.5 | 62.5 / 62.5 | 562 | 0.53 |
| Chromium baseline (Electron, Xvfb window) | Electron 45.6.2 | yes | 261 MB | 9.0 | 1.7 | 1.0 | 0.5 | – (no host callback) | 661 | 0.57 (page rAF) |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | Electron 45.6.2 | yes | 261 MB | 54.4 | 13.4 | 7.0 | 3.6 | – (no host callback) | 695 | 0.46 (page rAF) |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | Electron 45.6.2 | yes | 261 MB | 9.2 | 1.8 | 1.0 | 0.5 | – (no host callback) | 643 | 0.44 (page rAF) |
| WPE WebKit (MiniBrowser, headless) | WPE WebKit 2.54.4 (MiniBrowser bundle, stable) | yes | 787 MB | 42.8 | 11.4 | 5.8 | 2.9 | – (no host callback) | 554 | 0.77 (page rAF) |

fps = in-page `requestAnimationFrame` mean over the measured window. Host frames/s = frames the host process received (CEF `OnPaint`; Qt = successful `QWidget.grab()` calls on a 16 ms timer, so capped near 62/s; Servo and the Electron baseline expose no per-frame host callback). Peak RSS = sum of VmRSS over the whole process tree (shared pages are counted once per process; PSS is in the detail tables). "Size on disk" = minimal shippable runtime from `harness/manifests/*.txt` (debug symbols stripped, en-US locale only); not validated by a staged run unless the notes say so.

## Evidence (host-side pixels)

| engine | WebGL2 probe: RENDERER (unmasked) | VERSION | user agent | host-side screenshots (probe / N=1000 / N=10000) |
|---|---|---|---|---|
| CEF (OSR, C++ host) | ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36` | ok (2759 colours) / ok (1179 colours) / ok (912 colours) |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | ANGLE (Mesa, llvmpipe (LLVM 23.1.4 256 bits), OpenGL 4.6) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36` | ok (2748 colours) / ok (1890 colours) / ok (1542 colours) |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36` | ok (2754 colours) / ok (1148 colours) / ok (954 colours) |
| Servo (servoshell, headless) | llvmpipe (LLVM 23.1.4, 256 bits) | WebGL 1.0 | `Mozilla/5.0 (X11; Linux x86_64; rv:153.0) Servo/0.8.0 Firefox/153.0` | ok (2711 colours) / ok (1998 colours) / ok (1381 colours) |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | llvmpipe (LLVM 23.1.4, 256 bits) | WebGL 2.0 | `Mozilla/5.0 (X11; Linux x86_64; rv:153.0) Servo/0.8.0 Firefox/153.0` | ok (2707 colours) / ok (1987 colours) / ok (1378 colours) |
| Qt WebEngine (PySide6, offscreen) | ANGLE (Mesa, llvmpipe (LLVM 23.1.4 256 bits), OpenGL 4.6) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) QtWebEngine/6.140.0 Chrome/140.0.0.0 Sa` | ok (2769 colours) / ok (1968 colours) / ok (1528 colours) |
| Chromium baseline (Electron, Xvfb window) | ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.129 Electron/45.6.2 S` | ok (2760 colours) / ok (1004 colours) / ok (1024 colours) |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | ANGLE (Mesa, llvmpipe (LLVM 23.1.4 256 bits), OpenGL 4.6) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.129 Electron/45.6.2 S` | ok (2754 colours) / ok (1768 colours) / ok (1538 colours) |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver) | WebGL 2.0 (OpenGL ES 3.0 Chromium) | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/156.0.8078.129 Electron/45.6.2 S` | ok (2755 colours) / ok (1064 colours) / ok (982 colours) |
| WPE WebKit (MiniBrowser, headless) | Apple GPU | WebGL 2.0 | `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15` | ok (2754 colours) / ok (1729 colours) / ok (1576 colours) |

**CEF (OSR, C++ host)**

<img width="260" alt="cef probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-n10000.png">

**CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing`**

<img width="260" alt="cef probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-llvmpipe-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-llvmpipe-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-llvmpipe-n10000.png">

**CEF (OSR, C++ host) + `--disable-gpu-compositing`**

<img width="260" alt="cef probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-swcomp-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-swcomp-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/cef-swcomp-n10000.png">

**Servo (servoshell, headless)**

<img width="260" alt="servo probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-probe.png"> <img width="260" alt="servo bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-n1000.png"> <img width="260" alt="servo bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-n10000.png">

**Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true`**

<img width="260" alt="servo probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-webgl2-probe.png"> <img width="260" alt="servo bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-webgl2-n1000.png"> <img width="260" alt="servo bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/servo-webgl2-n10000.png">

**Qt WebEngine (PySide6, offscreen)**

<img width="260" alt="qt probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/qt-probe.png"> <img width="260" alt="qt bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/qt-n1000.png"> <img width="260" alt="qt bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/qt-n10000.png">

**Chromium baseline (Electron, Xvfb window)**

<img width="260" alt="chromium probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-n10000.png">

**Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing`**

<img width="260" alt="chromium probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-llvmpipe-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-llvmpipe-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-llvmpipe-n10000.png">

**Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing`**

<img width="260" alt="chromium probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-swcomp-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-swcomp-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/chromium-swcomp-n10000.png">

**WPE WebKit (MiniBrowser, headless)**

<img width="260" alt="wpe probe" src="results/88d7c35ccb2e/2026-12-08/screenshots/wpe-probe.png"> <img width="260" alt="wpe bunnymark-n1000" src="results/88d7c35ccb2e/2026-12-08/screenshots/wpe-n1000.png"> <img width="260" alt="wpe bunnymark-n10000" src="results/88d7c35ccb2e/2026-12-08/screenshots/wpe-n10000.png">

## Detail — webgl variant (median of runs)

| engine | N | in-page fps mean | fps p5 (low) | frame-time p95 (ms) | host frames/s | peak RSS (MB) | peak PSS (MB) | mean CPU % (of 1 core) | procs | ok runs |
|---|---|---|---|---|---|---|---|---|---|---|
| CEF (OSR, C++ host) | 1000 | 5.5 | 2.2 | 450 | 3.0 | 1077 | 469 | 118 | 11 | 3/3 |
| CEF (OSR, C++ host) | 5000 | 1.0 | 0.5 | 1867 | 0.7 | 1107 | 498 | 127 | 11 | 3/3 |
| CEF (OSR, C++ host) | 10000 | 0.5 | 0.4 | 2833 | 0.6 | 1128 | 532 | 143 | 11 | 3/3 |
| CEF (OSR, C++ host) | 20000 | 0.3 | 0.2 | 5466 | 0.3 | 1177 | 574 | 136 | 11 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 1000 | 54.1 | 30.0 | 33 | 54.1 | 987 | 443 | 179 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 5000 | 14.1 | 12.0 | 83 | 14.1 | 1001 | 458 | 186 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 10000 | 7.1 | 6.0 | 167 | 7.2 | 1012 | 473 | 186 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 20000 | 3.6 | 3.2 | 317 | 3.7 | 1057 | 514 | 187 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 1000 | 8.9 | 7.5 | 133 | 9.0 | 940 | 405 | 188 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 5000 | 1.8 | 1.5 | 667 | 1.8 | 943 | 414 | 190 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 10000 | 0.8 | 0.7 | 1433 | 0.9 | 959 | 429 | 182 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 20000 | 0.5 | 0.5 | 2183 | 0.6 | 987 | 456 | 190 | 9 | 3/3 |
| Servo (servoshell, headless) | 1000 | 33.8 | 28.0 | 36 | – | 281 | 271 | 155 | 1 | 3/3 |
| Servo (servoshell, headless) | 5000 | 12.1 | 9.6 | 104 | – | 303 | 293 | 179 | 1 | 3/3 |
| Servo (servoshell, headless) | 10000 | 6.2 | 3.5 | 288 | – | 329 | 318 | 172 | 1 | 3/3 |
| Servo (servoshell, headless) | 20000 | 3.4 | 1.8 | 564 | – | 374 | 364 | 188 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 1000 | 34.0 | 26.6 | 38 | – | 289 | 279 | 154 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 5000 | 12.5 | 10.7 | 93 | – | 308 | 298 | 179 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 10000 | 7.2 | 3.8 | 263 | – | 331 | 321 | 187 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 20000 | 3.6 | 1.7 | 595 | – | 377 | 367 | 189 | 1 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 1000 | 35.2 | 20.0 | 50 | 62.5 | 538 | 369 | 168 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 5000 | 13.1 | 10.0 | 100 | 62.5 | 553 | 384 | 189 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 10000 | 6.6 | 6.0 | 167 | 62.5 | 562 | 397 | 190 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 20000 | 3.5 | 3.3 | 300 | 62.5 | 605 | 440 | 190 | 4 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 1000 | 9.0 | 4.6 | 217 | – | 620 | 315 | 188 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 5000 | 1.7 | 0.9 | 1083 | – | 641 | 331 | 189 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 10000 | 1.0 | 0.8 | 1183 | – | 661 | 347 | 191 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 20000 | 0.5 | 0.4 | 2250 | – | 708 | 387 | 190 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 1000 | 54.4 | 30.0 | 33 | – | 668 | 342 | 177 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 5000 | 13.4 | 12.0 | 83 | – | 683 | 359 | 184 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 10000 | 7.0 | 6.0 | 167 | – | 695 | 373 | 186 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 20000 | 3.6 | 3.3 | 300 | – | 745 | 420 | 187 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 1000 | 9.2 | 7.5 | 133 | – | 621 | 303 | 190 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 5000 | 1.8 | 1.5 | 650 | – | 624 | 313 | 190 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 10000 | 1.0 | 0.9 | 1100 | – | 643 | 330 | 191 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 20000 | 0.5 | 0.5 | 2217 | – | 670 | 355 | 191 | 6 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 1000 | 42.8 | 34.5 | 29 | – | 528 | 362 | 173 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 5000 | 11.4 | 9.3 | 107 | – | 540 | 373 | 182 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 10000 | 5.8 | 5.0 | 202 | – | 554 | 388 | 181 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 20000 | 2.9 | 2.5 | 395 | – | 584 | 418 | 183 | 4 | 3/3 |

## Detail — canvas2d variant (median of runs)

| engine | N | in-page fps mean | fps p5 (low) | frame-time p95 (ms) | host frames/s | peak RSS (MB) | peak PSS (MB) | mean CPU % (of 1 core) | procs | ok runs |
|---|---|---|---|---|---|---|---|---|---|---|
| CEF (OSR, C++ host) | 1000 | 30.1 | 59.5 | 17 | 0.9 | 1143 | 535 | 131 | 11 | 3/3 |
| CEF (OSR, C++ host) | 5000 | 5.6 | 15.0 | 50 | 0.4 | 1180 | 578 | 124 | 11 | 3/3 |
| CEF (OSR, C++ host) | 10000 | 1.5 | 0.1 | 8916 | 0.7 | 1153 | 551 | 124 | 11 | 3/3 |
| CEF (OSR, C++ host) | 20000 | 1.0 | 0.1 | 12749 | 0.6 | 1178 | 571 | 138 | 11 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 1000 | 60.0 | 59.9 | 17 | 60.0 | 959 | 428 | 42 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 5000 | 56.3 | 30.0 | 33 | 56.5 | 1019 | 487 | 110 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 10000 | 27.1 | 20.0 | 50 | 27.2 | 1019 | 487 | 106 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 20000 | 14.8 | 12.0 | 83 | 14.8 | 1021 | 488 | 105 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 1000 | 60.0 | 59.5 | 17 | 60.0 | 915 | 392 | 43 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 5000 | 56.6 | 30.0 | 33 | 56.6 | 971 | 448 | 110 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 10000 | 26.5 | 20.0 | 50 | 26.6 | 972 | 449 | 105 | 9 | 3/3 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 20000 | 14.4 | 12.0 | 83 | 14.4 | 973 | 450 | 105 | 9 | 3/3 |
| Servo (servoshell, headless) | 1000 | 57.9 | 42.3 | 24 | – | 245 | 234 | 145 | 1 | 3/3 |
| Servo (servoshell, headless) | 5000 | 24.8 | 20.1 | 50 | – | 287 | 277 | 173 | 1 | 3/3 |
| Servo (servoshell, headless) | 10000 | 14.2 | 12.0 | 83 | – | 324 | 314 | 175 | 1 | 3/3 |
| Servo (servoshell, headless) | 20000 | 6.9 | 5.8 | 173 | – | 407 | 397 | 178 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 1000 | 60.1 | 44.3 | 23 | – | 251 | 241 | 143 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 5000 | 29.0 | 24.0 | 42 | – | 292 | 282 | 180 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 10000 | 15.4 | 12.8 | 78 | – | 327 | 316 | 176 | 1 | 3/3 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 20000 | 7.5 | 6.4 | 155 | – | 415 | 404 | 178 | 1 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 1000 | 60.0 | 59.9 | 17 | 62.5 | 513 | 355 | 50 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 5000 | 52.8 | 30.0 | 33 | 62.5 | 564 | 408 | 115 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 10000 | 26.0 | 20.0 | 50 | 62.5 | 538 | 377 | 110 | 4 | 3/3 |
| Qt WebEngine (PySide6, offscreen) | 20000 | 13.1 | 10.0 | 100 | 62.5 | 525 | 365 | 108 | 4 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 1000 | 19.8 | 15.0 | 67 | – | 600 | 293 | 179 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 5000 | 4.5 | 3.2 | 317 | – | 611 | 302 | 176 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 10000 | 2.9 | 2.2 | 450 | – | 615 | 308 | 187 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) | 20000 | 1.5 | 1.1 | 900 | – | 638 | 322 | 186 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 1000 | 60.0 | 59.9 | 17 | – | 637 | 325 | 30 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 5000 | 59.4 | 59.5 | 17 | – | 700 | 386 | 98 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 10000 | 32.3 | 20.0 | 50 | – | 699 | 385 | 104 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 20000 | 16.8 | 12.0 | 83 | – | 699 | 387 | 103 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 1000 | 60.0 | 59.5 | 17 | – | 595 | 291 | 32 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 5000 | 57.0 | 30.1 | 33 | – | 656 | 351 | 100 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 10000 | 34.9 | 29.9 | 33 | – | 655 | 350 | 105 | 6 | 3/3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 20000 | 17.6 | 15.0 | 67 | – | 658 | 353 | 103 | 6 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 1000 | 33.2 | 27.0 | 37 | – | 519 | 354 | 174 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 5000 | 9.7 | 7.8 | 128 | – | 522 | 357 | 169 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 10000 | 5.5 | 4.6 | 218 | – | 527 | 361 | 171 | 4 | 3/3 |
| WPE WebKit (MiniBrowser, headless) | 20000 | 2.8 | 2.3 | 426 | – | 533 | 368 | 172 | 4 | 3/3 |

## Run noise (this machine is shared)

`background CPU` = machine-wide busy CPU during the run minus the engine process tree (everything else, including Xvfb and the harness; 100 = one core). High values mean other work competed for the 2 cores.

| engine | median background CPU % | max background CPU % | max load avg at start |
|---|---|---|---|
| CEF (OSR, C++ host) | 44 | 90 | 4.1 |
| CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing` | 10 | 44 | 2.8 |
| CEF (OSR, C++ host) + `--disable-gpu-compositing` | 10 | 23 | 2.6 |
| Servo (servoshell, headless) | 6 | 98 | 4.4 |
| Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true` | 5 | 36 | 2.9 |
| Qt WebEngine (PySide6, offscreen) | 7 | 18 | 2.7 |
| Chromium baseline (Electron, Xvfb window) | 9 | 38 | 2.9 |
| Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing` | 8 | 20 | 2.3 |
| Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing` | 8 | 28 | 2.5 |
| WPE WebKit (MiniBrowser, headless) | 13 | 30 | 2.7 |

## Failed runs

none

## Exact commands

- **CEF (OSR, C++ host)**: `./build/cef/cefhost/cefhost --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist` (page URL appended by the harness; `cef.software.json`)
- **CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing`**: `./build/cef/cefhost/cefhost --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist --use-gl=angle --use-angle=gl --disable-gpu-compositing` (page URL appended by the harness; `cef.software-llvmpipe.json`)
- **CEF (OSR, C++ host) + `--disable-gpu-compositing`**: `./build/cef/cefhost/cefhost --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist --disable-gpu-compositing` (page URL appended by the harness; `cef.software-swcomp.json`)
- **Servo (servoshell, headless)**: `./engines/servo/servoshell --headless --window-size=800x600 --temporary-storage --config-dir=/tmp/… --webdriver=41931 http://127.0.0.1:42247/probe.html?engine=servo` (page URL appended by the harness; `servo.software.json`)
- **Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true`**: `./engines/servo/servoshell --headless --window-size=800x600 --temporary-storage --config-dir=/tmp/… --webdriver=54897 --pref=dom_webgl2_enabled=true http://127.0.0.1:38837/probe.html?engine=servo` (page URL appended by the harness; `servo.software-webgl2.json`)
- **Qt WebEngine (PySide6, offscreen)**: `./engines/qt-venv/bin/python ./harness/qt/qthost.py` (page URL appended by the harness; `qt.software.json`)
- **Chromium baseline (Electron, Xvfb window)**: `./engines/electron/electron --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist ./harness/electron/main.js` (page URL appended by the harness; `chromium.software.json`)
- **Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing`**: `./engines/electron/electron --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist --use-gl=angle --use-angle=gl --disable-gpu-compositing ./harness/electron/main.js` (page URL appended by the harness; `chromium.software-llvmpipe.json`)
- **Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing`**: `./engines/electron/electron --no-sandbox --use-gl=angle --use-angle=swiftshader --enable-unsafe-swiftshader --ignore-gpu-blocklist --disable-gpu-compositing ./harness/electron/main.js` (page URL appended by the harness; `chromium.software-swcomp.json`)
- **WPE WebKit (MiniBrowser, headless)**: `./engines/wpe/WPEWebDriver --port=56627` (page URL appended by the harness; `wpe.software.json`)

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

