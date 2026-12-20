//! Indeks ikatan (Tahap 8): perilaku harus sama dengan BTreeMap<String, Bond>.
use hsl_love::Bond;
use hsl_shared::Json;
use hsl_sim::bonds::Bonds;

fn bond(a: u32, b: u32, ctx: &str) -> Bond { Bond::new(a, b, ctx, 0) }

#[test]
fn lookup_order_overwrite_and_roundtrip() {
    let mut m = Bonds::default();
    for (a, b) in [(10, 2), (2, 10), (1, 20), (1, 3), (100, 1), (2, 1)] { m.insert(format!("{a}>{b}"), bond(a, b, "friend")); }
    assert_eq!(m.len(), 6);
    assert_eq!(m.pair(10, 2).unwrap().to, 2);
    assert!(m.get("10>2").is_some() && m.get("2>10").is_some() && m.get("3>1").is_none() && m.get("x").is_none() && m.get("1>").is_none());
    // urutan iterasi = urutan teks kunci ASCII ("100>1" < "10>2" karena '0' < '>')
    let keys: Vec<String> = m.iter().map(|(k, _)| k.clone()).collect();
    assert_eq!(keys, ["100>1", "10>2", "1>20", "1>3", "2>1", "2>10"]);
    assert_eq!(m.values().map(|b| (b.from, b.to)).collect::<Vec<_>>(), [(100, 1), (10, 2), (1, 20), (1, 3), (2, 1), (2, 10)]);
    // ikatan keluar milik 1 saja (bukan 10 atau 100), menurut urutan kunci
    assert_eq!(m.outgoing(1).map(|b| b.to).collect::<Vec<_>>(), [20, 3]);
    // menimpa tidak menambah entri maupun mengubah urutan
    m.insert("1>3".into(), bond(1, 3, "spouse"));
    assert_eq!(m.len(), 6);
    assert_eq!(m.get("1>3").unwrap().context, "spouse");
    assert_eq!(m.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(), keys);
    m.get_mut("1>20").unwrap().context = "ex".into();
    assert_eq!(m.pair(1, 20).unwrap().context, "ex");
    assert_eq!(m.get_or_insert_with(7, 8, || bond(7, 8, "acquaintance")).context, "acquaintance");
    assert_eq!(m.get_or_insert_with(7, 8, || panic!("tidak boleh dibuat ulang")).from, 7);
    // hapus: item terakhir pindah tempat tetapi pencarian dan urutan tetap benar
    assert!(m.remove("1>3").is_some() && m.remove("1>3").is_none());
    assert!(m.get("1>3").is_none() && m.pair(7, 8).is_some() && m.pair(2, 10).is_some());
    assert_eq!(m.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(), ["100>1", "10>2", "1>20", "2>1", "2>10", "7>8"]);
    assert_eq!(m.len(), 6);
    let again = Bonds::from_json(&m.to_json()).unwrap();
    assert_eq!(again, m);
    assert_eq!(again.to_json().to_string(), m.to_json().to_string());
}

#[test]
fn rejects_mismatched_key() {
    let mut v = Bonds::default();
    v.insert("1>2".into(), bond(1, 2, "friend"));
    let mut j = v.to_json();
    if let hsl_shared::Value::Obj(o) = &mut j { let b = o.remove("1>2").unwrap(); o.insert("2>1".into(), b); }
    assert!(Bonds::from_json(&j).is_err());
}
