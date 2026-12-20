//! Simulasi jangka panjang (soak): hsl-soak [--population N] [--years Y] [--seed S] [--no-society]
//! Menjalankan dunia bertahun-tahun, memeriksa integritas tiap tahun, dan melaporkan pertumbuhan data (memori, pengetahuan, aktivitas, ukuran simpanan).
//! Keluar dengan kode 1 bila integritas gagal, populasi punah, atau ada nilai tidak hingga.
use hsl_sim::{integrity, Config, World};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str, d: u64| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (pop, years, seed) = (opt("--population", 100) as u32, opt("--years", 5), opt("--seed", 1));
    let mut cfg = Config::standard(seed, 100);
    cfg.population = pop;
    if !a.iter().any(|x| x == "--no-society") { cfg.lifecycle = true; cfg.politics = true; }
    let mut w = World::new(cfg).expect("config");
    let t0 = Instant::now();
    println!("tahun | hidup | lahir | mati | ikatan | memori | fakta | aktivitas | pemilu | mood | integritas | detik");
    let mut failed = false;
    for y in 1..=years {
        w.step(360 * 24);
        let rep = integrity::check(&w);
        let alive = w.npcs.values().filter(|n| n.alive).count();
        let mem: usize = w.npcs.values().map(|n| n.mind.memories.len()).sum();
        let facts: usize = w.npcs.values().map(|n| n.mind.knowledge.len()).sum();
        let mood = w.metrics()["avg_mood"].clone();
        let finite = hsl_persistence::export(&w).to_string().find("NaN").is_none() && !format!("{mood:?}").contains("NaN");
        println!("{y:>5} | {alive:>5} | {:>5} | {:>4} | {:>6} | {mem:>6} | {facts:>5} | {:>9} | {:>6} | {} | {} | {:.0}", w.births, w.deaths, w.bonds.len(), w.activities.len(), w.politics.history.len(), mood.to_string().chars().take(5).collect::<String>(),
            if rep.ok { "ok".to_string() } else { format!("GAGAL({})", rep.issues.first().map_or(String::new(), |i| i.code.clone())) }, t0.elapsed().as_secs_f64());
        if !rep.ok { for i in rep.issues.iter().take(5) { println!("  masalah {}: {}", i.code, i.message); } failed = true; }
        if alive == 0 { println!("populasi punah"); failed = true; }
        if !finite { println!("nilai tidak hingga terdeteksi"); failed = true; }
        if failed { break; }
    }
    let bytes = hsl_persistence::export(&w).to_string().len();
    println!("ukuran ekspor akhir: {:.1} MB", bytes as f64 / 1e6);
    std::process::exit(if failed { 1 } else { 0 });
}
