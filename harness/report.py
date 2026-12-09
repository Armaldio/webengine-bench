#!/usr/bin/env python3
"""Generate the report tables from results/<machine>/<date>/*.json (no numbers are typed by hand).
usage: report.py DIR [--mode software|gpu] [--image-prefix P] [--notes FILE]"""
import argparse, glob, json, os, sys

NS = [1000, 5000, 10000, 20000]
ORDER = ['cef', 'servo', 'qt', 'chromium', 'wpe']
NAMES = {'cef': 'CEF (OSR, C++ host)', 'servo': 'Servo (servoshell, headless)', 'qt': 'Qt WebEngine (PySide6, offscreen)', 'wpe': 'WPE WebKit (MiniBrowser, headless)', 'chromium': 'Chromium baseline (Electron, Xvfb window)'}

def f(x, d=1, unit=''):
    return '–' if x is None else f'{x:.{d}f}{unit}'

def load(dirn, mode):
    out = []
    for p in sorted(glob.glob(os.path.join(dirn, f'*.{mode}*.json'))):
        d = json.load(open(p)); d['_file'] = os.path.basename(p); out.append(d)
    out.sort(key=lambda d: (ORDER.index(d['engine']) if d['engine'] in ORDER else 9, d.get('tag', '')))
    return out

def label(d):
    n = NAMES.get(d['engine'], d['engine'])
    return n + (f" + `{' '.join(x for x in d['flags'] if x not in ('--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist','--no-sandbox'))}`" if d.get('tag') else '')

def webgl2(d):
    p = d.get('probe') or {}
    if not p: return 'no (no probe result)'
    if p.get('webgl2'): return 'yes, behind an experimental pref' if d['engine'] == 'servo' else 'yes'
    if d['engine'] == 'servo' and p.get('webgl1'): return 'off by default (WebGL1 only)'
    return 'partial (WebGL1 only)' if p.get('webgl1') else 'no'

def med(d, v, n, k):
    return ((d.get('median') or {}).get(f'{v}/{n}') or {}).get(k)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument('dir'); ap.add_argument('--mode', default='software')
    ap.add_argument('--image-prefix', default=''); ap.add_argument('--notes', default=None); a = ap.parse_args()
    mp = os.path.join(a.dir, 'machine.json'); m = json.load(open(mp)) if os.path.exists(mp) else {}
    ds = load(a.dir, a.mode)
    if not ds: sys.exit(f'report: no *.{a.mode}*.json in {a.dir}')
    L = []; P = L.append
    sw = a.mode == 'software'
    P(f'# Off-screen web engines benchmark — {a.mode.upper()} rendering\n')
    P(f"**Mode: {a.mode}** · **machine id: `{m.get('machine_id')}`** · date (UTC): {ds[0]['date_utc'][:10]}\n")
    P(f"Machine: {m.get('cpu')} · {m.get('cores')} cores · {m.get('ram_mb')} MB RAM · GPU: {m.get('gpu')} · {m.get('os')} · rendering: **{m.get('rendering')}**\n")
    if sw: P('> ⚠ **Everything below was rendered in software (SwiftShader / llvmpipe), with no GPU.** Absolute fps are CPU-bound numbers for a 2-core machine and say nothing about GPU performance; compare engines with each other, not with GPU figures.\n')
    P(f"Config: viewport 800x600, BunnyMark seed 1, {ds[0]['config']['warmup_s']} s warm-up + {ds[0]['config']['duration_s']} s measured, {ds[0]['config']['runs']} runs per cell (fresh process each), **median** of runs. Engines ran one at a time.\n")
    # ---- main table
    P('## Summary (WebGL variant)\n')
    P('| engine | version | WebGL2 | size on disk | fps @1000 | fps @5000 | fps @10000 | fps @20000 | host frames/s @1000 / @10000 | peak RSS @10000 (MB) | start → first frame (s) |')
    P('|---|---|---|---|---|---|---|---|---|---|---|')
    for d in ds:
        sz = d.get('size_on_disk') or {}; size = f"{sz['mb']:.0f} MB" if sz.get('mb') else '–'
        if d['engine'] == 'servo' and d.get('size_on_disk_extra_gstreamer_runtime'): size += f" (+{d['size_on_disk_extra_gstreamer_runtime']['mb']:.0f} MB GStreamer)"
        fps = [f(med(d, 'webgl', n, 'fps_mean')) for n in NS]
        h1, h2 = med(d, 'webgl', 1000, 'host_fps'), med(d, 'webgl', 10000, 'host_fps')
        host = '– (no host callback)' if h1 is None and h2 is None else f'{f(h1)} / {f(h2)}'
        st = med(d, 'webgl', 1000, 'start_first_host_frame_ms'); stl = ''
        if st is None: st = med(d, 'webgl', 1000, 'start_first_raf_ms'); stl = ' (page rAF)' if st is not None else ''
        P(f"| {label(d)} | {d['version']} | {webgl2(d)} | {size} | {' | '.join(fps)} | {host} | {f(med(d, 'webgl', 10000, 'peak_rss_mb'), 0)} | {f(st / 1000 if st else None, 2)}{stl} |")
    P('\nfps = in-page `requestAnimationFrame` mean over the measured window. Host frames/s = frames the host process received (CEF `OnPaint`; Qt = successful `QWidget.grab()` calls on a 16 ms timer, so capped near 62/s; Servo and the Electron baseline expose no per-frame host callback). Peak RSS = sum of VmRSS over the whole process tree (shared pages are counted once per process; PSS is in the detail tables). "Size on disk" = minimal shippable runtime from `harness/manifests/*.txt` (debug symbols stripped, en-US locale only); not validated by a staged run unless the notes say so.\n')
    # ---- evidence
    P('## Evidence (host-side pixels)\n')
    P('| engine | WebGL2 probe: RENDERER (unmasked) | VERSION | user agent | host-side screenshots (probe / N=1000 / N=10000) |'); P('|---|---|---|---|---|')
    for d in ds:
        p = d.get('probe') or {}; sh = d.get('screenshots') or {}
        def st(k):
            s = sh.get(k)
            return 'MISSING' if not s else ('**BLANK (failure)**' if s.get('blank') else f"ok ({s['distinct_colours']} colours)")
        P(f"| {label(d)} | {p.get('unmasked_renderer') or p.get('renderer') or '–'} | {p.get('version') or '–'} | `{(p.get('user_agent') or '–')[:110]}` | {st('probe')} / {st('bunnymark-n1000')} / {st('bunnymark-n10000')} |")
    P('')
    for d in ds:
        sh = d.get('screenshots') or {}
        imgs = [(k, s['file']) for k, s in sh.items() if s and s.get('file')]
        if imgs:
            P(f"**{label(d)}**\n")
            P(' '.join(f'<img width="260" alt="{d["engine"]} {k}" src="{a.image_prefix}{fn}">' for k, fn in imgs)); P('')
    # ---- detail tables
    for v in ('webgl', 'canvas2d'):
        P(f'## Detail — {v} variant (median of runs)\n')
        P('| engine | N | in-page fps mean | fps p5 (low) | frame-time p95 (ms) | host frames/s | peak RSS (MB) | peak PSS (MB) | mean CPU % (of 1 core) | procs | ok runs |'); P('|---|---|---|---|---|---|---|---|---|---|---|')
        for d in ds:
            for n in NS:
                x = (d.get('median') or {}).get(f'{v}/{n}')
                if not x: continue
                procs = max([r.get('peak_procs') or 0 for r in d.get('runs', []) if r['variant'] == v and r['n'] == n] or [0])
                P(f"| {label(d)} | {n} | {f(x['fps_mean'])} | {f(x['fps_p5'])} | {f(x['frametime_p95_ms'], 0)} | {f(x['host_fps'])} | {f(x['peak_rss_mb'], 0)} | {f(x['peak_pss_mb'], 0)} | {f(x['mean_cpu_pct'], 0)} | {procs} | {x['ok_runs']}/{d['config']['runs']} |")
        P('')
    P('## Run noise (this machine is shared)\n')
    P('`background CPU` = machine-wide busy CPU during the run minus the engine process tree (everything else, including Xvfb and the harness; 100 = one core). High values mean other work competed for the 2 cores.\n')
    P('| engine | median background CPU % | max background CPU % | max load avg at start |'); P('|---|---|---|---|')
    for d in ds:
        rs = [r for r in d.get('runs', []) if r.get('background_cpu_pct') is not None]
        if not rs: continue
        bg = sorted(r['background_cpu_pct'] for r in rs); P(f"| {label(d)} | {bg[len(bg)//2]:.0f} | {bg[-1]:.0f} | {max(r['loadavg_before'] for r in rs):.1f} |")
    P('')
    fails = [(d, r) for d in ds for r in d.get('runs', []) if not r.get('ok')]
    P('## Failed runs\n'); P('none' if not fails else '\n'.join(f"- {label(d)} run {r['run']} {r['variant']} N={r['n']}: {r.get('error') or 'timeout / no result'}" for d, r in fails)); P('')
    P('## Exact commands\n')
    for d in ds:
        pr = d.get('probe_run') or {}; P(f"- **{label(d)}**: `{pr.get('command', '–')}` (page URL appended by the harness; `{d['_file']}`)")
    P('')
    if a.notes and os.path.exists(a.notes): P(open(a.notes).read())
    print('\n'.join(L))

if __name__ == '__main__': main()
