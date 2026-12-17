//! Simulasi tanpa GUI.  hsl-cli [--npcs N] [--days D] [--seed S] [--save DIR]
use hsl_sim::{integrity, Config, World};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1));
    let num = |k: &str, d: u64| opt(k).map_or(d, |v| v.parse().unwrap_or_else(|_| { eprintln!("nilai {k} tidak valid"); std::process::exit(2) }));
    let (npcs, days, seed) = (num("--npcs", 100) as u32, num("--days", 30), num("--seed", 1));
    let mut w = World::new(Config::standard(seed, npcs)).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
    let start = std::time::Instant::now();
    w.step(days * 24);
    let secs = start.elapsed().as_secs_f64();
    let r = integrity::check(&w);
    println!("NPC {npcs}, {days} hari, seed {seed}: {secs:.2} dtk ({:.0} jam-simulasi/dtk)", (days * 24) as f64 / secs);
    println!("hidup {}, ikatan {}, pasangan {}, posting {}, event {}, aktivitas {}",
        w.npcs.values().filter(|n| n.alive).count(), w.bonds.len(),
        w.bonds.values().filter(|b| b.context == "partner" || b.context == "spouse").count() / 2,
        w.platform.posts.len(), w.event_log.len(), w.next_activity);
    println!("aksi: {:?}", w.action_counts);
    let mut ev = std::collections::BTreeMap::new();
    for e in &w.event_log { *ev.entry(format!("{}({})", e.def, e.cause.kind)).or_insert(0) += 1; }
    println!("event: {ev:?}");
    println!("kas usaha relatif {:.2}", w.metrics()["business_cash"]);
    if let Some(d) = w.history.last() { println!("hari terakhir: mood {:.2}, trust {:.2}, pengangguran {:.2}, harga {:.2}", d.avg_mood, d.avg_trust, d.unemployment, d.price_index); }
    println!("integritas: {} ({} pemeriksaan, {} masalah)", if r.ok { "LOLOS" } else { "GAGAL" }, r.checked, r.issues.len());
    for i in r.issues.iter().take(10) { println!("  {}: {}", i.code, i.message); }
    if let Some(dir) = opt("--save") {
        match hsl_persistence::save(&w, std::path::Path::new(dir)) { Ok(s) => println!("disimpan: {s:?}"), Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    if !r.ok { std::process::exit(1) }
}
