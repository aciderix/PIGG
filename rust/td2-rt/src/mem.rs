//! References, arrays and fields as .NET's: an object lives as long as something refers to it, `null` is a value, an index out
//! of range or a null reference stops the job (a panic, caught at the border: the C# does the job instead).
//!
//! Counted references rather than a collector: freed at once, no pause. What the whole engine shares (the world's islands and
//! rivers, the tables) is no longer counted once it is made (`share`, `Region`).

use std::alloc::{alloc, alloc_zeroed, dealloc, handle_alloc_error, Layout};
use std::cell::UnsafeCell;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr;
use std::sync::atomic::{fence, AtomicI64, AtomicU32, Ordering::*};
use std::sync::Mutex;

/// An exception of the C# side: its type and its message, as a panic's payload.
#[derive(Debug, Clone)]
pub struct Exception {
    pub kind: &'static str,
    pub message: String,
}

#[cold]
#[inline(never)]
pub fn throw(kind: &'static str, message: impl Into<String>) -> ! {
    std::panic::panic_any(Exception { kind, message: message.into() })
}

#[cold]
#[inline(never)]
pub fn null_ref() -> ! {
    throw("NullReferenceException", "null reference")
}

#[cold]
#[inline(never)]
pub fn out_of_range(i: i32, n: i32) -> ! {
    throw("IndexOutOfRangeException", format!("index {i} of {n}"))
}

/// Before every object: its count, its lock (`lock (x)`), an array's length.
#[repr(C, align(16))]
pub struct Hdr {
    pub rc: AtomicU32,
    pub lock: AtomicU32,
    pub lock_n: UnsafeCell<u32>,
    pub len: UnsafeCell<i32>,
}

pub const IMMORTAL: u32 = 0x8000_0000;

impl Hdr {
    fn new(len: i32) -> Hdr {
        Hdr { rc: AtomicU32::new(1), lock: AtomicU32::new(0), lock_n: UnsafeCell::new(0), len: UnsafeCell::new(len) }
    }
    #[inline(always)]
    unsafe fn inc(h: *const Hdr) {
        if (*h).rc.load(Relaxed) & IMMORTAL == 0 {
            (*h).rc.fetch_add(1, Relaxed);
        }
    }
    /// Was it the last one?
    #[inline(always)]
    unsafe fn dec(h: *const Hdr) -> bool {
        if (*h).rc.load(Relaxed) & IMMORTAL != 0 {
            return false;
        }
        if (*h).rc.fetch_sub(1, Release) != 1 {
            return false;
        }
        fence(Acquire);
        true
    }
}

pub static LIVE: AtomicI64 = AtomicI64::new(0);
pub static LIVE_BYTES: AtomicI64 = AtomicI64::new(0);

#[inline(always)]
fn count(n: i64, bytes: usize) {
    if cfg!(feature = "count") {
        LIVE.fetch_add(n, Relaxed);
        LIVE_BYTES.fetch_add(n * bytes as i64, Relaxed);
    }
}

// ------------------------------------------------------------------ what a value can do

/// What a type of the C# can do: be copied, start as all zeros (`default`), have the objects it refers to marked immortal.
pub trait Val: Clone + 'static {
    /// It refers to no object (an array of them is not gone through).
    const PLAIN: bool = false;
    fn mark(&self, _r: &mut Region) {}
}

/// `default(T)`: every type here is all zeros by default (0, false, null).
#[inline(always)]
pub fn zero<T>() -> T {
    unsafe { std::mem::zeroed() }
}

macro_rules! plain { ($($t:ty),*) => { $(impl Val for $t { const PLAIN: bool = true; })* } }
plain!(bool, u8, i8, u16, i16, u32, i32, u64, i64, usize, isize, f32, f64, ());

macro_rules! tuples { ($(($($n:ident $i:tt),+))*) => { $(
    impl<$($n: Val),+> Val for ($($n,)+) {
        const PLAIN: bool = true $(&& $n::PLAIN)+;
        fn mark(&self, r: &mut Region) { $(self.$i.mark(r);)+ }
    }
)* } }
tuples! { (A 0, B 1) (A 0, B 1, C 2) (A 0, B 1, C 2, D 3) (A 0, B 1, C 2, D 3, E 4) (A 0, B 1, C 2, D 3, E 4, F 5)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6) (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7) }

impl<T: Val> Val for *const T {
    const PLAIN: bool = true;
}
impl<T: Val> Val for *mut T {
    const PLAIN: bool = true;
}

/// `T?` of a value type.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Nullable<T> {
    pub has: bool,
    pub v: T,
}
impl<T: Clone> Nullable<T> {
    #[inline(always)]
    pub fn some(v: T) -> Self {
        Nullable { has: true, v }
    }
    #[inline(always)]
    pub fn none() -> Self {
        zero()
    }
    #[inline(always)]
    pub fn HasValue(&self) -> bool {
        self.has
    }
    pub fn Value(&self) -> T {
        if !self.has {
            throw("InvalidOperationException", "Nullable object must have a value.")
        }
        self.v.clone()
    }
    pub fn GetValueOrDefault(&self) -> T {
        self.v.clone()
    }
}
impl<T: Val> Val for Nullable<T> {
    const PLAIN: bool = T::PLAIN;
    fn mark(&self, r: &mut Region) {
        if self.has {
            self.v.mark(r)
        }
    }
}
impl<T: PartialEq> PartialEq for Nullable<T> {
    fn eq(&self, o: &Self) -> bool {
        self.has == o.has && (!self.has || self.v == o.v)
    }
}

// ------------------------------------------------------------------ fields and shared variables

/// A field of a class, or a static one: read and written through a shared reference, as C#'s.
#[repr(transparent)]
pub struct F<T>(UnsafeCell<T>);
unsafe impl<T> Sync for F<T> {}
unsafe impl<T> Send for F<T> {}
impl<T> F<T> {
    pub const fn new(v: T) -> Self {
        F(UnsafeCell::new(v))
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        self.0.get()
    }
}
impl<T: Val> F<T> {
    /// A static reference replaced while others may be about to use the old one.
    pub fn put(&self, v: T) {
        unsafe { put_shared(self.p(), v) }
    }
    /// ... by one that stays for good (tables read from the game's files): never counted from now on, every thread reading them at once.
    pub fn put_good(&self, v: T) {
        for_good(&v);
        self.put(v)
    }
}
impl<T: Val> Lazy<T> {
    pub fn put(&self, v: T) {
        unsafe { put_shared(self.p(), v) }
    }
}

/// `o.F = v`, `a[i] = v`: what holds the place, if it is `shared`, may be under other threads' eyes. The C# is safe there (its collector,
/// its writes of references that others see only once the object is complete): so is this. The value is shared from now on, as what holds
/// it is. While a loop runs on several threads (`Together`), what a job has not shared yet may be read by all of them too: a river's form,
/// worked out at its first use, by two of them at once.
#[inline(always)]
pub unsafe fn put_in<T: Val>(p: *mut T, shared: bool, v: T) {
    if shared {
        share(&v);
        put_shared(p, v)
    } else if TOGETHER.load(Relaxed) != 0 {
        put_shared(p, v)
    } else {
        *p = v
    }
}
/// What `v` refers to is complete before it is seen, on every processor; what was there is let go a while later, a reader having perhaps
/// just read its address, not yet counted itself on it.
#[cold]
#[inline(never)]
pub unsafe fn put_shared<T: Val>(p: *mut T, v: T) {
    fence(Release);
    let old = ptr::replace(p, v);
    let nothing = std::slice::from_raw_parts(&old as *const T as *const u8, std::mem::size_of::<T>()).iter().all(|b| *b == 0);
    if nothing {
        std::mem::forget(old)
    } else {
        bury(old)
    }
}
/// The loops under way on several threads, all jobs together.
static TOGETHER: AtomicU32 = AtomicU32::new(0);
pub struct Together(());
impl Together {
    pub fn begin() -> Together {
        TOGETHER.fetch_add(1, SeqCst);
        Together(())
    }
}
impl Drop for Together {
    fn drop(&mut self) {
        TOGETHER.fetch_sub(1, SeqCst);
    }
}
/// An object of a class, from its insides: may other threads be reading it?
#[inline(always)]
pub unsafe fn shared_in<T>(this: &T) -> bool {
    let o = (this as *const T as *const u8).sub(std::mem::offset_of!(Obj<T>, v)) as *const Obj<T>;
    (*o).h.rc.load(Relaxed) & IMMORTAL != 0
}
/// This value and all it refers to stay for good.
pub fn for_good<T: Val>(v: &T) {
    let mut r = Region::default();
    v.mark(&mut r)
}
impl<T: Clone> F<T> {
    #[inline(always)]
    pub fn get(&self) -> T {
        unsafe { (*self.p()).clone() }
    }
}
impl<T: Val> Val for F<T> {
    const PLAIN: bool = T::PLAIN;
    fn mark(&self, r: &mut Region) {
        unsafe { (*self.p()).mark(r) }
    }
}
impl<T: Clone> Clone for F<T> {
    fn clone(&self) -> Self {
        F::new(self.get())
    }
}

/// A local variable that a lambda or a local function shares and changes.
#[repr(transparent)]
pub struct Var<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Var<T> {}
unsafe impl<T> Send for Var<T> {}
impl<T> Var<T> {
    #[inline(always)]
    pub fn new(v: T) -> Self {
        Var(UnsafeCell::new(v))
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        self.0.get()
    }
}

/// A `volatile` field: written by one thread, read by others (what it refers to complete, C#'s release and acquire). A
/// reference replaced is kept a while: a reader may be about to count itself on it.
#[repr(transparent)]
pub struct VF<T>(UnsafeCell<T>);
unsafe impl<T> Sync for VF<T> {}
unsafe impl<T> Send for VF<T> {}
impl<T: Val> VF<T> {
    pub const fn new(v: T) -> Self {
        VF(UnsafeCell::new(v))
    }
    #[inline(always)]
    pub fn get(&self) -> T {
        unsafe {
            let v = ptr::read_volatile(self.0.get() as *const std::mem::ManuallyDrop<T>);
            fence(Acquire);
            (*v).clone()
        }
    }
    pub fn set(&self, v: T) {
        unsafe {
            fence(Release);
            let old = ptr::replace(self.0.get(), v);
            fence(SeqCst);
            if !T::PLAIN {
                bury(old);
            }
        }
    }
}
impl<T: Val> Body for VF<T> {
    fn mark(&self, r: &mut Region) {
        unsafe { (*self.0.get()).mark(r) }
    }
}

struct Buried(#[allow(dead_code)] Box<dyn std::any::Any>);
unsafe impl Send for Buried {}
static GRAVE: Mutex<std::collections::VecDeque<(std::time::Instant, Buried)>> = Mutex::new(std::collections::VecDeque::new());

/// Let go in ten seconds: nobody is still between reading its address and counting themselves on it.
pub(crate) fn bury<T: 'static>(old: T) {
    let old = Buried(Box::new(old));
    let mut gone = Vec::new();
    {
        let mut g = GRAVE.lock().unwrap_or_else(|e| e.into_inner());
        let now = std::time::Instant::now();
        g.push_back((now, old));
        // (two at a time at most: what is let go may be large)
        while gone.len() < 2 && g.front().is_some_and(|f| now.duration_since(f.0).as_secs() >= 10) {
            gone.push(g.pop_front())
        }
    }
    // (out of the lock: what goes may have something attached, buried in its turn)
    drop(gone)
}

/// A static field set when first read (C#'s `static readonly X = …`).
/// What a static can hold: shared as soon as it is made (its lists and dictionaries, which go on changing, only themselves).
pub trait Shared: 'static {
    fn share_(&self) {}
}
impl<T: Val> Shared for T {
    fn share_(&self) {
        if !T::PLAIN {
            let mut r = Region::default();
            self.mark(&mut r)
        }
    }
}
impl<T: Val> Shared for VF<T> {}
pub struct Lazy<T> {
    state: AtomicU32,
    v: UnsafeCell<std::mem::MaybeUninit<T>>,
    init: fn() -> T,
}
unsafe impl<T> Sync for Lazy<T> {}
impl<T: Shared> Lazy<T> {
    pub const fn new(init: fn() -> T) -> Self {
        Lazy { state: AtomicU32::new(0), v: UnsafeCell::new(std::mem::MaybeUninit::uninit()), init }
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        if self.state.load(Acquire) != 2 {
            self.slow();
        }
        self.v.get() as *mut T
    }
    #[cold]
    fn slow(&self) {
        let _g = MAKING.enter();
        if self.state.load(Acquire) == 0 {
            let v = (self.init)();
            v.share_();
            // (made meanwhile by its own initializer: kept)
            if self.state.load(Acquire) == 0 {
                unsafe { (*self.v.get()).write(v) };
                self.state.store(2, Release);
            }
        }
    }
}

/// A `[ThreadStatic]` field: each thread its own (zero at first, whatever the C# writes after `=`).
pub struct PerThread<T: 'static> {
    at: fn() -> *mut T,
}
impl<T> PerThread<T> {
    pub const fn new(at: fn() -> *mut T) -> Self {
        PerThread { at }
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        (self.at)()
    }
}

/// A static constructor: run once, before the first of the fields it sets is read.
pub struct Once_ {
    state: AtomicU32,
    run: fn(),
}
impl Once_ {
    pub const fn new(run: fn()) -> Self {
        Once_ { state: AtomicU32::new(0), run }
    }
    #[inline(always)]
    pub fn check(&self) {
        if self.state.load(Acquire) != 2 {
            self.slow()
        }
    }
    #[cold]
    fn slow(&self) {
        let _g = MAKING.enter();
        if self.state.load(Acquire) == 0 {
            self.state.store(1, Relaxed);
            (self.run)();
            self.state.store(2, Release)
        }
    }
}
static MAKING: RLock = RLock::new();

/// A static field that its class's static constructor sets.
pub struct ByClass<T: 'static> {
    c: &'static Once_,
    v: UnsafeCell<T>,
}
unsafe impl<T> Sync for ByClass<T> {}
impl<T> ByClass<T> {
    pub const fn new(c: &'static Once_, v: T) -> Self {
        ByClass { c, v: UnsafeCell::new(v) }
    }
    #[inline(always)]
    pub fn p(&self) -> *mut T {
        self.c.check();
        self.v.get()
    }
    #[inline(always)]
    pub fn raw(&self) -> *mut T {
        self.v.get()
    }
}

/// A `static volatile` reference with a first value.
pub struct LazyVF<T: 'static> {
    v: Lazy<VF<T>>,
}
impl<T: Val> LazyVF<T> {
    pub const fn new(init: fn() -> VF<T>) -> Self {
        LazyVF { v: Lazy::new(init) }
    }
    pub fn get(&self) -> T {
        unsafe { (*self.v.p()).get() }
    }
    pub fn set(&self, x: T) {
        unsafe { (*self.v.p()).set(x) }
    }
}

// ------------------------------------------------------------------ objects

#[repr(C)]
pub struct Obj<T> {
    pub h: Hdr,
    pub v: T,
}

/// A reference to an object of a class.
#[repr(transparent)]
pub struct Ref<T>(pub *mut Obj<T>);
unsafe impl<T> Send for Ref<T> {}
unsafe impl<T> Sync for Ref<T> {}

impl<T> Ref<T> {
    pub const NULL: Ref<T> = Ref(ptr::null_mut());

    #[inline]
    pub fn new(v: T) -> Self {
        count(1, std::mem::size_of::<Obj<T>>());
        Ref(Box::into_raw(Box::new(Obj { h: Hdr::new(0), v })))
    }
    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    /// The reference to an object from itself (`this`).
    #[inline(always)]
    pub unsafe fn of(this: &T) -> Ref<T> {
        let o = (this as *const T as *const u8).sub(std::mem::offset_of!(Obj<T>, v)) as *mut Obj<T>;
        Hdr::inc(ptr::addr_of!((*o).h));
        Ref(o)
    }
    /// The object without the check: the caller has just made it.
    #[inline(always)]
    pub unsafe fn get(&self) -> &T {
        &(*self.0).v
    }
    #[inline(always)]
    pub fn is_shared(&self) -> bool {
        !self.0.is_null() && unsafe { (*self.0).h.rc.load(Relaxed) & IMMORTAL != 0 }
    }
    /// Something is attached to it: said when it goes.
    pub(crate) fn attached(&self) {
        unsafe { *(*self.0).h.len.get() = 1 }
    }
    pub fn same(&self, o: &Ref<T>) -> bool {
        self.0 == o.0
    }
    pub fn into_handle(self) -> i64 {
        let p = self.0 as i64;
        std::mem::forget(self);
        p
    }
    pub unsafe fn from_handle(h: i64) -> Ref<T> {
        Ref(h as *mut Obj<T>)
    }
    #[cold]
    #[inline(never)]
    unsafe fn free(p: *mut Obj<T>) {
        count(-1, std::mem::size_of::<Obj<T>>());
        if *(*p).h.len.get() != 0 {
            crate::coll::detach(p as usize)
        }
        drop(Box::from_raw(p));
    }
}
impl<T> Clone for Ref<T> {
    /// (its address read once: another thread may be changing the field it is read from)
    #[inline(always)]
    fn clone(&self) -> Self {
        let p = self.0;
        if !p.is_null() {
            unsafe { Hdr::inc(ptr::addr_of!((*p).h)) }
        }
        Ref(p)
    }
}
impl<T> Drop for Ref<T> {
    #[inline(always)]
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                if Hdr::dec(ptr::addr_of!((*self.0).h)) {
                    Ref::free(self.0)
                }
            }
        }
    }
}
impl<T> Deref for Ref<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        let p = self.0;
        if p.is_null() {
            null_ref()
        }
        unsafe { &(*p).v }
    }
}
impl<T> PartialEq for Ref<T> {
    #[inline(always)]
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Eq for Ref<T> {}
impl<T> Default for Ref<T> {
    fn default() -> Self {
        Ref::NULL
    }
}
impl<T: Body> Val for Ref<T> {
    fn mark(&self, r: &mut Region) {
        if self.0.is_null() {
            return;
        }
        unsafe {
            if (*self.0).h.rc.fetch_or(IMMORTAL, Relaxed) & IMMORTAL != 0 {
                return;
            }
            (*self.0).v.mark(r);
        }
    }
}
/// What an object holds (a class's fields, a collection's items), for `Mark`.
pub trait Body: 'static {
    fn mark(&self, r: &mut Region);
}

/// The objects of a world, read by every worker at once (its islands, their rivers): once made they are no longer counted, a
/// counter bounced from core to core at every sample costing more than the sample. They stay where they are for good; when their
/// world is over and nobody is at work on it any more, the pages of their big arrays are given back to the system (`retire`):
/// what still points at them reads zeros, never someone else's memory.
#[derive(Default)]
pub struct Region {
    big: Vec<(usize, usize)>,
}
impl Region {
    pub fn bytes(&self) -> usize {
        self.big.iter().map(|b| b.1).sum()
    }
    fn release(self) {
        for (p, n) in self.big {
            let page = 1usize << 14; // (16 KB: Android's largest)
            let (a, b) = ((p + 16).next_multiple_of(page), (p + n) & !(page - 1));
            if b > a {
                #[cfg(unix)]
                unsafe {
                    madvise(a as *mut u8, b - a, 4);
                }
            }
        }
    }
}
#[cfg(unix)]
extern "C" {
    /// (4 = MADV_DONTNEED on Linux and Android)
    fn madvise(p: *mut u8, n: usize, advice: i32) -> i32;
}

struct Worlds {
    now: Region,
    over: Vec<(u64, Region)>,
    calls: std::collections::BTreeSet<u64>,
    next: u64,
}
static WORLDS: Mutex<Worlds> = Mutex::new(Worlds { now: Region { big: Vec::new() }, over: Vec::new(), calls: std::collections::BTreeSet::new(), next: 1 });
fn worlds() -> std::sync::MutexGuard<'static, Worlds> {
    WORLDS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shared by all from now on: this value and all it refers to, no longer counted.
pub fn share<T: Val>(x: &T) {
    let mut r = Region::default();
    x.mark(&mut r);
    if !r.big.is_empty() {
        worlds().now.big.append(&mut r.big)
    }
}
/// The world is over: its arrays' memory given back once the calls under way are done.
pub fn retire() {
    let mut w = worlds();
    let old = std::mem::take(&mut w.now);
    let at = w.next;
    w.over.push((at, old));
    sweep(&mut w)
}
fn sweep(w: &mut Worlds) {
    let oldest = w.calls.first().copied().unwrap_or(u64::MAX);
    let mut k = 0;
    while k < w.over.len() {
        if w.over[k].0 <= oldest {
            w.over.swap_remove(k).1.release()
        } else {
            k += 1
        }
    }
}
/// A piece of work under way, that may be reading the world as it was when it began.
pub struct Working(u64);
impl Working {
    pub fn begin() -> Working {
        let mut w = worlds();
        let id = w.next;
        w.next += 1;
        w.calls.insert(id);
        Working(id)
    }
}
impl Drop for Working {
    fn drop(&mut self) {
        let mut w = worlds();
        w.calls.remove(&self.0);
        if !w.over.is_empty() {
            sweep(&mut w)
        }
    }
}
pub fn shared_bytes() -> usize {
    worlds().now.bytes()
}

// ------------------------------------------------------------------ arrays

/// `T[]`: its header, then its items.
#[repr(transparent)]
pub struct Arr<T>(pub *mut Hdr, PhantomData<T>);
unsafe impl<T> Send for Arr<T> {}
unsafe impl<T> Sync for Arr<T> {}

impl<T> Arr<T> {
    pub const NULL: Arr<T> = Arr(ptr::null_mut(), PhantomData);

    #[inline(always)]
    fn layout(n: usize) -> Layout {
        debug_assert!(std::mem::align_of::<T>() <= 16);
        unsafe { Layout::from_size_align_unchecked(16 + n * std::mem::size_of::<T>(), 16) }
    }
    /// All zeros.
    pub fn new(n: i32) -> Self {
        if n < 0 {
            throw("OverflowException", format!("array of {n}"))
        }
        unsafe {
            let l = Self::layout(n as usize);
            let p = alloc_zeroed(l) as *mut Hdr;
            if p.is_null() {
                handle_alloc_error(l)
            }
            count(1, l.size());
            ptr::write(p, Hdr::new(n));
            Arr(p, PhantomData)
        }
    }
    pub fn from_vec(v: Vec<T>) -> Self {
        unsafe {
            let l = Self::layout(v.len());
            let p = alloc(l) as *mut Hdr;
            if p.is_null() {
                handle_alloc_error(l)
            }
            count(1, l.size());
            ptr::write(p, Hdr::new(v.len() as i32));
            ptr::copy_nonoverlapping(v.as_ptr(), (p as *mut u8).add(16) as *mut T, v.len());
            let mut v = v;
            v.set_len(0);
            Arr(p, PhantomData)
        }
    }
    pub fn of<const N: usize>(v: [T; N]) -> Self {
        unsafe {
            let l = Self::layout(N);
            let p = alloc(l) as *mut Hdr;
            if p.is_null() {
                handle_alloc_error(l)
            }
            count(1, l.size());
            ptr::write(p, Hdr::new(N as i32));
            ptr::write((p as *mut u8).add(16) as *mut [T; N], v);
            Arr(p, PhantomData)
        }
    }
    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
    #[inline(always)]
    pub fn is_shared(&self) -> bool {
        !self.0.is_null() && unsafe { (*self.0).rc.load(Relaxed) & IMMORTAL != 0 }
    }
    #[inline(always)]
    pub fn Length(&self) -> i32 {
        if self.0.is_null() {
            null_ref()
        }
        unsafe { *(*self.0).len.get() }
    }
    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        unsafe { (self.0 as *mut u8).add(16) as *mut T }
    }
    /// Its items and their number, the array's address read once (another thread may be putting another one in its place).
    #[inline(always)]
    fn parts(&self) -> (*mut T, i32) {
        let p = self.0;
        if p.is_null() {
            null_ref()
        }
        unsafe { ((p as *mut u8).add(16) as *mut T, *(*p).len.get()) }
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> *mut T {
        let (p, n) = self.parts();
        if i as u32 >= n as u32 {
            out_of_range(i, n)
        }
        unsafe { p.add(i as usize) }
    }
    /// `a[^k]`
    #[inline(always)]
    pub fn last(&self, k: i32) -> *mut T {
        let (p, n) = self.parts();
        if (n - k) as u32 >= n as u32 {
            out_of_range(n - k, n)
        }
        unsafe { p.add((n - k) as usize) }
    }
    #[inline(always)]
    pub fn slice(&self) -> &[T] {
        let (p, n) = self.parts();
        unsafe { std::slice::from_raw_parts(p, n as usize) }
    }
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    pub fn slice_mut(&self) -> &mut [T] {
        let (p, n) = self.parts();
        unsafe { std::slice::from_raw_parts_mut(p, n as usize) }
    }
    #[cold]
    #[inline(never)]
    unsafe fn free(p: *mut Hdr) {
        let n = *(*p).len.get() as usize;
        if std::mem::needs_drop::<T>() {
            ptr::drop_in_place(std::slice::from_raw_parts_mut((p as *mut u8).add(16) as *mut T, n));
        }
        let l = Self::layout(n);
        count(-1, l.size());
        dealloc(p as *mut u8, l);
    }
}
impl<T: Clone> Arr<T> {
    /// `(T[])a.Clone()`
    pub fn Clone_(&self) -> Self {
        Arr::from_vec(self.slice().to_vec())
    }
    pub fn from_slice(s: &[T]) -> Self {
        Arr::from_vec(s.to_vec())
    }
    /// `a[from..to]`
    pub fn sub(&self, from: i32, n: i32) -> Self {
        if from < 0 || n < 0 || from + n > self.Length() {
            throw("ArgumentOutOfRangeException", "range")
        }
        Arr::from_vec(self.slice()[from as usize..(from + n) as usize].to_vec())
    }
    pub fn Fill(&self, v: T) {
        self.slice_mut().fill(v)
    }
}
impl<T> Clone for Arr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        let p = self.0;
        if !p.is_null() {
            unsafe { Hdr::inc(p) }
        }
        Arr(p, PhantomData)
    }
}
impl<T> Drop for Arr<T> {
    #[inline(always)]
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                if Hdr::dec(self.0) {
                    Self::free(self.0)
                }
            }
        }
    }
}
impl<T> PartialEq for Arr<T> {
    #[inline(always)]
    fn eq(&self, o: &Self) -> bool {
        self.0 == o.0
    }
}
impl<T> Eq for Arr<T> {}
impl<T> Default for Arr<T> {
    fn default() -> Self {
        Arr::NULL
    }
}
impl<T: Val> Val for Arr<T> {
    fn mark(&self, r: &mut Region) {
        if self.0.is_null() {
            return;
        }
        unsafe {
            if (*self.0).rc.fetch_or(IMMORTAL, Relaxed) & IMMORTAL != 0 {
                return;
            }
            let n = 16 + self.Length() as usize * std::mem::size_of::<T>();
            if n >= 1 << 16 {
                r.big.push((self.0 as usize, n))
            }
            if !T::PLAIN {
                for x in self.slice() {
                    x.mark(r)
                }
            }
        }
    }
}
/// `T[,]`: rows of the same length, one after the other.
pub struct Arr2<T> {
    pub a: Arr<T>,
    pub n1: i32,
}
impl<T> Clone for Arr2<T> {
    fn clone(&self) -> Self {
        Arr2 { a: self.a.clone(), n1: self.n1 }
    }
}
impl<T: Val> Val for Arr2<T> {
    fn mark(&self, r: &mut Region) {
        self.a.mark(r)
    }
}
impl<T> Arr2<T> {
    pub fn new(n0: i32, n1: i32) -> Self {
        Arr2 { a: Arr::new(n0 * n1), n1 }
    }
    #[inline(always)]
    pub fn at(&self, i: i32, j: i32) -> *mut T {
        if j as u32 >= self.n1 as u32 {
            out_of_range(j, self.n1)
        }
        self.a.at(i * self.n1 + j)
    }
    pub fn is_shared(&self) -> bool {
        self.a.is_shared()
    }
    pub fn is_null(&self) -> bool {
        self.a.is_null()
    }
}

/// `Span<T>`: a stretch of memory someone else holds.
#[repr(C)]
pub struct Span<T> {
    pub p: *mut T,
    pub n: i32,
}
impl<T> Clone for Span<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Span<T> {}
impl<T: Val> Val for Span<T> {
    const PLAIN: bool = true;
}
impl<T> Span<T> {
    #[inline(always)]
    pub fn new(p: *mut T, n: i32) -> Self {
        Span { p, n }
    }
    pub fn of(a: &Arr<T>) -> Self {
        if a.is_null() {
            return Span { p: ptr::null_mut(), n: 0 };
        }
        let (p, n) = a.parts();
        Span { p, n }
    }
    #[inline(always)]
    pub fn Length(&self) -> i32 {
        self.n
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> *mut T {
        if i as u32 >= self.n as u32 {
            out_of_range(i, self.n)
        }
        unsafe { self.p.add(i as usize) }
    }
    /// MemoryMarshal.Cast (bytes that are not aligned for the new type are copied, for good: the game's files are)
    pub fn cast<U: Copy>(&self) -> Span<U> {
        let (a, b) = (std::mem::size_of::<T>(), std::mem::size_of::<U>());
        let n = self.n as usize * a / b;
        if self.p as usize % std::mem::align_of::<U>() == 0 {
            return Span { p: self.p as *mut U, n: n as i32 };
        }
        let mut v: Vec<U> = Vec::with_capacity(n);
        unsafe {
            ptr::copy_nonoverlapping(self.p as *const u8, v.as_mut_ptr() as *mut u8, n * b);
            v.set_len(n)
        }
        Span { p: Box::leak(v.into_boxed_slice()).as_mut_ptr(), n: n as i32 }
    }
    pub fn CopyTo(&self, to: Span<T>) {
        if self.n > to.n {
            throw("ArgumentException", "Destination is too short.")
        }
        unsafe { ptr::copy(self.p, to.p, self.n as usize) }
    }
    pub fn Slice(&self, from: i32, n: i32) -> Self {
        if from < 0 || n < 0 || from + n > self.n {
            throw("ArgumentOutOfRangeException", "slice")
        }
        Span { p: unsafe { self.p.add(from as usize) }, n }
    }
}

// ------------------------------------------------------------------ locks

pub fn thread_id() -> u32 {
    use std::cell::Cell;
    static NEXT: AtomicU32 = AtomicU32::new(1);
    thread_local!(static ID: Cell<u32> = const { Cell::new(0) });
    ID.with(|c| {
        if c.get() == 0 {
            c.set(NEXT.fetch_add(1, Relaxed));
        }
        c.get()
    })
}

unsafe fn enter(lock: &AtomicU32, n: *mut u32) {
    let me = thread_id();
    if lock.load(Relaxed) == me {
        *n += 1;
        return;
    }
    let mut spins = 0u32;
    while lock.compare_exchange_weak(0, me, Acquire, Relaxed).is_err() {
        spins += 1;
        if spins < 64 {
            std::hint::spin_loop()
        } else if spins < 128 {
            std::thread::yield_now()
        } else {
            std::thread::sleep(std::time::Duration::from_micros(50))
        }
    }
    *n = 1;
}
unsafe fn leave(lock: &AtomicU32, n: *mut u32) {
    *n -= 1;
    if *n == 0 {
        lock.store(0, Release)
    }
}

/// `lock (x)`: held until dropped, by one thread, which may take it again.
pub struct Held(*const AtomicU32, *mut u32);
impl Drop for Held {
    fn drop(&mut self) {
        unsafe { leave(&*self.0, self.1) }
    }
}
pub fn lock_ref<T>(x: &Ref<T>) -> Held {
    if x.is_null() {
        null_ref()
    }
    unsafe {
        let h = ptr::addr_of!((*x.0).h);
        enter(&(*h).lock, (*h).lock_n.get());
        Held(ptr::addr_of!((*h).lock), (*h).lock_n.get())
    }
}
pub fn lock_arr<T>(x: &Arr<T>) -> Held {
    if x.is_null() {
        null_ref()
    }
    unsafe {
        let h = x.0;
        enter(&(*h).lock, (*h).lock_n.get());
        Held(ptr::addr_of!((*h).lock), (*h).lock_n.get())
    }
}

pub struct RLock(AtomicU32, UnsafeCell<u32>);
unsafe impl Sync for RLock {}
impl RLock {
    pub const fn new() -> Self {
        RLock(AtomicU32::new(0), UnsafeCell::new(0))
    }
    pub fn enter(&self) -> Held {
        unsafe {
            enter(&self.0, self.1.get());
            Held(&self.0, self.1.get())
        }
    }
}
impl Default for RLock {
    fn default() -> Self {
        Self::new()
    }
}

/// `finally`: run on the way out, a panic's included.
pub struct Finally<G: FnMut()>(pub G);
impl<G: FnMut()> Drop for Finally<G> {
    fn drop(&mut self) {
        (self.0)()
    }
}

pub fn bytes_i32(a: &Arr<u8>, i: i32) -> i32 {
    i32::from_le_bytes(a.slice()[i as usize..i as usize + 4].try_into().unwrap())
}
pub fn bytes_f32(a: &Arr<u8>, i: i32) -> f32 {
    f32::from_le_bytes(a.slice()[i as usize..i as usize + 4].try_into().unwrap())
}
pub fn bytes_str(a: &Arr<u8>, i: i32, n: i32) -> crate::text::Str {
    crate::text::Str::new(&String::from_utf8_lossy(&a.slice()[i as usize..(i + n) as usize]))
}
pub fn bytes_u16(a: &Arr<u8>, i: i32) -> u16 {
    u16::from_le_bytes(a.slice()[i as usize..i as usize + 2].try_into().unwrap())
}

pub unsafe fn interlocked_i32(p: *mut i32) -> &'static std::sync::atomic::AtomicI32 {
    std::sync::atomic::AtomicI32::from_ptr(p)
}
pub unsafe fn interlocked_i64(p: *mut i64) -> &'static AtomicI64 {
    AtomicI64::from_ptr(p)
}
