// Baseline: plain Chromium (Electron) window under Xvfb, same page, same Chromium switches (given on argv).
// Env: BENCH_URL, BENCH_OUT, BENCH_SHOT_AFTER_MS. Host-side screenshot = webContents.capturePage().
const { app, BrowserWindow } = require('electron');
const fs = require('fs'), path = require('path');
const out = process.env.BENCH_OUT, url = process.env.BENCH_URL, shotAfter = parseInt(process.env.BENCH_SHOT_AFTER_MS || '0', 10);
app.setPath('userData', path.join(out, 'electron-data'));
let loaded = 0, shotDone = false;
app.whenReady().then(() => {
  const win = new BrowserWindow({ width: 800, height: 600, useContentSize: true, show: true, resizable: false,
    webPreferences: { backgroundThrottling: false } });
  win.webContents.on('console-message', (e, level, msg) => { console.log('[console] ' + (msg && msg.message ? msg.message : msg)); });
  win.webContents.on('did-finish-load', () => { loaded = Date.now(); console.log('[electron] loaded ' + win.webContents.getURL()); });
  win.loadURL(url);
  setInterval(async () => {
    if (shotAfter > 0 && !shotDone && loaded && Date.now() - loaded >= shotAfter) {
      shotDone = true;
      try { const img = await win.webContents.capturePage(); fs.writeFileSync(path.join(out, 'shot.png'), img.toPNG()); console.log('[electron] screenshot ' + JSON.stringify(img.getSize())); }
      catch (e) { console.log('[electron] screenshot failed ' + e); }
    }
    if (fs.existsSync(path.join(out, 'stop'))) {
      fs.writeFileSync(path.join(out, 'host.json'), JSON.stringify({ first_frame_epoch_ms: null, paints: [], note: 'plain window: no per-frame host callback' }));
      app.quit();
    }
  }, 100);
});
