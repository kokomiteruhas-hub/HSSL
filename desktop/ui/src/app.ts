// GUI hanya menampilkan data dan mengirim perintah. Tidak ada logika engine di sini.
type Any = any;
interface Window { __TAURI__?: { core: { invoke(cmd: string, args: object): Promise<string> } } }

/** Transport: perintah Tauri di desktop, HTTP lokal saat pengembangan. Kontraknya sama. */
async function api(op: string, args: Record<string, unknown> = {}): Promise<Any> {
  const request = JSON.stringify({ op, ...args });
  const raw = window.__TAURI__
    ? await window.__TAURI__.core.invoke("hsl_call", { request })
    : await (await fetch("/api", { method: "POST", headers: { "Content-Type": "application/json" }, body: request })).text();
  const res = JSON.parse(raw);
  if (!res.ok) throw new Error(res.error);
  return res.result;
}

type Child = Node | string | number | null | undefined | false;
function h(tag: string, attrs: Record<string, Any> = {}, ...kids: (Child | Child[])[]): HTMLElement {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== false) el.setAttribute(k, String(v));
  }
  for (const k of kids.flat()) if (k !== null && k !== undefined && k !== false) el.append(k instanceof Node ? k : String(k));
  return el;
}
const card = (title: string, ...kids: (Child | Child[])[]) => h("section", { class: "card" }, h("h3", {}, title), ...kids);
const table = (head: string[], rows: Child[][], onRow?: (i: number) => void) =>
  h("table", {}, h("thead", {}, h("tr", {}, head.map(t => h("th", {}, t)))),
    h("tbody", {}, rows.map((r, i) => h("tr", onRow ? { class: "click", onclick: () => onRow(i) } : {}, r.map(c => h("td", {}, c))))));
const n2 = (x: number) => x.toFixed(2);
const bar = (x: number) => h("span", {}, h("span", { class: "bar" }, h("i", { style: `width:${Math.round(Math.max(0, Math.min(1, x)) * 100)}%` })), n2(x));
const kv = (o: Record<string, number>) => table(["", ""], Object.entries(o).map(([k, v]) => [k, bar(v)]));
const when = (t: number) => `H${Math.floor(t / 24)} ${String(t % 24).padStart(2, "0")}:00`;
const stat = (label: string, value: Child) => h("section", { class: "card" }, h("span", { class: "mute" }, label), h("b", {}, value));

let view = "Dashboard";
let selected = 1;
let sim: Any = { loaded: false };
let names: Record<string, string> = {};
const who = (id: number | null) => (id === null ? "—" : names[String(id)] ?? `#${id}`);

const person = () => h("select", { "aria-label": "Pilih NPC", onchange: (e: Event) => { selected = Number((e.target as HTMLSelectElement).value); void render(); } },
  Object.entries(names).sort((a, b) => Number(a[0]) - Number(b[0])).map(([id, n]) => h("option", { value: id, selected: Number(id) === selected ? "" : undefined }, `${id}. ${n}`)));

async function command(op: string, args: Record<string, unknown> = {}, note?: (r: Any) => string) {
  try {
    const r = await api(op, args);
    if (note) alert(note(r));
    await refresh(true);
  } catch (e) { fail(e); }
}
function fail(e: unknown) { document.getElementById("error")!.textContent = e instanceof Error ? e.message : String(e); }

const views: Record<string, () => Promise<Child[]>> = {
  async "Dashboard"() {
    const d = await api("dashboard");
    const m = d.metrics;
    return [
      h("div", { class: "stats" }, stat("NPC hidup", d.alive), stat("Ikatan", d.bonds), stat("Memori aktif", d.memories), stat("Memori terlupa", d.forgotten),
        stat("Posting", d.posts), stat("Suasana hati", n2(m.avg_mood)), stat("Kepercayaan", n2(m.avg_trust)), stat("Pengangguran", `${Math.round(m.unemployment * 100)}%`), stat("Indeks harga", n2(m.price_index))),
      h("div", { class: "grid" },
        card("Emosi masyarakat", kv(d.emotions)),
        card("Peristiwa berlangsung", table(["Peristiwa", "Subjek", "Sampai"], d.active_events.map((e: Any) => [e.title, who(e.subject), when(e.end)]))),
        card("Trending 48 jam", table(["Topik", "Posting", "Penulis", "Opini"], d.trending.map((t: Any) => [t.topic, t.posts, t.authors, n2(t.opinion)]))),
        card("Harian (10 terakhir)", table(["Hari", "Mood", "Trust", "Interaksi", "Posting", "Pasangan"], d.history.slice(-10).map((x: Any) => [x.day, n2(x.avg_mood), n2(x.avg_trust), x.interactions, x.posts, x.partners])))),
    ];
  },
  async "Simulation Control"() {
    const slot = h("input", { value: "dunia-1", "aria-label": "Nama slot" }) as HTMLInputElement;
    const speed = h("select", { "aria-label": "Kecepatan" }, [1, 4, 12, 48, 120].map(s => h("option", { value: s, selected: s === 12 ? "" : undefined }, `${s} jam/detik`))) as HTMLSelectElement;
    const report = h("div");
    const check = async () => {
      const r = await api("integrity");
      report.replaceChildren(card("Simulation Integrity Checker", h("p", { class: r.ok ? "good" : "bad" }, r.ok ? `LOLOS: ${r.checked} pemeriksaan, 0 masalah` : `GAGAL: ${r.issues.length} masalah`), table(["Kode", "Pesan"], r.issues.map((i: Any) => [i.code, i.message]))));
    };
    return [
      card("Waktu",
        h("div", { class: "row" }, speed, h("button", { class: "primary", onclick: () => command("run", { speed: Number(speed.value) }) }, "Jalankan"), h("button", { onclick: () => command("pause") }, "Jeda"),
          h("button", { onclick: () => command("step", { hours: 1 }) }, "+1 jam"), h("button", { onclick: () => command("step", { hours: 24 }) }, "+1 hari"), h("button", { onclick: () => command("step", { hours: 720 }) }, "+30 hari"),
          h("button", { onclick: () => confirm("Ulang dunia dari seed yang sama?") && command("reset") }, "Reset"))),
      card("Simpan dan muat", h("div", { class: "row" }, slot, h("button", { onclick: () => command("save", { slot: slot.value }, r => `Tersimpan: ${r.written} berkas ditulis, ${r.unchanged} tidak berubah`) }, "Simpan"),
        h("button", { onclick: () => command("load", { slot: slot.value }) }, "Muat"), h("button", { onclick: () => check().catch(fail) }, "Periksa integritas"))),
      report,
    ];
  },
  async "Life Monitor"() {
    const d = await api("npc", { id: selected });
    const s = d.summary, m = d.mind;
    const memories = m.memories.map((x: Any, i: number) => ({ ...x, r: d.retention[i] })).sort((a: Any, b: Any) => b.r - a.r).slice(0, 25);
    const acts = await api("activities", { limit: 30 });
    return [
      h("div", { class: "row" }, person()),
      h("div", { class: "stats" }, stat("Usia", s.age), stat("Aktivitas", s.activity), stat("Lokasi", s.location), stat("Uang", s.money), stat("Pekerjaan", s.job ?? "tidak bekerja"), stat("Pasangan", s.partner ?? "—"), stat("Kesehatan", n2(d.health))),
      h("div", { class: "grid" },
        card("Kebutuhan", kv(m.needs)), card("Emosi", kv(m.emotions)),
        card("Keluarga dan kelompok", table(["Nama", "Relasi"], d.kin.map((k: Any) => [k.name, k.relation])), h("p", { class: "mute" }, d.groups.join(", ") || "tidak ikut kelompok")),
        card("Tujuan dan sikap", table(["Tujuan", "Prioritas"], m.goals.map((g: Any) => [g.kind, bar(g.priority)])), table(["Topik", "Sikap"], Object.entries(m.beliefs as Record<string, number>).map(([k, v]) => [k, n2(v)])))),
      card("Memori episodik (terkuat)", table(["Kapan", "Jenis", "Tentang", "Valensi", "Retensi"], memories.map((x: Any) => [when(x.tick), x.kind, who(x.about), n2(x.valence), bar(x.r)]))),
      card("Pengetahuan", table(["Topik", "Tentang", "Sumber", "Dari", "Keyakinan"], Object.values<Any>(m.knowledge).slice(0, 30).map(f => [f.topic, who(f.about), f.source, who(f.from), bar(f.confidence)]))),
      card("Riwayat NPC ini", table(["Kapan", "Kejadian"], d.recent.map((a: Any) => [when(a.tick), a.text]))),
      card("Kehidupan masyarakat terkini", table(["Kapan", "Kejadian", "Sumber"], acts.map((a: Any) => [when(a.tick), a.text, `${a.source.kind} #${a.source.id}`]))),
    ];
  },
  async "NPC Database"() {
    const all = await api("npcs");
    const body = h("div");
    const q = h("input", { placeholder: "cari nama, pekerjaan, lokasi…", "aria-label": "Cari NPC" }) as HTMLInputElement;
    const draw = () => {
      const rows = all.filter((x: Any) => JSON.stringify(x).toLowerCase().includes(q.value.toLowerCase()));
      body.replaceChildren(table(["ID", "Nama", "Usia", "L/P", "Pekerjaan", "Akun", "Pasangan", "Uang", "Mood", "Status"],
        rows.map((x: Any) => [x.id, x.name, x.age, x.gender, x.job ?? "—", x.account ? `@${x.account}` : "tanpa akun", x.partner ?? "—", x.money, n2(x.mood), x.alive ? x.activity : "meninggal"]),
        i => { selected = rows[i].id; view = "Life Monitor"; void render(); }));
    };
    q.addEventListener("input", draw);
    draw();
    return [h("div", { class: "row" }, q), card(`${all.length} NPC terdaftar`, body)];
  },
  async "Relationship Explorer"() {
    const rel = (await api("relationships", { id: selected })).sort((a: Any, b: Any) => b.warmth - a.warmth);
    const detail = h("div");
    const show = (i: number) => {
      const r = rel[i];
      detail.replaceChildren(card(`${who(selected)} → ${r.to_name}: dimensi dan riwayat`,
        kv(Object.fromEntries(["affection", "trust", "attraction", "attachment", "commitment", "jealousy", "resentment", "grief", "familiarity"].map(k => [k, r[k]]))),
        table(["Kapan", "Penyebab", "Asal", "Perubahan"], [...r.history].reverse().map((c: Any) => [when(c.tick), c.cause, c.origin, Object.entries(c.deltas as Record<string, number>).map(([k, v]) => `${k} ${v > 0 ? "+" : ""}${v.toFixed(3)}`).join(", ")]))));
    };
    return [
      h("div", { class: "row" }, person(), h("span", { class: "mute" }, "Hubungan bersifat dua arah terpisah. Klik baris untuk riwayat.")),
      card("Ikatan dari NPC ini", table(["Kepada", "Konteks", "Jenis", "Kehangatan saya", "Kehangatan dia", "Jenis menurut dia"],
        rel.map((r: Any) => [r.to_name, r.kin ? `${r.context} (${r.kin})` : r.context, r.love_type, n2(r.warmth), r.their_warmth === null ? "—" : n2(r.their_warmth), r.their_love_type ?? "—"]), show)),
      detail,
    ];
  },
  async "Social Media"() {
    const [posts, trend] = [await api("feed", { viewer: null, limit: 40 }), await api("trending", { limit: 10 })];
    return [
      card("Trending (dihitung dari aktivitas 48 jam)", table(["Topik", "Skor", "Posting", "Komentar", "Like", "Penulis", "Opini", "Pertumbuhan"], trend.map((t: Any) => [t.topic, t.score, t.posts, t.comments, t.likes, t.authors, n2(t.opinion), t.growth]))),
      card("Feed publik", posts.length ? posts.map((p: Any) => h("p", {}, h("b", {}, `${p.author_name} @${p.handle}`), h("span", { class: "mute" }, ` · ${when(p.tick)}${p.repost_of ? ` · repost #${p.repost_of}` : ""}`), h("br"), p.text, h("br"),
        h("span", { class: "mute" }, `${p.like_count} like · ${p.comments.length} komentar · sumber pengetahuan: ${p.fact_key}`))) : h("p", { class: "mute" }, "Belum ada posting.")),
    ];
  },
  async "Event History"() {
    const ev = await api("events", { limit: 200 });
    return [card("Peristiwa dan penyebabnya", table(["#", "Kapan", "Peristiwa", "Subjek", "Penyebab", "Syarat terpenuhi", "Peluang", "Dampak"], ev.map((e: Any) => [
      e.uid, when(e.start), `${e.title} [${e.category}]`, e.subject_name ?? "dunia", e.cause.kind === "chain" ? `rantai dari #${e.cause.parent}` : "kondisi dunia",
      e.cause.conditions.map((c: Any) => `${c.metric} ${n2(c.actual)} ${c.op} ${c.threshold}`).join("; "), n2(e.cause.probability), e.effects.map((x: Any) => `${x.key} ${x.value}`).join(", ")])))];
  },
  async "Engine Inspector"() {
    const d = await api("inspector", { id: selected });
    const shown = [...d.traces].sort((a: Any, b: Any) => Number(b.target !== null) - Number(a.target !== null) || b.decision - a.decision);
    const traces = shown.map((t: Any) => card(`Keputusan #${t.decision} · ${when(t.tick)} · ${t.action} ${t.target === null ? "" : who(t.target)}`,
      h("h3", {}, "NPC Engine: skor utilitas"),
      table(["Aksi", "Target", "Total", "Komponen"], t.ranked.map((r: Any) => [r.action, who(r.target), n2(r.total), Object.entries(r.parts as Record<string, number>).filter(([, v]) => Math.abs(v) >= 0.005).map(([k, v]) => `${k} ${n2(v)}`).join(" · ")])),
      t.recalled.length ? h("p", {}, "Memori yang diingat: " + t.recalled.map((r: Any) => `${r.kind} (${n2(r.valence)})`).join(", ")) : null,
      t.moral ? h("p", {}, `Moral Engine: skor ${n2(t.moral.score)} (pribadi ${n2(t.moral.personal)}, sosial ${n2(t.moral.social)}, keringanan ${n2(t.moral.situational)}) ${t.moral.conflicts.join("; ")} ${t.moral.justification ? "· pembenaran: " + t.moral.justification : ""}`) : null,
      t.considered.map((c: Any) => h("p", { class: "mute" }, `Dipertimbangkan: ${c.action} ${who(c.target)}, skor moral ${n2(c.verdict.score)}. ${c.verdict.conflicts.join("; ")}`)),
      h("ul", {}, t.changes.map((c: string) => h("li", {}, c.replace(/(\d+)→(\d+)/, (_m, a, b) => `${who(Number(a))}→${who(Number(b))}`))))));
    return [h("div", { class: "row" }, person()), h("div", { class: "grid" }, card("Kepribadian (Big Five)", kv(d.personality)), card("Nilai moral", kv(d.values)), card("Nilai aksi yang dipelajari", table(["Aksi", "Nilai"], Object.entries(d.learned as Record<string, number>).map(([k, v]) => [k, n2(v)])))), ...traces];
  },
  async "World Configuration"() {
    const cfg = sim.loaded ? await api("config") : await api("default_config");
    const field = (label: string, key: string, step = "1") => h("label", {}, `${label} `, h("input", { type: "number", step, value: cfg[key], id: `cfg-${key}` }));
    const adv = h("textarea", { "aria-label": "Norma dan event (JSON)" }, JSON.stringify({ norms: cfg.norms, events: cfg.events }, null, 2)) as HTMLTextAreaElement;
    const create = () => {
      try {
        const config: Record<string, unknown> = JSON.parse(adv.value);
        for (const k of ["seed", "population", "employment_rate", "social_media_rate", "start_rainfall"]) config[k] = Number((document.getElementById(`cfg-${k}`) as HTMLInputElement).value);
        if (!sim.loaded || confirm("Ganti dunia saat ini? Perubahan yang belum disimpan hilang.")) void command("create", { config });
      } catch (e) { fail(e); }
    };
    return [
      card("Parameter dunia", h("div", { class: "row" }, field("Seed", "seed"), field("Populasi", "population"), field("Tingkat kerja", "employment_rate", "0.05"), field("Pemakai medsos", "social_media_rate", "0.05"), field("Curah hujan awal", "start_rainfall", "0.05"))),
      card("Lanjutan: norma sosial dan definisi event (events kosong = bawaan)", adv),
      h("button", { class: "primary", onclick: create }, "Buat dunia"),
    ];
  },
};

let rendering = 0;
async function render() {
  const mine = ++rendering;
  document.getElementById("nav")!.replaceChildren(...Object.keys(views).map(v => h("button", { class: v === view ? "on" : "", onclick: () => { view = v; void render(); } }, v)));
  const shown = !sim.loaded && view !== "World Configuration" ? null : view;
  try {
    const body = shown ? await views[shown]() : [card("Belum ada dunia", h("p", {}, "Buat dunia di World Configuration, atau muat slot."), h("button", { class: "primary", onclick: () => command("create", { config: { population: 100, seed: 1 } }) }, "Buat 100 NPC"))];
    if (mine !== rendering) return;
    document.getElementById("main")!.replaceChildren(h("h2", {}, view), ...body.filter((x): x is Node | string => !!x).map(x => (x instanceof Node ? x : String(x))));
    document.getElementById("error")!.textContent = "";
  } catch (e) { fail(e); }
}

async function refresh(redraw: boolean) {
  sim = await api("status");
  if (sim.loaded) names = await api("names");
  if (!names[String(selected)]) selected = 1;
  document.getElementById("clock")!.textContent = sim.loaded ? `${when(sim.tick)} · ${sim.population} NPC · seed ${sim.seed} · ${sim.running ? "berjalan" : "jeda"}` : "belum ada dunia";
  if (redraw) await render();
}

void refresh(true).catch(fail);
// Hanya menyegarkan tampilan; jam simulasi berjalan di host.
setInterval(() => {
  const editing = ["INPUT", "SELECT", "TEXTAREA"].includes(document.activeElement?.tagName ?? "");
  if (sim.running) void refresh(!editing && !["World Configuration", "Simulation Control"].includes(view)).catch(fail);
}, 1500);

