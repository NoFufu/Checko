// TuuDoo Bildschirm-Simulation: macht Screenshots aller Hauptseiten auf einem
// simulierten iPhone und am PC, hell und dunkel, Privat und Arbeit.
// So fallen Layoutfehler vor dem Merge auf. Keine Bewertung, nur Bilder + Überbreiten-Check.
//
// Usage:  (cd crates/web && trunk build)  dann  npm run screens
// Env:    SCREENS_DIST (default crates/web/dist), SCREENS_OUT (default screens/)
//         SCREENS_BASE (default CHECKUP_BASE oder ""; "/Checko" für den Pages-Build)
//         SCREENS_ENGINE=webkit nutzt Safari-WebKit (wenn installiert: npx playwright install webkit)
// Nur Test-Werkzeug – die App selbst bleibt 100 % Rust.

import { chromium, webkit, devices } from 'playwright';
import { createServer } from 'node:http';
import { readFile, mkdir, rm, stat } from 'node:fs/promises';
import { join, extname, resolve } from 'node:path';

const ROOT = resolve(new URL('..', import.meta.url).pathname);
const DIST = resolve(ROOT, process.env.SCREENS_DIST || 'crates/web/dist');
const OUT = resolve(ROOT, process.env.SCREENS_OUT || 'screens');
const ENGINE = process.env.SCREENS_ENGINE === 'webkit' ? webkit : chromium;
const PORT = 8098;
const BASE = (process.env.SCREENS_BASE || process.env.CHECKUP_BASE || '').replace(/\/$/, '');
const ORIGIN = `http://127.0.0.1:${PORT}`;
const APP = `${ORIGIN}${BASE}/`;
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.css': 'text/css', '.webp': 'image/webp', '.png': 'image/png', '.svg': 'image/svg+xml', '.json': 'application/json', '.webmanifest': 'application/manifest+json' };

function serve() {
  const server = createServer(async (req, res) => {
    let path = decodeURIComponent(new URL(req.url, ORIGIN).pathname);
    if (BASE && path.startsWith(BASE)) path = path.slice(BASE.length) || '/';
    let file = join(DIST, path);
    try { if (!file.startsWith(DIST) || !(await stat(file)).isFile()) throw 0; } catch { file = join(DIST, 'index.html'); }
    res.writeHead(200, { 'content-type': TYPES[extname(file)] || 'application/octet-stream' });
    res.end(await readFile(file));
  });
  return new Promise((ok) => server.listen(PORT, '127.0.0.1', () => ok(server)));
}

const DEVICES = {
  iphone: { ...devices['iPhone 15'] },
  'iphone-se': { ...devices['iPhone SE'] },
  pc: { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 },
};
const ROUTES = [['', 'heute'], ['aufgaben', 'aufgaben'], ['kalender', 'kalender'], ['notizen', 'notizen'], ['einkauf', 'einkauf']];

async function seed(page) {
  const add = async (text) => {
    await page.keyboard.press('Control+k');
    await page.locator('.dialog input[aria-label="Neue Aufgabe"]').fill(text);
    await page.keyboard.press('Enter');
    await page.waitForTimeout(250);
  };
  await add('Glühweintour übermorgen #Freizeit');
  await add('Zahnarzt morgen 14:00 #Gesundheit !1');
  await add('Paket zurückschicken heute #Sonstiges');
  await add('Steuer machen nächste Woche #Finanzen');
}

async function main() {
  await rm(OUT, { recursive: true, force: true });
  await mkdir(OUT, { recursive: true });
  const server = await serve();
  const browser = await ENGINE.launch();
  const problems = [];
  try {
    // Daten einmal am PC anlegen, dann überall gleich verwenden
    const base = await browser.newContext({ ...DEVICES.pc, locale: 'de-DE', timezoneId: 'Europe/Berlin' });
    const bp = await base.newPage();
    await bp.goto(APP); await bp.waitForSelector('.app-shell');
    await seed(bp);
    const state = await base.storageState();
    await base.close();

    for (const [dev, opts] of Object.entries(DEVICES)) {
      for (const scheme of ['light', 'dark']) {
        const ctx = await browser.newContext({ ...opts, locale: 'de-DE', timezoneId: 'Europe/Berlin', colorScheme: scheme, storageState: state });
        const page = await ctx.newPage();
        await page.goto(APP); await page.waitForSelector('.app-shell');
        await page.evaluate((s) => document.documentElement.setAttribute('data-theme', s), scheme);
        for (const space of ['Privat', 'Arbeit']) {
          const sw = page.locator('.space-switch button:visible', { hasText: space }).first();
          if (await sw.count()) { await sw.click(); await page.waitForTimeout(200); }
          for (const [route, name] of ROUTES) {
            await page.goto(`${APP}${route}`); await page.waitForSelector('.app-shell');
            await page.evaluate((s) => document.documentElement.setAttribute('data-theme', s), scheme);
            await page.waitForTimeout(450);
            for (let i = 0; i < 3 && (await page.locator('.celebration-card button').count()); i++) { await page.locator('.celebration-card button').first().click().catch(() => {}); await page.waitForTimeout(250); }
            const over = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
            if (over > 1) problems.push(`${dev}/${scheme}/${space}/${name}: ${over}px zu breit`);
            await page.screenshot({ path: join(OUT, `${dev}-${scheme}-${space.toLowerCase()}-${name}.png`) });
            // Handy: auch ganz unten ansehen (Tab-Leiste und +-Knopf dürfen nichts verdecken)
            if (dev !== 'pc' && name === 'heute') {
              await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
              await page.waitForTimeout(200);
              await page.screenshot({ path: join(OUT, `${dev}-${scheme}-${space.toLowerCase()}-${name}-unten.png`) });
            }
          }
        }
        await ctx.close();
      }
    }
  } finally { await browser.close(); server.close(); }
  console.log(`Screenshots in ${OUT}`);
  if (problems.length) { console.log('Überbreite:\n  ' + problems.join('\n  ')); process.exitCode = 1; }
}
main().catch((e) => { console.error(e); process.exit(1); });
