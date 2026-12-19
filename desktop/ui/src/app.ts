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
let graphDepth = 1;
let playerSel: number | null = null;
let dlgLib = "";
let dlgOut: Node | null = null;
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


const SVGNS = "http://www.w3.org/2000/svg";
function svg(tag: string, attrs: Record<string, Any> = {}, ...kids: (Node | string)[]): SVGElement {
  const el = document.createElementNS(SVGNS, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
  el.append(...kids);
  return el;
}
/** Graf relasi: tata letak cincin dihitung di sini (hanya tampilan); data sisi/simpul dari op `graph`. */
function graphSvg(g: Any): Node {
  const W = 760, H = 520, cx = W / 2, cy = H / 2;
  const pos = new Map<number, [number, number]>();
  const center = g.nodes.find((n: Any) => n.center);
  pos.set(center.id, [cx, cy]);
  const others = g.nodes.filter((n: Any) => !n.center);
  const near = new Set(g.edges.filter((e: Any) => e.a === center.id || e.b === center.id).map((e: Any) => (e.a === center.id ? e.b : e.a)));
  const rings = [others.filter((n: Any) => near.has(n.id)), others.filter((n: Any) => !near.has(n.id))];
  rings.forEach((ring: Any[], r: number) => ring.forEach((n, i) => {
    const a = (2 * Math.PI * i) / Math.max(1, ring.length) + r * 0.3, rad = r === 0 ? 150 : 230;
    pos.set(n.id, [cx + rad * Math.cos(a) * (W / H) * 0.9, cy + rad * Math.sin(a)]);
  }));
  const palette: Record<string, string> = { spouse: "#c11574", partner: "#c11574", family: "#067647", friend: "#2457c5" };
  const color = (e: Any): string => (e.resentment > 0.4 ? "#b42318" : palette[e.context as string] ?? "#98a2b3");
  const root = svg("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Graf relasi", style: "width:100%;max-height:560px" });
  for (const e of g.edges) {
    const [a, b] = [pos.get(e.a), pos.get(e.b)];
    if (!a || !b) continue;
    const w = Math.max(e.warmth_ab ?? 0, e.warmth_ba ?? 0, e.resentment);
    // hindari "bola benang": sisi antar-tetangga hanya digambar bila bermakna
    if (e.a !== center.id && e.b !== center.id && e.context === "acquaintance" && !e.kin && w < 0.3) continue;
    const line = svg("line", { x1: a[0], y1: a[1], x2: b[0], y2: b[1], stroke: color(e), "stroke-width": 1 + 5 * Math.max(0, Math.min(1, w)), opacity: 0.35 + 0.5 * Math.min(1, w) });
    line.append(svg("title", {}, `${who(e.a)} ↔ ${who(e.b)}: ${e.context}${e.kin ? ` (${e.kin})` : ""}; hangat ${(e.warmth_ab ?? 0).toFixed(2)} / ${(e.warmth_ba ?? 0).toFixed(2)}; dendam ${e.resentment.toFixed(2)}`));
    root.append(line);
  }
  for (const n of g.nodes) {
    const [x, y] = pos.get(n.id)!;
    const grp = svg("g", { style: "cursor:pointer", tabindex: "0", role: "button", "aria-label": `Pusatkan pada ${n.name}` });
    grp.append(svg("circle", { cx: x, cy: y, r: n.center ? 14 : 9, fill: n.player ? "#f79009" : n.center ? "#2457c5" : "#fff", stroke: "#1c2330", "stroke-width": 1.5 }),
      svg("text", { x, y: y + (n.center ? 28 : 22), "text-anchor": "middle", "font-size": 11, fill: "currentColor" }, n.name));
    grp.append(svg("title", {}, `${n.name}, ${n.age ?? "?"} th`));
    const go = () => { if (!n.player) { selected = n.id; void render(); } };
    grp.addEventListener("click", go);
    grp.addEventListener("keydown", (ev: Event) => { if ((ev as KeyboardEvent).key === "Enter") go(); });
    root.append(grp);
  }
  const legend = h("p", { class: "mute" }, "Warna garis: merah = dendam > 0,4; ungu = pasangan; hijau = keluarga; biru = teman; abu = kenalan. Tebal garis = kehangatan terbesar dua arah. Sisi lemah antar-tetangga disembunyikan agar graf terbaca (angka dalam judul = semua hubungan). Jingga = pemain.");
  return h("div", {}, root, legend);
}
const kv0 = (o: Record<string, Child>) => table(["", ""], Object.entries(o).map(([k, v]) => [k, v]));
const pre = (x: unknown) => h("pre", { class: "json" }, JSON.stringify(x, null, 2));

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
    const g = await api("graph", { id: selected, depth: graphDepth, limit: 24 });
    return [
      h("div", { class: "row" }, person(),
        h("label", {}, "Kedalaman ", h("select", { "aria-label": "Kedalaman graf", onchange: (e: Event) => { graphDepth = Number((e.target as HTMLSelectElement).value); void render(); } },
          [1, 2].map(d => h("option", { value: d, selected: d === graphDepth ? "" : undefined }, String(d))))),
        h("span", { class: "mute" }, "Hubungan bersifat dua arah terpisah. Klik simpul untuk memusatkan graf; klik baris untuk riwayat.")),
      card(`Graf relasi (${g.nodes.length} tokoh, ${g.edges.length} hubungan)`, graphSvg(g)),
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
  async "Player"() {
    const list: Any[] = await api("players");
    if (playerSel === null || !list.some(p => p.id === playerSel)) playerSel = list[0]?.id ?? null;
    const f = (id: string, label: string, val: string, type = "text") => h("label", {}, `${label} `, h("input", { id, type, value: val }));
    const val = (id: string) => (document.getElementById(id) as HTMLInputElement).value;
    const createCard = card("Buat pemain", h("div", { class: "row" }, f("pl-name", "Nama", "Pemain"), f("pl-age", "Umur", "25", "number"), f("pl-gender", "Gender (L|P)", "P"), f("pl-attr", "Tertarik pada (L|P|LP)", "L"),
      h("button", { class: "primary", onclick: async () => { try { const r = await api("player_create", { name: val("pl-name"), age: Number(val("pl-age")), gender: val("pl-gender"), attracted_to: val("pl-attr") }); playerSel = r.id; await refresh(true); } catch (e) { fail(e); } } }, "Buat")));
    if (playerSel === null) return [createCard, h("p", { class: "mute" }, "Belum ada pemain.")];
    const pid = playerSel;
    const p = await api("player", { id: pid, limit: 30 });
    const inbox: Any[] = await api("player_inbox", { id: pid, limit: 20 });
    const act = (action: string, target: number, extra: Record<string, unknown> = {}) => command("player_act", { id: pid, action, target, ...extra });
    const here: Any[] = (await api("npcs")).filter((n: Any) => n.alive && n.location === p.location);
    const target = h("select", { id: "pl-target", "aria-label": "Target" }, here.length ? here.map(n => h("option", { value: n.id }, `${n.id}. ${n.name} (${n.activity})`)) : [h("option", { value: "" }, "(tidak ada NPC di lokasi ini)")]) as HTMLSelectElement;
    const actions = ["chat", "gift", "help", "comfort", "insult", "steal", "flirt", "date", "propose", "marry", "breakup"];
    const rep = p.reputation;
    return [
      h("div", { class: "row" }, h("select", { "aria-label": "Pilih pemain", onchange: (e: Event) => { playerSel = Number((e.target as HTMLSelectElement).value); void render(); } }, list.map(x => h("option", { value: x.id, selected: x.id === pid ? "" : undefined }, `${x.id}. ${x.name}`)))),
      h("div", { class: "stats" }, stat("Uang", p.money), stat("Lokasi", p.location), stat("Pasangan", p.partner ?? "—"), stat("Undangan menunggu", p.pending_approaches), stat("Dikenal oleh", `${p.known_by.length} NPC`)),
      card("Tindakan", h("div", { class: "row" }, target, actions.map(a => h("button", { onclick: () => act(a, Number(target.value)) }, a)),
        h("input", { id: "pl-loc", list: "locs", value: p.location, "aria-label": "Lokasi" }), h("datalist", { id: "locs" }, ["taman", "pasar", "warkop"].map(l => h("option", { value: l }))),
        h("button", { onclick: () => command("player_move", { id: pid, location: val("pl-loc") }) }, "Pindah"))),
      card(`Kotak masuk (${inbox.length})`, inbox.length ? table(["#", "Kapan", "NPC", "Jenis", "Status", "Aksi"], inbox.map(a => [a.id, when(a.tick), a.npc_name, a.kind, a.status,
        a.status === "pending" ? h("span", {}, ["accept", "decline"].map(r => h("button", { onclick: () => command("player_respond", { id: pid, approach: a.id, response: r }) }, r))) : (a.response ?? "")])) : h("p", { class: "mute" }, "Kosong.")),
      card("Reputasi di masyarakat (dengan bukti)", pre(rep)),
      card("Ikatan NPC → pemain", table(["NPC", "Konteks", "Jenis", "Kehangatan"], p.bonds.map((b: Any) => [b.from_name, b.context, b.love_type, n2(b.warmth)]))),
      card("Kerabat", p.kin.length ? table(["Nama", "Relasi"], p.kin.map((k: Any) => [k.name, k.relation])) : h("p", { class: "mute" }, "Tidak ada.")),
      card("Riwayat tindakan", table(["Kapan", "Rincian"], p.recent.map((r: Any) => [when(r.tick), JSON.stringify(r)]))),
      createCard,
    ];
  },
  async "Society"() {
    const [pop, pol] = [await api("population"), await api("politics")];
    const out: Child[] = [card("Demografi", pre(pop))];
    if (!pol.enabled) out.push(card("Politik", h("p", { class: "mute" }, "Politik nonaktif. Aktifkan config.politics (dan lifecycle untuk demografi) di World Configuration.")));
    else {
      out.push(h("div", { class: "stats" }, stat("Kepala desa", pol.head?.name ?? "—"), stat("Fase", pol.phase), stat("Pemilu berikutnya (hari)", pol.next_election_day), stat("Pemilu berlangsung", pol.elections)));
      out.push(card("Kebijakan berlaku", kv(Object.fromEntries(Object.entries(pol.policy as Record<string, number>)))), card("Norma masyarakat", kv(pol.norms)));
      if (pol.candidates.length) out.push(card("Kandidat", table(["Nama", "Platform"], pol.candidates.map((c: Any) => [c.name, JSON.stringify(c.platform)]))));
      if (pol.last_election) out.push(card("Pemilu terakhir (alasan memilih tercatat)", pre(pol.last_election)));
    }
    return out;
  },
  async "Narrative Lab"() {
    const libs: Any[] = await api("dialogue_libraries");
    const ta = h("textarea", { "aria-label": "Pustaka dialog (JSON)" }) as HTMLTextAreaElement;
    const msg = h("p", { class: "mute" });
    const out = h("div");
    const flagsIn = h("input", { id: "dl-flags", value: "{}", "aria-label": "Flags JSON" }) as HTMLInputElement;
    const spk = h("select", { id: "dl-spk", "aria-label": "Pembicara" }, Object.entries(names).map(([id, n]) => h("option", { value: id, selected: Number(id) === selected ? "" : undefined }, `${id}. ${n}`))) as HTMLSelectElement;
    const lst = h("select", { id: "dl-lst", "aria-label": "Lawan bicara" }, Object.entries(names).map(([id, n]) => h("option", { value: id }, `${id}. ${n}`))) as HTMLSelectElement;
    const topic = h("input", { id: "dl-topic", placeholder: "topik (kosong = semua)" }) as HTMLInputElement;
    const lib = () => dlgLib || libs[0]?.id;
    const ctx = () => ({ library: lib(), speaker: Number(spk.value), listener: Number(lst.value), topic: topic.value || undefined, flags: JSON.parse(flagsIn.value || "{}") });
    const run = (op: string, extra: Record<string, unknown> = {}) => async () => {
      try { out.replaceChildren(pre(await api(op, { ...ctx(), ...extra }))); fail(""); } catch (e) { fail(e); }
    };
    const imp = async (op: string) => { try { const r = await api(op, { library: JSON.parse(ta.value) }); msg.textContent = JSON.stringify(r); if (op === "dialogue_import") { dlgLib = r.id; await render(); } } catch (e) { fail(e); } };
    return [
      card("Pustaka", h("p", {}, libs.length ? `Terimpor: ${libs.map(l => `${l.id} v${l.version} (${l.lines} baris)`).join(", ")}` : "Belum ada pustaka."),
        h("div", { class: "row" }, h("button", { onclick: async () => { try { ta.value = JSON.stringify(await api("dialogue_example"), null, 1); } catch (e) { fail(e); } } }, "Muat contoh"),
          h("button", { onclick: () => imp("dialogue_validate") }, "Validasi"), h("button", { class: "primary", onclick: () => imp("dialogue_import") }, "Impor")), ta, msg),
      card("Uji ucapan", h("div", { class: "row" }, spk, lst, topic, flagsIn),
        h("div", { class: "row" }, h("button", { onclick: run("dialogue_context") }, "Konteks"), h("button", { class: "primary", onclick: run("dialogue_say", { record: false }) }, "Ucapkan (tanpa catat)"),
          h("button", { onclick: run("dialogue_explain") }, "Jelaskan"), h("button", { onclick: run("dialogue_test", { samples: 150 }) }, "Uji cakupan"), h("button", { onclick: run("dialogue_history", { limit: 30 }) }, "Riwayat")), out),
    ];
  },
  async "Evaluation & SDK"() {
    const sdk = await api("sdk_info");
    const out = h("div");
    return [
      card("Evaluasi ilmiah (tingkat engine)", h("p", { class: "mute" }, "Menjalankan kriteria N3, N4, N5, L2, L3, L4, M1 langsung pada engine. Kriteria perilaku populasi dijalankan oleh alat hsl-eval (lihat documentation/research/KRITERIA.md)."),
        h("button", { class: "primary", onclick: async () => {
          try {
            const r = await api("lab_evaluate");
            out.replaceChildren(h("p", {}, `${r.passed} lulus, ${r.failed} gagal. ${r.scope}`), table(["ID", "Hasil", "Status"], r.checks.map((c: Any) => [c.id, c.value, h("span", { class: c.pass ? "good" : "bad" }, c.pass === null ? "info" : c.pass ? "LULUS" : "GAGAL")])));
          } catch (e) { fail(e); }
        } }, "Jalankan"), out),
      card("SDK", kv0({ "Versi ABI": sdk.abi_version, "Versi API": sdk.api_version, "Versi skema": sdk.schema_version, "Paket": sdk.package, "Folder": sdk.exe_dir ?? "—" }),
        h("h3", {}, "Pustaka ditemukan"), sdk.libraries_found.length ? table(["Berkas", "Byte"], sdk.libraries_found.map((l: Any) => [l.file, l.bytes])) : h("p", { class: "mute" }, "Tidak ada di folder aplikasi."),
        h("p", {}, "Buat paket: ", h("code", {}, sdk.package_command)), h("p", {}, "Verifikasi: ", h("code", {}, sdk.verify_command)), h("p", { class: "mute" }, sdk.note)),
    ];
  },
  async "World Configuration"() {
    const cfg = sim.loaded ? await api("config") : await api("default_config");
    const field = (label: string, key: string, step = "1") => h("label", {}, `${label} `, h("input", { type: "number", step, value: cfg[key], id: `cfg-${key}` }));
    const adv = h("textarea", { "aria-label": "Norma dan event (JSON)" }, JSON.stringify({ norms: cfg.norms, events: cfg.events }, null, 2)) as HTMLTextAreaElement;
    const create = () => {
      try {
        const config: Record<string, unknown> = JSON.parse(adv.value);
        for (const k of ["seed", "population", "employment_rate", "social_media_rate", "start_rainfall"]) config[k] = Number((document.getElementById(`cfg-${k}`) as HTMLInputElement).value);
        for (const k of ["lifecycle", "politics"]) config[k] = (document.getElementById(`cfg-${k}`) as HTMLInputElement).checked;
        config.year_days = Number((document.getElementById("cfg-year_days") as HTMLInputElement).value);
        if (!sim.loaded || confirm("Ganti dunia saat ini? Perubahan yang belum disimpan hilang.")) void command("create", { config });
      } catch (e) { fail(e); }
    };
    return [
      card("Parameter dunia", h("div", { class: "row" }, field("Seed", "seed"), field("Populasi", "population"), field("Tingkat kerja", "employment_rate", "0.05"), field("Pemakai medsos", "social_media_rate", "0.05"), field("Curah hujan awal", "start_rainfall", "0.05"))),
      card("Masyarakat (opsional, mati secara bawaan)", h("div", { class: "row" },
        h("label", {}, h("input", { type: "checkbox", id: "cfg-lifecycle", checked: cfg.lifecycle ? "" : undefined }), " Siklus hidup (lahir/mati)"),
        h("label", {}, h("input", { type: "checkbox", id: "cfg-politics", checked: cfg.politics ? "" : undefined }), " Politik desa (pemilu)"), field("Hari per tahun", "year_days", "30"))),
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

