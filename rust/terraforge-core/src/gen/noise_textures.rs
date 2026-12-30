//! World/NoiseTextures.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// NoiseTextures.cs:9
pub struct NoiseTextures {}

impl NoiseTextures {
/// NoiseTextures.cs:13
#[inline]
pub unsafe fn Hash(x: u32, y: u32, seed: u32) -> u32 {
{
let mut h: u32 = (((x * 2376512323u32) ^ (y * 3625334849u32)) ^ (seed * 3407524639u32));
h ^= h >> 13i32;
h *= 1540483477u32;
h ^= h >> 15i32;
return h;
}

unreachable!()
}
/// NoiseTextures.cs:27
#[inline]
pub unsafe fn Hash8(x: u32, y: u32, seed: u32) -> u32 {
(NoiseTextures::Hash(x, y, seed) >> 24i32)
}
/// NoiseTextures.cs:38
#[inline]
pub unsafe fn LatticeNoise(x: f64, y: f64, channel: i32, seed: u32) -> f32 {
let mut fx0: f64 = x.floor();
let mut fy0: f64 = y.floor();
let mut x0: i32 = ((m::f64_i64(fx0) & 511i64) as i32);
let mut y0: i32 = ((m::f64_i64(fy0) & 511i64) as i32);
let mut x1: i32 = ((x0 + 1i32) & 511i32);
let mut y1: i32 = ((y0 + 1i32) & 511i32);
let mut fx: f32 = ((x - fx0) as f32);
let mut fy: f32 = ((y - fy0) as f32);
fx = ((fx * fx) * (3f32 - (2f32 * fx)));
fy = ((fy * fy) * (3f32 - (2f32 * fy)));
let mut s_: u32 = (seed + ((channel as u32) * 7919u32));
let mut v00: f32 = (((NoiseTextures::Hash((x0 as u32), (y0 as u32), s_) >> 24i32) as f32) / 255f32);
let mut v10: f32 = (((NoiseTextures::Hash((x1 as u32), (y0 as u32), s_) >> 24i32) as f32) / 255f32);
let mut v01: f32 = (((NoiseTextures::Hash((x0 as u32), (y1 as u32), s_) >> 24i32) as f32) / 255f32);
let mut v11: f32 = (((NoiseTextures::Hash((x1 as u32), (y1 as u32), s_) >> 24i32) as f32) / 255f32);
let mut a: f32 = (v00 + ((v10 - v00) * fx));
let mut b: f32 = (v01 + ((v11 - v01) * fx));
return (a + ((b - a) * fy));

unreachable!()
}
}
