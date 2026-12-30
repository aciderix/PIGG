//! World/ForestClimate.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// ForestClimate.cs:19
pub struct ForestClimate {}

/// ForestClimate.cs:21
pub static ForestClimate_On: F<bool> = F::new(false);
/// ForestClimate.cs:22
pub static ForestClimate_N: F<i32> = F::new(0);
/// ForestClimate.cs:23
pub static ForestClimate_X0: F<f64> = F::new(0.0);
/// ForestClimate.cs:23
pub static ForestClimate_Z0: F<f64> = F::new(0.0);
/// ForestClimate.cs:23
pub static ForestClimate_Cell: F<f64> = F::new(0.0);
/// ForestClimate.cs:24
pub static ForestClimate_Wet: F<Arr<u8>> = F::new(Arr::NULL);
impl ForestClimate {
/// ForestClimate.cs:29
#[inline]
pub unsafe fn At(x: f64, z: f64) -> f32 {
let mut w: Arr<u8> = (*ForestClimate_Wet.p()).clone();
if (!(*ForestClimate_On.p())) || ((w.is_null())) {
return 0.5f32;
}
let mut fx: f64 = (((x - (*ForestClimate_X0.p())) / (*ForestClimate_Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*ForestClimate_Z0.p())) / (*ForestClimate_Cell.p())) - 0.5f64);
if (((fx < (-0.5f64)) || (fz < (-0.5f64))) || (fx > (((*ForestClimate_N.p()) as f64) - 0.5f64))) || (fz > (((*ForestClimate_N.p()) as f64) - 0.5f64)) {
return 0.5f32;
}
fx = m::clampd(fx, 0f64, (((*ForestClimate_N.p()) as f64) - 1.0001f64));
fz = m::clampd(fz, 0f64, (((*ForestClimate_N.p()) as f64) - 1.0001f64));
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
#[inline]
unsafe fn V(w: &Arr<u8>, a: i32, b: i32) -> f32 {
(((*(*w).at(((b * (*ForestClimate_N.p())) + a))) as f32) / 255f32)
}
let mut u: f32 = (V(&w, i, j) + ((V(&w, (i + 1i32), j) - V(&w, i, j)) * tx));
let mut v: f32 = (V(&w, i, (j + 1i32)) + ((V(&w, (i + 1i32), (j + 1i32)) - V(&w, i, (j + 1i32))) * tx));
return (u + ((v - u) * tz));

unreachable!()
}
/// ForestClimate.cs:48
#[inline]
pub unsafe fn Density(wet: f32) -> f32 {
(0.85f32 + (0.3f32 * wet))
}
/// ForestClimate.cs:88
#[inline]
pub unsafe fn Take(x0: f64, z0: f64, cell: f64, n: i32, wet: &Arr<u8>) {
(*ForestClimate_N.p()) = n;
(*ForestClimate_Cell.p()) = cell;
(*ForestClimate_X0.p()) = x0;
(*ForestClimate_Z0.p()) = z0;
ForestClimate_Wet.put((*wet).clone());
false;
}
/// ForestClimate.cs:95
pub unsafe fn Work(hy: &Ref<IslandHydrology>) -> Arr<u8> {
let mut n: i32 = (*(*hy).N.p());
let mut own: Arr<bool> = Arr::<bool>::new((n * n));
{
let mut c: i32 = 0i32;
'l1: while c < own.Length() {
(*own.at(c)) = ((*(*(*hy).Height.p()).at(c)) > 0.5f32);
c += 1;
}
}
let mut rain: Arr<f32> = OrographicRain::Compute(&((*(*hy).Height.p()).clone()), &own, n, (*(*hy).Cell.p()), m::maxi(1i32, (terraforge_rt::par::ProcessorCount() - 1i32)));
let mut k: i32 = 4i32;
let mut m_: i32 = (n / k);
let mut wet: Arr<u8> = Arr::<u8>::new((m_ * m_));
{
let mut j: i32 = 0i32;
'l2: while j < m_ {
{
{
let mut i: i32 = 0i32;
'l3: while i < m_ {
{
let mut sum: f64 = 0f64;
let mut cnt: i32 = 0i32;
{
let mut b: i32 = 0i32;
'l4: while b < k {
{
{
let mut a: i32 = 0i32;
'l5: while a < k {
{
let mut c: i32 = (((((j * k) + b) * n) + (i * k)) + a);
if (*own.at(c)) {
sum += (*rain.at(c)) as f64;
cnt += 1;
}
}
a += 1;
}
}
}
b += 1;
}
}
let mut r: f64 = (if cnt > 0i32 { (sum / (cnt as f64)) } else { 1f64 });
(*wet.at(((j * m_) + i))) = (m::f64_i32(m::clampd(((((r - 0.6f64) / 0.8f64) * 255f64).round_ties_even()), 0f64, 255f64)) as u8);
}
i += 1;
}
}
}
j += 1;
}
}
{
let mut pass: i32 = 0i32;
'l6: while pass < 2i32 {
{
{
let mut j: i32 = 0i32;
'l7: while j < m_ {
{
{
let mut i: i32 = 0i32;
'l8: while i < m_ {
'c8: {
let mut land: bool = false;
{
let mut b: i32 = 0i32;
'l9: while (b < k) && (!land) {
{
{
let mut a: i32 = 0i32;
'l10: while (a < k) && (!land) {
land = (*own.at((((((j * k) + b) * n) + (i * k)) + a)));
a += 1;
}
}
}
b += 1;
}
}
if land {
break 'c8;
}
let mut s_: i32 = 0i32;
let mut c2: i32 = 0i32;
{
let mut dj: i32 = (-1i32);
'l11: while dj <= 1i32 {
{
{
let mut di: i32 = (-1i32);
'l12: while di <= 1i32 {
'c12: {
let mut ii: i32 = (i + di);
let mut jj: i32 = (j + dj);
if ((((ii < 0i32) || (jj < 0i32)) || (ii >= m_)) || (jj >= m_)) || ((di == 0i32) && (dj == 0i32)) {
break 'c12;
}
s_ += (*wet.at(((jj * m_) + ii))) as i32;
c2 += 1;
}
di += 1;
}
}
}
dj += 1;
}
}
if c2 > 0i32 {
(*wet.at(((j * m_) + i))) = ((s_ / c2) as u8);
}
}
i += 1;
}
}
}
j += 1;
}
}
}
pass += 1;
}
}
let mut landWet: List<u8> = ListV::<u8>::new();
{
let mut j: i32 = 0i32;
'l13: while j < m_ {
{
{
let mut i: i32 = 0i32;
'l14: while i < m_ {
if (*own.at((((((j * k) + (k / 2i32)) * n) + (i * k)) + (k / 2i32)))) {
landWet.Add((*wet.at(((j * m_) + i))));
}
i += 1;
}
}
}
j += 1;
}
}
let mut lw: Arr<u8> = landWet.ToArray();
terraforge_rt::par::print(({ let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("[climat] pluie de l'Île Mère ("); Fmt::fmt_(&m_, "", &mut __s); __s.push_str("x"); Fmt::fmt_(&m_, "", &mut __s); __s.push_str(" à "); Fmt::fmt_(&((*(*hy).Cell.p()) * (k as f64)), "0", &mut __s); __s.push_str(" m) : humidité des terres p10/50/90 "); Fmt::fmt_(&ForestClimate::Pct(&lw, 0.1f64), "", &mut __s); __s.push_str("/"); Fmt::fmt_(&ForestClimate::Pct(&lw, 0.5f64), "", &mut __s); __s.push_str("/"); Fmt::fmt_(&ForestClimate::Pct(&lw, 0.9f64), "", &mut __s); __s.push_str(" sur 255 ");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("(pluie x "); Fmt::fmt_(&(0.6f64 + ((0.8f64 * (ForestClimate::Pct(&lw, 0.1f64) as f64)) / 255f64)), "0.00", &mut __s); __s.push_str(" / "); Fmt::fmt_(&(0.6f64 + ((0.8f64 * (ForestClimate::Pct(&lw, 0.5f64) as f64)) / 255f64)), "0.00", &mut __s); __s.push_str(" / "); Fmt::fmt_(&(0.6f64 + ((0.8f64 * (ForestClimate::Pct(&lw, 0.9f64) as f64)) / 255f64)), "0.00", &mut __s); __s.push_str(" la moyenne de l'île)");  Str::new(&__s) }), "", &mut __s); Str::new(&__s) }).or_empty(), false);
return wet;

unreachable!()
}
/// ForestClimate.cs:148
#[inline]
pub unsafe fn Pct(a: &Arr<u8>, q: f64) -> i32 {
if (*a).Length() == 0i32 {
return 0i32;
}
let mut c: Arr<u8> = (*a).Clone_();
terraforge_rt::sort::sort((c.clone()).slice_mut());
return ((*c.at(m::f64_i32((q * ((c.Length() - 1i32) as f64))))) as i32);

unreachable!()
}
}
