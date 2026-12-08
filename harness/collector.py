"""Local HTTP server: serves page/ and collects the JSON the benchmark page POSTs (no JS eval needed)."""
import http.server, json, os, threading, time

class State:
    def __init__(self):
        self.lock = threading.Lock()
        self.results, self.probes, self.logs = [], [], []
        self.t_hello = self.t_first_raf = self.t_page_get = None
        self.done = threading.Event()
    def reset(self):
        with self.lock:
            self.results, self.probes, self.logs = [], [], []
            self.t_hello = self.t_first_raf = self.t_page_get = None
            self.done.clear()

def make_server(page_dir, state, port=0):
    class H(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *a, **k): super().__init__(*a, directory=page_dir, **k)
        def log_message(self, *a): pass
        def end_headers(self):
            self.send_header('Cache-Control', 'no-store'); super().end_headers()
        def do_GET(self):
            if self.path.split('?')[0] in ('/bench.html', '/probe.html') and state.t_page_get is None:
                state.t_page_get = time.time() * 1000
            super().do_GET()
        def do_POST(self):
            n = int(self.headers.get('content-length') or 0)
            body = self.rfile.read(n).decode('utf-8', 'replace') if n else ''
            try: data = json.loads(body) if body else {}
            except Exception: data = {'raw': body[:500]}
            now = time.time() * 1000
            with state.lock:
                p = self.path
                if p == '/result': state.results.append(data)
                elif p == '/probe': state.probes.append(data)
                elif p == '/hello': state.t_hello = now
                elif p == '/first-raf': state.t_first_raf = data.get('t', now)
                elif p == '/log': state.logs.append(data)
            if p == '/done': state.done.set()
            self.send_response(204); self.end_headers()
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', port), H)
    srv.daemon_threads = True
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv
