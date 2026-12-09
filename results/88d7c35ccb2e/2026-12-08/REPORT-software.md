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

<img width="260" alt="cef probe" src="screenshots/cef-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="screenshots/cef-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="screenshots/cef-n10000.png">

**CEF (OSR, C++ host) + `--use-angle=gl --disable-gpu-compositing`**

<img width="260" alt="cef probe" src="screenshots/cef-llvmpipe-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="screenshots/cef-llvmpipe-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="screenshots/cef-llvmpipe-n10000.png">

**CEF (OSR, C++ host) + `--disable-gpu-compositing`**

<img width="260" alt="cef probe" src="screenshots/cef-swcomp-probe.png"> <img width="260" alt="cef bunnymark-n1000" src="screenshots/cef-swcomp-n1000.png"> <img width="260" alt="cef bunnymark-n10000" src="screenshots/cef-swcomp-n10000.png">

**Servo (servoshell, headless)**

<img width="260" alt="servo probe" src="screenshots/servo-probe.png"> <img width="260" alt="servo bunnymark-n1000" src="screenshots/servo-n1000.png"> <img width="260" alt="servo bunnymark-n10000" src="screenshots/servo-n10000.png">

**Servo (servoshell, headless) + `--pref=dom_webgl2_enabled=true`**

<img width="260" alt="servo probe" src="screenshots/servo-webgl2-probe.png"> <img width="260" alt="servo bunnymark-n1000" src="screenshots/servo-webgl2-n1000.png"> <img width="260" alt="servo bunnymark-n10000" src="screenshots/servo-webgl2-n10000.png">

**Qt WebEngine (PySide6, offscreen)**

<img width="260" alt="qt probe" src="screenshots/qt-probe.png"> <img width="260" alt="qt bunnymark-n1000" src="screenshots/qt-n1000.png"> <img width="260" alt="qt bunnymark-n10000" src="screenshots/qt-n10000.png">

**Chromium baseline (Electron, Xvfb window)**

<img width="260" alt="chromium probe" src="screenshots/chromium-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="screenshots/chromium-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="screenshots/chromium-n10000.png">

**Chromium baseline (Electron, Xvfb window) + `--use-angle=gl --disable-gpu-compositing`**

<img width="260" alt="chromium probe" src="screenshots/chromium-llvmpipe-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="screenshots/chromium-llvmpipe-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="screenshots/chromium-llvmpipe-n10000.png">

**Chromium baseline (Electron, Xvfb window) + `--disable-gpu-compositing`**

<img width="260" alt="chromium probe" src="screenshots/chromium-swcomp-probe.png"> <img width="260" alt="chromium bunnymark-n1000" src="screenshots/chromium-swcomp-n1000.png"> <img width="260" alt="chromium bunnymark-n10000" src="screenshots/chromium-swcomp-n10000.png">

**WPE WebKit (MiniBrowser, headless)**

<img width="260" alt="wpe probe" src="screenshots/wpe-probe.png"> <img width="260" alt="wpe bunnymark-n1000" src="screenshots/wpe-n1000.png"> <img width="260" alt="wpe bunnymark-n10000" src="screenshots/wpe-n10000.png">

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

