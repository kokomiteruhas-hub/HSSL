// Uji Help Center terhadap hsl-server: navigasi, pencarian, tautan, versi, dan akses OFFLINE (semua permintaan non-lokal diblokir).
// Pakai: node tools/help_gui_test.js [http://127.0.0.1:8787] [folder-tangkapan]
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const assert = require('assert');
(async () => {
  const base = process.argv[2] || 'http://127.0.0.1:8787', shots = process.argv[3];
  const browser = await chromium.launch();
  const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
  const external = [];
  await ctx.route('**/*', route => { const u = new URL(route.request().url()); if (u.hostname === '127.0.0.1' || u.hostname === 'localhost') return route.continue(); external.push(u.href); return route.abort(); });
  const page = await ctx.newPage();
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => m.type() === 'error' && !m.location().url.endsWith('/favicon.ico') && errors.push(m.text()));
  await page.goto(base);
  await page.locator('#help-btn').click();
  await page.locator('.help-toc button').first().waitFor();
  const tocCount = await page.locator('.help-toc button').count();
  assert(tocCount >= 30, 'daftar isi kurang: ' + tocCount);
  const versionLine = await page.locator('.row .mute').first().textContent();
  assert(/Versi dokumentasi 0\.1\.0/.test(versionLine) && /sesuai dengan runtime/.test(versionLine) && /offline/.test(versionLine), 'info versi: ' + versionLine);
  if (shots) await page.screenshot({ path: `${shots}/help-home.png` });
  // buka setiap halaman: harus punya judul dan isi, tanpa galat
  const titles = await page.locator('.help-toc button').allTextContents();
  for (let i = 0; i < tocCount; i++) {
    await page.locator('.help-toc button').nth(i).click();
    await page.locator('.help-main .md').waitFor();
    const text = await page.locator('.help-main .md').textContent();
    assert(text.length > 300, `halaman "${titles[i]}" kosong/pendek`);
    assert.strictEqual(await page.locator('#error').textContent(), '', 'galat tampil di ' + titles[i]);
  }
  // pencarian
  await page.locator('#help-q').fill('player_auto');
  await page.locator('.hit').first().waitFor();
  const hits = await page.locator('.hit').allTextContents();
  assert(hits.some(t => /API Reference/.test(t)), 'pencarian player_auto tidak menemukan API Reference');
  await page.locator('.hit a').first().click();
  await page.locator('.help-main .md').waitFor();
  await page.locator('#help-q').fill('');
  await page.locator('#help-q').fill('zzzqqqxx');
  assert(/Tidak ada topik/.test(await page.locator('.help-main').textContent()), 'pencarian kosong tidak dilaporkan');
  await page.locator('#help-q').fill('GDExtension');
  await page.locator('.hit').first().waitFor();
  assert((await page.locator('.hit').count()) >= 2, 'GDExtension harus ditemukan di beberapa halaman');
  if (shots) await page.screenshot({ path: `${shots}/help-search.png` });
  // tautan internal + kembali
  await page.locator('#help-q').fill('');
  await page.locator('.help-toc button', { hasText: 'Mulai di sini' }).click();
  await page.locator('.md a.hl', { hasText: 'Pemasangan' }).first().click();
  await page.waitForFunction(() => document.querySelector('.help-main h2')?.textContent.startsWith('Pemasangan'));
  await page.getByRole('button', { name: '← Kembali' }).click();
  await page.waitForFunction(() => document.querySelector('.help-main h2')?.textContent.startsWith('Mulai'));
  // tabel dan blok kode dirender
  await page.locator('.help-toc button', { hasText: 'Contoh perintah' }).click();
  await page.waitForFunction(() => document.querySelector('.help-main h2')?.textContent.startsWith('Contoh perintah'));
  assert((await page.locator('.codebox').count()) >= 5, 'blok kode tutorial tidak tampil');
  await page.locator('.help-toc button', { hasText: 'API Reference' }).click();
  await page.waitForFunction(() => document.querySelector('.help-main h2')?.textContent.startsWith('API Reference'));
  assert((await page.locator('.md table').count()) >= 5, 'tabel API Reference tidak tampil');
  // F1 dari menu lain
  await page.locator('nav').getByRole('button', { name: 'Dashboard', exact: true }).click();
  await page.keyboard.press('F1');
  await page.locator('.help-toc').waitFor();
  // layar sempit
  await page.setViewportSize({ width: 420, height: 800 });
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 2), 'ada scroll horizontal di layar sempit');
  assert.deepStrictEqual(external, [], 'ada permintaan ke luar: ' + external.join(','));
  assert.deepStrictEqual(errors, [], 'galat konsol: ' + errors.join(' | '));
  console.log(`HELP CENTER LOLOS: ${tocCount} halaman dibuka, pencarian, tautan, F1, offline (0 permintaan luar)`);
  await browser.close();
})().catch(e => { console.error('HELP CENTER GAGAL:', e.message); process.exit(1); });
