//! Logic/DigState.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// DigState.cs:12
pub struct DigState {}

/// DigState.cs:15
pub static DigState_S: F<f64> = F::new(1.08f64);
/// DigState.cs:16
pub static DigState_HexR: F<f64> = F::new(1f64);
/// DigState.cs:17
pub static DigState_Cells: Lazy<CDict<(i64, i64), i32>> = Lazy::new(|| unsafe { CDictV::<(i64, i64), i32>::new() });
impl DigState {
/// DigState.cs:20
#[inline]
pub unsafe fn Configure(hexR: f64, gap: f64) {
(*DigState_HexR.p()) = hexR;
(*DigState_S.p()) = ((1f64 + gap) * hexR);
false;
}
/// DigState.cs:22
#[inline]
pub unsafe fn Center(q: i64, r: i64) -> (f64, f64) {
(((1.5f64 * (*DigState_S.p())) * (q as f64)), ((3f64.sqrt() * (*DigState_S.p())) * ((r as f64) + ((q as f64) / 2f64))))
}
/// DigState.cs:25
#[inline]
pub unsafe fn CellAt(x: f64, z: f64) -> (i64, i64) {
let mut qf: f64 = (x / (1.5f64 * (*DigState_S.p())));
let mut rf: f64 = ((z / (3f64.sqrt() * (*DigState_S.p()))) - (qf / 2f64));
let mut sf: f64 = ((-qf) - rf);
let mut rq: f64 = qf.round_ties_even();
let mut rr: f64 = rf.round_ties_even();
let mut rs: f64 = sf.round_ties_even();
let mut dq: f64 = m::absd((rq - qf));
let mut dr: f64 = m::absd((rr - rf));
let mut ds: f64 = m::absd((rs - sf));
if (dq > dr) && (dq > ds) {
rq = ((-rr) - rs);
} else if dr > ds {
rr = ((-rq) - rs);
}
return (m::f64_i64(rq), m::f64_i64(rr));

unreachable!()
}
/// DigState.cs:37
#[inline]
pub unsafe fn Get(q: i64, r: i64) -> i32 {
let mut s_: i32 = zero::<i32>();
return (if (*DigState_Cells.p()).TryGetValue(&(q, r), (&raw const s_).cast_mut()) { s_ } else { 0i32 });

unreachable!()
}
/// DigState.cs:38
#[inline]
pub unsafe fn Set(q: i64, r: i64, s_: i32) {
if s_ <= 0i32 {
(*DigState_Cells.p()).TryRemove(&(q, r), (&mut zero::<i32>() as *mut _));
} else {
(*DigState_Cells.p()).set((q, r), s_);
}
false;
}
/// DigState.cs:39
#[inline]
pub unsafe fn Clear() {
(*DigState_Cells.p()).Clear();
false;
}
/// DigState.cs:43
#[inline]
pub unsafe fn IsDugAt(x: f64, z: f64) -> bool {
if (*DigState_Cells.p()).IsEmpty() {
return false;
}
let __t1 = DigState::CellAt(x, z); let mut q: i64 = __t1.0;
let mut r: i64 = __t1.1;

if DigState::Get(q, r) > 0i32 {
return true;
}
let __t2 = DigState::Center(q, r); let mut cx: f64 = __t2.0;
let mut cz: f64 = __t2.1;

let mut dx: f64 = (x - cx);
let mut dz: f64 = (z - cz);
if ((dx * dx) + (dz * dz)) < (((*DigState_HexR.p()) * (*DigState_HexR.p())) * 0.5f64) {
return false;
}
let __t3 = DigState::CellAt((cx + (dx * 1.35f64)), (cz + (dz * 1.35f64))); let mut q2: i64 = __t3.0;
let mut r2: i64 = __t3.1;

return (((q2 != q) || (r2 != r)) && (DigState::Get(q2, r2) > 0i32));

unreachable!()
}
}
