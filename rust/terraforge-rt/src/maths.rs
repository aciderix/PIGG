//! System.Math, System.MathF, the numeric conversions, bit for bit (.NET 9, the game's runtime on the PC and on the phone, MIT): NaN, signed zeros, ties and values out of
//! range included.
#![allow(clippy::eq_op)]

pub use terraforge_libm::*;

use crate::mem::throw;

// ------------------------------------------------------------------ the processor's own setting

/// This thread's floats as .NET has them: numbers under 1e-38 are kept. A graphics driver, or a library built with « fast maths »,
/// sets the processor to take them for zero, and every thread begun from there inherits it: the C# and the Rust then parted on
/// them, each in its own way (seen once by the game's own check of the two engines, v162; the world itself was the same).
/// Asked at every call of the engine: a register read, written only if it must be.
#[inline]
pub fn plain_floats() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        const FLUSH: u32 = 0x8040; // (results flushed to zero, operands taken for zero)
        let mut mode = 0u32;
        std::arch::asm!("stmxcsr [{}]", in(reg) &mut mode, options(nostack, preserves_flags));
        if mode & FLUSH != 0 {
            mode &= !FLUSH;
            std::arch::asm!("ldmxcsr [{}]", in(reg) &mode, options(nostack, readonly, preserves_flags));
        }
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        const FLUSH: u64 = 1 << 24; // (FPCR.FZ)
        let mut mode: u64;
        std::arch::asm!("mrs {}, fpcr", out(reg) mode, options(nomem, nostack, preserves_flags));
        if mode & FLUSH != 0 {
            mode &= !FLUSH;
            std::arch::asm!("msr fpcr, {}", in(reg) mode, options(nostack, preserves_flags));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    /// As on a thread begun by a graphics driver.
    #[cfg(target_arch = "x86_64")]
    fn flush() {
        let mode = 0x1F80u32 | 0x8040;
        unsafe { std::arch::asm!("ldmxcsr [{}]", in(reg) &mode, options(nostack, readonly, preserves_flags)) }
    }
    #[cfg(target_arch = "aarch64")]
    fn flush() {
        unsafe { std::arch::asm!("msr fpcr, {}", in(reg) 1u64 << 24, options(nostack, preserves_flags)) }
    }

    #[test]
    fn tiny_numbers_are_kept_again() {
        flush();
        assert_eq!(black_box(1e-40f32) * black_box(1f32), 0.0);
        super::plain_floats();
        assert!(black_box(1e-40f32) * black_box(1f32) > 0.0);
    }
}

// ------------------------------------------------------------------ Max, Min, Clamp (IEEE 754:2019 maximum, minimum)

macro_rules! minmax { ($max:ident $min:ident $clamp:ident $abs:ident $t:ty) => {
    #[inline(always)]
    pub fn $max(a: $t, b: $t) -> $t {
        if a > b { a } else if b > a { b } else if a != b { if a != a { a } else { b } } else if b.is_sign_negative() { a } else { b }
    }
    #[inline(always)]
    pub fn $min(a: $t, b: $t) -> $t {
        if a < b { a } else if b < a { b } else if a != b { if a != a { a } else { b } } else if a.is_sign_negative() { a } else { b }
    }
    #[inline(always)]
    pub fn $clamp(x: $t, lo: $t, hi: $t) -> $t {
        if lo > hi { bad_clamp(lo as f64, hi as f64) }
        if x < lo { lo } else if x > hi { hi } else { x }
    }
    #[inline(always)]
    pub fn $abs(x: $t) -> $t { x.abs() }
} }
#[cfg(not(target_arch = "aarch64"))]
minmax!(maxf minf clampf absf f32);
#[cfg(not(target_arch = "aarch64"))]
minmax!(maxd mind clampd absd f64);

#[cfg(target_arch = "aarch64")]
mod arm {
    //! ARM's fmax and fmin are these very functions.
    use std::arch::asm;
    #[inline(always)]
    pub fn maxf(a: f32, b: f32) -> f32 {
        let r: f32;
        unsafe { asm!("fmax {r:s}, {a:s}, {b:s}", r = lateout(vreg) r, a = in(vreg) a, b = in(vreg) b, options(pure, nomem, nostack, preserves_flags)) }
        r
    }
    #[inline(always)]
    pub fn minf(a: f32, b: f32) -> f32 {
        let r: f32;
        unsafe { asm!("fmin {r:s}, {a:s}, {b:s}", r = lateout(vreg) r, a = in(vreg) a, b = in(vreg) b, options(pure, nomem, nostack, preserves_flags)) }
        r
    }
    #[inline(always)]
    pub fn maxd(a: f64, b: f64) -> f64 {
        let r: f64;
        unsafe { asm!("fmax {r:d}, {a:d}, {b:d}", r = lateout(vreg) r, a = in(vreg) a, b = in(vreg) b, options(pure, nomem, nostack, preserves_flags)) }
        r
    }
    #[inline(always)]
    pub fn mind(a: f64, b: f64) -> f64 {
        let r: f64;
        unsafe { asm!("fmin {r:d}, {a:d}, {b:d}", r = lateout(vreg) r, a = in(vreg) a, b = in(vreg) b, options(pure, nomem, nostack, preserves_flags)) }
        r
    }
    #[inline(always)]
    pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 {
        if lo > hi {
            super::bad_clamp(lo as f64, hi as f64)
        }
        if x < lo { lo } else if x > hi { hi } else { x }
    }
    #[inline(always)]
    pub fn clampd(x: f64, lo: f64, hi: f64) -> f64 {
        if lo > hi {
            super::bad_clamp(lo, hi)
        }
        if x < lo { lo } else if x > hi { hi } else { x }
    }
    #[inline(always)]
    pub fn absf(x: f32) -> f32 {
        x.abs()
    }
    #[inline(always)]
    pub fn absd(x: f64) -> f64 {
        x.abs()
    }
}
#[cfg(target_arch = "aarch64")]
pub use arm::*;

#[cold]
#[inline(never)]
pub fn bad_clamp(lo: f64, hi: f64) -> ! {
    throw("ArgumentException", format!("'{lo}' cannot be greater than {hi}."))
}

/// Integers' `Math.Min`, `Max`, `Clamp`.
#[inline(always)]
pub fn mini<T: PartialOrd>(a: T, b: T) -> T {
    if a <= b { a } else { b }
}
#[inline(always)]
pub fn maxi<T: PartialOrd>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}
#[inline(always)]
pub fn clampi<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
    if lo > hi {
        bad_clamp(0.0, 0.0)
    }
    if x < lo { lo } else if x > hi { hi } else { x }
}
#[inline(always)]
pub fn absi(x: i32) -> i32 {
    if x == i32::MIN {
        throw("OverflowException", "Negating the minimum value of a twos complement number is invalid.")
    }
    x.abs()
}
#[inline(always)]
pub fn absl(x: i64) -> i64 {
    if x == i64::MIN {
        throw("OverflowException", "Negating the minimum value of a twos complement number is invalid.")
    }
    x.abs()
}

pub fn signd(x: f64) -> i32 {
    if x < 0.0 { -1 } else if x > 0.0 { 1 } else if x == 0.0 { 0 } else { throw("ArithmeticException", "Function does not accept floating point Not-a-Number values.") }
}
pub fn signf(x: f32) -> i32 {
    signd(x as f64)
}
pub fn signi(x: i32) -> i32 {
    x.signum()
}
pub fn signl(x: i64) -> i32 {
    x.signum() as i32
}

pub fn ieee_remainder(x: f64, y: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if y.is_nan() {
        return y;
    }
    let regular = rem(x, y);
    if regular.is_nan() {
        return f64::from_bits(0xFFF8_0000_0000_0000);
    }
    if regular == 0.0 && x.is_sign_negative() {
        return -0.0;
    }
    let alt = regular - (y.abs() * signd(x) as f64);
    if alt.abs() == regular.abs() {
        let d = x / y;
        let r = d.round_ties_even();
        return if r.abs() > d.abs() { alt } else { regular };
    }
    if alt.abs() < regular.abs() { alt } else { regular }
}

/// `x % y` (C's fmod: exact, so the compiler's own is the same).
#[inline(always)]
pub fn rem(x: f64, y: f64) -> f64 {
    x % y
}

pub fn sincos(x: f64) -> (f64, f64) {
    (sin(x), cos(x))
}
pub fn sincosf(x: f32) -> (f32, f32) {
    (sinf(x), cosf(x))
}

/// `Math.Round(x, digits)`
pub fn round_digits(x: f64, digits: i32) -> f64 {
    if !(0..=15).contains(&digits) {
        throw("ArgumentOutOfRangeException", "digits")
    }
    const P: [f64; 16] = [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15];
    if x.abs() < 1e16 {
        let p = P[digits as usize];
        return (x * p).round_ties_even() / p;
    }
    x
}
pub fn round_digitsf(x: f32, digits: i32) -> f32 {
    if !(0..=6).contains(&digits) {
        throw("ArgumentOutOfRangeException", "digits")
    }
    const P: [f32; 7] = [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6];
    if x.abs() < 1e8 {
        let p = P[digits as usize];
        return (x * p).round_ties_even() / p;
    }
    x
}

// ------------------------------------------------------------------ conversions

/// `(int)x` and its like: .NET 9 everywhere, and the phone's processor itself, stop at the type's bounds, NaN gives 0 (.NET 8 on
/// a PC gave other values there): Rust's own conversion.
#[inline(always)]
pub fn f64_i32(x: f64) -> i32 {
    x as i32
}
#[inline(always)]
pub fn f32_i32(x: f32) -> i32 {
    x as i32
}
#[inline(always)]
pub fn f64_i64(x: f64) -> i64 {
    x as i64
}
#[inline(always)]
pub fn f32_i64(x: f32) -> i64 {
    x as i64
}
#[inline(always)]
pub fn f64_u32(x: f64) -> u32 {
    x as u32
}
#[inline(always)]
pub fn f32_u32(x: f32) -> u32 {
    x as u32
}
#[inline(always)]
pub fn f64_u64(x: f64) -> u64 {
    x as u64
}
#[inline(always)]
pub fn f32_u64(x: f32) -> u64 {
    x as u64
}

pub const NANF: f32 = f32::from_bits(0xFFC0_0000);
pub const NAND: f64 = f64::from_bits(0xFFF8_0000_0000_0000);
