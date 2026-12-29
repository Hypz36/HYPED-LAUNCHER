// SPDX-License-Identifier: GPL-3.0-or-later
// Draws the launcher's icon, one picture for each size, and packs them into hyped.ico.
//   node branding/make-icon.cjs       (from launcher/; needs playwright)
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const CUT = fs.readFileSync(path.join(__dirname, 'hyped.svg'), 'utf8').match(/ d="([^"]+)"/)[1];
// (At the smallest sizes the wind would only blur the letter.)
const WHOLE = 'M28.23 0L9.23 0L0 40L19 40L22.35 25.50L44.35 25.50L41 40L60 40L69.23 0L50.23 0L46.89 14.50L24.89 14.50Z';
(async () => {
  const browser = await chromium.launch(), page = await browser.newPage(), sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256], pictures = [];
  for (const n of sizes) {
    await page.setViewportSize({ width: n, height: n });
    const wide = n <= 24 ? .84 : .74;
    await page.setContent(`<style>html,body{margin:0;background:transparent}</style><svg width="${n}" height="${n}" viewBox="0 0 100 100" style="display:block"><path d="M12 0H100V88L88 100H0V12Z" fill="#f2452d"/><g transform="translate(${50 - 50 * wide} ${50 - 50 * wide * 40 / 69.23}) scale(${wide * 100 / 69.23})"><path fill="#1e0d0b" d="${n <= 32 ? WHOLE : CUT}"/></g></svg>`);
    pictures.push(await page.screenshot({ omitBackground: true }));
  }
  await browser.close();
  const head = Buffer.alloc(6 + 16 * sizes.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(sizes.length, 4);
  let at = head.length;
  sizes.forEach((n, i) => {
    const o = 6 + 16 * i;
    head.writeUInt8(n % 256, o); head.writeUInt8(n % 256, o + 1);
    head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6);
    head.writeUInt32LE(pictures[i].length, o + 8); head.writeUInt32LE(at, o + 12);
    at += pictures[i].length;
  });
  fs.writeFileSync(path.join(__dirname, 'hyped.ico'), Buffer.concat([head, ...pictures]));
})();
