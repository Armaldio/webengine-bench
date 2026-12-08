"""Qt WebEngine off-screen host: QWebEngineView under QT_QPA_PLATFORM=offscreen, grabbed to a QImage on a 16 ms timer.
Env: BENCH_URL, BENCH_OUT, BENCH_SHOT_AFTER_MS. host 'frames' = successful grabs (Qt has no paint callback for the web view)."""
import json, os, sys, time
from PySide6.QtCore import QTimer, QUrl
from PySide6.QtWidgets import QApplication
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtWebEngineCore import QWebEnginePage, QWebEngineProfile

out, url = os.environ['BENCH_OUT'], os.environ['BENCH_URL']
shot_after = int(os.environ.get('BENCH_SHOT_AFTER_MS', '0'))
now = lambda: time.time() * 1000
app = QApplication(sys.argv[:1])

class Page(QWebEnginePage):
    def javaScriptConsoleMessage(self, level, msg, line, src): print('[console]', msg, flush=True)

profile = QWebEngineProfile()          # off-the-record profile: no disk state between runs
profile.setHttpCacheType(QWebEngineProfile.HttpCacheType.NoCache)
page = Page(profile); view = QWebEngineView(); view.setPage(page); view.resize(800, 600); view.show()
state = {'paints': [], 'first': None, 'loaded': False, 'shot': False, 'last': None}
page.loadFinished.connect(lambda ok: (state.update(loaded=True), print('[qthost] loaded', page.url().toString(), 'ok=%s' % ok, flush=True)))
page.load(QUrl(url))

def grab():
    if not state['loaded']: return
    img = view.grab().toImage()          # host-side pixels
    if img.isNull() or img.width() == 0: return
    t = now(); state['paints'].append(t)
    if state['first'] is None: state['first'] = t; print('[qthost] first grab %dx%d' % (img.width(), img.height()), flush=True)
    if shot_after > 0 and not state['shot'] and t - state['first'] >= shot_after:
        state['shot'] = True; img.save(os.path.join(out, 'shot.png')); print('[qthost] screenshot saved', flush=True)
def poll():
    if os.path.exists(os.path.join(out, 'stop')):
        json.dump({'first_frame_epoch_ms': state['first'], 'paints': state['paints'], 'note': 'grab count (QWidget.grab on 16 ms timer)'}, open(os.path.join(out, 'host.json'), 'w'))
        app.quit()
t1 = QTimer(); t1.timeout.connect(grab); t1.start(16)
t2 = QTimer(); t2.timeout.connect(poll); t2.start(100)
sys.exit(app.exec())
