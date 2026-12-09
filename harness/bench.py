#!/usr/bin/env python3
"""Benchmark orchestrator: one engine, one mode. Writes <out>/<engine>.<mode>.json (+ screenshots, log).
Engines run one at a time. Each (variant, N, run) is a fresh process so RSS/CPU/start-time are per-configuration."""
import argparse, base64, glob, hashlib, json, os, platform, re, shutil, signal, socket, statistics, subprocess, sys, tempfile, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from collector import State, make_server
from sampler import Sampler, summarize
from pngutil import write_png, bgra_to_rgba, blankness

SW_FLAGS = ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
GPU_FLAGS = ['--ignore-gpu-blocklist', '--enable-gpu-rasterization']

# ---------------------------------------------------------------- machine ----
def sh(cmd, timeout=20):
    try: return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout).stdout.strip()
    except Exception: return ''

def machine_info(mode):
    cpu = next((l.split(':', 1)[1].strip() for l in open('/proc/cpuinfo') if l.startswith('model name')), 'unknown')
    osr = {}
    try:
        for l in open('/etc/os-release'):
            if '=' in l: k, v = l.strip().split('=', 1); osr[k] = v.strip('"')
    except Exception: pass
    os_s = f"{osr.get('NAME', platform.system())} {osr.get('VERSION_ID', '')} kernel {platform.release()}".replace('  ', ' ')
    gpu_tools = {}
    if shutil.which('nvidia-smi'): gpu_tools['nvidia-smi'] = sh(['nvidia-smi', '--query-gpu=name,driver_version,memory.total', '--format=csv,noheader'])
    if shutil.which('glxinfo'): gpu_tools['glxinfo-B'] = sh(['glxinfo', '-B'])
    if shutil.which('vulkaninfo'): gpu_tools['vulkaninfo-summary'] = sh(['vulkaninfo', '--summary'])
    gpu = 'none'
    if gpu_tools.get('nvidia-smi'): gpu = gpu_tools['nvidia-smi'].splitlines()[0].split(',')[0].strip()
    elif os.path.isdir('/dev/dri') and os.listdir('/dev/dri'): gpu = 'dri-device-present (model unknown)'
    mid = hashlib.sha256(f'{cpu}|{gpu}|{os_s}'.encode()).hexdigest()[:12]
    mem = int(next(l.split()[1] for l in open('/proc/meminfo') if l.startswith('MemTotal'))) // 1024
    return {'machine_id': mid, 'cpu': cpu, 'cores': os.cpu_count(), 'ram_mb': mem, 'gpu': gpu, 'os': os_s,
            'dev_dri': os.path.isdir('/dev/dri'), 'gpu_tools': gpu_tools, 'rendering': 'software (SwiftShader/llvmpipe, no GPU)' if mode == 'software' else 'gpu'}

# ---------------------------------------------------------------- display ----
class Display:
    def __init__(self, mode):
        self.proc = None; self.env = dict(os.environ)
        if mode == 'gpu' and (os.environ.get('DISPLAY') or os.environ.get('WAYLAND_DISPLAY')): return
        if mode == 'software' and os.environ.get('DISPLAY') and os.environ.get('BENCH_USE_EXISTING_DISPLAY') == '1': return
        if not shutil.which('Xvfb'): sys.exit('bench: Xvfb is required (no usable display) — install xvfb or set DISPLAY')
        for n in range(90, 140):
            if not os.path.exists(f'/tmp/.X11-unix/X{n}') and not os.path.exists(f'/tmp/.X{n}-lock'): break
        self.proc = subprocess.Popen(['Xvfb', f':{n}', '-screen', '0', '1280x800x24', '-nolisten', 'tcp'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            if os.path.exists(f'/tmp/.X11-unix/X{n}'): break
            time.sleep(0.1)
        else: sys.exit('bench: Xvfb did not start')
        self.env['DISPLAY'] = f':{n}'; self.env.pop('WAYLAND_DISPLAY', None)
    def close(self):
        if self.proc: self.proc.terminate(); self.proc.wait()

# ---------------------------------------------------------------- engines ----
EXTRA = {'flags': []}   # set from --extra-flags
def flags_for(mode, engine=None):
    f = list(SW_FLAGS if mode == 'software' else GPU_FLAGS)
    # Qt WebEngine under QT_QPA_PLATFORM=offscreen crashes (SIGTRAP in the browser process) with GPU compositing even in
    # software mode; its host-side grab only returns pixels with software compositing. Qt-only deviation, see README.
    if engine == 'qt' and mode == 'software' and '--disable-gpu-compositing' not in EXTRA['flags']: f.append('--disable-gpu-compositing')
    return f + EXTRA['flags']

def launch_spec(engine, mode, env, url, out):
    fl = flags_for(mode, engine)
    env = dict(env); env.update({'BENCH_URL': url, 'BENCH_OUT': out})
    if engine == 'chromium':
        exe = os.path.join(ROOT, 'engines/electron/electron')
        return [exe, '--no-sandbox', *fl, os.path.join(HERE, 'electron/main.js')], env
    if engine == 'cef':
        exe = os.path.join(ROOT, 'build/cef/cefhost/cefhost')
        if mode == 'gpu': env['BENCH_GPU'] = '1'   # host also enables the shared-texture path and counts OnAcceleratedPaint (untested here)
        return [exe, '--no-sandbox', *fl], env
    if engine == 'qt':
        env['QT_QPA_PLATFORM'] = 'offscreen'; env['QTWEBENGINE_CHROMIUM_FLAGS'] = ' '.join(['--no-sandbox', *fl])
        env['QTWEBENGINE_DISABLE_SANDBOX'] = '1'
        return [os.path.join(ROOT, 'engines/qt-venv/bin/python'), os.path.join(HERE, 'qt/qthost.py')], env
    if engine == 'servo':
        env['LD_LIBRARY_PATH'] = os.path.join(ROOT, 'engines/servo-gst/lib') + ':' + env.get('LD_LIBRARY_PATH', '')
        return [os.path.join(ROOT, 'engines/servo/servoshell'), '--headless', '--window-size=800x600', '--temporary-storage',
                f'--config-dir={out}/servo-config', f'--webdriver={env["BENCH_WD_PORT"]}', *EXTRA['flags'], url], env   # EXTRA = servoshell args here, e.g. --pref=dom_webgl2_enabled=true
    if engine == 'wpe':   # WPEWebDriver spawns MiniBrowser (--headless --automation); page is opened + screenshotted over WebDriver
        env['LD_LIBRARY_PATH'] = ''
        return [os.path.join(ROOT, 'engines/wpe/WPEWebDriver'), f'--port={env["BENCH_WD_PORT"]}'], env
    sys.exit(f'unknown engine {engine}')

def prerequisite(engine):
    need = {'chromium': 'engines/electron/electron', 'cef': 'build/cef/cefhost/cefhost', 'qt': 'engines/qt-venv/bin/python', 'servo': 'engines/servo/servoshell', 'wpe': 'engines/wpe/WPEWebDriver'}[engine]
    if not os.path.exists(os.path.join(ROOT, need)):
        sys.exit(f"bench: '{engine}' prerequisite missing ({need}). Run ./setup.sh {engine}" + (' and ./run.sh will build the host' if engine == 'cef' else ''))

def http_json(method, url, body=None, timeout=30):
    req = urllib.request.Request(url, method=method, data=json.dumps(body).encode() if body is not None else None, headers={'content-type': 'application/json'})
    with urllib.request.urlopen(req, timeout=timeout) as r: return json.loads(r.read() or b'{}')

def wpe_open(port, url, out):
    deadline = time.time() + 30
    while time.time() < deadline:
        try: socket.create_connection(('127.0.0.1', int(port)), timeout=1).close(); break
        except OSError: time.sleep(0.2)
    caps = {'capabilities': {'alwaysMatch': {'wpe:browserOptions': {'binary': os.path.join(ROOT, 'engines/wpe/MiniBrowser'),
            'args': ['--headless', '--automation', '--size=800x600', f'--profile-dir={out}/wpe-profile']}}}}
    sid = http_json('POST', f'http://127.0.0.1:{port}/session', caps, timeout=60)['value']['sessionId']
    http_json('POST', f'http://127.0.0.1:{port}/session/{sid}/url', {'url': url}, timeout=60)
    return sid

def webdriver_shot(port, out_png, sid=None):
    sid = sid or http_json('POST', f'http://127.0.0.1:{port}/session', {'capabilities': {}})['value']['sessionId']
    b64 = http_json('GET', f'http://127.0.0.1:{port}/session/{sid}/screenshot')['value']
    open(out_png, 'wb').write(base64.b64decode(b64))

def free_port():
    s = socket.socket(); s.bind(('127.0.0.1', 0)); p = s.getsockname()[1]; s.close(); return p

# ---------------------------------------------------------------- one run ----
def scrub(text):
    text = text.replace(ROOT, '.').replace(os.path.expanduser('~'), '~')
    text = re.sub(r'/home/[^/\s]+', '~', text); text = re.sub(r'/tmp/[^\s"\']+', '/tmp/…', text)
    for pat in (os.environ.get('USER', ''), socket.gethostname()):
        if pat and len(pat) > 2: text = text.replace(pat, '<redacted>')
    return text

def cpu_total():
    v = list(map(int, open('/proc/stat').readline().split()[1:])); return sum(v) - v[3] - v[4], sum(v)  # busy, total jiffies

def run_once(ctx, engine, page, params, shot=None, timeout_extra=90):
    state = ctx['state']; state.reset()
    out = tempfile.mkdtemp(prefix='bench-')
    env = dict(ctx['display'].env); env['BENCH_WD_PORT'] = str(free_port())
    env['BENCH_SHOT_AFTER_MS'] = str(5000 if page == 'bench.html' else 2500) if shot else '0'
    qs = '&'.join(f'{k}={v}' for k, v in {**params, 'engine': engine}.items())
    url = f'http://127.0.0.1:{ctx["port"]}/{page}?{qs}'
    argv, env = launch_spec(engine, ctx['mode'], env, url, out)
    logf = open(os.path.join(out, 'engine.log'), 'wb')
    t_launch = time.time() * 1000
    load_before = os.getloadavg()[0]; busy0, tot0 = cpu_total()
    proc = subprocess.Popen(argv, env=env, stdout=logf, stderr=subprocess.STDOUT, start_new_session=True, cwd=ROOT)
    samp = Sampler(proc.pid); samp.start()
    info = {'command': scrub(' '.join(argv)), 'ok': False}
    deadline = time.time() + params.get('warmup', 3) + params.get('duration', 10) + timeout_extra
    wd_sid = None
    try:
        if engine == 'wpe':
            try: wd_sid = wpe_open(env['BENCH_WD_PORT'], url, out)
            except Exception as e: info['open_error'] = repr(e)
        if shot and engine in ('servo', 'wpe'):  # servoshell has no per-frame host callback: take the host-side shot over WebDriver
            while state.t_hello is None and time.time() < deadline: time.sleep(0.2)
            time.sleep(5 if page == 'bench.html' else 2.5)
            try: webdriver_shot(env['BENCH_WD_PORT'], os.path.join(out, 'shot.png'), wd_sid)
            except Exception as e: info['shot_error'] = repr(e)
        ok = state.done.wait(max(1, deadline - time.time()))
        if ok and shot and engine not in ('servo', 'wpe'):
            end = time.time() + 20
            while time.time() < end and not any(os.path.exists(os.path.join(out, n)) for n in ('shot.png', 'shot.bgra')): time.sleep(0.2)
        info['ok'] = bool(ok)
        if proc.poll() is not None and not ok: info['error'] = f'engine exited early (code {proc.returncode})'
    finally:
        open(os.path.join(out, 'stop'), 'w').close()
        try: proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            try: os.killpg(proc.pid, signal.SIGKILL)
            except Exception: pass
        info['exit_code'] = proc.poll()   # None = had to be killed after the 10 s grace period
        samp.stop()
        try: os.killpg(proc.pid, signal.SIGKILL)
        except Exception: pass
        logf.close()
    busy1, tot1 = cpu_total()
    info['loadavg_before'] = load_before; info['machine_busy_pct'] = 100 * (busy1 - busy0) / max(1, tot1 - tot0) * os.cpu_count()  # of one core (max 100*cores)
    host = {}
    try: host = json.load(open(os.path.join(out, 'host.json')))
    except Exception: pass
    res = (state.results or [{}])[-1]
    t0, t1 = res.get('t_measure_start_epoch_ms'), res.get('t_measure_end_epoch_ms')
    info.update({'page': res, 'probe': (state.probes or [None])[-1], 'host': {k: v for k, v in host.items() if k != 'paints'}})
    paints = host.get('paints') or []
    if t0 and t1 and paints:
        info['host_fps'] = sum(1 for p in paints if t0 <= p <= t1) / ((t1 - t0) / 1000)
    ff = host.get('first_frame_epoch_ms')
    info['start_to_first_host_frame_ms'] = (ff - t_launch) if ff else None
    info['start_to_first_raf_ms'] = (state.t_first_raf - t_launch) if state.t_first_raf else None
    info['start_to_page_request_ms'] = (state.t_page_get - t_launch) if state.t_page_get else None
    if samp.samples and len(samp.samples) > 1:
        wall = (samp.samples[-1]['t'] - samp.samples[0]['t']) / 1000
        tree_pct = 100 * (samp.samples[-1]['cpu_s'] - samp.samples[0]['cpu_s']) / wall if wall > 0 else 0
        info['background_cpu_pct'] = max(0.0, info['machine_busy_pct'] - tree_pct)  # CPU used by everything that is NOT the engine (incl. harness)
    if t0 and t1: info.update(summarize(samp.samples, t0, t1))
    else: info.update(summarize(samp.samples, 0, 1e18))
    # screenshot -> png + blank check
    sp = os.path.join(out, 'shot.png'); sb = os.path.join(out, 'shot.bgra')
    if os.path.exists(sb):
        w, h = map(int, open(os.path.join(out, 'shot.size')).read().split()); write_png(sp, w, h, bgra_to_rgba(open(sb, 'rb').read()))
    if shot and os.path.exists(sp):
        info['screenshot_tmp'] = sp
    ctx.setdefault('logs', []).append(scrub(open(os.path.join(out, 'engine.log'), errors='replace').read()[-6000:]))
    info['_out'] = out
    return info

def png_stats(path):
    """Decode our own / foreign PNG enough to test for blankness (via stdlib zlib; 8-bit RGB/RGBA non-interlaced only)."""
    import struct, zlib
    d = open(path, 'rb').read(); pos = 8; idat = b''; w = h = ct = 0
    while pos < len(d):
        ln, typ = struct.unpack('>I4s', d[pos:pos + 8]); body = d[pos + 8:pos + 8 + ln]; pos += 12 + ln
        if typ == b'IHDR': w, h, bd, ct = struct.unpack('>IIBB', body[:10])
        elif typ == b'IDAT': idat += body
    raw = zlib.decompress(idat); bpp = {2: 3, 6: 4}.get(ct)
    if not bpp: return {'width': w, 'height': h, 'note': f'colour type {ct} not analysed'}
    stride = w * bpp; rows = []; prev = bytearray(stride); p = 0
    for _ in range(h):
        f = raw[p]; line = bytearray(raw[p + 1:p + 1 + stride]); p += 1 + stride
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0; b = prev[i]; c = prev[i - bpp] if i >= bpp else 0
            if f == 1: line[i] = (line[i] + a) & 255
            elif f == 2: line[i] = (line[i] + b) & 255
            elif f == 3: line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line); prev = line
    from collections import Counter
    cnt = Counter(); step = bpp * 5
    for y in range(0, h, 3):
        r = rows[y]
        for x in range(0, stride - bpp + 1, step): cnt[bytes(r[x:x + 3])] += 1
    tot = sum(cnt.values()); dom = cnt.most_common(1)[0]
    return {'width': w, 'height': h, 'distinct_colours': len(cnt), 'non_dominant_fraction': round(1 - dom[1] / tot, 4),
            'dominant_rgb': list(dom[0]), 'blank': (len(cnt) < 8 or (1 - dom[1] / tot) < 0.01)}

def save_shot(info, dest_dir, name):
    src = info.pop('screenshot_tmp', None)
    if not src: return None
    os.makedirs(dest_dir, exist_ok=True); dst = os.path.join(dest_dir, name + '.png'); shutil.copy(src, dst)
    st = png_stats(dst); st['file'] = os.path.relpath(dst, ctx_out_root[0]); return st

ctx_out_root = ['.']

# ---------------------------------------------------------------- driver -----
def median(xs):
    xs = [x for x in xs if x is not None]; return statistics.median(xs) if xs else None

def dir_size(engine):
    mf = os.path.join(HERE, 'manifests', f'{engine}.txt'); base = os.path.join(ROOT, 'engines', {'cef': 'cef', 'servo': 'servo', 'qt': 'qt-venv', 'chromium': 'electron', 'servo-gstreamer-libs': 'servo-gst', 'wpe': 'wpe'}[engine])
    if not os.path.exists(mf): return None
    total = 0; files = 0; missing = []; seen = set()
    def add(path):   # real files only: a symlink is not extra bytes on disk; hard links / repeated matches count once
        nonlocal total, files
        if os.path.islink(path) or not os.path.isfile(path): return
        st = os.stat(path)
        if (st.st_dev, st.st_ino) in seen: return
        seen.add((st.st_dev, st.st_ino)); total += st.st_size; files += 1
    for line in open(mf):
        line = line.strip()
        if not line or line.startswith('#'): continue
        if line.startswith('@root '): base = os.path.join(ROOT, line[6:].strip()); continue
        hits = glob.glob(os.path.join(base, line), recursive=True)
        if not hits: missing.append(line)
        for h in hits:
            if os.path.isdir(h):
                for r, _, fs in os.walk(h):
                    for f in fs: add(os.path.join(r, f))
            else: add(h)
    return {'bytes': total, 'mb': round(total / 1048576, 1), 'files': files, 'manifest': f'harness/manifests/{engine}.txt', 'unmatched_patterns': missing}

def version_of(engine):
    try:
        if engine == 'cef': return re.search(r'CEF_VERSION "([^"]+)"', open(os.path.join(ROOT, 'engines/cef/include/cef_version.h')).read()).group(1)
        if engine == 'servo': return 'Servo 0.8.0 (servoshell 0.8.0-4e136d8ef)'
        if engine == 'qt': return 'PySide6 6.12.1 / ' + sh([os.path.join(ROOT, 'engines/qt-venv/bin/python'), '-c', 'from PySide6.QtCore import qVersion;print("Qt",qVersion())'])
        if engine == 'chromium': return 'Electron 45.6.2'
        if engine == 'wpe': return 'WPE WebKit 2.54.4 (MiniBrowser bundle, stable)'
    except Exception: pass
    return 'unknown'

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--engine', default='cef', choices=['cef', 'servo', 'qt', 'chromium', 'wpe'])
    ap.add_argument('--mode', default='software', choices=['software', 'gpu'])
    ap.add_argument('--out', default='.'); ap.add_argument('--runs', type=int, default=3)
    ap.add_argument('--ns', default='1000,5000,10000,20000'); ap.add_argument('--variants', default='webgl,canvas2d')
    ap.add_argument('--warmup', type=float, default=3); ap.add_argument('--duration', type=float, default=10)
    ap.add_argument('--extra-flags', default='', help='extra Chromium switches for every Chromium-based engine (space separated)')
    ap.add_argument('--tag', default='', help='suffix for the result file/screenshots when --extra-flags is used, e.g. swcomp')
    ap.add_argument('--print-machine-id', action='store_true')
    ap.add_argument('--evidence-only', action='store_true'); ap.add_argument('--smoke', action='store_true')
    a = ap.parse_args()
    if a.print_machine_id: print(machine_info(a.mode)['machine_id']); return
    EXTRA['flags'] = a.extra_flags.split(); engine = a.engine; prerequisite(engine); sfx = f'-{a.tag}' if a.tag else ''
    out_root = os.path.abspath(a.out); os.makedirs(out_root, exist_ok=True); ctx_out_root[0] = out_root
    machine = machine_info(a.mode)
    json.dump(machine, open(os.path.join(out_root, 'machine.json'), 'w'), indent=1)
    state = State(); srv = make_server(os.path.join(ROOT, 'page'), state)
    disp = Display(a.mode)
    ctx = {'state': state, 'port': srv.server_address[1], 'mode': a.mode, 'display': disp}
    result = {'engine': engine, 'version': version_of(engine), 'mode': a.mode, 'machine_id': machine['machine_id'],
              'date_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), 'tag': a.tag, 'flags': (flags_for(a.mode, engine) + ['--no-sandbox']) if engine not in ('servo', 'wpe') else list(EXTRA['flags']),
              'config': {'viewport': '800x600', 'warmup_s': a.warmup, 'duration_s': a.duration, 'runs': a.runs, 'seed': 1}, 'size_on_disk': dir_size(engine), **({'size_on_disk_extra_gstreamer_runtime': dir_size('servo-gstreamer-libs')} if engine == 'servo' else {})}
    try:
        print(f'[{engine}] probe + evidence screenshots', flush=True)
        shots = {}
        p = run_once(ctx, engine, 'probe.html', {}, shot=True)
        result['probe'] = p.get('probe'); result['probe_run'] = {k: v for k, v in p.items() if k not in ('page', 'probe', '_out', 'screenshot_tmp')}
        result['log_probe_run'] = ctx['logs'][-1].splitlines()[-40:]
        shots['probe'] = save_shot(p, os.path.join(out_root, 'screenshots'), f'{engine}{sfx}-probe'); shutil.rmtree(p['_out'], True)
        if result['probe'] is None: print(f'[{engine}] no probe result: {p.get("error")}', flush=True)
        ev_ns = [1000, 10000]
        for n in ev_ns:
            e = run_once(ctx, engine, 'bench.html', {'variant': 'webgl', 'n': n, 'seed': 1, 'warmup': 2, 'duration': 8, 'run': 0}, shot=True)
            shots[f'bunnymark-n{n}'] = save_shot(e, os.path.join(out_root, 'screenshots'), f'{engine}{sfx}-n{n}'); shutil.rmtree(e['_out'], True)
        result['screenshots'] = shots
        result['engine_log_tail'] = ctx['logs'][0].splitlines()[-30:]
        if not a.evidence_only:
            runs = []
            ns = [int(x) for x in a.ns.split(',')]; variants = a.variants.split(',')
            if a.smoke: ns, variants = ns[:1], variants[:1]
            for r in range(1, a.runs + 1):
                for v in variants:
                    for n in ns:
                        print(f'[{engine}] run {r}/{a.runs} {v} N={n}', flush=True)
                        x = run_once(ctx, engine, 'bench.html', {'variant': v, 'n': n, 'seed': 1, 'warmup': a.warmup, 'duration': a.duration, 'run': r})
                        shutil.rmtree(x.pop('_out', ''), True)
                        runs.append({'run': r, 'variant': v, 'n': n, **{k: x.get(k) for k in ('ok', 'error', 'page', 'host_fps', 'peak_rss_mb', 'peak_pss_mb', 'peak_procs', 'mean_cpu_pct', 'background_cpu_pct', 'loadavg_before', 'start_to_first_host_frame_ms', 'start_to_first_raf_ms', 'start_to_page_request_ms')}})
            result['runs'] = runs
            agg = {}
            for v in variants:
                for n in ns:
                    rs = [r for r in runs if r['variant'] == v and r['n'] == n and r['ok']]
                    pg = lambda k: median([r['page'].get(k) for r in rs])
                    agg[f'{v}/{n}'] = {'variant': v, 'n': n, 'ok_runs': len(rs), 'fps_mean': pg('fps_mean'), 'fps_p5': pg('fps_p5'), 'frametime_p95_ms': pg('frametime_p95_ms'),
                        'host_fps': median([r['host_fps'] for r in rs]), 'peak_rss_mb': median([r['peak_rss_mb'] for r in rs]), 'peak_pss_mb': median([r['peak_pss_mb'] for r in rs]),
                        'mean_cpu_pct': median([r['mean_cpu_pct'] for r in rs]), 'background_cpu_pct': median([r['background_cpu_pct'] for r in rs]), 'start_first_host_frame_ms': median([r['start_to_first_host_frame_ms'] for r in rs]),
                        'start_first_raf_ms': median([r['start_to_first_raf_ms'] for r in rs])}
            result['median'] = agg
    finally:
        disp.close(); srv.shutdown()
    fn = os.path.join(out_root, f'{engine}.{a.mode}{sfx}.json'); json.dump(result, open(fn, 'w'), indent=1)
    print(f'[{engine}] wrote {os.path.relpath(fn, ROOT)}')

if __name__ == '__main__': main()
