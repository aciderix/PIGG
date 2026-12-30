//! Strings (immutable, null possible, UTF-16 counted as in .NET), StringBuilder, numbers written and read as .NET does with
//! the invariant culture.

use crate::coll::Key;
use crate::mem::*;
use std::cell::UnsafeCell;
use std::sync::atomic::AtomicU32;

#[repr(C)]
pub struct StrObj {
    h: Hdr,
    p: *const u8,
    n: usize,
    /// Every character on one byte: an index is an offset.
    ascii: bool,
}
unsafe impl Sync for StrObj {}
impl StrObj {
    pub const fn lit(s: &'static str) -> StrObj {
        let b = s.as_bytes();
        let mut i = 0;
        let mut ascii = true;
        while i < b.len() {
            if b[i] >= 128 {
                ascii = false
            }
            i += 1
        }
        StrObj {
            h: Hdr { rc: AtomicU32::new(IMMORTAL), lock: AtomicU32::new(0), lock_n: UnsafeCell::new(0), len: UnsafeCell::new(0) },
            p: s.as_ptr(),
            n: s.len(),
            ascii,
        }
    }
}

/// A literal: no allocation, no count.
#[macro_export]
macro_rules! s {
    ($s:expr) => {{
        static S: $crate::text::StrObj = $crate::text::StrObj::lit($s);
        $crate::text::Str::lit(&S)
    }};
}

#[repr(transparent)]
pub struct Str(*const StrObj);
unsafe impl Send for Str {}
unsafe impl Sync for Str {}
impl Str {
    pub const NULL: Str = Str(std::ptr::null());
    #[inline(always)]
    pub fn lit(s: &'static StrObj) -> Str {
        Str(s)
    }
    pub fn new(s: &str) -> Str {
        let b: Box<[u8]> = s.as_bytes().into();
        let n = b.len();
        let ascii = s.is_ascii();
        let p = Box::into_raw(b) as *const u8;
        Str(Box::into_raw(Box::new(StrObj {
            h: Hdr { rc: AtomicU32::new(1), lock: AtomicU32::new(0), lock_n: UnsafeCell::new(0), len: UnsafeCell::new(0) },
            p,
            n,
            ascii,
        })))
    }
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    #[inline(always)]
    pub fn get(&self) -> &str {
        if self.0.is_null() {
            null_ref()
        }
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts((*self.0).p, (*self.0).n)) }
    }
    /// null reads as "" (concatenation)
    pub fn or_empty(&self) -> &str {
        if self.0.is_null() {
            ""
        } else {
            self.get()
        }
    }
    fn ascii(&self) -> bool {
        if self.0.is_null() {
            null_ref()
        }
        unsafe { (*self.0).ascii }
    }
    pub fn Length(&self) -> i32 {
        if self.ascii() {
            self.get().len() as i32
        } else {
            self.get().encode_utf16().count() as i32
        }
    }
    pub fn at(&self, i: i32) -> u16 {
        let n = self.Length();
        if i as u32 >= n as u32 {
            out_of_range(i, n)
        }
        if self.ascii() {
            self.get().as_bytes()[i as usize] as u16
        } else {
            self.get().encode_utf16().nth(i as usize).unwrap()
        }
    }
    pub fn Substring(&self, from: i32) -> Str {
        self.Substring_2(from, self.Length() - from)
    }
    pub fn Substring_2(&self, from: i32, n: i32) -> Str {
        if from < 0 || n < 0 || from + n > self.Length() {
            throw("ArgumentOutOfRangeException", "Substring")
        }
        if self.ascii() {
            Str::new(&self.get()[from as usize..(from + n) as usize])
        } else {
            let u: Vec<u16> = self.get().encode_utf16().skip(from as usize).take(n as usize).collect();
            Str::new(&String::from_utf16_lossy(&u))
        }
    }
    pub fn StartsWith(&self, o: &Str) -> bool {
        self.get().starts_with(o.get())
    }
    pub fn StartsWithIgnoreCase(&self, o: &Str) -> bool {
        let (a, b) = (self.get().to_uppercase(), o.get().to_uppercase());
        a.starts_with(&b)
    }
    pub fn EndsWith(&self, o: &Str) -> bool {
        self.get().ends_with(o.get())
    }
    pub fn Contains(&self, o: &Str) -> bool {
        self.get().contains(o.get())
    }
    pub fn Contains_char(&self, c: u16) -> bool {
        self.get().encode_utf16().any(|x| x == c)
    }
    pub fn IndexOf(&self, o: &Str) -> i32 {
        self.get().find(o.get()).map_or(-1, |i| self.get()[..i].encode_utf16().count() as i32)
    }
    pub fn IndexOf_char(&self, c: u16) -> i32 {
        self.get().encode_utf16().position(|x| x == c).map_or(-1, |i| i as i32)
    }
    pub fn Trim(&self) -> Str {
        Str::new(self.get().trim())
    }
    pub fn ToLowerInvariant(&self) -> Str {
        Str::new(&self.get().to_lowercase())
    }
    pub fn Replace(&self, a: &Str, b: &Str) -> Str {
        Str::new(&self.get().replace(a.get(), b.or_empty()))
    }
    /// `Split(c, options)`: 1 = RemoveEmptyEntries, 2 = TrimEntries
    pub fn Split(&self, c: u16, options: i32) -> Arr<Str> {
        let sep = char::from_u32(c as u32).unwrap_or('\u{fffd}');
        let mut v = Vec::new();
        for p in self.get().split(sep) {
            let p = if options & 2 != 0 { p.trim() } else { p };
            if options & 1 != 0 && p.is_empty() {
                continue;
            }
            v.push(Str::new(p))
        }
        Arr::from_vec(v)
    }
    pub fn IsNullOrEmpty(s: &Str) -> bool {
        s.is_null() || s.get().is_empty()
    }
    pub fn Join(sep: &Str, v: &[Str]) -> Str {
        let v: Vec<&str> = v.iter().map(|x| x.or_empty()).collect();
        Str::new(&v.join(sep.or_empty()))
    }
    pub fn CompareOrdinal(a: &Str, b: &Str) -> i32 {
        match (a.is_null(), b.is_null()) {
            (true, true) => 0,
            (true, false) => -1,
            (false, true) => 1,
            _ => a.get().encode_utf16().cmp(b.get().encode_utf16()) as i32,
        }
    }
    unsafe fn free(p: *const StrObj) {
        drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut((*p).p as *mut u8, (*p).n)));
        drop(Box::from_raw(p as *mut StrObj))
    }
}
impl Clone for Str {
    #[inline(always)]
    fn clone(&self) -> Self {
        use std::sync::atomic::Ordering::Relaxed;
        let p = self.0;
        if !p.is_null() {
            unsafe {
                if (*p).h.rc.load(Relaxed) & IMMORTAL == 0 {
                    (*p).h.rc.fetch_add(1, Relaxed);
                }
            }
        }
        Str(p)
    }
}
impl Drop for Str {
    #[inline(always)]
    fn drop(&mut self) {
        use std::sync::atomic::{fence, Ordering::*};
        if self.0.is_null() {
            return;
        }
        unsafe {
            if (*self.0).h.rc.load(Relaxed) & IMMORTAL != 0 {
                return;
            }
            if (*self.0).h.rc.fetch_sub(1, Release) == 1 {
                fence(Acquire);
                Str::free(self.0)
            }
        }
    }
}
impl Val for Str {
    fn mark(&self, _r: &mut Region) {
        if !self.0.is_null() {
            unsafe {
                (*self.0).h.rc.fetch_or(IMMORTAL, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
}
impl PartialEq for Str {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0 || !self.0.is_null() && !o.0.is_null() && self.get() == o.get()
    }
}
impl Eq for Str {}
impl Key for Str {
    fn hash_(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for c in self.get().as_bytes().chunks(8) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            h = (h ^ u64::from_le_bytes(b)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            h ^= h >> 32
        }
        h
    }
    fn eq_(&self, o: &Self) -> bool {
        self == o
    }
}
impl std::fmt::Display for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.or_empty())
    }
}
impl std::fmt::Debug for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.or_empty())
    }
}

// ------------------------------------------------------------------ numbers written

/// The value's decimal digits, `n` significant ones, exactly rounded: digits, and the point's place after them (0.d1d2… × 10^scale).
fn digits(x: f64, single: Option<f32>, n: usize) -> (Vec<u8>, i32) {
    let s = match single {
        Some(f) => format!("{:.*e}", n - 1, f),
        None => format!("{:.*e}", n - 1, x),
    };
    let (m, e) = s.split_once('e').unwrap();
    let mut d: Vec<u8> = m.bytes().filter(|c| c.is_ascii_digit()).map(|c| c - b'0').collect();
    let e: i32 = e.parse().unwrap();
    while d.last() == Some(&0) {
        d.pop();
    }
    if d.is_empty() {
        return (d, 0);
    }
    (d, e + 1)
}
/// The fewest digits that read back as the value, the nearest to it; between two as near, the even one (as .NET).
fn shortest(x: f64, single: Option<f32>) -> (Vec<u8>, i32) {
    let say = |more: Option<usize>| match (single, more) {
        (Some(f), None) => format!("{:e}", f),
        (None, None) => format!("{:e}", x),
        (Some(f), Some(n)) => format!("{:.*e}", n, f),
        (None, Some(n)) => format!("{:.*e}", n, x),
    };
    let cut = |s: String| {
        let (m, e) = s.split_once('e').unwrap();
        let d: Vec<u8> = m.bytes().filter(|c| c.is_ascii_digit()).map(|c| c - b'0').collect();
        (d, e.parse::<i32>().unwrap())
    };
    let (mut d, mut e) = cut(say(None));
    let n = d.len();
    if n > 1 {
        let (ex, ee) = cut(say(Some(40)));
        if ee == e && ex[n] == 5 && ex[n + 1..].iter().all(|c| *c == 0) && ex[n - 1] % 2 == 0 {
            (d, e) = (ex[..n].to_vec(), ee)
        }
    }
    while d.last() == Some(&0) {
        d.pop();
    }
    if d.is_empty() {
        return (d, 0);
    }
    (d, e + 1)
}
/// .NET's RoundNumber: the digits cut after `pos`, half up.
fn round_at(d: &mut Vec<u8>, scale: &mut i32, pos: i32) {
    let pos = pos.max(0) as usize;
    if d.len() > pos {
        let up = d[pos] >= 5;
        d.truncate(pos);
        if up {
            let mut i = pos;
            loop {
                if i == 0 {
                    *scale += 1;
                    d.clear();
                    d.push(1);
                    break;
                }
                i -= 1;
                if d[i] < 9 {
                    d[i] += 1;
                    d.truncate(i + 1);
                    break;
                }
            }
        }
    }
    while d.last() == Some(&0) {
        d.pop();
    }
    if d.is_empty() {
        *scale = 0
    }
}

/// A picture ("0", "0.00", "0.##", "00"): digits only, one point.
fn picture(d: &mut Vec<u8>, mut scale: i32, neg: bool, f: &str, out: &mut String) {
    let (a, b) = f.split_once('.').unwrap_or((f, ""));
    if !a.bytes().chain(b.bytes()).all(|c| c == b'0' || c == b'#') {
        throw("FormatException", format!("number format « {f} »"))
    }
    let (int_min, dec_max) = (a.bytes().skip_while(|c| *c == b'#').count() as i32, b.len() as i32);
    let dec_min = b.bytes().rposition(|c| c == b'0').map_or(0, |i| i as i32 + 1);
    let cut = scale + dec_max;
    round_at(d, &mut scale, cut);
    // (.NET keeps the sign of a negative rounded to zero)
    if neg {
        out.push('-')
    }
    let int_n = scale.max(0);
    for _ in int_n..int_min {
        out.push('0')
    }
    let dig = |i: i32| if i >= 0 && (i as usize) < d.len() { (b'0' + d[i as usize]) as char } else { '0' };
    for i in 0..int_n {
        out.push(dig(i))
    }
    let have = (d.len() as i32 - scale).max(0).min(dec_max).max(dec_min);
    if have > 0 {
        out.push('.');
        for i in 0..have {
            out.push(dig(scale + i))
        }
    }
}

fn float(x: f64, single: Option<f32>, f: &str, out: &mut String) {
    if x.is_nan() {
        out.push_str("NaN");
        return;
    }
    if x.is_infinite() {
        out.push_str(if x < 0.0 { "-Infinity" } else { "Infinity" });
        return;
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let asx = single.map(|s| s.abs());
    let c = f.bytes().next().unwrap_or(b'R');
    let rest: Option<usize> = if f.len() > 1 { f[1..].parse().ok() } else { None };
    if f.is_empty() || (c == b'R' || c == b'G') && f.len() == 1 {
        let (d, scale) = shortest(ax, asx);
        if d.is_empty() {
            out.push_str(if neg { "-0" } else { "0" });
            return;
        }
        if neg {
            out.push('-')
        }
        let most = (d.len() as i32).max(if single.is_some() { 9 } else { 17 });
        let (mut pos, sci) = if scale > most || scale < -3 { (1, true) } else { (scale, false) };
        let mut i = 0usize;
        if pos > 0 {
            while pos > 0 {
                out.push(if i < d.len() { (b'0' + d[i]) as char } else { '0' });
                i += 1;
                pos -= 1
            }
        } else {
            out.push('0')
        }
        if i < d.len() || pos < 0 {
            out.push('.');
            while pos < 0 {
                out.push('0');
                pos += 1
            }
            while i < d.len() {
                out.push((b'0' + d[i]) as char);
                i += 1
            }
        }
        if sci {
            let e = scale - 1;
            out.push_str(&format!("E{}{:02}", if e < 0 { '-' } else { '+' }, e.abs()))
        }
        return;
    }
    if (c == b'F' || c == b'f') && (f.len() == 1 || rest.is_some()) {
        let n = rest.unwrap_or(2);
        let t = match asx {
            Some(v) => format!("{:.*}", n, v),
            None => format!("{:.*}", n, ax),
        };
        // (.NET Core 3 and later keep the sign of a negative rounded to zero with F)
        if neg {
            out.push('-')
        }
        out.push_str(&t);
        return;
    }
    let (mut d, scale) = if ax == 0.0 { (Vec::new(), 0) } else { digits(ax, asx, if single.is_some() { 7 } else { 15 }) };
    picture(&mut d, scale, neg, f, out)
}

fn integer(neg: bool, a: u64, bits: u32, two: u64, f: &str, out: &mut String) {
    let c = f.bytes().next().unwrap_or(b'D');
    let rest: usize = if f.len() > 1 { f[1..].parse().unwrap_or(usize::MAX) } else { 0 };
    let _ = bits;
    if (c == b'X' || c == b'x') && rest != usize::MAX {
        out.push_str(&if c == b'x' { format!("{:0w$x}", two, w = rest) } else { format!("{:0w$X}", two, w = rest) });
        return;
    }
    if f.is_empty() || (c == b'D' || c == b'd' || c == b'G' || c == b'R') && rest != usize::MAX {
        if neg {
            out.push('-')
        }
        out.push_str(&format!("{:0w$}", a, w = rest));
        return;
    }
    let mut d: Vec<u8> = a.to_string().bytes().map(|c| c - b'0').collect();
    let scale = if a == 0 { 0 } else { d.len() as i32 };
    while d.last() == Some(&0) {
        d.pop();
    }
    picture(&mut d, scale, neg, f, out)
}

/// What an interpolated string or a concatenation can hold.
pub trait Fmt {
    fn fmt_(&self, f: &str, out: &mut String);
}
macro_rules! fmts { ($($t:ty: $u:ty),*) => { $(impl Fmt for $t {
    fn fmt_(&self, f: &str, out: &mut String) { integer(*self < 0, (*self as i64).unsigned_abs(), <$t>::BITS, *self as $u as u64, f, out) }
})* } }
fmts!(i8: u8, i16: u16, i32: u32, i64: u64);
macro_rules! fmtu { ($($t:ty),*) => { $(impl Fmt for $t {
    fn fmt_(&self, f: &str, out: &mut String) { integer(false, *self as u64, <$t>::BITS, *self as u64, f, out) }
})* } }
fmtu!(u8, u32, u64);
/// (a C# char is a u16 here, as a ushort is: the translator writes a ushort's number itself)
impl Fmt for u16 {
    fn fmt_(&self, _f: &str, out: &mut String) {
        out.push(char::from_u32(*self as u32).unwrap_or('\u{fffd}'))
    }
}
impl Fmt for f32 {
    fn fmt_(&self, f: &str, out: &mut String) {
        float(*self as f64, Some(*self), f, out)
    }
}
impl Fmt for f64 {
    fn fmt_(&self, f: &str, out: &mut String) {
        float(*self, None, f, out)
    }
}
impl Fmt for bool {
    fn fmt_(&self, _f: &str, out: &mut String) {
        out.push_str(if *self { "True" } else { "False" })
    }
}
impl Fmt for Str {
    fn fmt_(&self, _f: &str, out: &mut String) {
        out.push_str(self.or_empty())
    }
}
impl<T: Fmt> Fmt for Nullable<T> {
    fn fmt_(&self, f: &str, out: &mut String) {
        if self.has {
            self.v.fmt_(f, out)
        }
    }
}
macro_rules! fmtt { ($(($($n:ident $i:tt),+))*) => { $(impl<$($n: Fmt),+> Fmt for ($($n,)+) {
    fn fmt_(&self, _f: &str, out: &mut String) {
        out.push('(');
        $(if $i > 0 { out.push_str(", ") } self.$i.fmt_("", out);)+
        out.push(')')
    }
})* } }
fmtt! { (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) }

/// `x.ToString(f)`
pub fn to_str<T: Fmt>(x: &T, f: &str) -> Str {
    let mut o = String::new();
    x.fmt_(f, &mut o);
    Str::new(&o)
}
/// `{x,12:f}`
pub fn fmt_pad<T: Fmt>(x: &T, f: &str, width: i32, out: &mut String) {
    let mut o = String::new();
    x.fmt_(f, &mut o);
    let pad = (width.unsigned_abs() as usize).saturating_sub(o.encode_utf16().count());
    if width > 0 {
        out.extend(std::iter::repeat_n(' ', pad))
    }
    out.push_str(&o);
    if width < 0 {
        out.extend(std::iter::repeat_n(' ', pad))
    }
}

// ------------------------------------------------------------------ numbers read

pub fn parse_f64(s: &Str) -> Option<f64> {
    if s.is_null() {
        return None;
    }
    let t = s.get().trim();
    if t.is_empty() || t.bytes().any(|c| !(c.is_ascii_digit() || matches!(c, b'+' | b'-' | b'.' | b'e' | b'E' | b','))) {
        return match t {
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            _ => None,
        };
    }
    t.replace(',', "").parse().ok()
}
pub fn f64_parse(s: &Str) -> f64 {
    parse_f64(s).unwrap_or_else(|| throw("FormatException", format!("The input string '{}' was not in a correct format.", s.or_empty())))
}
pub fn f32_parse(s: &Str) -> f32 {
    match s.get().trim().replace(',', "").parse() {
        Ok(v) => v,
        Err(_) => throw("FormatException", format!("The input string '{}' was not in a correct format.", s.or_empty())),
    }
}
pub unsafe fn f64_try_parse(s: &Str, v: *mut f64) -> bool {
    let r = parse_f64(s);
    *v = r.unwrap_or(0.0);
    r.is_some()
}
pub unsafe fn i32_try_parse(s: &Str, v: *mut i32) -> bool {
    let r = if s.is_null() { None } else { s.get().trim().parse::<i32>().ok() };
    *v = r.unwrap_or(0);
    r.is_some()
}

// ------------------------------------------------------------------ StringBuilder

pub struct StringBuilderV {
    s: UnsafeCell<String>,
    /// The character last read.
    c: UnsafeCell<u16>,
}
impl Fmt for StringBuilder {
    fn fmt_(&self, _f: &str, out: &mut String) {
        if !self.is_null() {
            out.push_str(self.s())
        }
    }
}
pub type StringBuilder = Ref<StringBuilderV>;
impl Body for StringBuilderV {
    fn mark(&self, _r: &mut Region) {}
}
impl StringBuilderV {
    pub fn new() -> StringBuilder {
        Ref::new(StringBuilderV { s: UnsafeCell::new(String::new()), c: UnsafeCell::new(0) })
    }
    #[allow(clippy::mut_from_ref)]
    pub fn s(&self) -> &mut String {
        unsafe { &mut *self.s.get() }
    }
    pub fn Length(&self) -> i32 {
        self.s().encode_utf16().count() as i32
    }
    pub fn at(&self, i: i32) -> *const u16 {
        let c = self.s().encode_utf16().nth(i as usize).unwrap_or_else(|| out_of_range(i, self.Length()));
        unsafe { *self.c.get() = c }
        self.c.get()
    }
    pub fn last(&self, k: i32) -> *const u16 {
        self.at(self.Length() - k)
    }
    pub fn ToString(&self) -> Str {
        Str::new(self.s())
    }
    pub fn Clear(&self) {
        self.s().clear()
    }
}
