//! List, Dictionary, HashSet, Queue, Stack and their concurrent kin, as .NET's: the same order when gone through (a
//! dictionary's is its insertions', a removed entry's place taken again by the next), the same exceptions.

use crate::mem::*;
use crate::sort::*;
use std::cell::UnsafeCell;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::atomic::{AtomicPtr, Ordering::*};

// ------------------------------------------------------------------ equality and keys

/// `EqualityComparer<T>.Default`: equality and a hash (its value never shows).
pub trait Key: Val {
    fn hash_(&self) -> u64;
    fn eq_(&self, o: &Self) -> bool;
}
#[inline(always)]
fn mix(h: u64) -> u64 {
    let h = (h ^ (h >> 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^ (h >> 29)
}
macro_rules! keyi { ($($t:ty),*) => { $(impl Key for $t {
    #[inline(always)] fn hash_(&self) -> u64 { mix(*self as u64) }
    #[inline(always)] fn eq_(&self, o: &Self) -> bool { self == o }
})* } }
keyi!(bool, u8, i8, u16, i16, u32, i32, u64, i64);
macro_rules! keyf { ($($t:ty),*) => { $(impl Key for $t {
    fn hash_(&self) -> u64 { if *self == 0.0 { 0 } else if self.is_nan() { 1 } else { mix(self.to_bits() as u64) } }
    fn eq_(&self, o: &Self) -> bool { self == o || self.is_nan() && o.is_nan() }
})* } }
keyf!(f32, f64);
macro_rules! keyt { ($(($($n:ident $i:tt),+))*) => { $(impl<$($n: Key),+> Key for ($($n,)+) {
    #[inline] fn hash_(&self) -> u64 { let mut h = 17u64; $(h = mix(h.wrapping_mul(31).wrapping_add(self.$i.hash_()));)+ h }
    #[inline] fn eq_(&self, o: &Self) -> bool { true $(&& self.$i.eq_(&o.$i))+ }
})* } }
keyt! { (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) }
impl<T: Body> Key for Ref<T> {
    fn hash_(&self) -> u64 {
        mix(self.0 as u64)
    }
    fn eq_(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T: Val> Key for Arr<T> {
    fn hash_(&self) -> u64 {
        mix(self.0 as u64)
    }
    fn eq_(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}

#[derive(Default)]
pub struct Pass(u64);
impl Hasher for Pass {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _b: &[u8]) {}
    fn write_u64(&mut self, v: u64) {
        self.0 = v
    }
}
pub type PassBuild = BuildHasherDefault<Pass>;

// ------------------------------------------------------------------ List<T>

pub struct ListV<T> {
    v: UnsafeCell<Vec<T>>,
}
pub type List<T> = Ref<ListV<T>>;
impl<T: Val> Body for ListV<T> {
    fn mark(&self, r: &mut Region) {
        if !T::PLAIN {
            for x in self.v().iter() {
                x.mark(r)
            }
        }
    }
}
impl<T: Val> ListV<T> {
    pub fn new() -> List<T> {
        Ref::new(ListV { v: UnsafeCell::new(Vec::new()) })
    }
    pub fn cap(n: i32) -> List<T> {
        if n < 0 {
            throw("ArgumentOutOfRangeException", "capacity")
        }
        Ref::new(ListV { v: UnsafeCell::new(Vec::with_capacity(n as usize)) })
    }
    pub fn from_vec(v: Vec<T>) -> List<T> {
        Ref::new(ListV { v: UnsafeCell::new(v) })
    }
    pub fn from_arr(a: &Arr<T>) -> List<T> {
        Self::from_vec(a.slice().to_vec())
    }
    pub fn from_list(a: &List<T>) -> List<T> {
        Self::from_vec(a.v().clone())
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    pub fn v(&self) -> &mut Vec<T> {
        unsafe { &mut *self.v.get() }
    }
    #[inline(always)]
    pub fn slice(&self) -> &[T] {
        self.v()
    }
    #[inline(always)]
    pub fn Count(&self) -> i32 {
        self.v().len() as i32
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> *mut T {
        let v = self.v();
        if i as u32 as usize >= v.len() {
            throw("ArgumentOutOfRangeException", format!("index {i} of {}", v.len()))
        }
        unsafe { v.as_mut_ptr().add(i as usize) }
    }
    #[inline(always)]
    pub fn last(&self, k: i32) -> *mut T {
        self.at(self.Count() - k)
    }
    #[inline(always)]
    pub fn Add(&self, x: T) {
        self.v().push(x)
    }
    pub fn AddRange(&self, o: &[T]) {
        // (a list added to itself: its items copied first)
        let more = o.to_vec();
        self.v().extend(more)
    }
    pub fn Clear(&self) {
        self.v().clear()
    }
    fn check(&self, i: i32, n: i32) {
        if i < 0 || n < 0 || i as i64 + n as i64 > self.Count() as i64 {
            throw("ArgumentException", format!("range {i}+{n} of {}", self.Count()))
        }
    }
    pub fn Insert(&self, i: i32, x: T) {
        self.check(i, 0);
        self.v().insert(i as usize, x)
    }
    pub fn InsertRange(&self, i: i32, o: &[T]) {
        self.check(i, 0);
        let more = o.to_vec();
        self.v().splice(i as usize..i as usize, more);
    }
    pub fn RemoveAt(&self, i: i32) {
        self.check(i, 1);
        self.v().remove(i as usize);
    }
    pub fn RemoveRange(&self, i: i32, n: i32) {
        self.check(i, n);
        self.v().drain(i as usize..(i + n) as usize);
    }
    pub fn GetRange(&self, i: i32, n: i32) -> List<T> {
        self.check(i, n);
        Self::from_vec(self.v()[i as usize..(i + n) as usize].to_vec())
    }
    pub fn Reverse(&self) {
        self.v().reverse()
    }
    pub fn Reverse_2(&self, i: i32, n: i32) {
        self.check(i, n);
        self.v()[i as usize..(i + n) as usize].reverse()
    }
    pub fn ToArray(&self) -> Arr<T> {
        Arr::from_vec(self.v().clone())
    }
    pub fn RemoveAll(&self, f: impl Fn(&T) -> bool) -> i32 {
        // (the items as they were when the test began, as .NET's: it reads them in place, in order)
        let n = self.Count();
        self.v().retain(|x| !f(x));
        n - self.Count()
    }
    pub fn Exists(&self, f: impl Fn(&T) -> bool) -> bool {
        self.FindIndex(f) >= 0
    }
    pub fn TrueForAll(&self, f: impl Fn(&T) -> bool) -> bool {
        self.v().iter().all(f)
    }
    pub fn Find(&self, f: impl Fn(&T) -> bool) -> T {
        match self.v().iter().find(|x| f(x)) {
            Some(x) => x.clone(),
            None => zero(),
        }
    }
    pub fn FindAll(&self, f: impl Fn(&T) -> bool) -> List<T> {
        Self::from_vec(self.v().iter().filter(|x| f(x)).cloned().collect())
    }
    pub fn FindIndex(&self, f: impl Fn(&T) -> bool) -> i32 {
        self.v().iter().position(f).map_or(-1, |i| i as i32)
    }
    pub fn FindLastIndex(&self, f: impl Fn(&T) -> bool) -> i32 {
        self.v().iter().rposition(f).map_or(-1, |i| i as i32)
    }
    pub fn ConvertAll<U: Val>(&self, f: impl Fn(&T) -> U) -> List<U> {
        ListV::from_vec(self.v().iter().map(f).collect())
    }
    pub fn Sort_by(&self, c: impl Fn(&T, &T) -> i32) {
        sort_by(self.v(), c)
    }
}
impl<T: Val + Ord_> ListV<T> {
    /// (where the item is, or, less one and negative, where it would go)
    pub fn BinarySearch(&self, x: &T) -> i32 {
        let v = self.v();
        let (mut lo, mut hi) = (0i32, v.len() as i32 - 1);
        while lo <= hi {
            let i = lo + ((hi - lo) >> 1);
            let c = v[i as usize].cmp_(x);
            if c == 0 {
                return i;
            }
            if c < 0 {
                lo = i + 1
            } else {
                hi = i - 1
            }
        }
        !lo
    }
    pub fn Sort(&self) {
        sort(self.v())
    }
}
impl<T: Key> ListV<T> {
    pub fn IndexOf(&self, x: &T) -> i32 {
        self.v().iter().position(|y| y.eq_(x)).map_or(-1, |i| i as i32)
    }
    pub fn Contains(&self, x: &T) -> bool {
        self.IndexOf(x) >= 0
    }
    pub fn Remove(&self, x: &T) -> bool {
        let i = self.IndexOf(x);
        if i >= 0 {
            self.RemoveAt(i);
        }
        i >= 0
    }
}

// ------------------------------------------------------------------ Dictionary<K, V>, HashSet<T>

struct Entry<K, V> {
    hash: u64,
    /// The next of its bucket (-1: none), or, for an entry given back, -3 less the next one given back.
    next: i32,
    k: K,
    v: V,
}

/// .NET's Dictionary: entries in the order they came, those given back taken again last first.
pub struct Table<K, V> {
    buckets: Vec<i32>,
    entries: Vec<Entry<K, V>>,
    free: i32,
    free_n: i32,
}
impl<K: Key, V: Val> Table<K, V> {
    pub const fn new() -> Self {
        Table { buckets: Vec::new(), entries: Vec::new(), free: -1, free_n: 0 }
    }
    #[inline(always)]
    pub fn count(&self) -> i32 {
        self.entries.len() as i32 - self.free_n
    }
    #[inline]
    pub fn find(&self, k: &K) -> i32 {
        if self.buckets.is_empty() {
            return -1;
        }
        let h = k.hash_();
        let mut i = self.buckets[(h as usize) & (self.buckets.len() - 1)] - 1;
        while i >= 0 {
            let e = &self.entries[i as usize];
            if e.hash == h && e.k.eq_(k) {
                return i;
            }
            i = e.next
        }
        -1
    }
    fn grow(&mut self) {
        let n = (self.buckets.len() * 2).max(8);
        self.buckets.clear();
        self.buckets.resize(n, 0);
        for i in 0..self.entries.len() {
            let e = &mut self.entries[i];
            if e.next >= -1 {
                let b = (e.hash as usize) & (n - 1);
                e.next = self.buckets[b] - 1;
                self.buckets[b] = i as i32 + 1
            }
        }
    }
    /// The key's entry, made (its value left as given) if there was none: its index, and whether it was made.
    pub fn insert(&mut self, k: K, v: V, over: bool) -> (i32, bool) {
        let i = self.find(&k);
        if i >= 0 {
            if over {
                self.entries[i as usize].v = v
            }
            return (i, false);
        }
        let h = k.hash_();
        if self.free_n == 0 && self.entries.len() >= self.buckets.len() {
            self.grow()
        }
        let b = (h as usize) & (self.buckets.len() - 1);
        let e = Entry { hash: h, next: self.buckets[b] - 1, k, v };
        let at = if self.free_n > 0 {
            let at = self.free;
            self.free = -3 - self.entries[at as usize].next;
            self.free_n -= 1;
            self.entries[at as usize] = e;
            at
        } else {
            self.entries.push(e);
            self.entries.len() as i32 - 1
        };
        self.buckets[b] = at + 1;
        (at, true)
    }
    pub fn remove(&mut self, k: &K) -> Option<V> {
        let at = self.find(k);
        if at < 0 {
            return None;
        }
        let (h, next) = (self.entries[at as usize].hash, self.entries[at as usize].next);
        let b = (h as usize) & (self.buckets.len() - 1);
        if self.buckets[b] - 1 == at {
            self.buckets[b] = next + 1
        } else {
            let mut i = self.buckets[b] - 1;
            while self.entries[i as usize].next != at {
                i = self.entries[i as usize].next
            }
            self.entries[i as usize].next = next
        }
        let e = &mut self.entries[at as usize];
        e.next = -3 - self.free;
        e.k = zero();
        let v = std::mem::replace(&mut e.v, zero());
        self.free = at;
        self.free_n += 1;
        Some(v)
    }
    pub fn clear(&mut self) {
        self.buckets.iter_mut().for_each(|b| *b = 0);
        self.entries.clear();
        self.free = -1;
        self.free_n = 0
    }
    /// The entries' places taken, in order: `next(-1)`, then from the last given; -1 at the end.
    #[inline(always)]
    pub fn next(&self, i: i32) -> i32 {
        let mut i = i + 1;
        while (i as usize) < self.entries.len() {
            if self.entries[i as usize].next >= -1 {
                return i;
            }
            i += 1
        }
        -1
    }
    fn mark_(&self, r: &mut Region) {
        if K::PLAIN && V::PLAIN {
            return;
        }
        for e in &self.entries {
            if e.next >= -1 {
                e.k.mark(r);
                e.v.mark(r)
            }
        }
    }
}

pub struct DictV<K, V> {
    t: UnsafeCell<Table<K, V>>,
}
pub type Dict<K, V> = Ref<DictV<K, V>>;
impl<K: Key, V: Val> Body for DictV<K, V> {
    fn mark(&self, r: &mut Region) {
        self.t().mark_(r)
    }
}
impl<K: Key, V: Val> DictV<K, V> {
    pub fn new() -> Dict<K, V> {
        Ref::new(DictV { t: UnsafeCell::new(Table::new()) })
    }
    pub fn from_dict(o: &Dict<K, V>) -> Dict<K, V> {
        let d = Self::new();
        let mut i = o.next(-1);
        while i >= 0 {
            d.set(unsafe { (*o.key(i)).clone() }, unsafe { (*o.val(i)).clone() });
            i = o.next(i)
        }
        d
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    fn t(&self) -> &mut Table<K, V> {
        unsafe { &mut *self.t.get() }
    }
    pub fn Count(&self) -> i32 {
        self.t().count()
    }
    /// `d[k]` read
    pub fn at(&self, k: &K) -> *mut V {
        let t = self.t();
        let i = t.find(k);
        if i < 0 {
            throw("KeyNotFoundException", "The given key was not present in the dictionary.")
        }
        &mut t.entries[i as usize].v
    }
    /// `d[k] = v`
    pub fn set(&self, k: K, v: V) {
        self.t().insert(k, v, true);
    }
    pub fn Add(&self, k: K, v: V) {
        if !self.t().insert(k, v, false).1 {
            throw("ArgumentException", "An item with the same key has already been added.")
        }
    }
    pub fn TryAdd(&self, k: K, v: V) -> bool {
        self.t().insert(k, v, false).1
    }
    pub fn ContainsKey(&self, k: &K) -> bool {
        self.t().find(k) >= 0
    }
    pub unsafe fn TryGetValue(&self, k: &K, v: *mut V) -> bool {
        let t = self.t();
        let i = t.find(k);
        *v = if i < 0 { zero() } else { t.entries[i as usize].v.clone() };
        i >= 0
    }
    pub fn GetValueOrDefault(&self, k: &K) -> V {
        let t = self.t();
        let i = t.find(k);
        if i < 0 {
            zero()
        } else {
            t.entries[i as usize].v.clone()
        }
    }
    pub fn Remove(&self, k: &K) -> bool {
        self.t().remove(k).is_some()
    }
    pub unsafe fn Remove_2(&self, k: &K, v: *mut V) -> bool {
        match self.t().remove(k) {
            Some(x) => {
                *v = x;
                true
            }
            None => {
                *v = zero();
                false
            }
        }
    }
    pub fn Clear(&self) {
        self.t().clear()
    }
    #[inline(always)]
    pub fn next(&self, i: i32) -> i32 {
        self.t().next(i)
    }
    #[inline(always)]
    pub fn key(&self, i: i32) -> *const K {
        &self.t().entries[i as usize].k
    }
    #[inline(always)]
    pub fn val(&self, i: i32) -> *mut V {
        &mut self.t().entries[i as usize].v
    }
    pub fn pairs(&self) -> Vec<crate::vec::KeyValuePair<K, V>> {
        let mut v = Vec::with_capacity(self.Count() as usize);
        let mut i = self.next(-1);
        while i >= 0 {
            let e = &self.t().entries[i as usize];
            v.push(crate::vec::KeyValuePair::new(e.k.clone(), e.v.clone()));
            i = self.next(i)
        }
        v
    }
    pub fn Keys(&self) -> List<K> {
        let mut v = Vec::with_capacity(self.Count() as usize);
        let mut i = self.next(-1);
        while i >= 0 {
            v.push(self.t().entries[i as usize].k.clone());
            i = self.next(i)
        }
        ListV::from_vec(v)
    }
    pub fn Values(&self) -> List<V> {
        let mut v = Vec::with_capacity(self.Count() as usize);
        let mut i = self.next(-1);
        while i >= 0 {
            v.push(self.t().entries[i as usize].v.clone());
            i = self.next(i)
        }
        ListV::from_vec(v)
    }
}

pub struct HashSetV<T> {
    t: UnsafeCell<Table<T, ()>>,
}
pub type HashSet<T> = Ref<HashSetV<T>>;
impl<T: Key> Body for HashSetV<T> {
    fn mark(&self, r: &mut Region) {
        self.t().mark_(r)
    }
}
impl<T: Key> HashSetV<T> {
    pub fn new() -> HashSet<T> {
        Ref::new(HashSetV { t: UnsafeCell::new(Table::new()) })
    }
    pub fn from_slice(s: &[T]) -> HashSet<T> {
        let h = Self::new();
        for x in s {
            h.Add(x.clone());
        }
        h
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    fn t(&self) -> &mut Table<T, ()> {
        unsafe { &mut *self.t.get() }
    }
    pub fn Count(&self) -> i32 {
        self.t().count()
    }
    pub fn Add(&self, x: T) -> bool {
        self.t().insert(x, (), false).1
    }
    pub fn Contains(&self, x: &T) -> bool {
        self.t().find(x) >= 0
    }
    pub fn Remove(&self, x: &T) -> bool {
        self.t().remove(x).is_some()
    }
    pub fn Clear(&self) {
        self.t().clear()
    }
    #[inline(always)]
    pub fn next(&self, i: i32) -> i32 {
        self.t().next(i)
    }
    #[inline(always)]
    pub fn key(&self, i: i32) -> *const T {
        &self.t().entries[i as usize].k
    }
    pub fn to_vec(&self) -> Vec<T> {
        let mut v = Vec::with_capacity(self.Count() as usize);
        let mut i = self.next(-1);
        while i >= 0 {
            v.push(self.t().entries[i as usize].k.clone());
            i = self.next(i)
        }
        v
    }
}

// ------------------------------------------------------------------ Queue<T>, Stack<T>

pub struct QueueV<T> {
    v: UnsafeCell<std::collections::VecDeque<T>>,
}
pub type Queue<T> = Ref<QueueV<T>>;
impl<T: Val> Body for QueueV<T> {
    fn mark(&self, r: &mut Region) {
        for x in self.v().iter() {
            x.mark(r)
        }
    }
}
impl<T: Val> QueueV<T> {
    pub fn new() -> Queue<T> {
        Ref::new(QueueV { v: UnsafeCell::new(Default::default()) })
    }
    #[allow(clippy::mut_from_ref)]
    pub fn v(&self) -> &mut std::collections::VecDeque<T> {
        unsafe { &mut *self.v.get() }
    }
    pub fn Count(&self) -> i32 {
        self.v().len() as i32
    }
    pub fn Enqueue(&self, x: T) {
        self.v().push_back(x)
    }
    pub fn Dequeue(&self) -> T {
        self.v().pop_front().unwrap_or_else(|| throw("InvalidOperationException", "Queue empty."))
    }
    pub fn Peek(&self) -> T {
        self.v().front().cloned().unwrap_or_else(|| throw("InvalidOperationException", "Queue empty."))
    }
    pub unsafe fn TryDequeue(&self, x: *mut T) -> bool {
        match self.v().pop_front() {
            Some(y) => {
                *x = y;
                true
            }
            None => {
                *x = zero();
                false
            }
        }
    }
    pub fn Clear(&self) {
        self.v().clear()
    }
}

pub struct StackV<T> {
    v: UnsafeCell<Vec<T>>,
}
pub type Stack<T> = Ref<StackV<T>>;
impl<T: Val> Body for StackV<T> {
    fn mark(&self, r: &mut Region) {
        for x in self.v().iter() {
            x.mark(r)
        }
    }
}
impl<T: Val> StackV<T> {
    pub fn new() -> Stack<T> {
        Ref::new(StackV { v: UnsafeCell::new(Vec::new()) })
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    pub fn v(&self) -> &mut Vec<T> {
        unsafe { &mut *self.v.get() }
    }
    #[inline(always)]
    pub fn Count(&self) -> i32 {
        self.v().len() as i32
    }
    #[inline(always)]
    pub fn Push(&self, x: T) {
        self.v().push(x)
    }
    #[inline(always)]
    pub fn Pop(&self) -> T {
        self.v().pop().unwrap_or_else(|| throw("InvalidOperationException", "Stack empty."))
    }
    pub fn Peek(&self) -> T {
        self.v().last().cloned().unwrap_or_else(|| throw("InvalidOperationException", "Stack empty."))
    }
    pub fn Clear(&self) {
        self.v().clear()
    }
}

// ------------------------------------------------------------------ the concurrent ones

/// A table read without a lock, by many at once; written under one. What a reader may still be looking at when it is replaced is
/// let go a while later.
pub struct Shelf<K, V> {
    at: AtomicPtr<Slots<K, V>>,
    write: std::sync::Mutex<i32>,
}
struct Node<K, V> {
    hash: u64,
    k: K,
    v: V,
}
struct Slots<K, V> {
    s: Box<[AtomicPtr<Node<K, V>>]>,
    /// Taken, gone ones included.
    used: std::sync::atomic::AtomicUsize,
}
unsafe impl<K, V> Sync for Shelf<K, V> {}
unsafe impl<K, V> Send for Shelf<K, V> {}
const GONE: usize = 1;
struct Late<T>(*mut T);
impl<T> Drop for Late<T> {
    fn drop(&mut self) {
        drop(unsafe { Box::from_raw(self.0) })
    }
}
impl<K: Key, V: Val> Shelf<K, V> {
    pub const fn new() -> Self {
        Shelf { at: AtomicPtr::new(std::ptr::null_mut()), write: std::sync::Mutex::new(0) }
    }
    #[inline]
    fn find(&self, k: &K) -> Option<&Node<K, V>> {
        unsafe {
            let t = self.at.load(Acquire);
            if t.is_null() {
                return None;
            }
            let (s, h) = (&(*t).s, k.hash_());
            let mask = s.len() - 1;
            let mut i = h as usize & mask;
            loop {
                let n = s[i].load(Acquire);
                if n.is_null() {
                    return None;
                }
                if n as usize != GONE && (*n).hash == h && (*n).k.eq_(k) {
                    return Some(&*n);
                }
                i = (i + 1) & mask
            }
        }
    }
    #[inline]
    pub fn get(&self, k: &K) -> Option<V> {
        self.find(k).map(|n| n.v.clone())
    }
    /// The value now there: the one given, or, unless `over`, the one already there.
    pub fn put(&self, k: K, v: V, over: bool) -> (V, bool) {
        let mut count = self.write.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let mut t = self.at.load(Relaxed);
            if t.is_null() || ((*t).used.load(Relaxed) + 1) * 4 > (&(*t).s).len() * 3 {
                let n = ((*count as usize + 1) * 2).next_power_of_two().max(16);
                let new = Slots { s: (0..n).map(|_| AtomicPtr::new(std::ptr::null_mut())).collect(), used: Default::default() };
                if !t.is_null() {
                    for x in (*t).s.iter() {
                        let p = x.load(Relaxed);
                        if !p.is_null() && p as usize != GONE {
                            let mut i = (*p).hash as usize & (n - 1);
                            while !new.s[i].load(Relaxed).is_null() {
                                i = (i + 1) & (n - 1)
                            }
                            new.s[i].store(p, Relaxed);
                            new.used.fetch_add(1, Relaxed);
                        }
                    }
                }
                let new = Box::into_raw(Box::new(new));
                self.at.store(new, Release);
                if !t.is_null() {
                    bury(Late(t))
                }
                t = new
            }
            let s = &(*t).s;
            let (h, mask) = (k.hash_(), s.len() - 1);
            let mut i = h as usize & mask;
            loop {
                let n = s[i].load(Relaxed);
                if n.is_null() {
                    let made = v.clone();
                    s[i].store(Box::into_raw(Box::new(Node { hash: h, k, v })), Release);
                    (*t).used.fetch_add(1, Relaxed);
                    *count += 1;
                    return (made, true);
                }
                if n as usize != GONE && (*n).hash == h && (*n).k.eq_(&k) {
                    if !over {
                        return ((*n).v.clone(), false);
                    }
                    let made = v.clone();
                    s[i].store(Box::into_raw(Box::new(Node { hash: h, k, v })), Release);
                    bury(Late(n));
                    return (made, false);
                }
                i = (i + 1) & mask
            }
        }
    }
    pub fn take(&self, k: &K) -> Option<V> {
        let mut count = self.write.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            let t = self.at.load(Relaxed);
            if t.is_null() {
                return None;
            }
            let (s, h) = (&(*t).s, k.hash_());
            let mask = s.len() - 1;
            let mut i = h as usize & mask;
            loop {
                let n = s[i].load(Relaxed);
                if n.is_null() {
                    return None;
                }
                if n as usize != GONE && (*n).hash == h && (*n).k.eq_(k) {
                    s[i].store(GONE as *mut _, Release);
                    *count -= 1;
                    let v = (*n).v.clone();
                    bury(Late(n));
                    return Some(v);
                }
                i = (i + 1) & mask
            }
        }
    }
    pub fn clear(&self) {
        let mut count = self.write.lock().unwrap_or_else(|e| e.into_inner());
        let t = self.at.swap(std::ptr::null_mut(), AcqRel);
        *count = 0;
        if !t.is_null() {
            unsafe {
                for x in (*t).s.iter() {
                    let n = x.load(Relaxed);
                    if !n.is_null() && n as usize != GONE {
                        bury(Late(n))
                    }
                }
            }
            bury(Late(t))
        }
    }
    pub fn count(&self) -> i32 {
        *self.write.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// ConcurrentDictionary (never gone through in the game's code): the world's shared tables. What enters is shared (`share`).
pub struct CDictV<K, V> {
    t: Shelf<K, V>,
}
pub type CDict<K, V> = Ref<CDictV<K, V>>;
impl<K: Key, V: Val> Body for CDictV<K, V> {
    fn mark(&self, _r: &mut Region) {}
}
impl<K: Key, V: Val> CDictV<K, V> {
    pub fn new() -> CDict<K, V> {
        Ref::new(CDictV { t: Shelf::new() })
    }
    #[inline]
    pub unsafe fn TryGetValue(&self, k: &K, v: *mut V) -> bool {
        match self.t.get(k) {
            Some(x) => {
                *v = x;
                true
            }
            None => {
                *v = zero();
                false
            }
        }
    }
    pub fn get_at(&self, k: &K) -> V {
        self.t.get(k).unwrap_or_else(|| throw("KeyNotFoundException", "The given key was not present in the dictionary."))
    }
    pub fn ContainsKey(&self, k: &K) -> bool {
        self.t.find(k).is_some()
    }
    pub fn set(&self, k: K, v: V) {
        share(&k);
        share(&v);
        self.t.put(k, v, true);
    }
    pub fn TryAdd(&self, k: K, v: V) -> bool {
        share(&k);
        share(&v);
        self.t.put(k, v, false).1
    }
    pub unsafe fn TryRemove(&self, k: &K, v: *mut V) -> bool {
        match self.t.take(k) {
            Some(x) => {
                *v = x;
                true
            }
            None => {
                *v = zero();
                false
            }
        }
    }
    pub fn GetOrAdd(&self, k: K, f: impl Fn(&K) -> V) -> V {
        if let Some(v) = self.t.get(&k) {
            return v;
        }
        let made = f(&k);
        share(&k);
        share(&made);
        self.t.put(k, made, false).0
    }
    pub fn AddOrUpdate(&self, k: K, v: V, f: impl Fn(&K, &V) -> V) -> V {
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _g = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let made = match self.t.get(&k) {
            Some(old) => f(&k, &old),
            None => v,
        };
        self.set(k, made.clone());
        made
    }
    pub fn Clear(&self) {
        self.t.clear()
    }
    pub fn Count(&self) -> i32 {
        self.t.count()
    }
    pub fn IsEmpty(&self) -> bool {
        self.Count() == 0
    }
}

/// ConditionalWeakTable: something attached to an object, gone with it. An object no longer counted (`share`) stays, and what is
/// attached to it too: the table is emptied with the world (`forget_attached`).
pub struct WeakTableV<K, V> {
    t: Shelf<usize, V>,
    _k: std::marker::PhantomData<K>,
}
unsafe impl<K, V> Sync for WeakTableV<K, V> {}
unsafe impl<K, V> Send for WeakTableV<K, V> {}
pub type WeakTable<K, V> = Ref<WeakTableV<K, V>>;
trait Attached: Sync {
    fn gone(&self, p: usize);
    fn all(&self);
}
impl<K, V: Val> Attached for WeakTableV<K, V> {
    fn gone(&self, p: usize) {
        self.t.take(&p);
    }
    fn all(&self) {
        self.t.clear()
    }
}
static KINDS: std::sync::Mutex<Vec<&'static (dyn Attached + Send)>> = std::sync::Mutex::new(Vec::new());
pub(crate) fn detach(p: usize) {
    let k: Vec<_> = KINDS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for t in k {
        t.gone(p)
    }
}
pub fn forget_attached() {
    let k: Vec<_> = KINDS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for t in k {
        t.all()
    }
}
impl<K: 'static, V: Val> Body for WeakTableV<K, V> {
    fn mark(&self, _r: &mut Region) {}
}
impl Key for usize {
    fn hash_(&self) -> u64 {
        mix(*self as u64 >> 4)
    }
    fn eq_(&self, o: &Self) -> bool {
        self == o
    }
}
impl<T: Body, V: Val> WeakTableV<Ref<T>, V> {
    /// (the tables are statics: they are never freed)
    pub fn new() -> WeakTable<Ref<T>, V> {
        let t: WeakTable<Ref<T>, V> = Ref::new(WeakTableV { t: Shelf::new(), _k: std::marker::PhantomData });
        std::mem::forget(t.clone());
        KINDS.lock().unwrap_or_else(|e| e.into_inner()).push(unsafe { &*(&*t as *const WeakTableV<Ref<T>, V>) });
        t
    }
    pub unsafe fn TryGetValue(&self, k: &Ref<T>, v: *mut V) -> bool {
        match self.t.get(&(k.0 as usize)) {
            Some(x) => {
                *v = x;
                true
            }
            None => {
                *v = zero();
                false
            }
        }
    }
    #[inline]
    pub fn GetValue(&self, k: &Ref<T>, f: impl Fn(&Ref<T>) -> V) -> V {
        if let Some(v) = self.t.get(&(k.0 as usize)) {
            return v;
        }
        if k.is_null() {
            throw("ArgumentNullException", "key")
        }
        let made = f(k);
        k.attached();
        if k.is_shared() {
            share(&made)
        }
        self.t.put(k.0 as usize, made, false).0
    }
    pub fn Add(&self, k: Ref<T>, v: V) {
        k.attached();
        self.t.put(k.0 as usize, v, false);
    }
    pub fn Remove(&self, k: &Ref<T>) -> bool {
        self.t.take(&(k.0 as usize)).is_some()
    }
    pub fn Clear(&self) {
        self.t.clear()
    }
}

/// ConcurrentQueue, ConcurrentBag (what comes out of a bag: the last put in, as from one thread).
pub struct CQueueV<T> {
    l: std::sync::Mutex<std::collections::VecDeque<T>>,
}
unsafe impl<T> Sync for CQueueV<T> {}
unsafe impl<T> Send for CQueueV<T> {}
pub type CQueue<T> = Ref<CQueueV<T>>;
impl<T: Val> Body for CQueueV<T> {
    fn mark(&self, _r: &mut Region) {}
}
impl<T: Val> CQueueV<T> {
    pub fn new() -> CQueue<T> {
        Ref::new(CQueueV { l: std::sync::Mutex::new(Default::default()) })
    }
    fn g(&self) -> std::sync::MutexGuard<'_, std::collections::VecDeque<T>> {
        self.l.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn Enqueue(&self, x: T) {
        self.g().push_back(x)
    }
    pub fn Add(&self, x: T) {
        self.g().push_back(x)
    }
    pub unsafe fn TryDequeue(&self, x: *mut T) -> bool {
        match self.g().pop_front() {
            Some(y) => {
                *x = y;
                true
            }
            None => {
                *x = zero();
                false
            }
        }
    }
    pub unsafe fn TryTake(&self, x: *mut T) -> bool {
        match self.g().pop_back() {
            Some(y) => {
                *x = y;
                true
            }
            None => {
                *x = zero();
                false
            }
        }
    }
    pub fn Count(&self) -> i32 {
        self.g().len() as i32
    }
}

/// System.Lazy<T>
pub struct LazyV<T> {
    f: UnsafeCell<Option<Box<dyn Fn() -> T>>>,
    v: UnsafeCell<Option<T>>,
    l: RLock,
}
unsafe impl<T> Sync for LazyV<T> {}
unsafe impl<T> Send for LazyV<T> {}
pub type LazyObj<T> = Ref<LazyV<T>>;
impl<T: Val> Body for LazyV<T> {
    fn mark(&self, r: &mut Region) {
        if let Some(v) = unsafe { &*self.v.get() } {
            v.mark(r)
        }
    }
}
impl<T: Val> LazyV<T> {
    pub fn new(f: impl Fn() -> T + 'static) -> LazyObj<T> {
        Ref::new(LazyV { f: UnsafeCell::new(Some(Box::new(f))), v: UnsafeCell::new(None), l: RLock::new() })
    }
    pub fn Value(&self) -> T {
        let _g = self.l.enter();
        unsafe {
            if (*self.v.get()).is_none() {
                let f = (*self.f.get()).take().unwrap_or_else(|| throw("InvalidOperationException", "ValueFactory attempted to access the Value property of this instance."));
                *self.v.get() = Some(f());
            }
            (*self.v.get()).clone().unwrap()
        }
    }
}
