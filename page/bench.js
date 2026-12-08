// BunnyMark: same simulation for two renderers (Pixi WebGL, plain Canvas2D).
// Params: variant=webgl|canvas2d n=<bunnies> seed=<int> warmup=<s> duration=<s> engine=<id> run=<int>
(function () {
  const q = new URLSearchParams(location.search);
  const cfg = {
    variant: q.get('variant') || 'webgl',
    n: parseInt(q.get('n') || '1000', 10),
    seed: parseInt(q.get('seed') || '1', 10),
    warmup: parseFloat(q.get('warmup') || '3'),
    duration: parseFloat(q.get('duration') || '10'),
    engine: q.get('engine') || 'unknown',
    run: parseInt(q.get('run') || '1', 10),
  };
  const W = 800, H = 600, GRAVITY = 0.5, SPR = 26; // sprite is 26x37
  const hud = document.getElementById('hud');
  const post = (path, obj) =>
    fetch(path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(obj) }).catch(() => {});

  function mulberry32(a) {
    return function () {
      a |= 0; a = (a + 0x6d2b79f5) | 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  const rnd = mulberry32(cfg.seed);
  const bunnies = new Array(cfg.n);
  for (let i = 0; i < cfg.n; i++)
    bunnies[i] = { x: rnd() * W, y: rnd() * H * 0.5, sx: rnd() * 10 - 5, sy: rnd() * 10 - 5 };
  function step(b) {
    b.x += b.sx; b.y += b.sy; b.sy += GRAVITY;
    if (b.x > W - SPR) { b.sx *= -1; b.x = W - SPR; } else if (b.x < 0) { b.sx *= -1; b.x = 0; }
    if (b.y > H - 37) { b.sy *= -0.85; b.y = H - 37; if (rnd() > 0.5) b.sy -= rnd() * 6; }
    else if (b.y < 0) { b.sy = 0; b.y = 0; }
  }

  const img = new Image();
  img.onload = () => start();
  img.src = 'bunny.png';

  let drawFrame, rendererInfo = {};
  function start() {
    if (cfg.variant === 'webgl') {
      const app = new PIXI.Application({ width: W, height: H, backgroundColor: 0x1a1a2e, antialias: false, resolution: 1, forceCanvas: false });
      document.getElementById('stage').appendChild(app.view);
      const tex = PIXI.Texture.from(img);
      const sprites = bunnies.map((b) => { const s = new PIXI.Sprite(tex); s.position.set(b.x, b.y); app.stage.addChild(s); return s; });
      const gl = app.renderer.gl;
      rendererInfo = { pixi: PIXI.VERSION, webgl_version: gl && gl.getParameter(gl.VERSION), webgl_renderer: gl && gl.getParameter(gl.RENDERER), is_webgl2: !!(gl && window.WebGL2RenderingContext && gl instanceof WebGL2RenderingContext) };
      drawFrame = () => { for (let i = 0; i < bunnies.length; i++) { const b = bunnies[i]; step(b); sprites[i].position.set(b.x, b.y); } app.renderer.render(app.stage); };
    } else {
      const c = document.createElement('canvas'); c.width = W; c.height = H;
      document.getElementById('stage').appendChild(c);
      const ctx = c.getContext('2d', { alpha: false });
      rendererInfo = { canvas2d: true };
      drawFrame = () => {
        ctx.fillStyle = '#1a1a2e'; ctx.fillRect(0, 0, W, H);
        for (let i = 0; i < bunnies.length; i++) { const b = bunnies[i]; step(b); ctx.drawImage(img, b.x | 0, b.y | 0); }
      };
    }
    post('/hello', { cfg, t: Date.now() });
    requestAnimationFrame(loop);
  }

  const dts = [];
  let last = 0, t0 = 0, tMeasure = 0, frames = 0, finished = false, hudAt = 0, firstRaf = 0;
  function loop(ts) {
    if (finished) return;
    if (!firstRaf) { firstRaf = Date.now(); post('/first-raf', { t: firstRaf }); }
    if (!t0) t0 = ts;
    drawFrame();
    const el = (ts - t0) / 1000;
    if (el >= cfg.warmup) {
      if (!tMeasure) { tMeasure = ts; window.__tMeasureEpoch = Date.now(); last = ts; }
      else { dts.push(ts - last); last = ts; }
    }
    if (ts - hudAt > 1000) {
      hudAt = ts;
      const recent = dts.slice(-60), m = recent.length ? recent.reduce((a, b) => a + b, 0) / recent.length : 0;
      hud.textContent = `${cfg.engine} ${cfg.variant} N=${cfg.n} t=${el.toFixed(0)}s ` + (m ? `fps≈${(1000 / m).toFixed(1)}` : 'warm-up');
    }
    if (tMeasure && (ts - tMeasure) / 1000 >= cfg.duration) return finish();
    requestAnimationFrame(loop);
  }
  const pct = (a, p) => { const s = a.slice().sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.max(0, Math.ceil(p / 100 * s.length) - 1))]; };
  function finish() {
    finished = true;
    const tEnd = Date.now(), total = dts.reduce((a, b) => a + b, 0);
    const fps = dts.map((d) => 1000 / d);
    const res = {
      ...cfg, frames: dts.length, fps_mean: dts.length / (total / 1000), fps_p5: pct(fps, 5),
      frametime_p95_ms: pct(dts, 95), frametime_mean_ms: total / dts.length,
      t_measure_start_epoch_ms: window.__tMeasureEpoch, t_measure_end_epoch_ms: tEnd,
      user_agent: navigator.userAgent, ...rendererInfo,
    };
    hud.textContent = `${cfg.engine} ${cfg.variant} N=${cfg.n} done fps=${res.fps_mean.toFixed(1)}`;
    post('/result', res).then(() => post('/done', {}));
    // fetch above is fire-and-forget; /done also sent after result
  }
})();
