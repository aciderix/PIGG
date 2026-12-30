//! Logic/UnityMathf.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// UnityMathf.cs:13
pub struct Mathf {}

impl Mathf {
/// UnityMathf.cs:17
#[inline]
pub unsafe fn Sin(f: f32) -> f32 {
(m::sin((f as f64)) as f32)
}
/// UnityMathf.cs:18
#[inline]
pub unsafe fn Cos(f: f32) -> f32 {
(m::cos((f as f64)) as f32)
}
/// UnityMathf.cs:19
#[inline]
pub unsafe fn Sqrt(f: f32) -> f32 {
(((f as f64).sqrt()) as f32)
}
/// UnityMathf.cs:20
#[inline]
pub unsafe fn Pow(f: f32, p: f32) -> f32 {
(m::pow((f as f64), (p as f64)) as f32)
}
/// UnityMathf.cs:21
#[inline]
pub unsafe fn Exp(power: f32) -> f32 {
(m::exp((power as f64)) as f32)
}
/// UnityMathf.cs:22
#[inline]
pub unsafe fn Atan2(y: f32, x: f32) -> f32 {
(m::atan2((y as f64), (x as f64)) as f32)
}
/// UnityMathf.cs:24
#[inline]
pub unsafe fn Abs(f: f32) -> f32 {
m::absf(f)
}
/// UnityMathf.cs:27
#[inline]
pub unsafe fn Min(a: f32, b: f32) -> f32 {
(if a < b { a } else { b })
}
/// UnityMathf.cs:28
#[inline]
pub unsafe fn Max(a: f32, b: f32) -> f32 {
(if a > b { a } else { b })
}
/// UnityMathf.cs:30
#[inline]
pub unsafe fn Max_2(a: i32, b: i32) -> i32 {
(if a > b { a } else { b })
}
/// UnityMathf.cs:32
#[inline]
pub unsafe fn Floor(f: f32) -> f32 {
(((f as f64).floor()) as f32)
}
/// UnityMathf.cs:33
#[inline]
pub unsafe fn Round(f: f32) -> f32 {
(((f as f64).round_ties_even()) as f32)
}
/// UnityMathf.cs:34
#[inline]
pub unsafe fn FloorToInt(f: f32) -> i32 {
m::f64_i32(((f as f64).floor()))
}
/// UnityMathf.cs:35
#[inline]
pub unsafe fn CeilToInt(f: f32) -> i32 {
m::f64_i32(((f as f64).ceil()))
}
/// UnityMathf.cs:38
#[inline]
pub unsafe fn Clamp(mut value: f32, min: f32, max: f32) -> f32 {
if value < min {
value = min;
} else if value > max {
value = max;
}
return value;

unreachable!()
}
/// UnityMathf.cs:45
#[inline]
pub unsafe fn Clamp01(value: f32) -> f32 {
if value < 0f32 {
return 0f32;
}
if value > 1f32 {
return 1f32;
}
return value;

unreachable!()
}
/// UnityMathf.cs:52
#[inline]
pub unsafe fn Lerp(a: f32, b: f32, t: f32) -> f32 {
(a + ((b - a) * Mathf::Clamp01(t)))
}
}
