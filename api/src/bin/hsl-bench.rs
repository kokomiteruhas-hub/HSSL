//! Benchmark dan bahan profiling.  hsl-bench [--population N] [--days D] [--seed S] [--save]
//! Mengukur waktu simulasi per hari-simulasi, simpan, dan muat. Satu kali jalan per panggilan (bukan rata-rata).
use hsl_sim::{Config, World};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str, d: u64| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (pop, days, seed) = (opt("--population", 100) as u32, opt("--days", 5), opt("--seed", 1));
    let mut cfg = Config::standard(seed, 100);
    cfg.population = pop;
    let t = Instant::now();
    let mut w = World::new(cfg).expect("config");
    let create = t.elapsed();
    let t = Instant::now();
    w.step(days * 24);
    let step = t.elapsed();
    println!("populasi {pop}, {days} hari, seed {seed}: buat {:.0} ms, simulasi {:.0} ms ({:.1} ms/hari-simulasi)", create.as_secs_f64() * 1e3, step.as_secs_f64() * 1e3, step.as_secs_f64() * 1e3 / days as f64);
    if a.iter().any(|x| x == "--hash") {
        // sidik jari seluruh keadaan: dipakai untuk membuktikan optimasi tidak mengubah hasil (bandingkan antar-versi)
        println!("sha256 keadaan: {}", hsl_api::lab::sha256_hex(hsl_persistence::export(&w).to_string().as_bytes()));
    }
    if a.iter().any(|x| x == "--save") {
        let dir = std::env::temp_dir().join(format!("hsl-bench-cli-{}", std::process::id()));
        let t = Instant::now();
        hsl_persistence::save(&w, &dir).expect("save");
        let save = t.elapsed();
        let t = Instant::now();
        let _ = hsl_persistence::load(&dir).expect("load");
        println!("simpan {:.0} ms, muat {:.0} ms", save.as_secs_f64() * 1e3, t.elapsed().as_secs_f64() * 1e3);
        let _ = std::fs::remove_dir_all(dir);
    }
}
