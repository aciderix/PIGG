//! .NET's sorts, step for step (System.Private.CoreLib, ArraySortHelper.cs, MIT): unstable, so that two items the comparison
//! finds equal end up where .NET leaves them; and System.Collections' PriorityQueue (a heap of four children).

use crate::mem::*;

#[inline(always)]
fn swap_if_greater<T, C: Fn(&T, &T) -> i32>(k: &mut [T], c: &C, i: usize, j: usize) {
    if c(&k[i], &k[j]) > 0 {
        k.swap(i, j)
    }
}

pub fn sort_by<T: Clone, C: Fn(&T, &T) -> i32>(keys: &mut [T], c: C) {
    if keys.len() > 1 {
        let depth = 2 * ((keys.len() as u32).ilog2() as i32 + 1);
        intro(keys, depth, &c)
    }
}

fn intro<T: Clone, C: Fn(&T, &T) -> i32>(keys: &mut [T], mut depth: i32, c: &C) {
    let mut n = keys.len();
    while n > 1 {
        if n <= 16 {
            if n == 2 {
                swap_if_greater(keys, c, 0, 1);
                return;
            }
            if n == 3 {
                swap_if_greater(keys, c, 0, 1);
                swap_if_greater(keys, c, 0, 2);
                swap_if_greater(keys, c, 1, 2);
                return;
            }
            insertion(&mut keys[..n], c);
            return;
        }
        if depth == 0 {
            heap(&mut keys[..n], c);
            return;
        }
        depth -= 1;
        let p = partition(&mut keys[..n], c);
        intro(&mut keys[p + 1..n], depth, c);
        n = p;
    }
}

fn partition<T: Clone, C: Fn(&T, &T) -> i32>(k: &mut [T], c: &C) -> usize {
    let hi = k.len() - 1;
    let middle = hi >> 1;
    swap_if_greater(k, c, 0, middle);
    swap_if_greater(k, c, 0, hi);
    swap_if_greater(k, c, middle, hi);
    let pivot = k[middle].clone();
    k.swap(middle, hi - 1);
    let (mut left, mut right) = (0usize, hi - 1);
    while left < right {
        loop {
            left += 1;
            if c(&k[left], &pivot) >= 0 {
                break;
            }
        }
        loop {
            right -= 1;
            if c(&pivot, &k[right]) >= 0 {
                break;
            }
        }
        if left >= right {
            break;
        }
        k.swap(left, right);
    }
    if left != hi - 1 {
        k.swap(left, hi - 1)
    }
    left
}

fn heap<T: Clone, C: Fn(&T, &T) -> i32>(k: &mut [T], c: &C) {
    let n = k.len();
    for i in (1..=n >> 1).rev() {
        down(k, i, n, c)
    }
    for i in (2..=n).rev() {
        k.swap(0, i - 1);
        down(k, 1, i - 1, c)
    }
}

fn down<T: Clone, C: Fn(&T, &T) -> i32>(k: &mut [T], mut i: usize, n: usize, c: &C) {
    let d = k[i - 1].clone();
    while i <= n >> 1 {
        let mut child = 2 * i;
        if child < n && c(&k[child - 1], &k[child]) < 0 {
            child += 1
        }
        if c(&d, &k[child - 1]) >= 0 {
            break;
        }
        k[i - 1] = k[child - 1].clone();
        i = child
    }
    k[i - 1] = d
}

fn insertion<T: Clone, C: Fn(&T, &T) -> i32>(k: &mut [T], c: &C) {
    for i in 0..k.len() - 1 {
        let t = k[i + 1].clone();
        let mut j = i as isize;
        while j >= 0 && c(&t, &k[j as usize]) < 0 {
            k[(j + 1) as usize] = k[j as usize].clone();
            j -= 1
        }
        k[(j + 1) as usize] = t
    }
}

/// What has an order of its own (`IComparable`): numbers (NaN first), tuples field by field.
pub trait Ord_: Clone {
    fn cmp_(&self, o: &Self) -> i32;
}
macro_rules! ord { ($($t:ty),*) => { $(impl Ord_ for $t {
    #[inline(always)]
    fn cmp_(&self, o: &Self) -> i32 { if self < o { -1 } else if self > o { 1 } else { 0 } }
})* } }
ord!(u8, i8, u16, i16, u32, i32, u64, i64);
macro_rules! ordf { ($($t:ty),*) => { $(impl Ord_ for $t {
    #[inline(always)]
    fn cmp_(&self, o: &Self) -> i32 {
        if self < o { -1 } else if self > o { 1 } else if self == o { 0 } else if self.is_nan() { if o.is_nan() { 0 } else { -1 } } else { 1 }
    }
})* } }
ordf!(f32, f64);
impl Ord_ for bool {
    fn cmp_(&self, o: &Self) -> i32 {
        *self as i32 - *o as i32
    }
}
macro_rules! ordt { ($(($($n:ident $i:tt),+))*) => { $(impl<$($n: Ord_),+> Ord_ for ($($n,)+) {
    fn cmp_(&self, o: &Self) -> i32 { $(let c = self.$i.cmp_(&o.$i); if c != 0 { return c; })+ 0 }
})* } }
ordt! { (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) (A 0, B 1, C 2, D 3, E 4, F 5) }

/// `Sort()`: the items' own order. (Equal items are alike, or -0 and 0: any sort gives the same.)
pub fn sort<T: Ord_>(keys: &mut [T]) {
    sort_by(keys, |a, b| a.cmp_(b))
}

/// System.Collections.Generic.PriorityQueue: the order in which equal priorities come out is its heap's.
pub struct PriorityQueueV<E, P> {
    n: std::cell::UnsafeCell<Vec<(E, P)>>,
}
pub type PriorityQueue<E, P> = Ref<PriorityQueueV<E, P>>;
impl<E: Val, P: Val> Body for PriorityQueueV<E, P> {
    fn mark(&self, r: &mut Region) {
        for x in unsafe { &*self.n.get() } {
            x.mark(r)
        }
    }
}
impl<E: Val, P: Ord_ + Val> PriorityQueueV<E, P> {
    pub fn new(cap: i32) -> PriorityQueue<E, P> {
        Ref::new(PriorityQueueV { n: std::cell::UnsafeCell::new(Vec::with_capacity(cap.max(0) as usize)) })
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    fn v(&self) -> &mut Vec<(E, P)> {
        unsafe { &mut *self.n.get() }
    }
    pub fn Count(&self) -> i32 {
        self.v().len() as i32
    }
    pub fn Clear(&self) {
        self.v().clear()
    }
    pub fn Enqueue(&self, e: E, p: P) {
        let v = self.v();
        let mut i = v.len();
        v.push((e.clone(), p.clone()));
        while i > 0 {
            let parent = (i - 1) >> 2;
            if p.cmp_(&v[parent].1) < 0 {
                v[i] = v[parent].clone();
                i = parent
            } else {
                break;
            }
        }
        v[i] = (e, p)
    }
    fn take_root(&self) -> (E, P) {
        let v = self.v();
        let root = v[0].clone();
        let node = v.pop().unwrap();
        let size = v.len();
        if size > 0 {
            let mut at = 0usize;
            loop {
                let mut i = (at << 2) + 1;
                if i >= size {
                    break;
                }
                let mut min = i;
                let end = (i + 4).min(size);
                i += 1;
                while i < end {
                    if v[i].1.cmp_(&v[min].1) < 0 {
                        min = i
                    }
                    i += 1
                }
                if node.1.cmp_(&v[min].1) <= 0 {
                    break;
                }
                v[at] = v[min].clone();
                at = min
            }
            v[at] = node
        }
        root
    }
    pub fn Dequeue(&self) -> E {
        if self.v().is_empty() {
            throw("InvalidOperationException", "Queue empty.")
        }
        self.take_root().0
    }
    pub unsafe fn TryDequeue(&self, e: *mut E, p: *mut P) -> bool {
        if self.v().is_empty() {
            *e = zero();
            *p = zero();
            return false;
        }
        let r = self.take_root();
        *e = r.0;
        *p = r.1;
        true
    }
    pub fn Peek(&self) -> E {
        self.v()[0].0.clone()
    }
}
