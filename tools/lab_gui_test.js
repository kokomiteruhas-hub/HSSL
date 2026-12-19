// Uji GUI Lab (Tahap 7) terhadap hsl-server. Pakai: node tools/lab_gui_test.js [http://127.0.0.1:8787] [folder-tangkapan]
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const assert = require('assert');
(async () => {
  const base = process.argv[2] || 'http://127.0.0.1:8787', shots = process.argv[3];
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => m.type() === 'error' && !m.location().url.endsWith('/favicon.ico') && errors.push(m.text()));
  page.on('dialog', d => d.accept());
  const shot = async n => shots && page.screenshot({ path: `${shots}/${n}.png` });
  const nav = n => page.locator('nav').getByRole('button', { name: n, exact: true }).click();
  const noError = async () => assert.strictEqual(await page.locator('#error').textContent(), '', 'galat tampil');
  await page.goto(base);
  await nav('World Configuration');
  await page.locator('#cfg-lifecycle').check();
  await page.locator('#cfg-politics').check();
  await page.locator('#cfg-population').fill('60');
  await page.getByRole('button', { name: 'Buat dunia' }).click();
  await page.waitForFunction(() => document.getElementById('clock').textContent.includes('60 NPC'));
  // lompat 100 hari lewat API agar ada ikatan dan pemilu
  await page.evaluate(async () => { await fetch('/api', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ op: 'step', hours: 2412 }) }); });
  await nav('Relationship Explorer');
  await page.locator('svg[aria-label="Graf relasi"] circle').first().waitFor();
  const nodes = await page.locator('svg[aria-label="Graf relasi"] g[role=button]').count();
  assert(nodes >= 2, 'graf kosong');
  await shot('graph');
  const before = await page.locator('select[aria-label="Pilih NPC"]').inputValue();
  await page.locator('svg[aria-label="Graf relasi"] g[role=button]').nth(1).click();
  await page.waitForFunction(b => document.querySelector('select[aria-label="Pilih NPC"]').value !== b, before);
  await page.locator('select[aria-label="Kedalaman graf"]').selectOption('2');
  await noError();
  // Player
  await nav('Player');
  await page.getByRole('button', { name: 'Buat', exact: true }).click();
  await page.getByText('Kotak masuk').waitFor();
  let tgt = await page.locator('#pl-target').inputValue();
  for (const loc of ['pasar', 'warkop', 'taman']) {
    if (tgt) break;
    await page.locator('#pl-loc').fill(loc);
    await page.getByRole('button', { name: 'Pindah' }).click();
    await page.waitForTimeout(500);
    tgt = await page.locator('#pl-target').inputValue();
  }
  if (tgt) { await page.getByRole('button', { name: 'chat', exact: true }).click(); await noError(); }
  else console.log('catatan: tidak ada NPC di lokasi pemain; tindakan tidak diuji');
  await page.getByText('Riwayat tindakan').waitFor();
  await shot('player');
  await noError();
  // Society
  await nav('Society');
  await page.getByText('Demografi').waitFor();
  await page.getByText('Kepala desa').waitFor();
  await shot('society');
  await noError();
  // Narrative
  await nav('Narrative Lab');
  await page.getByRole('button', { name: 'Muat contoh' }).click();
  await page.waitForFunction(() => document.querySelector('textarea').value.includes('greet_spouse'));
  await page.getByRole('button', { name: 'Impor' }).click();
  await page.getByText('Terimpor: village').waitFor();
  await page.getByRole('button', { name: 'Ucapkan (tanpa catat)' }).click();
  await page.locator('pre.json').waitFor();
  assert((await page.locator('pre.json').textContent()).includes('"text"'));
  await page.getByRole('button', { name: 'Uji cakupan' }).click();
  await page.waitForFunction(() => document.querySelector('pre.json').textContent.includes('no_line_rate'));
  await shot('narrative');
  await noError();
  // Evaluasi & SDK
  await nav('Evaluation & SDK');
  await page.getByRole('button', { name: 'Jalankan' }).click();
  await page.getByText('LULUS').first().waitFor();
  assert.strictEqual(await page.getByText('GAGAL', { exact: true }).count(), 0);
  await shot('eval');
  await noError();
  assert.deepStrictEqual(errors, [], errors.join('\n'));
  await browser.close();
  console.log('GUI LAB LOLOS');
})().catch(e => { console.error('GAGAL:', e.message); process.exit(1); });
