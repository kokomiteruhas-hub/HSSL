//! Alat kalibrasi demografi: hsl-demo [--population N] [--years Y] [--seed S] [--demography preset]
//! Menjalankan dunia dengan siklus hidup (tanpa politik), lalu tiap tahun melaporkan kelahiran, kematian, perkiraan TFR
//! (kelahiran / perempuan 18-42 × 25) dan kelayakan melahirkan (menikah, usia subur, rumah tangga mampu) agar parameter dapat disetel.
use hsl_sim::{demography::Demography, Config, World};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str, d: u64| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(d);
    let mut cfg = Config::standard(opt("--seed", 1), opt("--population", 200) as u32);
    cfg.lifecycle = true;
    cfg.year_days = opt("--year-days", 360) as u32;
    if let Some(i) = a.iter().position(|x| x == "--demography") { cfg.demography = Demography::preset(&a[i + 1]).expect("preset"); }
    let years = opt("--years", 5);
    let mut w = World::new(cfg).expect("config");
    let (mut b0, mut d0) = (0u64, 0u64);
    println!("preset {} | harapan hidup model (kesehatan 1) {:.1} th", w.config.demography.preset, w.config.demography.life_expectancy(1.0, 360));
    println!("thn | hidup | lahir | mati | TFR~ | perempuan 18-42 | menikah | kesehatan");
    for y in 1..=years {
        w.step(w.config.year_days as u64 * 24);
        let alive: Vec<_> = w.npcs.values().filter(|n| n.alive).collect();
        let women: Vec<_> = alive.iter().filter(|n| n.gender == "P" && (18..=42).contains(&n.age)).collect();
        let married = women.iter().filter(|n| w.families.spouse(n.id).is_some()).count();
        let health = alive.iter().map(|n| n.health).sum::<f64>() / alive.len().max(1) as f64;
        let (exp, elig, _) = w.birth_outlook();
        println!("   proyeksi: {exp:.1} lahir/tahun dari {elig} ibu memenuhi syarat; TFR proyeksi {:.2}", exp / women.len().max(1) as f64 * 25.0);
        println!("{y:>3} | {:>5} | {:>5} | {:>4} | {:>4.2} | {:>15} | {:>7} | {health:.3}", alive.len(), w.births - b0, w.deaths - d0, (w.births - b0) as f64 / women.len().max(1) as f64 * 25.0, women.len(), married);
        b0 = w.births; d0 = w.deaths;
    }
}
