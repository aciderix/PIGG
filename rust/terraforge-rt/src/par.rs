//! Parallel.For and its kin on a few standing threads (the caller works too, so one inside another cannot block), Interlocked,
//! clocks, the environment, the log.

use crate::mem::*;
use crate::text::Str;
use std::any::Any;
use std::cell::Cell;
use std::collections::VecDeque;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering::*};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

struct Job {
    /// What each thread that joins does once (the closure lives in the caller's frame: it waits for all of them).
    part: *const (dyn Fn() + 'static),
    left: AtomicI32,
    inside: Mutex<i32>,
    out: Condvar,
    fault: Mutex<Option<Box<dyn Any + Send>>>,
}
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

struct Pool {
    q: Mutex<VecDeque<Arc<Job>>>,
    wake: Condvar,
    stopping: AtomicBool,
    workers: Mutex<Vec<std::thread::JoinHandle<()>>>,
    n: i32,
}

pub fn ProcessorCount() -> i32 {
    static N: OnceLock<i32> = OnceLock::new();
    *N.get_or_init(|| std::thread::available_parallelism().map_or(4, |n| n.get() as i32))
}

static POOL: OnceLock<&'static Pool> = OnceLock::new();

// The host unloads the extension before exiting the process. Do not leave
// threads waiting on a condition variable whose code belongs to the DLL.
pub fn shutdown_pool() {
    if let Some(p) = POOL.get() {
        {
            let _guard = p.q.lock().unwrap();
            p.stopping.store(true, Release);
        }
        p.wake.notify_all();
        for thread in p.workers.lock().unwrap().drain(..) {
            let _ = thread.join();
        }
    }
}

fn pool() -> &'static Pool {
    POOL.get_or_init(|| {
        let n = (ProcessorCount() - 1).max(1);
        let p: &'static Pool = Box::leak(Box::new(Pool { q: Mutex::new(VecDeque::new()), wake: Condvar::new(), stopping: AtomicBool::new(false), workers: Mutex::new(Vec::new()), n }));
        for i in 0..n {
            if let Ok(worker) = std::thread::Builder::new().name(format!("terraforge-{i}")).stack_size(4 << 20).spawn(move || work(p)) {
                p.workers.lock().unwrap().push(worker);
            }
        }
        p
    })
}

fn work(p: &'static Pool) {
    crate::maths::plain_floats();
    loop {
        let job = {
            let mut q = p.q.lock().unwrap();
            loop {
                if p.stopping.load(Acquire) { return; }
                if let Some(j) = q.front() {
                    let j = j.clone();
                    // (joined under the queue's lock: the caller, who takes the job off it, then sees who is inside)
                    if j.left.fetch_sub(1, Relaxed) <= 1 {
                        q.pop_front();
                    }
                    *j.inside.lock().unwrap() += 1;
                    break j;
                }
                q = p.wake.wait(q).unwrap()
            }
        };
        run_part(&job);
        let mut n = job.inside.lock().unwrap();
        *n -= 1;
        if *n == 0 {
            job.out.notify_all()
        }
    }
}

fn run_part(job: &Job) {
    if let Err(e) = catch_unwind(AssertUnwindSafe(|| unsafe { (*job.part)() })) {
        let mut f = job.fault.lock().unwrap();
        if f.is_none() {
            *f = Some(e)
        }
    }
}

/// `part` once on this thread and on up to `max` - 1 others.
fn together(max: i32, part: &dyn Fn()) {
    let p = pool();
    let more = (max - 1).min(p.n);
    if more <= 0 {
        part();
        return;
    }
    let _together = crate::mem::Together::begin();
    let part: *const (dyn Fn() + 'static) = unsafe { std::mem::transmute(part as *const dyn Fn()) };
    let job = Arc::new(Job { part, left: AtomicI32::new(more), inside: Mutex::new(0), out: Condvar::new(), fault: Mutex::new(None) });
    p.q.lock().unwrap().push_back(job.clone());
    if more == 1 {
        p.wake.notify_one()
    } else {
        p.wake.notify_all()
    }
    run_part(&job);
    p.q.lock().unwrap().retain(|j| !Arc::ptr_eq(j, &job));
    let mut n = job.inside.lock().unwrap();
    while *n > 0 {
        n = job.out.wait(n).unwrap()
    }
    drop(n);
    let fault = job.fault.lock().unwrap().take();
    if let Some(e) = fault {
        resume_unwind(e)
    }
}

struct Trust<T>(T);
unsafe impl<T> Sync for Trust<T> {}

pub fn threads(max: i32) -> i32 {
    if max <= 0 { ProcessorCount() } else { max.min(ProcessorCount()) }
}

/// Parallel.For(from, to, { MaxDegreeOfParallelism = max }, f); max ≤ 0: every core.
pub fn parallel_for(from: i32, to: i32, max: i32, f: impl Fn(i32)) {
    parallel_for_local(from, to, max, || (), |i, _| f(i), |_| ())
}

/// Parallel.For with a value of each thread's own: made, changed by each turn, given back at the end.
pub fn parallel_for_local<L>(from: i32, to: i32, max: i32, init: impl Fn() -> L, f: impl Fn(i32, &mut L), end: impl Fn(L)) {
    let n = to as i64 - from as i64;
    if n <= 0 {
        return;
    }
    let max = threads(max).min(n.min(1 << 20) as i32);
    let next = AtomicI64::new(from as i64);
    let step = (n / (max as i64 * 8)).max(1);
    let g = Trust((init, f, end));
    let g = &g;
    let stop = AtomicI32::new(0);
    together(max, &|| {
        let (init, f, end) = &g.0;
        let mut l = None;
        while stop.load(Relaxed) == 0 {
            let a = next.fetch_add(step, Relaxed);
            if a >= to as i64 {
                break;
            }
            let l = l.get_or_insert_with(init);
            struct Fault<'a>(&'a AtomicI32);
            impl Drop for Fault<'_> {
                fn drop(&mut self) {
                    if std::thread::panicking() {
                        self.0.store(1, Relaxed)
                    }
                }
            }
            let _w = Fault(&stop);
            for i in a..(a + step).min(to as i64) {
                f(i as i32, l)
            }
        }
        if let Some(l) = l {
            end(l)
        }
    });
}

// ------------------------------------------------------------------ clocks, sleep, environment

fn origin() -> std::time::Instant {
    static T: OnceLock<std::time::Instant> = OnceLock::new();
    *T.get_or_init(std::time::Instant::now)
}
/// Stopwatch.GetTimestamp(): in nanoseconds (Stopwatch.Frequency = 1e9).
pub fn GetTimestamp() -> i64 {
    origin().elapsed().as_nanos() as i64
}
pub struct StopwatchV {
    t0: Cell<i64>,
}
unsafe impl Sync for StopwatchV {}
pub type Stopwatch = Ref<StopwatchV>;
impl Body for StopwatchV {
    fn mark(&self, _r: &mut Region) {}
}
impl StopwatchV {
    pub fn StartNew() -> Stopwatch {
        Ref::new(StopwatchV { t0: Cell::new(GetTimestamp()) })
    }
    pub fn ElapsedMilliseconds(&self) -> i64 {
        (GetTimestamp() - self.t0.get()) / 1_000_000
    }
    pub fn Elapsed(&self) -> TimeSpan {
        TimeSpan { ns: GetTimestamp() - self.t0.get() }
    }
    pub fn Restart(&self) {
        self.t0.set(GetTimestamp())
    }
}
#[derive(Clone, Copy, PartialEq)]
pub struct TimeSpan {
    pub ns: i64,
}
impl Val for TimeSpan {
    const PLAIN: bool = true;
}
impl TimeSpan {
    pub fn since(t: i64) -> TimeSpan {
        TimeSpan { ns: GetTimestamp() - t }
    }
    pub fn TotalSeconds(&self) -> f64 {
        self.ns as f64 / 1e9
    }
    pub fn TotalMilliseconds(&self) -> f64 {
        self.ns as f64 / 1e6
    }
}
pub fn Sleep(ms: i32) {
    std::thread::sleep(std::time::Duration::from_millis(ms.max(0) as u64))
}

/// The environment as the C# side sees it (it hands over the TD_ variables; else the process's own).
pub static ENV: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
pub fn GetEnvironmentVariable(k: &Str) -> Str {
    let e = ENV.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = e.iter().rev().find(|x| x.0 == k.get()) {
        return Str::new(&x.1);
    }
    match std::env::var(k.get()) {
        Ok(v) => Str::new(&v),
        Err(_) => Str::NULL,
    }
}

/// The game's own files (res://), read by Godot: null if there is none of that name.
pub static READ: Mutex<Option<fn(&str) -> Option<Vec<u8>>>> = Mutex::new(None);
fn read(p: &Str) -> Option<Vec<u8>> {
    let f = *READ.lock().unwrap_or_else(|e| e.into_inner());
    f.and_then(|f| f(p.get()))
}
pub fn res_exists(p: &Str) -> bool {
    read(p).is_some()
}
pub fn res_bytes(p: &Str) -> Arr<u8> {
    Arr::from_vec(read(p).unwrap_or_default())
}
pub fn res_text(p: &Str) -> Str {
    Str::new(&String::from_utf8_lossy(&read(p).unwrap_or_default()))
}

/// Where GD.Print and GD.PrintErr go: the game sets it to Godot's own.
pub static LOG: Mutex<Option<fn(&str, bool)>> = Mutex::new(None);
pub fn print(s: &str, error: bool) {
    let f = *LOG.lock().unwrap_or_else(|e| e.into_inner());
    match f {
        Some(f) => f(s, error),
        None if error => eprintln!("{s}"),
        None => println!("{s}"),
    }
}

// ------------------------------------------------------------------ exceptions caught

/// `try { f } catch (Exception)`: what stopped it, or its value.
pub fn try_<R>(f: impl FnOnce() -> R) -> Result<R, Exception> {
    let r = QUIET.with(|q| {
        q.set(q.get() + 1);
        let r = catch_unwind(AssertUnwindSafe(f));
        q.set(q.get() - 1);
        r
    });
    r.map_err(|e| to_exception(e))
}
/// An exception thrown again, or one just made.
pub fn rethrow(e: Exception) -> ! {
    std::panic::panic_any(e)
}
pub fn to_exception(e: Box<dyn Any + Send>) -> Exception {
    match e.downcast::<Exception>() {
        Ok(e) => *e,
        Err(e) => {
            let m = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "?".into());
            Exception { kind: "Exception", message: m }
        }
    }
}
thread_local!(pub static QUIET: Cell<i32> = const { Cell::new(0) });
/// No message on the error output for what a `try_` catches.
pub fn quiet_panics() {
    static ONCE: OnceLock<()> = OnceLock::new();
    ONCE.get_or_init(|| {
        let old = std::panic::take_hook();
        // (dev, TD_RUST_TRACE=1: where each exception comes from)
        let trace = std::env::var("TD_RUST_TRACE").is_ok_and(|v| v == "1");
        std::panic::set_hook(Box::new(move |i| {
            if trace {
                let why = i.payload().downcast_ref::<Exception>().map(|e| format!("{}: {}", e.kind, e.message)).unwrap_or_else(|| i.to_string());
                eprintln!("[rust] {why}\n{}", std::backtrace::Backtrace::force_capture());
            }
            if i.payload().is::<Exception>() || QUIET.with(|q| q.get()) > 0 {
                return;
            }
            old(i)
        }))
    });
}
