"use strict";
/** Transport: perintah Tauri di desktop, HTTP lokal saat pengembangan. Kontraknya sama. */
async function api(op, args = {}) {
    const request = JSON.stringify({ op, ...args });
    const raw = window.__TAURI__
        ? await window.__TAURI__.core.invoke("hsl_call", { request })
        : await (await fetch("/api", { method: "POST", headers: { "Content-Type": "application/json" }, body: request })).text();
    const res = JSON.parse(raw);
    if (!res.ok)
        throw new Error(res.error);
    return res.result;
}
function h(tag, attrs = {}, ...kids) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) {
        if (k.startsWith("on"))
            el.addEventListener(k.slice(2), v);
        else if (v !== undefined && v !== false)
            el.setAttribute(k, String(v));
    }
    for (const k of kids.flat())
        if (k !== null && k !== undefined && k !== false)
            el.append(k instanceof Node ? k : String(k));
    return el;
}
const card = (title, ...kids) => h("section", { class: "card" }, h("h3", {}, title), ...kids);
const table = (head, rows, onRow) => h("table", {}, h("thead", {}, h("tr", {}, head.map(t => h("th", {}, t)))), h("tbody", {}, rows.map((r, i) => h("tr", onRow ? { class: "click", onclick: () => onRow(i) } : {}, r.map(c => h("td", {}, c))))));
const n2 = (x) => x.toFixed(2);
const bar = (x) => h("span", {}, h("span", { class: "bar" }, h("i", { style: `width:${Math.round(Math.max(0, Math.min(1, x)) * 100)}%` })), n2(x));
const kv = (o) => table(["", ""], Object.entries(o).map(([k, v]) => [k, bar(v)]));
const when = (t) => `H${Math.floor(t / 24)} ${String(t % 24).padStart(2, "0")}:00`;
const stat = (label, value) => h("section", { class: "card" }, h("span", { class: "mute" }, label), h("b", {}, value));
let view = "Dashboard";
let graphDepth = 1;
let playerSel = null;
let dlgLib = "";
// Pemain otomatis: dijalankan di sisi host (op player_auto); GUI hanya memanggil dan menampilkan laporannya.
let autoOn = false;
let manualOpen = false;
let autoLog = [];
let liveEl = null;
let liveBusy = false;
async function drawLive() {
    if (!liveEl || !liveEl.isConnected || playerSel === null || liveBusy)
        return;
    liveBusy = true;
    try {
        const p = await api("player", { id: playerSel, limit: 1 });
        const inbox = await api("player_inbox", { id: playerSel, limit: 5 });
        if (!liveEl.isConnected)
            return;
        const pending = inbox.filter(a => a.status === "pending").length;
        liveEl.replaceChildren(h("div", { class: "stats" }, stat("Waktu", when(sim.tick ?? 0)), stat("Lokasi", p.location), stat("Uang", p.money), stat("Pasangan", p.partner ?? "—"), stat("Undangan menunggu", pending), stat("Dikenal oleh", `${p.known_by.length} NPC`)), card(`Laporan kegiatan pemain ${autoOn ? "(otomatis berjalan)" : "(otomatis mati)"}`, autoLog.length ? h("ul", { class: "report" }, autoLog.slice(0, 40).map(l => h("li", { class: `k-${l.kind}` }, h("span", { class: "mute" }, when(l.tick) + "  "), l.text))) : h("p", { class: "mute" }, "Belum ada kegiatan. Nyalakan pemain otomatis, atau pakai kendali manual.")));
    }
    catch (e) {
        fail(e);
    }
    finally {
        liveBusy = false;
    }
}
async function autoStep(steps) {
    if (playerSel === null)
        return;
    const r = await api("player_auto", { id: playerSel, steps });
    autoLog = [...r.lines.reverse(), ...autoLog].slice(0, 200);
}
let dlgOut = null;
let selected = 1;
let sim = { loaded: false };
let names = {};
const who = (id) => (id === null ? "—" : names[String(id)] ?? `#${id}`);
const person = () => h("select", { "aria-label": "Pilih NPC", onchange: (e) => { selected = Number(e.target.value); void render(); } }, Object.entries(names).sort((a, b) => Number(a[0]) - Number(b[0])).map(([id, n]) => h("option", { value: id, selected: Number(id) === selected ? "" : undefined }, `${id}. ${n}`)));
async function command(op, args = {}, note) {
    try {
        const r = await api(op, args);
        if (note)
            alert(note(r));
        await refresh(true);
    }
    catch (e) {
        fail(e);
    }
}
function fail(e) { document.getElementById("error").textContent = e instanceof Error ? e.message : String(e); }
const SVGNS = "http://www.w3.org/2000/svg";
function svg(tag, attrs = {}, ...kids) {
    const el = document.createElementNS(SVGNS, tag);
    for (const [k, v] of Object.entries(attrs))
        el.setAttribute(k, String(v));
    el.append(...kids);
    return el;
}
/** Graf relasi: tata letak cincin dihitung di sini (hanya tampilan); data sisi/simpul dari op `graph`. */
function graphSvg(g) {
    const W = 760, H = 520, cx = W / 2, cy = H / 2;
    const pos = new Map();
    const center = g.nodes.find((n) => n.center);
    pos.set(center.id, [cx, cy]);
    const others = g.nodes.filter((n) => !n.center);
    const near = new Set(g.edges.filter((e) => e.a === center.id || e.b === center.id).map((e) => (e.a === center.id ? e.b : e.a)));
    const rings = [others.filter((n) => near.has(n.id)), others.filter((n) => !near.has(n.id))];
    rings.forEach((ring, r) => ring.forEach((n, i) => {
        const a = (2 * Math.PI * i) / Math.max(1, ring.length) + r * 0.3, rad = r === 0 ? 150 : 230;
        pos.set(n.id, [cx + rad * Math.cos(a) * (W / H) * 0.9, cy + rad * Math.sin(a)]);
    }));
    const palette = { spouse: "#c11574", partner: "#c11574", family: "#067647", friend: "#2457c5" };
    const color = (e) => (e.resentment > 0.4 ? "#b42318" : palette[e.context] ?? "#98a2b3");
    const root = svg("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": "Graf relasi", style: "width:100%;max-height:560px" });
    for (const e of g.edges) {
        const [a, b] = [pos.get(e.a), pos.get(e.b)];
        if (!a || !b)
            continue;
        const w = Math.max(e.warmth_ab ?? 0, e.warmth_ba ?? 0, e.resentment);
        // hindari "bola benang": sisi antar-tetangga hanya digambar bila bermakna
        if (e.a !== center.id && e.b !== center.id && e.context === "acquaintance" && !e.kin && w < 0.3)
            continue;
        const line = svg("line", { x1: a[0], y1: a[1], x2: b[0], y2: b[1], stroke: color(e), "stroke-width": 1 + 5 * Math.max(0, Math.min(1, w)), opacity: 0.35 + 0.5 * Math.min(1, w) });
        line.append(svg("title", {}, `${who(e.a)} ↔ ${who(e.b)}: ${e.context}${e.kin ? ` (${e.kin})` : ""}; hangat ${(e.warmth_ab ?? 0).toFixed(2)} / ${(e.warmth_ba ?? 0).toFixed(2)}; dendam ${e.resentment.toFixed(2)}`));
        root.append(line);
    }
    for (const n of g.nodes) {
        const [x, y] = pos.get(n.id);
        const grp = svg("g", { style: "cursor:pointer", tabindex: "0", role: "button", "aria-label": `Pusatkan pada ${n.name}` });
        grp.append(svg("circle", { cx: x, cy: y, r: n.center ? 14 : 9, fill: n.player ? "#f79009" : n.center ? "#2457c5" : "#fff", stroke: "#1c2330", "stroke-width": 1.5 }), svg("text", { x, y: y + (n.center ? 28 : 22), "text-anchor": "middle", "font-size": 11, fill: "currentColor" }, n.name));
        grp.append(svg("title", {}, `${n.name}, ${n.age ?? "?"} th`));
        const go = () => { if (!n.player) {
            selected = n.id;
            void render();
        } };
        grp.addEventListener("click", go);
        grp.addEventListener("keydown", (ev) => { if (ev.key === "Enter")
            go(); });
        root.append(grp);
    }
    const legend = h("p", { class: "mute" }, "Warna garis: merah = dendam > 0,4; ungu = pasangan; hijau = keluarga; biru = teman; abu = kenalan. Tebal garis = kehangatan terbesar dua arah. Sisi lemah antar-tetangga disembunyikan agar graf terbaca (angka dalam judul = semua hubungan). Jingga = pemain.");
    return h("div", {}, root, legend);
}
const kv0 = (o) => table(["", ""], Object.entries(o).map(([k, v]) => [k, v]));
const pre = (x) => h("pre", { class: "json" }, JSON.stringify(x, null, 2));
const LABEL = {
    alive: "Hidup", registered: "Terdaftar", births: "Lahir", deaths: "Meninggal", mean_age: "Usia rata-rata", dependency_ratio: "Rasio ketergantungan",
    age_0_17: "Usia 0-17", age_18_39: "Usia 18-39", age_40_64: "Usia 40-64", age_65_plus: "Usia 65+", year_days: "Hari per tahun", lifecycle: "Siklus hidup aktif", demography_preset: "Preset demografi", expected_births_per_year: "Kelahiran diharapkan per tahun", projected_tfr: "TFR proyeksi (anak per perempuan)",
    score: "Skor", personal: "Pribadi", social: "Sosial", situational: "Keringanan situasi", conflicts: "Pertentangan", justification: "Pembenaran",
    winner: "Pemenang", day: "Hari", votes: "Suara", reasons: "Alasan", name: "Nama", count: "Jumlah",
};
const lab = (k) => LABEL[k] ?? k.replace(/_/g, " ");
/** Tampilan data bersarang sebagai tabel/daftar yang bisa dibaca (bukan JSON mentah). */
function readable(x) {
    const t = (v) => document.createTextNode(v);
    if (x === null || x === undefined)
        return h("span", { class: "mute" }, "—");
    if (typeof x === "number")
        return t(Number.isInteger(x) ? String(x) : x.toFixed(2));
    if (typeof x === "boolean")
        return t(x ? "ya" : "tidak");
    if (typeof x === "string")
        return t(x);
    if (Array.isArray(x)) {
        if (!x.length)
            return h("span", { class: "mute" }, "—");
        if (x.every(v => v === null || typeof v !== "object"))
            return t(x.map(v => (typeof v === "number" && !Number.isInteger(v) ? v.toFixed(2) : String(v))).join(", "));
        return h("ul", { class: "plain" }, x.map(v => h("li", {}, readable(v))));
    }
    return h("table", { class: "kvt" }, h("tbody", {}, Object.entries(x).map(([k, v]) => h("tr", {}, h("th", {}, lab(k)), h("td", {}, readable(v))))));
}
const iconOf = (kind) => ({ birth: "Kelahiran", death: "Kematian", marry: "Pernikahan", player_marry: "Pernikahan", breakup: "Putus", player_breakup: "Putus", comes_of_age: "Dewasa", promotion: "Promosi", election: "Pemilu" }[kind] ?? kind);
const views = {
    async "Help"() { return helpView(); },
    async "Dashboard"() {
        const d = await api("dashboard");
        const m = d.metrics;
        const ss = await api("society_stats");
        return [
            h("div", { class: "stats big" }, stat("Hidup", ss.alive), stat("Meninggal", ss.dead), stat("Lahir", ss.births), stat("Pasangan menikah", ss.married_couples), stat("Pasangan (belum menikah)", ss.dating_couples), stat("Lajang dewasa", ss.singles), stat("Anak (<18)", ss.children), stat("Pernikahan tercatat", ss.marriages_recorded), stat("Putus tercatat", ss.breakups_recorded)),
            ss.lifecycle ? null : h("p", { class: "mute" }, "Siklus hidup nonaktif: tidak ada kelahiran/kematian alami. Aktifkan di World Configuration."),
            card("Kejadian hidup terbaru (lahir, mati, menikah, putus, promosi)", ss.recent.length ? table(["Kapan", "Jenis", "Kejadian"], ss.recent.map((a) => [when(a.tick), iconOf(a.kind), a.text])) : h("p", { class: "mute" }, "Belum ada.")),
            h("div", { class: "stats" }, stat("NPC hidup", d.alive), stat("Ikatan", d.bonds), stat("Memori aktif", d.memories), stat("Memori terlupa", d.forgotten), stat("Posting", d.posts), stat("Suasana hati", n2(m.avg_mood)), stat("Kepercayaan", n2(m.avg_trust)), stat("Pengangguran", `${Math.round(m.unemployment * 100)}%`), stat("Indeks harga", n2(m.price_index))),
            h("div", { class: "grid" }, card("Emosi masyarakat", kv(d.emotions)), card("Peristiwa berlangsung", table(["Peristiwa", "Subjek", "Sampai"], d.active_events.map((e) => [e.title, who(e.subject), when(e.end)]))), card("Trending 48 jam", table(["Topik", "Posting", "Penulis", "Opini"], d.trending.map((t) => [t.topic, t.posts, t.authors, n2(t.opinion)]))), card("Harian (10 terakhir)", table(["Hari", "Mood", "Trust", "Interaksi", "Posting", "Pasangan"], d.history.slice(-10).map((x) => [x.day, n2(x.avg_mood), n2(x.avg_trust), x.interactions, x.posts, x.partners])))),
        ];
    },
    async "Simulation Control"() {
        const slot = h("input", { value: "dunia-1", "aria-label": "Nama slot" });
        const speed = h("select", { "aria-label": "Kecepatan" }, [1, 4, 12, 48, 120].map(s => h("option", { value: s, selected: s === 12 ? "" : undefined }, `${s} jam/detik`)));
        const report = h("div");
        const check = async () => {
            const r = await api("integrity");
            report.replaceChildren(card("Simulation Integrity Checker", h("p", { class: r.ok ? "good" : "bad" }, r.ok ? `LOLOS: ${r.checked} pemeriksaan, 0 masalah` : `GAGAL: ${r.issues.length} masalah`), table(["Kode", "Pesan"], r.issues.map((i) => [i.code, i.message]))));
        };
        return [
            card("Waktu", h("div", { class: "row" }, speed, h("button", { class: "primary", onclick: () => command("run", { speed: Number(speed.value) }) }, "Jalankan"), h("button", { onclick: () => command("pause") }, "Jeda"), h("button", { onclick: () => command("step", { hours: 1 }) }, "+1 jam"), h("button", { onclick: () => command("step", { hours: 24 }) }, "+1 hari"), h("button", { onclick: () => command("step", { hours: 720 }) }, "+30 hari"), h("button", { onclick: () => confirm("Ulang dunia dari seed yang sama?") && command("reset") }, "Reset"))),
            card("Simpan dan muat", h("div", { class: "row" }, slot, h("button", { onclick: () => command("save", { slot: slot.value }, r => `Tersimpan: ${r.written} berkas ditulis, ${r.unchanged} tidak berubah`) }, "Simpan"), h("button", { onclick: () => command("load", { slot: slot.value }) }, "Muat"), h("button", { onclick: () => check().catch(fail) }, "Periksa integritas"))),
            report,
        ];
    },
    async "Life Monitor"() {
        const d = await api("npc", { id: selected });
        const s = d.summary, m = d.mind;
        const memories = m.memories.map((x, i) => ({ ...x, r: d.retention[i] })).sort((a, b) => b.r - a.r).slice(0, 25);
        const acts = await api("activities", { limit: 30 });
        return [
            h("div", { class: "row" }, person()),
            h("div", { class: "stats" }, stat("Usia", s.age), stat("Aktivitas", s.activity), stat("Lokasi", s.location), stat("Uang", s.money), stat("Pekerjaan", s.job ?? "tidak bekerja"), stat("Pasangan", s.partner ?? "—"), stat("Kesehatan", n2(d.health))),
            h("div", { class: "grid" }, card("Kebutuhan", kv(m.needs)), card("Emosi", kv(m.emotions)), card("Keluarga dan kelompok", table(["Nama", "Relasi"], d.kin.map((k) => [k.name, k.relation])), h("p", { class: "mute" }, d.groups.join(", ") || "tidak ikut kelompok")), card("Tujuan dan sikap", table(["Tujuan", "Prioritas"], m.goals.map((g) => [g.kind, bar(g.priority)])), table(["Topik", "Sikap"], Object.entries(m.beliefs).map(([k, v]) => [k, n2(v)])))),
            card("Memori episodik (terkuat)", table(["Kapan", "Jenis", "Tentang", "Valensi", "Retensi"], memories.map((x) => [when(x.tick), x.kind, who(x.about), n2(x.valence), bar(x.r)]))),
            card("Pengetahuan", table(["Topik", "Tentang", "Sumber", "Dari", "Keyakinan"], Object.values(m.knowledge).slice(0, 30).map(f => [f.topic, who(f.about), f.source, who(f.from), bar(f.confidence)]))),
            card("Riwayat NPC ini", table(["Kapan", "Kejadian"], d.recent.map((a) => [when(a.tick), a.text]))),
            card("Kehidupan masyarakat terkini", table(["Kapan", "Kejadian", "Sumber"], acts.map((a) => [when(a.tick), a.text, `${a.source.kind} #${a.source.id}`]))),
        ];
    },
    async "NPC Database"() {
        const all = await api("npcs");
        const body = h("div");
        const q = h("input", { placeholder: "cari nama, pekerjaan, lokasi…", "aria-label": "Cari NPC" });
        const draw = () => {
            const rows = all.filter((x) => JSON.stringify(x).toLowerCase().includes(q.value.toLowerCase()));
            body.replaceChildren(table(["ID", "Nama", "Usia", "L/P", "Pekerjaan", "Akun", "Pasangan", "Uang", "Mood", "Status"], rows.map((x) => [x.id, x.name, x.age, x.gender, x.job ?? "—", x.account ? `@${x.account}` : "tanpa akun", x.partner ?? "—", x.money, n2(x.mood), x.alive ? x.activity : "meninggal"]), i => { selected = rows[i].id; view = "Life Monitor"; void render(); }));
        };
        q.addEventListener("input", draw);
        draw();
        return [h("div", { class: "row" }, q), card(`${all.length} NPC terdaftar`, body)];
    },
    async "Relationship Explorer"() {
        const rel = (await api("relationships", { id: selected })).sort((a, b) => b.warmth - a.warmth);
        const detail = h("div");
        const show = (i) => {
            const r = rel[i];
            detail.replaceChildren(card(`${who(selected)} → ${r.to_name}: dimensi dan riwayat`, kv(Object.fromEntries(["affection", "trust", "attraction", "attachment", "commitment", "jealousy", "resentment", "grief", "familiarity"].map(k => [k, r[k]]))), table(["Kapan", "Penyebab", "Asal", "Perubahan"], [...r.history].reverse().map((c) => [when(c.tick), c.cause, c.origin, Object.entries(c.deltas).map(([k, v]) => `${k} ${v > 0 ? "+" : ""}${v.toFixed(3)}`).join(", ")]))));
        };
        const g = await api("graph", { id: selected, depth: graphDepth, limit: 24 });
        return [
            h("div", { class: "row" }, person(), h("label", {}, "Kedalaman ", h("select", { "aria-label": "Kedalaman graf", onchange: (e) => { graphDepth = Number(e.target.value); void render(); } }, [1, 2].map(d => h("option", { value: d, selected: d === graphDepth ? "" : undefined }, String(d))))), h("span", { class: "mute" }, "Hubungan bersifat dua arah terpisah. Klik simpul untuk memusatkan graf; klik baris untuk riwayat.")),
            card(`Graf relasi (${g.nodes.length} tokoh, ${g.edges.length} hubungan)`, graphSvg(g)),
            card("Ikatan dari NPC ini", table(["Kepada", "Konteks", "Jenis", "Kehangatan saya", "Kehangatan dia", "Jenis menurut dia"], rel.map((r) => [r.to_name, r.kin ? `${r.context} (${r.kin})` : r.context, r.love_type, n2(r.warmth), r.their_warmth === null ? "—" : n2(r.their_warmth), r.their_love_type ?? "—"]), show)),
            detail,
        ];
    },
    async "Social Media"() {
        const [posts, trend] = [await api("feed", { viewer: null, limit: 40 }), await api("trending", { limit: 10 })];
        return [
            card("Trending (dihitung dari aktivitas 48 jam)", table(["Topik", "Skor", "Posting", "Komentar", "Like", "Penulis", "Opini", "Pertumbuhan"], trend.map((t) => [t.topic, t.score, t.posts, t.comments, t.likes, t.authors, n2(t.opinion), t.growth]))),
            card("Feed publik", posts.length ? posts.map((p) => h("p", {}, h("b", {}, `${p.author_name} @${p.handle}`), h("span", { class: "mute" }, ` · ${when(p.tick)}${p.repost_of ? ` · repost #${p.repost_of}` : ""}`), h("br"), p.text, h("br"), h("span", { class: "mute" }, `${p.like_count} like · ${p.comments.length} komentar · sumber pengetahuan: ${p.fact_key}`))) : h("p", { class: "mute" }, "Belum ada posting.")),
        ];
    },
    async "Event History"() {
        const ev = await api("events", { limit: 200 });
        return [card("Peristiwa dan penyebabnya", table(["#", "Kapan", "Peristiwa", "Subjek", "Penyebab", "Syarat terpenuhi", "Peluang", "Dampak"], ev.map((e) => [
                e.uid, when(e.start), `${e.title} [${e.category}]`, e.subject_name ?? "dunia", e.cause.kind === "chain" ? `rantai dari #${e.cause.parent}` : "kondisi dunia",
                e.cause.conditions.map((c) => `${c.metric} ${n2(c.actual)} ${c.op} ${c.threshold}`).join("; "), n2(e.cause.probability), e.effects.map((x) => `${x.key} ${x.value}`).join(", ")
            ])))];
    },
    async "Engine Inspector"() {
        const d = await api("inspector", { id: selected });
        const shown = [...d.traces].sort((a, b) => Number(b.target !== null) - Number(a.target !== null) || b.decision - a.decision);
        const traces = shown.map((t) => card(`Keputusan #${t.decision} · ${when(t.tick)} · ${t.action} ${t.target === null ? "" : who(t.target)}`, h("h3", {}, "NPC Engine: skor utilitas"), table(["Aksi", "Target", "Total", "Komponen"], t.ranked.map((r) => [r.action, who(r.target), n2(r.total), Object.entries(r.parts).filter(([, v]) => Math.abs(v) >= 0.005).map(([k, v]) => `${k} ${n2(v)}`).join(" · ")])), t.recalled.length ? h("p", {}, "Memori yang diingat: " + t.recalled.map((r) => `${r.kind} (${n2(r.valence)})`).join(", ")) : null, t.moral ? h("p", {}, `Moral Engine: skor ${n2(t.moral.score)} (pribadi ${n2(t.moral.personal)}, sosial ${n2(t.moral.social)}, keringanan ${n2(t.moral.situational)}) ${t.moral.conflicts.join("; ")} ${t.moral.justification ? "· pembenaran: " + t.moral.justification : ""}`) : null, t.considered.map((c) => h("p", { class: "mute" }, `Dipertimbangkan: ${c.action} ${who(c.target)}, skor moral ${n2(c.verdict.score)}. ${c.verdict.conflicts.join("; ")}`)), h("ul", {}, t.changes.map((c) => h("li", {}, c.replace(/(\d+)→(\d+)/, (_m, a, b) => `${who(Number(a))}→${who(Number(b))}`))))));
        return [h("div", { class: "row" }, person()), h("div", { class: "grid" }, card("Kepribadian (Big Five)", kv(d.personality)), card("Nilai moral", kv(d.values)), card("Nilai aksi yang dipelajari", table(["Aksi", "Nilai"], Object.entries(d.learned).map(([k, v]) => [k, n2(v)])))), ...traces];
    },
    async "Engine Progress"() {
        const e = await api("engines");
        const top = (o, n = 10) => Object.entries(o).sort((a, b) => b[1] - a[1]).slice(0, n);
        const maxOf = (o) => Math.max(1, ...Object.values(o));
        const dist = (o) => table(["Jenis", "Jumlah", ""], top(o).map(([k, v]) => [k, v, bar(v / maxOf(o))]));
        const L = e.love, M = e.moral, E = e.event;
        return [
            h("p", { class: "mute" }, "Ringkasan kerja tiga engine selain NPC Engine, dihitung dari keadaan dunia saat ini. Kebanyakan angka terisi setelah simulasi berjalan beberapa hari."),
            h("h3", {}, "Love Engine"),
            h("div", { class: "stats" }, stat("Ikatan", L.bonds), stat("Pasangan/menikah", (L.by_context.partner ?? 0) + (L.by_context.spouse ?? 0)), stat("Mantan", L.by_context.ex ?? 0), stat("Permusuhan", L.by_type["permusuhan"] ?? 0), stat("Berduka", L.by_type["berduka/patah hati"] ?? 0)),
            h("div", { class: "grid" }, card("Jenis cinta (dominan)", dist(L.by_type)), card("Konteks hubungan", dist(L.by_context)), card("Rata-rata dimensi", kv(L.average)), card("Pasangan terkuat", table(["Dari", "Kepada", "Status", "Kehangatan", "Komitmen"], L.strongest.map((x) => [x.from, x.to, x.context, n2(x.warmth), n2(x.commitment)])))),
            h("h3", {}, "Moral Engine"),
            h("div", { class: "stats" }, stat("Penilaian", M.evaluated), stat("Skor rata-rata", n2(M.average_score)), stat("Ada pertentangan", M.with_conflict), stat("Dibenarkan pelaku", M.justified), stat("Opsi buruk dipertimbangkan", M.considered_bad_options)),
            h("div", { class: "grid" }, card("Aksi dengan penilaian paling buruk", M.worst_actions.length ? table(["Aksi", "Jumlah", "Skor rata-rata"], M.worst_actions.map((x) => [x.action, x.count, n2(x.average)])) : h("p", { class: "mute" }, "Belum ada penilaian negatif.")), card("Norma masyarakat", readable(M.norms))),
            h("h3", {}, "Random Event Engine"),
            h("div", { class: "stats" }, stat("Event terjadi", E.total), stat("Berantai", E.chained), stat("Sedang berlangsung", E.active.length), stat("Rantai tertunda", E.pending_chains)),
            h("div", { class: "grid" }, card("Per kategori", dist(E.by_category)), card("Berlangsung sekarang", E.active.length ? table(["Event", "Subjek", "Sampai"], E.active.map((x) => [x.title, x.subject ?? "dunia", when(x.end)])) : h("p", { class: "mute" }, "Tidak ada.")), card("10 event terakhir", table(["Kapan", "Event", "Subjek", "Dampak"], E.recent.map((x) => [when(x.tick), `${x.title} [${x.category}]`, x.subject ?? "dunia", x.effects])))),
            h("h3", {}, "NPC Engine"),
            h("div", { class: "grid" }, card(`Aksi dipilih (${e.npc.decisions} keputusan tersimpan)`, dist(e.npc.actions))),
        ];
    },
    async "Player"() {
        const list = await api("players");
        if (playerSel === null || !list.some(p => p.id === playerSel))
            playerSel = list[0]?.id ?? null;
        const f = (id, label, val, type = "text") => h("label", {}, `${label} `, h("input", { id, type, value: val }));
        const val = (id) => document.getElementById(id).value;
        const createCard = card("Buat pemain", h("div", { class: "row" }, f("pl-name", "Nama", "Pemain"), f("pl-age", "Umur", "25", "number"), f("pl-gender", "Gender (L|P)", "P"), f("pl-attr", "Tertarik pada (L|P|LP)", "L"), h("button", { class: "primary", onclick: async () => { try {
                const r = await api("player_create", { name: val("pl-name"), age: Number(val("pl-age")), gender: val("pl-gender"), attracted_to: val("pl-attr") });
                playerSel = r.id;
                await refresh(true);
            }
            catch (e) {
                fail(e);
            } } }, "Buat")));
        if (playerSel === null)
            return [createCard, h("p", { class: "mute" }, "Belum ada pemain.")];
        const pid = playerSel;
        const p = await api("player", { id: pid, limit: 30 });
        const inbox = await api("player_inbox", { id: pid, limit: 20 });
        const act = (action, target, extra = {}) => command("player_act", { id: pid, action, target, ...extra });
        const here = (await api("npcs")).filter((n) => n.alive && n.location === p.location);
        const target = h("select", { id: "pl-target", "aria-label": "Target" }, here.length ? here.map(n => h("option", { value: n.id }, `${n.id}. ${n.name} (${n.activity})`)) : [h("option", { value: "" }, "(tidak ada NPC di lokasi ini)")]);
        const actions = ["chat", "gift", "help", "comfort", "insult", "steal", "flirt", "date", "propose", "marry", "breakup"];
        const rep = p.reputation;
        const live = h("div");
        liveEl = live;
        const autoBtn = h("button", { class: autoOn ? "primary" : "", id: "auto-btn", onclick: async () => {
                autoOn = !autoOn;
                try {
                    if (autoOn && !sim.running)
                        await api("run", { speed: 6 });
                    await refresh(false);
                }
                catch (e) {
                    fail(e);
                }
                autoBtn.textContent = autoOn ? "Pemain otomatis: AKTIF (klik untuk mematikan)" : "Nyalakan pemain otomatis";
                autoBtn.className = autoOn ? "primary" : "";
                void drawLive();
            } }, autoOn ? "Pemain otomatis: AKTIF (klik untuk mematikan)" : "Nyalakan pemain otomatis");
        void drawLive();
        return [
            h("div", { class: "row" }, h("select", { "aria-label": "Pilih pemain", onchange: (e) => { playerSel = Number(e.target.value); void render(); } }, list.map(x => h("option", { value: x.id, selected: x.id === pid ? "" : undefined }, `${x.id}. ${x.name}`)))),
            h("div", { class: "stats" }, stat("Uang", p.money), stat("Lokasi", p.location), stat("Pasangan", p.partner ?? "—"), stat("Undangan menunggu", p.pending_approaches), stat("Dikenal oleh", `${p.known_by.length} NPC`)),
            card("Pemain otomatis", h("p", { class: "mute" }, "Pemain bergerak sendiri: menjawab pendekatan NPC, pindah ke tempat yang ramai, lalu mengobrol, menolong, merayu, berpacaran, dan menikah sesuai tingkat keakraban. Waktu simulasi dijalankan otomatis. Tampilan ini tidak lagi menyegarkan formulir tiap detik."), h("div", { class: "row" }, autoBtn, h("button", { onclick: async () => { try {
                    await autoStep(5);
                    await drawLive();
                }
                catch (e) {
                    fail(e);
                } } }, "Jalankan 5 langkah sekali"))),
            live,
            h("details", { open: manualOpen ? "" : undefined, ontoggle: (e) => { manualOpen = e.target.open; } }, h("summary", {}, "Kendali manual (tindakan dan kotak masuk)"), card("Tindakan", h("div", { class: "row" }, target, actions.map(a => h("button", { onclick: () => act(a, Number(target.value)) }, a)), h("input", { id: "pl-loc", list: "locs", value: p.location, "aria-label": "Lokasi" }), h("datalist", { id: "locs" }, ["taman", "pasar", "warkop"].map(l => h("option", { value: l }))), h("button", { onclick: () => command("player_move", { id: pid, location: val("pl-loc") }) }, "Pindah"))), card(`Kotak masuk (${inbox.length})`, inbox.length ? table(["#", "Kapan", "NPC", "Jenis", "Status", "Aksi"], inbox.map(a => [a.id, when(a.tick), a.npc_name, a.kind, a.status,
                a.status === "pending" ? h("span", {}, ["accept", "decline"].map(r => h("button", { onclick: () => command("player_respond", { id: pid, approach: a.id, response: r }) }, r))) : (a.response ?? "")])) : h("p", { class: "mute" }, "Kosong."))),
            card("Reputasi di masyarakat (dengan bukti)", readable(rep)),
            card("Ikatan NPC → pemain", table(["NPC", "Konteks", "Jenis", "Kehangatan"], p.bonds.map((b) => [b.from_name, b.context, b.love_type, n2(b.warmth)]))),
            card("Kerabat", p.kin.length ? table(["Nama", "Relasi"], p.kin.map((k) => [k.name, k.relation])) : h("p", { class: "mute" }, "Tidak ada.")),
            card("Riwayat tindakan", table(["Kapan", "Rincian"], p.recent.map((r) => [when(r.tick), `${r.action} ${who(r.target)} → ${r.response}: ${r.reason}`]))),
            createCard,
        ];
    },
    async "Society"() {
        const [pop, pol] = [await api("population"), await api("politics")];
        const out = [card("Demografi", readable(pop))];
        if (!pol.enabled)
            out.push(card("Politik", h("p", { class: "mute" }, "Politik nonaktif. Aktifkan config.politics (dan lifecycle untuk demografi) di World Configuration.")));
        else {
            out.push(h("div", { class: "stats" }, stat("Kepala desa", pol.head?.name ?? "—"), stat("Fase", pol.phase), stat("Pemilu berikutnya (hari)", pol.next_election_day), stat("Pemilu berlangsung", pol.elections)));
            out.push(card("Kebijakan berlaku", kv(Object.fromEntries(Object.entries(pol.policy)))), card("Norma masyarakat", kv(pol.norms)));
            if (pol.candidates.length)
                out.push(card("Kandidat", table(["Nama", "Platform"], pol.candidates.map((c) => [c.name, readable(c.platform)]))));
            if (pol.last_election)
                out.push(card("Pemilu terakhir (alasan memilih tercatat)", readable(pol.last_election)));
        }
        return out;
    },
    async "Narrative Lab"() {
        const libs = await api("dialogue_libraries");
        const ta = h("textarea", { "aria-label": "Pustaka dialog (JSON)" });
        const msg = h("p", { class: "mute" });
        const out = h("div");
        const flagsIn = h("input", { id: "dl-flags", value: "{}", "aria-label": "Flags JSON" });
        const spk = h("select", { id: "dl-spk", "aria-label": "Pembicara" }, Object.entries(names).map(([id, n]) => h("option", { value: id, selected: Number(id) === selected ? "" : undefined }, `${id}. ${n}`)));
        const lst = h("select", { id: "dl-lst", "aria-label": "Lawan bicara" }, Object.entries(names).map(([id, n]) => h("option", { value: id }, `${id}. ${n}`)));
        const topic = h("input", { id: "dl-topic", placeholder: "topik (kosong = semua)" });
        const lib = () => dlgLib || libs[0]?.id;
        const ctx = () => ({ library: lib(), speaker: Number(spk.value), listener: Number(lst.value), topic: topic.value || undefined, flags: JSON.parse(flagsIn.value || "{}") });
        const run = (op, extra = {}) => async () => {
            try {
                out.replaceChildren(h("div", { class: "out" }, readable(await api(op, { ...ctx(), ...extra }))));
                fail("");
            }
            catch (e) {
                fail(e);
            }
        };
        const imp = async (op) => { try {
            const r = await api(op, { library: JSON.parse(ta.value) });
            msg.textContent = JSON.stringify(r);
            if (op === "dialogue_import") {
                dlgLib = r.id;
                await render();
            }
        }
        catch (e) {
            fail(e);
        } };
        return [
            card("Pustaka", h("p", {}, libs.length ? `Terimpor: ${libs.map(l => `${l.id} v${l.version} (${l.lines} baris)`).join(", ")}` : "Belum ada pustaka."), h("div", { class: "row" }, h("button", { onclick: async () => { try {
                    ta.value = JSON.stringify(await api("dialogue_example"), null, 1);
                }
                catch (e) {
                    fail(e);
                } } }, "Muat contoh"), h("button", { onclick: () => imp("dialogue_validate") }, "Validasi"), h("button", { class: "primary", onclick: () => imp("dialogue_import") }, "Impor")), ta, msg),
            card("Uji ucapan", h("div", { class: "row" }, spk, lst, topic, flagsIn), h("div", { class: "row" }, h("button", { onclick: run("dialogue_context") }, "Konteks"), h("button", { class: "primary", onclick: run("dialogue_say", { record: false }) }, "Ucapkan (tanpa catat)"), h("button", { onclick: run("dialogue_explain") }, "Jelaskan"), h("button", { onclick: run("dialogue_test", { samples: 150 }) }, "Uji cakupan"), h("button", { onclick: run("dialogue_history", { limit: 30 }) }, "Riwayat")), out),
        ];
    },
    async "Evaluation & SDK"() {
        const sdk = await api("sdk_info");
        const out = h("div");
        return [
            card("Evaluasi ilmiah (tingkat engine)", h("p", { class: "mute" }, "Menjalankan kriteria N3, N4, N5, L2, L3, L4, M1 langsung pada engine. Kriteria perilaku populasi dijalankan oleh alat hsl-eval (lihat documentation/research/KRITERIA.md)."), h("button", { class: "primary", onclick: async () => {
                    try {
                        const r = await api("lab_evaluate");
                        out.replaceChildren(h("p", {}, `${r.passed} lulus, ${r.failed} gagal. ${r.scope}`), table(["ID", "Hasil", "Status"], r.checks.map((c) => [c.id, c.value, h("span", { class: c.pass ? "good" : "bad" }, c.pass === null ? "info" : c.pass ? "LULUS" : "GAGAL")])));
                    }
                    catch (e) {
                        fail(e);
                    }
                } }, "Jalankan"), out),
            card("SDK", kv0({ "Versi ABI": sdk.abi_version, "Versi API": sdk.api_version, "Versi skema": sdk.schema_version, "Paket": sdk.package, "Folder": sdk.exe_dir ?? "—" }), h("h3", {}, "Pustaka ditemukan"), sdk.libraries_found.length ? table(["Berkas", "Byte"], sdk.libraries_found.map((l) => [l.file, l.bytes])) : h("p", { class: "mute" }, "Tidak ada di folder aplikasi."), h("p", {}, "Buat paket: ", h("code", {}, sdk.package_command)), h("p", {}, "Verifikasi: ", h("code", {}, sdk.verify_command)), h("p", { class: "mute" }, sdk.note)),
        ];
    },
    async "Project"() {
        const slots = await api("slots");
        const nm = h("input", { id: "pj-slot", value: "proyek1", "aria-label": "Nama slot" });
        const exp = h("input", { id: "pj-sdk", value: "sdk-uji", "aria-label": "Nama paket SDK" });
        const out = h("p", { class: "mute" });
        const engOut = h("p", { class: "mute", id: "pj-eng-out" });
        const file = h("input", { type: "file", accept: ".json", id: "pj-file", "aria-label": "Berkas dunia JSON" });
        const sdk = await api("sdk_info");
        return [
            card("Proyek (slot simpanan)", h("div", { class: "row" }, nm, h("button", { class: "primary", onclick: () => command("save", { slot: nm.value }, r => `Ditulis ${r.written}, tidak berubah ${r.unchanged}`) }, "Simpan"), h("button", { onclick: () => { if (confirm("Ganti dunia saat ini dengan slot ini?"))
                    void command("load", { slot: nm.value }); } }, "Muat")), slots.length ? table(["Slot", "Hari/tick", "Skema", "Ukuran (byte)", ""], slots.map(s => [s.slot, s.tick, s.schema_version, s.bytes,
                h("span", {}, h("button", { onclick: () => { nm.value = s.slot; } }, "Pilih"), h("button", { onclick: () => { if (confirm(`Hapus slot ${s.slot}?`))
                        void command("slot_delete", { slot: s.slot }).then(() => render()); } }, "Hapus"))])) : h("p", { class: "mute" }, "Belum ada slot.")),
            card("Impor / ekspor dunia (JSON)", h("div", { class: "row" }, h("button", { onclick: async () => { try {
                    const w = await api("export");
                    const a = h("a", { href: URL.createObjectURL(new Blob([JSON.stringify(w)], { type: "application/json" })), download: `dunia-${sim.seed}-h${sim.day}.json` });
                    document.body.append(a);
                    a.click();
                    a.remove();
                }
                catch (e) {
                    fail(e);
                } } }, "Ekspor dunia saat ini"), file, h("button", { onclick: async () => { try {
                    const f = file.files?.[0];
                    if (!f)
                        throw new Error("pilih berkas dulu");
                    if (!confirm("Ganti dunia saat ini dengan berkas ini?"))
                        return;
                    await command("import", { world: JSON.parse(await f.text()) });
                }
                catch (e) {
                    fail(e);
                } } }, "Impor"))),
            card("Ekspor paket SDK (runtime saja, tanpa GUI)", h("div", { class: "row" }, exp, h("button", { class: "primary", onclick: async () => { try {
                    const r = await api("sdk_export", { name: exp.value });
                    out.textContent = `Ditulis ke ${r.dir}: ${r.files} berkas, ${r.libraries} pustaka. ${r.warnings.join(" ")}`;
                }
                catch (e) {
                    fail(e);
                } } }, "Ekspor")), out, h("p", { class: "mute" }, `Pustaka hsl_api ditemukan di folder aplikasi: ${sdk.libraries_found.filter((l) => /hsl_api/i.test(l.file)).length}. Berkas dan SHA-256 tercatat di MANIFEST.json.`)),
            card("Ekspor engine mentah (NPC, Love, Moral, Random Event)", h("div", {}, h("p", { class: "mute" }, "Engine mentah berdiri sendiri: tanpa dunia, keluarga, ekonomi, atau GUI. Anda memegang state JSON dan memanggil fungsi C hsl_<engine>_call. Paket berisi sumber Rust (dapat dibangun mandiri dengan cargo, tanpa dependensi), pustaka siap pakai bila ada di folder aplikasi, header C/C++, dokumen engine, dan MANIFEST.json (SHA-256). Panduan lengkap: Help → Ekspor SDK dan engine mentah."), h("div", { class: "row" }, h("input", { id: "pj-eng-name", value: "engine-uji", "aria-label": "Nama paket engine" }), ...["npc", "love", "moral", "events"].map(k => h("label", {}, h("input", { type: "checkbox", id: `pj-eng-${k}`, checked: "" }), ` ${k}`)), h("label", {}, h("input", { type: "checkbox", id: "pj-eng-src", checked: "" }), " sumber"), h("label", {}, h("input", { type: "checkbox", id: "pj-eng-lib", checked: "" }), " pustaka"), h("button", { class: "primary", id: "pj-eng-go", onclick: async () => {
                    try {
                        const on = (id) => document.getElementById(id).checked;
                        const engines = ["npc", "love", "moral", "events"].filter(k => on(`pj-eng-${k}`));
                        const r = await api("engine_export", { name: document.getElementById("pj-eng-name").value, engines, source: on("pj-eng-src"), libraries: on("pj-eng-lib") });
                        engOut.textContent = `Ditulis ke ${r.dir}: engine ${r.engines.join(", ")}; ${r.files} berkas (${r.source_files} sumber, ${r.libraries} pustaka). ${r.warnings.join(" ")}`;
                    }
                    catch (e) {
                        fail(e);
                    }
                } }, "Ekspor engine")), engOut)),
        ];
    },
    async "NPC Editor"() {
        const n = await api("npc", { id: selected });
        const p = n.mind.personality, vals = n.values;
        const slider = (grp, k, v) => h("label", { class: "row" }, h("span", { style: "width:140px" }, k), h("input", { type: "range", min: 0, max: 1, step: 0.01, value: v, id: `ed-${grp}-${k}`, oninput: (e) => { e.target.nextElementSibling.textContent = Number(e.target.value).toFixed(2); } }), h("span", {}, n2(v)));
        const read = (grp, src) => Object.fromEntries(Object.keys(src).map(k => [k, Number(document.getElementById(`ed-${grp}-${k}`).value)]));
        const f = (id, label, val, type = "text") => h("label", {}, `${label} `, h("input", { id, type, value: val }));
        const val = (id) => document.getElementById(id).value;
        return [
            h("div", { class: "row" }, person(), h("span", { class: "mute" }, "Perubahan dicatat sebagai aktivitas \"lab_edit\" dan langsung memengaruhi keputusan NPC berikutnya.")),
            card(`Sunting ${n.name}`, h("h3", {}, "Kepribadian (Big Five)"), Object.entries(p).map(([k, v]) => slider("p", k, v)), h("h3", {}, "Nilai moral"), Object.entries(vals).map(([k, v]) => slider("v", k, v)), h("button", { class: "primary", onclick: () => command("npc_edit", { id: selected, personality: read("p", p), values: read("v", vals) }, () => "Disimpan") }, "Terapkan")),
            card("Buat warga baru (dewasa, rumah tangga sendiri, tanpa ikatan)", h("div", { class: "row" }, f("nc-name", "Nama", "Warga Baru"), f("nc-age", "Umur", "30", "number"), f("nc-g", "Gender (L|P)", "P"), f("nc-a", "Tertarik (L|P|LP)", "L"), f("nc-m", "Uang", "100", "number"), h("button", { onclick: async () => { try {
                    const r = await api("npc_create", { name: val("nc-name"), age: Number(val("nc-age")), gender: val("nc-g"), attracted_to: val("nc-a"), money: Number(val("nc-m")) });
                    selected = r.id;
                    await refresh(true);
                }
                catch (e) {
                    fail(e);
                } } }, "Buat"))),
        ];
    },
    async "Scenarios & Seeds"() {
        const cur = sim.loaded ? await api("config") : await api("default_config");
        const out = h("div");
        const inp = (id, label, v) => h("label", {}, `${label} `, h("input", { id, type: "number", value: v, step: "any" }));
        const num = (id) => Number(document.getElementById(id).value);
        const run = async (label, fn) => { out.replaceChildren(h("p", { class: "mute" }, `${label}…`)); try {
            out.replaceChildren(await fn());
            fail("");
        }
        catch (e) {
            out.replaceChildren();
            fail(e);
        } };
        const scen = async (config) => api("scenario_run", { config, days: num("sc-days"), seeds: num("sc-seeds"), from_seed: num("sc-from") });
        const row = (name, r) => [name, ...["alive", "avg_mood", "avg_trust", "unemployment", "price_index", "events", "steals"].map(k => n2(r.mean[k]))];
        return [
            card("Parameter skenario (dunia baru, dunia saat ini tidak berubah)", h("div", { class: "row" }, inp("sc-pop", "Populasi", Math.min(100, cur.population)), inp("sc-emp", "Tingkat kerja", cur.employment_rate), inp("sc-rain", "Hujan awal", cur.start_rainfall), inp("sc-days", "Hari", 30), inp("sc-seeds", "Jumlah seed", 3), inp("sc-from", "Seed awal", 1)), h("div", { class: "row" }, h("button", { class: "primary", onclick: () => run("Menjalankan skenario", async () => {
                    const cfg = { population: num("sc-pop"), employment_rate: num("sc-emp"), start_rainfall: num("sc-rain") };
                    const r = await scen(cfg);
                    return card("Hasil", table(["Seed", "Hidup", "Mood", "Percaya", "Menganggur", "Harga", "Event", "Mencuri", "ms"], r.rows.map((x) => [x.seed, x.alive, n2(x.avg_mood), n2(x.avg_trust), n2(x.unemployment), n2(x.price_index), x.events, x.steals, x.ms])), h("p", {}, "Rata-rata: " + Object.entries(r.mean).map(([k, v]) => `${k} ${n2(v)}`).join(" · ")));
                }) }, "Jalankan"), h("button", { onclick: () => run("Membandingkan", async () => {
                    const base = { population: num("sc-pop"), start_rainfall: num("sc-rain") };
                    const [a, b] = [await scen({ ...base, employment_rate: 0.3 }), await scen({ ...base, employment_rate: 0.9 })];
                    return card("Perbandingan: tingkat kerja 0,3 vs 0,9", table(["Skenario", "Hidup", "Mood", "Percaya", "Menganggur", "Harga", "Event", "Mencuri"], [row("kerja 0,3", a), row("kerja 0,9", b)]), h("p", { class: "mute" }, "Rata-rata atas seed yang dipilih; sampel kecil, bukan bukti statistik."));
                }) }, "Bandingkan kerja 0,3 vs 0,9"))),
            card("Manajemen seed: uji determinisme", h("p", { class: "mute" }, "Menjalankan konfigurasi dunia saat ini dua kali dari seed yang sama dan membandingkan SHA-256 seluruh keadaan."), h("div", { class: "row" }, inp("sd-hours", "Jam", 240), h("button", { onclick: () => run("Menguji", async () => { const r = await api("seed_check", { hours: num("sd-hours") }); return h("p", { class: r.identical ? "good" : "bad" }, `${r.identical ? "IDENTIK" : "BERBEDA"} · seed ${r.seed} · ${r.population} NPC · ${r.hours} jam · ${r.ms} ms · ${r.hash_a.slice(0, 16)}… / ${r.hash_b.slice(0, 16)}…`); }) }, "Uji"), h("button", { onclick: () => { const s = Math.floor(Math.random() * 1e6); view = "World Configuration"; void render().then(() => { document.getElementById("cfg-seed").value = String(s); }); } }, "Seed acak di World Configuration"))),
            card("Benchmark", h("div", { class: "row" }, inp("bm-pop", "Populasi", 100), inp("bm-days", "Hari", 5), h("button", { onclick: () => run("Mengukur", async () => { const r = await api("benchmark", { population: num("bm-pop"), days: num("bm-days") }); return table(["Populasi", "Buat (ms)", "Step (ms)", "ms/hari", "Simpan (ms)", "Ukuran simpan", "Muat (ms)"], [[r.population, r.create_ms, r.step_ms, n2(r.ms_per_sim_day), r.save_ms, r.save_bytes, r.load_ms]]); }) }, "Ukur")), h("p", { class: "mute" }, "Mengukur mesin ini, satu kali jalan; bukan rata-rata. Populasi maks. 2000.")),
            out,
        ];
    },
    async "Logs"() {
        const [log, acts] = [await api("api_log", { limit: 80 }), await api("activities", { limit: 80 })];
        return [
            card("Log panggilan API (sesi ini)", log.length ? table(["#", "Op", "Status", "ms", "Galat"], log.map((l) => [l.n, l.op, h("span", { class: l.ok ? "good" : "bad" }, l.ok ? "ok" : "gagal"), l.ms, l.error ?? ""])) : h("p", { class: "mute" }, "Belum ada.")),
            card("Aktivitas simulasi terbaru", table(["Kapan", "Jenis", "Pelaku", "Target", "Asal", "Teks"], acts.map((a) => [when(a.tick), a.kind, who(a.actor), who(a.target), `${a.source.kind}:${a.source.id}`, a.text]))),
        ];
    },
    async "World Configuration"() {
        const cfg = sim.loaded ? await api("config") : await api("default_config");
        const field = (label, key, step = "1") => h("label", {}, `${label} `, h("input", { type: "number", step, value: cfg[key], id: `cfg-${key}` }));
        const presets = await api("demography_presets");
        const current = cfg.demography ?? presets[0];
        const demoText = h("textarea", { "aria-label": "Parameter demografi (JSON)", rows: 9 }, JSON.stringify(Object.fromEntries(Object.entries(current).filter(([k]) => k !== "life_expectancy_health_1")), null, 2));
        const demoInfo = h("p", { class: "mute" });
        const showInfo = (p) => { demoInfo.textContent = `Harapan hidup yang diimplikasikan model (kesehatan penuh): ${n2(p.life_expectancy_health_1)} tahun.`; };
        const demoSel = h("select", { id: "cfg-demo", "aria-label": "Preset demografi" }, presets.map(p => h("option", { value: p.preset, selected: p.preset === current.preset ? "" : undefined }, p.preset)));
        showInfo(presets.find(p => p.preset === current.preset) ?? presets[0]);
        demoSel.addEventListener("change", () => { const p = presets.find(x => x.preset === demoSel.value); demoText.value = JSON.stringify(Object.fromEntries(Object.entries(p).filter(([k]) => k !== "life_expectancy_health_1")), null, 2); showInfo(p); });
        const adv = h("textarea", { "aria-label": "Norma dan event (JSON)" }, JSON.stringify({ norms: cfg.norms, events: cfg.events }, null, 2));
        const create = () => {
            try {
                const config = JSON.parse(adv.value);
                for (const k of ["seed", "population", "employment_rate", "social_media_rate", "start_rainfall"])
                    config[k] = Number(document.getElementById(`cfg-${k}`).value);
                for (const k of ["lifecycle", "politics"])
                    config[k] = document.getElementById(`cfg-${k}`).checked;
                config.year_days = Number(document.getElementById("cfg-year_days").value);
                config.demography = JSON.parse(demoText.value);
                if (!sim.loaded || confirm("Ganti dunia saat ini? Perubahan yang belum disimpan hilang."))
                    void command("create", { config });
            }
            catch (e) {
                fail(e);
            }
        };
        return [
            card("Parameter dunia", h("div", { class: "row" }, field("Seed", "seed"), field("Populasi", "population"), field("Tingkat kerja", "employment_rate", "0.05"), field("Pemakai medsos", "social_media_rate", "0.05"), field("Curah hujan awal", "start_rainfall", "0.05"))),
            card("Masyarakat (opsional, mati secara bawaan)", h("div", { class: "row" }, h("label", {}, h("input", { type: "checkbox", id: "cfg-lifecycle", checked: cfg.lifecycle ? "" : undefined }), " Siklus hidup (lahir/mati)"), h("label", {}, h("input", { type: "checkbox", id: "cfg-politics", checked: cfg.politics ? "" : undefined }), " Politik desa (pemilu)"), field("Hari per tahun", "year_days", "30"))),
            card("Demografi (berlaku bila siklus hidup aktif)", h("div", {}, h("div", { class: "row" }, h("label", {}, "Preset ", demoSel), demoInfo), h("p", { class: "mute" }, "Preset: standar (nilai lama), stabil, tumbuh, menua (hasil penyetelan simulasi), indonesia (bersumber data publik, lihat Help → Demografi). Ubah angka di bawah untuk kustom."), demoText)),
            card("Lanjutan: norma sosial dan definisi event (events kosong = bawaan)", adv),
            h("button", { class: "primary", onclick: create }, "Buat dunia"),
        ];
    },
};
const helpData = () => window.HSL_HELP;
const helpPages = () => helpData()?.categories.flatMap(c => c.pages) ?? [];
let helpTopic = "01-pengantar";
let helpQuery = "";
let helpBack = [];
const helpGo = (id, push = true) => {
    if (!helpPages().some(p => p.id === id))
        return;
    if (push && id !== helpTopic)
        helpBack.push(helpTopic);
    helpTopic = id;
    helpQuery = "";
    view = "Help";
    void render();
};
const slug = (t) => t.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
function inline(text) {
    const out = [];
    const re = /`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\(([^)]+)\)|(^|[\s(])\*([^*\s][^*]*?)\*(?=[\s).,;:]|$)/g;
    let last = 0, m;
    while ((m = re.exec(text))) {
        if (m.index > last)
            out.push(text.slice(last, m.index));
        if (m[1] !== undefined)
            out.push(h("code", {}, m[1]));
        else if (m[2] !== undefined)
            out.push(h("b", {}, m[2]));
        else if (m[3] !== undefined) {
            const target = m[4];
            if (target.startsWith("#") && helpPages().some(p => p.id === target.slice(1)))
                out.push(h("a", { href: "#", class: "hl", onclick: (e) => { e.preventDefault(); helpGo(target.slice(1)); } }, m[3]));
            else
                out.push(m[3] + (target.startsWith("http") ? ` (${target})` : ""));
        }
        else {
            out.push(m[5]);
            out.push(h("i", {}, m[6]));
        }
        last = m.index + m[0].length;
    }
    if (last < text.length)
        out.push(text.slice(last));
    return out;
}
const splitRow = (l) => l.trim().replace(/^\|/, "").replace(/\|$/, "").split(/(?<!\\)\|/).map(c => c.trim().replace(/\\\|/g, "|"));
/** Renderer Markdown kecil (judul, paragraf, daftar, tabel, kode). Semua teks lewat textContent, tidak ada HTML mentah. */
function renderMd(md) {
    const root = h("div", { class: "md" });
    const lines = md.replace(/\r/g, "").split("\n");
    let i = 0;
    while (i < lines.length) {
        const l = lines[i];
        if (!l.trim()) {
            i++;
            continue;
        }
        const fence = /^```(.*)$/.exec(l);
        if (fence) {
            const info = fence[1].trim();
            const buf = [];
            i++;
            while (i < lines.length && !lines[i].startsWith("```"))
                buf.push(lines[i++]);
            i++;
            const code = buf.join("\n");
            const label = info.startsWith("hss-request") ? "Permintaan API (diuji otomatis)" : info.startsWith("c verify") ? "C (dikompilasi dan dijalankan oleh pengujian)" : info || "";
            root.append(h("div", { class: "codebox" }, h("div", { class: "codebar" }, h("span", { class: "mute" }, label), h("button", { onclick: (e) => { void navigator.clipboard?.writeText(code); e.target.textContent = "Tersalin"; } }, "Salin")), h("pre", { class: "json" }, code)));
            continue;
        }
        const hd = /^(#{1,4}) (.*)$/.exec(l);
        if (hd) {
            const n = hd[1].length;
            root.append(h(`h${n + 1}`, { id: "s-" + slug(hd[2]) }, inline(hd[2])));
            i++;
            continue;
        }
        if (l.startsWith("|") && i + 1 < lines.length && /^\|[\s:|-]+\|?$/.test(lines[i + 1])) {
            const head = splitRow(l);
            i += 2;
            const rows = [];
            while (i < lines.length && lines[i].startsWith("|"))
                rows.push(splitRow(lines[i++]));
            root.append(h("div", { class: "tscroll" }, h("table", {}, h("thead", {}, h("tr", {}, head.map(c => h("th", {}, inline(c))))), h("tbody", {}, rows.map(r => h("tr", {}, r.map(c => h("td", {}, inline(c)))))))));
            continue;
        }
        const li = /^(\s*)([-*]|\d+\.) (.*)$/.exec(l);
        if (li) {
            const ordered = /\d/.test(li[2]);
            const items = [];
            while (i < lines.length) {
                const m = /^(\s*)([-*]|\d+\.) (.*)$/.exec(lines[i]);
                if (m) {
                    items.push([...inline(m[3])]);
                    i++;
                }
                else if (/^\s+\S/.test(lines[i]) && items.length) {
                    items[items.length - 1].push(" ", ...inline(lines[i].trim()));
                    i++;
                }
                else
                    break;
            }
            root.append(h(ordered ? "ol" : "ul", {}, items.map(it => h("li", {}, it))));
            continue;
        }
        const buf = [];
        while (i < lines.length && lines[i].trim() && !/^(#{1,4} |```|\|)/.test(lines[i]) && !/^(\s*)([-*]|\d+\.) /.test(lines[i]))
            buf.push(lines[i++]);
        root.append(h("p", {}, inline(buf.join(" "))));
    }
    return root;
}
function helpSearch(q) {
    const terms = q.toLowerCase().split(/\s+/).filter(t => t.length > 1);
    if (!terms.length)
        return [];
    const res = [];
    for (const page of helpPages()) {
        const body = page.md.toLowerCase(), title = page.title.toLowerCase();
        let score = 0;
        for (const t of terms) {
            if (title.includes(t))
                score += 10;
            for (const hd of page.md.matchAll(/^#{1,4} (.*)$/gm))
                if (hd[1].toLowerCase().includes(t))
                    score += 4;
            score += Math.min(8, body.split(t).length - 1);
            if (!body.includes(t)) {
                score = 0;
                break;
            }
        }
        if (score > 0) {
            const at = body.indexOf(terms[0]);
            const from = Math.max(0, at - 60);
            res.push({ page, score, snippet: (from > 0 ? "…" : "") + page.md.slice(from, at + 120).replace(/[#*`|\n]+/g, " ").trim() + "…" });
        }
    }
    return res.sort((a, b) => b.score - a.score).slice(0, 15);
}
async function helpView() {
    const data = helpData();
    if (!data)
        return [card("Help Center tidak termuat", h("p", { class: "bad" }, "help-data.js tidak ditemukan. Jalankan python3 tools/build_help.py."))];
    const v = data.version;
    let live = "";
    try {
        const r = await api("version");
        live = r.api_version === v.api && r.schema_version === v.schema ? "sesuai dengan runtime yang berjalan" : `TIDAK SESUAI dengan runtime (API ${r.api_version}, skema ${r.schema_version})`;
    }
    catch {
        live = "runtime tidak dapat diperiksa";
    }
    const searchBox = h("input", { id: "help-q", type: "search", placeholder: "Cari topik, op API, istilah…", "aria-label": "Cari dokumentasi", value: helpQuery });
    const main = h("div", { class: "help-main" });
    const toc = h("nav", { class: "help-toc", "aria-label": "Daftar isi" });
    for (const c of data.categories) {
        toc.append(h("div", { class: "help-cat" }, c.title), ...c.pages.map(p => h("button", { class: p.id === helpTopic && !helpQuery ? "on" : "", onclick: () => helpGo(p.id) }, p.title)));
    }
    const drawBody = () => {
        helpQuery = searchBox.value.trim();
        if (helpQuery) {
            const res = helpSearch(helpQuery);
            main.replaceChildren(h("h2", {}, `Hasil pencarian: ${helpQuery}`), res.length ? h("div", {}, res.map(r => h("div", { class: "hit" }, h("a", { href: "#", class: "hl", onclick: (e) => { e.preventDefault(); helpGo(r.page.id); } }, r.page.title), h("div", { class: "mute" }, r.snippet)))) : h("p", { class: "mute" }, "Tidak ada topik yang cocok."));
            return;
        }
        const page = helpPages().find(p => p.id === helpTopic) ?? helpPages()[0];
        const heads = [...page.md.matchAll(/^## (.*)$/gm)].map(m => m[1]);
        main.replaceChildren(...[
            h("div", { class: "row" }, helpBack.length ? h("button", { onclick: () => { const b = helpBack.pop(); if (b)
                    helpGo(b, false); } }, "← Kembali") : null, h("span", { class: "mute" }, `${data.categories.find(c => c.pages.includes(page))?.title} › ${page.title}`)),
            heads.length > 2 ? h("div", { class: "card" }, h("b", {}, "Di halaman ini: "), heads.map(t => h("a", { href: "#", class: "hl", onclick: (e) => { e.preventDefault(); document.getElementById("s-" + slug(t))?.scrollIntoView(); } }, t + "  "))) : null,
            renderMd(page.md)
        ].filter((x) => !!x));
    };
    searchBox.addEventListener("input", () => { drawBody(); toc.querySelectorAll("button.on").forEach(b => b.classList.remove("on")); });
    drawBody();
    return [
        h("div", { class: "row" }, searchBox, h("span", { class: "mute" }, `Versi dokumentasi ${v.docs} · aplikasi ${v.app} · API ${v.api} · skema data ${v.schema} · ABI ${v.abi} · ${live} · tersedia offline`)),
        h("div", { class: "help" }, toc, main),
    ];
}
let rendering = 0;
async function render() {
    const mine = ++rendering;
    document.getElementById("nav").replaceChildren(...Object.keys(views).sort((a, b) => Number(a === "Help") - Number(b === "Help")).map(v => h("button", { class: v === view ? "on" : "", onclick: () => { view = v; void render(); } }, v)));
    const shown = !sim.loaded && view !== "World Configuration" && view !== "Help" ? null : view;
    try {
        const body = shown ? await views[shown]() : [card("Belum ada dunia", h("p", {}, "Buat dunia di World Configuration, atau muat slot."), h("button", { class: "primary", onclick: () => command("create", { config: { population: 100, seed: 1 } }) }, "Buat 100 NPC"))];
        if (mine !== rendering)
            return;
        document.getElementById("main").replaceChildren(h("h2", {}, view), ...body.filter((x) => !!x).map(x => (x instanceof Node ? x : String(x))));
        document.getElementById("error").textContent = "";
    }
    catch (e) {
        fail(e);
    }
}
async function refresh(redraw) {
    sim = await api("status");
    if (sim.loaded)
        names = await api("names");
    if (!names[String(selected)])
        selected = 1;
    document.getElementById("clock").textContent = sim.loaded ? `${when(sim.tick)} · ${sim.population} NPC · seed ${sim.seed} · ${sim.running ? "berjalan" : "jeda"}` : "belum ada dunia";
    if (redraw)
        await render();
}
void refresh(true).catch(fail);
document.addEventListener("keydown", (e) => { if (e.key === "F1") {
    e.preventDefault();
    view = "Help";
    void render();
} });
document.getElementById("help-btn")?.addEventListener("click", () => { view = "Help"; void render(); });
// Hanya menyegarkan tampilan; jam simulasi berjalan di host. Halaman Player tidak digambar ulang (formulir tetap utuh);
// hanya panel laporan yang diperbarui. Pemain otomatis dipanggil di sini.
let ticking = false;
setInterval(async () => {
    if (ticking || !sim.loaded)
        return;
    ticking = true;
    try {
        if (autoOn && playerSel !== null)
            await autoStep(2);
        const editing = ["INPUT", "SELECT", "TEXTAREA"].includes(document.activeElement?.tagName ?? "");
        if (sim.running || autoOn)
            await refresh(!editing && !["World Configuration", "Simulation Control", "Player", "Help"].includes(view));
        if (view === "Player")
            await drawLive();
    }
    catch (e) {
        fail(e);
    }
    finally {
        ticking = false;
    }
}, 1500);
