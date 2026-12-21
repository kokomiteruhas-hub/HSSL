//! Demografi yang dapat diatur: peluang lahir (menurut jumlah anak dan usia ibu) dan risiko kematian (menurut usia).
//! Nilai bawaan (`standar`) persis nilai yang sebelumnya tertanam di kode, sehingga dunia lama tidak berubah.
//! Preset lain adalah kumpulan parameter; asal setiap angka dicatat di documentation/DEMOGRAPHY.md.
use hsl_shared::{Json, Result, Value};

/// Parameter demografi. Hanya berlaku bila `Config.lifecycle` aktif.
#[derive(Clone, Debug, PartialEq)]
pub struct Demography {
    /// nama preset asal: standar | stabil | tumbuh | menua | indonesia | kustom
    pub preset: String,
    /// peluang lahir per tahun untuk pasangan yang sudah punya 0, 1, 2, 3+ anak (ibu berusia subur, rumah tangga mampu)
    pub birth_rates: Vec<f64>,
    /// pengali peluang lahir menurut usia ibu: 18-24, 25-29, 30-34, 35-39, 40-42
    pub birth_age_curve: Vec<f64>,
    /// jarak minimal antar kelahiran (tahun)
    pub birth_gap_years: f64,
    /// risiko kematian tahunan Gompertz: base · e^(slope · usia), dikali faktor kesehatan
    pub mortality_base: f64,
    pub mortality_slope: f64,
    /// tambahan risiko kematian tahunan pada usia 0
    pub infant_mortality: f64,
    /// uang gabungan minimal pasangan agar boleh punya anak (bawaan 80); 0 = tanpa syarat ekonomi
    pub birth_min_money: i64,
}

pub const PRESETS: [&str; 5] = ["standar", "stabil", "tumbuh", "menua", "indonesia"];

impl Default for Demography { fn default() -> Self { Self::standard() } }

impl Demography {
    /// Nilai yang tertanam sebelum parameter ini dapat diatur (rancangan, tidak dikalibrasi).
    pub fn standard() -> Self {
        Demography { preset: "standar".into(), birth_rates: vec![0.15, 0.12, 0.07, 0.02], birth_age_curve: vec![1.0; 5], birth_gap_years: 0.75,
            mortality_base: 0.00002, mortality_slope: 0.1, infant_mortality: 0.0, birth_min_money: 80 }
    }

    pub fn preset(name: &str) -> Result<Self> {
        let s = Self::standard();
        Ok(match name {
            "standar" => s,
            // Preset berikut adalah kumpulan parameter yang disetel dengan pengukuran simulasi (documentation/DEMOGRAPHY.md); bukan data dunia nyata.
            // Standar memberi TFR proyeksi sekitar 0,7-1,1; peluang dikali faktor di bawah menargetkan TFR proyeksi sekitar 2,1 (stabil), 3 (tumbuh), 1,3 (menua).
            // Ini target tingkat kelahiran, BUKAN jaminan populasi tetap: lihat DEMOGRAPHY.md (kelahiran dibatasi pernikahan dan syarat ekonomi).
            "stabil" => Demography { preset: name.into(), birth_rates: vec![0.38, 0.30, 0.18, 0.05], ..s },
            "tumbuh" => Demography { preset: name.into(), birth_rates: vec![0.52, 0.42, 0.25, 0.07], ..s },
            "menua" => Demography { preset: name.into(), birth_rates: vec![0.22, 0.18, 0.10, 0.03], ..s },
            "indonesia" => Self::indonesia(),
            _ => return Err(format!("preset demografi tidak dikenal: {name} (pilih: {})", PRESETS.join(", "))),
        })
    }

    /// Pola Indonesia dari sumber publik (rincian dan batasannya di documentation/DEMOGRAPHY.md):
    /// - bentuk kurva kelahiran menurut usia: UN World Population Prospects 2024 (kelahiran per 1.000 perempuan, Indonesia:
    ///   15-19 10,1; 20-24 62,4; 25-29 124,8; 30-34 98,9; 35-39 52,5; 40-44 12,5), dirata-ratakan ke kelompok model dan dinormalkan;
    /// - tingkat kelahiran total (TFR) sasaran 2,13: BPS, Survei Penduduk Antar Sensus (SUPAS) 2025;
    /// - kematian bayi 14,12 per 1.000 kelahiran: BPS SUPAS 2025;
    /// - harapan hidup saat lahir 71,3 tahun: World Bank (WDI) 2024, 71,288, via FRED; `mortality_base` dicari agar model berharapan hidup ±71 pada kesehatan 0,95.
    fn indonesia() -> Self {
        Demography { preset: "indonesia".into(), birth_rates: vec![0.38, 0.30, 0.18, 0.05], birth_age_curve: vec![0.68, 1.78, 1.41, 0.75, 0.18], birth_gap_years: 0.75,
            mortality_base: 0.0000716, mortality_slope: 0.09, infant_mortality: 0.01412, birth_min_money: 80 }
    }

    pub fn validate(&self) -> Result<()> {
        if self.birth_rates.len() != 4 { return Err("demography.birth_rates harus 4 angka (0,1,2,3+ anak)".into()); }
        if self.birth_age_curve.len() != 5 { return Err("demography.birth_age_curve harus 5 angka (usia 18-24, 25-29, 30-34, 35-39, 40-42)".into()); }
        if self.birth_rates.iter().any(|x| !(0.0..=1.0).contains(x)) { return Err("demography.birth_rates harus 0..1".into()); }
        if self.birth_age_curve.iter().any(|x| !(0.0..=5.0).contains(x)) { return Err("demography.birth_age_curve harus 0..5".into()); }
        if !(0.0..=5.0).contains(&self.birth_gap_years) { return Err("demography.birth_gap_years harus 0..5".into()); }
        if !(0.0..=0.01).contains(&self.mortality_base) { return Err("demography.mortality_base harus 0..0,01".into()); }
        if !(0.01..=0.3).contains(&self.mortality_slope) { return Err("demography.mortality_slope harus 0,01..0,3".into()); }
        if !(0.0..=0.5).contains(&self.infant_mortality) { return Err("demography.infant_mortality harus 0..0,5".into()); }
        if !(0..=100_000).contains(&self.birth_min_money) { return Err("demography.birth_min_money harus 0..100000".into()); }
        Ok(())
    }

    /// Peluang lahir tahunan untuk ibu berusia `age` yang sudah punya `kids` anak.
    pub fn annual_birth(&self, kids: usize, age: u32) -> f64 {
        let slot = match age { 0..=24 => 0, 25..=29 => 1, 30..=34 => 2, 35..=39 => 3, _ => 4 };
        self.birth_rates[kids.min(3)] * self.birth_age_curve[slot]
    }

    /// Peluang meninggal per hari: Gompertz dikali kesehatan (kesehatan 1 = faktor 1, kesehatan 0 = faktor 3).
    pub fn death_chance(&self, age: u32, health: f64, year_days: u32) -> f64 {
        let mut annual = (self.mortality_base * (self.mortality_slope * age as f64).exp()).min(1.0);
        if age == 0 { annual = (annual + self.infant_mortality).min(1.0); }
        (annual / year_days as f64 * (1.0 + 2.0 * (1.0 - health))).min(1.0)
    }

    /// Harapan hidup saat lahir (tahun) yang diimplikasikan model untuk seseorang berkesehatan tetap `health`.
    pub fn life_expectancy(&self, health: f64, year_days: u32) -> f64 {
        let (mut alive, mut total) = (1.0f64, 0.0);
        for age in 0..150u32 {
            let p = self.death_chance(age, health, year_days);
            let next = alive * (1.0 - p).powi(year_days as i32);
            total += (alive + next) / 2.0;
            alive = next;
        }
        total
    }

    fn pairs(&self) -> Vec<(&'static str, Value)> {
        vec![("preset", self.preset.to_json()), ("birth_rates", self.birth_rates.to_json()), ("birth_age_curve", self.birth_age_curve.to_json()),
            ("birth_gap_years", self.birth_gap_years.to_json()), ("mortality_base", self.mortality_base.to_json()),
            ("mortality_slope", self.mortality_slope.to_json()), ("infant_mortality", self.infant_mortality.to_json()), ("birth_min_money", self.birth_min_money.to_json())]
    }
}

impl Json for Demography {
    fn to_json(&self) -> Value { Value::Obj(self.pairs().into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
    /// Menerima nama preset (string) atau objek sebagian: field yang tidak ditulis diambil dari `preset` (bawaan `standar`).
    fn from_json(v: &Value) -> Result<Self> {
        if let Value::Str(name) = v { return Self::preset(name); }
        let Value::Obj(o) = v else { return Err("demography harus nama preset atau objek".into()) };
        let known: Vec<&str> = Self::standard().pairs().iter().map(|p| p.0).collect();
        if let Some(k) = o.keys().find(|k| !known.contains(&k.as_str())) { return Err(format!("field demography tidak dikenal: {k}")); }
        let mut d = Self::preset(v.str_of("preset").unwrap_or("standar"))?;
        let mut changed = false;
        macro_rules! take { ($f:ident) => { if let Some(x) = v.get(stringify!($f)) { let n = Json::from_json(x)?; if n != d.$f { changed = true; } d.$f = n; } }; }
        take!(birth_rates); take!(birth_age_curve); take!(birth_gap_years); take!(mortality_base); take!(mortality_slope); take!(infant_mortality); take!(birth_min_money);
        if changed { d.preset = "kustom".into(); }
        d.validate()?;
        Ok(d)
    }
}
