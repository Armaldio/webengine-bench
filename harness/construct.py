#!/usr/bin/env python3
"""Load real, public Construct 3 exports in each engine, take host-side screenshots over time, record page state + engine log errors.
It answers one question: does the engine run an existing Construct game page? (It does NOT send input or measure fps; see README.)
usage: construct.py --out DIR [--engine servo|chromium|wpe|all] [--games FILE] [--shots 10,25,45] [--headed]"""
import argparse, base64, hashlib, importlib.util, json, os, re, shutil, signal, socket, subprocess, sys, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(HERE)
_sp = importlib.util.spec_from_file_location('bench', os.path.join(HERE, 'bench.py')); B = importlib.util.module_from_spec(_sp); _sp.loader.exec_module(B)

# Servo variants. Experimental prefs are NOT on by default; 'webgl2' is the one that matters for Construct (see README/REPORT).
SERVO_OTHER_PREFS = ['dom_offscreen_canvas_enabled', 'dom_indexeddb_enabled', 'dom_serviceworker_enabled', 'dom_fontface_enabled', 'dom_gamepad_enabled']
SERVO_VARIANTS = {'default': [], 'webgl2': ['--pref=dom_webgl2_enabled=true'], 'other-prefs': [f'--pref={p}=true' for p in SERVO_OTHER_PREFS]}

INFO_JS = """return JSON.stringify((()=>{const o={title:document.title,ready:document.readyState,
 canvases:[...document.querySelectorAll('canvas')].map(c=>[c.width,c.height]),text:(document.body&&document.body.innerText||'').slice(0,120)};
 try{const a=new (window.AudioContext||window.webkitAudioContext)();o.audio=a.state}catch(e){o.audio='ERR '+e.message}
 try{o.webgl2=!!document.createElement('canvas').getContext('webgl2')}catch(e){o.webgl2='ERR'}
 return o})())"""

def free_port():
    s = socket.socket(); s.bind(('127.0.0.1', 0)); p = s.getsockname()[1]; s.close(); return p

def get(url, timeout=30):
    return urllib.request.urlopen(urllib.request.Request(url, headers={'user-agent': 'webengine-bench/construct-check'}), timeout=timeout).read()

def verify(url):
    """Is the URL still a Construct 3 export? Record content hashes so a later run can tell if the game changed."""
    base = url.rstrip('/') + '/'; v = {'url': url}
    try:
        idx = get(base + 'index.html'); v['index_sha256'] = hashlib.sha256(idx).hexdigest()
        v['generator_scirra_construct'] = b'Scirra Construct' in idx
        rt = get(base + 'scripts/c3runtime.js'); v['c3runtime_sha256'] = hashlib.sha256(rt).hexdigest(); v['c3runtime_bytes'] = len(rt)
        v['ok'] = v['generator_scirra_construct']
    except Exception as e: v['ok'] = False; v['error'] = repr(e)[:150]
    return v

def stats(png):
    st = B.png_stats(png); return {k: st.get(k) for k in ('width', 'height', 'distinct_colours', 'non_dominant_fraction', 'blank')}

def log_errors(path):
    errs = []
    try:
        for l in open(path, errors='replace'):
            if re.search(r'ERROR|panic|Unhandled|NotSupported', l) and 'ontconfig' not in l:
                l = B.scrub(re.sub(r'^\[[^\]]*\] ', '', l.strip()))[:200]
                if l not in errs: errs.append(l)
    except OSError: pass
    return errs[:6]

def wd_json(port, method, path, body=None, timeout=60):
    return B.http_json(method, f'http://127.0.0.1:{port}{path}', body, timeout)

def run_webdriver(proc, port, sid, png_base, shots):
    res = {}; t0 = time.time()
    for at in shots:
        time.sleep(max(0, at - (time.time() - t0)))
        png = f'{png_base}.{at}s.png'
        try:
            open(png, 'wb').write(base64.b64decode(wd_json(port, 'GET', f'/session/{sid}/screenshot')['value']))
            res[str(at)] = stats(png)
            res['page_%d' % at] = json.loads(wd_json(port, 'POST', f'/session/{sid}/execute/sync', {'script': INFO_JS, 'args': []})['value'])
        except Exception as e: res[str(at)] = 'ERR ' + repr(e)[:120]
    return res

def servo_run(name, url, variant, shots, out, headed):
    port = free_port(); env = dict(os.environ, LD_LIBRARY_PATH=os.path.join(ROOT, 'engines/servo-gst/lib') + ':' + os.environ.get('LD_LIBRARY_PATH', ''))
    logp = f'{out}/logs/{name}.servo-{variant}.log'; png_base = f'{out}/screenshots/{name}.servo-{variant}'
    argv = [os.path.join(ROOT, 'engines/servo/servoshell'), *([] if headed else ['--headless']), '--window-size=800x600', '--temporary-storage',
            f'--config-dir={out}/servo-config', f'--webdriver={port}', *SERVO_VARIANTS[variant], url]
    p = subprocess.Popen(argv, env=env, stdout=open(logp, 'wb'), stderr=subprocess.STDOUT, start_new_session=True)
    try:
        sid = None
        for _ in range(80):
            try: sid = wd_json(port, 'POST', '/session', {'capabilities': {}})['value']['sessionId']; break
            except Exception: time.sleep(0.5)
        r = run_webdriver(p, port, sid, png_base, shots) if sid else {'error': 'no webdriver session'}
        r['alive_at_end'] = p.poll() is None
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except Exception: pass
    r['log_errors'] = log_errors(logp); return r

def wpe_run(name, url, shots, out):
    port = free_port(); logp = f'{out}/logs/{name}.wpe.log'; png_base = f'{out}/screenshots/{name}.wpe'
    p = subprocess.Popen([os.path.join(ROOT, 'engines/wpe/WPEWebDriver'), f'--port={port}'], stdout=open(logp, 'wb'), stderr=subprocess.STDOUT, start_new_session=True)
    try:
        sid = B.wpe_open(port, url, out); r = run_webdriver(p, port, sid, png_base, shots)
    except Exception as e: r = {'error': repr(e)[:150]}
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except Exception: pass
        subprocess.run(['pkill', '-f', os.path.join(ROOT, 'engines/wpe/MiniBrowser')], check=False)
    r['log_errors'] = log_errors(logp); return r

def electron_run(name, url, shot_at, out, env_display):
    tmp = os.path.abspath(f'{out}/el-{name}'); os.makedirs(tmp, exist_ok=True)
    env = dict(os.environ, **env_display, BENCH_URL=url, BENCH_OUT=tmp, BENCH_SHOT_AFTER_MS=str(shot_at * 1000))
    logp = f'{out}/logs/{name}.chromium.log'
    p = subprocess.Popen([os.path.join(ROOT, 'engines/electron/electron'), '--no-sandbox', *B.flags_for('software'), os.path.join(HERE, 'electron/main.js')],
                         env=env, stdout=open(logp, 'wb'), stderr=subprocess.STDOUT, start_new_session=True)
    r = {}
    try:
        end = time.time() + shot_at + 25
        while time.time() < end and not os.path.exists(f'{tmp}/shot.png'): time.sleep(0.5)
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except Exception: pass
    png = f'{tmp}/shot.png'
    if os.path.exists(png):
        dst = f'{out}/screenshots/{name}.chromium.{shot_at}s.png'; shutil.move(png, dst); r[str(shot_at)] = stats(dst)
    else: r['error'] = 'no screenshot'
    shutil.rmtree(tmp, ignore_errors=True); r['log_errors'] = log_errors(logp); return r

def report(res, shots):
    L = ['# Construct game check', '', 'Loads real, public Construct 3 exports and screenshots them host-side. **A non-blank screenshot is not proof the game is playable** (no input is sent, no fps measured); '
         'compare the screenshots with the Chromium control by eye. Screenshots stay in `screenshots/` (git-ignored: the games are other people\'s work).', '',
         f"Machine `{res['machine_id']}` · mode `{res['mode']}` · {res['date_utc']}", '', '## Games checked', '', '| game | still a Construct export | c3runtime.js |', '|---|---|---|']
    for g in res['games']:
        v = g['verify']; L.append(f"| {g['name']} (`{g['url']}`) | {'yes' if v.get('ok') else 'NO ' + v.get('error', '')} | {v.get('c3runtime_bytes', '–')} B, sha256 `{(v.get('c3runtime_sha256') or '–')[:12]}` |")
    last = str(shots[-1])
    L += ['', '## Results', '', f'Columns: non-blank at each screenshot time ({", ".join(str(s) + " s" for s in shots)}), distinct colours at {last} s, page state at {last} s.', '',
          '| game | engine | ' + ' | '.join(f'{s} s' for s in shots) + ' | colours | page state | engine log errors |', '|---|---|' + '---|' * len(shots) + '---|---|---|']
    for r in res['runs']:
        cells = []
        for s in shots:
            x = r['result'].get(str(s)); cells.append('–' if x is None else ('error' if isinstance(x, str) else ('**blank**' if x.get('blank') else 'renders')))
        x = r['result'].get(last); col = x.get('distinct_colours') if isinstance(x, dict) else '–'
        pg = r['result'].get(f'page_{last}') or {}; st = (f"canvas {pg.get('canvases')}, audio {pg.get('audio')}, webgl2 {pg.get('webgl2')}" if pg else '–')
        errs = '; '.join(r['result'].get('log_errors') or []) or '–'
        L.append(f"| {r['game']} | {r['engine']} | " + ' | '.join(cells) + f' | {col} | {st} | {errs[:160]} |')
    L += ['', '## How to read this', '', '- `blank` = one flat colour or nearly (under ~1 % of pixels differ from the dominant colour). This also flags a game that is only showing a small loading bar on a black screen, and `renders` can still be a loading screen: **look at the screenshots** (a game stuck on its loading screen is not running).',
          '- Servo variants: `default` = out-of-the-box prefs; `webgl2` = `dom_webgl2_enabled=true` only; `other-prefs` = OffscreenCanvas, IndexedDB, ServiceWorker, FontFace, gamepad (all experimental). Compare the variants per game: a pref can fix one game and break another.',
          '- Audio: `audio ERR …` means the engine could not create an `AudioContext` (e.g. no sound device/server). Construct waits on audio during loading, so this can stall a game.',
          '- Not covered: keyboard/mouse/gamepad input, gameplay, frame rate, `<video>`/codec-heavy games, long sessions.', '']
    return '\n'.join(L)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument('--out', required=True); ap.add_argument('--engine', default='all', choices=['servo', 'chromium', 'wpe', 'all'])
    ap.add_argument('--games', default=os.path.join(HERE, 'construct-games.txt')); ap.add_argument('--shots', default='10,25,45'); ap.add_argument('--headed', action='store_true')
    ap.add_argument('--servo-variants', default='default,webgl2,other-prefs')
    a = ap.parse_args(); out = os.path.abspath(a.out); shots = [int(x) for x in a.shots.split(',')]
    for d in ('logs', 'screenshots'): os.makedirs(f'{out}/{d}', exist_ok=True)
    games = [l.strip().split('|', 1) for l in open(a.games) if l.strip() and not l.startswith('#')]
    engines = ['servo', 'chromium', 'wpe'] if a.engine == 'all' else [a.engine]
    for e in engines:
        need = {'servo': 'engines/servo/servoshell', 'chromium': 'engines/electron/electron', 'wpe': 'engines/wpe/WPEWebDriver'}[e]
        if not os.path.exists(os.path.join(ROOT, need)): sys.exit(f"construct: '{e}' not set up ({need}). Run ./setup.sh {e}")
    xvfb = None; disp = {}
    if 'chromium' in engines:
        if os.environ.get('DISPLAY') or os.environ.get('WAYLAND_DISPLAY'): disp = {}
        elif shutil.which('Xvfb'):
            n = 90 + os.getpid() % 9; xvfb = subprocess.Popen(['Xvfb', f':{n}', '-screen', '0', '1280x800x24'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); disp = {'DISPLAY': f':{n}'}; time.sleep(2)
        else: sys.exit('construct: the chromium control needs a display (set DISPLAY) or Xvfb')
    mid = subprocess.run([sys.executable, os.path.join(HERE, 'bench.py'), '--print-machine-id'], capture_output=True, text=True).stdout.strip()
    res = {'machine_id': mid, 'mode': 'headed' if a.headed else 'headless', 'date_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), 'shots_s': shots, 'games': [], 'runs': []}
    try:
        for name, url in games:
            v = verify(url); res['games'].append({'name': name, 'url': url, 'verify': v})
            if not v.get('ok'): print(f'[construct] {name}: not (or no longer) a Construct export: {v.get("error", "")}', flush=True); continue
            for e in engines:
                for var in (a.servo_variants.split(',') if e == 'servo' else ['']):
                    label = e + (' ' + var if var else ''); print(f'[construct] {name} / {label}', flush=True)
                    r = servo_run(name, url, var, shots, out, a.headed) if e == 'servo' else wpe_run(name, url, shots, out) if e == 'wpe' else electron_run(name, url, shots[min(1, len(shots) - 1)], out, disp)
                    res['runs'].append({'game': name, 'engine': label + (' (control)' if e == 'chromium' else ''), 'result': r})
    finally:
        if xvfb: xvfb.kill()
    json.dump(res, open(f'{out}/construct.json', 'w'), indent=1)
    open(f'{out}/REPORT-construct.md', 'w').write(report(res, shots)); print(f'[construct] wrote {out}/construct.json and REPORT-construct.md')

if __name__ == '__main__': main()
