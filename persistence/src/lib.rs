//! Persistence JSON: snapshot atomik, memori per NPC, cache tulis, versi skema dan migrasi.
use hsl_npc::Memory;
use hsl_shared::{Json, Result, Value, SCHEMA_VERSION};
use hsl_sim::{integrity, World};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Satu langkah migrasi mengubah dokumen dari versi `from` ke `from + 1`.
pub type Step = (i64, fn(Value) -> Result<Value>);

/// Daftar migrasi resmi. Kosong: versi 1 adalah skema pertama.
/// Saat skema berubah, naikkan SCHEMA_VERSION dan tambahkan langkah di sini.
pub const MIGRATIONS: &[Step] = &[(1, v1_to_v2), (2, v2_to_v3), (3, v3_to_v4), (4, v4_to_v5)];

/// v4 menambah siklus hidup dan politik (keduanya mati pada dunia lama), tanggal lahir NPC, norma berjalan, dan penghitung.
/// Tanggal lahir lama dihitung dari usia dengan 360 hari per tahun; dunia lama tetap berperilaku sama karena fiturnya mati.
/// v5 menambah riwayat dialog (kosong pada dunia lama).
fn v4_to_v5(mut doc: Value) -> Result<Value> {
    let Value::Obj(root) = &mut doc else { return Err("dunia bukan objek".into()) };
    root.entry("dialogue_log".to_string()).or_insert(Value::Arr(vec![]));
    Ok(doc)
}

fn v3_to_v4(mut doc: Value) -> Result<Value> {
    let Value::Obj(root) = &mut doc else { return Err("dunia bukan objek".into()) };
    if let Some(Value::Obj(cfg)) = root.get_mut("config") {
        for (k, v) in [("lifecycle", Value::Bool(false)), ("politics", Value::Bool(false)), ("year_days", Value::Int(360))] {
            cfg.entry(k.to_string()).or_insert(v);
        }
    }
    if let Some(Value::Obj(npcs)) = root.get_mut("npcs") {
        for (id, npc) in npcs.iter_mut() {
            let idn: i64 = id.parse().unwrap_or(0);
            if let Value::Obj(n) = npc {
                let age = match n.get("age") { Some(Value::Int(a)) => *a, _ => 30 };
                n.entry("born".to_string()).or_insert(Value::Int(-(age * 360) - (idn * 37 % 360)));
            }
        }
    }
    if !root.contains_key("norms") {
        if let Some(n) = root.get("config").and_then(|c| c.get("norms")).cloned() { root.insert("norms".into(), n); }
    }
    let politics = hsl_sim::society::Politics { policy: hsl_sim::society::Policy::standard(), phase: "idle".into(), next_election_day: hsl_sim::society::FIRST_ELECTION_DAY, ..Default::default() };
    for (k, v) in [("politics", politics.to_json()), ("births", Value::Int(0)), ("deaths", Value::Int(0))] {
        root.entry(k.to_string()).or_insert(v);
    }
    Ok(doc)
}

/// v3 menambah kotak masuk pendekatan NPC ke pemain. Dunia lama tidak punya pendekatan.
fn v2_to_v3(mut doc: Value) -> Result<Value> {
    for (k, v) in [("approaches", Value::Arr(vec![])), ("next_approach", Value::Int(0))] {
        if doc.get(k).is_none() { doc.set(k, v); }
    }
    Ok(doc)
}

/// v2 menambah Player (entitas pemain, log tindakan, penghitung). Dunia lama tidak punya pemain.
fn v1_to_v2(mut doc: Value) -> Result<Value> {
    for (k, v) in [("players", Value::Obj(Default::default())), ("player_log", Value::Arr(vec![])), ("next_player_action", Value::Int(0))] {
        if doc.get(k).is_none() { doc.set(k, v); }
    }
    Ok(doc)
}

pub fn migrate_with(mut doc: Value, target: i64, steps: &[Step]) -> Result<Value> {
    let mut v = doc.int_of("schema_version").ok_or("dokumen tanpa schema_version")?;
    if v > target { return Err(format!("schema_version {v} lebih baru dari yang didukung ({target})")); }
    while v < target {
        let f = steps.iter().find(|s| s.0 == v).ok_or_else(|| format!("tidak ada migrasi dari versi {v}"))?.1;
        doc = f(doc)?;
        v += 1;
        doc.set("schema_version", Value::Int(v));
    }
    Ok(doc)
}

/// Ekspor dunia sebagai satu dokumen portabel.
pub fn export(world: &World) -> Value { world.to_json() }

/// Impor: migrasi, parse, lalu tolak bila gagal Integrity Checker.
pub fn import(doc: Value) -> Result<World> {
    let world = World::from_json(&migrate_with(doc, SCHEMA_VERSION, MIGRATIONS)?)?;
    world.config.validate()?;
    let report = integrity::check(&world);
    if let Some(i) = report.issues.first() { return Err(format!("data ditolak Integrity Checker: {} ({} masalah)", i.message, report.issues.len())); }
    Ok(world)
}

fn hash(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    format!("{h:016x}")
}

fn write_atomic(path: &Path, text: &str) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).map_err(|e| format!("gagal menulis {}: {e}", path.display()))
}

#[derive(Debug, Default, PartialEq)]
pub struct SaveStats { pub written: usize, pub unchanged: usize, pub removed: usize }

/// Simpan ke direktori. Nama berkas memuat hash isi, sehingga berkas yang tidak berubah tidak ditulis ulang,
/// dan `manifest.json` (ditulis terakhir) selalu menunjuk satu snapshot yang utuh.
pub fn save(world: &World, dir: &Path) -> Result<SaveStats> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut stats = SaveStats::default();
    let mut keep = BTreeSet::new();
    let mut put = |name: String, text: String| -> Result<String> {
        let file = format!("{name}-{}.json", hash(&text));
        let path = dir.join(&file);
        if path.exists() { stats.unchanged += 1; } else { write_atomic(&path, &text)?; stats.written += 1; }
        keep.insert(file.clone());
        Ok(file)
    };
    let mut doc = world.to_json();
    let mut memory_files = std::collections::BTreeMap::new();
    if let Value::Obj(root) = &mut doc {
        if let Some(Value::Obj(npcs)) = root.get_mut("npcs") {
            for (id, npc) in npcs {
                let Value::Obj(n) = npc else { continue };
                let Some(Value::Obj(mind)) = n.get_mut("mind") else { continue };
                let memories = mind.remove("memories").unwrap_or(Value::Arr(vec![]));
                let text = Value::obj([("schema_version", Value::Int(SCHEMA_VERSION)), ("npc", Value::Str(id.clone())), ("memories", memories)]).to_string();
                memory_files.insert(id.clone(), put(format!("memory-{id}"), text)?);
            }
        }
    }
    let world_file = put("world".into(), doc.to_string())?;
    let manifest = Value::obj([("schema_version", Value::Int(SCHEMA_VERSION)), ("world", Value::Str(world_file)), ("memories", memory_files.to_json()), ("tick", world.tick.to_json())]);
    write_atomic(&dir.join("manifest.json"), &manifest.to_string())?;
    // hapus snapshot lama milik kita saja
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if (name.starts_with("world-") || name.starts_with("memory-")) && name.ends_with(".json") && !keep.contains(&name) && fs::remove_file(entry.path()).is_ok() {
            stats.removed += 1;
        }
    }
    Ok(stats)
}

fn read_checked(dir: &Path, file: &str) -> Result<Value> {
    if file.contains(['/', '\\']) || file.contains("..") { return Err(format!("nama berkas tidak sah: {file}")); }
    let text = fs::read_to_string(dir.join(file)).map_err(|e| format!("gagal membaca {file}: {e}"))?;
    if !file.ends_with(&format!("-{}.json", hash(&text))) { return Err(format!("checksum tidak cocok: {file}")); }
    Value::parse(&text)
}

pub fn load(dir: &Path) -> Result<World> {
    let text = fs::read_to_string(dir.join("manifest.json")).map_err(|e| format!("manifest tidak terbaca: {e}"))?;
    let manifest = Value::parse(&text)?;
    let mut doc = read_checked(dir, &manifest.req::<String>("world")?)?;
    let memories: std::collections::BTreeMap<u32, String> = manifest.req("memories")?;
    let Value::Obj(root) = &mut doc else { return Err("dunia bukan objek".into()) };
    let Some(Value::Obj(npcs)) = root.get_mut("npcs") else { return Err("dunia tanpa npcs".into()) };
    for (id, npc) in npcs {
        let key: u32 = id.parse().map_err(|_| "ID NPC tidak valid")?;
        let file = memories.get(&key).ok_or_else(|| format!("berkas memori NPC {id} tidak ada"))?;
        let mem: Vec<Memory> = read_checked(dir, file)?.req("memories")?;
        let Value::Obj(n) = npc else { return Err("NPC bukan objek".into()) };
        let Some(Value::Obj(mind)) = n.get_mut("mind") else { return Err("NPC tanpa mind".into()) };
        mind.insert("memories".into(), mem.to_json());
    }
    import(doc)
}
