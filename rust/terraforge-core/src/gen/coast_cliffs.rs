//! Logic/CoastCliffs.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// CoastCliffs.cs:19
pub struct CoastCliffs {}

/// CoastCliffs.cs:22
pub struct CoastCliffs_Field {
pub N: F<i32>,
pub X0: F<f64>,
pub Z0: F<f64>,
pub Cell: F<f64>,
pub D: F<Arr<f32>>,
pub R: F<Arr<f32>>,
pub Plunge: F<Arr<f32>>,
pub Expo: F<Arr<f32>>,
pub Open: F<Arr<f32>>,
pub Reef: F<Arr<f32>>,
pub Mouth: F<Arr<f32>>,
pub Rise: F<Arr<f32>>,
pub Coast: F<Arr<bool>>,
pub Bowls: F<List<Ref<CoastCliffs_Bowl>>>,
pub OnRelief: F<bool>,
pub Stats: F<Str>,
}
impl Body for CoastCliffs_Field {
fn mark(&self, r: &mut Region) { self.D.mark(r); self.R.mark(r); self.Plunge.mark(r); self.Expo.mark(r); self.Open.mark(r); self.Reef.mark(r); self.Mouth.mark(r); self.Rise.mark(r); self.Coast.mark(r); self.Bowls.mark(r); self.Stats.mark(r); }
}
impl CoastCliffs_Field {
pub unsafe fn make() -> Ref<CoastCliffs_Field> {
let __o: Ref<CoastCliffs_Field> = Ref::new(zero());
*__o.Bowls.p() = ListV::<Ref<CoastCliffs_Bowl>>::new();
*__o.Stats.p() = s!("");
__o
}
}

impl CoastCliffs_Field {
/// CoastCliffs.cs:36
#[inline]
pub unsafe fn Sample(this: &CoastCliffs_Field, x: f64, z: f64, d: *mut f32, r: *mut f32, plunge: *mut f32) -> bool {
(*d) = { let __v1 = { let __v2 = 0f32; (*plunge) = __v2; __v2 }; (*r) = __v1; __v1 };
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
if (((fx < 0f64) || (fz < 0f64)) || (fx >= (((*this.N.p()) - 1i32) as f64))) || (fz >= (((*this.N.p()) - 1i32) as f64)) {
return false;
}
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut c: i32 = ((j * (*this.N.p())) + i);
#[inline]
unsafe fn Bl(c: i32, tx: f32, tz: f32, this: &CoastCliffs_Field, a: &Arr<f32>) -> f32 {
(((((*(*a).at(c)) * (1f32 - tx)) + ((*(*a).at((c + 1i32))) * tx)) * (1f32 - tz)) + ((((*(*a).at((c + (*this.N.p())))) * (1f32 - tx)) + ((*(*a).at(((c + (*this.N.p())) + 1i32))) * tx)) * tz))
}
(*d) = Bl(c, tx, tz, this, &(*this.D.p()));
(*r) = Bl(c, tx, tz, this, &(*this.R.p()));
(*plunge) = Bl(c, tx, tz, this, &(*this.Plunge.p()));
return true;

unreachable!()
}
}
/// CoastCliffs.cs:56
pub struct CoastCliffs_Bowl {
pub X: F<f64>,
pub Z: F<f64>,
pub Radius: F<f32>,
pub SeaX: F<f64>,
pub SeaZ: F<f64>,
pub ChannelLength: F<f32>,
pub ChannelHalf: F<f32>,
pub EdgeDepth: F<f32>,
pub Floor: F<f32>,
pub Rim: F<f32>,
pub Deep: F<bool>,
pub Lobes: F<Arr<(f32, f32, f32)>>,
pub Extent: F<f32>,
}
impl Body for CoastCliffs_Bowl {
fn mark(&self, r: &mut Region) { self.Lobes.mark(r); }
}
impl CoastCliffs_Bowl {
pub unsafe fn make() -> Ref<CoastCliffs_Bowl> {
let __o: Ref<CoastCliffs_Bowl> = Ref::new(zero());
__o
}
}

/// CoastCliffs.cs:73
pub static CoastCliffs_Fields: Lazy<WeakTable<Ref<IslandHydrology>, LazyObj<Ref<CoastCliffs_Field>>>> = Lazy::new(|| unsafe { WeakTableV::<Ref<IslandHydrology>, LazyObj<Ref<CoastCliffs_Field>>>::new() });
impl CoastCliffs {
/// CoastCliffs.cs:75
#[inline]
pub unsafe fn Get(hy: &Ref<IslandHydrology>) -> Ref<CoastCliffs_Field> {
if ((((*hy).is_null())) || (!(*(*hy).HasFeatures.p()))) || (((*(*hy).Height.p()).is_null())) {
return zero::<Ref<CoastCliffs_Field>>();
}
return ((*CoastCliffs_Fields.p()).GetValue(hy, |h: &Ref<IslandHydrology>| -> LazyObj<Ref<CoastCliffs_Field>> { return LazyV::new({ let h = (*h).clone(); move || -> Ref<CoastCliffs_Field> { CoastCliffs::Build(&h)
 } });

unreachable!()
 })).Value();

unreachable!()
}
/// CoastCliffs.cs:86
pub unsafe fn Build(hy: &Ref<IslandHydrology>) -> Ref<CoastCliffs_Field> {
let mut watch: Stopwatch = StopwatchV::StartNew();
let mut n: i32 = (*(*hy).N.p());
let mut cell: f32 = ((*(*hy).Cell.p()) as f32);
let mut H: Arr<f32> = (*(*hy).Height.p()).clone();
let mut lake: Arr<u16> = (*(*hy).Lake.p()).clone();
#[inline]
unsafe fn Sea(H: &Arr<f32>, lake: &Arr<u16>, c: i32) -> bool {
(((*(*H).at(c)) <= 0f32) && ((((*lake).is_null())) || (((*(*lake).at(c)) as i32) == 0i32)))
}
let mut f: Ref<CoastCliffs_Field> = { let mut __o1 = CoastCliffs_Field::make(); (*__o1.N.p()) = n;(*__o1.X0.p()) = (*(*hy).X0.p());(*__o1.Z0.p()) = (*(*hy).Z0.p());(*__o1.Cell.p()) = (*(*hy).Cell.p());(*__o1.D.p()) = Arr::<f32>::new((n * n));(*__o1.R.p()) = Arr::<f32>::new((n * n));(*__o1.Plunge.p()) = Arr::<f32>::new((n * n));(*__o1.Expo.p()) = Arr::<f32>::new((n * n));(*__o1.Open.p()) = Arr::<f32>::new((n * n));(*__o1.Reef.p()) = Arr::<f32>::new((n * n));(*__o1.Mouth.p()) = Arr::<f32>::new((n * n));(*__o1.Rise.p()) = Arr::<f32>::new((n * n));(*__o1.Coast.p()) = Arr::<bool>::new((n * n));__o1 };
let mut toSea: Arr<f32> = CoastCliffs::Chamfer(n, cell, &({ let H = H.clone(); let lake = lake.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |__0: i32| Sea(&H, &lake, __0))) }), (&mut zero::<Arr<i32>>() as *mut _));
let mut toLand: Arr<f32> = CoastCliffs::Chamfer(n, cell, &({ let H = H.clone(); let lake = lake.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |c: i32| -> bool { (!Sea(&H, &lake, c))
 })) }), (&mut zero::<Arr<i32>>() as *mut _));
let mut toDeep: Arr<f32> = CoastCliffs::Chamfer(n, cell, &({ let H = H.clone(); let lake = lake.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |c: i32| -> bool { (((*H.at(c)) < (-25f32)) && (((lake.is_null())) || (((*lake.at(c)) as i32) == 0i32)))
 })) }), (&mut zero::<Arr<i32>>() as *mut _));
{
let mut c: i32 = 0i32;
'l2: while c < (n * n) {
{
{ let __a3 = &(*f.D.p()); let __a3i = c; let __a3v = (if Sea(&H, &lake, c) { (-((*toLand.at(c)) - (cell * 0.5f32))) } else { ((*toSea.at(c)) - (cell * 0.5f32)) }); *__a3.at(__a3i) = __a3v; }
}
c += 1;
}
}
let mut mouths: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a4 = &(*(*hy).Rivers.p());
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut r: Ref<RiverLine> = (*__x4).clone();
if ((!(*r.ToSea.p())) || (*r.Still.p())) || (RiverLine::get_Count(&*r) < 2i32) {
continue 'l4;
}
mouths.Add(((*(*r.X.p()).at((RiverLine::get_Count(&*r) - 1i32))), (*(*r.Z.p()).at((RiverLine::get_Count(&*r) - 1i32)))));
}
}
let mut K: i32 = 16i32;
let mut weight: Arr<f32> = Arr::<f32>::new(16i32);
let mut dirX: Arr<f32> = Arr::<f32>::new(16i32);
let mut dirZ: Arr<f32> = Arr::<f32>::new(16i32);
let mut wsum: f32 = 0f32;
{
let mut k: i32 = 0i32;
'l5: while k < 16i32 {
{
let mut a: f32 = ((((k as f32) * 3.1415927f32) * 2f32) / 16f32);
(*dirX.at(k)) = m::cosf(a);
(*dirZ.at(k)) = m::sinf(a);
let mut m_: f32 = m::maxf(0f32, (((*dirX.at(k)) * 0.93f32) + ((*dirZ.at(k)) * 0.37f32)));
let mut s_: f32 = m::maxf(0f32, (((*dirX.at(k)) * (-0.35f32)) + ((*dirZ.at(k)) * (-0.94f32))));
(*weight.at(k)) = ((0.12f32 + (m_ * m_)) + ((0.6f32 * s_) * s_));
wsum += (*weight.at(k));
}
k += 1;
}
}
let mut r0: Arr<f32> = Arr::<f32>::new((n * n));
let mut onRelief: bool = (!(({ let __q6 = TerrainSampler::GetCellIsland((*(*hy).Gx.p()), (*(*hy).Gz.p())); if !__q6.is_null() { (*__q6.Relief.p()).clone() } else { zero::<Ref<SkeletonRelief>>() } }).is_null()));
(*f.OnRelief.p()) = onRelief;
let mut geo: Ref<Geology> = (if (*GenExperiments_Geo.p()) { Geology::Get(hy) } else { zero::<Ref<Geology>>() });
#[inline]
unsafe fn geoBand(geo: &Ref<Geology>, gx: f64, gz: f64) -> f32 {
let mut band: f32 = zero::<f32>();
Geology::Sample(&*(*geo), gx, gz, (&raw const band).cast_mut(), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
return band;

unreachable!()
}
let mut coastCells: i32 = 0i32;
let mut cliffCells: i32 = 0i32;
let mut reefCells: i32 = 0i32;
{
let mut j: i32 = 1i32;
'l7: while j < (n - 1i32) {
{
{
let mut i: i32 = 1i32;
'l8: while i < (n - 1i32) {
'c8: {
let mut c: i32 = ((j * n) + i);
if Sea(&H, &lake, c) || ((*toSea.at(c)) > (cell * 1.6f32)) {
break 'c8;
}
(*(*f.Coast.p()).at(c)) = true;
coastCells += 1;
let mut e: f32 = 0f32;
let mut open: i32 = 0i32;
{
let mut k: i32 = 0i32;
'l9: while k < 16i32 {
{
let mut fetch: f32 = 0f32;
let mut left: bool = false;
{
let mut t: f32 = 1.5f32;
'l10: loop {
'c10: {
let mut ci: i32 = m::f32_i32((((i as f32) + ((*dirX.at(k)) * t)).round_ties_even()));
let mut cj: i32 = m::f32_i32((((j as f32) + ((*dirZ.at(k)) * t)).round_ties_even()));
if ((((ci < 0i32) || (cj < 0i32)) || (ci >= n)) || (cj >= n)) || ((t * cell) > 14000f32) {
fetch = 14000f32;
break 'l10;
}
let mut cc: i32 = ((cj * n) + ci);
if Sea(&H, &lake, cc) {
left = true;
break 'c10;
}
if left || (t > 3f32) {
fetch = (if left { (t * cell) } else { 0f32 });
break 'l10;
}
}
t += 1.5f32;
}
}
e += (*weight.at(k)) * (m::minf(fetch, 12000f32) / 12000f32).sqrt();
if fetch > 1500f32 {
open += 1;
}
}
k += 1;
}
}
e /= wsum;
let mut o: f32 = ((open as f32) / 16f32);
let mut shelf: f32 = (*toDeep.at(c));
let mut reef: f32 = CoastCliffs::SmoothStep(300f32, 900f32, shelf);
let mut cx: f64 = ((*f.X0.p()) + (((i as f64) + 0.5f64) * (cell as f64)));
let mut cz: f64 = ((*f.Z0.p()) + (((j as f64) + 0.5f64) * (cell as f64)));
let mut md: f64 = f64::MAX;
{
let __a11 = &mouths;
let mut __i11 = 0i32;
'l11: while __i11 < __a11.Count() {
let __x11 = __a11.at(__i11);
__i11 += 1;
let mut mx: f64 = (*__x11).0;
let mut mz: f64 = (*__x11).1;

md = m::mind(md, (((mx - cx) * (mx - cx)) + ((mz - cz) * (mz - cz))));
}
}
let mut mouth: f32 = (1f32 - CoastCliffs::SmoothStep(220f32, 520f32, ((md.sqrt()) as f32)));
let mut rise: f32 = 0f32;
let mut inland: f32 = 0f32;
let mut rr6: i32 = m::f32_i32(((650f32 / cell).ceil()));
{
let mut dj: i32 = (-rr6);
'l12: while dj <= rr6 {
{
{
let mut di: i32 = (-rr6);
'l13: while di <= rr6 {
'c13: {
let mut ii: i32 = (i + di);
let mut jj: i32 = (j + dj);
if ((((ii < 0i32) || (jj < 0i32)) || (ii >= n)) || (jj >= n)) || (((di * di) + (dj * dj)) > (rr6 * rr6)) {
break 'c13;
}
let mut cc: i32 = ((jj * n) + ii);
if Sea(&H, &lake, cc) {
break 'c13;
}
inland = m::maxf(inland, (*toSea.at(cc)));
if (m::absi(di) <= 2i32) && (m::absi(dj) <= 2i32) {
rise = m::maxf(rise, (*H.at(cc)));
}
}
di += 1;
}
}
}
dj += 1;
}
}
(*(*f.Expo.p()).at(c)) = e;
(*(*f.Open.p()).at(c)) = o;
(*(*f.Reef.p()).at(c)) = reef;
(*(*f.Mouth.p()).at(c)) = mouth;
(*(*f.Rise.p()).at(c)) = rise;
let mut rr: f32 = (((((210f32 * m::powf(e, 1.2f32)) * (0.2f32 + ((0.8f32 * o) * o))) * (1f32 - (0.9f32 * reef))) * (1f32 - mouth)) * CoastCliffs::SmoothStep(5f32, 22f32, rise));
rr *= 1f32 + ((1.6f32 * CoastCliffs::SmoothStep(0.55f32, 0.8f32, e)) * CoastCliffs::SmoothStep(0.35f32, 0.6f32, o));
if !(geo.is_null()) {
{ let __o15 = rr; let __r16 = (0.8f32 + (0.4f32 * geoBand(&geo, cx, cz))); rr = __o15 * __r16; }
}
if onRelief {
rr *= 0.6f32;
}
rr = m::minf(rr, (0.4f32 * inland));
(*r0.at(c)) = rr;
(*(*f.Plunge.p()).at(c)) = (1f32 - CoastCliffs::SmoothStep(70f32, 260f32, shelf));
if rr > 25f32 {
cliffCells += 1;
}
if reef > 0.5f32 {
reefCells += 1;
}
}
i += 1;
}
}
}
j += 1;
}
}
{
let mut it: i32 = 0i32;
'l17: while it < 3i32 {
{
let mut tmp: Arr<f32> = r0.Clone_();
{
let mut j: i32 = 1i32;
'l18: while j < (n - 1i32) {
{
{
let mut i: i32 = 1i32;
'l19: while i < (n - 1i32) {
'c19: {
let mut c: i32 = ((j * n) + i);
if !(*(*f.Coast.p()).at(c)) {
break 'c19;
}
let mut s_: f32 = 0f32;
let mut cnt: i32 = 0i32;
{
let mut dj: i32 = (-1i32);
'l20: while dj <= 1i32 {
{
{
let mut di: i32 = (-1i32);
'l21: while di <= 1i32 {
{
let mut cc: i32 = ((c + (dj * n)) + di);
if (*(*f.Coast.p()).at(cc)) {
s_ += (*tmp.at(cc));
cnt += 1;
}
}
di += 1;
}
}
}
dj += 1;
}
}
(*r0.at(c)) = (s_ / (cnt as f32));
}
i += 1;
}
}
}
j += 1;
}
}
}
it += 1;
}
}
let mut src: Arr<i32> = zero::<Arr<i32>>();
CoastCliffs::Chamfer(n, cell, &({ let f = f.clone(); Dl::<dyn Fn(i32) -> bool>::new(std::sync::Arc::new(move |c: i32| -> bool { (*(*f.Coast.p()).at(c))
 })) }), (&raw const src).cast_mut());
{
let mut c: i32 = 0i32;
'l22: while c < (n * n) {
'c22: {
let mut s_: i32 = (*src.at(c));
if s_ < 0i32 {
break 'c22;
}
(*(*f.R.p()).at(c)) = (*r0.at(s_));
if !(*(*f.Coast.p()).at(c)) {
(*(*f.Plunge.p()).at(c)) = (*(*f.Plunge.p()).at(s_));
}
}
c += 1;
}
}
if onRelief {
let mut tmp: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut pass: i32 = 0i32;
'l23: while pass < 3i32 {
{
{
let mut j: i32 = 0i32;
'l24: while j < n {
{
{
let mut i: i32 = 0i32;
'l25: while i < n {
{
let mut c: i32 = ((j * n) + i);
let mut a0: f32 = (*(*f.R.p()).at(((j * n) + m::maxi((i - 1i32), 0i32))));
let mut a2: f32 = (*(*f.R.p()).at(((j * n) + m::mini((i + 1i32), (n - 1i32)))));
(*tmp.at(c)) = (((0.25f32 * a0) + (0.5f32 * (*(*f.R.p()).at(c)))) + (0.25f32 * a2));
}
i += 1;
}
}
}
j += 1;
}
}
{
let mut j: i32 = 0i32;
'l26: while j < n {
{
{
let mut i: i32 = 0i32;
'l27: while i < n {
{
let mut c: i32 = ((j * n) + i);
let mut a0: f32 = (*tmp.at(((m::maxi((j - 1i32), 0i32) * n) + i)));
let mut a2: f32 = (*tmp.at(((m::mini((j + 1i32), (n - 1i32)) * n) + i)));
(*(*f.R.p()).at(c)) = (((0.25f32 * a0) + (0.5f32 * (*tmp.at(c)))) + (0.25f32 * a2));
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
}
#[inline]
unsafe fn Hs(f: &Ref<CoastCliffs_Field>, cell: f32, n: i32, lake: &Arr<u16>, H: &Arr<f32>, x: f64, z: f64) -> f32 {
let mut fx: f64 = (((x - (*(*f).X0.p())) / (cell as f64)) - 0.5f64);
let mut fz: f64 = (((z - (*(*f).Z0.p())) / (cell as f64)) - 0.5f64);
if (((fx < 0f64) || (fz < 0f64)) || (fx >= ((n - 1i32) as f64))) || (fz >= ((n - 1i32) as f64)) {
return (-100f32);
}
let mut i0: i32 = m::f64_i32(fx);
let mut j0: i32 = m::f64_i32(fz);
let mut c0: i32 = ((j0 * n) + i0);
let mut tx: f32 = ((fx - (i0 as f64)) as f32);
let mut tz: f32 = ((fz - (j0 as f64)) as f32);
if (!((*lake).is_null())) && ((((((*(*lake).at(c0)) as i32) != 0i32) || (((*(*lake).at((c0 + 1i32))) as i32) != 0i32)) || (((*(*lake).at((c0 + n))) as i32) != 0i32)) || (((*(*lake).at(((c0 + n) + 1i32))) as i32) != 0i32)) {
return (-100f32);
}
return (((((*(*H).at(c0)) * (1f32 - tx)) + ((*(*H).at((c0 + 1i32))) * tx)) * (1f32 - tz)) + ((((*(*H).at((c0 + n))) * (1f32 - tx)) + ((*(*H).at(((c0 + n) + 1i32))) * tx)) * tz));

unreachable!()
}
let mut bowlCand: List<(f32, Ref<CoastCliffs_Bowl>)> = ListV::<(f32, Ref<CoastCliffs_Bowl>)>::new();
{
let mut j: i32 = 2i32;
'l28: while j < (n - 2i32) {
{
{
let mut i: i32 = 2i32;
'l29: while i < (n - 2i32) {
'c29: {
let mut c: i32 = ((j * n) + i);
if ((!(*(*f.Coast.p()).at(c))) || ((*r0.at(c)) < 30f32)) || ((*(*f.Mouth.p()).at(c)) > 0.02f32) {
break 'c29;
}
let mut ix: f32 = ((*(*f.D.p()).at((c + 1i32))) - (*(*f.D.p()).at((c - 1i32))));
let mut iz: f32 = ((*(*f.D.p()).at((c + n))) - (*(*f.D.p()).at((c - n))));
let mut il: f32 = ((ix * ix) + (iz * iz)).sqrt();
if il < 0.001f32 {
break 'c29;
}
ix /= il;
iz /= il;
let mut hs: u32 = CoastCliffs::Hash((i as u32), (j as u32));
let mut rad: f32 = (80f32 + (45f32 * (((hs & 1023u32) as f32) / 1023f32)));
let mut wallThick: f32 = (40f32 + (20f32 * ((((hs >> 10i32) & 1023u32) as f32) / 1023f32)));
let mut cx0: f64 = ((*f.X0.p()) + (((i as f64) + 0.5f64) * (cell as f64)));
let mut cz0: f64 = ((*f.Z0.p()) + (((j as f64) + 0.5f64) * (cell as f64)));
let mut inward: f32 = (((*r0.at(c)) + wallThick) + rad);
let mut bx: f64 = (cx0 + ((ix * inward) as f64));
let mut bz: f64 = (cz0 + ((iz * inward) as f64));
let mut hc: f32 = Hs(&f, cell, n, &lake, &H, bx, bz);
let mut far: f32 = Hs(&f, cell, n, &lake, &H, (bx + ((ix * (rad + 160f32)) as f64)), (bz + ((iz * (rad + 160f32)) as f64)));
if (hc < 15f32) || (far < 22f32) {
break 'c29;
}
let mut ring: f32 = f32::MAX;
{
let mut k: i32 = 0i32;
'l30: while (k < 16i32) && (ring >= 22f32) {
{
let mut a: f64 = (((k as f64) * 3.141592653589793f64) / 8f64);
ring = m::minf(ring, Hs(&f, cell, n, &lake, &H, (bx + (m::cos(a) * ((rad + 45f32) as f64))), (bz + (m::sin(a) * ((rad + 45f32) as f64)))));
}
k += 1;
}
}
if ring < 22f32 {
break 'c29;
}
let mut behind: f32 = 0f32;
{
let mut k: i32 = (-2i32);
'l31: while k <= 2i32 {
{
let mut a: f64 = (m::atan2((iz as f64), (ix as f64)) + ((k as f64) * 0.35f64));
behind = m::maxf(behind, Hs(&f, cell, n, &lake, &H, (bx + (m::cos(a) * ((rad + 300f32) as f64))), (bz + (m::sin(a) * ((rad + 300f32) as f64)))));
}
k += 1;
}
}
if (behind - ring) > 90f32 {
break 'c29;
}
let mut wet: bool = false;
{
let __a32 = &mouths;
let mut __i32 = 0i32;
'l32: while __i32 < __a32.Count() {
let __x32 = __a32.at(__i32);
__i32 += 1;
let mut mx: f64 = (*__x32).0;
let mut mz: f64 = (*__x32).1;

if (((mx - bx) * (mx - bx)) + ((mz - bz) * (mz - bz))) < (((rad + 300f32) * (rad + 300f32)) as f64) {
wet = true;
break 'l32;
}
}
}
if wet {
break 'c29;
}
let mut chan: f32 = inward;
{
let mut t: f32 = inward;
'l33: while t < (inward + 600f32) {
chan = t;
if Hs(&f, cell, n, &lake, &H, (bx - ((ix * t) as f64)), (bz - ((iz * t) as f64))) < (-1.5f32) {
break 'l33;
}
t += 8f32;
}
}
let mut b: Ref<CoastCliffs_Bowl> = { let mut __o34 = CoastCliffs_Bowl::make(); (*__o34.X.p()) = bx;(*__o34.Z.p()) = bz;(*__o34.Radius.p()) = rad;(*__o34.SeaX.p()) = ((-ix) as f64);(*__o34.SeaZ.p()) = ((-iz) as f64);(*__o34.ChannelLength.p()) = (chan + 30f32);(*__o34.ChannelHalf.p()) = (13f32 + (9f32 * ((((hs >> 20i32) & 1023u32) as f32) / 1023f32)));(*__o34.Rim.p()) = ring;__o34 };
let mut h2: u32 = CoastCliffs::Hash(hs, 1540483477u32);
let mut h3: u32 = CoastCliffs::Hash(h2, 668265263u32);
#[inline]
unsafe fn F(v: u32, sh: i32) -> f32 {
((((v >> sh) & 255u32) as f32) / 255f32)
}
let mut side: f32 = (if (h2 & 1u32) == 0u32 { 1f32 } else { (-1f32) });
let mut latX: f32 = iz;
let mut latZ: f32 = (-ix);
let mut lobes: List<(f32, f32, f32)> = { let mut __o35 = ListV::<(f32, f32, f32)>::new(); __o35.Add((0f32, 0f32, rad));__o35 };
{
let mut lat: f32 = ((side * rad) * (0.45f32 + (0.25f32 * F(h2, 1i32))));
let mut back: f32 = (rad * (0.1f32 + (0.3f32 * F(h2, 9i32))));
lobes.Add((((latX * lat) + (ix * back)), ((latZ * lat) + (iz * back)), (rad * (0.5f32 + (0.25f32 * F(h2, 17i32))))));
}
if F(h3, 0i32) < 0.65f32 {
let mut lat: f32 = (((-side) * rad) * (0.3f32 + (0.3f32 * F(h3, 8i32))));
let mut back: f32 = (rad * (0.35f32 + (0.25f32 * F(h3, 16i32))));
lobes.Add((((latX * lat) + (ix * back)), ((latZ * lat) + (iz * back)), (rad * (0.45f32 + (0.2f32 * F(h3, 24i32))))));
}
put_in(&raw mut (*b.Lobes.p()), b.is_shared(), lobes.ToArray());
{
let __a36 = &((*b.Lobes.p()).clone());
let __n36 = __a36.Length();
let mut __i36 = 0i32;
'l36: while __i36 < __n36 {
let __x36 = __a36.ptr().add(__i36 as usize);
__i36 += 1;
let mut ox: f32 = (*__x36).0;
let mut oz: f32 = (*__x36).1;
let mut r: f32 = (*__x36).2;

(*b.Extent.p()) = m::maxf((*b.Extent.p()), (((ox * ox) + (oz * oz)).sqrt() + r));
}
}
(*b.Extent.p()) *= 1.12f32;
bowlCand.Add(((m::minf(ring, 75f32) + (12f32 * ((((hs >> 5i32) & 255u32) as f32) / 255f32))), b.clone()));
}
i += 1;
}
}
}
j += 1;
}
}
bowlCand.Sort_by(|a: &(f32, Ref<CoastCliffs_Bowl>), b: &(f32, Ref<CoastCliffs_Bowl>)| -> i32 { (*b).0.cmp_(&((*a).0))
 });
{
let __a37 = &bowlCand;
let mut __i37 = 0i32;
'l37: while __i37 < __a37.Count() {
let __x37 = __a37.at(__i37);
__i37 += 1;
let mut b: Ref<CoastCliffs_Bowl> = (*__x37).1.clone();

if ((*f.Bowls.p()).Count() >= 5i32) || (!(*GenExperiments_Bowls.p())) {
break 'l37;
}
let mut near: bool = false;
{
let __a38 = &(*f.Bowls.p());
let mut __i38 = 0i32;
'l38: while __i38 < __a38.Count() {
let __x38 = __a38.at(__i38);
__i38 += 1;
let mut o: Ref<CoastCliffs_Bowl> = (*__x38).clone();
if ((((*o.X.p()) - (*b.X.p())) * ((*o.X.p()) - (*b.X.p()))) + (((*o.Z.p()) - (*b.Z.p())) * ((*o.Z.p()) - (*b.Z.p())))) < 9000000f64 {
near = true;
break 'l38;
}
}
}
if near {
continue 'l37;
}
(*b.Deep.p()) = (((*f.Bowls.p()).Count() % 2i32) == 0i32);
(*b.EdgeDepth.p()) = (if (*b.Deep.p()) { 2.5f32 } else { 0.5f32 });
(*b.Floor.p()) = (if (*b.Deep.p()) { 8.5f32 } else { 2.6f32 });
(*f.Bowls.p()).Add((b.clone()));
}
}
put_in(&raw mut (*f.Stats.p()), f.is_shared(), { let mut __s = String::new(); Fmt::fmt_(&coastCells, "", &mut __s); __s.push_str(" coastal cells, "); Fmt::fmt_(&cliffCells, "", &mut __s); __s.push_str(" with a cliff (retreat > 25 m, "); Fmt::fmt_(&((100f32 * (cliffCells as f32)) / (m::maxi(1i32, coastCells) as f32)), "0", &mut __s); __s.push_str("%), "); Fmt::fmt_(&reefCells, "", &mut __s); __s.push_str(" behind a reef, "); Fmt::fmt_(&(mouths.Count()), "", &mut __s); __s.push_str(" river mouths, "); Fmt::fmt_(&((*f.Bowls.p()).Count()), "", &mut __s); __s.push_str(" round coves, worked out in "); Fmt::fmt_(&(watch.ElapsedMilliseconds()), "", &mut __s); __s.push_str(" ms");  Str::new(&__s) });
return f;

unreachable!()
}
/// CoastCliffs.cs:338
pub unsafe fn Chamfer(n: i32, cell: f32, seed: &Dl<dyn Fn(i32) -> bool>, src: *mut Arr<i32>) -> Arr<f32> {
let mut d: Arr<f32> = Arr::<f32>::new((n * n));
(*src) = Arr::<i32>::new((n * n));
{
let mut c: i32 = 0i32;
'l1: while c < (n * n) {
{
let mut s_: bool = ((*seed).f())(c);
(*d.at(c)) = (if s_ { 0f32 } else { 1E+09f32 });
(*(*src).at(c)) = (if s_ { c } else { (-1i32) });
}
c += 1;
}
}
let mut a: f32 = cell;
let mut b: f32 = (cell * 1.41421f32);
#[inline]
unsafe fn Relax(c: i32, o: i32, w: f32, dd: &Arr<f32>, ss: &Arr<i32>) {
if ((*(*dd).at(o)) + w) < (*(*dd).at(c)) {
(*(*dd).at(c)) = ((*(*dd).at(o)) + w);
(*(*ss).at(c)) = (*(*ss).at(o));
}
}
let mut sr: Arr<i32> = (*src).clone();
{
let mut j: i32 = 0i32;
'l2: while j < n {
{
{
let mut i: i32 = 0i32;
'l3: while i < n {
{
let mut c: i32 = ((j * n) + i);
if i > 0i32 {
Relax(c, (c - 1i32), a, &d, &sr);
}
if j > 0i32 {
Relax(c, (c - n), a, &d, &sr);
}
if (i > 0i32) && (j > 0i32) {
Relax(c, ((c - n) - 1i32), b, &d, &sr);
}
if (i < (n - 1i32)) && (j > 0i32) {
Relax(c, ((c - n) + 1i32), b, &d, &sr);
}
}
i += 1;
}
}
}
j += 1;
}
}
{
let mut j: i32 = (n - 1i32);
'l4: while j >= 0i32 {
{
{
let mut i: i32 = (n - 1i32);
'l5: while i >= 0i32 {
{
let mut c: i32 = ((j * n) + i);
if i < (n - 1i32) {
Relax(c, (c + 1i32), a, &d, &sr);
}
if j < (n - 1i32) {
Relax(c, (c + n), a, &d, &sr);
}
if (i < (n - 1i32)) && (j < (n - 1i32)) {
Relax(c, ((c + n) + 1i32), b, &d, &sr);
}
if (i > 0i32) && (j < (n - 1i32)) {
Relax(c, ((c + n) - 1i32), b, &d, &sr);
}
}
i -= 1;
}
}
}
j -= 1;
}
}
return d;

unreachable!()
}
/// CoastCliffs.cs:382
pub unsafe fn Apply_2(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32, hSmooth: f32, rubble: *mut f32, wallZone: *mut f32, wallTop: *mut f32) -> f32 {
let mut cut: f32 = CoastCliffs::ApplyCoast(hy, x, z, h, hSmooth, rubble, wallZone, wallTop);
if (h < (-12f32)) || (h > 1200f32) {
return cut;
}
let mut f: Ref<CoastCliffs_Field> = CoastCliffs::Get(hy);
if ((f.is_null())) || ((*f.Bowls.p()).Count() == 0i32) {
return cut;
}
let mut hgx: f32 = zero::<f32>();
let mut hgz: f32 = zero::<f32>();
let mut hill: f32 = (if IslandHydrology::GridGradient(&*(*hy), x, z, (&raw const hgx).cast_mut(), (&raw const hgz).cast_mut()) { ((hgx * hgx) + (hgz * hgz)).sqrt() } else { 0.3f32 });
{
let __a1 = &(*f.Bowls.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut b: Ref<CoastCliffs_Bowl> = (*__x1).clone();
let mut br: f32 = zero::<f32>();
let mut bzone: f32 = zero::<f32>();
let mut btop: f32 = zero::<f32>();
let mut bc: f32 = CoastCliffs::BowlCut(&b, x, z, h, hill, (&raw const br).cast_mut(), (&raw const bzone).cast_mut(), (&raw const btop).cast_mut());
if bc >= h {
continue 'l1;
}
cut = m::minf(cut, bc);
(*rubble) = m::maxf((*rubble), br);
(*wallZone) = m::maxf((*wallZone), bzone);
(*wallTop) = m::maxf((*wallTop), btop);
}
}
return cut;

unreachable!()
}
/// CoastCliffs.cs:406
pub unsafe fn BowlCut(b: &Ref<CoastCliffs_Bowl>, x: f64, z: f64, h: f32, hill: f32, rubble: *mut f32, zone: *mut f32, top: *mut f32) -> f32 {
(*rubble) = 0f32;
(*zone) = 0f32;
(*top) = 0f32;
let mut dx: f64 = (x - (*(*b).X.p()));
let mut dz: f64 = (z - (*(*b).Z.p()));
let mut along: f64 = ((dx * (*(*b).SeaX.p())) + (dz * (*(*b).SeaZ.p())));
let mut across: f64 = (((-dx) * (*(*b).SeaZ.p())) + (dz * (*(*b).SeaX.p())));
let mut d: f64 = ((dx * dx) + (dz * dz)).sqrt();
if (d > (((*(*b).Extent.p()) + 620f32) as f64)) && (!(((along > 0f64) && (along < (((*(*b).ChannelLength.p()) + 20f32) as f64))) && (m::absd(across) < (((*(*b).ChannelHalf.p()) + 620f32) as f64)))) {
return h;
}
let mut wx: f64 = (x + (((CoastCliffs::Noise(x, z, 110f64, 891u32) as f64) - 0.5f64) * 46f64));
let mut wz: f64 = (z + (((CoastCliffs::Noise(x, z, 110f64, 893u32) as f64) - 0.5f64) * 46f64));
let mut ub: f32 = 1000000f32;
{
let __a1 = &((*(*b).Lobes.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut ox: f32 = (*__x1).0;
let mut oz: f32 = (*__x1).1;
let mut r: f32 = (*__x1).2;

let mut lx: f64 = (wx - ((*(*b).X.p()) + (ox as f64)));
let mut lz: f64 = (wz - ((*(*b).Z.p()) + (oz as f64)));
ub = CoastCliffs::SmoothMin(ub, (((((lx * lx) + (lz * lz)).sqrt()) as f32) - r), 30f32);
}
}
ub -= ((*(*b).Radius.p()) * 0.28f32) * (CoastCliffs::Noise(x, z, 70f64, 881u32) - 0.5f32);
ub += ((CoastCliffs::Noise(x, z, 41f64, 883u32) - 0.5f32) * 10f32) * TerrainSampler::LodKeep(30f32);
let mut uc: f32 = 1000000f32;
if (along > 0f64) && (along < ((*(*b).ChannelLength.p()) as f64)) {
let mut half: f32 = (((*(*b).ChannelHalf.p()) * (0.65f32 + (0.7f32 * CoastCliffs::Noise(x, z, 45f64, 885u32)))) * (1f32 + (1.6f32 * CoastCliffs::SmoothStep(((*(*b).ChannelLength.p()) - 90f32), (*(*b).ChannelLength.p()), (along as f32)))));
uc = ((m::absd((across + (((CoastCliffs::Noise(x, z, 80f64, 887u32) as f64) - 0.5f64) * 30f64))) as f32) - half);
uc = m::maxf(uc, ((along - ((*(*b).ChannelLength.p()) as f64)) as f32));
}
let mut u: f32 = CoastCliffs::SmoothMin(ub, uc, 40f32);
if u > 600f32 {
return h;
}
let mut rdx: f64 = (if d > 1f64 { (dx / d) } else { 0f64 });
let mut rdz: f64 = (if d > 1f64 { (dz / d) } else { 0f64 });
let mut px: f64 = (x - (rdx * (u as f64)));
let mut pz: f64 = (z - (rdz * (u as f64)));
let mut alongF: f64 = (((px - (*(*b).X.p())) * (*(*b).SeaX.p())) + ((pz - (*(*b).Z.p())) * (*(*b).SeaZ.p())));
let mut toSea: f32 = (m::clampd((alongF / m::maxd(1f64, ((*(*b).Extent.p()) as f64))), (-1f64), 1f64) as f32);
let mut hard: f32 = m::clampf((((0.75f32 * CoastCliffs::SmoothStep(0.25f32, 0.75f32, CoastCliffs::Noise(px, pz, 130f64, 897u32))) + (0.35f32 * (0.5f32 + (0.5f32 * toSea)))) - 0.05f32), 0f32, 1f32);
let mut k: f32 = (CoastCliffs::Lerp(0.9f32, (3f32 + (1.8f32 * CoastCliffs::Noise(px, pz, 95f64, 889u32))), hard) * (0.8f32 + (0.4f32 * CoastCliffs::Noise(px, pz, 60f64, 909u32))));
k = CoastCliffs::Lerp((0.22f32 + (0.15f32 * CoastCliffs::Noise(x, z, 30f64, 925u32))), k, CoastCliffs::SmoothStep(4f32, 11f32, (h + (*(*b).EdgeDepth.p()))));
let mut wallH: f32 = m::maxf(6f32, (((*(*b).Rim.p()) + (*(*b).EdgeDepth.p())) * (0.85f32 + (0.3f32 * CoastCliffs::Noise(px, pz, 90f64, 915u32)))));
let mut hLow: f32 = CoastCliffs::Lerp(5f32, (wallH * (0.5f32 + (0.35f32 * CoastCliffs::Noise(px, pz, 48f64, 907u32)))), CoastCliffs::SmoothStep(0.2f32, 0.85f32, hard));
let mut kTop: f32 = (0.65f32 + (0.4f32 * CoastCliffs::Noise(px, pz, 170f64, 847u32)));
let mut topU: f32 = ((hLow / k) + (m::maxf(0f32, (wallH - hLow)) / kTop));
if d > 1f64 {
let mut fx: f64 = (x - ((dx / d) * (u as f64)));
let mut fz: f64 = (z - ((dz / d) * (u as f64)));
let mut gx: f64 = (fx + (((CoastCliffs::Noise(fx, fz, 50f64, 861u32) as f64) - 0.5f64) * 24f64));
let mut gz: f64 = (fz + (((CoastCliffs::Noise(fx, fz, 50f64, 863u32) as f64) - 0.5f64) * 24f64));
let mut gully: f32 = (1f32 - CoastCliffs::SmoothStep(0.03f32, 0.09f32, m::absf((CoastCliffs::Noise(gx, gz, 42f64, 865u32) - 0.5f32))));
let mut rib: f32 = (m::absf((CoastCliffs::Noise(gx, gz, 28f64, 871u32) - 0.5f32)) * 2f32);
let mut lod: f32 = TerrainSampler::LodKeep(14f32);
let mut gd: f32 = (((4f32 + (9f32 * CoastCliffs::Noise(fx, fz, 64f64, 867u32))) * (1.2f32 - (0.6f32 * hard))) * lod);
let mut stopU: f32 = m::minf(topU, ((hLow / k) + 50f32));
let mut onWall: f32 = (CoastCliffs::SmoothStep(0f32, ((4f32 * gd) + 8f32), u) * (1f32 - CoastCliffs::SmoothStep((stopU + 4f32), (stopU + 22f32), u)));
u -= (onWall * gully) * gd;
u += (((onWall * (1f32 - gully)) * rib) * (1.5f32 + (2.5f32 * hard))) * lod;
}
let mut rough: f32 = ((CoastCliffs::Noise(x, z, 11f64, 821u32) - 0.5f32) * 0.8f32);
let mut depth: f32 = ((*(*b).EdgeDepth.p()) + m::minf(((*(*b).Floor.p()) - (*(*b).EdgeDepth.p())), (m::maxf(0f32, (-u)) * (if (*(*b).Deep.p()) { 0.08f32 } else { 0.04f32 }))));
if along > ((*(*b).Radius.p()) as f64) {
depth = CoastCliffs::Lerp(depth, (*(*b).EdgeDepth.p()), CoastCliffs::SmoothStep((*(*b).Radius.p()), (*(*b).ChannelLength.p()), (along as f32)));
}
let mut floor: f32 = (((-depth) + rough) + ((CoastCliffs::Noise(x, z, 35f64, 905u32) - 0.5f32) * 0.8f32));
let mut backness: f32 = (if d > 1f64 { (((-along) / d) as f32) } else { 0f32 });
let mut beach0: f32 = ((CoastCliffs::SmoothStep(0.15f32, 0.6f32, backness) * CoastCliffs::SmoothStep(0.4f32, 0.6f32, CoastCliffs::Noise(x, z, 80f64, 903u32))) * (1f32 - hard));
let mut beach: f32 = CoastCliffs::SmoothStep(0.45f32, 0.8f32, beach0);
let mut ragged: f32 = (0.75f32 + (0.5f32 * CoastCliffs::Noise(x, z, 13f64, 927u32)));
(*rubble) = m::maxf((*rubble), ((((0.9f32 * CoastCliffs::SmoothStep(0.05f32, 0.25f32, beach0)) * (1f32 - CoastCliffs::SmoothStep(0.35f32, 0.6f32, beach))) * CoastCliffs::SmoothStep(((-14f32) * ragged), (-5f32), u)) * (1f32 - CoastCliffs::SmoothStep(1f32, 5f32, u))));
if (beach > 0f32) && (u > (-32f32)) {
floor = CoastCliffs::Lerp(floor, m::maxf(floor, CoastCliffs::Lerp((-0.6f32), 0.9f32, CoastCliffs::SmoothStep((-30f32), (-3f32), u))), beach);
}
let mut foot: f32 = ((((-(*(*b).EdgeDepth.p())) * (1f32 - beach)) + (0.6f32 * beach)) + rough);
let mut flow: f32 = (9f32 + (9f32 * CoastCliffs::Noise(px, pz, 330f64, 825u32)));
let mut ph: f32 = (CoastCliffs::Noise(px, pz, 140f64, 829u32) * 6f32);
let mut uu: f32 = m::maxf(u, 0f32);
let mut sheer: f32 = ((foot + (uu * k)) + ((((flow / 6.2831855f32) * 0.5f32) * hard) * (m::sinf(((((uu * k) / flow) * 6.2831855f32) + ph)) - m::sinf(ph))));
let mut vTopB: f32 = m::maxf(0f32, (uu - (hLow / k)));
let mut upper: f32 = (((foot + hLow) + CoastCliffs::Ledges((uu - (hLow / k)), kTop, px, pz)) + ((0.02f32 * vTopB) * vTopB));
let mut wall: f32 = CoastCliffs::SmoothMin(sheer, upper, 4f32);
let mut cut: f32 = (if u <= 0f32 { floor } else { CoastCliffs::SmoothMax(floor, wall, 2.5f32) });
cut = CoastCliffs::Lerp(cut, h, CoastCliffs::SmoothStep(520f32, 600f32, u));
cut = CoastCliffs::SmoothMin(h, cut, 12f32);
if ((hard < 0.6f32) && (u > (-18f32))) && (u < 16f32) {
let mut apron: f32 = (3f32 + (((18f32 * (0.6f32 - hard)) * CoastCliffs::Noise(x, z, 40f64, 901u32)) * 1.6f32));
let mut scree: f32 = (((foot + 0.3f32) + ((u + apron) * 0.7f32)) + (rough * 0.6f32));
let mut stop: f32 = ((foot + (apron * 0.7f32)) + 3f32);
let mut c2: f32 = m::maxf(cut, m::minf(m::minf(scree, stop), h));
(*rubble) = m::maxf((*rubble), CoastCliffs::SmoothStep(0.1f32, 1.2f32, (c2 - cut)));
cut = c2;
}
if h < 0.5f32 {
let mut scour: f32 = ((if (*(*b).Deep.p()) { 2.2f32 } else { 1f32 }) * (1f32 - CoastCliffs::SmoothStep((-16f32), 6f32, u)));
cut = CoastCliffs::Lerp(cut, m::maxf(cut, (h - scour)), CoastCliffs::SmoothStep(0.5f32, (-1f32), h));
}
(*zone) = (1f32 - CoastCliffs::SmoothStep(25f32, 60f32, u));
(*rubble) = m::maxf((*rubble), ((((CoastCliffs::SmoothStep(((-12f32) * ragged), (-5f32), u) * (1f32 - CoastCliffs::SmoothStep(1f32, 5f32, u))) * 0.8f32) * (1f32 - beach)) * CoastCliffs::SmoothStep((-0.5f32), 0.5f32, foot)));
if ((u > (-10f32)) && (u < 45f32)) && (beach < 0.3f32) {
(*top) = m::maxf(6f32, (foot + hLow));
}
return m::minf(h, cut);

unreachable!()
}
/// CoastCliffs.cs:553
pub unsafe fn Ledges(v: f32, kTop: f32, px: f64, pz: f64) -> f32 {
let mut avg: f32 = (v * kTop);
let mut stepW: f32 = (6f32 + (8f32 * CoastCliffs::Noise(px, pz, 45f64, 917u32)));
let mut near: f32 = (1f32 - CoastCliffs::SmoothStep(20f32, 55f32, v));
let mut lod: f32 = (TerrainSampler::LodKeep(stepW) * near);
if (lod <= 0f32) || (v <= 0f32) {
return avg;
}
let mut phase: f32 = (1.7f32 * CoastCliffs::Noise(px, pz, 38f64, 919u32));
let mut seed: u32 = m::f32_u32((CoastCliffs::Noise(px, pz, 60f64, 921u32) * 65535f32));
#[inline]
unsafe fn S(seed: u32, t: f32) -> f32 {
let mut fl: f32 = t.floor();
let mut f: f32 = (t - fl);
let mut hh: u32 = CoastCliffs::Hash(((m::f32_i32(fl) as u32) + 1000u32), seed);
let mut amp: f32 = (0.25f32 + (0.75f32 * (((hh & 255u32) as f32) / 255f32)));
let mut a: f32 = (0.25f32 + (0.4f32 * ((((hh >> 8i32) & 255u32) as f32) / 255f32)));
return ((fl + f) + ((CoastCliffs::SmoothStep(a, 0.97f32, f) - f) * amp));

unreachable!()
}
#[inline]
unsafe fn wob(stepW: f32, px: f64, pz: f64, vv: f32) -> f32 {
(0.3f32 * (TerrainSampler::ValueNoiseD(((vv / (stepW * 1.7f32)) as f64), ((px / 60f64) + (pz / 85f64)), 923u32) - 0.5f32))
}
let mut stepped: f32 = ((kTop * stepW) * (S(seed, (((v / stepW) + phase) + wob(stepW, px, pz, v))) - S(seed, (phase + wob(stepW, px, pz, 0f32)))));
return (avg + ((stepped - avg) * lod));

unreachable!()
}
/// CoastCliffs.cs:578
#[inline]
pub unsafe fn Hash(a: u32, b: u32) -> u32 {
let mut hh: u32 = ((a * 2654435761u32) ^ ((b + 2135587861u32) * 2246822519u32));
hh ^= hh >> 15i32;
hh *= 739982445u32;
hh ^= hh >> 12i32;
hh *= 695872825u32;
hh ^= hh >> 15i32;
return hh;

unreachable!()
}
/// CoastCliffs.cs:585
pub unsafe fn ApplyCoast(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32, hSmooth: f32, rubble: *mut f32, wallZone: *mut f32, wallTop: *mut f32) -> f32 {
(*rubble) = 0f32;
(*wallZone) = 0f32;
(*wallTop) = 0f32;
if (h < (-12f32)) || (h > 1200f32) {
return h;
}
let mut f: Ref<CoastCliffs_Field> = CoastCliffs::Get(hy);
let mut D: f32 = zero::<f32>();
let mut R: f32 = zero::<f32>();
let mut plunge: f32 = zero::<f32>();
if ((f.is_null())) || (!CoastCliffs_Field::Sample(&*f, x, z, (&raw const D).cast_mut(), (&raw const R).cast_mut(), (&raw const plunge).cast_mut())) {
return h;
}
if ((R < 0.5f32) || (D < (-100f32))) || (D > ((R * 1.6f32) + 160f32)) {
return h;
}
let mut seaFade: f32 = (CoastCliffs::SmoothStep((-12f32), (-5f32), h) * CoastCliffs::SmoothStep((-100f32), (-70f32), D));
if (*f.OnRelief.p()) {
seaFade = CoastCliffs::SmoothStep((-4f32), (-1f32), h);
}
seaFade *= CoastCliffs::SmoothStep(0.5f32, 25f32, R);
let mut n1: f32 = CoastCliffs::Noise(x, z, 1150f64, 811u32);
let mut n2: f32 = (CoastCliffs::Noise(x, z, 270f64, 813u32) - 0.5f32);
let mut n3: f32 = (CoastCliffs::Noise(x, z, 52f64, 815u32) - 0.5f32);
let mut n4: f32 = (CoastCliffs::Noise(x, z, 23f64, 817u32) - 0.5f32);
let mut geo: Ref<Geology> = (if (*GenExperiments_Geo.p()) { Geology::Get(hy) } else { zero::<Ref<Geology>>() });
let mut geoBand: f32 = 0f32;
let mut geoLine: f32 = 0f32;
let mut geoDyke: f32 = 0f32;
if !(geo.is_null()) {
Geology::Sample(&*geo, x, z, (&raw const geoBand).cast_mut(), (&raw const geoLine).cast_mut(), (&raw const geoDyke).cast_mut());
}
let mut reach: f32 = (((if !(geo.is_null()) { ((R * (0.45f32 + (1.1f32 * geoBand))) + ((R * 0.12f32) * n2)) } else { ((R * (0.6f32 + (0.8f32 * n1))) + ((R * 0.4f32) * n2)) }) + (20f32 * n3)) + ((7f32 * n4) * TerrainSampler::LodKeep(23f32)));
reach += ((CoastCliffs::Noise(x, z, 7f64, 849u32) - 0.5f32) * 3f32) * TerrainSampler::LodKeep(10f32);
reach -= ((CoastCliffs::Noise(x, z, 41f64, 869u32) - 0.5f32) * 10f32) * TerrainSampler::LodKeep(30f32);
let mut cove: f32 = zero::<f32>();
if !(geo.is_null()) {
cove = geoLine;
reach += (geoLine * (25f32 + (0.6f32 * R))) - (geoDyke * (10f32 + (0.3f32 * R)));
} else {
cove = CoastCliffs::SmoothStep(0.58f32, 0.82f32, CoastCliffs::Noise(x, z, 190f64, 841u32));
reach += cove * (35f32 + (0.9f32 * R));
}
if (reach < 3f32) || (D > (reach + 110f32)) {
return h;
}
let mut gx: f32 = zero::<f32>();
let mut gz: f32 = zero::<f32>();
if !IslandHydrology::GridGradient(&*(*hy), x, z, (&raw const gx).cast_mut(), (&raw const gz).cast_mut()) {
return h;
}
let mut gl: f32 = ((gx * gx) + (gz * gz)).sqrt();
let mut slope: f32 = m::maxf(0.08f32, gl);
let mut tall: f32 = CoastCliffs::SmoothStep(60f32, 150f32, R);
let mut k: f32 = ((2.4f32 + (1.4f32 * CoastCliffs::Noise(x, z, 95f64, 827u32))) + (1.2f32 * tall));
let mut steepCoast: f32 = CoastCliffs::SmoothStep(0.2f32, 0.5f32, slope);
let mut hLow: f32 = (((9f32 + (15f32 * CoastCliffs::Noise(x, z, 210f64, 845u32))) * (1f32 + (1.5f32 * tall))) * (1f32 + (1.5f32 * steepCoast)));
if k > (slope + 0.3f32) {
let mut footE: f32 = CoastCliffs::Lerp(0.7f32, (-4.5f32), plunge);
let mut fullH: f32 = (m::maxf(0f32, (((slope * reach) - footE) / (k - slope))) * k);
hLow = m::minf(hLow, m::maxf(6f32, (fullH * (0.5f32 + (0.3f32 * CoastCliffs::Noise(x, z, 55f64, 913u32))))));
}
let mut u0S: f32 = ((hSmooth / slope) - reach);
let mut onFace: f32 = (1f32 - CoastCliffs::SmoothStep(((hLow / k) + 4f32), ((hLow / k) + 16f32), u0S));
if (onFace > 0f32) && (!(*GenExperiments_NoGully.p())) {
let mut keep: f32 = TerrainSampler::LodKeep(14f32);
let mut v: f32 = (if keep > 0f32 { GenExperiments::DownhillStripes(hy, x, z, 46f32, 951u32) } else { 0f32 });
let mut v2: f32 = (if keep > 0f32 { GenExperiments::DownhillStripes(hy, x, z, 17f32, 953u32) } else { 0f32 });
let mut gully: f32 = (CoastCliffs::SmoothStep(0.45f32, 0.9f32, v) * CoastCliffs::SmoothStep(0.3f32, 0.45f32, CoastCliffs::Noise(x, z, 90f64, 955u32)));
let mut gDepth: f32 = ((5f32 + (10f32 * CoastCliffs::SmoothStep(0.4f32, 0.75f32, CoastCliffs::Noise(x, z, 64f64, 867u32)))) * (1f32 + (0.8f32 * tall)));
let mut rib: f32 = ((CoastCliffs::SmoothStep((-0.2f32), (-0.9f32), v) * (3.5f32 + (4f32 * tall))) + (v2 * 1.5f32));
reach += (onFace * ((gully * gDepth) - rib)) * keep;
}
let mut u: f32 = ((h / slope) - reach);
let mut uS: f32 = (u - ((h - hSmooth) / slope));
let mut lfx: f64 = (if gl > 0.0001f32 { (x - (((gx / gl) * u) as f64)) } else { x });
let mut lfz: f64 = (if gl > 0.0001f32 { (z - (((gz / gl) * u) as f64)) } else { z });
(*wallZone) = (1f32 - CoastCliffs::SmoothStep(25f32, 60f32, u));
let mut rough: f32 = ((CoastCliffs::Noise(x, z, 11f64, 821u32) - 0.5f32) * 1.1f32);
let mut foot: f32 = (CoastCliffs::Lerp(0.7f32, (-4.5f32), plunge) + rough);
let mut bench: f32 = (foot + m::maxf((-3f32), (m::minf(0f32, (u + 16f32)) * 0.055f32)));
let mut flow: f32 = (10f32 + (10f32 * CoastCliffs::Noise(x, z, 330f64, 825u32)));
let mut kTop: f32 = (0.85f32 + (0.45f32 * CoastCliffs::Noise(x, z, 170f64, 847u32)));
let mut uu: f32 = m::maxf(u, 0f32);
let mut ph: f32 = (CoastCliffs::Noise(x, z, 140f64, 829u32) * 6f32);
let mut sheer: f32 = ((foot + (uu * k)) + (((flow / 6.2831855f32) * 0.55f32) * (m::sinf(((((uu * k) / flow) * 6.2831855f32) + ph)) - m::sinf(ph))));
let mut vTopC: f32 = m::maxf(0f32, (uu - (hLow / k)));
let mut upper: f32 = (((foot + hLow) + CoastCliffs::Ledges((uu - (hLow / k)), kTop, lfx, lfz)) + ((0.02f32 * vTopC) * vTopC));
let mut wall: f32 = CoastCliffs::SmoothMin(sheer, upper, 4f32);
if k > (slope + 0.3f32) {
let mut meet: f32 = m::maxf(0f32, (((slope * reach) - foot) / (k - slope)));
let mut topH: f32 = (foot + m::minf(hLow, (meet * k)));
if ((topH > 1.5f32) && ((topH - m::maxf(foot, 0f32)) > 2f32)) && (u > (-12f32)) {
(*wallTop) = topH;
}
}
wall = (if u <= 0f32 { bench } else { CoastCliffs::SmoothMax(bench, wall, 2.5f32) });
let mut cut: f32 = CoastCliffs::SmoothMin(h, wall, 9f32);
let mut weak: f32 = CoastCliffs::Noise(x, z, 150f64, 831u32);
if (((weak > 0.45f32) && (uS > (-18f32))) && (uS < 14f32)) && (!(*GenExperiments_NoScree.p())) {
let mut apron: f32 = (3f32 + (22f32 * (weak - 0.45f32)));
let mut scree: f32 = (((foot + 0.3f32) + ((uS + apron) * 0.7f32)) + (rough * 0.6f32));
let mut top: f32 = ((foot + (apron * 0.7f32)) + 4f32);
let mut c2: f32 = m::maxf(cut, m::minf(m::minf(scree, top), h));
(*rubble) = m::maxf((*rubble), CoastCliffs::SmoothStep(0.1f32, 1.2f32, ((m::minf(m::minf(scree, top), hSmooth) - foot) - 0.3f32)));
cut = c2;
}
let mut raggedC: f32 = (0.7f32 + (0.6f32 * CoastCliffs::Noise(x, z, 13f64, 927u32)));
(*rubble) = m::maxf((*rubble), ((CoastCliffs::SmoothStep(((-16f32) * raggedC), (-4f32), uS) * (1f32 - CoastCliffs::SmoothStep(1f32, 5f32, uS))) * CoastCliffs::SmoothStep(0.1f32, 1.5f32, (hSmooth - foot))));
if (u < (-9f32)) && (R > 45f32) {
let mut rho: f32 = ((CoastCliffs::Noise(x, z, 60f64, 833u32) * 0.75f32) + (CoastCliffs::Noise(x, z, 26f64, 835u32) * 0.25f32));
let mut keep: f32 = ((CoastCliffs::SmoothStep(0.72f32, 0.86f32, rho) * CoastCliffs::SmoothStep((-9f32), (-16f32), u)) * CoastCliffs::SmoothStep(45f32, 70f32, R));
if keep > 0f32 {
let mut top: f32 = m::minf(h, ((foot + 12f32) + (22f32 * CoastCliffs::Noise(x, z, 90f64, 839u32))));
if top > cut {
cut += (((top - cut) * keep) * keep) * (3f32 - (2f32 * keep));
}
}
}
cut = m::minf(h, cut);
return (if seaFade >= 1f32 { cut } else { (h + ((cut - h) * seaFade)) });

unreachable!()
}
/// CoastCliffs.cs:967
#[inline]
pub unsafe fn Noise(x: f64, z: f64, scale: f64, seed: u32) -> f32 {
TerrainSampler::ValueNoiseD((x / scale), (z / scale), seed)
}
/// CoastCliffs.cs:969
#[inline]
pub unsafe fn Lerp(a: f32, b: f32, t: f32) -> f32 {
(a + ((b - a) * t))
}
/// CoastCliffs.cs:971
#[inline]
pub unsafe fn SmoothMax(a: f32, b: f32, k: f32) -> f32 {
(-CoastCliffs::SmoothMin((-a), (-b), k))
}
/// CoastCliffs.cs:973
#[inline]
pub unsafe fn SmoothMin(a: f32, b: f32, k: f32) -> f32 {
let mut hh: f32 = (m::maxf((k - m::absf((a - b))), 0f32) / k);
return (m::minf(a, b) - (((hh * hh) * k) * 0.25f32));

unreachable!()
}
/// CoastCliffs.cs:979
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
}
