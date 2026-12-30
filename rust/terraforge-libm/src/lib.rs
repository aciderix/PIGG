//! The platform's C mathematics (libm), called as .NET calls it: the same functions of the same library, so the same last
//! bit. This crate is `no_builtins`: the compiler neither computes them itself at build time (with the building machine's
//! library) nor replaces them (`pow(x, 0.5)` by a square root, whose last bit differs).
#![no_builtins]

mod c {
    #[cfg_attr(not(target_env = "msvc"), link(name = "m"))]
    extern "C" {
        pub fn sin(x: f64) -> f64;
        pub fn cos(x: f64) -> f64;
        pub fn tan(x: f64) -> f64;
        pub fn asin(x: f64) -> f64;
        pub fn acos(x: f64) -> f64;
        pub fn atan(x: f64) -> f64;
        pub fn atan2(y: f64, x: f64) -> f64;
        pub fn exp(x: f64) -> f64;
        pub fn log(x: f64) -> f64;
        pub fn log2(x: f64) -> f64;
        pub fn log10(x: f64) -> f64;
        pub fn pow(x: f64, y: f64) -> f64;
        pub fn tanh(x: f64) -> f64;
        pub fn sinh(x: f64) -> f64;
        pub fn cosh(x: f64) -> f64;
        pub fn cbrt(x: f64) -> f64;
        pub fn fmod(x: f64, y: f64) -> f64;
        pub fn sinf(x: f32) -> f32;
        pub fn cosf(x: f32) -> f32;
        pub fn tanf(x: f32) -> f32;
        pub fn asinf(x: f32) -> f32;
        pub fn acosf(x: f32) -> f32;
        pub fn atanf(x: f32) -> f32;
        pub fn atan2f(y: f32, x: f32) -> f32;
        pub fn expf(x: f32) -> f32;
        pub fn logf(x: f32) -> f32;
        pub fn log2f(x: f32) -> f32;
        pub fn log10f(x: f32) -> f32;
        pub fn powf(x: f32, y: f32) -> f32;
        pub fn tanhf(x: f32) -> f32;
        pub fn cbrtf(x: f32) -> f32;
        pub fn fmodf(x: f32, y: f32) -> f32;
    }
}

macro_rules! one { ($($n:ident $t:ty),*) => { $(
    #[inline(never)]
    pub fn $n(x: $t) -> $t { unsafe { c::$n(x) } }
)* } }
macro_rules! two { ($($n:ident $t:ty),*) => { $(
    #[inline(never)]
    pub fn $n(x: $t, y: $t) -> $t { unsafe { c::$n(x, y) } }
)* } }
one!(sin f64, cos f64, tan f64, asin f64, acos f64, atan f64, exp f64, log f64, log2 f64, log10 f64, tanh f64, sinh f64, cosh f64, cbrt f64,
    sinf f32, cosf f32, tanf f32, asinf f32, acosf f32, atanf f32, expf f32, logf f32, log2f f32, log10f f32, tanhf f32, cbrtf f32);
two!(atan2 f64, pow f64, fmod f64, atan2f f32, powf f32, fmodf f32);
