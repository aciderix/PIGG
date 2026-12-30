//! Logic/SettlementMask.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// SettlementMask.cs:9
pub struct SettlementMask {}

/// SettlementMask.cs:11
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SettlementMask_Rect {
pub Cx: f64,
pub Cz: f64,
pub Ux: f64,
pub Uz: f64,
pub HalfL: f64,
pub HalfW: f64,
}
impl Val for SettlementMask_Rect {
const PLAIN: bool = true;
}
impl SettlementMask_Rect {
pub unsafe fn make() -> SettlementMask_Rect {
let mut __o: SettlementMask_Rect = zero();
__o
}
}

impl SettlementMask_Rect {
/// SettlementMask.cs:14
#[inline]
pub unsafe fn new(cx: f64, cz: f64, ux: f64, uz: f64, halfL: f64, halfW: f64) -> SettlementMask_Rect {
let mut __made: SettlementMask_Rect = SettlementMask_Rect::make();
let this: *mut SettlementMask_Rect = &raw mut __made;
(*this).Cx = cx;
(*this).Cz = cz;
(*this).Ux = ux;
(*this).Uz = uz;
(*this).HalfL = halfL;
(*this).HalfW = halfW;
__made
}
}
/// SettlementMask.cs:20
pub static SettlementMask_Lock: Lazy<Object> = Lazy::new(|| unsafe { ObjectV::new() });
/// SettlementMask.cs:21
pub static SettlementMask__rects: Lazy<Arr<SettlementMask_Rect>> = Lazy::new(|| unsafe { Arr::<SettlementMask_Rect>::new(0) });
impl SettlementMask {
/// SettlementMask.cs:24
#[inline]
pub unsafe fn Add(cx: f64, cz: f64, ux: f64, uz: f64, halfLength: f64, halfWidth: f64) {
{
let __g = lock_ref(&(*SettlementMask_Lock.p()));
let mut a: Arr<SettlementMask_Rect> = Arr::<SettlementMask_Rect>::new(((*SettlementMask__rects.p()).Length() + 1i32));
array_copy(&((*SettlementMask__rects.p()).clone()), 0, &a, 0, ((*SettlementMask__rects.p()).Length()));
(*a.last(1i32)) = SettlementMask_Rect::new(cx, cz, ux, uz, halfLength, halfWidth);
SettlementMask__rects.put(a.clone());
}
false;
}
/// SettlementMask.cs:36
#[inline]
pub unsafe fn Clear() {
{
let __g = lock_ref(&(*SettlementMask_Lock.p()));
SettlementMask__rects.put(Arr::<SettlementMask_Rect>::new(0));
}
false;
}
/// SettlementMask.cs:42
#[inline]
pub unsafe fn Blocks(x: f64, z: f64) -> bool {
let mut a: Arr<SettlementMask_Rect> = (*SettlementMask__rects.p()).clone();
{
let __a1 = &a;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut r: SettlementMask_Rect = (*__x1);
let mut dx: f64 = (x - r.Cx);
let mut dz: f64 = (z - r.Cz);
let mut along: f64 = ((dx * r.Ux) + (dz * r.Uz));
let mut across: f64 = (((-dx) * r.Uz) + (dz * r.Ux));
if (m::absd(along) <= r.HalfL) && (m::absd(across) <= r.HalfW) {
return true;
}
}
}
return false;

unreachable!()
}
}
