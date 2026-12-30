//! World/WalkMap.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// WalkMap.cs:15
pub struct WalkMap {
pub _solids: F<List<WalkMap_Solid>>,
pub _floors: F<List<WalkMap_Tri>>,
pub _solidGrid: F<Dict<(i32, i32), List<i32>>>,
pub _floorGrid: F<Dict<(i32, i32), List<i32>>>,
pub Owner: F<i32>,
pub Open: F<HashSet<i32>>,
pub Inner: F<List<Ref<WalkMap>>>,
pub _seen: F<HashSet<i32>>,
pub _near: F<List<i32>>,
}
impl Body for WalkMap {
fn mark(&self, r: &mut Region) { self._solids.mark(r); self._floors.mark(r); self._solidGrid.mark(r); self._floorGrid.mark(r); self.Open.mark(r); self.Inner.mark(r); self._seen.mark(r); self._near.mark(r); }
}
impl WalkMap {
pub unsafe fn make() -> Ref<WalkMap> {
let __o: Ref<WalkMap> = Ref::new(zero());
*__o._solids.p() = ListV::<WalkMap_Solid>::new();
*__o._floors.p() = ListV::<WalkMap_Tri>::new();
*__o._solidGrid.p() = DictV::<(i32, i32), List<i32>>::new();
*__o._floorGrid.p() = DictV::<(i32, i32), List<i32>>::new();
*__o.Owner.p() = (-1i32);
*__o.Open.p() = HashSetV::<i32>::new();
*__o.Inner.p() = ListV::<Ref<WalkMap>>::new();
*__o._seen.p() = HashSetV::<i32>::new();
*__o._near.p() = ListV::<i32>::new();
__o
}
}

/// WalkMap.cs:17
#[derive(Clone)]
#[repr(C)]
pub struct WalkMap_Solid {
pub Poly: Arr<NVector2>,
pub C: NVector2,
pub R: f32,
pub Y0: f32,
pub Y1: f32,
pub Owner: i32,
}
impl Val for WalkMap_Solid {
const PLAIN: bool = false;
fn mark(&self, r: &mut Region) { self.Poly.mark(r); }
}
impl WalkMap_Solid {
pub unsafe fn make() -> WalkMap_Solid {
let mut __o: WalkMap_Solid = zero();
__o
}
}

/// WalkMap.cs:26
#[derive(Clone, Copy)]
#[repr(C)]
pub struct WalkMap_Tri {
pub A: NVector2,
pub B: NVector2,
pub C: NVector2,
pub Ya: f32,
pub Yb: f32,
pub Yc: f32,
}
impl Val for WalkMap_Tri {
const PLAIN: bool = true;
}
impl WalkMap_Tri {
pub unsafe fn make() -> WalkMap_Tri {
let mut __o: WalkMap_Tri = zero();
__o
}
}

impl WalkMap {
/// WalkMap.cs:52
#[inline]
pub unsafe fn Block(this: &WalkMap, poly: &Arr<NVector2>, y0: f32, y1: f32) {
if (((*poly).is_null())) || ((*poly).Length() < 3i32) {
return;
}
let mut p: Arr<NVector2> = (*poly).Clone_();
if WalkMap::Area(&p) < 0f32 {
(p.clone()).slice_mut().reverse();
}
let mut lo: NVector2 = (*p.at(0i32));
let mut hi: NVector2 = (*p.at(0i32));
{
let __a1 = &p;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut q: NVector2 = (*__x1);
lo = NVector2::Min(lo, q);
hi = NVector2::Max(hi, q);
}
}
WalkMap::Index(&(*this._solidGrid.p()), (*this._solids.p()).Count(), lo, hi);
(*this._solids.p()).Add(({ let mut __o2 = zero::<WalkMap_Solid>(); __o2.Poly = p.clone();__o2.Y0 = y0;__o2.Y1 = y1;__o2.Owner = (*this.Owner.p());__o2 }));
}
/// WalkMap.cs:65
#[inline]
pub unsafe fn Round(this: &WalkMap, c: NVector2, r: f32, y0: f32, y1: f32) {
WalkMap::Index(&(*this._solidGrid.p()), (*this._solids.p()).Count(), (c - NVector2::new(r, r)), (c + NVector2::new(r, r)));
(*this._solids.p()).Add(({ let mut __o1 = zero::<WalkMap_Solid>(); __o1.C = c;__o1.R = r;__o1.Y0 = y0;__o1.Y1 = y1;__o1.Owner = (*this.Owner.p());__o1 }));
}
/// WalkMap.cs:105
#[inline]
pub unsafe fn Index(grid: &Dict<(i32, i32), List<i32>>, i: i32, lo: NVector2, hi: NVector2) {
let mut x0: i32 = m::f32_i32(((lo.X / 8f32).floor()));
let mut x1: i32 = m::f32_i32(((hi.X / 8f32).floor()));
let mut y0: i32 = m::f32_i32(((lo.Y / 8f32).floor()));
let mut y1: i32 = m::f32_i32(((hi.Y / 8f32).floor()));
if ((((x1 - x0) + 1i32) as i64) * (((y1 - y0) + 1i32) as i64)) > 4096i64 {
return;
}
{
let mut y: i32 = y0;
'l1: while y <= y1 {
{
{
let mut x: i32 = x0;
'l2: while x <= x1 {
{
let mut l: List<i32> = zero::<List<i32>>();
if !((*grid).TryGetValue(&(x, y), (&raw const l).cast_mut())) {
(*grid).set((x, y), { let __v3 = ListV::<i32>::cap(4i32); l = __v3.clone(); __v3 });
}
l.Add(i);
}
x += 1;
}
}
}
y += 1;
}
}
}
/// WalkMap.cs:118
#[inline]
pub unsafe fn Area(p: &Arr<NVector2>) -> f32 {
let mut a: f32 = 0f32;
{
let mut i: i32 = 0i32;
let mut j: i32 = ((*p).Length() - 1i32);
'l1: while i < (*p).Length() {
a += ((*(*p).at(j)).X * (*(*p).at(i)).Y) - ((*(*p).at(i)).X * (*(*p).at(j)).Y);
j = { let __i2 = i; i = __i2 + 1; __i2 };
}
}
return (a / 2f32);

unreachable!()
}
}
