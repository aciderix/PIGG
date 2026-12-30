//! What goes between the two engines: values, arrays, whole graphs of objects (one met twice is sent once), as bytes in the
//! order of their fields. The other half is written in C# by the same generator (Godot/scripts/Native/Wire.g.cs).

use crate::coll::*;
use crate::dl::Seq;
use crate::mem::*;
use crate::text::Str;
use crate::vec::*;
use std::any::Any;
use std::collections::HashMap;

#[derive(Default)]
pub struct Out {
    pub b: Vec<u8>,
    seen: HashMap<usize, i32, PassBuild>,
}
pub struct In<'a> {
    b: &'a [u8],
    at: usize,
    objs: Vec<Option<Box<dyn Any>>>,
}
impl<'a> In<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        In { b, at: 0, objs: Vec::new() }
    }
    #[inline]
    pub fn take(&mut self, n: usize) -> &'a [u8] {
        if n > self.b.len() - self.at {
            throw("EndOfStreamException", "message too short")
        }
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    /// A class's object: null, one already read, or a new one (its fields follow: `fill` reads them).
    pub fn obj<T: 'static>(&mut self, make: impl FnOnce() -> Ref<T>, fill: impl FnOnce(&Ref<T>, &mut Self)) -> Ref<T> {
        let id = i32::get(self);
        if id < 0 {
            return Ref::NULL;
        }
        if (id as usize) < self.objs.len() {
            return match self.objs[id as usize].as_ref().and_then(|o| o.downcast_ref::<Ref<T>>()) {
                Some(r) => r.clone(),
                None => throw("FormatException", "object of another type"),
            };
        }
        let o = make();
        self.objs.push(Some(Box::new(o.clone())));
        fill(&o, self);
        o
    }
}
impl Out {
    pub fn obj<T>(&mut self, o: &Ref<T>, fill: impl FnOnce(&Ref<T>, &mut Self)) {
        if o.is_null() {
            (-1i32).put(self);
            return;
        }
        let n = self.seen.len() as i32;
        let id = *self.seen.entry(o.0 as usize).or_insert(n);
        id.put(self);
        if id == n {
            fill(o, self)
        }
    }
}

pub trait Wire: Sized {
    /// An array of them goes as it is in memory.
    const BULK: bool = false;
    fn put(&self, w: &mut Out);
    fn get(r: &mut In) -> Self;
}
/// What is reached by reference: a class of the game's (written by the generator), a list, a dictionary.
pub trait WireObj: Sized + 'static {
    fn put_ref(o: &Ref<Self>, w: &mut Out);
    fn get_ref(r: &mut In) -> Ref<Self>;
}
impl<T: WireObj> Wire for Ref<T> {
    fn put(&self, w: &mut Out) {
        T::put_ref(self, w)
    }
    fn get(r: &mut In) -> Self {
        T::get_ref(r)
    }
}
macro_rules! prims { ($($t:ty),*) => { $(impl Wire for $t {
    const BULK: bool = true;
    #[inline] fn put(&self, w: &mut Out) { w.b.extend_from_slice(&self.to_le_bytes()) }
    #[inline] fn get(r: &mut In) -> Self { <$t>::from_le_bytes(r.take(std::mem::size_of::<$t>()).try_into().unwrap()) }
})* } }
prims!(u8, i8, u16, i16, u32, i32, u64, i64, f32, f64);
impl Wire for bool {
    const BULK: bool = true;
    fn put(&self, w: &mut Out) {
        w.b.push(*self as u8)
    }
    fn get(r: &mut In) -> Self {
        r.take(1)[0] != 0
    }
}
impl Wire for () {
    fn put(&self, _w: &mut Out) {}
    fn get(_r: &mut In) -> Self {}
}
/// A plain structure: its fields, all of them.
#[macro_export]
macro_rules! wire_plain { ($($t:ident { $($f:ident),+ })*) => { $(impl $crate::wire::Wire for $t {
    const BULK: bool = true;
    #[inline] fn put(&self, w: &mut $crate::wire::Out) { let _ = ($(&self.$f),+); $crate::wire::put_raw(self, w) }
    #[inline] fn get(r: &mut $crate::wire::In) -> Self { $crate::wire::get_raw(r) }
})* } }
/// A value as it is in memory (the same layout on both sides: their sizes are compared when the engine is loaded).
pub fn put_raw<T: Copy>(x: &T, w: &mut Out) {
    w.b.extend_from_slice(unsafe { std::slice::from_raw_parts(x as *const T as *const u8, std::mem::size_of::<T>()) })
}
pub fn get_raw<T: Copy>(r: &mut In) -> T {
    let b = r.take(std::mem::size_of::<T>());
    unsafe { std::ptr::read_unaligned(b.as_ptr() as *const T) }
}
wire_plain! { NVector2 { X, Y } Vector2 { X, Y } Vector3 { X, Y, Z } Vector4 { X, Y, Z, W } Color { R, G, B, A } Basis { Row0, Row1, Row2 }
    Transform3D { Basis, Origin } Aabb { Position, Size } }

impl Wire for Str {
    fn put(&self, w: &mut Out) {
        if self.is_null() {
            (-1i32).put(w);
            return;
        }
        let b = self.get().as_bytes();
        (b.len() as i32).put(w);
        w.b.extend_from_slice(b)
    }
    fn get(r: &mut In) -> Self {
        let n = i32::get(r);
        if n < 0 {
            return Str::NULL;
        }
        Str::new(&String::from_utf8_lossy(r.take(n as usize)))
    }
}
fn put_slice<T: Wire>(s: &[T], w: &mut Out) {
    (s.len() as i32).put(w);
    if T::BULK {
        w.b.extend_from_slice(unsafe { std::slice::from_raw_parts(s.as_ptr() as *const u8, std::mem::size_of_val(s)) })
    } else {
        for x in s {
            x.put(w)
        }
    }
}
fn get_vec<T: Wire>(r: &mut In) -> Option<Vec<T>> {
    let n = i32::get(r);
    if n < 0 {
        return None;
    }
    let n = n as usize;
    if T::BULK {
        let b = r.take(n * std::mem::size_of::<T>());
        let mut v: Vec<T> = Vec::with_capacity(n);
        unsafe {
            std::ptr::copy_nonoverlapping(b.as_ptr(), v.as_mut_ptr() as *mut u8, b.len());
            v.set_len(n)
        }
        Some(v)
    } else {
        Some((0..n).map(|_| T::get(r)).collect())
    }
}
impl<T: Wire> Wire for Arr<T> {
    fn put(&self, w: &mut Out) {
        if self.is_null() { (-1i32).put(w) } else { put_slice(self.slice(), w) }
    }
    fn get(r: &mut In) -> Self {
        get_vec(r).map_or(Arr::NULL, Arr::from_vec)
    }
}
impl<T: Wire + Val> WireObj for ListV<T> {
    fn put_ref(o: &Ref<Self>, w: &mut Out) {
        if o.is_null() { (-1i32).put(w) } else { put_slice(o.slice(), w) }
    }
    fn get_ref(r: &mut In) -> Ref<Self> {
        get_vec(r).map_or(Ref::NULL, ListV::from_vec)
    }
}
impl<T: Wire + Val> Wire for Seq<T> {
    fn put(&self, w: &mut Out) {
        if self.is_null() { (-1i32).put(w) } else { put_slice(self.slice(), w) }
    }
    fn get(r: &mut In) -> Self {
        get_vec(r).map_or(Seq::Null, |v| Seq::Arr(Arr::from_vec(v)))
    }
}
impl<K: Wire + Key, V: Wire + Val> WireObj for DictV<K, V> {
    fn put_ref(o: &Ref<Self>, w: &mut Out) {
        if o.is_null() {
            (-1i32).put(w);
            return;
        }
        o.Count().put(w);
        let mut i = o.next(-1);
        while i >= 0 {
            unsafe {
                (*o.key(i)).put(w);
                (*o.val(i)).put(w);
            }
            i = o.next(i)
        }
    }
    fn get_ref(r: &mut In) -> Ref<Self> {
        let n = i32::get(r);
        if n < 0 {
            return Ref::NULL;
        }
        let d = DictV::new();
        for _ in 0..n {
            let k = K::get(r);
            d.set(k, V::get(r))
        }
        d
    }
}
impl<T: Wire + Key> WireObj for HashSetV<T> {
    fn put_ref(o: &Ref<Self>, w: &mut Out) {
        if o.is_null() { (-1i32).put(w) } else { put_slice(&o.to_vec(), w) }
    }
    fn get_ref(r: &mut In) -> Ref<Self> {
        get_vec::<T>(r).map_or(Ref::NULL, |v| HashSetV::from_slice(&v))
    }
}
impl<T: Wire + Clone> Wire for Nullable<T> {
    fn put(&self, w: &mut Out) {
        self.has.put(w);
        if self.has {
            self.v.put(w)
        }
    }
    fn get(r: &mut In) -> Self {
        if bool::get(r) { Nullable::some(T::get(r)) } else { Nullable::none() }
    }
}
macro_rules! tuples { ($(($($n:ident $i:tt),+))*) => { $(impl<$($n: Wire),+> Wire for ($($n,)+) {
    fn put(&self, w: &mut Out) { $(self.$i.put(w);)+ }
    fn get(r: &mut In) -> Self { ($($n::get(r),)+) }
})* } }
tuples! { (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) (A 0, B 1, C 2, D 3, E 4, F 5)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7) }
