# Construct game check

Loads real, public Construct 3 exports and screenshots them host-side. **A non-blank screenshot is not proof the game is playable** (no input is sent, no fps measured); compare the screenshots with the Chromium control by eye. Screenshots stay in `screenshots/` (git-ignored: the games are other people's work).

Machine `88d7c35ccb2e` · mode `headless` · 2026-12-09T09:34:29Z

## Games checked

| game | still a Construct export | c3runtime.js |
|---|---|---|
| minicraftjs (`https://lordzintick.github.io/MinicraftJS/`) | yes | 1807996 B, sha256 `1b5f6a127f60` |
| helmet-piggy (`https://moordee.github.io/helmet-piggy/`) | yes | 1264413 B, sha256 `6f740a1e068c` |
| poli-survivors (`https://matheus-poli.github.io/poli-survivors/`) | yes | 1469930 B, sha256 `e9cc989c21a4` |

## Results

Columns: non-blank at each screenshot time (10 s, 25 s, 45 s), distinct colours at 45 s, page state at 45 s.

| game | engine | 10 s | 25 s | 45 s | colours | page state | engine log errors |
|---|---|---|---|---|---|---|---|
| minicraftjs | servo default | **blank** | **blank** | **blank** | 15 | canvas [[800, 600]], audio ERR Failed to create audio context, webgl2 False | Rejection from 'audio' handler 'create-audio-context': NotSupportedError: Failed to create audio context {}; Unhandled promise rejection: NotSupportedError: Fai |
| minicraftjs | servo webgl2 | **blank** | **blank** | **blank** | 15 | canvas [[800, 600]], audio ERR Failed to create audio context, webgl2 True | Rejection from 'audio' handler 'create-audio-context': NotSupportedError: Failed to create audio context {}; Unhandled promise rejection: NotSupportedError: Fai |
| minicraftjs | servo other-prefs | **blank** | **blank** | **blank** | 15 | canvas [[800, 600]], audio ERR Failed to create audio context, webgl2 False | Rejection from 'audio' handler 'create-audio-context': NotSupportedError: Failed to create audio context {}; Unhandled promise rejection: NotSupportedError: Fai |
| minicraftjs | chromium (control) | – | renders | – | – | – | – |
| minicraftjs | wpe | renders | renders | renders | 23 | canvas [[800, 600], [800, 600]], audio suspended, webgl2 True | – |
| helmet-piggy | servo default | renders | renders | renders | 357 | canvas [[800, 450]], audio ERR Failed to create audio context, webgl2 False | – |
| helmet-piggy | servo webgl2 | **blank** | **blank** | **blank** | 1 | canvas [[800, 450]], audio ERR Failed to create audio context, webgl2 True | – |
| helmet-piggy | servo other-prefs | renders | renders | renders | 359 | canvas [[800, 450]], audio ERR Failed to create audio context, webgl2 False | – |
| helmet-piggy | chromium (control) | – | renders | – | – | – | – |
| helmet-piggy | wpe | renders | renders | renders | 362 | canvas [[800, 450]], audio suspended, webgl2 True | – |
| poli-survivors | servo default | renders | renders | renders | 2870 | canvas [[640, 360]], audio ERR Failed to create audio context, webgl2 False | – |
| poli-survivors | servo webgl2 | renders | renders | renders | 56 | canvas [[640, 360]], audio ERR Failed to create audio context, webgl2 True | – |
| poli-survivors | servo other-prefs | **blank** | **blank** | **blank** | 1 | canvas [[300, 150]], audio ERR Failed to create audio context, webgl2 False | Unhandled promise rejection: InvalidStateError: The object is in an invalid state. {}; error loading script blob:// (Blocked as mixed content) |
| poli-survivors | chromium (control) | – | renders | – | – | – | – |
| poli-survivors | wpe | renders | renders | renders | 51 | canvas [[640, 360]], audio suspended, webgl2 True | – |

## How to read this

- `blank` = one flat colour or nearly (under ~1 % of pixels differ from the dominant colour). This also flags a game that is only showing a small loading bar on a black screen, and `renders` can still be a loading screen: **look at the screenshots** (a game stuck on its loading screen is not running).
- Servo variants: `default` = out-of-the-box prefs; `webgl2` = `dom_webgl2_enabled=true` only; `other-prefs` = OffscreenCanvas, IndexedDB, ServiceWorker, FontFace, gamepad (all experimental). Compare the variants per game: a pref can fix one game and break another.
- Audio: `audio ERR …` means the engine could not create an `AudioContext` (e.g. no sound device/server). Construct waits on audio during loading, so this can stall a game.
- Not covered: keyboard/mouse/gamepad input, gameplay, frame rate, `<video>`/codec-heavy games, long sessions.
