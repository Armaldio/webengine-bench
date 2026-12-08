#!/usr/bin/env python3
"""compare.py A B : A and B are results/<machine>/<date> dirs (or results/<machine>, newest date is used)."""
import glob, json, os, sys

def resolve(p):
    p = p.rstrip('/')
    if glob.glob(os.path.join(p, '*.json')) and os.path.exists(os.path.join(p, 'machine.json')): return p
    ds = sorted(d for d in glob.glob(os.path.join(p, '*')) if os.path.isdir(d) and os.path.exists(os.path.join(d, 'machine.json')))
    if not ds: sys.exit(f'compare: no machine.json under {p}')
    return ds[-1]

def load(d):
    m = json.load(open(os.path.join(d, 'machine.json'))); r = {}
    for p in glob.glob(os.path.join(d, '*.json')):
        if p.endswith('machine.json'): continue
        x = json.load(open(p)); r[(x['engine'], x['mode'], x.get('tag', ''))] = x
    return m, r

def main():
    if len(sys.argv) != 3: sys.exit('usage: compare.sh results/<a> results/<b>')
    da, db = resolve(sys.argv[1]), resolve(sys.argv[2]); (ma, ra), (mb, rb) = load(da), load(db)
    for t, d, m, r in (('A', da, ma, ra), ('B', db, mb, rb)):
        modes = sorted({k[1] for k in r})
        print(f"{t}: {d}  machine={m['machine_id']}  cpu={m['cpu']} ({m['cores']} cores)  gpu={m['gpu']}  modes={','.join(modes)}")
    print()
    hdr = f"{'engine':<22}{'mode':<10}{'variant':<9}{'N':>6} | {'fps A':>8}{'fps B':>8}{'B/A':>7} | {'host/s A':>9}{'host/s B':>9} | {'RSS A':>7}{'RSS B':>7}"
    print(hdr); print('-' * len(hdr))
    for key in sorted(set(ra) | set(rb)):
        for v in ('webgl', 'canvas2d'):
            for n in (1000, 5000, 10000, 20000):
                g = lambda r, k: ((r.get(key, {}).get('median') or {}).get(f'{v}/{n}') or {}).get(k)
                fa, fb = g(ra, 'fps_mean'), g(rb, 'fps_mean')
                if fa is None and fb is None: continue
                c = lambda x, d=1: '–' if x is None else f'{x:.{d}f}'
                ratio = f'{fb / fa:.2f}x' if fa and fb else '–'
                name = key[0] + (f'+{key[2]}' if key[2] else '')
                print(f"{name:<22}{key[1]:<10}{v:<9}{n:>6} | {c(fa):>8}{c(fb):>8}{ratio:>7} | {c(g(ra, 'host_fps')):>9}{c(g(rb, 'host_fps')):>9} | {c(g(ra, 'peak_rss_mb'), 0):>7}{c(g(rb, 'peak_rss_mb'), 0):>7}")
    print('\nfps = in-page rAF mean (median of runs). Compare only like with like: software vs gpu rows are different regimes.')

if __name__ == '__main__': main()
