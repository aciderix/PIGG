//! System.Text.Json's JsonDocument as the game reads its small tables with it.

use crate::coll::*;
use crate::dl::Seq;
use crate::mem::*;
use crate::text::Str;
use crate::vec::KeyValuePair;

pub enum Node {
    Null,
    Bool(bool),
    Num(f64, Str),
    Text(Str),
    List(List<Json>),
    Object(List<KeyValuePair<Str, Json>>),
}
pub struct JsonV {
    n: Node,
}
#[derive(Clone)]
#[repr(transparent)]
pub struct Json(Ref<JsonV>);
impl Val for Json {
    fn mark(&self, r: &mut Region) {
        self.0.mark(r)
    }
}
impl Body for JsonV {
    fn mark(&self, r: &mut Region) {
        match &self.n {
            Node::Text(s) => s.mark(r),
            Node::List(l) => l.mark(r),
            Node::Object(l) => l.mark(r),
            _ => {}
        }
    }
}
struct P<'a> {
    s: &'a [u8],
    i: usize,
}
fn bad() -> ! {
    throw("JsonException", "invalid JSON")
}
impl P<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1
        }
    }
    fn is(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            return true;
        }
        false
    }
    fn text(&mut self) -> Str {
        let mut o = Vec::new();
        loop {
            let c = *self.s.get(self.i).unwrap_or_else(|| bad());
            self.i += 1;
            match c {
                b'"' => return Str::new(&String::from_utf8_lossy(&o)),
                b'\\' => {
                    let e = *self.s.get(self.i).unwrap_or_else(|| bad());
                    self.i += 1;
                    match e {
                        b'n' => o.push(b'\n'),
                        b't' => o.push(b'\t'),
                        b'r' => o.push(b'\r'),
                        b'b' => o.push(8),
                        b'f' => o.push(12),
                        b'u' => {
                            let h = std::str::from_utf8(self.s.get(self.i..self.i + 4).unwrap_or_else(|| bad())).unwrap_or_else(|_| bad());
                            let c = char::from_u32(u32::from_str_radix(h, 16).unwrap_or_else(|_| bad())).unwrap_or('\u{fffd}');
                            self.i += 4;
                            o.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes())
                        }
                        c => o.push(c),
                    }
                }
                c => o.push(c),
            }
        }
    }
    fn value(&mut self) -> Json {
        self.ws();
        let c = *self.s.get(self.i).unwrap_or_else(|| bad());
        let n = match c {
            b'{' => {
                self.i += 1;
                let l = ListV::new();
                if !self.is(b'}') {
                    loop {
                        if !self.is(b'"') {
                            bad()
                        }
                        let k = self.text();
                        if !self.is(b':') {
                            bad()
                        }
                        l.Add(KeyValuePair::new(k, self.value()));
                        if self.is(b'}') {
                            break;
                        }
                        if !self.is(b',') {
                            bad()
                        }
                    }
                }
                Node::Object(l)
            }
            b'[' => {
                self.i += 1;
                let l = ListV::new();
                if !self.is(b']') {
                    loop {
                        l.Add(self.value());
                        if self.is(b']') {
                            break;
                        }
                        if !self.is(b',') {
                            bad()
                        }
                    }
                }
                Node::List(l)
            }
            b'"' => {
                self.i += 1;
                Node::Text(self.text())
            }
            b't' | b'f' | b'n' => {
                let (w, n) = match c {
                    b't' => ("true", Node::Bool(true)),
                    b'f' => ("false", Node::Bool(false)),
                    _ => ("null", Node::Null),
                };
                if !self.s[self.i..].starts_with(w.as_bytes()) {
                    bad()
                }
                self.i += w.len();
                n
            }
            _ => {
                let a = self.i;
                while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    self.i += 1
                }
                let t = std::str::from_utf8(&self.s[a..self.i]).unwrap();
                Node::Num(t.parse().unwrap_or_else(|_| bad()), Str::new(t))
            }
        };
        Json(Ref::new(JsonV { n }))
    }
}
impl Json {
    pub fn Parse(s: &Str) -> Json {
        let mut p = P { s: s.get().as_bytes(), i: 0 };
        let v = p.value();
        p.ws();
        if p.i != p.s.len() {
            bad()
        }
        v
    }
    pub fn RootElement(&self) -> Json {
        self.clone()
    }
    pub fn GetProperty(&self, k: &Str) -> Json {
        match &self.0.n {
            Node::Object(l) => match l.slice().iter().rev().find(|p| p.Key == *k) {
                Some(p) => p.Value.clone(),
                None => throw("KeyNotFoundException", k.get()),
            },
            _ => throw("InvalidOperationException", "not an object"),
        }
    }
    pub fn at(&self, i: i32) -> Json {
        match &self.0.n {
            Node::List(l) => unsafe { (*l.at(i)).clone() },
            _ => throw("InvalidOperationException", "not an array"),
        }
    }
    pub fn EnumerateArray(&self) -> Seq<Json> {
        match &self.0.n {
            Node::List(l) => Seq::List(l.clone()),
            _ => throw("InvalidOperationException", "not an array"),
        }
    }
    pub fn EnumerateObject(&self) -> Seq<KeyValuePair<Str, Json>> {
        match &self.0.n {
            Node::Object(l) => Seq::List(l.clone()),
            _ => throw("InvalidOperationException", "not an object"),
        }
    }
    /// (read as a float from its digits, not through a double)
    pub fn GetSingle(&self) -> f32 {
        match &self.0.n {
            Node::Num(_, t) => t.get().parse().unwrap_or_else(|_| bad()),
            _ => throw("InvalidOperationException", "not a number"),
        }
    }
    pub fn GetDouble(&self) -> f64 {
        match &self.0.n {
            Node::Num(v, _) => *v,
            _ => throw("InvalidOperationException", "not a number"),
        }
    }
    pub fn GetInt32(&self) -> i32 {
        self.GetDouble() as i32
    }
    pub fn GetString(&self) -> Str {
        match &self.0.n {
            Node::Text(s) => s.clone(),
            Node::Null => Str::NULL,
            _ => throw("InvalidOperationException", "not a string"),
        }
    }
}
