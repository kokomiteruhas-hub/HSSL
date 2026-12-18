//! Evaluasi perilaku terhadap documentation/research/KRITERIA.md.  hsl-eval [--seeds N]
use hsl_sim::{Config, World};
use std::collections::{BTreeMap, BTreeSet};

fn pearson(p: &[(f64, f64)]) -> f64 {
    let n = p.len() as f64;
    let (mx, my) = (p.iter().map(|v| v.0).sum::<f64>() / n, p.iter().map(|v| v.1).sum::<f64>() / n);
    let (mut sxy, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for (x, y) in p { sxy += (x - mx) * (y - my); sx += (x - mx).powi(2); sy += (y - my).powi(2); }
    if sx == 0.0 || sy == 0.0 { 0.0 } else { sxy / (sx * sy).sqrt() }
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
fn row(id: &str, value: String, pass: Option<bool>) {
    println!("| {id} | {value} | {} |", match pass { Some(true) => "LULUS", Some(false) => "GAGAL", None => "info" });
}

#[derive(Default)]
struct Tally { social: f64, hours: f64, pro: f64, anti: f64, wrong: f64 }

/// Jalankan per jam dan catat aksi tiap NPC (riwayat dunia dibatasi, jadi dihitung di sini).
fn observe(cfg: Config, days: u64) -> (World, BTreeMap<u32, Tally>) {
    let mut w = World::new(cfg).expect("config");
    let mut t: BTreeMap<u32, Tally> = BTreeMap::new();
    for _ in 0..days * 24 {
        w.step(1);
        for n in w.npcs.values().filter(|n| n.alive) {
            let e = t.entry(n.id).or_default();
            let a = n.activity.as_str();
            e.hours += 1.0;
            if ["chat", "gossip", "flirt", "date", "post"].contains(&a) { e.social += 1.0; }
            if ["help", "comfort", "gift", "apologize"].contains(&a) { e.pro += 1.0; }
            if ["argue", "insult", "steal"].contains(&a) { e.anti += 1.0; }
            if ["insult", "steal"].contains(&a) { e.wrong += 1.0; }
        }
    }
    (w, t)
}

fn engine_checks() {
    use hsl_love::{Bond, Temperament};
    use hsl_moral::{aftermath, Values, Verdict};
    use hsl_npc::{memory, Mind};
    let mut rng = hsl_shared::Rng::new(1);

    let mut mind = Mind::new(1, &mut rng);
    mind.personality.neuroticism = 0.5;
    for k in ["sadness", "anger", "fear"] { mind.emotions.add(k, 1.0); }
    let start = mind.emotions.clone();
    let mut half = BTreeMap::new();
    for h in 1..=500 {
        mind.tick(1.0);
        mind.needs.food = 1.0;
        mind.needs.energy = 1.0;
        for k in ["sadness", "anger", "fear"] { if mind.emotions.get(k) <= start.get(k) / 2.0 { half.entry(k).or_insert(h); } }
    }
    row("N3", format!("{half:?} jam"), Some(half["sadness"] > half["anger"] && half["sadness"] > half["fear"]));

    let mut m = Mind::new(2, &mut rng);
    memory::remember(&mut m, 0, "x", None, 0.5, 0.5, "init");
    let r: Vec<f64> = (0..=6).map(|d| memory::retention(&m.memories[0], d * 24)).collect();
    let mono = r.windows(2).all(|w| w[1] < w[0]);
    row("N4", format!("R hari0={:.2} hari1={:.2} hari6={:.2}", r[0], r[1], r[6]), Some(mono && r[0] - r[1] > r[1] - r[6]));

    let mut m = Mind::new(3, &mut rng);
    m.personality.openness = 0.5;
    let mut reps = 0;
    while m.learned.get("a").copied().unwrap_or(0.0) < 0.95 { m.learn("a", 1.0); reps += 1; }
    row("N5", format!("{reps} pengulangan"), Some((18..=254).contains(&reps)));

    let t = Temperament { extraversion: 0.5, agreeableness: 0.5, neuroticism: 0.5, openness: 0.5 };
    let mut b = Bond::new(1, 2, "acquaintance", 0);
    let mut n = 0;
    while b.context != "friend" && n < 5000 { n += 1; b.apply("chat", 1.0, &t, n, "init").unwrap(); }
    row("L2", format!("{n} percakapan (intensitas penuh)"), Some((40..=200).contains(&n)));

    let keep = |ctx: &str| { let mut b = Bond::new(1, 2, ctx, 0); b.affection = 0.6; for _ in 0..180 { b.decay(1.0); } b.affection };
    let (fam, fr) = (keep("family"), keep("friend"));
    row("L3", format!("keluarga {fam:.2}, teman {fr:.2}"), Some(fam > fr));

    let mut chronic = 0;
    for _ in 0..1000 {
        let t = Temperament { extraversion: rng.f(), agreeableness: rng.f(), neuroticism: rng.f(), openness: rng.f() };
        let mut b = Bond::new(1, 2, "spouse", 0);
        b.apply("lost", 1.0, &t, 0, "init").unwrap();
        let g0 = b.grief;
        for _ in 0..180 { b.decay_with(1.0, t.neuroticism); }
        if b.grief >= 0.3 * g0 { chronic += 1; }
    }
    let share = chronic as f64 / 1000.0;
    row("L4", format!("{:.1}% berduka lama", share * 100.0), Some((0.05..=0.30).contains(&share)));

    let v = Values { empathy: 0.6, honesty: 0.6, fairness: 0.6, loyalty: 0.6, responsibility: 0.6, principle: 0.6 };
    let plain = Verdict { score: -0.6, ..Default::default() };
    let excused = Verdict { justification: Some("x".into()), ..plain.clone() };
    let (a, b) = (aftermath(&v, &plain, 0).guilt, aftermath(&v, &excused, 0).guilt);
    row("M1", format!("{b:.2} vs {a:.2}"), Some(b < a));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: u64 = args.iter().position(|a| a == "--seeds").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(10);
    let from: u64 = args.iter().position(|a| a == "--from").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(1);
    println!("| ID | Hasil (seed {from}-{}) | Status |\n|---|---|---|", from + seeds - 1);
    engine_checks();

    let (mut n1, mut n2, mut m2, mut l1, mut m3, mut e3) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for seed in from..from + seeds {
        let (w, t) = observe(Config::standard(seed, 100), 30);
        let p = |id: &u32| &w.npcs[id].mind.personality;
        n1.push(pearson(&t.iter().map(|(id, x)| (p(id).extraversion, x.social / x.hours)).collect::<Vec<_>>()));
        n2.push(pearson(&t.iter().filter(|(_, x)| x.pro + x.anti > 0.0).map(|(id, x)| (p(id).agreeableness, x.pro / (x.pro + x.anti))).collect::<Vec<_>>()));
        m2.push(pearson(&t.iter().map(|(id, x)| (w.npcs[id].age as f64, x.wrong / x.hours)).collect::<Vec<_>>()));
        m3.push(t.values().filter(|x| x.wrong > 0.0).count() as f64 / t.len() as f64);
        let friends: Vec<_> = w.bonds.values().filter(|b| b.affection > 0.4 && w.families.relation(b.from, b.to).is_none()).collect();
        let both = friends.iter().filter(|b| w.bonds.get(&format!("{}>{}", b.to, b.from)).is_some_and(|r| r.affection > 0.4)).count();
        l1.push(both as f64 / friends.len().max(1) as f64);
        let mut spread: BTreeMap<&String, usize> = BTreeMap::new();
        for n in w.npcs.values() { for k in n.mind.knowledge.keys() { *spread.entry(k).or_default() += 1; } }
        let mut s: Vec<usize> = spread.values().copied().collect();
        s.sort_unstable();
        if !s.is_empty() { e3.push(s[s.len() - 1] as f64 / s[s.len() / 2].max(1) as f64); }
    }
    let range = |v: &[f64]| format!("rata-rata {:.2} (min {:.2}, maks {:.2})", mean(v), v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max));
    row("N1", range(&n1), Some((0.20..=0.65).contains(&mean(&n1))));
    row("N2", range(&n2), Some((0.25..=0.75).contains(&mean(&n2))));
    row("L1", range(&l1), Some((0.30..=0.65).contains(&mean(&l1))));
    row("M2", range(&m2), Some(mean(&m2) < -0.05));
    row("M3", range(&m3), None);
    row("E3", range(&e3), Some(mean(&e3) >= 5.0));

    if args.iter().any(|a| a == "--quick") { return; }
    let theft = |rate: f64| (from..from + seeds).map(|s| {
        let mut c = Config::standard(s, 100);
        c.employment_rate = rate;
        let (w, _) = observe(c, 30);
        w.action_counts.get("steal").copied().unwrap_or(0) as f64 / 3000.0
    }).collect::<Vec<_>>();
    let (poor, rich) = (mean(&theft(0.3)), mean(&theft(0.9)));
    row("M4", format!("kerja 0,3: {poor:.4}; kerja 0,9: {rich:.4}"), Some(poor > rich));

    let mut seen: BTreeMap<String, usize> = hsl_events::default_defs().into_iter().map(|d| (d.id, 0)).collect();
    let (mut ok, mut total) = (0, 0);
    for seed in from..from + seeds {
        let mut w = World::new(Config::standard(seed, 100)).expect("config");
        w.step(90 * 24);
        for e in &w.event_log { total += 1; if !e.cause.conditions.is_empty() { ok += 1; } }
        for d in w.event_log.iter().map(|e| e.def.clone()).collect::<BTreeSet<_>>() { *seen.entry(d).or_default() += 1; }
    }
    row("E1", format!("{ok}/{total}"), Some(ok == total && total > 0));
    let dead: Vec<_> = seen.iter().filter(|(_, &n)| n < 2).collect();
    row("E2", format!("di bawah 2 seed: {dead:?}"), Some(dead.is_empty()));

    // E4 (berlaku sejak 2026-12-18): laju banjir per evaluasi 6 jam menurut curah hujan saat evaluasi.
    // Ukuran lama (hujan awal 0,8 vs 0,1) dilaporkan di HASIL.md: hujan kembali ke rata-rata musim dalam ~1 hari.
    let (mut wet_n, mut wet_f, mut dry_n, mut dry_f) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for seed in from..from + seeds {
        let mut w = World::new(Config::standard(seed, 100)).expect("config");
        for _ in 0..30 * 4 {
            let rain = w.weather.rainfall;
            let before = w.event_log.iter().filter(|e| e.def == "flood").count();
            w.step(6);
            let new = (w.event_log.iter().filter(|e| e.def == "flood").count() - before) as f64;
            if rain >= 0.6 { wet_n += 1.0; wet_f += new } else { dry_n += 1.0; dry_f += new }
        }
    }
    let (wet, dry) = (wet_f / wet_n.max(1.0), dry_f / dry_n.max(1.0));
    row("E4", format!("banjir/evaluasi: hujan>=0,6 {wet:.4} (n={wet_n}); hujan<0,6 {dry:.4} (n={dry_n})"), Some(wet > dry));
}
