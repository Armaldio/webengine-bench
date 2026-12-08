"""1 Hz sampler of a whole process tree via /proc: RSS sum, PSS sum, cumulative CPU ticks."""
import os, threading, time

CLK = os.sysconf('SC_CLK_TCK')

def _children_map():
    m = {}
    for d in os.listdir('/proc'):
        if not d.isdigit(): continue
        try:
            with open(f'/proc/{d}/stat') as f: s = f.read()
            rest = s[s.rindex(')') + 2:].split()
            m.setdefault(int(rest[1]), []).append(int(d))
        except Exception: pass
    return m

def tree(root):
    m, out, stack = _children_map(), [], [root]
    while stack:
        p = stack.pop(); out.append(p); stack.extend(m.get(p, []))
    return out

def _one(pid):
    rss = pss = 0; ticks = 0
    try:
        with open(f'/proc/{pid}/stat') as f: s = f.read()
        r = s[s.rindex(')') + 2:].split(); ticks = int(r[11]) + int(r[12])
        with open(f'/proc/{pid}/status') as f:
            for l in f:
                if l.startswith('VmRSS:'): rss = int(l.split()[1]); break
        try:
            with open(f'/proc/{pid}/smaps_rollup') as f:
                for l in f:
                    if l.startswith('Pss:'): pss = int(l.split()[1]); break
        except Exception: pass
    except Exception: return None
    return rss, pss, ticks

class Sampler(threading.Thread):
    def __init__(self, root_pid, interval=1.0):
        super().__init__(daemon=True); self.root, self.interval = root_pid, interval
        self.samples = []; self._halt = threading.Event(); self.files = set()
    def run(self):
        last_ticks = {}
        while not self._halt.is_set():
            t = time.time(); rss = pss = 0; n = 0; cum = 0
            for pid in tree(self.root):
                v = _one(pid)
                if not v: continue
                n += 1; rss += v[0]; pss += v[1]; last_ticks[pid] = v[2]
            cum = sum(last_ticks.values())  # includes ticks of processes seen earlier, even if they exited
            self.samples.append({'t': t * 1000, 'rss_kb': rss, 'pss_kb': pss, 'procs': n, 'cpu_s': cum / CLK})
            self._halt.wait(max(0, self.interval - (time.time() - t)))
    def stop(self): self._halt.set(); self.join(timeout=3)

def summarize(samples, t0_ms, t1_ms):
    if not samples: return {}
    w = [s for s in samples if t0_ms <= s['t'] <= t1_ms]
    cpu = None
    if len(w) >= 2:
        dt = (w[-1]['t'] - w[0]['t']) / 1000
        cpu = 100 * (w[-1]['cpu_s'] - w[0]['cpu_s']) / dt if dt > 0 else None
    return {'peak_rss_mb': max(s['rss_kb'] for s in samples) / 1024, 'peak_pss_mb': max(s['pss_kb'] for s in samples) / 1024,
            'peak_procs': max(s['procs'] for s in samples), 'mean_cpu_pct': cpu, 'samples': len(samples)}
