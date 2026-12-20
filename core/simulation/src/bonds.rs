//! Penyimpanan ikatan dengan indeks pasangan (Tahap 8: pencarian ikatan menjadi O(1)).
//! Sumber kebenaran tetap kumpulan ikatan berkunci "dari>ke" yang berurutan menurut kunci teks (urutan iterasi, simpanan JSON,
//! dan perilaku simulasi identik dengan `BTreeMap<String, Bond>` sebelumnya); indeks hash hanya mempercepat `get`.
use hsl_love::Bond;
use hsl_shared::{Json, NpcId, Value};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, Default)]
pub struct Bonds {
    items: Vec<Bond>,
    /// kunci teks -> posisi pada `items`; menentukan urutan iterasi
    order: BTreeMap<String, usize>,
    /// (dari, ke) -> posisi; tidak pernah diiterasi
    index: HashMap<(NpcId, NpcId), usize>,
}

/// Kesetaraan logis: isi dan urutan kunci sama, tak peduli urutan penyisipan di penyimpanan.
impl PartialEq for Bonds {
    fn eq(&self, other: &Self) -> bool { self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a == b) }
}

pub fn parse_key(k: &str) -> Option<(NpcId, NpcId)> {
    let (a, b) = k.split_once('>')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

impl Bonds {
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }

    pub fn pair(&self, a: NpcId, b: NpcId) -> Option<&Bond> { self.index.get(&(a, b)).map(|&i| &self.items[i]) }
    pub fn pair_mut(&mut self, a: NpcId, b: NpcId) -> Option<&mut Bond> { let i = *self.index.get(&(a, b))?; Some(&mut self.items[i]) }

    pub fn get(&self, key: &str) -> Option<&Bond> { let (a, b) = parse_key(key)?; self.pair(a, b) }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Bond> { let (a, b) = parse_key(key)?; self.pair_mut(a, b) }
    pub fn contains_key(&self, key: &str) -> bool { self.get(key).is_some() }

    /// Menimpa bila sudah ada (seperti BTreeMap::insert).
    pub fn insert(&mut self, key: String, bond: Bond) {
        let pair = (bond.from, bond.to);
        debug_assert_eq!(key, format!("{}>{}", pair.0, pair.1), "kunci ikatan harus dari>ke");
        if let Some(&i) = self.index.get(&pair) { self.items[i] = bond; return; }
        let i = self.items.len();
        self.items.push(bond);
        self.order.insert(key, i);
        self.index.insert(pair, i);
    }

    /// Hapus satu ikatan (hanya dipakai pengujian dan alat; simulasi tidak menghapus ikatan).
    pub fn remove(&mut self, key: &str) -> Option<Bond> {
        let (a, b) = parse_key(key)?;
        let i = self.index.remove(&(a, b))?;
        self.order.remove(key);
        let bond = self.items.swap_remove(i);
        if i < self.items.len() {
            // item terakhir pindah ke posisi i: perbarui indeks dan urutan miliknya
            let m = &self.items[i];
            self.index.insert((m.from, m.to), i);
            self.order.insert(format!("{}>{}", m.from, m.to), i);
        }
        Some(bond)
    }

    pub fn get_or_insert_with(&mut self, a: NpcId, b: NpcId, make: impl FnOnce() -> Bond) -> &mut Bond {
        if !self.index.contains_key(&(a, b)) { self.insert(format!("{a}>{b}"), make()); }
        self.pair_mut(a, b).expect("baru disisipkan")
    }

    /// Menurut urutan kunci teks.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Bond)> { self.order.iter().map(|(k, &i)| (k, &self.items[i])) }
    pub fn values(&self) -> impl Iterator<Item = &Bond> { self.order.values().map(|&i| &self.items[i]) }
    /// Urutan penyimpanan, bukan urutan kunci: hanya untuk pembaruan yang tidak bergantung urutan.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Bond> { self.items.iter_mut() }
    /// Ikatan keluar milik `id` menurut urutan kunci teks (sama dengan rentang "id>".."id?" pada peta lama).
    pub fn outgoing(&self, id: NpcId) -> impl Iterator<Item = &Bond> {
        self.order.range(format!("{id}>")..format!("{id}?")).map(|(_, &i)| &self.items[i])
    }
}

impl<'a> IntoIterator for &'a Bonds {
    type Item = (&'a String, &'a Bond);
    type IntoIter = Box<dyn Iterator<Item = (&'a String, &'a Bond)> + 'a>;
    fn into_iter(self) -> Self::IntoIter { Box::new(self.iter()) }
}

impl Json for Bonds {
    fn to_json(&self) -> Value { Value::Obj(self.iter().map(|(k, b)| (k.clone(), b.to_json())).collect()) }
    fn from_json(v: &Value) -> Result<Self, String> {
        let Value::Obj(m) = v else { return Err("bonds harus objek".into()) };
        let mut out = Bonds::default();
        for (k, x) in m {
            let b = Bond::from_json(x)?;
            if parse_key(k) != Some((b.from, b.to)) { return Err(format!("kunci ikatan {k} tidak cocok dengan isinya")); }
            out.insert(k.clone(), b);
        }
        Ok(out)
    }
}
