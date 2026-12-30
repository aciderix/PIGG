//! World/WindowRooms.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// WindowRooms.cs:18
pub struct WindowRooms {}

/// WindowRooms.cs:20
pub struct WindowRooms_Planned {
pub Plan: F<Ref<InteriorPlan>>,
}
impl Body for WindowRooms_Planned {
fn mark(&self, r: &mut Region) { self.Plan.mark(r); }
}
impl WindowRooms_Planned {
pub unsafe fn make() -> Ref<WindowRooms_Planned> {
let __o: Ref<WindowRooms_Planned> = Ref::new(zero());
__o
}
}

/// WindowRooms.cs:25
pub static WindowRooms_Plans: Lazy<WeakTable<Ref<KitHouse>, Ref<WindowRooms_Planned>>> = Lazy::new(|| unsafe { WeakTableV::<Ref<KitHouse>, Ref<WindowRooms_Planned>>::new() });
/// WindowRooms.cs:27
pub static WindowRooms__planned: F<i64> = F::new(0);
/// WindowRooms.cs:27
pub static WindowRooms__ticks: F<i64> = F::new(0);
impl WindowRooms {
/// WindowRooms.cs:32
pub unsafe fn PlanOf(h: &Ref<KitHouse>) -> Ref<InteriorPlan> {
let mut got: Ref<WindowRooms_Planned> = (*WindowRooms_Plans.p()).GetValue(h, |k: &Ref<KitHouse>| -> Ref<WindowRooms_Planned> { let mut t0: i64 = terraforge_rt::par::GetTimestamp();
{
let mut __ret1: Ref<WindowRooms_Planned> = zero();
let __f = terraforge_rt::par::try_(|| -> i32 {
{
let mut __ret2: Ref<WindowRooms_Planned> = zero();
match terraforge_rt::par::try_(|| -> i32 {
let mut n: i32 = (*(*k).Poly.p()).Length();
let mut front: i32 = (if (*(*k).Reversed.p()) { (((((n - 2i32) - (*(*k).Front.p())) % n) + n) % n) } else { (*(*k).Front.p()) });
{ __ret2 = { let mut __o3 = WindowRooms_Planned::make(); (*__o3.Plan.p()) = InteriorPlanner::Plan(&((*(*k).B.p()).clone()), front, Facade::Hash((*(*(*k).B.p()).C.p())), true);__o3 }; return 1i32; };

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { { __ret1 = __ret2; return 1i32; }; }
Ok(_) => unreachable!(),
Err(__e) => {
{
{ __ret1 = { let mut __o4 = WindowRooms_Planned::make(); (*__o4.Plan.p()) = zero::<Ref<InteriorPlan>>();__o4 }; return 1i32; };
}
}
}
}

0i32
});
interlocked_i64(WindowRooms__planned.p()).fetch_add(1, SeqCst).wrapping_add(1);
{ let __n = (terraforge_rt::par::GetTimestamp() - t0); interlocked_i64(WindowRooms__ticks.p()).fetch_add(__n, SeqCst).wrapping_add(__n) };
match __f {
Ok(0i32) => {}
Ok(1i32) => { return __ret1; }
Ok(_) => unreachable!(),
Err(__e) => terraforge_rt::par::rethrow(__e),
}
}

unreachable!()
 });
return (*got.Plan.p()).clone();

unreachable!()
}
/// WindowRooms.cs:61
pub unsafe fn Pack(h: &Ref<KitHouse>, at: NVector2, inward: NVector2, st: i32) -> u32 {
if (((*h).is_null())) || (inward.LengthSquared() < 1E-06f32) {
return 0u32;
}
let mut p: Ref<InteriorPlan> = WindowRooms::PlanOf(h);
if (((p.is_null())) || (st < 0i32)) || (st >= (*p.Storeys.p()).Count()) {
return 0u32;
}
let mut sp: Ref<StoreyPlan> = (*(*p.Storeys.p()).at(st)).clone();
let mut probe: NVector2 = (at + (inward * 0.65f32));
let mut along: NVector2 = NVector2::new((inward.Y), (-(inward.X)));
let mut best: i32 = (-1i32);
let mut bestD: f32 = f32::MAX;
{
let mut i: i32 = 0i32;
'l1: while i < (*sp.Rooms.p()).Count() {
'c1: {
let mut poly: Arr<NVector2> = (*(*(*sp.Rooms.p()).at(i)).Poly.p()).clone();
if ((poly.is_null())) || (poly.Length() < 3i32) {
break 'c1;
}
let mut w: Arr<NVector2> = Arr::<NVector2>::new(poly.Length());
{
let mut k: i32 = 0i32;
'l2: while k < poly.Length() {
(*w.at(k)) = InteriorPlan::ToPlan(&*p, (*poly.at(k)));
k += 1;
}
}
if WindowRooms::Inside(&w, probe) {
best = i;
bestD = 0f32;
break 'l1;
}
let mut d: f32 = WindowRooms::EdgeDist(&w, probe);
if d < bestD {
bestD = d;
best = i;
}
}
i += 1;
}
}
if (best < 0i32) || (bestD > 0.8f32) {
return 0u32;
}
let mut rp: Arr<NVector2> = (*(*(*sp.Rooms.p()).at(best)).Poly.p()).clone();
let mut a0: f32 = f32::MAX;
let mut a1: f32 = f32::MIN;
let mut dMax: f32 = 0f32;
{
let __a3 = &rp;
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut q: NVector2 = (*__x3);
let mut g: NVector2 = (InteriorPlan::ToPlan(&*p, q) - at);
let mut a: f32 = NVector2::Dot(g, along);
let mut d: f32 = NVector2::Dot(g, inward);
a0 = m::minf(a0, a);
a1 = m::maxf(a1, a);
dMax = m::maxf(dMax, d);
}
}
let mut depth: f32 = m::clampf((dMax - 0.15f32), 1.2f32, 12.7f32);
let mut width: f32 = m::clampf((a1 - a0), 1.2f32, 12.7f32);
let mut mid: f32 = m::clampf(((a0 + a1) / 2f32), (-6.3f32), 6.3f32);
let mut wood: bool = (*(*h).Wood.p());
let mut tiles: bool = ((st == 0i32) && (!wood));
let mut dark: bool = (((!tiles) && (!wood)) && (((*(*(*h).B.p()).District.p()) == District::HighTown) || ((*(*(*h).B.p()).Kind.p()) == BuildingKind::Landmark)));
let mut flags: u32 = ((((1u32 | (if tiles { 2u32 } else { 0u32 })) | (if dark { 4u32 } else { 0u32 })) | ((InteriorBuilder::TileTintIndex((*(*(*h).B.p()).C.p())) as u32) << 3i32)) | ((((((best * 7i32) + (st * 3i32)) + 1i32) as u32) % 4u32) << 6i32));
let mut bx: u32 = (m::clampi(m::f32_i32(((depth / 0.05f32).round_ties_even())), 0i32, 255i32) as u32);
let mut by: u32 = (m::clampi(m::f32_i32(((width / 0.05f32).round_ties_even())), 0i32, 255i32) as u32);
let mut bz: u32 = (m::clampi(m::f32_i32(((128f32 + (mid / 0.05f32)).round_ties_even())), 0i32, 255i32) as u32);
return (((bx | (by << 8i32)) | (bz << 16i32)) | ((flags & 255u32) << 24i32));

unreachable!()
}
/// WindowRooms.cs:105
#[inline]
pub unsafe fn FurnitureKind(piece: &Str) -> i32 {
{ let __w1 = (*piece).clone(); if (!__w1.is_null() && (__w1 == s!("f_table"))) { 1i32 } else if (!__w1.is_null() && (__w1 == s!("f_bed"))) { 2i32 } else if (!__w1.is_null() && (__w1 == s!("f_chest"))) { 3i32 } else if (!__w1.is_null() && (__w1 == s!("f_cupboard"))) { 4i32 } else if (!__w1.is_null() && (__w1 == s!("f_shelf"))) { 5i32 } else if (!__w1.is_null() && (__w1 == s!("f_counter"))) { 6i32 } else if (!__w1.is_null() && (__w1 == s!("f_bench"))) { 7i32 } else if (!__w1.is_null() && (__w1 == s!("f_hearth"))) { 8i32 } else if (!__w1.is_null() && (__w1 == s!("f_hearth_small"))) { 8i32 } else if (!__w1.is_null() && (__w1 == s!("f_pew"))) { 9i32 } else if (!__w1.is_null() && (__w1 == s!("f_altar"))) { 10i32 } else if (!__w1.is_null() && (__w1 == s!("f_sacks"))) { 11i32 } else if (!__w1.is_null() && (__w1 == s!("f_nightstand"))) { 12i32 } else { 0i32 } }
}
/// WindowRooms.cs:117
pub unsafe fn PackMore(h: &Ref<KitHouse>, at: NVector2, inward: NVector2, st: i32) -> Vector4 {
if (((*h).is_null())) || (inward.LengthSquared() < 1E-06f32) {
return zero::<Vector4>();
}
let mut p: Ref<InteriorPlan> = WindowRooms::PlanOf(h);
if (((p.is_null())) || (st < 0i32)) || (st >= (*p.Storeys.p()).Count()) {
return zero::<Vector4>();
}
let mut sp: Ref<StoreyPlan> = (*(*p.Storeys.p()).at(st)).clone();
let mut probe: NVector2 = (at + (inward * 0.65f32));
let mut along: NVector2 = NVector2::new((inward.Y), (-(inward.X)));
let mut best: i32 = (-1i32);
let mut bestD: f32 = f32::MAX;
let mut room: Arr<NVector2> = zero::<Arr<NVector2>>();
{
let mut i: i32 = 0i32;
'l1: while i < (*sp.Rooms.p()).Count() {
'c1: {
let mut poly: Arr<NVector2> = (*(*(*sp.Rooms.p()).at(i)).Poly.p()).clone();
if ((poly.is_null())) || (poly.Length() < 3i32) {
break 'c1;
}
let mut w: Arr<NVector2> = Arr::<NVector2>::new(poly.Length());
{
let mut k: i32 = 0i32;
'l2: while k < poly.Length() {
(*w.at(k)) = InteriorPlan::ToPlan(&*p, (*poly.at(k)));
k += 1;
}
}
if WindowRooms::Inside(&w, probe) {
best = i;
bestD = 0f32;
room = w.clone();
break 'l1;
}
let mut d: f32 = WindowRooms::EdgeDist(&w, probe);
if d < bestD {
bestD = d;
best = i;
room = w.clone();
}
}
i += 1;
}
}
if ((best < 0i32) || (bestD > 0.8f32)) || ((room.is_null())) {
return zero::<Vector4>();
}
let mut a0: f32 = f32::MAX;
let mut a1: f32 = f32::MIN;
let mut dMax: f32 = 0f32;
{
let __a3 = &(room.clone());
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut q: NVector2 = (*__x3);
let mut g: NVector2 = (q - at);
let mut a: f32 = NVector2::Dot(g, along);
let mut d: f32 = NVector2::Dot(g, inward);
a0 = m::minf(a0, a);
a1 = m::maxf(a1, a);
dMax = m::maxf(dMax, d);
}
}
let mut Inset: f32 = 0.15f32;
#[inline]
unsafe fn B(v: f32, unit: f32, zero_: f32) -> u32 {
(m::clampi(m::f32_i32(((zero_ + (v / unit)).round_ties_even())), 1i32, 255i32) as u32)
}
let mut backPacked: f32 = 0f32;
let mut bestOff: f32 = f32::MAX;
let mut n: i32 = (*p.Outline.p()).Length();
{
let __a4 = &(*p.Openings.p());
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut hole: Ref<Hole> = (*__x4).clone();
if (((*hole.Storey.p()) != st) || ((*hole.Edge.p()) < 0i32)) || ((*hole.Edge.p()) >= n) {
continue 'l4;
}
let mut e0: NVector2 = (*(*p.Outline.p()).at((*hole.Edge.p())));
let mut e1: NVector2 = (*(*p.Outline.p()).at((((*hole.Edge.p()) + 1i32) % n)));
let mut dir: NVector2 = (e1 - e0);
if dir.LengthSquared() < 1E-06f32 {
continue 'l4;
}
let mut c: NVector2 = (InteriorPlan::ToPlan(&*p, (e0 + (NVector2::Normalize(dir) * (*hole.At.p())))) - at);
let mut dd: f32 = NVector2::Dot(c, inward);
let mut aa: f32 = NVector2::Dot(c, along);
if ((m::absf((dd - (dMax + (*p.Wall.p())))) > 0.6f32) || (aa < (a0 - 0.1f32))) || (aa > (a1 + 0.1f32)) {
continue 'l4;
}
let mut off: f32 = m::absf((aa - ((a0 + a1) / 2f32)));
if off >= bestOff {
continue 'l4;
}
bestOff = off;
let mut sill: u32 = (m::clampi(m::f32_i32((((*hole.Sill.p()) / 0.1f32).round_ties_even())), 0i32, 15i32) as u32);
let mut head: u32 = (m::clampi(m::f32_i32(((((*hole.Head.p()) - 1.5f32) / 0.1f32).round_ties_even())), 0i32, 15i32) as u32);
backPacked = ((((B(aa, 0.05f32, 128f32) | (B((*hole.Width.p()), 0.05f32, 0f32) << 8i32)) | (sill << 16i32)) | (head << 20i32)) as f32);
}
}
let mut picked: List<(f32, f32)> = ListV::<(f32, f32)>::new();
{
let __a5 = &(*sp.Items.p());
let mut __i5 = 0i32;
'l5: while __i5 < __a5.Count() {
let __x5 = __a5.at(__i5);
__i5 += 1;
let mut it: Ref<Item> = (*__x5).clone();
let mut kind: i32 = WindowRooms::FurnitureKind(&(*it.Piece.p()));
if kind == 0i32 {
continue 'l5;
}
let mut f: NVector2 = (((*p.Ax.p()) * (*it.Facing.p()).X) + ((*p.Ay.p()) * (*it.Facing.p()).Y));
if f.LengthSquared() < 1E-06f32 {
continue 'l5;
}
f = NVector2::Normalize(f);
let mut cpl: NVector2 = (InteriorPlan::ToPlan(&*p, (*it.P.p())) + (if (*it.Back.p()) { (f * ((*it.D.p()) / 2f32)) } else { NVector2::Zero }));
if !WindowRooms::Inside(&room, cpl) {
continue 'l5;
}
let mut g: NVector2 = (cpl - at);
let mut aa: f32 = NVector2::Dot(g, along);
let mut dd: f32 = (NVector2::Dot(g, inward) - 0.15f32);
if dd <= 0.1f32 {
continue 'l5;
}
let mut turned: bool = (m::absf(NVector2::Dot(f, inward)) < 0.7f32);
let mut v: u32 = (((B(aa, 0.05f32, 128f32) | (B(dd, 0.05f32, 0f32) << 8i32)) | ((kind as u32) << 16i32)) | (if turned { 4194304u32 } else { 0u32 }));
picked.Add((((*it.W.p()) * (*it.D.p())), (v as f32)));
}
}
picked.Sort_by(|x_: &(f32, f32), y_: &(f32, f32)| -> i32 { let mut x: (f32, f32) = *x_;
let mut y: (f32, f32) = *y_;
y.0.cmp_(&(x.0))
 });
#[inline]
unsafe fn I(picked: &List<(f32, f32)>, k: i32) -> f32 {
(if k < (*picked).Count() { (*(*picked).at(k)).1 } else { 0f32 })
}
return Vector4::new(backPacked, I(&picked, 0i32), I(&picked, 1i32), I(&picked, 2i32));

unreachable!()
}
/// WindowRooms.cs:192
#[inline]
pub unsafe fn Inside(poly: &Arr<NVector2>, q: NVector2) -> bool {
let mut inside: bool = false;
{
let mut i: i32 = 0i32;
let mut j: i32 = ((*poly).Length() - 1i32);
'l1: while i < (*poly).Length() {
if (((*(*poly).at(i)).Y > q.Y) != ((*(*poly).at(j)).Y > q.Y)) && (q.X < (((((*(*poly).at(j)).X - (*(*poly).at(i)).X) * (q.Y - (*(*poly).at(i)).Y)) / ((*(*poly).at(j)).Y - (*(*poly).at(i)).Y)) + (*(*poly).at(i)).X)) {
inside = (!inside);
}
j = { let __i2 = i; i = __i2 + 1; __i2 };
}
}
return inside;

unreachable!()
}
/// WindowRooms.cs:200
#[inline]
pub unsafe fn EdgeDist(poly: &Arr<NVector2>, q: NVector2) -> f32 {
let mut best: f32 = f32::MAX;
{
let mut i: i32 = 0i32;
'l1: while i < (*poly).Length() {
{
let mut a: NVector2 = (*(*poly).at(i));
let mut ab: NVector2 = ((*(*poly).at(((i + 1i32) % (*poly).Length()))) - a);
let mut u: f32 = m::clampf((NVector2::Dot((q - a), ab) / m::maxf((ab.LengthSquared()), (1E-09f32))), 0f32, 1f32);
best = m::minf(best, NVector2::Distance(q, (a + (ab * u))));
}
i += 1;
}
}
return best;

unreachable!()
}
}
