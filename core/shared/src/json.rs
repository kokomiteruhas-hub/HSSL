//! JSON minimal namun lengkap. Kunci objek selalu terurut sehingga keluaran deterministik.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

impl Default for Value { fn default() -> Self { Value::Null } }

const MAX_DEPTH: u32 = 64;

impl Value {
    pub fn parse(s: &str) -> Result<Value, String> {
        let mut p = Parser { s, b: s.as_bytes(), i: 0 };
        let v = p.value(0)?;
        p.ws();
        if p.i != p.b.len() { return Err(p.err("data berlebih")); }
        Ok(v)
    }
    pub fn obj<const N: usize>(pairs: [(&str, Value); N]) -> Value {
        Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    pub fn get(&self, k: &str) -> Option<&Value> {
        match self { Value::Obj(m) => m.get(k), _ => None }
    }
    pub fn str_of(&self, k: &str) -> Option<&str> {
        match self.get(k) { Some(Value::Str(s)) => Some(s), _ => None }
    }
    pub fn int_of(&self, k: &str) -> Option<i64> {
        match self.get(k) { Some(Value::Int(n)) => Some(*n), _ => None }
    }
    /// Ambil field bertipe; error menyebut nama field.
    pub fn req<T: Json>(&self, k: &str) -> Result<T, String> {
        T::from_json(self.get(k).unwrap_or(&Value::Null)).map_err(|e| format!("{k}: {e}"))
    }
    pub fn set(&mut self, k: &str, v: Value) {
        if let Value::Obj(m) = self { m.insert(k.to_string(), v); }
    }
    fn write(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Int(n) => { let _ = write!(out, "{n}"); }
            Value::Num(n) if !n.is_finite() => out.push_str("null"),
            // representasi terpendek yang round-trip; ditulis langsung ke keluaran (tanpa String sementara)
            Value::Num(n) => { let _ = write!(out, "{n:?}"); }
            Value::Str(s) => write_str(s, out),
            Value::Arr(a) => {
                out.push('[');
                for (i, v) in a.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    v.write(out);
                }
                out.push(']');
            }
            Value::Obj(m) => {
                out.push('{');
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    write_str(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

impl Value {
    /// Serialisasi langsung ke satu String (Tahap 8: sebelumnya lewat Display = dua salinan penuh).
    /// Keluarannya identik dengan `Display`.
    #[allow(clippy::inherent_to_string_shadow_display)]
    pub fn to_string(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.to_string()) }
}

fn write_str(s: &str, out: &mut String) {
    out.push('"');
    // jalur cepat: salin potongan tanpa karakter yang perlu di-escape sekaligus
    let mut from = 0;
    for (i, c) in s.char_indices() {
        let esc = match c {
            '"' => "\\\"", '\\' => "\\\\", '\n' => "\\n", '\r' => "\\r", '\t' => "\\t",
            c if (c as u32) < 0x20 => "",
            _ => continue,
        };
        out.push_str(&s[from..i]);
        if esc.is_empty() { let _ = write!(out, "\\u{:04x}", c as u32); } else { out.push_str(esc); }
        from = i + c.len_utf8();
    }
    out.push_str(&s[from..]);
    out.push('"');
}

struct Parser<'a> { s: &'a str, b: &'a [u8], i: usize }

impl Parser<'_> {
    fn err(&self, m: &str) -> String { format!("JSON tidak valid di byte {}: {m}", self.i) }
    fn ws(&mut self) {
        while matches!(self.b.get(self.i), Some(b' ' | b'\n' | b'\r' | b'\t')) { self.i += 1; }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.b.get(self.i) == Some(&c) { self.i += 1; true } else { false }
    }
    fn value(&mut self, depth: u32) -> Result<Value, String> {
        if depth > MAX_DEPTH { return Err(self.err("terlalu dalam")); }
        self.ws();
        let Some(&c) = self.b.get(self.i) else { return Err(self.err("berakhir mendadak")) };
        match c {
            b'{' => {
                self.i += 1;
                let mut m = BTreeMap::new();
                if self.eat(b'}') { return Ok(Value::Obj(m)); }
                loop {
                    self.ws();
                    let k = self.string()?;
                    if !self.eat(b':') { return Err(self.err("butuh ':'")); }
                    let v = self.value(depth + 1)?;
                    m.insert(k, v);
                    if self.eat(b'}') { return Ok(Value::Obj(m)); }
                    if !self.eat(b',') { return Err(self.err("butuh ','")); }
                }
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                if self.eat(b']') { return Ok(Value::Arr(a)); }
                loop {
                    a.push(self.value(depth + 1)?);
                    if self.eat(b']') { return Ok(Value::Arr(a)); }
                    if !self.eat(b',') { return Err(self.err("butuh ','")); }
                }
            }
            b'"' => Ok(Value::Str(self.string()?)),
            _ => {
                if matches!(c, b't' | b'f' | b'n') {
                    for (word, v) in [("true", Value::Bool(true)), ("false", Value::Bool(false)), ("null", Value::Null)] {
                        if self.b[self.i..].starts_with(word.as_bytes()) {
                            self.i += word.len();
                            return Ok(v);
                        }
                    }
                }
                let start = self.i;
                while matches!(self.b.get(self.i), Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')) { self.i += 1; }
                let t = &self.s[start..self.i];
                if !t.contains(['.', 'e', 'E']) {
                    if let Ok(n) = t.parse() { return Ok(Value::Int(n)); }
                }
                t.parse().map(Value::Num).map_err(|_| self.err("angka/token tidak dikenal"))
            }
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let h = self.s.get(self.i..self.i + 4).ok_or_else(|| self.err("escape \\u pendek"))?;
        self.i += 4;
        u32::from_str_radix(h, 16).map_err(|_| self.err("escape \\u salah"))
    }
    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') { return Err(self.err("butuh string")); }
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            while self.i < self.b.len() && !matches!(self.b[self.i], b'"' | b'\\') { self.i += 1; }
            out.push_str(&self.s[start..self.i]);
            match self.b.get(self.i) {
                Some(b'"') => { self.i += 1; return Ok(out); }
                Some(b'\\') => {
                    let e = *self.b.get(self.i + 1).ok_or_else(|| self.err("escape"))?;
                    self.i += 2;
                    match e {
                        b'n' => out.push('\n'), b't' => out.push('\t'), b'r' => out.push('\r'),
                        b'b' => out.push('\u{8}'), b'f' => out.push('\u{c}'),
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                let lo = self.hex4()?;
                                u = 0x10000 + ((u - 0xD800) << 10) + (lo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            out.push(char::from_u32(u).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(self.err("escape tidak dikenal")),
                    }
                }
                _ => return Err(self.err("string tidak ditutup")),
            }
        }
    }
}

pub trait Json: Sized {
    fn to_json(&self) -> Value;
    fn from_json(v: &Value) -> Result<Self, String>;
}

fn bad(want: &str, v: &Value) -> String {
    let got: String = v.to_string().chars().take(40).collect();
    format!("diharapkan {want}, didapat {got}")
}

impl Json for Value {
    fn to_json(&self) -> Value { self.clone() }
    fn from_json(v: &Value) -> Result<Self, String> { Ok(v.clone()) }
}
impl Json for bool {
    fn to_json(&self) -> Value { Value::Bool(*self) }
    fn from_json(v: &Value) -> Result<Self, String> {
        match v { Value::Bool(b) => Ok(*b), _ => Err(bad("boolean", v)) }
    }
}
macro_rules! int_json {
    ($($t:ty),*) => {$(impl Json for $t {
        fn to_json(&self) -> Value { Value::Int(*self as i64) }
        fn from_json(v: &Value) -> Result<Self, String> {
            match v { Value::Int(n) => <$t>::try_from(*n).map_err(|_| bad("integer dalam rentang", v)), _ => Err(bad("integer", v)) }
        }
    })*};
}
int_json!(u8, u32, u64, i64, usize);
impl Json for f64 {
    fn to_json(&self) -> Value { Value::Num(*self) }
    fn from_json(v: &Value) -> Result<Self, String> {
        match v { Value::Num(n) => Ok(*n), Value::Int(n) => Ok(*n as f64), _ => Err(bad("angka", v)) }
    }
}
impl Json for String {
    fn to_json(&self) -> Value { Value::Str(self.clone()) }
    fn from_json(v: &Value) -> Result<Self, String> {
        match v { Value::Str(s) => Ok(s.clone()), _ => Err(bad("string", v)) }
    }
}
impl<T: Json> Json for Option<T> {
    fn to_json(&self) -> Value { self.as_ref().map_or(Value::Null, Json::to_json) }
    fn from_json(v: &Value) -> Result<Self, String> {
        match v { Value::Null => Ok(None), _ => T::from_json(v).map(Some) }
    }
}
macro_rules! seq_json {
    ($($c:ident $(: $b:path)?),*) => {$(impl<T: Json $(+ $b)?> Json for $c<T> {
        fn to_json(&self) -> Value { Value::Arr(self.iter().map(Json::to_json).collect()) }
        fn from_json(v: &Value) -> Result<Self, String> {
            match v { Value::Arr(a) => a.iter().map(T::from_json).collect(), _ => Err(bad("array", v)) }
        }
    })*};
}
seq_json!(Vec, VecDeque, BTreeSet: Ord);
impl<K: Ord + std::str::FromStr + std::fmt::Display, T: Json> Json for BTreeMap<K, T> {
    fn to_json(&self) -> Value { Value::Obj(self.iter().map(|(k, v)| (k.to_string(), v.to_json())).collect()) }
    fn from_json(v: &Value) -> Result<Self, String> {
        let Value::Obj(m) = v else { return Err(bad("objek", v)) };
        m.iter().map(|(k, v)| {
            let key = k.parse().map_err(|_| format!("kunci tidak valid: {k}"))?;
            Ok((key, T::from_json(v).map_err(|e| format!("{k}: {e}"))?))
        }).collect()
    }
}

/// Deklarasikan struct sekaligus serialisasi JSON-nya.
#[macro_export]
macro_rules! record {
    ($(#[$m:meta])* pub struct $name:ident { $($(#[$fm:meta])* pub $f:ident : $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct $name { $($(#[$fm])* pub $f : $t),* }
        impl $crate::Json for $name {
            fn to_json(&self) -> $crate::Value {
                $crate::Value::obj([$((stringify!($f), $crate::Json::to_json(&self.$f))),*])
            }
            fn from_json(v: &$crate::Value) -> ::std::result::Result<Self, String> {
                Ok(Self { $($f: v.req(stringify!($f))?),* })
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_reject() {
        let src = r#"{"a":[1,-2.5,true,null,"x\né😀"],"b":{"c":0.1}}"#;
        let v = Value::parse(src).unwrap();
        assert_eq!(Value::parse(&v.to_string()).unwrap(), v);
        for bad in ["{", "[1,]x", "\"abc", "1 2", &"[".repeat(200)] {
            assert!(Value::parse(bad).is_err(), "{bad}");
        }
    }
}
