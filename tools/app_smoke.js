// Uji GUI aplikasi yang sedang berjalan lewat Chrome DevTools Protocol (WebView2 atau Chromium).
// Pakai: node tools/app_smoke.js [http://127.0.0.1:9222]
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright-core');
const assert = require('assert');
(async () => {
  const endpoint = process.argv[2] || 'http://127.0.0.1:9222';
  let browser;
  for (let i = 0; i < 60 && !browser; i++) {
    try { browser = await chromium.connectOverCDP(endpoint); } catch { await new Promise(r => setTimeout(r, 500)); }
  }
  assert(browser, 'tidak bisa tersambung ke ' + endpoint);
  // jendela aplikasi bisa muncul sedikit setelah porta debug terbuka
  let page;
  for (let i = 0; i < 60 && !page; i++) {
    page = browser.contexts().flatMap(c => c.pages()).find(p => /^https?:|^tauri:/.test(p.url()));
    if (!page) await new Promise(r => setTimeout(r, 500));
  }
  assert(page, 'halaman aplikasi tidak muncul');
  console.log('halaman:', page.url());
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  // permintaan ikon otomatis dari browser bukan bagian aplikasi
  page.on('console', m => m.type() === 'error' && !m.location().url.endsWith('/favicon.ico') && errors.push(m.text()));
  page.on('dialog', d => d.accept());
  await page.reload();
  const nav = n => page.locator('nav').getByRole('button', { name: n, exact: true }).click();
  await nav('World Configuration');
  await page.getByRole('button', { name: 'Buat dunia' }).click();
  await nav('Simulation Control');
  await page.getByRole('button', { name: '+1 hari' }).click();
  await page.waitForFunction(() => document.getElementById('clock').textContent.startsWith('H1 '), null, { timeout: 60000 });
  await page.getByRole('button', { name: 'Periksa integritas' }).click();
  await page.getByText(/LOLOS|GAGAL/).waitFor();
  assert((await page.getByText(/LOLOS|GAGAL/).textContent()).startsWith('LOLOS'));
  await page.getByRole('button', { name: 'Simpan', exact: true }).click();
  await page.waitForTimeout(1000);
  for (const view of ['Dashboard', 'Life Monitor', 'NPC Database', 'Relationship Explorer', 'Social Media', 'Event History', 'Engine Inspector']) {
    await nav(view);
    await page.waitForFunction(v => document.querySelector('main h2')?.textContent === v, view);
    assert.strictEqual(await page.locator('#error').textContent(), '', view);
  }
  // lebar batang berasal dari atribut style: gagal bila CSP memblokirnya
  await nav('Engine Inspector');
  await page.locator('.bar i').first().waitFor({ state: 'attached' });
  const width = await page.evaluate(() => Math.max(...[...document.querySelectorAll('.bar i')].map(e => e.getBoundingClientRect().width)));
  assert(width > 0, 'batang tidak tergambar (periksa CSP)');
  assert.deepStrictEqual(errors, []);
  console.log('APLIKASI: LOLOS');
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
