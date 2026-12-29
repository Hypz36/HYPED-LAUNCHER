// SPDX-License-Identifier: GPL-3.0-or-later
// Draws HYPED LAUNCHER's icon and the still picture shown where WebGL is not there, from the scene itself.
//   node ui-preview/serve.mjs &            (from launcher/)
//   node branding/make-icon.cjs <folder>   (needs playwright; writes icon-<n>.png and plate.png)
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const MARK = fs.readFileSync(path.join(__dirname, 'hyped.svg'), 'utf8').match(/<path[^>]* d="([^"]+)"/)[1];
(async () => {
  const out = process.argv[2] || '.';
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const page = await browser.newPage();
  await page.addInitScript(() => { const get = HTMLCanvasElement.prototype.getContext; HTMLCanvasElement.prototype.getContext = function (t, o) { return get.call(this, t, o && { ...o, failIfMajorPerformanceCaveat: false }); }; });
  await page.goto('http://localhost:4173/?lang=en&later');
  const keep = (name, url) => fs.writeFileSync(path.join(out, name), Buffer.from(url.split(',')[1], 'base64'));
  keep('plate.png', await page.evaluate(async () => (await SuspectCrystal.still({ pose: 'home', width: 1585, height: 992, samples: 2 })).toDataURL('image/png')));
  for (const n of [16, 20, 24, 32, 40, 48, 64, 128, 256]) {
    keep(`icon-${n}.png`, await page.evaluate(async ([n, mark]) => {
      const k = 8, N = n * k, c = document.createElement('canvas'), g = c.getContext('2d');
      c.width = c.height = N;
      const r = N * .225;
      g.beginPath(); g.roundRect(0, 0, N, N, r); g.clip();
      const night = g.createRadialGradient(N * .5, N * .42, 0, N * .5, N * .5, N * .78);
      night.addColorStop(0, '#1d4d8c'); night.addColorStop(.55, '#0b2244'); night.addColorStop(1, '#030814');
      g.fillStyle = night; g.fillRect(0, 0, N, N);
      // The beam behind the letter.
      const beam = g.createLinearGradient(0, 0, N, 0);
      beam.addColorStop(0, '#63baff00'); beam.addColorStop(.5, '#bfe6ff'); beam.addColorStop(1, '#63baff00');
      if (n >= 40) { g.globalAlpha = .75; g.fillStyle = beam; g.fillRect(0, N * .5 - N * .006, N, N * .012); g.globalAlpha = 1; }
      if (n >= 128) {
        // The glass itself.
        const side = Math.round(N * 1.02), glass = await SuspectCrystal.still({ stage: [side, side], width: side, height: side, samples: side > 1100 ? 1 : 2, transparent: true, flat: true, yaw: -.1, pitch: -.04, particles: false, pose: { x: side / 2, y: side / 2, scale: .72, depth: 0, sway: 0 } });
        // Lit more than in the window: an icon is seen small, and among others.
        g.filter = 'brightness(1.9) saturate(1.05)';
        g.shadowColor = '#63baff90'; g.shadowBlur = N * .05;
        g.drawImage(glass, (N - side) / 2, (N - side) / 2);
        g.filter = 'none'; g.shadowBlur = 0;
      } else {
        // Small: the flat mark, whose cut can still be seen.
        const high = (n <= 20 ? .74 : .68) * N, s = high / 46, p = new Path2D(mark), face = g.createLinearGradient(0, 0, 30, 46);
        face.addColorStop(0, '#ffffff'); face.addColorStop(.45, '#cfe9ff'); face.addColorStop(1, '#8fd0ff');
        g.save(); g.translate((N - 42 * s) / 2, (N - 46 * s) / 2); g.scale(s, s); g.fillStyle = face; g.fill(p); g.restore();
      }
      const rim = g.createLinearGradient(0, 0, N * .6, N);
      rim.addColorStop(0, '#e9f6ffcc'); rim.addColorStop(.5, '#9ae2ff55'); rim.addColorStop(1, '#9ae2ff30');
      const w = Math.max(k, N * .012);
      g.strokeStyle = rim; g.lineWidth = w; g.beginPath(); g.roundRect(w / 2, w / 2, N - w, N - w, r - w / 2); g.stroke();
      // Down by halves: each pixel the mean of four.
      let from = c;
      for (let size = N / 2; size >= n; size /= 2) { const to = document.createElement('canvas'); to.width = to.height = size; const q = to.getContext('2d'); q.imageSmoothingQuality = 'high'; q.drawImage(from, 0, 0, size, size); from = to; }
      return from.toDataURL('image/png');
    }, [n, MARK]));
  }
  await browser.close();
})();
