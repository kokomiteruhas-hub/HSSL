// Menjalankan alur Tutorial (documentation/guide/13-tutorial.md) di UI nyata dengan browser, memakai nama menu/tombol persis seperti di panduan.
// Pakai: node tools/guide_flow_test.js [http://127.0.0.1:8787]   (hsl-server baru dengan --ui desktop/ui, tanpa dunia)
const { chromium } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const assert = require('assert');
(async () => {
  const base = process.argv[2] || 'http://127.0.0.1:8787';
  const browser = await chromium.launch();
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage();
  const errors = [], dialogs = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('dialog', d => { dialogs.push(d.message()); void d.accept(); });
  await page.goto(base);
  const nav = async name => { await page.locator('#nav button', { hasText: new RegExp('^' + name.replace(/[&]/g, '\\&') + '$') }).click(); await page.waitForTimeout(500); };
  const btn = name => page.getByRole('button', { name, exact: true });
  const clock = () => page.locator('#clock').textContent();
  const step = (m) => console.log('ok:', m);
  const settle = () => page.waitForTimeout(400);
  const waitClock = (re) => page.waitForFunction(r => new RegExp(r).test(document.getElementById('clock').textContent), re.source, { timeout: 90000 });

  assert.match(await clock(), /belum ada dunia/); step('jam awal "belum ada dunia"');
  // semua menu yang dijanjikan panduan ada, urutan sama, Help terakhir
  const menus = (await page.locator('#nav button').allTextContents());
  const expected = ['Dashboard', 'Simulation Control', 'Life Monitor', 'NPC Database', 'Relationship Explorer', 'Social Media', 'Event History', 'Engine Inspector', 'Engine Progress', 'Player', 'Society', 'Narrative Lab', 'Evaluation & SDK', 'Project', 'NPC Editor', 'Scenarios & Seeds', 'Logs', 'World Configuration', 'Help'];
  assert.deepStrictEqual(menus, expected); step('daftar menu sesuai panduan (19 menu, Help terakhir)');
  await nav('Dashboard'); assert(await btn('Buat 100 NPC').count() === 1, 'tombol "Buat 100 NPC" tidak ada'); step('kartu "Belum ada dunia" dengan tombol "Buat 100 NPC"');

  // 1. World Configuration -> Populasi 50 -> Buat dunia
  await nav('World Configuration');
  assert.strictEqual(await page.locator('#cfg-population').inputValue(), '100'); assert.strictEqual(await page.locator('#cfg-seed').inputValue(), '1');
  assert.strictEqual(await page.locator('#cfg-year_days').inputValue(), '360'); assert.strictEqual(await page.locator('#cfg-employment_rate').inputValue(), '0.75');
  step('nilai bawaan: seed 1, populasi 100, tingkat kerja 0.75, hari per tahun 360');
  await page.locator('#cfg-population').fill('50'); await btn('Buat dunia').click(); await waitClock(/50 NPC/);
  assert.match(await clock(), /H0 00:00 · 50 NPC · seed 1 · jeda/, await clock()); step('1. jam: ' + await clock());

  // 2. +30 hari
  await nav('Simulation Control'); await btn('+30 hari').click(); await waitClock(/H30 00:00/);
  assert.match(await clock(), /H30 00:00/, await clock());
  await nav('Dashboard'); await page.getByText('Siklus hidup nonaktif').waitFor();
  assert.match(await page.locator('main').textContent(), /Harian \(10 terakhir\)/); step('2. H30 00:00; Dashboard menampilkan "Siklus hidup nonaktif" dan "Harian (10 terakhir)"');

  // 3. NPC Database -> Life Monitor -> Relationship Explorer -> Engine Inspector
  await nav('NPC Database'); await page.locator('main table tbody tr').first().click(); await settle();
  const lm = await page.locator('main').textContent();
  for (const t of ['Kebutuhan', 'Emosi', 'Memori episodik (terkuat)', 'Pengetahuan']) assert(lm.includes(t), 'Life Monitor tanpa ' + t);
  await nav('Relationship Explorer'); await page.locator('main svg[aria-label="Graf relasi"]').waitFor();
  const rows = page.locator('main table tbody tr'); assert(await rows.count() > 0, 'tabel ikatan kosong'); await rows.first().click(); await settle();
  assert.match(await page.locator('main').textContent(), /dimensi dan riwayat/);
  await nav('Engine Inspector'); assert.match(await page.locator('main').textContent(), /Kepribadian \(Big Five\)/); step('3. Life Monitor, Relationship Explorer (graf + rincian), Engine Inspector');

  // 4. Engine Progress
  await nav('Engine Progress'); const ep = await page.locator('main').textContent();
  for (const t of ['Love Engine', 'Moral Engine', 'Random Event Engine', 'NPC Engine']) assert(ep.includes(t), 'Engine Progress tanpa ' + t); step('4. Engine Progress');

  // 5. Player: buat + otomatis
  await nav('Player'); assert.match(await page.locator('main').textContent(), /Belum ada pemain/);
  await btn('Buat').click(); await settle();
  assert.match(await page.locator('main').textContent(), /Pemain otomatis/);
  await page.locator('#auto-btn').click(); await settle();
  assert.match(await page.locator('#auto-btn').textContent(), /Pemain otomatis: AKTIF \(klik untuk mematikan\)/);
  await page.getByRole('button', { name: 'Jalankan 5 langkah sekali' }).click(); await page.waitForTimeout(1500);
  assert.match(await page.locator('main').textContent(), /Laporan kegiatan pemain \(otomatis berjalan\)/);
  await page.locator('#auto-btn').click(); await settle();
  assert.match(await page.locator('#auto-btn').textContent(), /Nyalakan pemain otomatis/); step('5. pemain dibuat, otomatis AKTIF lalu dimatikan, laporan tampil');
  await nav('Simulation Control'); await btn('Jeda').click(); await settle();

  // 6. kendali manual: lokasi NPC -> Pindah -> target -> chat
  await nav('NPC Database'); const first = page.locator('main table tbody tr').first(); await first.click(); await settle();
  const loc = (await page.locator('.stats section', { hasText: 'Lokasi' }).first().locator('b').textContent()).trim();
  await nav('Player');
  await page.locator('summary', { hasText: 'Kendali manual (tindakan dan kotak masuk)' }).click();
  await page.locator('#pl-loc').fill(loc); await btn('Pindah').click(); await settle();
  await page.locator('summary', { hasText: 'Kendali manual' }).evaluate(el => { el.parentElement.open = true; });
  const opts = await page.locator('#pl-target option').allTextContents(); console.log('   target di', loc, ':', opts.slice(0, 3).join(' | '));
  assert(opts.length >= 1, 'kotak Target kosong');
  if (!/tidak ada NPC/.test(opts[0])) { await btn('chat').click(); await settle(); assert.match(await page.locator('main').textContent(), /chat .* → (accepted|neutral|rejected)/); step('6. chat → hasil di Riwayat tindakan'); }
  else step('6. (NPC pertama sedang tidur/di luar lokasi: kotak Target menampilkan pesan yang dijelaskan panduan)');
  for (const a of ['chat', 'gift', 'help', 'comfort', 'insult', 'steal', 'flirt', 'date', 'propose', 'marry', 'breakup']) assert(await btn(a).count() === 1, 'tombol tindakan ' + a);
  step('11 tombol tindakan sesuai tabel panduan');

  // 7. siklus hidup + politik, 4 x +30 hari, Society
  await nav('World Configuration');
  await page.locator('#cfg-population').fill('60'); await page.locator('#cfg-lifecycle').check(); await page.locator('#cfg-politics').check(); await page.locator('#cfg-year_days').fill('60');
  await btn('Buat dunia').click(); await waitClock(/60 NPC/);
  assert(dialogs.some(d => d.includes('Ganti dunia saat ini? Perubahan yang belum disimpan hilang.')), 'dialog konfirmasi: ' + dialogs.join(' / '));
  await nav('Simulation Control'); for (let i = 1; i <= 4; i++) { await btn('+30 hari').click(); await waitClock(new RegExp('H' + (30 * i) + ' 00:00')); }
  assert.match(await clock(), /H120 00:00 · 60 NPC/, await clock());
  await nav('Society'); const so = await page.locator('main').textContent(); for (const t of ['Demografi', 'Kepala desa', 'Fase', 'Pemilu berikutnya (hari)', 'Kebijakan berlaku', 'Norma masyarakat']) assert(so.includes(t), 'Society tanpa ' + t); step('7. 120 hari, Society: Demografi, Kepala desa, Fase, Pemilu berikutnya, Kebijakan, Norma');

  // 8. uji determinisme
  await nav('Scenarios & Seeds'); assert.strictEqual(await page.locator('#sd-hours').inputValue(), '240');
  await btn('Uji').click(); await page.getByText(/IDENTIK|BERBEDA/).waitFor({ timeout: 60000 });
  const sd = await page.locator('main').textContent(); assert.match(sd, /IDENTIK · seed 1 · 60 NPC · 240 jam/); step('8. ' + sd.match(/IDENTIK[^\n]*?jam/)[0]);

  // 9. periksa integritas, simpan, muat
  await nav('Simulation Control'); await btn('Periksa integritas').click(); await page.getByText(/LOLOS: \d+ pemeriksaan, 0 masalah/).waitFor();
  await page.getByLabel('Nama slot').fill('tutorial'); await btn('Simpan').click(); await settle();
  assert(dialogs.some(d => /^Tersimpan: \d+ berkas ditulis, \d+ tidak berubah$/.test(d)), 'pesan simpan: ' + dialogs.join(' / '));
  await btn('Muat').click(); await settle(); assert.match(await clock(), /H120 00:00/);
  await nav('Project'); assert.match(await page.locator('main').textContent(), /tutorial/); step('9. integritas LOLOS, Simpan, Muat, slot tampil di Project');

  // menu uji lain yang dijelaskan panduan
  await nav('Narrative Lab'); await btn('Muat contoh').click(); await settle(); await btn('Impor').click(); await settle();
  assert.match(await page.locator('main').textContent(), /Terimpor: village/);
  await page.locator('#dl-lst').selectOption({ index: 1 }); await page.locator('#dl-topic').fill('greeting'); await btn('Ucapkan (tanpa catat)').click(); await settle();
  assert.strictEqual(await page.locator('#error').textContent(), ''); step('Narrative Lab: Muat contoh, Impor, Ucapkan');
  await nav('Evaluation & SDK'); await btn('Jalankan').click(); await page.getByText(/\d+ lulus, \d+ gagal/).waitFor(); step('Evaluation & SDK: Jalankan');
  await nav('NPC Editor'); await btn('Terapkan').click(); await settle(); assert(dialogs.includes('Disimpan'), 'NPC Editor "Disimpan": ' + dialogs.slice(-3).join(' / ')); step('NPC Editor: Terapkan → "Disimpan"');
  await nav('Logs'); assert.match(await page.locator('main').textContent(), /Log panggilan API/);

  assert.deepStrictEqual(errors, [], 'galat browser: ' + errors.join('; '));
  await browser.close();
  console.log('ALUR PANDUAN: LOLOS');
})().catch(e => { console.error('ALUR PANDUAN: GAGAL\n', e.message); process.exit(1); });
