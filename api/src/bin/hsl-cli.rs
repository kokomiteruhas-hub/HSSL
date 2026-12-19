//! Simulasi tanpa GUI.  hsl-cli [--npcs N] [--days D] [--seed S] [--save DIR] [--demo-player]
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
    if args.iter().any(|a| a == "--demo-player") {
        // pemain contoh pada siang hari di lokasi paling ramai: mengobrol, membantu, menghina, mencuri; lalu waktu berjalan lagi
        w.step(14);
        let mut count = std::collections::BTreeMap::<String, usize>::new();
        for n in w.npcs.values().filter(|n| n.alive && n.activity != "sleep") { *count.entry(n.location.clone()).or_default() += 1; }
        let loc = count.into_iter().max_by_key(|x| x.1).map_or("taman".to_string(), |x| x.0);
        let pid = w.create_player("Pemain Contoh", 25, "L", "LP", &loc, 100, &[]).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
        for action in ["chat", "help", "insult", "steal"] {
            for id in w.npcs.values().filter(|n| n.alive && n.location == loc && n.activity != "sleep").map(|n| n.id).collect::<Vec<_>>() {
                let _ = w.player_act(pid, action, id, 5, None);
            }
        }
        w.step(48);
        let labels: Vec<String> = w.reputation(pid, "society").map(|r| r.labels.iter().map(|l| format!("{} ({} pihak)", l.label, l.holders)).collect()).unwrap_or_default();
        println!("pemain {pid} di {loc}: {} tindakan tercatat, reputasi: {labels:?}", w.player_log.len());
    }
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
