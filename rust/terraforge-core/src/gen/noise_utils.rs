//! Logic/NoiseUtils.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// NoiseUtils.cs:6
pub struct NoiseUtils {}

/// NoiseUtils.cs:10 (set by NoiseUtils's static constructor)
pub static NoiseUtils_HERMITE_LUT: ByClass<Arr<f32>> = ByClass::new(&NoiseUtils_cctor, Arr::NULL);
/// NoiseUtils.cs:12
pub static NoiseUtils_cctor: Once_ = Once_::new(|| unsafe {
(*NoiseUtils_HERMITE_LUT.raw()) = Arr::<f32>::new(257i32);
{
let mut i: i32 = 0i32;
'l1: while i <= 256i32 {
{
let mut t: f32 = ((i as f32) / 256f32);
(*(*NoiseUtils_HERMITE_LUT.raw()).at(i)) = ((t * t) * (3f32 - (2f32 * t)));
}
i += 1;
}
}
});
impl NoiseUtils {
/// NoiseUtils.cs:22
#[inline]
pub unsafe fn hermiteLUT(t: f32) -> f32 {
let mut index: f32 = (t * 256f32);
let mut i: i32 = Mathf::FloorToInt(index);
if i >= 256i32 {
return (*(*NoiseUtils_HERMITE_LUT.p()).at(256i32));
}
let mut frac: f32 = (index - (i as f32));
return (((*(*NoiseUtils_HERMITE_LUT.p()).at(i)) * (1f32 - frac)) + ((*(*NoiseUtils_HERMITE_LUT.p()).at((i + 1i32))) * frac));

unreachable!()
}
/// NoiseUtils.cs:31
#[inline]
pub unsafe fn hash(x: f32, y: f32, noiseSeed: WorldSeed) -> f32 {
let mut s_: f32 = (Mathf::Sin((((x + noiseSeed.x) * 127.1f32) + ((y + noiseSeed.y) * 311.7f32))) * 43758.547f32);
return (s_ - Mathf::Floor(s_));

unreachable!()
}
}
/// NoiseUtils.cs:42 [ThreadStatic]
pub static NoiseUtils__vnCache: PerThread<Arr<f32>> = PerThread::new(|| { thread_local!(static X: F<Arr<f32>> = const { F::new(Arr::NULL) }); X.with(|x| x.p()) });
impl NoiseUtils {
/// NoiseUtils.cs:44
#[inline]
pub unsafe fn NewVnCache() -> Arr<f32> {
let mut c: Arr<f32> = Arr::<f32>::new(4096i32);
{
let mut i: i32 = 0i32;
'l1: while i < c.Length() {
(*c.at(i)) = m::NANF;
i += 8i32;
}
}
return c;

unreachable!()
}
/// NoiseUtils.cs:51
pub unsafe fn valueNoise(x: f32, y: f32, noiseSeed: WorldSeed) -> f32 {
let mut xi: f32 = Mathf::Floor(x);
let mut yi: f32 = Mathf::Floor(y);
let mut xf: f32 = (x - xi);
let mut yf: f32 = (y - yi);
let mut u: f32 = NoiseUtils::hermiteLUT(xf);
let mut v: f32 = NoiseUtils::hermiteLUT(yf);
let mut c: Arr<f32> = { if (*NoiseUtils__vnCache.p()).is_null() { (*NoiseUtils__vnCache.p()) = NoiseUtils::NewVnCache(); } (*NoiseUtils__vnCache.p()).clone() };
let mut key: u32 = ((((xi.to_bits() * 2654435761u32) ^ (yi.to_bits() * 2246822519u32)) ^ ((noiseSeed.x).to_bits() * 3266489917u32)) ^ ((noiseSeed.y).to_bits() * 668265263u32));
let mut o: i32 = ((((key ^ (key >> 15i32)) & 511u32) as i32) * 8i32);
let mut h00: f32 = zero::<f32>();
let mut h10: f32 = zero::<f32>();
let mut h01: f32 = zero::<f32>();
let mut h11: f32 = zero::<f32>();
if ((((*c.at(o)) == xi) && ((*c.at((o + 1i32))) == yi)) && ((*c.at((o + 2i32))) == noiseSeed.x)) && ((*c.at((o + 3i32))) == noiseSeed.y) {
h00 = (*c.at((o + 4i32)));
h10 = (*c.at((o + 5i32)));
h01 = (*c.at((o + 6i32)));
h11 = (*c.at((o + 7i32)));
} else {
h00 = NoiseUtils::hash(xi, yi, noiseSeed);
h10 = NoiseUtils::hash((xi + 1f32), yi, noiseSeed);
h01 = NoiseUtils::hash(xi, (yi + 1f32), noiseSeed);
h11 = NoiseUtils::hash((xi + 1f32), (yi + 1f32), noiseSeed);
(*c.at(o)) = xi;
(*c.at((o + 1i32))) = yi;
(*c.at((o + 2i32))) = noiseSeed.x;
(*c.at((o + 3i32))) = noiseSeed.y;
(*c.at((o + 4i32))) = h00;
(*c.at((o + 5i32))) = h10;
(*c.at((o + 6i32))) = h01;
(*c.at((o + 7i32))) = h11;
}
let mut ab: f32 = Mathf::Lerp(h00, h10, u);
let mut cd: f32 = Mathf::Lerp(h01, h11, u);
return Mathf::Lerp(ab, cd, v);

unreachable!()
}
/// NoiseUtils.cs:86
pub unsafe fn fractalNoise(x: f32, z: f32, noiseSeed: WorldSeed, octaves: i32, scale: f32, lacunarity: f32, persistence: f32) -> f32 {
let mut total: f32 = 0f32;
let mut frequency: f32 = scale;
let mut amplitude: f32 = 1f32;
let mut maxValue: f32 = 0f32;
{
let mut i: i32 = 0i32;
'l1: while i < octaves {
{
let mut octaveSeed: WorldSeed = WorldSeed::new((noiseSeed.x + ((i as f32) * 100.7f32)), (noiseSeed.y + ((i as f32) * 73.3f32)));
let mut noiseValue: f32 = NoiseUtils::valueNoise((x * frequency), (z * frequency), octaveSeed);
total += ((noiseValue * 2f32) - 1f32) * amplitude;
maxValue += amplitude;
amplitude *= persistence;
frequency *= lacunarity;
}
i += 1;
}
}
return (total / maxValue);

unreachable!()
}
/// NoiseUtils.cs:108
pub unsafe fn hybridMultifractal(x: f32, z: f32, noiseSeed: WorldSeed, H: f32, lacunarity: f32, octaves: i32, offset: f32, gain: f32) -> f32 {
let mut frequency: f32 = 1f32;
let mut signal: f32 = (NoiseUtils::valueNoise((x * frequency), (z * frequency), noiseSeed) + offset);
signal *= Mathf::Pow(frequency, (-H));
let mut result: f32 = signal;
let mut weight: f32 = signal;
{
let mut i: i32 = 1i32;
'l1: while i < octaves {
frequency *= lacunarity;
signal = (NoiseUtils::valueNoise((x * frequency), (z * frequency), noiseSeed) + offset);
signal *= Mathf::Pow(frequency, (-H));
signal *= weight;
result += signal;
weight = (signal * gain);
weight = Mathf::Clamp01(weight);
if weight <= 0.001f32 {
break 'l1;
}
i += 1;
}
}
return (Mathf::Clamp(result, 0f32, 5f32) / 5f32);

unreachable!()
}
/// NoiseUtils.cs:133
pub unsafe fn ridgedMultifractal(x: f32, z: f32, noiseSeed: WorldSeed, H: f32, lacunarity: f32, octaves: i32, offset: f32, gain: f32) -> f32 {
let mut frequency: f32 = 1f32;
let mut result: f32 = 0f32;
let mut weight: f32 = 1f32;
{
let mut i: i32 = 0i32;
'l1: while i < octaves {
{
let mut octaveSeed: WorldSeed = WorldSeed::new((noiseSeed.x + ((i as f32) * 100.7f32)), (noiseSeed.y + ((i as f32) * 73.3f32)));
let mut signal: f32 = NoiseUtils::valueNoise((x * frequency), (z * frequency), octaveSeed);
signal = (offset - Mathf::Abs(((signal * 2f32) - 1f32)));
signal *= signal;
signal *= weight;
result += signal * Mathf::Pow(frequency, (-H));
weight = Mathf::Clamp01((signal * gain));
frequency *= lacunarity;
if weight <= 0.001f32 {
break 'l1;
}
}
i += 1;
}
}
return Mathf::Clamp01(result);

unreachable!()
}
}
/// NoiseUtils.cs:161
pub struct NoiseUtils_PRNG {
pub state: F<u32>,
}
impl Body for NoiseUtils_PRNG {
fn mark(&self, r: &mut Region) { }
}
impl NoiseUtils_PRNG {
pub unsafe fn make() -> Ref<NoiseUtils_PRNG> {
let __o: Ref<NoiseUtils_PRNG> = Ref::new(zero());
__o
}
}

impl NoiseUtils_PRNG {
/// NoiseUtils.cs:165
#[inline]
pub unsafe fn new(seed: f32) -> Ref<NoiseUtils_PRNG> {
let __made: Ref<NoiseUtils_PRNG> = NoiseUtils_PRNG::make();
let this: &NoiseUtils_PRNG = &*__made;
(*this.state.p()) = NoiseUtils_PRNG::FloatToUInt(seed);
__made
}
/// NoiseUtils.cs:174
#[inline]
pub unsafe fn FloatToUInt(f: f32) -> u32 {
if f.is_nan() || f.is_infinite() {
return 0u32;
}
let mut d: f64 = (f as f64).trunc();
if (d >= (-9.223372036854776E+18f64)) && (d <= 9.223372036854776E+18f64) {
return (m::f64_i64(d) as u32);
}
return 0u32;

unreachable!()
}
/// NoiseUtils.cs:182
#[inline]
pub unsafe fn Next(this: &NoiseUtils_PRNG) -> f32 {
{
(*this.state.p()) = ((*this.state.p()) + 1831565813u32);
let mut z: u32 = { (*this.state.p()) += 1831565813u32; (*this.state.p()) };
z = ((z ^ (z >> 15i32)) * (z | 1u32));
z ^= z + ((z ^ (z >> 7i32)) * (z | 61u32));
return ((((z ^ (z >> 14i32)) >> 0i32) as f32) / 4.2949673E+09f32);
}

unreachable!()
}
}
