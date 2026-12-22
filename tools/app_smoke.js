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
  // ekspor engine mentah lewat aplikasi terpasang: pustaka dan jembatan Godot harus ikut
  const exp = await page.evaluate(async () => {
    const request = JSON.stringify({ op: 'engine_export', name: 'smoke-engine', engines: ['npc', 'love', 'moral', 'events'], source: true, libraries: true });
    const raw = window.__TAURI__ ? await window.__TAURI__.core.invoke('hsl_call', { request })
      : await (await fetch('/api', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: request })).text();
    return JSON.parse(raw);
  });
  assert(exp.ok, 'engine_export gagal: ' + JSON.stringify(exp));
  const fs = require('fs'), path = require('path');
  const listing = d => fs.existsSync(d) ? fs.readdirSync(d).sort() : ['(folder tidak ada)'];
  const lib = listing(path.join(exp.result.dir, 'lib')), bin = listing(path.join(exp.result.dir, 'godot_project', 'bin'));
  console.log('ekspor engine:', exp.result.dir, 'pustaka=' + exp.result.libraries, 'peringatan=' + JSON.stringify(exp.result.warnings));
  console.log('lib/:', lib.join(' '), '| godot_project/bin/:', bin.join(' '));
  for (const f of ['hsl_npc.dll', 'hsl_love.dll', 'hsl_moral.dll', 'hsl_events.dll', 'hsl_gdext_engines.dll', 'libhsl_gdext_engines.so']) {
    if (process.platform !== 'win32' && f.endsWith('.dll')) continue;
    if (process.platform === 'win32' && f.endsWith('.so')) continue;
    assert(lib.includes(f), f + ' tidak ada di lib/ hasil ekspor aplikasi');
    assert(bin.includes(f), f + ' tidak ada di godot_project/bin/ hasil ekspor aplikasi');
  }
  assert.deepStrictEqual(exp.result.warnings, []);
  assert.deepStrictEqual(errors, []);
  console.log('APLIKASI: LOLOS');
  await browser.close();
})().catch(e => { console.error(e); process.exit(1); });
