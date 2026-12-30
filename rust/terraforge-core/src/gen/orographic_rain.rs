//! Logic/OrographicRain.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// OrographicRain.cs:25
pub struct OrographicRain {}

/// OrographicRain.cs:27
pub static OrographicRain_On: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("pluie")) });
/// OrographicRain.cs:33
pub static OrographicRain_Showers: F<f32> = F::new(0.8487f32);
/// OrographicRain.cs:33
pub static OrographicRain_Lift: F<f32> = F::new(18.08f32);
/// OrographicRain.cs:33
pub static OrographicRain_VapourScale: F<f32> = F::new(3303f32);
/// OrographicRain.cs:33
pub static OrographicRain_Inversion: F<f32> = F::new(1317f32);
/// OrographicRain.cs:33
pub static OrographicRain_InvCut: F<f32> = F::new(0f32);
/// OrographicRain.cs:33
pub static OrographicRain_Dry: F<f32> = F::new(0.009933f32);
/// OrographicRain.cs:34
pub static OrographicRain_SeaRefill: F<f32> = F::new(25f32);
/// OrographicRain.cs:34
pub static OrographicRain_Drift: F<f32> = F::new(13.11f32);
/// OrographicRain.cs:34
pub static OrographicRain_Smooth: F<f32> = F::new(5295f32);
/// OrographicRain.cs:34
pub static OrographicRain_Shadow: F<f32> = F::new(0.08009f32);
/// OrographicRain.cs:34
pub static OrographicRain_ShadowSlope: F<f32> = F::new(0.01935f32);
impl OrographicRain {
/// OrographicRain.cs:37
pub unsafe fn Compute(h: &Arr<f32>, own: &Arr<bool>, n: i32, cell: f64, parallelism: i32) -> Arr<f32> {
let mut hs: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut c: i32 = 0i32;
'l1: while c < hs.Length() {
(*hs.at(c)) = m::maxf((*(*h).at(c)), 0f32);
c += 1;
}
}
let mut sigma: f64 = m::maxd(0.5f64, ((((*OrographicRain_Smooth.p()) as f64) / cell) / 2f64));
let mut rad: i32 = m::maxi(1i32, m::f64_i32(((((1f64 + ((4f64 * sigma) * sigma)).sqrt() - 1f64) / 2f64).round_ties_even())));
{
let mut pass: i32 = 0i32;
'l2: while pass < 3i32 {
hs = OrographicRain::BoxBlur(&hs, n, rad, parallelism);
pass += 1;
}
}
let mut tx: f32 = (-0.93f32);
let mut tz: f32 = (-0.37f32);
let mut tl: f32 = ((tx * tx) + (tz * tz)).sqrt();
tx /= tl;
tz /= tl;
let mut climb: Arr<f32> = Arr::<f32>::new((n * n));
let mut inv2: f32 = ((1f64 / (2f64 * cell)) as f32);
{
let mut j: i32 = 0i32;
'l3: while j < n {
{
{
let mut i: i32 = 0i32;
'l4: while i < n {
{
let mut il: i32 = m::maxi((i - 1i32), 0i32);
let mut ir: i32 = m::mini((i + 1i32), (n - 1i32));
let mut jd: i32 = m::maxi((j - 1i32), 0i32);
let mut ju: i32 = m::mini((j + 1i32), (n - 1i32));
let mut gx: f32 = ((((*hs.at(((j * n) + ir))) - (*hs.at(((j * n) + il)))) * inv2) * (2f32 / (m::maxi(1i32, (ir - il)) as f32)));
let mut gz: f32 = ((((*hs.at(((ju * n) + i))) - (*hs.at(((jd * n) + i)))) * inv2) * (2f32 / (m::maxi(1i32, (ju - jd)) as f32)));
(*climb.at(((j * n) + i))) = ((tx * gx) + (tz * gz));
}
i += 1;
}
}
}
j += 1;
}
}
let mut rain: Arr<f32> = Arr::<f32>::new((n * n));
let mut alongX: bool = (m::absf(tx) >= m::absf(tz));
let mut main: f32 = (if alongX { tx } else { tz });
let mut side: f32 = (if alongX { tz } else { tx });
let mut r: f32 = (side / m::absf(main));
let mut dl: f32 = (((cell * (1f64 + ((r * r) as f64)).sqrt()) / 1000f64) as f32);
let mut aDrift: f32 = m::minf(1f32, (dl / (*OrographicRain_Drift.p())));
let mut aSea: f32 = m::minf(1f32, (dl / (*OrographicRain_SeaRefill.p())));
let mut qPrev: Arr<f32> = Arr::<f32>::new(n);
let mut fPrev: Arr<f32> = Arr::<f32>::new(n);
let mut q: Arr<f32> = Arr::<f32>::new(n);
let mut f: Arr<f32> = Arr::<f32>::new(n);
(qPrev.clone()).Fill(1f32);
let mut start: i32 = (if main > 0f32 { 0i32 } else { (n - 1i32) });
let mut stepK: i32 = (if main > 0f32 { 1i32 } else { (-1i32) });
{
let mut k: i32 = 0i32;
let mut a: i32 = start;
'l5: while k < n {
{
{
let mut b: i32 = 0i32;
'l6: while b < n {
{
let mut qUp: f32 = zero::<f32>();
let mut fUp: f32 = zero::<f32>();
if k == 0i32 {
qUp = 1f32;
fUp = 0f32;
} else {
let mut src: f32 = ((b as f32) - r);
let mut b0: i32 = m::f32_i32((src.floor()));
let mut t: f32 = (src - (b0 as f32));
qUp = OrographicRain::Lerp(OrographicRain::Get(&qPrev, b0, n, 1f32), OrographicRain::Get(&qPrev, (b0 + 1i32), n, 1f32), t);
fUp = OrographicRain::Lerp(OrographicRain::Get(&fPrev, b0, n, 0f32), OrographicRain::Get(&fPrev, (b0 + 1i32), n, 0f32), t);
}
let mut c: i32 = (if alongX { ((b * n) + a) } else { ((a * n) + b) });
let mut z: f32 = (*hs.at(c));
let mut s_: f32 = (*climb.at(c));
let mut sea: bool = ((*(*h).at(c)) <= 0f32);
let mut vap: f32 = (m::expf(((-z) / (*OrographicRain_VapourScale.p()))) * (1f32 - ((*OrographicRain_InvCut.p()) * OrographicRain::SmoothStep(((*OrographicRain_Inversion.p()) - 300f32), ((*OrographicRain_Inversion.p()) + 900f32), z))));
let mut cond: f32 = (if sea { 0f32 } else { (((qUp * (*OrographicRain_Lift.p())) * m::maxf(s_, 0f32)) * vap) });
let mut shadow: f32 = (1f32 - ((*OrographicRain_Shadow.p()) * OrographicRain::SmoothStep(0f32, (*OrographicRain_ShadowSlope.p()), (-s_))));
let mut show: f32 = (((qUp * (*OrographicRain_Showers.p())) * shadow) * (1f32 - (0.5f32 * OrographicRain::SmoothStep((*OrographicRain_Inversion.p()), ((*OrographicRain_Inversion.p()) + 1500f32), z))));
let mut fall: f32 = (fUp + ((cond - fUp) * aDrift));
(*rain.at(c)) = (show + fall);
let mut qn: f32 = m::maxf((qUp * (1f32 - m::minf(0.95f32, (((*OrographicRain_Dry.p()) * (cond + show)) * dl)))), 0.02f32);
(*q.at(b)) = (if sea { (qUp + ((1f32 - qUp) * aSea)) } else { qn });
(*f.at(b)) = fall;
}
b += 1;
}
}
let __t7 = (q.clone(), qPrev.clone()); qPrev = __t7.0.clone(); q = __t7.1.clone(); 
let __t8 = (f.clone(), fPrev.clone()); fPrev = __t8.0.clone(); f = __t8.1.clone(); 
}
k += 1;
a += stepK;
}
}
let mut sum: f64 = 0f64;
let mut cnt: i64 = 0i64;
{
let mut c: i32 = 0i32;
'l9: while c < rain.Length() {
if (*(*own).at(c)) && ((*(*h).at(c)) > 0f32) {
sum += (*rain.at(c)) as f64;
cnt += 1;
}
c += 1;
}
}
let mut mean: f32 = (if cnt > 0i64 { ((sum / (cnt as f64)) as f32) } else { 1f32 });
if mean <= 1E-09f32 {
mean = 1f32;
}
{
let mut c: i32 = 0i32;
'l10: while c < rain.Length() {
(*rain.at(c)) /= mean;
c += 1;
}
}
return rain;

unreachable!()
}
/// OrographicRain.cs:127
#[inline]
pub unsafe fn Get(a: &Arr<f32>, k: i32, n: i32, outside: f32) -> f32 {
(if (k < 0i32) || (k >= n) { outside } else { (*(*a).at(k)) })
}
/// OrographicRain.cs:129
#[inline]
pub unsafe fn Lerp(a: f32, b: f32, t: f32) -> f32 {
(a + ((b - a) * t))
}
/// OrographicRain.cs:131
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// OrographicRain.cs:137
pub unsafe fn BoxBlur(src: &Arr<f32>, n: i32, rad: i32, parallelism: i32) -> Arr<f32> {
let mut tmp: Arr<f32> = Arr::<f32>::new((*src).Length());
let mut dst: Arr<f32> = Arr::<f32>::new((*src).Length());
let mut po: i32 = m::maxi(1i32, parallelism);
parallel_for(0i32, n, (po.clone()), |j: i32| { let mut s_: f64 = 0f64;
let mut c: i32 = 0i32;
{
let mut d: i32 = 0i32;
'l1: while (d <= rad) && (d < n) {
s_ += (*(*src).at(((j * n) + d))) as f64;
c += 1;
d += 1;
}
}
{
let mut i: i32 = 0i32;
'l2: while i < n {
{
(*tmp.at(((j * n) + i))) = ((s_ / (c as f64)) as f32);
let mut add: i32 = ((i + rad) + 1i32);
let mut rem: i32 = (i - rad);
if add < n {
s_ += (*(*src).at(((j * n) + add))) as f64;
c += 1;
}
if rem >= 0i32 {
s_ -= (*(*src).at(((j * n) + rem))) as f64;
c -= 1;
}
}
i += 1;
}
}
 });
parallel_for(0i32, n, (po.clone()), |i: i32| { let mut s_: f64 = 0f64;
let mut c: i32 = 0i32;
{
let mut d: i32 = 0i32;
'l3: while (d <= rad) && (d < n) {
s_ += (*tmp.at(((d * n) + i))) as f64;
c += 1;
d += 1;
}
}
{
let mut j: i32 = 0i32;
'l4: while j < n {
{
(*dst.at(((j * n) + i))) = ((s_ / (c as f64)) as f32);
let mut add: i32 = ((j + rad) + 1i32);
let mut rem: i32 = (j - rad);
if add < n {
s_ += (*tmp.at(((add * n) + i))) as f64;
c += 1;
}
if rem >= 0i32 {
s_ -= (*tmp.at(((rem * n) + i))) as f64;
c -= 1;
}
}
j += 1;
}
}
 });
return dst;

unreachable!()
}
}
