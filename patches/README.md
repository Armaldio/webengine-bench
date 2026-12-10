# patches

`servo-script/` is servo-script 0.8.0 (from crates.io) with one change in `dom/canvas/2d/canvas_state.rs`
(`draw_html_canvas_element`): `drawImage(<canvas that has a WebGL/WebGL2 context>)` was not handled on a normal
`HTMLCanvasElement` and threw `InvalidStateError` (the OffscreenCanvas branch handled it). Construct 3 blits its WebGL
canvas to "HTML layer" 2D canvases that way every frame, so a game with an HTML layer (MinicraftJS) never finished loading.
To drop the patch: delete this directory and the `[patch.crates-io]` section of `../Cargo.toml` (once upstream has the fix).

`servo-paint-api/` is servo-paint-api 0.8.0 with `SoftwareRenderingContext::new_offscreen(size, hardware, refresh_driver)`
added (`new` keeps its behaviour): an offscreen surfman context that can use the GPU adapter and a custom refresh driver.
servohost's `--present gl` mode uses it: Servo renders offscreen, the host reads the frame back and draws it into its own
GLX / WGL / CGL window, then calls the platform swap itself, which is the call the Steam overlay hooks.
