//! Logic/RiverForm.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// RiverForm.cs:22
pub struct RiverForm {}

/// RiverForm.cs:24
pub struct RiverForm_Form {
pub WidthK: F<Arr<f32>>,
pub DepthK: F<Arr<f32>>,
pub LevelOff: F<Arr<f32>>,
pub SlopeK: F<Arr<f32>>,
pub Alt: F<Arr<f32>>,
}
impl Body for RiverForm_Form {
fn mark(&self, r: &mut Region) { self.WidthK.mark(r); self.DepthK.mark(r); self.LevelOff.mark(r); self.SlopeK.mark(r); self.Alt.mark(r); }
}
impl RiverForm_Form {
pub unsafe fn make() -> Ref<RiverForm_Form> {
let __o: Ref<RiverForm_Form> = Ref::new(zero());
__o
}
}

impl RiverForm {
/// RiverForm.cs:31
#[inline]
pub unsafe fn Of(r: &Ref<RiverLine>) -> Ref<RiverForm_Form> {
let mut f: Ref<RiverForm_Form> = (*(*r).Form.p()).clone();
if (f.is_null()) {
put_in(&raw mut (*(*r).Form.p()), (*r).is_shared(), { let __v1 = RiverForm::Build(r); f = __v1.clone(); __v1 });
}
return f;

unreachable!()
}
/// RiverForm.cs:40
#[inline]
pub unsafe fn Forget(r: &Ref<RiverLine>) {
put_in(&raw mut (*(*r).Form.p()), (*r).is_shared(), zero::<Ref<RiverForm_Form>>());
}
/// RiverForm.cs:42
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// RiverForm.cs:50
#[inline]
pub unsafe fn Lambda(r: &Ref<RiverLine>, k: i32) -> f32 {
let mut lam: f32 = m::maxf((m::maxf((*(*(*r).Width.p()).at(k)), 3f32) * (6f32 + ((-3.8f32) * RiverForm::Smooth(0.02f32, 0.045f32, m::maxf((*(*(*r).Slope.p()).at(k)), 0f32))))), 8f32);
let mut sp: f32 = 0f32;
if k > 0i32 {
sp = m::maxf(sp, ((*(*(*r).Along.p()).at(k)) - (*(*(*r).Along.p()).at((k - 1i32)))));
}
if (k + 1i32) < RiverLine::get_Count(&*(*r)) {
sp = m::maxf(sp, ((*(*(*r).Along.p()).at((k + 1i32))) - (*(*(*r).Along.p()).at(k))));
}
return m::maxf(lam, (3.2f32 * sp));

unreachable!()
}
/// RiverForm.cs:59
pub unsafe fn Build(r: &Ref<RiverLine>) -> Ref<RiverForm_Form> {
let mut n: i32 = RiverLine::get_Count(&*(*r));
let mut f: Ref<RiverForm_Form> = { let mut __o1 = RiverForm_Form::make(); (*__o1.WidthK.p()) = Arr::<f32>::new(n);(*__o1.DepthK.p()) = Arr::<f32>::new(n);(*__o1.LevelOff.p()) = Arr::<f32>::new(n);(*__o1.SlopeK.p()) = Arr::<f32>::new(n);(*__o1.Alt.p()) = Arr::<f32>::new(n);__o1 };
((*f.WidthK.p()).clone()).Fill(1f32);
((*f.DepthK.p()).clone()).Fill(1f32);
((*f.SlopeK.p()).clone()).Fill(1f32);
if (n < 3i32) || (*(*r).Still.p()) {
return f;
}
let mut lam: Arr<f32> = Arr::<f32>::new(n);
let mut phase: Arr<f32> = Arr::<f32>::new(n);
{
let mut k: i32 = 0i32;
'l2: while k < n {
(*lam.at(k)) = RiverForm::Lambda(r, k);
k += 1;
}
}
let mut seed: u32 = ((((*(*(*r).X.p()).at(0i32)).to_bits() as i64) ^ (((*(*(*r).Z.p()).at(0i32)).to_bits() as i64) * 31i64)) as u32);
let mut sv: f32 = (((seed % 1000u32) as f32) / 1000f32);
(*phase.at(0i32)) = sv;
{
let mut k: i32 = 1i32;
'l3: while k < n {
{
let mut ds: f32 = ((*(*(*r).Along.p()).at(k)) - (*(*(*r).Along.p()).at((k - 1i32))));
let mut rate: f32 = ((0.75f32 + (0.5f32 * TerrainSampler::ValueNoiseD((((*(*(*r).Along.p()).at(k)) as f64) / (2f64 * ((*lam.at(k)) as f64))), ((sv as f64) * 97f64), 991u32))) / (*lam.at(k)));
(*phase.at(k)) = ((*phase.at((k - 1i32))) + (ds * rate));
}
k += 1;
}
}
let mut near: Arr<f32> = Arr::<f32>::new(n);
let mut last: f32 = f32::NEG_INFINITY;
{
let mut k: i32 = 0i32;
'l4: while k < n {
{
let mut hard: bool = (((!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32)) || ((*(*(*r).Braid.p()).at(k)) > 0.3f32));
if hard {
last = (*(*(*r).Along.p()).at(k));
}
(*near.at(k)) = ((*(*(*r).Along.p()).at(k)) - last);
}
k += 1;
}
}
last = f32::INFINITY;
{
let mut k: i32 = (n - 1i32);
'l5: while k >= 0i32 {
{
let mut hard: bool = (((!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32)) || ((*(*(*r).Braid.p()).at(k)) > 0.3f32));
if hard {
last = (*(*(*r).Along.p()).at(k));
}
(*near.at(k)) = m::minf((*near.at(k)), (last - (*(*(*r).Along.p()).at(k))));
}
k -= 1;
}
}
{
let mut k: i32 = 0i32;
'l6: while k < n {
'c6: {
let mut lk: f32 = (*lam.at(k));
let mut w: f32 = ((RiverForm::Smooth(0f32, lk, ((*(*(*r).Along.p()).at(k)) - (*(*(*r).Along.p()).at(0i32)))) * RiverForm::Smooth(0f32, lk, ((*(*(*r).Along.p()).at((n - 1i32))) - (*(*(*r).Along.p()).at(k))))) * RiverForm::Smooth((0.5f32 * lk), (1.5f32 * lk), (*near.at(k))));
if w <= 0f32 {
break 'c6;
}
let mut u: f32 = ((*phase.at(k)) - (*phase.at(k)).floor());
let mut S: f32 = m::maxf((*(*(*r).Slope.p()).at(k)), 0f32);
let mut rEnd: f32 = (0.42f32 - (0.17f32 * RiverForm::Smooth(0.02f32, 0.045f32, S)));
let mut riffle: f32 = (RiverForm::Smooth(0f32, 0.08f32, u) * (1f32 - RiverForm::Smooth((rEnd - 0.1f32), rEnd, u)));
let mut pool: f32 = (RiverForm::Smooth((rEnd + 0.04f32), (rEnd + 0.16f32), u) * (1f32 - RiverForm::Smooth(0.86f32, 0.98f32, u)));
(*(*f.WidthK.p()).at(k)) = (1f32 + (w * ((0.35f32 * riffle) - (0.2f32 * pool))));
(*(*f.DepthK.p()).at(k)) = (1f32 + (w * (((-0.5f32) * riffle) + (0.5f32 * pool))));
let mut drop: f32 = m::minf((S * lk), 1.6f32);
let mut stepped: f32 = ((0.88f32 * RiverForm::Smooth(0.03f32, rEnd, u)) + (0.12f32 * u));
(*(*f.LevelOff.p()).at(k)) = m::minf(0f32, ((w * drop) * (u - stepped)));
let mut poolA: f32 = (RiverForm::Smooth((rEnd - 0.04f32), (rEnd + 0.14f32), u) * (1f32 - RiverForm::Smooth(0.86f32, 0.99f32, u)));
(*(*f.Alt.p()).at(k)) = (if (m::f32_i64(((*phase.at(k)).floor())) & 1i64) == 0i64 { (w * poolA) } else { ((-w) * poolA) });
}
k += 1;
}
}
{
let mut k: i32 = 0i32;
'l7: while k < n {
'c7: {
let mut a: i32 = m::maxi((k - 1i32), 0i32);
let mut b: i32 = m::mini((k + 1i32), (n - 1i32));
let mut ds: f32 = ((*(*(*r).Along.p()).at(b)) - (*(*(*r).Along.p()).at(a)));
let mut S: f32 = m::maxf((*(*(*r).Slope.p()).at(k)), 0f32);
if (ds < 0.001f32) || (S < 0.0001f32) {
break 'c7;
}
(*(*f.SlopeK.p()).at(k)) = m::clampf(((S + (((*(*f.LevelOff.p()).at(a)) - (*(*f.LevelOff.p()).at(b))) / ds)) / S), 0.05f32, 6f32);
}
k += 1;
}
}
return f;

unreachable!()
}
/// RiverForm.cs:128
#[inline]
pub unsafe fn At(r: &Ref<RiverLine>, mut k: i32, mut t: f32, widthK: *mut f32, depthK: *mut f32, levelOff: *mut f32, slopeK: *mut f32) {
(*widthK) = 1f32;
(*depthK) = 1f32;
(*levelOff) = 0f32;
(*slopeK) = 1f32;
if ((!(*IslandHydrology_TrialRivers.p())) || (((*r).is_null()))) || (RiverLine::get_Count(&*(*r)) < 2i32) {
return;
}
let mut f: Ref<RiverForm_Form> = RiverForm::Of(r);
k = m::clampi(k, 0i32, (RiverLine::get_Count(&*(*r)) - 1i32));
let mut k1: i32 = m::mini((k + 1i32), (RiverLine::get_Count(&*(*r)) - 1i32));
t = m::clampf(t, 0f32, 1f32);
(*widthK) = ((*(*f.WidthK.p()).at(k)) + (((*(*f.WidthK.p()).at(k1)) - (*(*f.WidthK.p()).at(k))) * t));
(*depthK) = ((*(*f.DepthK.p()).at(k)) + (((*(*f.DepthK.p()).at(k1)) - (*(*f.DepthK.p()).at(k))) * t));
(*levelOff) = ((*(*f.LevelOff.p()).at(k)) + (((*(*f.LevelOff.p()).at(k1)) - (*(*f.LevelOff.p()).at(k))) * t));
(*slopeK) = ((*(*f.SlopeK.p()).at(k)) + (((*(*f.SlopeK.p()).at(k1)) - (*(*f.SlopeK.p()).at(k))) * t));
}
/// RiverForm.cs:149
#[inline]
pub unsafe fn Alternate(r: &Ref<RiverLine>, mut k: i32, t: f32) -> f32 {
if ((!(*IslandHydrology_TrialRivers.p())) || (((*r).is_null()))) || (RiverLine::get_Count(&*(*r)) < 2i32) {
return 0f32;
}
let mut f: Ref<RiverForm_Form> = RiverForm::Of(r);
k = m::clampi(k, 0i32, (RiverLine::get_Count(&*(*r)) - 1i32));
let mut k1: i32 = m::mini((k + 1i32), (RiverLine::get_Count(&*(*r)) - 1i32));
return ((*(*f.Alt.p()).at(k)) + (((*(*f.Alt.p()).at(k1)) - (*(*f.Alt.p()).at(k))) * m::clampf(t, 0f32, 1f32)));

unreachable!()
}
/// RiverForm.cs:158
#[inline]
pub unsafe fn Index(r: &Ref<RiverLine>, along: f32) -> i32 {
let mut lo: i32 = 0i32;
let mut hi: i32 = (RiverLine::get_Count(&*(*r)) - 1i32);
'l1: while (hi - lo) > 1i32 {
let mut mid: i32 = ((lo + hi) >> 1i32);
if (*(*(*r).Along.p()).at(mid)) <= along {
lo = mid;
} else {
hi = mid;
}
}
return lo;

unreachable!()
}
/// RiverForm.cs:170
#[inline]
pub unsafe fn AtAlong(r: &Ref<RiverLine>, along: f32, widthK: *mut f32, depthK: *mut f32, levelOff: *mut f32, slopeK: *mut f32) {
(*widthK) = 1f32;
(*depthK) = 1f32;
(*levelOff) = 0f32;
(*slopeK) = 1f32;
if ((!(*IslandHydrology_TrialRivers.p())) || (((*r).is_null()))) || (RiverLine::get_Count(&*(*r)) < 2i32) {
return;
}
if (along <= (*(*(*r).Along.p()).at(0i32))) || (along >= (*(*(*r).Along.p()).at((RiverLine::get_Count(&*(*r)) - 1i32)))) {
return;
}
let mut lo: i32 = RiverForm::Index(r, along);
let mut hi: i32 = (lo + 1i32);
let mut seg: f32 = m::maxf(((*(*(*r).Along.p()).at(hi)) - (*(*(*r).Along.p()).at(lo))), 0.0001f32);
RiverForm::At(r, lo, ((along - (*(*(*r).Along.p()).at(lo))) / seg), widthK, depthK, levelOff, slopeK);
}
/// RiverForm.cs:185
pub unsafe fn Span(r: &Ref<RiverLine>, along0: f32, along1: f32, widthK: *mut f32, depthK: *mut f32, levelOff: *mut f32, slopeK: *mut f32) {
RiverForm::AtAlong(r, along0, widthK, depthK, levelOff, slopeK);
if (((!(*IslandHydrology_TrialRivers.p())) || (((*r).is_null()))) || (RiverLine::get_Count(&*(*r)) < 2i32)) || (along1 <= along0) {
return;
}
let mut w1: f32 = zero::<f32>();
let mut d1: f32 = zero::<f32>();
let mut o1: f32 = zero::<f32>();
let mut s1: f32 = zero::<f32>();
RiverForm::AtAlong(r, along1, (&raw const w1).cast_mut(), (&raw const d1).cast_mut(), (&raw const o1).cast_mut(), (&raw const s1).cast_mut());
(*widthK) = m::maxf((*widthK), w1);
(*levelOff) = m::maxf((*levelOff), o1);
let mut dSum: f32 = ((*depthK) + d1);
let mut sSum: f32 = ((*slopeK) + s1);
let mut cnt: i32 = 2i32;
let mut f: Ref<RiverForm_Form> = RiverForm::Of(r);
{
let mut k: i32 = (RiverForm::Index(r, along0) + 1i32);
'l1: while (k < RiverLine::get_Count(&*(*r))) && ((*(*(*r).Along.p()).at(k)) < along1) {
(*widthK) = m::maxf((*widthK), (*(*f.WidthK.p()).at(k)));
(*levelOff) = m::maxf((*levelOff), (*(*f.LevelOff.p()).at(k)));
dSum += (*(*f.DepthK.p()).at(k));
sSum += (*(*f.SlopeK.p()).at(k));
cnt += 1;
k += 1;
}
}
(*depthK) = (dSum / (cnt as f32));
(*slopeK) = (sSum / (cnt as f32));
}
}
