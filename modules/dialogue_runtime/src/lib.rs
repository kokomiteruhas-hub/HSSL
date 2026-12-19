//! Narrative & Dialogue Runtime: modul pendukung SDK, BUKAN engine kelima.
//!
//! Tanggung jawab: mengevaluasi syarat, memilih baris dialog yang cocok dengan konteks NPC (emosi, kebutuhan, kepribadian, hubungan,
//! memori, pengetahuan, reputasi), mengelola percabangan, dan mencegah pengulangan. Teks, alur cerita, quest, dan story flag
//! dimiliki game; modul ini tidak menulis cerita, tidak memakai LLM, dan deterministik (seed dari pemanggil).
//! Modul murni: tidak membaca dunia simulasi sendiri. Konteks (`Value`) disusun oleh pemanggil, mis. `World::dialogue_context`.
use hsl_shared::{record, Value};
use std::collections::BTreeSet;

/// Akar jalur yang sah dalam syarat dan placeholder.
pub const ROOTS: [&str; 8] = ["speaker", "listener", "relationship", "memory", "knowledge", "time", "world", "flags"];
const OPS: [&str; 10] = ["==", "!=", "<", "<=", ">", ">=", "in", "contains", "exists", "between"];

record!(pub struct Choice { pub id: String, pub text: String, pub next: String, pub when: Value });
record!(pub struct Line {
    pub id: String, pub topic: String, pub text: String,
    /// pohon syarat (`all`/`any`/`not` atau daun `{path, op, value}`); Null = selalu berlaku
    pub when: Value,
    /// prioritas lebih tinggi menang lebih dulu
    pub priority: i64,
    pub weight: f64,
    /// jam simulasi sebelum pembicara yang sama boleh mengucapkan baris ini lagi
    pub cooldown_hours: u64,
    /// hanya sekali per pembicara
    pub once: bool,
    /// hanya sekali per pasangan pembicara-lawan bicara
    pub once_per_listener: bool,
    pub requires_flags: Vec<String>, pub forbids_flags: Vec<String>,
    /// flag yang disarankan agar diatur game setelah baris diucapkan (HSS tidak menyimpannya)
    pub sets_flags: Vec<String>,
    pub tags: Vec<String>,
    /// saran aksi simulasi (mis. "comfort"); tidak dijalankan otomatis
    pub suggested_action: String,
    pub choices: Vec<Choice>,
});
record!(pub struct Library { pub id: String, pub version: i64, pub lines: Vec<Line> });
record!(pub struct HistoryEntry { pub tick: u64, pub speaker: u32, pub listener: u32, pub library: String, pub line: String, pub topic: String, pub choice: String });
record!(pub struct Spoken { pub id: String, pub text: String, pub topic: String, pub sets_flags: Vec<String>, pub tags: Vec<String>, pub suggested_action: String, pub choices: Vec<Choice> });
record!(pub struct Selection {
    pub line: Option<Spoken>,
    /// jumlah baris yang lolos syarat sebelum filter pengulangan
    pub eligible: u32,
    /// true bila semua kandidat sedang terkena anti-pengulangan dan yang paling lama tidak dipakai dipilih
    pub repeated: bool,
    pub warnings: Vec<String>,
});

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> { v.get(k) }
fn num(v: &Value) -> Option<f64> { match v { Value::Int(n) => Some(*n as f64), Value::Num(n) => Some(*n), _ => None } }
fn strs(v: Option<&Value>, what: &str, errs: &mut Vec<String>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => vec![],
        Some(Value::Arr(a)) => a.iter().filter_map(|x| match x { Value::Str(s) => Some(s.clone()), _ => { errs.push(format!("{what}: elemen harus string")); None } }).collect(),
        _ => { errs.push(format!("{what}: harus array string")); vec![] }
    }
}

impl Library {
    /// Baca pustaka dialog dari JSON dengan nilai bawaan; mengembalikan semua kesalahan sekaligus.
    pub fn parse(v: &Value) -> Result<Library, Vec<String>> {
        let mut errs = vec![];
        let id = v.str_of("id").unwrap_or("").to_string();
        if id.is_empty() { errs.push("pustaka: id wajib".into()); }
        let version = v.int_of("version").unwrap_or(1);
        let mut lines = vec![];
        match v.get("lines") {
            Some(Value::Arr(arr)) => for (i, l) in arr.iter().enumerate() {
                let lid = l.str_of("id").unwrap_or("").to_string();
                let tag = if lid.is_empty() { format!("baris #{i}") } else { format!("baris {lid}") };
                if lid.is_empty() { errs.push(format!("{tag}: id wajib")); }
                let topic = l.str_of("topic").unwrap_or("").to_string();
                if topic.is_empty() { errs.push(format!("{tag}: topic wajib")); }
                let text = l.str_of("text").unwrap_or("").to_string();
                if text.is_empty() { errs.push(format!("{tag}: text wajib")); }
                let weight = get(l, "weight").and_then(num).unwrap_or(1.0);
                if weight <= 0.0 { errs.push(format!("{tag}: weight harus > 0")); }
                let mut choices = vec![];
                if let Some(Value::Arr(cs)) = l.get("choices") {
                    for (j, c) in cs.iter().enumerate() {
                        let (cid, ctext, next) = (c.str_of("id").unwrap_or(""), c.str_of("text").unwrap_or(""), c.str_of("next").unwrap_or(""));
                        if cid.is_empty() || ctext.is_empty() { errs.push(format!("{tag}: pilihan #{j} butuh id dan text")); }
                        choices.push(Choice { id: cid.into(), text: ctext.into(), next: next.into(), when: c.get("when").cloned().unwrap_or(Value::Null) });
                    }
                }
                lines.push(Line {
                    id: lid, topic, text,
                    when: l.get("when").cloned().unwrap_or(Value::Null),
                    priority: l.int_of("priority").unwrap_or(0), weight,
                    cooldown_hours: l.int_of("cooldown_hours").unwrap_or(0).max(0) as u64,
                    once: matches!(l.get("once"), Some(Value::Bool(true))),
                    once_per_listener: matches!(l.get("once_per_listener"), Some(Value::Bool(true))),
                    requires_flags: strs(l.get("requires_flags"), &format!("{tag}.requires_flags"), &mut errs),
                    forbids_flags: strs(l.get("forbids_flags"), &format!("{tag}.forbids_flags"), &mut errs),
                    sets_flags: strs(l.get("sets_flags"), &format!("{tag}.sets_flags"), &mut errs),
                    tags: strs(l.get("tags"), &format!("{tag}.tags"), &mut errs),
                    suggested_action: l.str_of("suggested_action").unwrap_or("").to_string(),
                    choices,
                });
            },
            _ => errs.push("pustaka: lines harus array".into()),
        }
        if errs.is_empty() { Ok(Library { id, version, lines }) } else { Err(errs) }
    }

    pub fn line(&self, id: &str) -> Option<&Line> { self.lines.iter().find(|l| l.id == id) }

    /// Pemeriksaan statis: id ganda, syarat tidak sah, rujukan pilihan putus, placeholder tidak dikenal, pilihan ganda id sama.
    /// Mengembalikan (kesalahan yang memblokir impor, peringatan).
    pub fn validate(&self) -> (Vec<String>, Vec<String>) {
        let (mut errs, mut warns) = (vec![], vec![]);
        let mut seen = BTreeSet::new();
        for l in &self.lines {
            if !seen.insert(l.id.clone()) { errs.push(format!("baris {}: id ganda", l.id)); }
            check_condition(&l.when, &format!("baris {}", l.id), &mut errs);
            check_template(&l.text, &format!("baris {}", l.id), &mut errs);
            let mut cids = BTreeSet::new();
            for c in &l.choices {
                if !cids.insert(c.id.clone()) { errs.push(format!("baris {}: id pilihan ganda {}", l.id, c.id)); }
                if !c.next.is_empty() && self.line(&c.next).is_none() { errs.push(format!("baris {}: pilihan {} merujuk baris tidak ada ({})", l.id, c.id, c.next)); }
                check_condition(&c.when, &format!("baris {} pilihan {}", l.id, c.id), &mut errs);
                check_template(&c.text, &format!("baris {} pilihan {}", l.id, c.id), &mut errs);
            }
            if l.once && l.cooldown_hours > 0 { warns.push(format!("baris {}: cooldown tidak berarti bersama once", l.id)); }
        }
        // topik tanpa baris cadangan (tanpa syarat dan tanpa flag): dapat berujung tanpa ucapan
        let topics: BTreeSet<&str> = self.lines.iter().map(|l| l.topic.as_str()).collect();
        for t in topics {
            let fallback = self.lines.iter().any(|l| l.topic == t && l.when == Value::Null && l.requires_flags.is_empty() && !l.once && !l.once_per_listener);
            if !fallback { warns.push(format!("topik {t}: tidak ada baris cadangan tanpa syarat; konteks tertentu bisa tidak mendapat ucapan")); }
        }
        (errs, warns)
    }
}

fn check_condition(c: &Value, at: &str, errs: &mut Vec<String>) {
    match c {
        Value::Null => {}
        Value::Obj(m) => {
            if let Some(Value::Arr(a)) = m.get("all").or(m.get("any")) { for x in a { check_condition(x, at, errs); } }
            else if let Some(x) = m.get("not") { check_condition(x, at, errs); }
            else if let Some(Value::Str(path)) = m.get("path") {
                let root = path.split('.').next().unwrap_or("");
                if !ROOTS.contains(&root) { errs.push(format!("{at}: akar jalur tidak dikenal '{root}' ({path})")); }
                match m.get("op") {
                    Some(Value::Str(op)) if OPS.contains(&op.as_str()) => {
                        if op != "exists" && !m.contains_key("value") { errs.push(format!("{at}: operator {op} butuh value ({path})")); }
                        if op == "between" && !matches!(m.get("value"), Some(Value::Arr(a)) if a.len() == 2 && a.iter().all(|x| num(x).is_some())) { errs.push(format!("{at}: between butuh [bawah, atas] ({path})")); }
                        if op == "in" && !matches!(m.get("value"), Some(Value::Arr(_))) { errs.push(format!("{at}: in butuh array ({path})")); }
                    }
                    _ => errs.push(format!("{at}: operator tidak sah pada {path} (pilihan: {})", OPS.join(" "))),
                }
            } else { errs.push(format!("{at}: syarat harus berisi all/any/not atau path+op")); }
        }
        _ => errs.push(format!("{at}: syarat harus objek")),
    }
}

fn placeholders(t: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else { break };
        out.push(rest[i + 1..i + j].to_string());
        rest = &rest[i + j + 1..];
    }
    out
}

fn check_template(t: &str, at: &str, errs: &mut Vec<String>) {
    for p in placeholders(t) {
        if !ROOTS.contains(&p.split('.').next().unwrap_or("")) { errs.push(format!("{at}: placeholder tidak dikenal {{{p}}}")); }
    }
}

/// Telusuri jalur bertitik pada konteks; kunci numerik dipakai sebagai indeks array.
pub fn resolve<'a>(ctx: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = ctx;
    for part in path.split('.') {
        cur = match cur {
            Value::Obj(m) => m.get(part)?,
            Value::Arr(a) => a.get(part.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn eq(a: &Value, b: &Value) -> bool {
    match (num(a), num(b)) { (Some(x), Some(y)) => (x - y).abs() < 1e-9, _ => a == b }
}

/// Evaluasi syarat. Mengembalikan (lolos, jumlah daun yang terpenuhi). Jumlah daun = kekhususan: syarat lebih spesifik menang.
pub fn eval(cond: &Value, ctx: &Value) -> (bool, u32) {
    let Value::Obj(m) = cond else { return (true, 0) };
    if let Some(Value::Arr(a)) = m.get("all") {
        let mut n = 0;
        for x in a { let (ok, k) = eval(x, ctx); if !ok { return (false, 0); } n += k; }
        return (true, n);
    }
    if let Some(Value::Arr(a)) = m.get("any") {
        let best = a.iter().map(|x| eval(x, ctx)).filter(|r| r.0).map(|r| r.1).max();
        return (best.is_some(), best.unwrap_or(0));
    }
    if let Some(x) = m.get("not") { return (!eval(x, ctx).0, 1); }
    let (Some(Value::Str(path)), Some(Value::Str(op))) = (m.get("path"), m.get("op")) else { return (false, 0) };
    let found = resolve(ctx, path);
    let val = m.get("value").unwrap_or(&Value::Null);
    let ok = match (op.as_str(), found) {
        ("exists", f) => f.is_some_and(|v| *v != Value::Null),
        (_, None) | (_, Some(Value::Null)) => false,
        ("==", Some(v)) => eq(v, val),
        ("!=", Some(v)) => !eq(v, val),
        ("<", Some(v)) => matches!((num(v), num(val)), (Some(a), Some(b)) if a < b),
        ("<=", Some(v)) => matches!((num(v), num(val)), (Some(a), Some(b)) if a <= b),
        (">", Some(v)) => matches!((num(v), num(val)), (Some(a), Some(b)) if a > b),
        (">=", Some(v)) => matches!((num(v), num(val)), (Some(a), Some(b)) if a >= b),
        ("between", Some(v)) => match (num(v), val) { (Some(x), Value::Arr(r)) if r.len() == 2 => matches!((num(&r[0]), num(&r[1])), (Some(lo), Some(hi)) if x >= lo && x <= hi), _ => false },
        ("in", Some(v)) => matches!(val, Value::Arr(a) if a.iter().any(|x| eq(v, x))),
        ("contains", Some(Value::Arr(a))) => a.iter().any(|x| eq(x, val)),
        ("contains", Some(Value::Str(s))) => matches!(val, Value::Str(t) if s.contains(t.as_str())),
        ("contains", Some(Value::Obj(o))) => matches!(val, Value::Str(k) if o.contains_key(k)),
        _ => false,
    };
    (ok, ok as u32)
}

fn flag_set(ctx: &Value, name: &str) -> bool { matches!(resolve(ctx, &format!("flags.{name}")), Some(Value::Bool(true))) || matches!(resolve(ctx, &format!("flags.{name}")), Some(v) if num(v).is_some_and(|n| n != 0.0)) }

fn fmt_value(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(), Value::Int(n) => n.to_string(), Value::Bool(b) => b.to_string(),
        Value::Num(n) => format!("{:.2}", n), _ => String::new(),
    }
}

/// Ganti `{jalur}` dengan nilai konteks; jalur yang tidak ada menghasilkan peringatan dan teks kosong.
pub fn render(text: &str, ctx: &Value, warnings: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else { out.push_str(&rest[i..]); rest = ""; break };
        let path = &rest[i + 1..i + j];
        match resolve(ctx, path) {
            Some(v) if *v != Value::Null => out.push_str(&fmt_value(v)),
            _ => warnings.push(format!("placeholder {{{path}}} tidak ada di konteks")),
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

/// Seberapa baru baris dipakai oleh pembicara: (indeks terakhir dari ujung, jumlah pemakaian dalam 20 ucapan terakhir). None = belum pernah.
fn usage(history: &[HistoryEntry], speaker: u32, lib: &str, line: &str) -> Option<(usize, usize)> {
    let mine: Vec<&HistoryEntry> = history.iter().filter(|h| h.speaker == speaker && h.choice.is_empty()).collect();
    let last = mine.iter().rposition(|h| h.library == lib && h.line == line)?;
    let recent = mine.iter().rev().take(20).filter(|h| h.library == lib && h.line == line).count();
    Some((mine.len() - 1 - last, recent))
}

/// Maksimum jumlah ucapan terakhir pembicara yang dianggap "baru saja" diucapkan; dipersempit menjadi (jumlah kandidat − 1) agar selalu ada pilihan.
pub const RECENT_WINDOW: usize = 3;

fn recently_said(history: &[HistoryEntry], speaker: u32, lib: &str, line: &str, window: usize) -> bool {
    history.iter().filter(|h| h.speaker == speaker && h.choice.is_empty()).rev().take(window).any(|h| h.library == lib && h.line == line)
}

fn blocked(l: &Line, lib: &str, history: &[HistoryEntry], speaker: u32, listener: u32, now: u64) -> bool {
    let same = |h: &&HistoryEntry| h.library == lib && h.line == l.id && h.speaker == speaker && h.choice.is_empty();
    if l.once && history.iter().any(|h| same(&h)) { return true; }
    if l.once_per_listener && history.iter().any(|h| same(&h) && h.listener == listener) { return true; }
    if l.cooldown_hours > 0 && history.iter().any(|h| same(&h) && now.saturating_sub(h.tick) < l.cooldown_hours) { return true; }
    false
}

fn spoken(l: &Line, ctx: &Value, warnings: &mut Vec<String>) -> Spoken {
    let choices = l.choices.iter().filter(|c| eval(&c.when, ctx).0).map(|c| Choice { text: render(&c.text, ctx, warnings), ..c.clone() }).collect();
    Spoken { id: l.id.clone(), text: render(&l.text, ctx, warnings), topic: l.topic.clone(), sets_flags: l.sets_flags.clone(), tags: l.tags.clone(), suggested_action: l.suggested_action.clone(), choices }
}

/// Seleksi kontekstual: lolos syarat dan flag → buang yang kena anti-pengulangan keras (once/cooldown) → prioritas → kekhususan →
/// undian berbobot dengan penalti pemakaian terbaru. Bila semua kandidat terkena pengulangan keras, yang paling lama tidak dipakai dipilih
/// dan `repeated` bernilai true.
pub fn select(lib: &Library, topic: Option<&str>, ctx: &Value, history: &[HistoryEntry], speaker: u32, listener: u32, now: u64, seed: u64) -> Selection {
    let mut warnings = vec![];
    let mut elig: Vec<(&Line, u32)> = vec![];
    for l in lib.lines.iter().filter(|l| topic.is_none_or(|t| l.topic == t)) {
        if !l.requires_flags.iter().all(|f| flag_set(ctx, f)) || l.forbids_flags.iter().any(|f| flag_set(ctx, f)) { continue; }
        let (ok, spec) = eval(&l.when, ctx);
        if ok { elig.push((l, spec)); }
    }
    let eligible = elig.len() as u32;
    let fresh: Vec<(&Line, u32)> = elig.iter().copied().filter(|(l, _)| !blocked(l, &lib.id, history, speaker, listener, now)).collect();
    // jendela lunak: baris yang baru saja diucapkan pembicara ini (RECENT_WINDOW ucapan terakhir) ditunda selama masih ada alternatif lain,
    // sehingga baris paling spesifik tidak diulang terus-menerus
    let fresh = {
        let window = RECENT_WINDOW.min(fresh.len().saturating_sub(1));
        let others: Vec<(&Line, u32)> = fresh.iter().copied().filter(|(l, _)| !recently_said(history, speaker, &lib.id, &l.id, window)).collect();
        if others.is_empty() { fresh } else { others }
    };
    let (pool, repeated) = if fresh.is_empty() { (elig.clone(), !elig.is_empty()) } else { (fresh, false) };
    if pool.is_empty() { return Selection { line: None, eligible, repeated: false, warnings }; }
    let chosen: &Line = if repeated {
        // yang paling lama tidak dipakai (usage None dianggap paling lama; tidak mungkin di sini karena terblokir berarti pernah dipakai)
        pool.iter().max_by_key(|(l, spec)| (usage(history, speaker, &lib.id, &l.id).map_or(usize::MAX, |u| u.0), l.priority, *spec)).unwrap().0
    } else {
        let top = pool.iter().map(|(l, s)| (l.priority, *s)).max().unwrap();
        let tied: Vec<&Line> = pool.iter().filter(|(l, s)| (l.priority, *s) == top).map(|(l, _)| *l).collect();
        let weights: Vec<f64> = tied.iter().map(|l| {
            let recent = usage(history, speaker, &lib.id, &l.id).map_or(0, |u| u.1);
            l.weight * 0.5f64.powi(recent as i32)
        }).collect();
        let total: f64 = weights.iter().sum();
        // SplitMix64 satu langkah: deterministik dari seed pemanggil
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let mut r = (z >> 11) as f64 / (1u64 << 53) as f64 * total;
        let mut pick = tied[tied.len() - 1];
        for (l, w) in tied.iter().zip(&weights) { if r < *w { pick = l; break; } r -= w; }
        pick
    };
    let line = spoken(chosen, ctx, &mut warnings);
    Selection { line: Some(line), eligible, repeated, warnings }
}

/// Lanjutkan percabangan: pilihan `choice` pada baris `from` mengarah ke baris berikutnya (syaratnya dievaluasi ulang).
pub fn advance(lib: &Library, from: &str, choice: &str, ctx: &Value) -> Result<Selection, String> {
    let l = lib.line(from).ok_or_else(|| format!("baris {from} tidak ada"))?;
    let c = l.choices.iter().find(|c| c.id == choice).ok_or_else(|| format!("baris {from} tidak punya pilihan {choice}"))?;
    if !eval(&c.when, ctx).0 { return Err(format!("pilihan {choice} tidak tersedia pada konteks ini")); }
    if c.next.is_empty() { return Ok(Selection { line: None, eligible: 0, repeated: false, warnings: vec![] }); }
    let next = lib.line(&c.next).ok_or_else(|| format!("baris {} tidak ada", c.next))?;
    let mut warnings = vec![];
    let ok = eval(&next.when, ctx).0 && next.requires_flags.iter().all(|f| flag_set(ctx, f)) && !next.forbids_flags.iter().any(|f| flag_set(ctx, f));
    if !ok { warnings.push(format!("baris tujuan {} tidak memenuhi syaratnya pada konteks ini", next.id)); return Ok(Selection { line: None, eligible: 0, repeated: false, warnings }); }
    Ok(Selection { line: Some(spoken(next, ctx, &mut warnings)), eligible: 1, repeated: false, warnings })
}

/// Penjelasan seleksi untuk pengujian narasi: mengapa tiap baris lolos atau gugur.
pub fn explain(lib: &Library, topic: Option<&str>, ctx: &Value, history: &[HistoryEntry], speaker: u32, listener: u32, now: u64) -> Vec<Value> {
    lib.lines.iter().filter(|l| topic.is_none_or(|t| l.topic == t)).map(|l| {
        let reason = if let Some(f) = l.requires_flags.iter().find(|f| !flag_set(ctx, f)) { format!("flag wajib belum ada: {f}") }
            else if let Some(f) = l.forbids_flags.iter().find(|f| flag_set(ctx, f)) { format!("flag terlarang aktif: {f}") }
            else if !eval(&l.when, ctx).0 { "syarat tidak terpenuhi".to_string() }
            else if blocked(l, &lib.id, history, speaker, listener, now) { "kena anti-pengulangan (once/cooldown)".to_string() }
            else { "lolos".to_string() };
        Value::obj([("line", Value::Str(l.id.clone())), ("passed", Value::Bool(reason == "lolos")), ("reason", Value::Str(reason))])
    }).collect()
}

