// The Taunus wallpaper, drawn in the browser: the palette and colour scheme are a port of libs/wallpaper
// (palette(), scheme()); the glass shapes are an SVG sketch of what the device renders. The page takes its accent
// from the wallpaper the same way the system does.
(() => {
  const M = (1n << 64n) - 1n;
  class Rng {
    constructor(seed) { this.s = (BigInt(seed) ^ 0x5EED7A00E1C0DEn) & M; }
    next() {
      this.s = (this.s + 0x9E3779B97F4A7C15n) & M;
      let z = this.s;
      z = ((z ^ (z >> 30n)) * 0xBF58476D1CE4E5B9n) & M;
      z = ((z ^ (z >> 27n)) * 0x94D049BB133111EBn) & M;
      return z ^ (z >> 31n);
    }
    f() { return Number(this.next() >> 40n) / 16777216; }
    uniform(lo, hi) { return lo + (hi - lo) * this.f(); }
    below(n) { return Math.min(Math.floor(this.f() * n), n - 1); }
  }

  const hsv = (h, s, v) => {
    h = (((h % 1) + 1) % 1) * 6;
    s = Math.min(Math.max(s, 0), 1); v = Math.min(Math.max(v, 0), 1);
    const i = Math.floor(h), f = h - i;
    const p = v * (1 - s), q = v * (1 - s * f), t = v * (1 - s * (1 - f));
    return [[v, t, p], [q, v, p], [p, v, t], [p, q, v], [t, p, v], [v, p, q]][i % 6];
  };
  const lum = (c) => {
    const l = c.map((x) => (x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
    return 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
  };
  const contrast = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };
  const hex = (c) => '#' + c.map((x) => Math.round(x * 255).toString(16).padStart(2, '0')).join('');

  const BASE_HUES = [0.01, 0.95, 0.85, 0.75, 0.66, 0.58, 0.50];
  function palette(rng) {
    const h0 = BASE_HUES[rng.below(BASE_HUES.length)] + rng.uniform(-0.015, 0.015);
    const sat = rng.uniform(0.46, 0.62), val = rng.uniform(0.90, 0.98);
    const [offs, weights] = rng.f() < 0.5 ? [[0, 0.07, -0.07], [1, 1, 1]] : [[0, 0.06, 0.5], [2, 2, 1]];
    const trio = offs.map((o) => hsv(h0 + o, sat + rng.uniform(-0.04, 0.04), val + rng.uniform(-0.03, 0.02)));
    const bg = hsv(h0, rng.uniform(0.55, 0.68), rng.uniform(0.22, 0.30));
    return { hue: ((h0 % 1) + 1) % 1, bg, trio, weights };
  }
  function accent(h) {
    const surfaceHigh = hsv(h, 0.18, 0.19);
    let v = 0.8, a = hsv(h, 0.45, 0.8);
    while (contrast(a, surfaceHigh) < 4.5 && v < 1) { v += 0.01; a = hsv(h, 0.45 - (v - 0.8), v); }
    return a;
  }

  // a closed, smooth, wobbly shape around (cx, cy)
  function blob(rng, cx, cy, r) {
    const n = 7, pts = [];
    for (let i = 0; i < n; i++) {
      const a = (i / n) * Math.PI * 2 + rng.uniform(-0.25, 0.25);
      const rr = r * rng.uniform(0.62, 1.12);
      pts.push([cx + Math.cos(a) * rr * 1.15, cy + Math.sin(a) * rr]);
    }
    let d = `M${pts[0][0].toFixed(1)} ${pts[0][1].toFixed(1)}`;
    for (let i = 0; i < n; i++) {
      const p0 = pts[(i - 1 + n) % n], p1 = pts[i], p2 = pts[(i + 1) % n], p3 = pts[(i + 2) % n];
      const c1 = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
      const c2 = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
      d += `C${c1[0].toFixed(1)} ${c1[1].toFixed(1)} ${c2[0].toFixed(1)} ${c2[1].toFixed(1)} ${p2[0].toFixed(1)} ${p2[1].toFixed(1)}`;
    }
    return d + 'Z';
  }

  function render(seed) {
    const rng = new Rng(seed);
    const p = palette(rng);
    const shapes = p.trio.flatMap((c, i) => Array(p.weights[i]).fill(c));
    const pick = () => shapes[rng.below(shapes.length)];
    let defs = `<filter id="sh" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="14" stdDeviation="18" flood-color="#000" flood-opacity="0.45"/></filter>
      <filter id="soft"><feGaussianBlur stdDeviation="90"/></filter>`;
    let glow = '', glass = '';
    for (let i = 0; i < 5; i++) {
      glow += `<circle cx="${rng.uniform(0, 1280).toFixed(0)}" cy="${rng.uniform(0, 800).toFixed(0)}" r="${rng.uniform(160, 300).toFixed(0)}" fill="${hex(pick())}" opacity="0.55"/>`;
    }
    const n = 8;
    for (let i = 0; i < n; i++) {
      const c = pick();
      const top = hex(c.map((x) => Math.min(1, x * 0.95 + 0.06)));
      const bot = hex(c.map((x) => x * 0.55));
      defs += `<linearGradient id="g${i}" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="${top}" stop-opacity="0.82"/><stop offset="1" stop-color="${bot}" stop-opacity="0.72"/></linearGradient>`;
      const cx = rng.uniform(-80, 1360), cy = rng.uniform(-60, 860), r = rng.uniform(170, 330);
      glass += `<path d="${blob(rng, cx, cy, r)}" fill="url(#g${i})" stroke="rgba(255,255,255,0.38)" stroke-width="2.2" filter="url(#sh)"/>`;
    }
    const wall = document.getElementById('wall');
    wall.innerHTML = `<defs>${defs}</defs><rect width="1280" height="800" fill="${hex(p.bg)}"/>
      <g filter="url(#soft)">${glow}</g>${glass}
      <rect width="1280" height="800" fill="#000" opacity="0.12"/>`;

    // the page's accent: the system's accent, darkened until it reads on the mist and carries white text
    const mist = [0xe4 / 255, 0xe7 / 255, 0xe3 / 255];
    let v = 0.52, ink = hsv(p.hue, 0.55, v);
    while ((contrast(ink, mist) < 4.6 || contrast(ink, [1, 1, 1]) < 4.6) && v > 0.2) { v -= 0.01; ink = hsv(p.hue, 0.58, v); }
    const root = document.documentElement.style;
    root.setProperty('--accent', hex(accent(p.hue)));
    root.setProperty('--accent-ink', hex(ink));
  }

  function tick() {
    const now = new Date();
    document.getElementById('time').textContent =
      now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
    document.getElementById('date').textContent =
      now.toLocaleDateString([], { weekday: 'long', day: 'numeric', month: 'long' });
    setTimeout(tick, 60000 - (Date.now() % 60000) + 50);
  }

  const fresh = () => Math.floor(Math.random() * 2 ** 48);
  render(fresh());
  tick();
  document.getElementById('new-wallpaper').addEventListener('click', () => {
    render(fresh());
    const wall = document.getElementById('wall');
    wall.classList.remove('fade'); void wall.getBoundingClientRect(); wall.classList.add('fade');
  });
})();
