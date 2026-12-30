//! Logic/PlaceGrounds.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// PlaceGrounds.cs:14
pub struct PlaceGround {
pub X0: F<f64>,
pub Z0: F<f64>,
pub Cell: F<f32>,
pub W: F<i32>,
pub H: F<i32>,
pub Levels: F<Arr<Arr<u8>>>,
pub Room: F<Arr<u8>>,
pub Carve: F<Arr<f32>>,
pub Base: F<Arr<f32>>,
pub LevelH: F<Arr<f32>>,
pub Name: F<Str>,
}
impl Body for PlaceGround {
fn mark(&self, r: &mut Region) { self.Levels.mark(r); self.Room.mark(r); self.Carve.mark(r); self.Base.mark(r); self.LevelH.mark(r); self.Name.mark(r); }
}
impl PlaceGround {
pub unsafe fn make() -> Ref<PlaceGround> {
let __o: Ref<PlaceGround> = Ref::new(zero());
__o
}
}

impl PlaceGround {
/// PlaceGrounds.cs:28
#[inline]
pub unsafe fn get_MaxX(this: &PlaceGround) -> f64 {
((*this.X0.p()) + ((((*this.W.p()) as f32) * (*this.Cell.p())) as f64))
}
/// PlaceGrounds.cs:29
#[inline]
pub unsafe fn get_MaxZ(this: &PlaceGround) -> f64 {
((*this.Z0.p()) + ((((*this.H.p()) as f32) * (*this.Cell.p())) as f64))
}
/// PlaceGrounds.cs:31
#[inline]
pub unsafe fn Covers(this: &PlaceGround, x: f64, z: f64) -> bool {
((((x >= (*this.X0.p())) && (z >= (*this.Z0.p()))) && (x < PlaceGround::get_MaxX(this))) && (z < PlaceGround::get_MaxZ(this)))
}
/// PlaceGrounds.cs:35
pub unsafe fn Sample(this: &PlaceGround, x: f64, z: f64, footprint: f32, c: Span<f32>) {
let mut lv: i32 = 0i32;
let mut cell: f32 = (*this.Cell.p());
'l1: while (lv < ((*this.Levels.p()).Length() - 1i32)) && ((cell * 1.5f32) < footprint) {
lv += 1;
cell *= 2f32;
}
let mut w: i32 = m::maxi(1i32, ((*this.W.p()) >> lv));
let mut h: i32 = m::maxi(1i32, ((*this.H.p()) >> lv));
let mut d: Arr<u8> = (*(*this.Levels.p()).at(lv)).clone();
let mut fx: f64 = (((x - (*this.X0.p())) / (cell as f64)) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (cell as f64)) - 0.5f64);
let mut i: i32 = m::f64_i32((fx.floor()));
let mut j: i32 = m::f64_i32((fz.floor()));
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
{
let mut k: i32 = 0i32;
'l2: while k < 4i32 {
(*c.at(k)) = 0f32;
k += 1;
}
}
{
let mut dj: i32 = 0i32;
'l3: while dj <= 1i32 {
{
{
let mut di: i32 = 0i32;
'l4: while di <= 1i32 {
'c4: {
let mut ii: i32 = (i + di);
let mut jj: i32 = (j + dj);
if (((ii < 0i32) || (jj < 0i32)) || (ii >= w)) || (jj >= h) {
break 'c4;
}
let mut wgt: f32 = ((if di == 0i32 { (1f32 - tx) } else { tx }) * (if dj == 0i32 { (1f32 - tz) } else { tz }));
let mut o: i32 = (((jj * w) + ii) * 4i32);
{
let mut k: i32 = 0i32;
'l5: while k < 4i32 {
(*c.at(k)) += ((*d.at((o + k))) as f32) * wgt;
k += 1;
}
}
}
di += 1;
}
}
}
dj += 1;
}
}
{
let mut k: i32 = 0i32;
'l6: while k < 4i32 {
(*c.at(k)) /= 255f32;
k += 1;
}
}
}
/// PlaceGrounds.cs:64
pub unsafe fn Adjust(this: &PlaceGround, x: f64, z: f64, h: f32) -> f32 {
if (((*this.Carve.p()).is_null())) && (((*this.LevelH.p()).is_null())) {
return h;
}
let mut fx: f64 = (((x - (*this.X0.p())) / ((*this.Cell.p()) as f64)) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / ((*this.Cell.p()) as f64)) - 0.5f64);
let mut i: i32 = m::f64_i32((fx.floor()));
let mut j: i32 = m::f64_i32((fz.floor()));
if (((i < (-1i32)) || (j < (-1i32))) || (i >= (*this.W.p()))) || (j >= (*this.H.p())) {
return h;
}
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut v: f32 = 0f32;
{
let mut dj: i32 = 0i32;
'l1: while dj <= 1i32 {
{
{
let mut di: i32 = 0i32;
'l2: while di <= 1i32 {
{
let mut ii: i32 = (i + di);
let mut jj: i32 = (j + dj);
let mut wgt: f32 = ((if di == 0i32 { (1f32 - tx) } else { tx }) * (if dj == 0i32 { (1f32 - tz) } else { tz }));
let mut c: f32 = h;
if (((ii >= 0i32) && (jj >= 0i32)) && (ii < (*this.W.p()))) && (jj < (*this.H.p())) {
let mut o: i32 = ((jj * (*this.W.p())) + ii);
if (!((*this.LevelH.p()).is_null())) && (!((*(*this.LevelH.p()).at(o)).is_nan())) {
c = (*(*this.LevelH.p()).at(o));
} else if !((*this.Carve.p()).is_null()) {
c = (if (!((*this.Base.p()).is_null())) && (!((*(*this.Base.p()).at(o)).is_nan())) { ((*(*this.Base.p()).at(o)) + (*(*this.Carve.p()).at(o))) } else { (h + (*(*this.Carve.p()).at(o))) });
}
}
v += c * wgt;
}
di += 1;
}
}
}
dj += 1;
}
}
return v;

unreachable!()
}
/// PlaceGrounds.cs:433
#[inline]
pub unsafe fn Crowded(this: &PlaceGround, x: f64, z: f64, room: f32) -> bool {
if (((*this.Room.p()).is_null())) || (!PlaceGround::Covers(this, x, z)) {
return false;
}
let mut i: i32 = m::f64_i32(((x - (*this.X0.p())) / ((*this.Cell.p()) as f64)));
let mut j: i32 = m::f64_i32(((z - (*this.Z0.p())) / ((*this.Cell.p()) as f64)));
return (((((i >= 0i32) && (j >= 0i32)) && (i < (*this.W.p()))) && (j < (*this.H.p()))) && (((*(*this.Room.p()).at(((j * (*this.W.p())) + i))) as f32) < (room * 4f32)));

unreachable!()
}
}
/// PlaceGrounds.cs:689
pub struct PlaceGrounds {}

/// PlaceGrounds.cs:691
pub static PlaceGrounds__all: Lazy<Arr<Ref<PlaceGround>>> = Lazy::new(|| unsafe { Arr::<Ref<PlaceGround>>::new(0) });
/// PlaceGrounds.cs:692
pub static PlaceGrounds__keep: Lazy<Arr<(f64, f64)>> = Lazy::new(|| unsafe { Arr::<(f64, f64)>::new(0) });
/// PlaceGrounds.cs:693
pub static PlaceGrounds_Lock: Lazy<Object> = Lazy::new(|| unsafe { ObjectV::new() });
impl PlaceGrounds {
/// PlaceGrounds.cs:695
#[inline]
pub unsafe fn get_Any() -> bool {
((*PlaceGrounds__all.p()).Length() > 0i32)
}
/// PlaceGrounds.cs:707
#[inline]
pub unsafe fn Lay(g: &Ref<PlaceGround>) {
{
let __g = lock_ref(&(*PlaceGrounds_Lock.p()));
let mut a: Arr<Ref<PlaceGround>> = Arr::<Ref<PlaceGround>>::new(((*PlaceGrounds__all.p()).Length() + 1i32));
array_copy(&((*PlaceGrounds__all.p()).clone()), 0, &a, 0, ((*PlaceGrounds__all.p()).Length()));
put_in(&raw mut (*a.last(1i32)), a.is_shared(), (*g).clone());
PlaceGrounds__all.put(a.clone());
}
}
/// PlaceGrounds.cs:718
#[inline]
pub unsafe fn Clear() {
{
let __g = lock_ref(&(*PlaceGrounds_Lock.p()));
PlaceGrounds__all.put(Arr::<Ref<PlaceGround>>::new(0));
PlaceGrounds__keep.put(Arr::<(f64, f64)>::new(0));
}
false;
}
/// PlaceGrounds.cs:725
#[inline]
pub unsafe fn KeepDiggable(pts: &Seq<(f64, f64)>) {
let mut l: List<(f64, f64)> = ListV::<(f64, f64)>::from_vec((*pts).slice().to_vec());
{
let __g = lock_ref(&(*PlaceGrounds_Lock.p()));
PlaceGrounds__keep.put(l.ToArray());
}
false;
}
/// PlaceGrounds.cs:742
#[inline]
pub unsafe fn Adjust(x: f64, z: f64, mut h: f32) -> f32 {
{
let __a1 = &((*PlaceGrounds__all.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut g: Ref<PlaceGround> = (*__x1).clone();
if ((!((*g.Carve.p()).is_null())) || (!((*g.LevelH.p()).is_null()))) && PlaceGround::Covers(&*g, x, z) {
h = PlaceGround::Adjust(&*g, x, z, h);
}
}
}
return h;

unreachable!()
}
/// PlaceGrounds.cs:748
#[inline]
pub unsafe fn Overlaps(minX: f64, minZ: f64, maxX: f64, maxZ: f64) -> bool {
{
let __a1 = &((*PlaceGrounds__all.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut g: Ref<PlaceGround> = (*__x1).clone();
if ((((*g.X0.p()) < maxX) && (PlaceGround::get_MaxX(&*g) > minX)) && ((*g.Z0.p()) < maxZ)) && (PlaceGround::get_MaxZ(&*g) > minZ) {
return true;
}
}
}
return false;

unreachable!()
}
/// PlaceGrounds.cs:756
#[inline]
pub unsafe fn Sample(x: f64, z: f64, footprint: f32, c: Span<f32>) {
(*c.at(0i32)) = { let __v1 = { let __v2 = { let __v3 = 0f32; (*c.at(3i32)) = __v3; __v3 }; (*c.at(2i32)) = __v2; __v2 }; (*c.at(1i32)) = __v1; __v1 };
let mut a: Arr<Ref<PlaceGround>> = (*PlaceGrounds__all.p()).clone();
if a.Length() == 0i32 {
return;
}
let mut __room4: [f32; 4] = [zero::<f32>(); 4];
let mut t: Span<f32> = Span::new(__room4.as_mut_ptr(), 4i32);
{
let __a5 = &a;
let __n5 = __a5.Length();
let mut __i5 = 0i32;
'l5: while __i5 < __n5 {
let __x5 = __a5.ptr().add(__i5 as usize);
__i5 += 1;
let mut g: Ref<PlaceGround> = (*__x5).clone();
if !PlaceGround::Covers(&*g, x, z) {
continue 'l5;
}
PlaceGround::Sample(&*g, x, z, footprint, t);
{
let mut k: i32 = 0i32;
'l6: while k < 4i32 {
(*c.at(k)) = m::maxf((*c.at(k)), (*t.at(k)));
k += 1;
}
}
}
}
}
/// PlaceGrounds.cs:771
#[inline]
pub unsafe fn Crowded(x: f64, z: f64, room: f32) -> bool {
let mut all: Arr<Ref<PlaceGround>> = (*PlaceGrounds__all.p()).clone();
{
let __a1 = &all;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut g: Ref<PlaceGround> = (*__x1).clone();
if PlaceGround::Crowded(&*g, x, z, room) {
return true;
}
}
}
return false;

unreachable!()
}
/// PlaceGrounds.cs:781
#[inline]
pub unsafe fn Distance(x: f64, z: f64) -> f64 {
let mut best: f64 = f64::MAX;
{
let __a1 = &((*PlaceGrounds__all.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut g: Ref<PlaceGround> = (*__x1).clone();
let mut dx: f64 = m::maxd(0f64, m::maxd(((*g.X0.p()) - x), (x - PlaceGround::get_MaxX(&*g))));
let mut dz: f64 = m::maxd(0f64, m::maxd(((*g.Z0.p()) - z), (z - PlaceGround::get_MaxZ(&*g))));
best = m::mind(best, (((dx * dx) + (dz * dz)).sqrt()));
}
}
return best;

unreachable!()
}
/// PlaceGrounds.cs:792
#[inline]
pub unsafe fn BlocksVegetation(x: f64, z: f64) -> bool {
if (*PlaceGrounds__all.p()).Length() == 0i32 {
return false;
}
let mut __room1: [f32; 4] = [zero::<f32>(); 4];
let mut c: Span<f32> = Span::new(__room1.as_mut_ptr(), 4i32);
PlaceGrounds::Sample(x, z, 0f32, c);
return (((((*c.at(0i32)) > 0.3f32) || ((*c.at(1i32)) > 0.3f32)) || ((*c.at(3i32)) > 0.3f32)) || ((*c.at(2i32)) > 0.5f32));

unreachable!()
}
}
