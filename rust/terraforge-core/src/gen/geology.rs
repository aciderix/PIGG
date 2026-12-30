//! Logic/Geology.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// Geology.cs:17
pub struct Geology {
pub Cx: F<f64>,
pub Cz: F<f64>,
pub Radius: F<f64>,
pub BandK: F<f32>,
pub Dykes: F<List<Ref<Geology_Line>>>,
pub Faults: F<List<Ref<Geology_Line>>>,
pub _seed: F<u32>,
}
impl Body for Geology {
fn mark(&self, r: &mut Region) { self.Dykes.mark(r); self.Faults.mark(r); }
}
impl Geology {
pub unsafe fn make() -> Ref<Geology> {
let __o: Ref<Geology> = Ref::new(zero());
*__o.Dykes.p() = ListV::<Ref<Geology_Line>>::new();
*__o.Faults.p() = ListV::<Ref<Geology_Line>>::new();
__o
}
}

/// Geology.cs:27
pub struct Geology_Line {
pub X0: F<f64>,
pub Z0: F<f64>,
pub Dx: F<f64>,
pub Dz: F<f64>,
pub R0: F<f64>,
pub R1: F<f64>,
pub Half: F<f32>,
}
impl Body for Geology_Line {
fn mark(&self, r: &mut Region) { }
}
impl Geology_Line {
pub unsafe fn make() -> Ref<Geology_Line> {
let __o: Ref<Geology_Line> = Ref::new(zero());
__o
}
}

/// Geology.cs:34
pub static Geology_Cache: Lazy<WeakTable<Ref<IslandHydrology>, Ref<Geology>>> = Lazy::new(|| unsafe { WeakTableV::<Ref<IslandHydrology>, Ref<Geology>>::new() });
impl Geology {
/// Geology.cs:36
#[inline]
pub unsafe fn Get(hy: &Ref<IslandHydrology>) -> Ref<Geology> {
if (((*hy).is_null())) || (((*(*hy).Height.p()).is_null())) {
return zero::<Ref<Geology>>();
}
return (*Geology_Cache.p()).GetValue(hy, |__0: &Ref<IslandHydrology>| Geology::Build(__0));

unreachable!()
}
/// Geology.cs:42
pub unsafe fn Build(hy: &Ref<IslandHydrology>) -> Ref<Geology> {
let mut n: i32 = (*(*hy).N.p());
let mut g: Ref<Geology> = Geology::make();
let mut best: f32 = f32::MIN;
let mut bc: i32 = 0i32;
{
let mut c: i32 = 0i32;
'l1: while c < (n * n) {
if (*(*(*hy).Height.p()).at(c)) > best {
best = (*(*(*hy).Height.p()).at(c));
bc = c;
}
c += 1;
}
}
(*g.Cx.p()) = ((*(*hy).X0.p()) + ((((bc % n) as f64) + 0.5f64) * (*(*hy).Cell.p())));
(*g.Cz.p()) = ((*(*hy).Z0.p()) + ((((bc / n) as f64) + 0.5f64) * (*(*hy).Cell.p())));
let mut rmax: f64 = 0f64;
{
let mut c: i32 = 0i32;
'l2: while c < (n * n) {
'c2: {
if (*(*(*hy).Height.p()).at(c)) <= 0f32 {
break 'c2;
}
let mut x: f64 = (((*(*hy).X0.p()) + ((((c % n) as f64) + 0.5f64) * (*(*hy).Cell.p()))) - (*g.Cx.p()));
let mut z: f64 = (((*(*hy).Z0.p()) + ((((c / n) as f64) + 0.5f64) * (*(*hy).Cell.p()))) - (*g.Cz.p()));
rmax = m::maxd(rmax, (((x * x) + (z * z)).sqrt()));
}
c += 1;
}
}
(*g.Radius.p()) = m::maxd(2000f64, rmax);
(*g._seed.p()) = Geology::Hash((m::f64_i32(((*(*hy).X0.p()).round_ties_even())) as u32), (m::f64_i32(((*(*hy).Z0.p()).round_ties_even())) as u32));
(*g.BandK.p()) = ((((*g.Radius.p()) * 0.75f64) / 350f64) as f32);
let mut rng: Random = RandomV::new((((*g._seed.p()) & 2147483647u32) as i32));
let mut rift: f64 = ((rng.NextDouble() * 3.141592653589793f64) * 2f64);
let mut dykes: i32 = (7i32 + rng.Next_2(0i32, 6i32));
{
let mut k: i32 = 0i32;
'l3: while k < dykes {
{
let mut a: f64 = (if rng.NextDouble() < 0.6f64 { ((rift + ((rng.NextDouble() - 0.5f64) * 0.9f64)) + (if rng.Next_1(2i32) == 0i32 { 0f64 } else { 3.141592653589793f64 })) } else { ((rng.NextDouble() * 3.141592653589793f64) * 2f64) });
(*g.Dykes.p()).Add(({ let mut __o4 = Geology_Line::make(); (*__o4.X0.p()) = (*g.Cx.p());(*__o4.Z0.p()) = (*g.Cz.p());(*__o4.Dx.p()) = m::cos(a);(*__o4.Dz.p()) = m::sin(a);(*__o4.R0.p()) = ((*g.Radius.p()) * (0.15f64 + (0.35f64 * rng.NextDouble())));(*__o4.R1.p()) = ((*g.Radius.p()) * (0.85f64 + (0.35f64 * rng.NextDouble())));(*__o4.Half.p()) = ((4f64 + (3.5f64 * rng.NextDouble())) as f32);__o4 }));
}
k += 1;
}
}
let mut faults: i32 = (2i32 + rng.Next_2(0i32, 3i32));
{
let mut k: i32 = 0i32;
'l5: while k < faults {
{
let mut a: f64 = (rng.NextDouble() * 3.141592653589793f64);
let mut off: f64 = ((rng.NextDouble() - 0.5f64) * (*g.Radius.p()));
(*g.Faults.p()).Add(({ let mut __o6 = Geology_Line::make(); (*__o6.X0.p()) = ((*g.Cx.p()) - (m::sin(a) * off));(*__o6.Z0.p()) = ((*g.Cz.p()) + (m::cos(a) * off));(*__o6.Dx.p()) = m::cos(a);(*__o6.Dz.p()) = m::sin(a);(*__o6.Half.p()) = ((12f64 + (10f64 * rng.NextDouble())) as f32);__o6 }));
}
k += 1;
}
}
return g;

unreachable!()
}
/// Geology.cs:102
pub unsafe fn Sample(this: &Geology, x: f64, z: f64, band: *mut f32, line: *mut f32, dyke: *mut f32) -> f32 {
(*dyke) = 0f32;
(*line) = 0f32;
let mut dx: f64 = (x - (*this.Cx.p()));
let mut dz: f64 = (z - (*this.Cz.p()));
let mut r: f64 = ((dx * dx) + (dz * dz)).sqrt();
let mut th: f64 = m::atan2(dz, dx);
let mut thw: f64 = ((th + (0.05f64 * ((TerrainSampler::ValueNoiseD((x / 900f64), (z / 900f64), ((*this._seed.p()) ^ 4660u32)) as f64) - 0.5f64))) + (0.015f64 * ((TerrainSampler::ValueNoiseD((x / 220f64), (z / 220f64), ((*this._seed.p()) ^ 17185u32)) as f64) - 0.5f64)));
let mut turn: f64 = ((thw / 6.283185307179586f64) + 1f64);
let mut p1: i32 = m::maxi(3i32, m::f64_i32(((6.283185307179586f64 * ((*this.BandK.p()) as f64)).round_ties_even())));
let mut p2: i32 = m::maxi(5i32, m::f64_i32((((6.283185307179586f64 * ((*this.BandK.p()) as f64)) * 2.7f64).round_ties_even())));
let mut f: f32 = ((Geology::Periodic((turn * (p1 as f64)), p1, ((*this._seed.p()) ^ 20817u32)) * 0.8f32) + (Geology::Periodic((turn * (p2 as f64)), p2, ((*this._seed.p()) ^ 29555u32)) * 0.2f32));
let mut soft: f32 = Geology::SmoothStep(0.44f32, 0.56f32, f);
(*band) = soft;
let mut weak: f32 = (0.18f32 + (0.64f32 * soft));
{
let __a1 = &(*this.Faults.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut fl: Ref<Geology_Line> = (*__x1).clone();
let mut px: f64 = (x - (*fl.X0.p()));
let mut pz: f64 = (z - (*fl.Z0.p()));
let mut d: f64 = m::absd(((px * (*fl.Dz.p())) - (pz * (*fl.Dx.p()))));
if d < ((*fl.Half.p()) as f64) {
let mut fw: f32 = (1f32 - Geology::SmoothStep(((*fl.Half.p()) * 0.5f32), (*fl.Half.p()), (d as f32)));
(*line) = m::maxf((*line), fw);
weak = m::maxf(weak, (0.7f32 + (0.3f32 * fw)));
}
}
}
{
let __a2 = &(*this.Dykes.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut dk: Ref<Geology_Line> = (*__x2).clone();
let mut px: f64 = (x - (*dk.X0.p()));
let mut pz: f64 = (z - (*dk.Z0.p()));
let mut along: f64 = ((px * (*dk.Dx.p())) + (pz * (*dk.Dz.p())));
if (along < (*dk.R0.p())) || (along > (*dk.R1.p())) {
continue 'l2;
}
let mut d: f64 = m::absd(((px * (*dk.Dz.p())) - (pz * (*dk.Dx.p()))));
if d > (((*dk.Half.p()) + 16f32) as f64) {
continue 'l2;
}
if d < ((*dk.Half.p()) as f64) {
(*dyke) = m::maxf((*dyke), (1f32 - Geology::SmoothStep(((*dk.Half.p()) * 0.6f32), (*dk.Half.p()), (d as f32))));
weak = m::minf(weak, (0.05f32 + (0.9f32 * (1f32 - (*dyke)))));
} else {
let mut cw: f32 = (1f32 - Geology::SmoothStep(((*dk.Half.p()) + 4f32), ((*dk.Half.p()) + 16f32), (d as f32)));
(*line) = m::maxf((*line), (cw * 0.8f32));
weak = m::maxf(weak, (0.92f32 * cw));
}
}
}
return weak;

unreachable!()
}
/// Geology.cs:149
#[inline]
pub unsafe fn Periodic(t: f64, period: i32, seed: u32) -> f32 {
let mut fl: f64 = t.floor();
let mut i0: i32 = ((((m::f64_i64(fl) % (period as i64)) + (period as i64)) % (period as i64)) as i32);
let mut i1: i32 = ((i0 + 1i32) % period);
let mut a: f32 = (((Geology::Hash((i0 as u32), seed) & 65535u32) as f32) / 65535f32);
let mut b: f32 = (((Geology::Hash((i1 as u32), seed) & 65535u32) as f32) / 65535f32);
let mut f: f32 = ((t - fl) as f32);
f = ((f * f) * (3f32 - (2f32 * f)));
return (a + ((b - a) * f));

unreachable!()
}
/// Geology.cs:159
#[inline]
pub unsafe fn Hash(a: u32, b: u32) -> u32 {
let mut h: u32 = ((a * 2654435761u32) ^ ((b + 2135587861u32) * 2246822519u32));
h ^= h >> 15i32;
h *= 739982445u32;
h ^= h >> 12i32;
h *= 695872825u32;
h ^= h >> 15i32;
return h;

unreachable!()
}
/// Geology.cs:166
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
}
