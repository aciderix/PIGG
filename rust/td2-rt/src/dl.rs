//! Delegates (Func, Action, Comparison… : a counted closure, null possible) and the sequences C# passes as interfaces.

use crate::coll::*;
use crate::mem::*;
use std::sync::Arc;

pub struct Dl<T: ?Sized>(Option<Arc<T>>);
unsafe impl<T: ?Sized> Send for Dl<T> {}
unsafe impl<T: ?Sized> Sync for Dl<T> {}
impl<T: ?Sized> Dl<T> {
    pub const NULL: Dl<T> = Dl(None);
    pub fn new(f: Arc<T>) -> Self {
        Dl(Some(f))
    }
    /// The closure, to call it.
    #[inline(always)]
    pub fn f(&self) -> &T {
        match &self.0 {
            Some(f) => f,
            None => null_ref(),
        }
    }
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
}
impl<T: ?Sized> Clone for Dl<T> {
    fn clone(&self) -> Self {
        Dl(self.0.clone())
    }
}
impl<T: ?Sized> PartialEq for Dl<T> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl<T: ?Sized + 'static> Val for Dl<T> {}

/// `object`: something to lock on.
pub struct ObjectV;
pub type Object = Ref<ObjectV>;
impl Body for ObjectV {
    fn mark(&self, _r: &mut Region) {}
}
impl ObjectV {
    pub fn new() -> Object {
        Ref::new(ObjectV)
    }
}

/// A variable a lambda that lives on shares with where it was made.
pub struct BoxedV<T> {
    pub v: Var<T>,
}
pub type Boxed<T> = Ref<BoxedV<T>>;
impl<T: Val> Body for BoxedV<T> {
    fn mark(&self, r: &mut Region) {
        unsafe { (*self.v.p()).mark(r) }
    }
}
impl<T: Val> BoxedV<T> {
    pub fn new(v: T) -> Boxed<T> {
        Ref::new(BoxedV { v: Var::new(v) })
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        self.v.p()
    }
}

/// IReadOnlyList<T>, IEnumerable<T>…: an array or a list.
pub enum Seq<T> {
    Null,
    Arr(Arr<T>),
    List(List<T>),
}
impl<T: Val> Clone for Seq<T> {
    fn clone(&self) -> Self {
        match self {
            Seq::Null => Seq::Null,
            Seq::Arr(a) => Seq::Arr(a.clone()),
            Seq::List(l) => Seq::List(l.clone()),
        }
    }
}
impl<T: Val> Val for Seq<T> {
    fn mark(&self, r: &mut Region) {
        match self {
            Seq::Null => {}
            Seq::Arr(a) => a.mark(r),
            Seq::List(l) => l.mark(r),
        }
    }
}
impl<T: Val> PartialEq for Seq<T> {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Seq::Null, Seq::Null) => true,
            (Seq::Arr(a), Seq::Arr(b)) => a == b,
            (Seq::List(a), Seq::List(b)) => a == b,
            _ => false,
        }
    }
}
impl<T: Val> Seq<T> {
    pub fn of_arr(a: &Arr<T>) -> Self {
        if a.is_null() { Seq::Null } else { Seq::Arr(a.clone()) }
    }
    pub fn of_list(l: &List<T>) -> Self {
        if l.is_null() { Seq::Null } else { Seq::List(l.clone()) }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Seq::Null)
    }
    #[inline(always)]
    pub fn slice(&self) -> &[T] {
        match self {
            Seq::Null => null_ref(),
            Seq::Arr(a) => a.slice(),
            Seq::List(l) => l.slice(),
        }
    }
    #[inline(always)]
    pub fn Count(&self) -> i32 {
        self.slice().len() as i32
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> *mut T {
        match self {
            Seq::Null => null_ref(),
            Seq::Arr(a) => a.at(i),
            Seq::List(l) => l.at(i),
        }
    }
    pub fn ToArray(&self) -> Arr<T> {
        Arr::from_slice(self.slice())
    }
}

/// Enumerable.OrderBy (stable), as an array.
pub fn order_by<T: Val, K: crate::sort::Ord_>(s: &[T], key: impl Fn(&T) -> K, desc: bool) -> Arr<T> {
    let mut v: Vec<(K, usize)> = s.iter().enumerate().map(|(i, x)| (key(x), i)).collect();
    v.sort_by(|a, b| {
        let c = a.0.cmp_(&b.0);
        let c = if desc { -c } else { c };
        c.cmp(&0).then(a.1.cmp(&b.1))
    });
    Arr::from_vec(v.into_iter().map(|(_, i)| s[i].clone()).collect())
}

// ------------------------------------------------------------------ System.Array's functions

pub fn array_copy<T: Clone>(a: &Arr<T>, i: i32, b: &Arr<T>, j: i32, n: i32) {
    let (la, lb) = (a.Length(), b.Length());
    if i < 0 || j < 0 || n < 0 || i + n > la || j + n > lb {
        throw("ArgumentException", format!("Array.Copy {i} {j} {n} of {la} {lb}"))
    }
    if a == b {
        let t = a.slice()[i as usize..(i + n) as usize].to_vec();
        b.slice_mut()[j as usize..(j + n) as usize].clone_from_slice(&t);
    } else {
        b.slice_mut()[j as usize..(j + n) as usize].clone_from_slice(&a.slice()[i as usize..(i + n) as usize]);
    }
}
pub fn array_clear<T>(a: &Arr<T>, i: i32, n: i32) {
    if i < 0 || n < 0 || i + n > a.Length() {
        throw("IndexOutOfRangeException", "Array.Clear")
    }
    for x in &mut a.slice_mut()[i as usize..(i + n) as usize] {
        *x = zero()
    }
}
pub unsafe fn array_resize<T: Clone>(a: *mut Arr<T>, n: i32) {
    if (*a).is_null() {
        *a = Arr::new(n);
        return;
    }
    if (*a).Length() == n {
        return;
    }
    let b = Arr::new(n);
    array_copy(&*a, 0, &b, 0, (*a).Length().min(n));
    *a = b
}
/// Buffer.BlockCopy: counted in bytes.
pub fn block_copy<A: Val, B: Val>(a: &Arr<A>, i: i32, b: &Arr<B>, j: i32, n: i32) {
    let (sa, sb) = (a.Length() as usize * std::mem::size_of::<A>(), b.Length() as usize * std::mem::size_of::<B>());
    if !A::PLAIN || !B::PLAIN || i < 0 || j < 0 || n < 0 || (i + n) as usize > sa || (j + n) as usize > sb {
        throw("ArgumentException", "Buffer.BlockCopy")
    }
    unsafe { std::ptr::copy((a.ptr() as *const u8).add(i as usize), (b.ptr() as *mut u8).add(j as usize), n as usize) }
}
pub fn array_index_of<T: Key>(a: &Arr<T>, x: &T) -> i32 {
    a.slice().iter().position(|y| y.eq_(x)).map_or(-1, |i| i as i32)
}
pub fn array_find_index<T>(a: &Arr<T>, f: impl Fn(&T) -> bool) -> i32 {
    a.slice().iter().position(f).map_or(-1, |i| i as i32)
}
pub fn array_convert<T, U>(a: &Arr<T>, f: impl Fn(&T) -> U) -> Arr<U> {
    Arr::from_vec(a.slice().iter().map(f).collect())
}
