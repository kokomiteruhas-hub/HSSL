//! Moral Engine: menilai tindakan dari moral pribadi, norma sosial, dan situasi.
//! Engine hanya menilai; keputusan tetap milik pemanggil (NPC Engine).
use hsl_shared::{clamp01, clamp11, record, Json, Result, Rng, Value};

record!(pub struct Values { pub empathy: f64, pub honesty: f64, pub fairness: f64, pub loyalty: f64, pub responsibility: f64, pub principle: f64 });

impl Values {
    pub fn random(rng: &mut Rng, agreeableness: f64, conscientiousness: f64) -> Self {
        let mut mix = |base: f64| clamp01(0.55 * base + 0.45 * rng.f());
        Values {
            empathy: mix(agreeableness), honesty: mix(conscientiousness), fairness: mix(0.5),
            loyalty: mix(agreeableness), responsibility: mix(conscientiousness), principle: mix(conscientiousness),
        }
    }
}

record!(
/// Sifat moral suatu tindakan (0..1).
pub struct Act { pub name: String, pub harm: f64, pub deception: f64, pub unfairness: f64, pub betrayal: f64, pub neglect: f64, pub care: f64 });

record!(
/// Seberapa keras masyarakat menentang tiap jenis pelanggaran (0..1) dan memuji kepedulian.
pub struct Norms { pub harm: f64, pub deception: f64, pub unfairness: f64, pub betrayal: f64, pub neglect: f64, pub care: f64 });

impl Norms {
    pub fn standard() -> Self { Norms { harm: 0.8, deception: 0.6, unfairness: 0.7, betrayal: 0.75, neglect: 0.5, care: 0.6 } }
}

record!(pub struct Situation {
    /// tekanan kebutuhan mendesak pada pelaku
    pub need: f64,
    /// sejauh mana target memprovokasi pelaku
    pub provocation: f64,
    /// kedekatan pelaku dengan target, -1..1
    pub closeness: f64,
    pub witnesses: u32,
});

record!(pub struct Verdict {
    /// -1 sangat salah .. 1 sangat baik, sudut pandang pelaku
    pub score: f64,
    pub personal: f64,
    pub social: f64,
    pub situational: f64,
    /// pertentangan yang dirasakan
    pub conflicts: Vec<String>,
    /// alasan pembenaran bila pelaku meringankan penilaiannya
    pub justification: Option<String>,
});

pub fn evaluate(v: &Values, a: &Act, n: &Norms, s: &Situation) -> Verdict {
    let close = s.closeness.max(0.0);
    let wrongs = [
        (a.harm, v.empathy, n.harm), (a.deception, v.honesty, n.deception), (a.unfairness, v.fairness, n.unfairness),
        (a.betrayal * (0.5 + close), v.loyalty, n.betrayal), (a.neglect, v.responsibility, n.neglect),
    ];
    let personal_wrong: f64 = wrongs.iter().map(|w| w.0 * w.1).sum::<f64>() * (0.6 + 0.8 * v.principle);
    let social_wrong: f64 = wrongs.iter().map(|w| w.0 * w.2).sum::<f64>();
    let personal = clamp11(a.care * v.empathy - personal_wrong);
    let social = clamp11(a.care * n.care - social_wrong * (1.0 + 0.1 * s.witnesses.min(5) as f64));

    let mut conflicts = Vec::new();
    let mut relief = 0.0;
    let mut justification = None;
    let wrong = personal_wrong > 0.05;
    if wrong && s.need > 0.5 {
        conflicts.push("kebutuhan mendesak melawan prinsip".to_string());
        let r = 0.5 * s.need * (1.0 - v.principle);
        if r > 0.05 { relief += r; justification = Some("terpaksa karena kebutuhan".to_string()); }
    }
    if wrong && s.provocation > 0.3 {
        conflicts.push("dorongan membalas melawan empati".to_string());
        let r = 0.6 * s.provocation * (1.0 - v.empathy);
        if r > 0.05 { relief += r; justification = Some("dia yang memulai".to_string()); }
    }
    if a.care > 0.0 && s.closeness < -0.2 { conflicts.push("peduli kepada orang yang tidak disukai".to_string()); }
    if a.deception > 0.3 && close > 0.4 { conflicts.push("kesetiaan melawan kejujuran".to_string()); }
    let situational = clamp11(relief);
    let mut score = clamp11(0.7 * personal + 0.3 * social);
    if score < 0.0 { score = (score + situational).min(0.0); }
    Verdict { score, personal, social, situational, conflicts, justification }
}

record!(pub struct Aftermath { pub guilt: f64, pub pride: f64, pub reputation: f64 });

/// Akibat batin dan sosial setelah tindakan benar-benar dilakukan.
pub fn aftermath(v: &Values, verdict: &Verdict, witnesses: u32) -> Aftermath {
    let wrong = (-verdict.score).max(0.0);
    let good = verdict.score.max(0.0);
    let excuse = if verdict.justification.is_some() { 0.6 } else { 1.0 };
    Aftermath {
        guilt: clamp01(wrong * (0.3 + 0.7 * v.empathy.max(v.principle)) * excuse),
        pride: clamp01(good * 0.5),
        reputation: clamp11(verdict.social * (witnesses.min(5) as f64 / 5.0) * 0.25),
    }
}

pub fn dispatch(req: &Value) -> Result<Value> {
    match req.req::<String>("op")?.as_str() {
        "evaluate" => Ok(evaluate(&req.req("values")?, &req.req("act")?, &req.req("norms")?, &req.req("situation")?).to_json()),
        "aftermath" => Ok(aftermath(&req.req("values")?, &req.req("verdict")?, req.req("witnesses")?).to_json()),
        "standard_norms" => Ok(Norms::standard().to_json()),
        other => Err(format!("op Moral Engine tidak dikenal: {other}")),
    }
}

hsl_shared::export_engine!(hsl_moral_call, hsl_moral_free, dispatch);
