//! Logic/Interiors/InteriorPlanner.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// InteriorPlanner.cs:16
pub struct InteriorPlanner {}

impl InteriorPlanner {
/// InteriorPlanner.cs:26
pub unsafe fn Plan(b: &Ref<Building>, mut front: i32, seed: u32, furnish: bool) -> Ref<InteriorPlan> {
let __t1 = Facade::Storeys(b); let mut floors: i32 = __t1.0;
let mut storey: f32 = __t1.1;
let mut wood: bool = __t1.2;

let mut rng: Random = RandomV::new(((seed ^ 1540483477u32) as i32));
let mut p: Ref<InteriorPlan> = { let mut __o2 = InteriorPlan::make(); (*__o2.Wood.p()) = wood;(*__o2.Storey.p()) = storey;(*__o2.Floors.p()) = floors;(*__o2.Wall.p()) = (if wood { 0.1f32 } else { 0.4f32 });__o2 };
let mut corners: Arr<NVector2> = Building::Corners(&*(*b), 0f32);
let mut ax: NVector2 = (if (*(*b).Dir.p()).LengthSquared() > 1E-06f32 { NVector2::Normalize((*(*b).Dir.p())) } else { NVector2::new(1f32, 0f32) });
let mut ay: NVector2 = NVector2::new((-(ax.Y)), (ax.X));
if (!((*(*b).Poly.p()).is_null())) && (corners.Length() >= 3i32) {
let mut sides: List<(NVector2, f32)> = ListV::<(NVector2, f32)>::new();
{
let mut i: i32 = 0i32;
'l3: while i < corners.Length() {
{
let mut d: NVector2 = ((*corners.at(((i + 1i32) % corners.Length()))) - (*corners.at(i)));
if d.Length() >= 1.5f32 {
sides.Add((NVector2::Normalize(d), d.Length()));
}
}
i += 1;
}
}
sides.Sort_by(|x_: &(NVector2, f32), y_: &(NVector2, f32)| -> i32 { let mut x: (NVector2, f32) = *x_;
let mut y: (NVector2, f32) = *y_;
y.1.cmp_(&(x.1))
 });
let mut bestA: f32 = (-1f32);
let mut tried: List<NVector2> = ListV::<NVector2>::new();
{
let __a4 = &sides;
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut u: NVector2 = (*__x4).0;

if tried.Exists(|o_: &NVector2| -> bool { let mut o: NVector2 = *o_;
((m::absf(NVector2::Dot(o, u)) > 0.996f32) || (m::absf(InteriorPlanner::Cross(o, u)) > 0.996f32))
 }) {
continue 'l4;
}
tried.Add(u);
let mut v: NVector2 = NVector2::new((-(u.Y)), (u.X));
let mut loc: Arr<NVector2> = Arr::<NVector2>::new(corners.Length());
{
let mut i: i32 = 0i32;
'l5: while i < corners.Length() {
(*loc.at(i)) = NVector2::new(NVector2::Dot((*corners.at(i)), u), NVector2::Dot((*corners.at(i)), v));
i += 1;
}
}
if InteriorPlanner::Area(&loc) < 0f32 {
(loc.clone()).slice_mut().reverse();
}
let __t6 = InteriorPlanner::Inscribed(&InteriorPlanner::Inset(&InteriorPlanner::Simplify(&loc), (*p.Wall.p()))); let mut x0: f32 = __t6.0;
let mut y0: f32 = __t6.1;
let mut x1: f32 = __t6.2;
let mut y1: f32 = __t6.3;

let mut area: f32 = ((x1 - x0) * (y1 - y0));
if area > (bestA + 0.5f32) {
bestA = area;
ax = u;
}
}
}
ay = NVector2::new((-(ax.Y)), (ax.X));
}
let mut minx: f32 = f32::MAX;
let mut miny: f32 = f32::MAX;
let mut maxx: f32 = f32::MIN;
let mut maxy: f32 = f32::MIN;
{
let __a7 = &corners;
let __n7 = __a7.Length();
let mut __i7 = 0i32;
'l7: while __i7 < __n7 {
let __x7 = __a7.ptr().add(__i7 as usize);
__i7 += 1;
let mut c: NVector2 = (*__x7);
let mut x: f32 = NVector2::Dot((c - (*corners.at(0i32))), ax);
let mut y: f32 = NVector2::Dot((c - (*corners.at(0i32))), ay);
minx = m::minf(minx, x);
miny = m::minf(miny, y);
maxx = m::maxf(maxx, x);
maxy = m::maxf(maxy, y);
}
}
(*p.Ax.p()) = ax;
(*p.Ay.p()) = ay;
(*p.Origin.p()) = (((*corners.at(0i32)) + (ax * minx)) + (ay * miny));
(*p.W.p()) = (maxx - minx);
(*p.D.p()) = (maxy - miny);
let mut outline: Arr<NVector2> = Arr::<NVector2>::new(corners.Length());
{
let mut i: i32 = 0i32;
'l8: while i < corners.Length() {
(*outline.at(i)) = NVector2::new((NVector2::Dot(((*corners.at(i)) - (*corners.at(0i32))), ax) - minx), (NVector2::Dot(((*corners.at(i)) - (*corners.at(0i32))), ay) - miny));
i += 1;
}
}
let mut n: i32 = outline.Length();
if InteriorPlanner::Area(&outline) < 0f32 {
(outline.clone()).slice_mut().reverse();
front = (((((n - 2i32) - front) % n) + n) % n);
}
put_in(&raw mut (*p.Outline.p()), p.is_shared(), outline.clone());
(*p.Front.p()) = m::clampi(front, 0i32, (n - 1i32));
{
let mut e: i32 = 0i32;
'l9: while e < n {
{
let mut len: f32 = NVector2::Distance((*outline.at(e)), (*outline.at(((e + 1i32) % n))));
let mut isFront: bool = (e == (*p.Front.p()));
let mut w: i32 = Facade::Openings(isFront, len);
let mut psy: f32 = (if wood { 1f32 } else { (storey / 3f32) });
{
let mut st: i32 = 0i32;
'l10: while st < floors {
{
{
let mut i: i32 = 0i32;
'l11: while i < w {
'c11: {
let mut k: OpeningKind = Facade::Kind(b, isFront, i, w, st, wood);
if k == OpeningKind::None {
break 'c11;
}
let __t12 = Facade::Hole(k, wood, ((*(*b).Kind.p()) == BuildingKind::Warehouse)); let mut x0: f32 = __t12.0;
let mut x1: f32 = __t12.1;
let mut sill: f32 = __t12.2;
let mut head: f32 = __t12.3;

(*p.Openings.p()).Add(({ let mut __o13 = Hole::make(); (*__o13.Edge.p()) = e;(*__o13.Storey.p()) = st;(*__o13.Index.p()) = i;(*__o13.At.p()) = Facade::Centre(len, i, w);(*__o13.Width.p()) = (x1 - x0);(*__o13.Sill.p()) = (sill * psy);(*__o13.Head.p()) = (head * psy);(*__o13.Kind.p()) = k;__o13 }));
}
i += 1;
}
}
}
st += 1;
}
}
}
e += 1;
}
}
let mut rect: bool = ((((*(*b).Poly.p()).is_null())) && (n == 4i32));
let mut small: bool = (wood || { let __m14 = (*(*b).Kind.p()); ((__m14 == BuildingKind::Hut) || (__m14 == BuildingKind::Shed)) });
if rect && (!small) {
if (*(*b).Kind.p()) == BuildingKind::Landmark {
put_in(&raw mut (*p.Kind.p()), p.is_shared(), s!("église"));
InteriorPlanner::Nave(&p, &rng);
} else if (*(*b).Kind.p()) == BuildingKind::Warehouse {
put_in(&raw mut (*p.Kind.p()), p.is_shared(), s!("entrepôt"));
InteriorPlanner::Warehouse(&p, &rng);
} else {
put_in(&raw mut (*p.Kind.p()), p.is_shared(), s!("maison"));
InteriorPlanner::House(&p, b, &InteriorPlanner_Front::new(&p), &rng, furnish);
}
return p;
}
let mut f: Ref<InteriorPlanner_Front> = (if rect { InteriorPlanner_Front::new(&p) } else { InteriorPlanner::Core(&p) });
if ((((!rect) && (!small)) && ((*(*b).Kind.p()) == BuildingKind::House)) && (m::minf((*f.A.p()), (*f.B.p())) >= 2.4f32)) && (((*f.A.p()) * (*f.B.p())) >= 12f32) {
put_in(&raw mut (*p.Kind.p()), p.is_shared(), s!("maison"));
InteriorPlanner::House(&p, b, &f, &rng, furnish);
} else {
put_in(&raw mut (*p.Kind.p()), p.is_shared(), (if (*(*b).Stilts.p()) { s!("maison sur pilotis") } else { (if wood { s!("case") } else { (if (*(*b).Kind.p()) == BuildingKind::Warehouse { s!("entrepôt") } else { s!("bâtiment") }) }) }));
InteriorPlanner::OneRoomIn(&p, b, &f, &rng, furnish);
}
return p;

unreachable!()
}
}
/// InteriorPlanner.cs:118
pub struct InteriorPlanner_Front {
pub T: F<f32>,
pub A: F<f32>,
pub B: F<f32>,
pub W: F<f32>,
pub D: F<f32>,
pub SX: F<f32>,
pub SY: F<f32>,
pub F: F<i32>,
pub Inner: F<Arr<NVector2>>,
pub Open: F<Arr<bool>>,
pub Annex: F<Arr<bool>>,
}
impl Body for InteriorPlanner_Front {
fn mark(&self, r: &mut Region) { self.Inner.mark(r); self.Open.mark(r); self.Annex.mark(r); }
}
impl InteriorPlanner_Front {
pub unsafe fn make() -> Ref<InteriorPlanner_Front> {
let __o: Ref<InteriorPlanner_Front> = Ref::new(zero());
*__o.Open.p() = Arr::<bool>::new(4i32);
*__o.Annex.p() = Arr::<bool>::new(4i32);
__o
}
}

impl InteriorPlanner_Front {
/// InteriorPlanner.cs:125
#[inline]
pub unsafe fn new(p: &Ref<InteriorPlan>) -> Ref<InteriorPlanner_Front> {
let __made: Ref<InteriorPlanner_Front> = InteriorPlanner_Front::make();
let this: &InteriorPlanner_Front = &*__made;
(*this.T.p()) = (*(*p).Wall.p());
(*this.W.p()) = (*(*p).W.p());
(*this.D.p()) = (*(*p).D.p());
(*this.F.p()) = (*(*p).Front.p());
(*this.A.p()) = ((if ((*this.F.p()) % 2i32) == 0i32 { (*this.W.p()) } else { (*this.D.p()) }) - (2f32 * (*this.T.p())));
(*this.B.p()) = ((if ((*this.F.p()) % 2i32) == 0i32 { (*this.D.p()) } else { (*this.W.p()) }) - (2f32 * (*this.T.p())));
__made
}
/// InteriorPlanner.cs:132
pub unsafe fn new_2(w: f32, d: f32, f: i32, sx: f32, sy: f32, inner: &Arr<NVector2>) -> Ref<InteriorPlanner_Front> {
let __made: Ref<InteriorPlanner_Front> = InteriorPlanner_Front::make();
let this: &InteriorPlanner_Front = &*__made;
(*this.T.p()) = 0f32;
(*this.W.p()) = w;
(*this.D.p()) = d;
(*this.F.p()) = f;
(*this.SX.p()) = sx;
(*this.SY.p()) = sy;
put_in(&raw mut (*this.Inner.p()), shared_in(this), (*inner).clone());
(*this.A.p()) = (if ((*this.F.p()) % 2i32) == 0i32 { (*this.W.p()) } else { (*this.D.p()) });
(*this.B.p()) = (if ((*this.F.p()) % 2i32) == 0i32 { (*this.D.p()) } else { (*this.W.p()) });
{
let mut side: i32 = 0i32;
'l1: while side < 4i32 {
{
{
let mut k: i32 = 1i32;
'l2: while (k <= 9i32) && (!(*(*this.Open.p()).at(side))) {
{
let mut t: f32 = ((k as f32) / 10f32);
let mut q: NVector2 = { let __w3 = side; if (__w3 == 0i32) { InteriorPlanner_Front::L(this, ((*this.A.p()) * t), 0f32) } else if (__w3 == 1i32) { InteriorPlanner_Front::L(this, (*this.A.p()), ((*this.B.p()) * t)) } else if (__w3 == 2i32) { InteriorPlanner_Front::L(this, ((*this.A.p()) * t), (*this.B.p())) } else { InteriorPlanner_Front::L(this, 0f32, ((*this.B.p()) * t)) } };
if InteriorPlanner::EdgeDist(inner, q) > 0.25f32 {
(*(*this.Open.p()).at(side)) = true;
}
}
k += 2i32;
}
}
}
side += 1;
}
}
__made
}
/// InteriorPlanner.cs:148
#[inline]
pub unsafe fn L(this: &InteriorPlanner_Front, a: f32, b: f32) -> NVector2 {
{ let __w1 = (*this.F.p()); if (__w1 == 0i32) { NVector2::new((((*this.SX.p()) + (*this.T.p())) + a), (((*this.SY.p()) + (*this.T.p())) + b)) } else if (__w1 == 1i32) { NVector2::new(((((*this.SX.p()) + (*this.W.p())) - (*this.T.p())) - b), (((*this.SY.p()) + (*this.T.p())) + a)) } else if (__w1 == 2i32) { NVector2::new(((((*this.SX.p()) + (*this.W.p())) - (*this.T.p())) - a), ((((*this.SY.p()) + (*this.D.p())) - (*this.T.p())) - b)) } else { NVector2::new((((*this.SX.p()) + (*this.T.p())) + b), ((((*this.SY.p()) + (*this.D.p())) - (*this.T.p())) - a)) } }
}
/// InteriorPlanner.cs:156
#[inline]
pub unsafe fn Inv(this: &InteriorPlanner_Front, q: NVector2) -> (f32, f32) {
let mut x: f32 = (q.X - (*this.SX.p()));
let mut y: f32 = (q.Y - (*this.SY.p()));
return { let __w1 = (*this.F.p()); if (__w1 == 0i32) { ((x - (*this.T.p())), (y - (*this.T.p()))) } else if (__w1 == 1i32) { ((y - (*this.T.p())), (((*this.W.p()) - (*this.T.p())) - x)) } else if (__w1 == 2i32) { ((((*this.W.p()) - (*this.T.p())) - x), (((*this.D.p()) - (*this.T.p())) - y)) } else { ((((*this.D.p()) - (*this.T.p())) - y), (x - (*this.T.p()))) } };

unreachable!()
}
/// InteriorPlanner.cs:169
#[inline]
pub unsafe fn Place(this: &InteriorPlanner_Front, q: NVector2) -> (i32, f32, f32) {
InteriorPlanner_Front::Place_2(this, q, 0f32, 0f32, (*this.A.p()), (*this.B.p()))
}
/// InteriorPlanner.cs:170
#[inline]
pub unsafe fn Place_2(this: &InteriorPlanner_Front, q: NVector2, a0: f32, b0: f32, a1: f32, b1: f32) -> (i32, f32, f32) {
let __t1 = InteriorPlanner_Front::Inv(this, q); let mut a: f32 = __t1.0;
let mut b: f32 = __t1.1;

let mut side: i32 = 0i32;
let mut outBy: f32 = (b0 - b);
if (a - a1) > outBy {
side = 1i32;
outBy = (a - a1);
}
if (b - b1) > outBy {
side = 2i32;
outBy = (b - b1);
}
if (a0 - a) > outBy {
side = 3i32;
outBy = (a0 - a);
}
return (side, (if (side % 2i32) == 0i32 { m::clampf(a, a0, a1) } else { m::clampf(b, b0, b1) }), outBy);

unreachable!()
}
/// InteriorPlanner.cs:180
#[inline]
pub unsafe fn Dir(this: &InteriorPlanner_Front, da: f32, db: f32) -> NVector2 {
{ let __w1 = (*this.F.p()); if (__w1 == 0i32) { NVector2::new(da, db) } else if (__w1 == 1i32) { NVector2::new((-db), da) } else if (__w1 == 2i32) { NVector2::new((-da), (-db)) } else { NVector2::new(db, (-da)) } }
}
/// InteriorPlanner.cs:189
#[inline]
pub unsafe fn Edge(this: &InteriorPlanner_Front, side: i32) -> i32 {
(((*this.F.p()) + side) % 4i32)
}
/// InteriorPlanner.cs:192
#[inline]
pub unsafe fn Along(this: &InteriorPlanner_Front, side: i32, at: f32) -> f32 {
{ let __w1 = side; if (__w1 == 0i32) { (at - (*this.T.p())) } else if (__w1 == 1i32) { (at - (*this.T.p())) } else if (__w1 == 2i32) { (((*this.A.p()) + (*this.T.p())) - at) } else { (((*this.B.p()) + (*this.T.p())) - at) } }
}
}
/// InteriorPlanner.cs:203
pub struct InteriorPlanner_FRoom {
pub Kind: F<RoomKind>,
pub A0: F<f32>,
pub B0: F<f32>,
pub A1: F<f32>,
pub B1: F<f32>,
pub Doors: F<List<(i32, f32, f32)>>,
pub Windows: F<List<(i32, f32, f32, f32)>>,
pub Poly: F<Arr<NVector2>>,
pub Kinds: F<Arr<i32>>,
}
impl Body for InteriorPlanner_FRoom {
fn mark(&self, r: &mut Region) { self.Doors.mark(r); self.Windows.mark(r); self.Poly.mark(r); self.Kinds.mark(r); }
}
impl InteriorPlanner_FRoom {
pub unsafe fn make() -> Ref<InteriorPlanner_FRoom> {
let __o: Ref<InteriorPlanner_FRoom> = Ref::new(zero());
*__o.Doors.p() = ListV::<(i32, f32, f32)>::new();
*__o.Windows.p() = ListV::<(i32, f32, f32, f32)>::new();
__o
}
}

impl InteriorPlanner_FRoom {
/// InteriorPlanner.cs:211
#[inline]
pub unsafe fn get_Wd(this: &InteriorPlanner_FRoom) -> f32 {
((*this.A1.p()) - (*this.A0.p()))
}
/// InteriorPlanner.cs:212
#[inline]
pub unsafe fn get_Dp(this: &InteriorPlanner_FRoom) -> f32 {
((*this.B1.p()) - (*this.B0.p()))
}
/// InteriorPlanner.cs:213
#[inline]
pub unsafe fn get_Area(this: &InteriorPlanner_FRoom) -> f32 {
(InteriorPlanner_FRoom::get_Wd(this) * InteriorPlanner_FRoom::get_Dp(this))
}
/// InteriorPlanner.cs:214
#[inline]
pub unsafe fn new(k: RoomKind, a0: f32, b0: f32, a1: f32, b1: f32) -> Ref<InteriorPlanner_FRoom> {
let __made: Ref<InteriorPlanner_FRoom> = InteriorPlanner_FRoom::make();
let this: &InteriorPlanner_FRoom = &*__made;
(*this.Kind.p()) = k;
(*this.A0.p()) = a0;
(*this.B0.p()) = b0;
(*this.A1.p()) = a1;
(*this.B1.p()) = b1;
__made
}
}
/// InteriorPlanner.cs:217
#[derive(Clone, Copy)]
#[repr(C)]
pub struct InteriorPlanner_Box {
pub A0: f32,
pub B0: f32,
pub A1: f32,
pub B1: f32,
}
impl Val for InteriorPlanner_Box {
const PLAIN: bool = true;
}
impl InteriorPlanner_Box {
pub unsafe fn make() -> InteriorPlanner_Box {
let mut __o: InteriorPlanner_Box = zero();
__o
}
}

impl InteriorPlanner_Box {
/// InteriorPlanner.cs:220
#[inline]
pub unsafe fn new(a0: f32, b0: f32, a1: f32, b1: f32) -> InteriorPlanner_Box {
let mut __made: InteriorPlanner_Box = InteriorPlanner_Box::make();
let this: *mut InteriorPlanner_Box = &raw mut __made;
(*this).A0 = m::minf(a0, a1);
(*this).B0 = m::minf(b0, b1);
(*this).A1 = m::maxf(a0, a1);
(*this).B1 = m::maxf(b0, b1);
__made
}
/// InteriorPlanner.cs:221
#[inline]
pub unsafe fn Hits(this: *mut InteriorPlanner_Box, o: InteriorPlanner_Box, m_: f32) -> bool {
(((((*this).A0 < (o.A1 + m_)) && (o.A0 < ((*this).A1 + m_))) && ((*this).B0 < (o.B1 + m_))) && (o.B0 < ((*this).B1 + m_)))
}
}
impl InteriorPlanner {
/// InteriorPlanner.cs:225
pub unsafe fn WindowsOf(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, st: i32) {
if !((*(*f).Inner.p()).is_null()) {
InteriorPlanner::OddOpenings(p, f, r, st);
return;
}
{
let __a1 = &(*(*p).Openings.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut h: Ref<Hole> = (*__x1).clone();
if (*h.Storey.p()) != st {
continue 'l1;
}
{
let mut side: i32 = 0i32;
'l2: while side < 4i32 {
'c2: {
if InteriorPlanner_Front::Edge(&*(*f), side) != (*h.Edge.p()) {
break 'c2;
}
let mut at: f32 = InteriorPlanner_Front::Along(&*(*f), side, (*h.At.p()));
let mut onWall: bool = { let __w3 = side; if (__w3 == 0i32) { ((((*(*r).B0.p()) < 0.01f32) && (at > (*(*r).A0.p()))) && (at < (*(*r).A1.p()))) } else if (__w3 == 1i32) { ((((*(*r).A1.p()) > ((*(*f).A.p()) - 0.01f32)) && (at > (*(*r).B0.p()))) && (at < (*(*r).B1.p()))) } else if (__w3 == 2i32) { ((((*(*r).B1.p()) > ((*(*f).B.p()) - 0.01f32)) && (at > (*(*r).A0.p()))) && (at < (*(*r).A1.p()))) } else { ((((*(*r).A0.p()) < 0.01f32) && (at > (*(*r).B0.p()))) && (at < (*(*r).B1.p()))) } };
if !onWall {
break 'c2;
}
if (*h.Kind.p()) == OpeningKind::Door {
(*(*r).Doors.p()).Add((side, at, ((*h.Width.p()) / 2f32)));
} else {
(*(*r).Windows.p()).Add((side, at, ((*h.Width.p()) / 2f32), (*h.Sill.p())));
}
}
side += 1;
}
}
}
}
}
/// InteriorPlanner.cs:251
pub unsafe fn House(p: &Ref<InteriorPlan>, b: &Ref<Building>, f: &Ref<InteriorPlanner_Front>, rng: &Random, furnish: bool) {
let mut A: f32 = (*(*f).A.p());
let mut B: f32 = (*(*f).B.p());
let mut doorA: f32 = (A / 2f32);
let mut doorSide: i32 = 0i32;
let mut doorWall: f32 = 0f32;
{
let __a1 = &(*(*p).Openings.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut h: Ref<Hole> = (*__x1).clone();
if ((*h.Storey.p()) != 0i32) || ((*h.Kind.p()) != OpeningKind::Door) {
continue 'l1;
}
if !((*(*f).Inner.p()).is_null()) {
let mut hp: NVector2 = InteriorPlanner::HolePoint(p, &h);
let __t2 = InteriorPlanner_Front::Place(&*(*f), hp); let mut dside: i32 = __t2.0;
let mut along: f32 = __t2.1;
let mut outBy: f32 = __t2.2;

doorA = m::clampf(along, 0.6f32, (A - 0.6f32));
if (dside == 0i32) && (outBy > ((*(*p).Wall.p()) + 0.6f32)) {
let mut e0: NVector2 = (*(*(*p).Outline.p()).at((*h.Edge.p())));
let mut e1: NVector2 = (*(*(*p).Outline.p()).at((((*h.Edge.p()) + 1i32) % (*(*p).Outline.p()).Length())));
let mut de: NVector2 = NVector2::Normalize((e1 - e0));
let __t3 = InteriorPlanner_Front::Inv(&*(*f), hp); let mut a0: f32 = __t3.0;

let __t4 = InteriorPlanner_Front::Inv(&*(*f), (hp + NVector2::new((de.Y), (-(de.X))))); let mut a1: f32 = __t4.0;

if m::absf((a1 - a0)) > 0.8f32 {
doorSide = (if a1 > a0 { 1i32 } else { (-1i32) });
doorWall = a0;
}
}
} else if (*h.Edge.p()) == InteriorPlanner_Front::Edge(&*(*f), 0i32) {
doorA = InteriorPlanner_Front::Along(&*(*f), 0i32, (*h.At.p()));
}
}
}
let mut shop: bool = { let __m5 = (*(*b).District.p()); ((__m5 == District::Docks) || (__m5 == District::LowerTown)) };
let mut stair: bool = ((*(*p).Floors.p()) > 1i32);
let mut rich: bool = { let __m6 = (*(*b).District.p()); ((__m6 == District::HighTown) || (__m6 == District::Town)) };
let h0: Boxed<f32> = BoxedV::new(0f32);
let h1: Boxed<f32> = BoxedV::new(A);
let narrow: Boxed<bool> = BoxedV::new(((!stair) || (A < 4.62f32)));
if !(*narrow.p()) {
(*h0.p()) = (if doorSide > 0i32 { ((doorWall - (*(*p).Wall.p())) - 2.1f32) } else { (if doorSide < 0i32 { (doorWall + (*(*p).Wall.p())) } else { (doorA - 1.05f32) }) });
(*h0.p()) = m::clampf((*h0.p()), 0f32, (A - 2.1f32));
(*h1.p()) = ((*h0.p()) + 2.1f32);
if ((*h0.p()) - 0.06f32) < 2.4f32 {
(*h0.p()) = 0f32;
}
if (A - ((*h1.p()) + 0.06f32)) < 2.4f32 {
(*h1.p()) = A;
}
if ((*h0.p()) <= 0f32) && ((*h1.p()) >= A) {
(*narrow.p()) = true;
}
}
if !(*narrow.p()) {
#[inline]
unsafe fn Hits(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>, B: f32, A: f32, a0: f32, a1: f32) -> f32 {
((if a0 > 0f32 { InteriorPlanner::OpeningHit(p, f, true, a0, 0f32, B) } else { 0f32 }) + (if a1 < A { InteriorPlanner::OpeningHit(p, f, true, a1, 0f32, B) } else { 0f32 }))
}
if Hits(p, f, B, A, (*h0.p()), (*h1.p())) > 0f32 {
let mut half: f32 = 0.55f32;
{
let __a7 = &(*(*p).Openings.p());
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut h: Ref<Hole> = (*__x7).clone();
if ((*h.Storey.p()) == 0i32) && ((*h.Kind.p()) == OpeningKind::Door) {
half = ((*h.Width.p()) / 2f32);
}
}
}
let mut bestCost: f32 = (Hits(p, f, B, A, (*h0.p()), (*h1.p())) * 100f32);
let mut n0: f32 = (*h0.p());
let mut n1: f32 = (*h1.p());
{
let mut i0: i32 = (-8i32);
'l8: while i0 <= 8i32 {
{
{
let mut i1: i32 = (-8i32);
'l9: while i1 <= 8i32 {
'c9: {
let mut a0: f32 = (if (*h0.p()) > 0f32 { ((*h0.p()) + ((i0 as f32) * 0.1f32)) } else { 0f32 });
let mut a1: f32 = (if (*h1.p()) < A { ((*h1.p()) + ((i1 as f32) * 0.1f32)) } else { A });
if (((*h0.p()) <= 0f32) && (i0 != 0i32)) || (((*h1.p()) >= A) && (i1 != 0i32)) {
break 'c9;
}
if ((doorSide > 0i32) && (i1 != 0i32)) || ((doorSide < 0i32) && (i0 != 0i32)) {
break 'c9;
}
if ((a1 - a0) < 1.8f32) || ((a1 - a0) > 2.8f32) {
break 'c9;
}
if (a0 > 0f32) && ((a0 - 0.06f32) < 2.4f32) {
break 'c9;
}
if (a1 < A) && ((A - (a1 + 0.06f32)) < 2.4f32) {
break 'c9;
}
if (doorSide == 0i32) && ((((doorA - half) - 0.1f32) < a0) || (((doorA + half) + 0.1f32) > a1)) {
break 'c9;
}
let mut cost: f32 = (((Hits(p, f, B, A, a0, a1) * 100f32) + m::absf((a0 - (*h0.p())))) + m::absf((a1 - (*h1.p()))));
if cost < (bestCost - 0.0001f32) {
bestCost = cost;
n0 = a0;
n1 = a1;
}
}
i1 += 1;
}
}
}
i0 += 1;
}
}
(*h0.p()) = n0;
(*h1.p()) = n1;
}
}
let mut foot: f32 = (if (!(*narrow.p())) && ((((*h0.p()) > 0f32) && ((*h1.p()) < A)) || (!((*(*f).Inner.p()).is_null()))) { 1.8f32 } else { 1.2f32 });
let run: Boxed<f32> = BoxedV::new(m::minf(4f32, ((B - foot) - 0.9f32)));
let mut ladder: bool = ((*run.p()) < 2.2f32);
if ladder {
(*run.p()) = m::maxf(1.2f32, ((B - foot) - 0.6f32));
}
let sa0: Boxed<f32> = BoxedV::new(zero::<f32>());
if !(*narrow.p()) {
(*sa0.p()) = (if (*h0.p()) <= 0f32 { 0f32 } else { (if (*h1.p()) >= A { (A - 1f32) } else { (*h0.p()) }) });
} else {
(*sa0.p()) = (if doorA < (A / 2f32) { (A - 1f32) } else { 0f32 });
}
let mut stairBox: InteriorPlanner_Box = InteriorPlanner_Box::new((*sa0.p()), foot, ((*sa0.p()) + 1f32), (foot + (*run.p())));
let mut splits: List<f32> = ListV::<f32>::new();
let mut sMin: f32 = (if (*narrow.p()) && stair { (((foot + (*run.p())) + 0.9f32) + 0.06f32) } else { 2.8f32 });
if (B >= 6.4f32) && ((B - sMin) >= 2.46f32) {
let mut sideW: f32 = (if (*narrow.p()) { A } else { m::minf((if (*h0.p()) > 0f32 { ((*h0.p()) - 0.06f32) } else { A }), (if (*h1.p()) < A { ((A - (*h1.p())) - 0.06f32) } else { A })) });
let mut roomMax: f32 = m::clampf((1.8f32 * sideW), 3.6f32, 6.5f32);
let mut first: bool = (sMin > 2.8f32);
let mut z0: f32 = (if first { sMin } else { 0f32 });
let mut n: i32 = m::clampi(m::f32_i32((((B - z0) / roomMax).ceil())), (if first { 1i32 } else { 2i32 }), 3i32);
let mut targets: List<f32> = ListV::<f32>::new();
if first {
targets.Add(sMin);
}
{
let mut i: i32 = 1i32;
'l10: while i < n {
targets.Add((z0 + (((B - z0) * (i as f32)) / (n as f32))));
i += 1;
}
}
let mut prev: f32 = 0f32;
{
let mut ti: i32 = 0i32;
'l11: while ti < targets.Count() {
{
let mut jitter: f32 = ((((((*rng).NextDouble() - 0.5f64) as f32) * 0.15f32) * (B - z0)) / (n as f32));
let mut target: f32 = ((*targets.at(ti)) + (if first && (ti == 0i32) { 0f32 } else { jitter }));
let mut lo: f32 = m::maxf(((prev + 2.4f32) + 0.12f32), (if first && (ti == 0i32) { sMin } else { 2.8f32 }));
let mut hi: f32 = ((B - (((targets.Count() - ti) as f32) * 2.52f32)) + 0.06f32);
let mut best: f32 = f32::MAX;
let mut bestS: f32 = (-1f32);
{
let mut sv: f32 = lo;
'l12: while sv <= (hi + 0.001f32) {
'c12: {
if (m::absf((sv - target)) > 1.2f32) && (!(first && (ti == 0i32))) {
break 'c12;
}
let mut cost: f32 = m::absf((sv - target));
cost += 100f32 * InteriorPlanner::OpeningHit(p, f, false, sv, 0f32, A);
if cost < best {
best = cost;
bestS = sv;
}
}
sv += 0.1f32;
}
}
if bestS < 0f32 {
break 'l11;
}
splits.Add(bestS);
prev = bestS;
}
ti += 1;
}
}
}
let mut levels: Arr<List<Ref<InteriorPlanner_FRoom>>> = Arr::<List<Ref<InteriorPlanner_FRoom>>>::new((*(*p).Floors.p()));
let mut halls: Arr<Ref<InteriorPlanner_FRoom>> = Arr::<Ref<InteriorPlanner_FRoom>>::new((*(*p).Floors.p()));
{
let mut st: i32 = 0i32;
'l13: while st < (*(*p).Floors.p()) {
{
let mut rooms: List<Ref<InteriorPlanner_FRoom>> = ListV::<Ref<InteriorPlanner_FRoom>>::new();
let mut hall: Ref<InteriorPlanner_FRoom> = zero::<Ref<InteriorPlanner_FRoom>>();
if !(*narrow.p()) {
hall = InteriorPlanner_FRoom::new((if st == 0i32 { RoomKind::Hall } else { RoomKind::Palier }), (*h0.p()), 0f32, (*h1.p()), B);
rooms.Add((hall.clone()));
if (*h0.p()) > 0f32 {
InteriorPlanner::Side(&rooms, 0f32, ((*h0.p()) - 0.06f32), B, &splits);
}
if (*h1.p()) < A {
InteriorPlanner::Side(&rooms, ((*h1.p()) + 0.06f32), A, B, &splits);
}
} else {
InteriorPlanner::Side(&rooms, 0f32, A, B, &splits);
}
let mut main: List<Ref<InteriorPlanner_FRoom>> = rooms.FindAll(|r: &Ref<InteriorPlanner_FRoom>| -> bool { ((*r) != hall)
 });
main.Sort_by(|x: &Ref<InteriorPlanner_FRoom>, y: &Ref<InteriorPlanner_FRoom>| -> i32 { InteriorPlanner_FRoom::get_Area(&*(*y)).cmp_(&InteriorPlanner_FRoom::get_Area(&*(*x)))
 });
if st == 0i32 {
let mut byDoor: Ref<InteriorPlanner_FRoom> = { let __c14 = main.Find(|r: &Ref<InteriorPlanner_FRoom>| -> bool { ((((*(*r).B0.p()) < 0.01f32) && (doorA >= (*(*r).A0.p()))) && (doorA <= (*(*r).A1.p())))
 }); if __c14.is_null() { main.Find(|r: &Ref<InteriorPlanner_FRoom>| -> bool { ((*(*r).B0.p()) < 0.01f32)
 }) } else { __c14 } };
if !(byDoor.is_null()) {
main.Remove(&byDoor);
main.Insert(0i32, (byDoor.clone()));
}
}
{
let mut i: i32 = 0i32;
'l15: while i < main.Count() {
{
let mut r: Ref<InteriorPlanner_FRoom> = (*main.at(i)).clone();
let mut frontRoom: bool = ((*r.B0.p()) < 0.01f32);
if st == 0i32 {
if shop && frontRoom {
(*r.Kind.p()) = RoomKind::Boutique;
} else if shop {
(*r.Kind.p()) = RoomKind::Reserve;
} else {
(*r.Kind.p()) = (if i == 0i32 { RoomKind::Salle } else { (if i == 1i32 { RoomKind::Cuisine } else { RoomKind::Piece }) });
}
} else if shop && (st == 1i32) {
(*r.Kind.p()) = (if i == 0i32 { RoomKind::Salle } else { (if i == 1i32 { RoomKind::Cuisine } else { RoomKind::Chambre }) });
} else {
(*r.Kind.p()) = (if ((st == 1i32) && (main.Count() >= 3i32)) && (i == 0i32) { RoomKind::Salle } else { RoomKind::Chambre });
}
}
i += 1;
}
}
{
let __a16 = &rooms;
let mut __i16 = 0i32;
'l16: while __i16 < __a16.Count() {
let __x16 = __a16.at(__i16);
__i16 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x16).clone();
InteriorPlanner::WindowsOf(p, f, &r, st);
}
}
put_in(&raw mut (*levels.at(st)), levels.is_shared(), rooms.clone());
put_in(&raw mut (*halls.at(st)), halls.is_shared(), hall.clone());
}
st += 1;
}
}
#[inline]
unsafe fn StairZone(sa0: &Boxed<f32>, foot: f32, run: &Boxed<f32>, p: &Ref<InteriorPlan>, st: i32) -> InteriorPlanner_Box {
InteriorPlanner_Box::new(((*sa0.p()) - 0.1f32), (foot - 0.9f32), (((*sa0.p()) + 1f32) + 0.1f32), ((foot + (*run.p())) + (if st < ((*(*p).Floors.p()) - 1i32) { 0.9f32 } else { 0.1f32 })))
}
#[inline]
unsafe fn FurnZone(sa0: &Boxed<f32>, foot: f32, run: &Boxed<f32>, p: &Ref<InteriorPlan>, st: i32) -> InteriorPlanner_Box {
InteriorPlanner_Box::new(((*sa0.p()) - 0.3f32), (foot - 0.9f32), (((*sa0.p()) + 1f32) + 0.3f32), ((foot + (*run.p())) + (if (*(*p).Floors.p()) > 1i32 { 1f32 } else { 0.1f32 })))
}
#[inline]
unsafe fn WingSpans(B: f32, A: f32, f: &Ref<InteriorPlanner_Front>, stair: bool, halls: &Arr<Ref<InteriorPlanner_FRoom>>, narrow: &Boxed<bool>, stairBox: InteriorPlanner_Box, w: &Ref<InteriorPlanner_Wing>, o: &Ref<InteriorPlanner_FRoom>, st: i32, keep: &Arr<Nullable<InteriorPlanner_Box>>) -> List<(f32, f32)> {
let mut spans: List<(f32, f32)> = ListV::<(f32, f32)>::new();
let mut ws: i32 = (*(*w).Side.p());
if (!((*(*o).Kinds.p()).is_null())) || (!(if ws == 2i32 { ((*(*o).B1.p()) > (B - 0.01f32)) } else { (if ws == 1i32 { ((*(*o).A1.p()) > (A - 0.01f32)) } else { ((*(*o).A0.p()) < 0.01f32) }) })) {
return spans;
}
let mut alongA: bool = (ws == 2i32);
let mut pos: f32 = (if ws == 2i32 { B } else { (if ws == 1i32 { A } else { 0f32 }) });
let mut o0: f32 = (if alongA { (*(*o).A0.p()) } else { (*(*o).B0.p()) });
let mut o1: f32 = (if alongA { (*(*o).A1.p()) } else { (*(*o).B1.p()) });
let mut s0: i32 = (if alongA { 3i32 } else { 0i32 });
let mut s1: i32 = (if alongA { 1i32 } else { 2i32 });
if (InteriorPlanner::Outer(o, f, s0) && (*(*(*f).Open.p()).at(s0))) && (!(*(*(*f).Annex.p()).at(s0))) {
o0 = f32::MIN;
}
if (InteriorPlanner::Outer(o, f, s1) && (*(*(*f).Open.p()).at(s1))) && (!(*(*(*f).Annex.p()).at(s1))) {
o1 = f32::MAX;
}
{
let __a17 = &(*(*w).Parts.p());
let mut __i17 = 0i32;
'l17: while __i17 < __a17.Count() {
let __x17 = __a17.at(__i17);
__i17 += 1;
let mut lo: f32 = (*__x17).0;
let mut hi: f32 = (*__x17).1;

let mut a0: f32 = (m::maxf(lo, o0) + 0.6f32);
let mut a1: f32 = (m::minf(hi, o1) - 0.6f32);
if a1 >= a0 {
spans.Add((a0, a1));
}
}
}
let mut cuts: List<Nullable<InteriorPlanner_Box>> = { let mut __o18 = ListV::<Nullable<InteriorPlanner_Box>>::from_vec((*keep).slice().to_vec()); __o18.Add((if stair && (((*o) == (*(*halls).at(st))) || (*narrow.p())) { Nullable::some(stairBox) } else { Nullable::none() }));__o18 };
{
let __a19 = &cuts;
let mut __i19 = 0i32;
'l19: while __i19 < __a19.Count() {
let __x19 = __a19.at(__i19);
__i19 += 1;
let mut k: Nullable<InteriorPlanner_Box> = (*__x19);
let mut kb: InteriorPlanner_Box = zero::<InteriorPlanner_Box>();
if !(k.has && { kb = k.v; true }) {
continue 'l19;
}
let mut near: bool = (if alongA { ((kb.B0 < (pos + 1.15f32)) && (kb.B1 > (pos - 1.15f32))) } else { ((kb.A0 < (pos + 1.15f32)) && (kb.A1 > (pos - 1.15f32))) });
if near {
spans = InteriorPlanner::Cut(&spans, ((if alongA { kb.A0 } else { kb.B0 }) - 0.75f32), ((if alongA { kb.A1 } else { kb.B1 }) + 0.75f32));
}
}
}
spans.RemoveAll(|x_: &(f32, f32)| -> bool { let mut x: (f32, f32) = *x_;
(x.1 < x.0)
 });
return spans;

unreachable!()
}
let wings: Boxed<List<Ref<InteriorPlanner_Wing>>> = BoxedV::new(ListV::<Ref<InteriorPlanner_Wing>>::new());
if !((*(*f).Inner.p()).is_null()) {
let mut allowed: Arr<bool> = Arr::<bool>::of([false, true, true, true]);
{
let mut tries: i32 = 0i32;
'l20: while tries < 4i32 {
{
array_clear(&(*(*f).Annex.p()), 0i32, 4i32);
(*wings.p()) = InteriorPlanner::Wings(f, &allowed);
let mut bad: Ref<InteriorPlanner_Wing> = ((*wings.p()).clone()).Find(|w: &Ref<InteriorPlanner_Wing>| -> bool { return (!(((*levels.at(0i32)).clone()).Exists(|o: &Ref<InteriorPlanner_FRoom>| -> bool { (WingSpans(B, A, f, stair, &halls, &narrow, stairBox, w, o, 0i32, &(Arr::<Nullable<InteriorPlanner_Box>>::new(0))).Count() > 0i32)
 })));

unreachable!()
 });
if (bad.is_null()) {
break 'l20;
}
(*allowed.at((*bad.Side.p()))) = false;
if tries == 3i32 {
array_clear(&(*(*f).Annex.p()), 0i32, 4i32);
(*wings.p()).Clear();
}
}
tries += 1;
}
}
}
{
let __a21 = &((*wings.p()).clone());
let mut __i21 = 0i32;
'l21: while __i21 < __a21.Count() {
let __x21 = __a21.at(__i21);
__i21 += 1;
let mut w: Ref<InteriorPlanner_Wing> = (*__x21).clone();
{
let mut st: i32 = 0i32;
'l22: while st < (*(*p).Floors.p()) {
{
let mut kind: RoomKind = (if st > 0i32 { RoomKind::Chambre } else { (if (!shop) && (!(((*levels.at(0i32)).clone()).Exists(|o: &Ref<InteriorPlanner_FRoom>| -> bool { ((*(*o).Kind.p()) == RoomKind::Cuisine)
 }))) { RoomKind::Cuisine } else { RoomKind::Reserve }) });
let mut r: Ref<InteriorPlanner_FRoom> = { let mut __o23 = InteriorPlanner_FRoom::new(kind, (*w.Box.p()).A0, (*w.Box.p()).B0, (*w.Box.p()).A1, (*w.Box.p()).B1); (*__o23.Poly.p()) = (*w.Poly.p()).clone();(*__o23.Kinds.p()) = (*w.Kinds.p()).clone();__o23 };
InteriorPlanner::WindowsOf(p, f, &r, st);
(*levels.at(st)).Add((r.clone()));
(*w.Rooms.p()).Add((r.clone()));
}
st += 1;
}
}
}
}
#[inline]
unsafe fn DoorSpans(narrow: &Boxed<bool>, sa0: &Boxed<f32>, h0: &Boxed<f32>, h1: &Boxed<f32>, stairBox: InteriorPlanner_Box, stair: bool, r: &Ref<InteriorPlanner_FRoom>, side: i32, keep: Nullable<InteriorPlanner_Box>) -> List<(f32, f32)> {
let mut alongB: bool = ((side % 2i32) == 1i32);
let mut lo: f32 = (if alongB { (*(*r).B0.p()) } else { (*(*r).A0.p()) });
let mut hi: f32 = (if alongB { (*(*r).B1.p()) } else { (*(*r).A1.p()) });
let mut spans: List<(f32, f32)> = { let mut __o24 = ListV::<(f32, f32)>::new(); __o24.Add(((lo + 0.6f32), (hi - 0.6f32)));__o24 };
if alongB {
if (!(*narrow.p())) && (m::absf(((*sa0.p()) - (if side == 1i32 { (*h0.p()) } else { ((*h1.p()) - 1f32) }))) < 0.01f32) {
spans = InteriorPlanner::Cut(&spans, (stairBox.B0 - 0.75f32), (stairBox.B1 + 0.75f32));
}
} else if (*narrow.p()) && stair {
let mut wb: f32 = (if side == 2i32 { ((*(*r).B1.p()) + 0.06f32) } else { ((*(*r).B0.p()) - 0.06f32) });
if (wb > (stairBox.B0 - 0.3f32)) && (wb < (stairBox.B1 + 0.3f32)) {
spans = InteriorPlanner::Cut(&spans, (stairBox.A0 - 0.75f32), (stairBox.A1 + 0.75f32));
}
}
let mut k: InteriorPlanner_Box = zero::<InteriorPlanner_Box>();
if keep.has && { k = keep.v; true } {
let mut pos: f32 = { let __w25 = side; if (__w25 == 0i32) { (*(*r).B0.p()) } else if (__w25 == 1i32) { (*(*r).A1.p()) } else if (__w25 == 2i32) { (*(*r).B1.p()) } else { (*(*r).A0.p()) } };
let mut near: bool = (if alongB { ((k.A0 < (pos + 1.15f32)) && (k.A1 > (pos - 1.15f32))) } else { ((k.B0 < (pos + 1.15f32)) && (k.B1 > (pos - 1.15f32))) });
if near {
spans = InteriorPlanner::Cut(&spans, ((if alongB { k.B0 } else { k.A0 }) - 0.65f32), ((if alongB { k.B1 } else { k.A1 }) + 0.65f32));
}
}
spans.RemoveAll(|o_: &(f32, f32)| -> bool { let mut o: (f32, f32) = *o_;
(o.1 < o.0)
 });
return spans;

unreachable!()
}
let mut hearth: Ref<InteriorPlanner_Hearth> = zero::<Ref<InteriorPlanner_Hearth>>();
if Facade::HasHearth(b) {
#[inline]
unsafe fn DoorOk(levels: &Arr<List<Ref<InteriorPlanner_FRoom>>>, wings: &Boxed<List<Ref<InteriorPlanner_Wing>>>, f: &Ref<InteriorPlanner_Front>, narrow: &Boxed<bool>, halls: &Arr<Ref<InteriorPlanner_FRoom>>, h0: &Boxed<f32>, B: f32, A: f32, stair: bool, stairBox: InteriorPlanner_Box, sa0: &Boxed<f32>, h1: &Boxed<f32>, r: &Ref<InteriorPlanner_FRoom>, side: i32, bx: InteriorPlanner_Box) -> bool {
let mut st: i32 = array_find_index(levels, |l: &List<Ref<InteriorPlanner_FRoom>>| -> bool { (*l).Contains(r)
 });
let mut wing: Ref<InteriorPlanner_Wing> = (if !((*(*r).Kinds.p()).is_null()) { ((*wings.p()).clone()).Find(|x: &Ref<InteriorPlanner_Wing>| -> bool { (*(*x).Rooms.p()).Contains(r)
 }) } else { (if ((!((*(*f).Inner.p()).is_null())) && (*(*(*f).Annex.p()).at(side))) && InteriorPlanner::Outer(r, f, side) { ((*wings.p()).clone()).Find(|x: &Ref<InteriorPlanner_Wing>| -> bool { ((*(*x).Side.p()) == side)
 }) } else { zero::<Ref<InteriorPlanner_Wing>>() }) });
if !(wing.is_null()) {
return (((!((*(*r).Kinds.p()).is_null())) && (side != (((*wing.Side.p()) + 2i32) % 4i32))) || ((*(*levels).at(st)).clone()).Exists(|o: &Ref<InteriorPlanner_FRoom>| -> bool { (WingSpans(B, A, f, stair, halls, narrow, stairBox, &wing, o, st, &(Arr::<Nullable<InteriorPlanner_Box>>::of([(if (!((*(*r).Kinds.p()).is_null())) || ((*o) == (*r)) { Nullable::some(bx) } else { Nullable::none() })]))).Count() > 0i32)
 }));
}
if !((*(*r).Kinds.p()).is_null()) {
return true;
}
if (side % 2i32) == 1i32 {
return ((*narrow.p()) || (DoorSpans(narrow, sa0, h0, h1, stairBox, stair, r, side, Nullable::some(bx)).Count() > 0i32));
}
if (*narrow.p()) {
return (DoorSpans(narrow, sa0, h0, h1, stairBox, stair, r, side, Nullable::some(bx)).Count() > 0i32);
}
let mut other: Ref<InteriorPlanner_FRoom> = ((*(*levels).at(st)).clone()).Find(|o: &Ref<InteriorPlanner_FRoom>| -> bool { (((((*(*o).Kinds.p()).is_null())) && (m::absf(((*(*o).A0.p()) - (*(*r).A0.p()))) < 0.01f32)) && (if side == 2i32 { (m::absf(((*(*o).B0.p()) - ((*(*r).B1.p()) + 0.12f32))) < 0.02f32) } else { (m::absf(((*(*o).B1.p()) - ((*(*r).B0.p()) - 0.12f32))) < 0.02f32) }))
 });
if ((other.is_null())) || (other == (*(*halls).at(st))) {
return true;
}
let mut hallDoor: bool = (DoorSpans(narrow, sa0, h0, h1, stairBox, stair, &other, (if (*other.A1.p()) <= (*h0.p()) { 1i32 } else { 3i32 }), Nullable::none()).Count() > 0i32);
return (hallDoor || (DoorSpans(narrow, sa0, h0, h1, stairBox, stair, r, side, Nullable::some(bx)).Count() > 0i32));

unreachable!()
}
hearth = { let __c26 = InteriorPlanner::PlaceHearth(&levels, &({ Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>) -> bool>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>| -> bool { { let __m27 = (*(*r).Kind.p()); (__m27 == RoomKind::Salle) }
 })) }), &({ let f = (*f).clone(); Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32) -> i32>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>, side: i32| -> i32 { InteriorPlanner::WallKind(&f, r, side)
 })) }), &({ let sa0 = sa0.clone(); let run = run.clone(); let p = (*p).clone(); Dl::<dyn Fn(i32) -> InteriorPlanner_Box>::new(std::sync::Arc::new(move |__0: i32| StairZone(&sa0, foot, &run, &p, __0))) }), &({ let levels = levels.clone(); let wings = wings.clone(); let f = (*f).clone(); let narrow = narrow.clone(); let halls = halls.clone(); let h0 = h0.clone(); let sa0 = sa0.clone(); let h1 = h1.clone(); Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32, InteriorPlanner_Box) -> bool>::new(std::sync::Arc::new(move |__0: &Ref<InteriorPlanner_FRoom>, __1: i32, __2: InteriorPlanner_Box| DoorOk(&levels, &wings, &f, &narrow, &halls, &h0, B, A, stair, stairBox, &sa0, &h1, __0, __1, __2))) }), rng); if __c26.is_null() { InteriorPlanner::PlaceHearth(&levels, &({ Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>) -> bool>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>| -> bool { { let __m28 = (*(*r).Kind.p()); (__m28 == RoomKind::Cuisine) }
 })) }), &({ let f = (*f).clone(); Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32) -> i32>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>, side: i32| -> i32 { InteriorPlanner::WallKind(&f, r, side)
 })) }), &({ let sa0 = sa0.clone(); let run = run.clone(); let p = (*p).clone(); Dl::<dyn Fn(i32) -> InteriorPlanner_Box>::new(std::sync::Arc::new(move |__0: i32| StairZone(&sa0, foot, &run, &p, __0))) }), &({ let levels = levels.clone(); let wings = wings.clone(); let f = (*f).clone(); let narrow = narrow.clone(); let halls = halls.clone(); let h0 = h0.clone(); let sa0 = sa0.clone(); let h1 = h1.clone(); Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32, InteriorPlanner_Box) -> bool>::new(std::sync::Arc::new(move |__0: &Ref<InteriorPlanner_FRoom>, __1: i32, __2: InteriorPlanner_Box| DoorOk(&levels, &wings, &f, &narrow, &halls, &h0, B, A, stair, stairBox, &sa0, &h1, __0, __1, __2))) }), rng) } else { __c26 } };
}
if !(hearth.is_null()) {
put_in(&raw mut (*(*p).Flue.p()), (*p).is_shared(), InteriorPlanner::FlueOf(f, &((*(*levels.at((*hearth.Storey.p()))).at((*hearth.Room.p()))).clone()), &hearth));
} else {
(*(*p).Notes.p()).Add((if Facade::HasHearth(b) { s!("pas de mur libre pour l'âtre") } else { s!("sans âtre (cuisine dans la cour)") }));
}
{
let mut rooms0: List<Ref<InteriorPlanner_FRoom>> = (*levels.at(0i32)).clone();
let mut hall0: Ref<InteriorPlanner_FRoom> = (*halls.at(0i32)).clone();
if !(hall0.is_null()) {
{
let __a29 = &(Arr::<f32>::of([(*h0.p()), (*h1.p())]));
let __n29 = __a29.Length();
let mut __i29 = 0i32;
'l29: while __i29 < __n29 {
let __x29 = __a29.ptr().add(__i29 as usize);
__i29 += 1;
let mut wa: f32 = (*__x29);
if (wa <= 0f32) || (wa >= A) {
continue 'l29;
}
let mut left: bool = (wa == (*h0.p()));
{
let __a30 = &rooms0;
let mut __i30 = 0i32;
'l30: while __i30 < __a30.Count() {
let __x30 = __a30.at(__i30);
__i30 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x30).clone();
if (r == hall0) || (!(if left { (m::absf(((*r.A1.p()) - ((*h0.p()) - 0.06f32))) < 0.01f32) } else { (m::absf(((*r.A0.p()) - ((*h1.p()) + 0.06f32))) < 0.01f32) })) {
continue 'l30;
}
let __t31 = InteriorPlanner::Reach(f, true, wa, (*r.B0.p()), (*r.B1.p()), &((*wings.p()).clone())); let mut lo: f32 = __t31.0;
let mut hi: f32 = __t31.1;

InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*(*f), wa, lo));
InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*(*f), wa, hi));
}
}
}
}
}
{
let __a32 = &rooms0;
let mut __i32 = 0i32;
'l32: while __i32 < __a32.Count() {
let __x32 = __a32.at(__i32);
__i32 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x32).clone();
if r == hall0 {
continue 'l32;
}
let mut back: Ref<InteriorPlanner_FRoom> = rooms0.Find(|o: &Ref<InteriorPlanner_FRoom>| -> bool { ((((((*o) != hall0) && ((*o) != r)) && (m::absf(((*(*o).A0.p()) - (*r.A0.p()))) < 0.01f32)) && ((*(*o).B0.p()) > ((*r.B1.p()) - 0.01f32))) && ((*(*o).B0.p()) < (((*r.B1.p()) + 0.12f32) + 0.05f32)))
 });
if (back.is_null()) {
continue 'l32;
}
let mut wb: f32 = (((*r.B1.p()) + (*back.B0.p())) / 2f32);
let __t33 = InteriorPlanner::Reach(f, false, wb, (*r.A0.p()), (*r.A1.p()), &((*wings.p()).clone())); let mut lo: f32 = __t33.0;
let mut hi: f32 = __t33.1;

InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*(*f), lo, wb));
InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*(*f), hi, wb));
}
}
{
let __a34 = &((*wings.p()).clone());
let mut __i34 = 0i32;
'l34: while __i34 < __a34.Count() {
let __x34 = __a34.at(__i34);
__i34 += 1;
let mut w: Ref<InteriorPlanner_Wing> = (*__x34).clone();
let mut alongA: bool = ((*w.Side.p()) == 2i32);
let mut pos: f32 = (if (*w.Side.p()) == 2i32 { B } else { (if (*w.Side.p()) == 1i32 { A } else { 0f32 }) });
{
let __a35 = &(*w.Parts.p());
let mut __i35 = 0i32;
'l35: while __i35 < __a35.Count() {
let __x35 = __a35.at(__i35);
__i35 += 1;
let mut lo: f32 = (*__x35).0;
let mut hi: f32 = (*__x35).1;

InteriorPlanner::Meets(p, (if alongA { InteriorPlanner_Front::L(&*(*f), lo, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, lo) }));
InteriorPlanner::Meets(p, (if alongA { InteriorPlanner_Front::L(&*(*f), hi, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, hi) }));
}
}
}
}
}
if !furnish {
return;
}
{
let mut st: i32 = 0i32;
'l36: while st < (*(*p).Floors.p()) {
{
let mut sp: Ref<StoreyPlan> = { let mut __o37 = StoreyPlan::make(); (*__o37.Index.p()) = st;(*__o37.Floor.p()) = ((st as f32) * (*(*p).Storey.p()));(*__o37.Clear.p()) = ((*(*p).Storey.p()) - 0.25f32);__o37 };
(*(*p).Storeys.p()).Add((sp.clone()));
let mut rooms: List<Ref<InteriorPlanner_FRoom>> = (*levels.at(st)).clone();
let mut hall: Ref<InteriorPlanner_FRoom> = (*halls.at(st)).clone();
let mut hr: Ref<InteriorPlanner_FRoom> = (if (!(hearth.is_null())) && (st >= (*hearth.Storey.p())) { (*rooms.at((*hearth.Room.p()))).clone() } else { zero::<Ref<InteriorPlanner_FRoom>>() });
#[inline]
unsafe fn Keep(hr: &Ref<InteriorPlanner_FRoom>, hearth: &Ref<InteriorPlanner_Hearth>, st: i32, r: &Ref<InteriorPlanner_FRoom>) -> Nullable<InteriorPlanner_Box> {
(if (!((*r).is_null())) && ((*r) == (*hr)) { Nullable::some(InteriorPlanner_Hearth::Box(&*(*hearth), r, st)) } else { Nullable::none() })
}
let mut reach: HashSet<Ref<InteriorPlanner_FRoom>> = HashSetV::<Ref<InteriorPlanner_FRoom>>::new();
if !(hall.is_null()) {
reach.Add((hall.clone()));
} else {
let mut first: Ref<InteriorPlanner_FRoom> = rooms.Find(|r: &Ref<InteriorPlanner_FRoom>| -> bool { return (if st == 0i32 { (*(*r).Doors.p()).Exists(|d_: &(i32, f32, f32)| -> bool { let mut d: (i32, f32, f32) = *d_;
(d.0 == 0i32)
 }) } else { ((((*(*r).A0.p()) <= ((*sa0.p()) + 0.01f32)) && ((*(*r).A1.p()) >= (((*sa0.p()) + 1f32) - 0.01f32))) && ((*(*r).B0.p()) <= foot)) });

unreachable!()
 });
reach.Add(({ let __c38 = first.clone(); if __c38.is_null() { (*rooms.at(0i32)).clone() } else { __c38 } }));
}
if !(hall.is_null()) {
{
let __a39 = &(Arr::<f32>::of([(*h0.p()), (*h1.p())]));
let __n39 = __a39.Length();
let mut __i39 = 0i32;
'l39: while __i39 < __n39 {
let __x39 = __a39.ptr().add(__i39 as usize);
__i39 += 1;
let mut wa: f32 = (*__x39);
if (wa <= 0f32) || (wa >= A) {
continue 'l39;
}
let mut left: bool = (wa == (*h0.p()));
let mut side: List<Ref<InteriorPlanner_FRoom>> = rooms.FindAll(|r: &Ref<InteriorPlanner_FRoom>| -> bool { (((*r) != hall) && (if left { (m::absf(((*(*r).A1.p()) - ((*h0.p()) - 0.06f32))) < 0.01f32) } else { (m::absf(((*(*r).A0.p()) - ((*h1.p()) + 0.06f32))) < 0.01f32) }))
 });
{
let __a40 = &side;
let mut __i40 = 0i32;
'l40: while __i40 < __a40.Count() {
let __x40 = __a40.at(__i40);
__i40 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x40).clone();
let mut at: f32 = InteriorPlanner::DoorSpot(&DoorSpans(&narrow, &sa0, &h0, &h1, stairBox, stair, &r, (if left { 1i32 } else { 3i32 }), Keep(&hr, &hearth, st, &r)), rng);
let __t41 = InteriorPlanner::Reach(f, true, wa, (*r.B0.p()), (*r.B1.p()), &((*wings.p()).clone())); let mut lo: f32 = __t41.0;
let mut hi: f32 = __t41.1;

let mut wall: Ref<Partition> = { let mut __o42 = Partition::make(); (*__o42.A.p()) = InteriorPlanner_Front::L(&*(*f), wa, lo);(*__o42.B.p()) = InteriorPlanner_Front::L(&*(*f), wa, hi);(*__o42.Tag.p()) = s!("hall");__o42 };
if at >= 0f32 {
(*wall.DoorAt.p()) = (at - lo);
(*wall.HingeA.p()) = ((*rng).Next_1(2i32) == 0i32);
(*wall.SwingLeft.p()) = (!left);
(*r.Doors.p()).Add(((if left { 1i32 } else { 3i32 }), at, 0.45f32));
(*hall.Doors.p()).Add(((if left { 3i32 } else { 1i32 }), at, 0.45f32));
reach.Add((r.clone()));
}
(*sp.Walls.p()).Add((wall.clone()));
}
}
}
}
}
{
let __a43 = &rooms;
let mut __i43 = 0i32;
'l43: while __i43 < __a43.Count() {
let __x43 = __a43.at(__i43);
__i43 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x43).clone();
if r == hall {
continue 'l43;
}
let mut back: Ref<InteriorPlanner_FRoom> = rooms.Find(|o: &Ref<InteriorPlanner_FRoom>| -> bool { ((((((*o) != hall) && ((*o) != r)) && (m::absf(((*(*o).A0.p()) - (*r.A0.p()))) < 0.01f32)) && ((*(*o).B0.p()) > ((*r.B1.p()) - 0.01f32))) && ((*(*o).B0.p()) < (((*r.B1.p()) + 0.12f32) + 0.05f32)))
 });
if (back.is_null()) {
continue 'l43;
}
let mut wb: f32 = (((*r.B1.p()) + (*back.B0.p())) / 2f32);
let __t44 = InteriorPlanner::Reach(f, false, wb, (*r.A0.p()), (*r.A1.p()), &((*wings.p()).clone())); let mut lo: f32 = __t44.0;
let mut hi: f32 = __t44.1;

let mut wall: Ref<Partition> = { let mut __o45 = Partition::make(); (*__o45.A.p()) = InteriorPlanner_Front::L(&*(*f), lo, wb);(*__o45.B.p()) = InteriorPlanner_Front::L(&*(*f), hi, wb);(*__o45.Tag.p()) = s!("split");__o45 };
if (!(reach.Contains(&back))) || (!(reach.Contains(&r))) {
let mut at: f32 = InteriorPlanner::DoorSpot(&DoorSpans(&narrow, &sa0, &h0, &h1, stairBox, stair, &r, 2i32, { let __c46 = Keep(&hr, &hearth, st, &r); if __c46.has { __c46 } else { Keep(&hr, &hearth, st, &back) } }), rng);
if at >= 0f32 {
(*wall.DoorAt.p()) = (at - lo);
(*wall.HingeA.p()) = ((*rng).Next_1(2i32) == 0i32);
(*wall.SwingLeft.p()) = true;
(*r.Doors.p()).Add((2i32, at, 0.45f32));
(*back.Doors.p()).Add((0i32, at, 0.45f32));
reach.Add((back.clone()));
reach.Add((r.clone()));
}
}
(*sp.Walls.p()).Add((wall.clone()));
}
}
{
let __a47 = &((*wings.p()).clone());
let mut __i47 = 0i32;
'l47: while __i47 < __a47.Count() {
let __x47 = __a47.at(__i47);
__i47 += 1;
let mut w: Ref<InteriorPlanner_Wing> = (*__x47).clone();
let mut room: Ref<InteriorPlanner_FRoom> = (*(*w.Rooms.p()).at(st)).clone();
let mut ws: i32 = (*w.Side.p());
let mut alongA: bool = (ws == 2i32);
let mut pos: f32 = (if ws == 2i32 { B } else { (if ws == 1i32 { A } else { 0f32 }) });
let mut by: Ref<InteriorPlanner_FRoom> = zero::<Ref<InteriorPlanner_FRoom>>();
let mut bySpans: List<(f32, f32)> = zero::<List<(f32, f32)>>();
let mut best: f32 = (-1f32);
{
let __a48 = &rooms;
let mut __i48 = 0i32;
'l48: while __i48 < __a48.Count() {
let __x48 = __a48.at(__i48);
__i48 += 1;
let mut o: Ref<InteriorPlanner_FRoom> = (*__x48).clone();
let mut spans: List<(f32, f32)> = WingSpans(B, A, f, stair, &halls, &narrow, stairBox, &w, &o, st, &(Arr::<Nullable<InteriorPlanner_Box>>::of([Keep(&hr, &hearth, st, &o), Keep(&hr, &hearth, st, &room)])));
if spans.Count() == 0i32 {
continue 'l48;
}
let mut len: f32 = 0f32;
{
let __a49 = &spans;
let mut __i49 = 0i32;
'l49: while __i49 < __a49.Count() {
let __x49 = __a49.at(__i49);
__i49 += 1;
let mut x: (f32, f32) = (*__x49);
len = m::maxf(len, (x.1 - x.0));
}
}
let mut score: f32 = (len + (if o == hall { 100f32 } else { 0f32 }));
if score > best {
best = score;
by = o.clone();
bySpans = spans.clone();
}
}
}
let mut at: f32 = (if !(by.is_null()) { InteriorPlanner::DoorSpot(&bySpans, rng) } else { (-1f32) });
if at >= 0f32 {
(*by.Doors.p()).Add((ws, at, 0.45f32));
(*room.Doors.p()).Add((((ws + 2i32) % 4i32), at, 0.45f32));
reach.Add((room.clone()));
}
if at < 0f32 {
reach.Add((room.clone()));
continue 'l47;
}
{
let __a50 = &(*w.Parts.p());
let mut __i50 = 0i32;
'l50: while __i50 < __a50.Count() {
let __x50 = __a50.at(__i50);
__i50 += 1;
let mut lo: f32 = (*__x50).0;
let mut hi: f32 = (*__x50).1;

let mut wall: Ref<Partition> = { let mut __o51 = Partition::make(); (*__o51.A.p()) = (if alongA { InteriorPlanner_Front::L(&*(*f), lo, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, lo) });(*__o51.B.p()) = (if alongA { InteriorPlanner_Front::L(&*(*f), hi, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, hi) });(*__o51.Tag.p()) = s!("wing");__o51 };
if (at >= lo) && (at <= hi) {
(*wall.DoorAt.p()) = (at - lo);
(*wall.HingeA.p()) = ((*rng).Next_1(2i32) == 0i32);
(*wall.SwingLeft.p()) = (ws != 1i32);
}
(*sp.Walls.p()).Add((wall.clone()));
}
}
}
}
{
let __a52 = &rooms;
let mut __i52 = 0i32;
'l52: while __i52 < __a52.Count() {
let __x52 = __a52.at(__i52);
__i52 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x52).clone();
if reach.Contains(&r) || (!((*r.Kinds.p()).is_null())) {
continue 'l52;
}
{
let __a53 = &rooms;
let mut __i53 = 0i32;
'l53: while __i53 < __a53.Count() {
let __x53 = __a53.at(__i53);
__i53 += 1;
let mut o: Ref<InteriorPlanner_FRoom> = (*__x53).clone();
if ((o == r) || (!(reach.Contains(&o)))) || (!((*o.Kinds.p()).is_null())) {
continue 'l53;
}
let mut gapA: f32 = (if (*o.A0.p()) > (*r.A0.p()) { ((*o.A0.p()) - (*r.A1.p())) } else { ((*r.A0.p()) - (*o.A1.p())) });
let mut gapB: f32 = (if (*o.B0.p()) > (*r.B0.p()) { ((*o.B0.p()) - (*r.B1.p())) } else { ((*r.B0.p()) - (*o.B1.p())) });
let mut alongB: bool = (((gapA > 0.03f32) && (gapA < 0.15f32)) && ((m::minf((*r.B1.p()), (*o.B1.p())) - m::maxf((*r.B0.p()), (*o.B0.p()))) > 1.3f32));
let mut alongA: bool = ((((!alongB) && (gapB > 0.03f32)) && (gapB < 0.15f32)) && ((m::minf((*r.A1.p()), (*o.A1.p())) - m::maxf((*r.A0.p()), (*o.A0.p()))) > 1.3f32));
if (!alongB) && (!alongA) {
continue 'l53;
}
let mut wpos: f32 = (if alongB { (if (*o.A0.p()) > (*r.A0.p()) { (((*r.A1.p()) + (*o.A0.p())) / 2f32) } else { (((*o.A1.p()) + (*r.A0.p())) / 2f32) }) } else { (if (*o.B0.p()) > (*r.B0.p()) { (((*r.B1.p()) + (*o.B0.p())) / 2f32) } else { (((*o.B1.p()) + (*r.B0.p())) / 2f32) }) });
let mut lo: f32 = (if alongB { m::maxf((*r.B0.p()), (*o.B0.p())) } else { m::maxf((*r.A0.p()), (*o.A0.p())) });
let mut hi: f32 = (if alongB { m::minf((*r.B1.p()), (*o.B1.p())) } else { m::minf((*r.A1.p()), (*o.A1.p())) });
let mut spans: List<(f32, f32)> = { let mut __o54 = ListV::<(f32, f32)>::new(); __o54.Add(((lo + 0.6f32), (hi - 0.6f32)));__o54 };
{
let __a55 = &(Arr::<Nullable<InteriorPlanner_Box>>::of([(if stair { Nullable::some(stairBox) } else { Nullable::none() }), Keep(&hr, &hearth, st, &r), Keep(&hr, &hearth, st, &o)]));
let __n55 = __a55.Length();
let mut __i55 = 0i32;
'l55: while __i55 < __n55 {
let __x55 = __a55.ptr().add(__i55 as usize);
__i55 += 1;
let mut k: Nullable<InteriorPlanner_Box> = (*__x55);
let mut kb: InteriorPlanner_Box = zero::<InteriorPlanner_Box>();
if !(k.has && { kb = k.v; true }) {
continue 'l55;
}
let mut near: bool = (if alongB { ((kb.A0 < (wpos + 1.15f32)) && (kb.A1 > (wpos - 1.15f32))) } else { ((kb.B0 < (wpos + 1.15f32)) && (kb.B1 > (wpos - 1.15f32))) });
if near {
spans = InteriorPlanner::Cut(&spans, ((if alongB { kb.B0 } else { kb.A0 }) - 0.75f32), ((if alongB { kb.B1 } else { kb.A1 }) + 0.75f32));
}
}
}
spans.RemoveAll(|x_: &(f32, f32)| -> bool { let mut x: (f32, f32) = *x_;
(x.1 < x.0)
 });
let mut at: f32 = InteriorPlanner::DoorSpot(&spans, rng);
if at < 0f32 {
continue 'l53;
}
let mut wall: Ref<Partition> = zero::<Ref<Partition>>();
let mut from: f32 = 0f32;
{
let __a56 = &(*sp.Walls.p());
let mut __i56 = 0i32;
'l56: while __i56 < __a56.Count() {
let __x56 = __a56.at(__i56);
__i56 += 1;
let mut w: Ref<Partition> = (*__x56).clone();
let __t57 = InteriorPlanner_Front::Inv(&*(*f), (*w.A.p())); let mut wa0: f32 = __t57.0;
let mut wb0: f32 = __t57.1;

let __t58 = InteriorPlanner_Front::Inv(&*(*f), (*w.B.p())); let mut wa1: f32 = __t58.0;
let mut wb1: f32 = __t58.1;

let mut c0: f32 = (if alongB { wa0 } else { wb0 });
let mut c1: f32 = (if alongB { wa1 } else { wb1 });
let mut v0: f32 = (if alongB { wb0 } else { wa0 });
let mut v1: f32 = (if alongB { wb1 } else { wa1 });
if (((*w.DoorAt.p()) >= 0f32) || (m::absf((c0 - wpos)) > 0.05f32)) || (m::absf((c1 - wpos)) > 0.05f32) {
continue 'l56;
}
if ((at - 0.45f32) < m::minf(v0, v1)) || ((at + 0.45f32) > m::maxf(v0, v1)) {
continue 'l56;
}
wall = w.clone();
from = v0;
break 'l56;
}
}
if (wall.is_null()) {
continue 'l53;
}
(*wall.DoorAt.p()) = m::absf((at - from));
(*wall.HingeA.p()) = ((*rng).Next_1(2i32) == 0i32);
let mut dir: NVector2 = ((*wall.B.p()) - (*wall.A.p()));
let mut mid: NVector2 = InteriorPlanner_Front::L(&*(*f), (if alongB { (((*r.A0.p()) + (*r.A1.p())) / 2f32) } else { at }), (if alongB { at } else { (((*r.B0.p()) + (*r.B1.p())) / 2f32) }));
(*wall.SwingLeft.p()) = (InteriorPlanner::Cross(dir, (mid - (*wall.A.p()))) > 0f32);
let mut rs: i32 = (if alongB { (if (*o.A0.p()) > (*r.A0.p()) { 1i32 } else { 3i32 }) } else { (if (*o.B0.p()) > (*r.B0.p()) { 2i32 } else { 0i32 }) });
(*r.Doors.p()).Add((rs, at, 0.45f32));
(*o.Doors.p()).Add((((rs + 2i32) % 4i32), at, 0.45f32));
reach.Add((r.clone()));
break 'l53;
}
}
}
}
if st < ((*(*p).Floors.p()) - 1i32) {
put_in(&raw mut (*sp.Up.p()), sp.is_shared(), { let mut __o59 = Flight::make(); (*__o59.Foot.p()) = InteriorPlanner_Front::L(&*(*f), ((*sa0.p()) + 0.5f32), foot);(*__o59.Dir.p()) = InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32);(*__o59.Width.p()) = 1f32;(*__o59.Run.p()) = (*run.p());(*__o59.Rise.p()) = (*(*p).Storey.p());(*__o59.Ladder.p()) = ladder;__o59 });
}
if st > 0i32 {
put_in(&raw mut (*sp.Well.p()), sp.is_shared(), Arr::<NVector2>::of([InteriorPlanner_Front::L(&*(*f), (*sa0.p()), foot), InteriorPlanner_Front::L(&*(*f), ((*sa0.p()) + 1f32), foot), InteriorPlanner_Front::L(&*(*f), ((*sa0.p()) + 1f32), (foot + (*run.p()))), InteriorPlanner_Front::L(&*(*f), (*sa0.p()), (foot + (*run.p())))]));
if st == ((*(*p).Floors.p()) - 1i32) {
let mut open: f32 = (if (*sa0.p()) <= 0.01f32 { ((*sa0.p()) + 1f32) } else { (*sa0.p()) });
(*sp.Rails.p()).Add((InteriorPlanner_Front::L(&*(*f), open, foot), InteriorPlanner_Front::L(&*(*f), open, ((foot + (*run.p())) - 0.9f32))));
(*sp.Rails.p()).Add((InteriorPlanner_Front::L(&*(*f), (*sa0.p()), foot), InteriorPlanner_Front::L(&*(*f), ((*sa0.p()) + 1f32), foot)));
}
}
{
let __a60 = &rooms;
let mut __i60 = 0i32;
'l60: while __i60 < __a60.Count() {
let __x60 = __a60.at(__i60);
__i60 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x60).clone();
(*sp.Rooms.p()).Add(({ let mut __o61 = Room::make(); (*__o61.Kind.p()) = (*r.Kind.p());(*__o61.Poly.p()) = InteriorPlanner::RoomPoly(f, &r);__o61 }));
}
}
{
let __a62 = &rooms;
let mut __i62 = 0i32;
'l62: while __i62 < __a62.Count() {
let __x62 = __a62.at(__i62);
__i62 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x62).clone();
let __t63 = (if r == hr { InteriorPlanner::HearthItem(&sp, f, &r, &hearth, st) } else { (Nullable::none(), Nullable::none()) }); let mut pre: Nullable<InteriorPlanner_Box> = __t63.0;
let mut clear: Nullable<InteriorPlanner_Box> = __t63.1;

InteriorPlanner::Furnish(p, f, &sp, &r, rng, FurnZone(&sa0, foot, &run, p, st), rich, pre, clear);
}
}
if InteriorPlanner::unreachedCount(&rooms, &reach) > 0i32 {
(*(*p).Notes.p()).Add(({ let mut __s = String::new(); __s.push_str("étage "); Fmt::fmt_(&st, "", &mut __s); __s.push_str(" : "); Fmt::fmt_(&InteriorPlanner::unreachedCount(&rooms, &reach), "", &mut __s); __s.push_str(" pièce(s) sans porte ("); Fmt::fmt_(&Str::Join(&s!(", "), ((rooms.FindAll(|r: &Ref<InteriorPlanner_FRoom>| -> bool { (!(reach.Contains(r)))
 })).ConvertAll(|r: &Ref<InteriorPlanner_FRoom>| -> Str { { let mut __s = String::new(); Fmt::fmt_(&(*(*r).Kind.p()), "", &mut __s); Fmt::fmt_(&(if !((*(*r).Kinds.p()).is_null()) { s!(" (aile)") } else { s!("") }), "", &mut __s); __s.push_str(" "); Fmt::fmt_(&(*(*r).A0.p()), "0.0", &mut __s); __s.push_str("-"); Fmt::fmt_(&(*(*r).A1.p()), "0.0", &mut __s); __s.push_str(" x "); Fmt::fmt_(&(*(*r).B0.p()), "0.0", &mut __s); __s.push_str("-"); Fmt::fmt_(&(*(*r).B1.p()), "0.0", &mut __s);  Str::new(&__s) }
 })).slice()), "", &mut __s); __s.push_str("; rectangle "); Fmt::fmt_(&A, "0.0", &mut __s); __s.push_str(" x "); Fmt::fmt_(&B, "0.0", &mut __s); __s.push_str(", entrée "); Fmt::fmt_(&(if !(hall.is_null()) { { let mut __s = String::new(); Fmt::fmt_(&(*h0.p()), "0.0", &mut __s); __s.push_str("-"); Fmt::fmt_(&(*h1.p()), "0.0", &mut __s);  Str::new(&__s) } } else { s!("aucune") }), "", &mut __s); __s.push_str(", escalier "); Fmt::fmt_(&(*sa0.p()), "0.0", &mut __s); __s.push_str(" "); Fmt::fmt_(&foot, "0.0", &mut __s); __s.push_str("+"); Fmt::fmt_(&(*run.p()), "0.0", &mut __s); __s.push_str(")");  Str::new(&__s) }));
}
}
st += 1;
}
}
}
/// InteriorPlanner.cs:757
#[inline]
pub unsafe fn unreachedCount(rooms: &List<Ref<InteriorPlanner_FRoom>>, reach: &HashSet<Ref<InteriorPlanner_FRoom>>) -> i32 {
return ((*rooms).FindAll(|r: &Ref<InteriorPlanner_FRoom>| -> bool { (!((*reach).Contains(r)))
 })).Count();

unreachable!()
}
/// InteriorPlanner.cs:761
#[inline]
pub unsafe fn Side(rooms: &List<Ref<InteriorPlanner_FRoom>>, a0: f32, a1: f32, B: f32, splits: &List<f32>) {
let mut b0: f32 = 0f32;
{
let __a1 = splits;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut sv: f32 = (*__x1);
(*rooms).Add(InteriorPlanner_FRoom::new(RoomKind::Piece, a0, b0, a1, (sv - 0.06f32)));
b0 = (sv + 0.06f32);
}
}
(*rooms).Add(InteriorPlanner_FRoom::new(RoomKind::Piece, a0, b0, a1, B));
}
/// InteriorPlanner.cs:773
#[inline]
pub unsafe fn Cut(spans: &List<(f32, f32)>, c0: f32, c1: f32) -> List<(f32, f32)> {
let mut res: List<(f32, f32)> = ListV::<(f32, f32)>::new();
{
let __a1 = spans;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut a: f32 = (*__x1).0;
let mut b: f32 = (*__x1).1;

if (c1 <= a) || (c0 >= b) {
res.Add((a, b));
continue 'l1;
}
if c0 > a {
res.Add((a, c0));
}
if c1 < b {
res.Add((c1, b));
}
}
}
return res;

unreachable!()
}
/// InteriorPlanner.cs:786
#[inline]
pub unsafe fn DoorSpot(spans: &List<(f32, f32)>, rng: &Random) -> f32 {
let mut best: (f32, f32) = (0f32, (-1f32));
{
let __a1 = spans;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut sp: (f32, f32) = (*__x1);
if (sp.1 - sp.0) > (best.1 - best.0) {
best = sp;
}
}
}
if best.1 < best.0 {
return (-1f32);
}
let mut t: f32 = (0.5f32 + (((((*rng).NextDouble()) as f32) - 0.5f32) * 0.4f32));
return (best.0 + ((best.1 - best.0) * t));

unreachable!()
}
}
/// InteriorPlanner.cs:800
pub struct InteriorPlanner_Wing {
pub Side: F<i32>,
pub Poly: F<Arr<NVector2>>,
pub Box: F<InteriorPlanner_Box>,
pub Kinds: F<Arr<i32>>,
pub Parts: F<List<(f32, f32)>>,
pub Rooms: F<List<Ref<InteriorPlanner_FRoom>>>,
}
impl Body for InteriorPlanner_Wing {
fn mark(&self, r: &mut Region) { self.Poly.mark(r); self.Kinds.mark(r); self.Parts.mark(r); self.Rooms.mark(r); }
}
impl InteriorPlanner_Wing {
pub unsafe fn make() -> Ref<InteriorPlanner_Wing> {
let __o: Ref<InteriorPlanner_Wing> = Ref::new(zero());
*__o.Parts.p() = ListV::<(f32, f32)>::new();
*__o.Rooms.p() = ListV::<Ref<InteriorPlanner_FRoom>>::new();
__o
}
}

impl InteriorPlanner {
/// InteriorPlanner.cs:815
pub unsafe fn Wings(f: &Ref<InteriorPlanner_Front>, allowed: &Arr<bool>) -> List<Ref<InteriorPlanner_Wing>> {
let mut res: List<Ref<InteriorPlanner_Wing>> = ListV::<Ref<InteriorPlanner_Wing>>::new();
let mut ab: List<NVector2> = ListV::<NVector2>::new();
{
let __a1 = &(*(*f).Inner.p());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut q: NVector2 = (*__x1);
let __t2 = InteriorPlanner_Front::Inv(&*(*f), q); let mut a: f32 = __t2.0;
let mut b: f32 = __t2.1;

ab.Add(NVector2::new(a, b));
}
}
let mut inner: Arr<NVector2> = ab.ToArray();
{
let __a3 = &(Arr::<i32>::of([2i32, 1i32, 3i32]));
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut s_: i32 = (*__x3);
if (!(*(*(*f).Open.p()).at(s_))) || (!(*(*allowed).at(s_))) {
continue 'l3;
}
let mut pts: List<NVector2> = { let __w4 = s_; if (__w4 == 2i32) { InteriorPlanner::ClipHalf(&ab, NVector2::new(0f32, 1f32), (*(*f).B.p())) } else if (__w4 == 1i32) { InteriorPlanner::ClipHalf(&ab, NVector2::new(1f32, 0f32), (*(*f).A.p())) } else { InteriorPlanner::ClipHalf(&ab, NVector2::new((-1f32), 0f32), 0f32) } };
if (s_ != 2i32) && (*(*(*f).Annex.p()).at(2i32)) {
pts = InteriorPlanner::ClipHalf(&pts, NVector2::new(0f32, (-1f32)), (-(*(*f).B.p())));
}
if pts.Count() < 3i32 {
continue 'l3;
}
let mut poly: Arr<NVector2> = pts.ToArray();
if InteriorPlanner::Area(&poly) < 5f32 {
continue 'l3;
}
let __t5 = InteriorPlanner::Inscribed(&poly); let mut x0: f32 = __t5.0;
let mut y0: f32 = __t5.1;
let mut x1: f32 = __t5.2;
let mut y1: f32 = __t5.3;

if ((x1 - x0) < 1.8f32) || ((y1 - y0) < 1.8f32) {
continue 'l3;
}
let mut w: Ref<InteriorPlanner_Wing> = { let mut __o6 = InteriorPlanner_Wing::make(); (*__o6.Side.p()) = s_;(*__o6.Box.p()) = InteriorPlanner_Box::new(x0, y0, x1, y1);__o6 };
let mut alongA: bool = (s_ == 2i32);
let mut pos: f32 = (if s_ == 2i32 { (*(*f).B.p()) } else { (if s_ == 1i32 { (*(*f).A.p()) } else { 0f32 }) });
let mut xs: List<f32> = ListV::<f32>::new();
{
let mut i: i32 = 0i32;
'l7: while i < inner.Length() {
'c7: {
let mut u: NVector2 = (*inner.at(i));
let mut v: NVector2 = (*inner.at(((i + 1i32) % inner.Length())));
let mut cu: f32 = (if alongA { u.Y } else { u.X });
let mut cv: f32 = (if alongA { v.Y } else { v.X });
if (cu > pos) == (cv > pos) {
break 'c7;
}
let mut t: f32 = ((pos - cu) / (cv - cu));
xs.Add((if alongA { (u.X + ((v.X - u.X) * t)) } else { (u.Y + ((v.Y - u.Y) * t)) }));
}
i += 1;
}
}
xs.Sort();
{
let mut k: i32 = 0i32;
'l8: while (k + 1i32) < xs.Count() {
{
let mut lo: f32 = (*xs.at(k));
let mut hi: f32 = (*xs.at((k + 1i32)));
if (s_ != 2i32) && (*(*(*f).Annex.p()).at(2i32)) {
hi = m::minf(hi, (*(*f).B.p()));
}
let mut run0: f32 = m::NANF;
let mut run1: f32 = 0f32;
{
let mut t: f32 = lo;
'l9: while t <= (hi + 0.05f32) {
{
let mut tt: f32 = m::minf(t, hi);
let mut open: bool = (InteriorPlanner::EdgeDist(&inner, (if alongA { NVector2::new(tt, pos) } else { NVector2::new(pos, tt) })) > 0.2f32);
if open {
if run0.is_nan() {
run0 = tt;
}
run1 = tt;
}
if ((!open) || (t >= hi)) && (!(run0.is_nan())) {
let mut r0: f32 = m::maxf(lo, (run0 - 0.2f32));
let mut r1: f32 = m::minf(hi, (run1 + 0.2f32));
if (r1 - r0) > 0.5f32 {
(*w.Parts.p()).Add((r0, r1));
}
run0 = m::NANF;
}
}
t += 0.1f32;
}
}
}
k += 2i32;
}
}
if (*w.Parts.p()).Count() == 0i32 {
continue 'l3;
}
let mut facing: i32 = ((s_ + 2i32) % 4i32);
put_in(&raw mut (*w.Kinds.p()), w.is_shared(), Arr::<i32>::new(4i32));
{
let mut side: i32 = 0i32;
'l10: while side < 4i32 {
{
let mut all: bool = true;
{
let mut k: i32 = 1i32;
'l11: while (k <= 9i32) && all {
{
let mut t: f32 = ((k as f32) / 10f32);
let mut q: NVector2 = { let __w12 = side; if (__w12 == 0i32) { NVector2::new((x0 + ((x1 - x0) * t)), y0) } else if (__w12 == 1i32) { NVector2::new(x1, (y0 + ((y1 - y0) * t))) } else if (__w12 == 2i32) { NVector2::new((x0 + ((x1 - x0) * t)), y1) } else { NVector2::new(x0, (y0 + ((y1 - y0) * t))) } };
all = (if side == facing { ((m::absf(((if alongA { q.Y } else { q.X }) - pos)) < 0.15f32) || (InteriorPlanner::EdgeDist(&inner, q) < 0.3f32)) } else { (InteriorPlanner::EdgeDist(&inner, q) < 0.3f32) });
}
k += 2i32;
}
}
(*(*w.Kinds.p()).at(side)) = (if !all { 0i32 } else { (if side == facing { 1i32 } else { 2i32 }) });
}
side += 1;
}
}
let mut plan: Arr<NVector2> = Arr::<NVector2>::new(poly.Length());
{
let mut i: i32 = 0i32;
'l13: while i < poly.Length() {
(*plan.at(i)) = InteriorPlanner_Front::L(&*(*f), (*poly.at(i)).X, (*poly.at(i)).Y);
i += 1;
}
}
put_in(&raw mut (*w.Poly.p()), w.is_shared(), plan.clone());
(*(*(*f).Annex.p()).at(s_)) = true;
res.Add((w.clone()));
}
}
return res;

unreachable!()
}
}
/// InteriorPlanner.cs:906
pub struct InteriorPlanner_Hearth {
pub Storey: F<i32>,
pub Room: F<i32>,
pub Side: F<i32>,
pub At: F<f32>,
pub W: F<f32>,
pub D: F<f32>,
pub Small: F<bool>,
}
impl Body for InteriorPlanner_Hearth {
fn mark(&self, r: &mut Region) { }
}
impl InteriorPlanner_Hearth {
pub unsafe fn make() -> Ref<InteriorPlanner_Hearth> {
let __o: Ref<InteriorPlanner_Hearth> = Ref::new(zero());
__o
}
}

impl InteriorPlanner_Hearth {
/// InteriorPlanner.cs:911
#[inline]
pub unsafe fn Box(this: &InteriorPlanner_Hearth, r: &Ref<InteriorPlanner_FRoom>, st: i32) -> InteriorPlanner_Box {
(if st == (*this.Storey.p()) { InteriorPlanner::Against(r, (*this.Side.p()), (*this.At.p()), (*this.W.p()), (*this.D.p())) } else { InteriorPlanner::Against(r, (*this.Side.p()), (*this.At.p()), 0.9f32, 0.35f32) })
}
}
impl InteriorPlanner {
/// InteriorPlanner.cs:921
pub unsafe fn PlaceHearth(levels: &Arr<List<Ref<InteriorPlanner_FRoom>>>, isRoom: &Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>) -> bool>, wallKind: &Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32) -> i32>, stairZone: &Dl<dyn Fn(i32) -> InteriorPlanner_Box>, doorOk: &Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32, InteriorPlanner_Box) -> bool>, rng: &Random) -> Ref<InteriorPlanner_Hearth> {
{
let mut hs: i32 = 0i32;
'l1: while hs < (*levels).Length() {
'c1: {
let mut ri: i32 = ((*(*levels).at(hs)).clone()).FindIndex(|o: &Ref<InteriorPlanner_FRoom>| -> bool { ((*isRoom).f())(o)
 });
if ri < 0i32 {
break 'c1;
}
let mut room: Ref<InteriorPlanner_FRoom> = (*(*(*levels).at(hs)).at(ri)).clone();
{
let __a2 = &(Arr::<bool>::of([false, true]));
let __n2 = __a2.Length();
let mut __i2 = 0i32;
'l2: while __i2 < __n2 {
let __x2 = __a2.ptr().add(__i2 as usize);
__i2 += 1;
let mut small: bool = (*__x2);
let mut h: Ref<InteriorPlanner_Hearth> = { let mut __o3 = InteriorPlanner_Hearth::make(); (*__o3.Storey.p()) = hs;(*__o3.Room.p()) = ri;(*__o3.W.p()) = (if small { 1.3f32 } else { 1.95f32 });(*__o3.D.p()) = (if small { 0.7f32 } else { 0.8f32 });(*__o3.Small.p()) = small;__o3 };
let mut cands: List<(i32, f32, f32)> = ListV::<(i32, f32, f32)>::new();
{
let mut side: i32 = 0i32;
'l4: while side < 4i32 {
'c4: {
let mut kind: i32 = ((*wallKind).f())(&room, side);
if (kind == 0i32) || ((kind == 1i32) && (((*doorOk).is_null()))) {
break 'c4;
}
let mut o: bool = (kind == 2i32);
let mut lo: f32 = (if (side % 2i32) == 0i32 { (*room.A0.p()) } else { (*room.B0.p()) });
let mut hi: f32 = (if (side % 2i32) == 0i32 { (*room.A1.p()) } else { (*room.B1.p()) });
let mut mid: f32 = ((lo + hi) / 2f32);
let mut bestAt: f32 = 0f32;
let mut bestCost: f32 = f32::MAX;
{
let mut at: f32 = ((lo + ((*h.W.p()) / 2f32)) + 0.1f32);
'l5: while at <= (((hi - ((*h.W.p()) / 2f32)) - 0.1f32) + 0.001f32) {
(*h.Side.p()) = side;
(*h.At.p()) = at;
if (m::absf((at - mid)) < bestCost) && InteriorPlanner::Fits(&h, levels, wallKind, stairZone, doorOk) {
bestAt = at;
bestCost = m::absf((at - mid));
}
at += 0.1f32;
}
}
if bestCost < f32::MAX {
cands.Add((side, bestAt, (bestCost + (if o { 100f32 } else { 0f32 }))));
}
}
side += 1;
}
}
if cands.Count() == 0i32 {
continue 'l2;
}
let mut least: f32 = f32::MAX;
{
let __a6 = &cands;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut c: (i32, f32, f32) = (*__x6);
least = m::minf(least, (c.2));
}
}
let mut top: List<(i32, f32, f32)> = cands.FindAll(|c_: &(i32, f32, f32)| -> bool { let mut c: (i32, f32, f32) = *c_;
((c.2 >= 100f32) == (least >= 100f32))
 });
let __t7 = (*top.at(((*rng).Next_1((top.Count()))))); (*h.Side.p()) = __t7.0; (*h.At.p()) = __t7.1; 
return h;
}
}
}
hs += 1;
}
}
return zero::<Ref<InteriorPlanner_Hearth>>();

unreachable!()
}
/// InteriorPlanner.cs:957
pub unsafe fn Fits(h: &Ref<InteriorPlanner_Hearth>, levels: &Arr<List<Ref<InteriorPlanner_FRoom>>>, wallKind: &Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32) -> i32>, stairZone: &Dl<dyn Fn(i32) -> InteriorPlanner_Box>, doorOk: &Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32, InteriorPlanner_Box) -> bool>) -> bool {
{
let mut st: i32 = (*(*h).Storey.p());
'l1: while st < (*levels).Length() {
{
if (*(*h).Room.p()) >= (*(*levels).at(st)).Count() {
return false;
}
let mut r: Ref<InteriorPlanner_FRoom> = (*(*(*levels).at(st)).at((*(*h).Room.p()))).clone();
let mut bx: InteriorPlanner_Box = InteriorPlanner_Hearth::Box(&*(*h), &r, st);
if InteriorPlanner_Box::Hits((&raw const bx).cast_mut(), ((*stairZone).f())(st), 0f32) {
return false;
}
let mut half: f32 = (if st == (*(*h).Storey.p()) { ((*(*h).W.p()) / 2f32) } else { 0.45f32 });
{
let __a2 = &(*r.Windows.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut ws: i32 = (*__x2).0;
let mut wat: f32 = (*__x2).1;
let mut wh: f32 = (*__x2).2;

if (ws == (*(*h).Side.p())) && (m::absf((wat - (*(*h).At.p()))) < ((half + wh) + 0.1f32)) {
return false;
}
}
}
{
let __a3 = &(*r.Doors.p());
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut ds: i32 = (*__x3).0;
let mut dat: f32 = (*__x3).1;
let mut dh: f32 = (*__x3).2;

if InteriorPlanner_Box::Hits((&mut InteriorPlanner::Swing(&r, ds, dat, dh) as *mut _), bx, 0f32) {
return false;
}
}
}
if !((*doorOk).is_null()) {
{
let mut ps: i32 = 0i32;
'l4: while ps < 4i32 {
if (((*wallKind).f())(&r, ps) == 1i32) && (!(((*doorOk).f())(&r, ps, bx))) {
return false;
}
ps += 1;
}
}
}
}
st += 1;
}
}
return true;

unreachable!()
}
/// InteriorPlanner.cs:976
#[inline]
pub unsafe fn FlueOf(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, h: &Ref<InteriorPlanner_Hearth>) -> Ref<Flue> {
let mut bx: InteriorPlanner_Box = InteriorPlanner::Against(r, (*(*h).Side.p()), (*(*h).At.p()), 0.9f32, 0.35f32);
return { let mut __o1 = Flue::make(); (*__o1.P.p()) = InteriorPlanner_Front::L(&*(*f), ((bx.A0 + bx.A1) / 2f32), ((bx.B0 + bx.B1) / 2f32));(*__o1.Along.p()) = (if ((*(*h).Side.p()) % 2i32) == 0i32 { InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32) } else { InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32) });(*__o1.Storey.p()) = (*(*h).Storey.p());__o1 };

unreachable!()
}
/// InteriorPlanner.cs:984
#[inline]
pub unsafe fn HearthItem(sp: &Ref<StoreyPlan>, f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, h: &Ref<InteriorPlanner_Hearth>, st: i32) -> (Nullable<InteriorPlanner_Box>, Nullable<InteriorPlanner_Box>) {
let mut fire: bool = (st == (*(*h).Storey.p()));
let mut w: f32 = (if fire { (*(*h).W.p()) } else { 0.9f32 });
let mut d: f32 = (if fire { (*(*h).D.p()) } else { 0.35f32 });
let __t1 = InteriorPlanner::WallPoint(f, r, (*(*h).Side.p()), (*(*h).At.p())); let mut origin: NVector2 = __t1.0;
let mut facing: NVector2 = __t1.1;

(*(*sp).Items.p()).Add(({ let mut __o2 = Item::make(); (*__o2.Piece.p()) = (if fire { (if (*(*h).Small.p()) { s!("f_hearth_small") } else { s!("f_hearth") }) } else { s!("i_flue") });(*__o2.P.p()) = origin;(*__o2.Facing.p()) = facing;(*__o2.W.p()) = w;(*__o2.D.p()) = d;(*__o2.Room.p()) = (*(*r).Kind.p());(*__o2.Back.p()) = true;__o2 }));
return (Nullable::some(InteriorPlanner::Against(r, (*(*h).Side.p()), (*(*h).At.p()), w, d)), (if fire { Nullable::some(InteriorPlanner::Against(r, (*(*h).Side.p()), (*(*h).At.p()), w, (d + 0.6f32))) } else { Nullable::none() }));

unreachable!()
}
/// InteriorPlanner.cs:994
#[inline]
pub unsafe fn WallPoint(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, side: i32, at: f32) -> (NVector2, NVector2) {
{ let __w1 = side; if (__w1 == 0i32) { (InteriorPlanner_Front::L(&*(*f), at, (*(*r).B0.p())), InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32)) } else if (__w1 == 2i32) { (InteriorPlanner_Front::L(&*(*f), at, (*(*r).B1.p())), InteriorPlanner_Front::Dir(&*(*f), 0f32, (-1f32))) } else if (__w1 == 1i32) { (InteriorPlanner_Front::L(&*(*f), (*(*r).A1.p()), at), InteriorPlanner_Front::Dir(&*(*f), (-1f32), 0f32)) } else { (InteriorPlanner_Front::L(&*(*f), (*(*r).A0.p()), at), InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32)) } }
}
/// InteriorPlanner.cs:1004
#[inline]
pub unsafe fn WallKind(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, side: i32) -> i32 {
(if !((*(*r).Kinds.p()).is_null()) { (*(*(*r).Kinds.p()).at(side)) } else { (if !InteriorPlanner::Outer(r, f, side) { 1i32 } else { (if (!((*(*f).Inner.p()).is_null())) && (*(*(*f).Open.p()).at(side)) { (if (*(*(*f).Annex.p()).at(side)) { 1i32 } else { 0i32 }) } else { 2i32 }) }) })
}
/// InteriorPlanner.cs:1008
#[inline]
pub unsafe fn Against(r: &Ref<InteriorPlanner_FRoom>, side: i32, at: f32, w: f32, d: f32) -> InteriorPlanner_Box {
{ let __w1 = side; if (__w1 == 0i32) { InteriorPlanner_Box::new((at - (w / 2f32)), (*(*r).B0.p()), (at + (w / 2f32)), ((*(*r).B0.p()) + d)) } else if (__w1 == 2i32) { InteriorPlanner_Box::new((at - (w / 2f32)), ((*(*r).B1.p()) - d), (at + (w / 2f32)), (*(*r).B1.p())) } else if (__w1 == 1i32) { InteriorPlanner_Box::new(((*(*r).A1.p()) - d), (at - (w / 2f32)), (*(*r).A1.p()), (at + (w / 2f32))) } else { InteriorPlanner_Box::new((*(*r).A0.p()), (at - (w / 2f32)), ((*(*r).A0.p()) + d), (at + (w / 2f32))) } }
}
/// InteriorPlanner.cs:1017
#[inline]
pub unsafe fn Swing(r: &Ref<InteriorPlanner_FRoom>, side: i32, at: f32, half: f32) -> InteriorPlanner_Box {
InteriorPlanner::Against(r, side, at, ((2f32 * half) + 0.3f32), 1.1f32)
}
/// InteriorPlanner.cs:1020
#[inline]
pub unsafe fn Outer(r: &Ref<InteriorPlanner_FRoom>, f: &Ref<InteriorPlanner_Front>, side: i32) -> bool {
{ let __w1 = side; if (__w1 == 0i32) { ((*(*r).B0.p()) < 0.01f32) } else if (__w1 == 1i32) { ((*(*r).A1.p()) > ((*(*f).A.p()) - 0.01f32)) } else if (__w1 == 2i32) { ((*(*r).B1.p()) > ((*(*f).B.p()) - 0.01f32)) } else { ((*(*r).A0.p()) < 0.01f32) } }
}
/// InteriorPlanner.cs:1030
pub unsafe fn Warehouse(p: &Ref<InteriorPlan>, rng: &Random) {
let mut f: Ref<InteriorPlanner_Front> = InteriorPlanner_Front::new(p);
let mut A: f32 = (*f.A.p());
let mut B: f32 = (*f.B.p());
let mut stair: bool = ((*(*p).Floors.p()) > 1i32);
let mut run: f32 = m::minf(4f32, ((B - 1.2f32) - 0.9f32));
let mut ladder: bool = (run < 2.2f32);
let mut sa0: f32 = 0f32;
let mut stairBox: InteriorPlanner_Box = InteriorPlanner_Box::new(sa0, 1.2f32, (sa0 + 1f32), (1.2f32 + run));
{
let mut st: i32 = 0i32;
'l1: while st < (*(*p).Floors.p()) {
{
let mut sp: Ref<StoreyPlan> = { let mut __o2 = StoreyPlan::make(); (*__o2.Index.p()) = st;(*__o2.Floor.p()) = ((st as f32) * (*(*p).Storey.p()));(*__o2.Clear.p()) = ((*(*p).Storey.p()) - 0.25f32);__o2 };
(*(*p).Storeys.p()).Add((sp.clone()));
let mut rooms: List<Ref<InteriorPlanner_FRoom>> = ListV::<Ref<InteriorPlanner_FRoom>>::new();
let mut hallRoom: Ref<InteriorPlanner_FRoom> = InteriorPlanner_FRoom::new((if st == 0i32 { RoomKind::Halle } else { RoomKind::Grenier }), 0f32, 0f32, A, B);
rooms.Add((hallRoom.clone()));
if (((st == 0i32) && ((A * B) > 110f32)) && (A > 7f32)) && (B > 6f32) {
let mut ow: f32 = 3.4f32;
let mut od: f32 = 3.2f32;
let mut office: Ref<InteriorPlanner_FRoom> = InteriorPlanner_FRoom::new(RoomKind::Bureau, (A - ow), (B - od), A, B);
rooms.Add((office.clone()));
(*sp.Walls.p()).Add(({ let mut __o3 = Partition::make(); (*__o3.A.p()) = InteriorPlanner_Front::L(&*f, ((A - ow) - 0.06f32), ((B - od) - 0.06f32));(*__o3.B.p()) = InteriorPlanner_Front::L(&*f, A, ((B - od) - 0.06f32));(*__o3.DoorAt.p()) = 0.9f32;(*__o3.HingeA.p()) = true;(*__o3.SwingLeft.p()) = false;(*__o3.Tag.p()) = s!("office");__o3 }));
(*sp.Walls.p()).Add(({ let mut __o4 = Partition::make(); (*__o4.A.p()) = InteriorPlanner_Front::L(&*f, ((A - ow) - 0.06f32), B);(*__o4.B.p()) = InteriorPlanner_Front::L(&*f, ((A - ow) - 0.06f32), ((B - od) - 0.06f32));(*__o4.Tag.p()) = s!("office");__o4 }));
if st == 0i32 {
InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*f, A, ((B - od) - 0.06f32)));
InteriorPlanner::Meets(p, InteriorPlanner_Front::L(&*f, ((A - ow) - 0.06f32), B));
}
(*office.Doors.p()).Add((0i32, (((A - ow) - 0.06f32) + 0.9f32), 0.45f32));
(*hallRoom.Doors.p()).Add((0i32, ((A - ow) + 0.9f32), 0.45f32));
}
{
let __a5 = &rooms;
let mut __i5 = 0i32;
'l5: while __i5 < __a5.Count() {
let __x5 = __a5.at(__i5);
__i5 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x5).clone();
InteriorPlanner::WindowsOf(p, &f, &r, st);
}
}
if stair && (st < ((*(*p).Floors.p()) - 1i32)) {
put_in(&raw mut (*sp.Up.p()), sp.is_shared(), { let mut __o6 = Flight::make(); (*__o6.Foot.p()) = InteriorPlanner_Front::L(&*f, (sa0 + 0.5f32), 1.2f32);(*__o6.Dir.p()) = InteriorPlanner_Front::Dir(&*f, 0f32, 1f32);(*__o6.Width.p()) = 1f32;(*__o6.Run.p()) = run;(*__o6.Rise.p()) = (*(*p).Storey.p());(*__o6.Ladder.p()) = ladder;__o6 });
}
if st > 0i32 {
put_in(&raw mut (*sp.Well.p()), sp.is_shared(), Arr::<NVector2>::of([InteriorPlanner_Front::L(&*f, sa0, 1.2f32), InteriorPlanner_Front::L(&*f, (sa0 + 1f32), 1.2f32), InteriorPlanner_Front::L(&*f, (sa0 + 1f32), (1.2f32 + run)), InteriorPlanner_Front::L(&*f, sa0, (1.2f32 + run))]));
if st == ((*(*p).Floors.p()) - 1i32) {
(*sp.Rails.p()).Add((InteriorPlanner_Front::L(&*f, (sa0 + 1f32), 1.2f32), InteriorPlanner_Front::L(&*f, (sa0 + 1f32), ((1.2f32 + run) - 0.9f32))));
(*sp.Rails.p()).Add((InteriorPlanner_Front::L(&*f, sa0, 1.2f32), InteriorPlanner_Front::L(&*f, (sa0 + 1f32), 1.2f32)));
}
}
{
let __a7 = &rooms;
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x7).clone();
(*sp.Rooms.p()).Add(({ let mut __o8 = Room::make(); (*__o8.Kind.p()) = (*r.Kind.p());(*__o8.Poly.p()) = Arr::<NVector2>::of([InteriorPlanner_Front::L(&*f, (*r.A0.p()), (*r.B0.p())), InteriorPlanner_Front::L(&*f, (*r.A1.p()), (*r.B0.p())), InteriorPlanner_Front::L(&*f, (*r.A1.p()), (*r.B1.p())), InteriorPlanner_Front::L(&*f, (*r.A0.p()), (*r.B1.p()))]);__o8 }));
}
}
let mut stairZone: InteriorPlanner_Box = InteriorPlanner_Box::new((sa0 - 0.1f32), 0.30000007f32, ((sa0 + 1f32) + 0.1f32), ((1.2f32 + run) + 0.9f32));
{
let __a9 = &rooms;
let mut __i9 = 0i32;
'l9: while __i9 < __a9.Count() {
let __x9 = __a9.at(__i9);
__i9 += 1;
let mut r: Ref<InteriorPlanner_FRoom> = (*__x9).clone();
InteriorPlanner::Furnish(p, &f, &sp, &r, rng, (if stair { stairZone } else { InteriorPlanner_Box::new((-9f32), (-9f32), (-8f32), (-8f32)) }), false, zero::<Nullable<InteriorPlanner_Box>>(), zero::<Nullable<InteriorPlanner_Box>>());
}
}
}
st += 1;
}
}
}
/// InteriorPlanner.cs:1071
#[inline]
pub unsafe fn Nave(p: &Ref<InteriorPlan>, rng: &Random) {
let mut f: Ref<InteriorPlanner_Front> = InteriorPlanner_Front::new(p);
let mut clear: f32 = (((*(*p).Storey.p()) * ((*(*p).Floors.p()) as f32)) - 0.3f32);
let mut sp: Ref<StoreyPlan> = { let mut __o1 = StoreyPlan::make(); (*__o1.Index.p()) = 0i32;(*__o1.Floor.p()) = 0f32;(*__o1.Clear.p()) = clear;__o1 };
(*(*p).Storeys.p()).Add((sp.clone()));
let mut nave: Ref<InteriorPlanner_FRoom> = InteriorPlanner_FRoom::new(RoomKind::Nef, 0f32, 0f32, (*f.A.p()), (*f.B.p()));
InteriorPlanner::WindowsOf(p, &f, &nave, 0i32);
(*sp.Rooms.p()).Add(({ let mut __o2 = Room::make(); (*__o2.Kind.p()) = RoomKind::Nef;(*__o2.Poly.p()) = Arr::<NVector2>::of([InteriorPlanner_Front::L(&*f, 0f32, 0f32), InteriorPlanner_Front::L(&*f, (*f.A.p()), 0f32), InteriorPlanner_Front::L(&*f, (*f.A.p()), (*f.B.p())), InteriorPlanner_Front::L(&*f, 0f32, (*f.B.p()))]);__o2 }));
InteriorPlanner::Furnish(p, &f, &sp, &nave, rng, InteriorPlanner_Box::new((-9f32), (-9f32), (-8f32), (-8f32)), true, zero::<Nullable<InteriorPlanner_Box>>(), zero::<Nullable<InteriorPlanner_Box>>());
}
/// InteriorPlanner.cs:1086
pub unsafe fn Core(p: &Ref<InteriorPlan>) -> Ref<InteriorPlanner_Front> {
let mut inner: Arr<NVector2> = InteriorPlanner::Inset(&InteriorPlanner::Simplify(&((*(*p).Outline.p()).clone())), (*(*p).Wall.p()));
let __t1 = InteriorPlanner::Inscribed(&inner); let mut x0: f32 = __t1.0;
let mut y0: f32 = __t1.1;
let mut x1: f32 = __t1.2;
let mut y1: f32 = __t1.3;

let mut side: i32 = 0i32;
{
let __a2 = &(*(*p).Openings.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut h: Ref<Hole> = (*__x2).clone();
if ((*h.Storey.p()) != 0i32) || ((*h.Kind.p()) != OpeningKind::Door) {
continue 'l2;
}
side = (InteriorPlanner_Front::Place(&*InteriorPlanner_Front::new_2((x1 - x0), (y1 - y0), 0i32, x0, y0, &inner), InteriorPlanner::HolePoint(p, &h))).0;
break 'l2;
}
}
let mut hits: f32 = InteriorPlanner::WingHits(p, &InteriorPlanner_Front::new_2((x1 - x0), (y1 - y0), side, x0, y0, &inner));
{
let mut k: i32 = 1i32;
'l3: while (k <= 3i32) && (hits > 0f32) {
{
let mut ps: i32 = ((side + k) % 4i32);
{
let mut i: i32 = 1i32;
'l4: while i <= 10i32 {
'c4: {
let mut d: f32 = ((i as f32) * 0.1f32);
let mut nx0: f32 = x0;
let mut ny0: f32 = y0;
let mut nx1: f32 = x1;
let mut ny1: f32 = y1;
's5: {
let __w5 = ps;
if __w5 == 0i32 {
ny0 += d;
break 's5;
} else if __w5 == 1i32 {
nx1 -= d;
break 's5;
} else if __w5 == 2i32 {
ny1 -= d;
break 's5;
} else {
nx0 += d;
break 's5;
}
}
if ((nx1 - nx0) < 2.4f32) || ((ny1 - ny0) < 2.4f32) {
break 'l4;
}
if InteriorPlanner::WingHits(p, &InteriorPlanner_Front::new_2((nx1 - nx0), (ny1 - ny0), side, nx0, ny0, &inner)) > 0f32 {
break 'c4;
}
hits = 0f32;
x0 = nx0;
y0 = ny0;
x1 = nx1;
y1 = ny1;
break 'l4;
}
i += 1;
}
}
}
k += 1;
}
}
let mut inside: f32 = m::maxf(InteriorPlanner::Area(&inner), 0.001f32);
(*(*p).Notes.p()).Add(({ let mut __s = String::new(); __s.push_str("lot irrégulier : rectangle de "); Fmt::fmt_(&(x1 - x0), "0.0", &mut __s); __s.push_str(" x "); Fmt::fmt_(&(y1 - y0), "0.0", &mut __s); __s.push_str(" m, "); Fmt::fmt_(&(((100f32 * (x1 - x0)) * (y1 - y0)) / inside), "0", &mut __s); __s.push_str(" % du dedans");  Str::new(&__s) }));
return InteriorPlanner_Front::new_2((x1 - x0), (y1 - y0), side, x0, y0, &inner);

unreachable!()
}
/// InteriorPlanner.cs:1123
pub unsafe fn WingHits(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>) -> f32 {
let mut worst: f32 = 0f32;
{
let __a1 = &InteriorPlanner::Wings(f, &(Arr::<bool>::of([false, true, true, true])));
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut w: Ref<InteriorPlanner_Wing> = (*__x1).clone();
let mut alongA: bool = ((*w.Side.p()) == 2i32);
let mut pos: f32 = (if (*w.Side.p()) == 2i32 { (*(*f).B.p()) } else { (if (*w.Side.p()) == 1i32 { (*(*f).A.p()) } else { 0f32 }) });
{
let __a2 = &(*w.Parts.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut lo: f32 = (*__x2).0;
let mut hi: f32 = (*__x2).1;

let mut a: NVector2 = (if alongA { InteriorPlanner_Front::L(&*(*f), lo, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, lo) });
let mut b: NVector2 = (if alongA { InteriorPlanner_Front::L(&*(*f), hi, pos) } else { InteriorPlanner_Front::L(&*(*f), pos, hi) });
worst = m::maxf(worst, m::maxf(InteriorPlanner::OpeningAt(p, a), InteriorPlanner::OpeningAt(p, b)));
}
}
}
}
return worst;

unreachable!()
}
/// InteriorPlanner.cs:1142
pub unsafe fn OneRoomIn(p: &Ref<InteriorPlan>, b: &Ref<Building>, f: &Ref<InteriorPlanner_Front>, rng: &Random, furnish: bool) {
let mut A: f32 = (*(*f).A.p());
let mut B: f32 = (*(*f).B.p());
let mut store: bool = ((*(*b).Kind.p()) == BuildingKind::Warehouse);
let mut kind: RoomKind = (if store { RoomKind::Halle } else { (if (*(*b).Kind.p()) == BuildingKind::Shed { RoomKind::Reserve } else { RoomKind::Piece }) });
let mut levels: Arr<List<Ref<InteriorPlanner_FRoom>>> = Arr::<List<Ref<InteriorPlanner_FRoom>>>::new((*(*p).Floors.p()));
{
let mut st: i32 = 0i32;
'l1: while st < (*(*p).Floors.p()) {
{
let mut r: Ref<InteriorPlanner_FRoom> = InteriorPlanner_FRoom::new((if st == 0i32 { kind } else { (if (*(*p).Wood.p()) || store { RoomKind::Grenier } else { RoomKind::Chambre }) }), 0f32, 0f32, A, B);
InteriorPlanner::WindowsOf(p, f, &r, st);
{ let __a2 = &levels; let __a2i = st; let __a2v = { let mut __o3 = ListV::<Ref<InteriorPlanner_FRoom>>::new(); __o3.Add((r.clone()));__o3 }; *__a2.at(__a2i) = __a2v; }
}
st += 1;
}
}
let mut ladder: InteriorPlanner_Box = InteriorPlanner_Box::new((A - 1f32), (B - 1.6f32), (A - 0.2f32), B);
#[inline]
unsafe fn Zone(p: &Ref<InteriorPlan>, ladder: InteriorPlanner_Box, st: i32) -> InteriorPlanner_Box {
(if (*(*p).Floors.p()) > 1i32 { ladder } else { InteriorPlanner_Box::new((-9f32), (-9f32), (-8f32), (-8f32)) })
}
let mut hearth: Ref<InteriorPlanner_Hearth> = zero::<Ref<InteriorPlanner_Hearth>>();
if (!((*(*f).Inner.p()).is_null())) && Facade::HasHearth(b) {
hearth = InteriorPlanner::PlaceHearth(&levels, &({ Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>) -> bool>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>| -> bool { { let __m4 = (*(*r).Kind.p()); ((__m4 == RoomKind::Piece) || (__m4 == RoomKind::Reserve)) }
 })) }), &({ let f = (*f).clone(); Dl::<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32) -> i32>::new(std::sync::Arc::new(move |r: &Ref<InteriorPlanner_FRoom>, side: i32| -> i32 { InteriorPlanner::WallKind(&f, r, side)
 })) }), &({ let p = (*p).clone(); Dl::<dyn Fn(i32) -> InteriorPlanner_Box>::new(std::sync::Arc::new(move |__0: i32| Zone(&p, ladder, __0))) }), &(zero::<Dl<dyn Fn(&Ref<InteriorPlanner_FRoom>, i32, InteriorPlanner_Box) -> bool>>()), rng);
}
if !(hearth.is_null()) {
put_in(&raw mut (*(*p).Flue.p()), (*p).is_shared(), InteriorPlanner::FlueOf(f, &((*(*levels.at((*hearth.Storey.p()))).at(0i32)).clone()), &hearth));
}
if !furnish {
return;
}
{
let mut st: i32 = 0i32;
'l5: while st < (*(*p).Floors.p()) {
{
let mut sp: Ref<StoreyPlan> = { let mut __o6 = StoreyPlan::make(); (*__o6.Index.p()) = st;(*__o6.Floor.p()) = ((st as f32) * (*(*p).Storey.p()));(*__o6.Clear.p()) = ((*(*p).Storey.p()) - (if (*(*p).Wood.p()) { 0.15f32 } else { 0.25f32 }));__o6 };
(*(*p).Storeys.p()).Add((sp.clone()));
let mut r: Ref<InteriorPlanner_FRoom> = (*(*levels.at(st)).at(0i32)).clone();
(*sp.Rooms.p()).Add(({ let mut __o7 = Room::make(); (*__o7.Kind.p()) = (*r.Kind.p());(*__o7.Poly.p()) = InteriorPlanner::RoomPoly(f, &r);__o7 }));
if ((*(*p).Floors.p()) > 1i32) && (st == 0i32) {
put_in(&raw mut (*sp.Up.p()), sp.is_shared(), { let mut __o8 = Flight::make(); (*__o8.Foot.p()) = InteriorPlanner_Front::L(&*(*f), (A - 0.6f32), (B - 1.2f32));(*__o8.Dir.p()) = InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32);(*__o8.Width.p()) = 0.6f32;(*__o8.Run.p()) = 0.8f32;(*__o8.Rise.p()) = (*(*p).Storey.p());(*__o8.Ladder.p()) = true;__o8 });
}
if st > 0i32 {
put_in(&raw mut (*sp.Well.p()), sp.is_shared(), Arr::<NVector2>::of([InteriorPlanner_Front::L(&*(*f), (A - 1f32), (B - 1.4f32)), InteriorPlanner_Front::L(&*(*f), (A - 0.2f32), (B - 1.4f32)), InteriorPlanner_Front::L(&*(*f), (A - 0.2f32), B), InteriorPlanner_Front::L(&*(*f), (A - 1f32), B)]));
}
let __t9 = (if (!(hearth.is_null())) && (st >= (*hearth.Storey.p())) { InteriorPlanner::HearthItem(&sp, f, &r, &hearth, st) } else { (Nullable::none(), Nullable::none()) }); let mut pre: Nullable<InteriorPlanner_Box> = __t9.0;
let mut clear: Nullable<InteriorPlanner_Box> = __t9.1;

InteriorPlanner::Furnish(p, f, &sp, &r, rng, Zone(p, ladder, st), false, pre, clear);
}
st += 1;
}
}
}
/// InteriorPlanner.cs:1180
pub unsafe fn OddOpenings(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, st: i32) {
{
let __a1 = &(*(*p).Openings.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut h: Ref<Hole> = (*__x1).clone();
if (*h.Storey.p()) != st {
continue 'l1;
}
if !((*(*r).Kinds.p()).is_null()) {
let __t2 = InteriorPlanner_Front::Place_2(&*(*f), InteriorPlanner::HolePoint(p, &h), (*(*r).A0.p()), (*(*r).B0.p()), (*(*r).A1.p()), (*(*r).B1.p())); let mut ws: i32 = __t2.0;
let mut wa: f32 = __t2.1;
let mut wout: f32 = __t2.2;

if (((*h.Kind.p()) != OpeningKind::Door) && ((*(*(*r).Kinds.p()).at(ws)) == 2i32)) && (wout <= ((*(*p).Wall.p()) + 0.35f32)) {
(*(*r).Windows.p()).Add((ws, wa, ((*h.Width.p()) / 2f32), (*h.Sill.p())));
}
continue 'l1;
}
let __t3 = InteriorPlanner_Front::Place(&*(*f), InteriorPlanner::HolePoint(p, &h)); let mut side: i32 = __t3.0;
let mut along: f32 = __t3.1;
let mut outBy: f32 = __t3.2;

let mut mine: bool = { let __w4 = side; if (__w4 == 0i32) { ((((*(*r).B0.p()) < 0.01f32) && (along >= (*(*r).A0.p()))) && (along <= (*(*r).A1.p()))) } else if (__w4 == 1i32) { ((((*(*r).A1.p()) > ((*(*f).A.p()) - 0.01f32)) && (along >= (*(*r).B0.p()))) && (along <= (*(*r).B1.p()))) } else if (__w4 == 2i32) { ((((*(*r).B1.p()) > ((*(*f).B.p()) - 0.01f32)) && (along >= (*(*r).A0.p()))) && (along <= (*(*r).A1.p()))) } else { ((((*(*r).A0.p()) < 0.01f32) && (along >= (*(*r).B0.p()))) && (along <= (*(*r).B1.p()))) } };
if !mine {
continue 'l1;
}
if (*h.Kind.p()) == OpeningKind::Door {
(*(*r).Doors.p()).Add((side, along, ((*h.Width.p()) / 2f32)));
} else if (!(*(*(*f).Open.p()).at(side))) && (outBy <= ((*(*p).Wall.p()) + 0.3f32)) {
(*(*r).Windows.p()).Add((side, along, ((*h.Width.p()) / 2f32), (*h.Sill.p())));
}
}
}
}
/// InteriorPlanner.cs:1207
#[inline]
pub unsafe fn HolePoint(p: &Ref<InteriorPlan>, h: &Ref<Hole>) -> NVector2 {
let mut a0: NVector2 = (*(*(*p).Outline.p()).at((*(*h).Edge.p())));
let mut a1: NVector2 = (*(*(*p).Outline.p()).at((((*(*h).Edge.p()) + 1i32) % (*(*p).Outline.p()).Length())));
return (a0 + (NVector2::Normalize((a1 - a0)) * (*(*h).At.p())));

unreachable!()
}
/// InteriorPlanner.cs:1216
pub unsafe fn RoomPoly(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>) -> Arr<NVector2> {
if !((*(*r).Poly.p()).is_null()) {
return (*(*r).Poly.p()).clone();
}
if ((*(*f).Inner.p()).is_null()) {
return Arr::<NVector2>::of([InteriorPlanner_Front::L(&*(*f), (*(*r).A0.p()), (*(*r).B0.p())), InteriorPlanner_Front::L(&*(*f), (*(*r).A1.p()), (*(*r).B0.p())), InteriorPlanner_Front::L(&*(*f), (*(*r).A1.p()), (*(*r).B1.p())), InteriorPlanner_Front::L(&*(*f), (*(*r).A0.p()), (*(*r).B1.p()))]);
}
let mut pts: List<NVector2> = ListV::<NVector2>::new();
{
let __a1 = &(*(*f).Inner.p());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut q: NVector2 = (*__x1);
let __t2 = InteriorPlanner_Front::Inv(&*(*f), q); let mut a: f32 = __t2.0;
let mut b: f32 = __t2.1;

pts.Add(NVector2::new(a, b));
}
}
if ((*(*r).A0.p()) > 0.01f32) || (*(*(*f).Annex.p()).at(3i32)) {
pts = InteriorPlanner::ClipHalf(&pts, NVector2::new(1f32, 0f32), (*(*r).A0.p()));
}
if ((*(*r).A1.p()) < ((*(*f).A.p()) - 0.01f32)) || (*(*(*f).Annex.p()).at(1i32)) {
pts = InteriorPlanner::ClipHalf(&pts, NVector2::new((-1f32), 0f32), (-(*(*r).A1.p())));
}
if (*(*r).B0.p()) > 0.01f32 {
pts = InteriorPlanner::ClipHalf(&pts, NVector2::new(0f32, 1f32), (*(*r).B0.p()));
}
if ((*(*r).B1.p()) < ((*(*f).B.p()) - 0.01f32)) || (*(*(*f).Annex.p()).at(2i32)) {
pts = InteriorPlanner::ClipHalf(&pts, NVector2::new(0f32, (-1f32)), (-(*(*r).B1.p())));
}
let mut res: Arr<NVector2> = Arr::<NVector2>::new(pts.Count());
{
let mut i: i32 = 0i32;
'l3: while i < pts.Count() {
(*res.at(i)) = InteriorPlanner_Front::L(&*(*f), (*pts.at(i)).X, (*pts.at(i)).Y);
i += 1;
}
}
return res;

unreachable!()
}
/// InteriorPlanner.cs:1233
#[inline]
pub unsafe fn ClipHalf(poly: &List<NVector2>, n: NVector2, c: f32) -> List<NVector2> {
let mut res: List<NVector2> = ListV::<NVector2>::new();
{
let mut i: i32 = 0i32;
'l1: while i < (*poly).Count() {
{
let mut a: NVector2 = (*(*poly).at(i));
let mut b: NVector2 = (*(*poly).at(((i + 1i32) % (*poly).Count())));
let mut da: f32 = (NVector2::Dot(n, a) - c);
let mut db: f32 = (NVector2::Dot(n, b) - c);
if da >= 0f32 {
res.Add(a);
}
if (da >= 0f32) != (db >= 0f32) {
res.Add((a + ((b - a) * (da / (da - db)))));
}
}
i += 1;
}
}
return res;

unreachable!()
}
/// InteriorPlanner.cs:1254
#[inline]
pub unsafe fn OpeningHit(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>, alongB: bool, pos: f32, lo: f32, hi: f32) -> f32 {
let __t1 = InteriorPlanner::Reach_2(f, alongB, pos, lo, hi); let mut l: f32 = __t1.0;
let mut h: f32 = __t1.1;

let mut e0: NVector2 = (if alongB { InteriorPlanner_Front::L(&*(*f), pos, l) } else { InteriorPlanner_Front::L(&*(*f), l, pos) });
let mut e1: NVector2 = (if alongB { InteriorPlanner_Front::L(&*(*f), pos, h) } else { InteriorPlanner_Front::L(&*(*f), h, pos) });
return m::maxf(InteriorPlanner::OpeningAt(p, e0), InteriorPlanner::OpeningAt(p, e1));

unreachable!()
}
/// InteriorPlanner.cs:1268
pub unsafe fn Meets(p: &Ref<InteriorPlan>, q: NVector2) {
let mut n: i32 = (*(*p).Outline.p()).Length();
{
let mut e: i32 = 0i32;
'l1: while e < n {
'c1: {
let mut a: NVector2 = (*(*(*p).Outline.p()).at(e));
let mut ab: NVector2 = ((*(*(*p).Outline.p()).at(((e + 1i32) % n))) - a);
let mut len: f32 = ab.Length();
if len < 0.001f32 {
break 'c1;
}
let mut u: NVector2 = (ab / len);
let mut d: NVector2 = (q - a);
let mut t: f32 = NVector2::Dot(d, u);
if ((t < (-0.05f32)) || (t > (len + 0.05f32))) || (m::absf(((u.X * d.Y) - (u.Y * d.X))) > ((*(*p).Wall.p()) + 0.25f32)) {
break 'c1;
}
{
let __a2 = &(*(*p).Openings.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut h: Ref<Hole> = (*__x2).clone();
if ((((*h.Edge.p()) == e) && ((*h.Kind.p()) != OpeningKind::Door)) && ((((((*h.Width.p()) / 2f32) + 0.06f32) + 0.15f32) - m::absf((t - (*h.At.p())))) > 0f32)) && (!((*(*p).Blocked.p()).Contains(&h))) {
(*(*p).Blocked.p()).Add((h.clone()));
}
}
}
}
e += 1;
}
}
}
/// InteriorPlanner.cs:1289
pub unsafe fn OpeningAt(p: &Ref<InteriorPlan>, q: NVector2) -> f32 {
let mut worst: f32 = 0f32;
let mut n: i32 = (*(*p).Outline.p()).Length();
{
let mut e: i32 = 0i32;
'l1: while e < n {
'c1: {
let mut a: NVector2 = (*(*(*p).Outline.p()).at(e));
let mut ab: NVector2 = ((*(*(*p).Outline.p()).at(((e + 1i32) % n))) - a);
let mut len: f32 = ab.Length();
if len < 0.001f32 {
break 'c1;
}
let mut u: NVector2 = (ab / len);
let mut d: NVector2 = (q - a);
let mut t: f32 = NVector2::Dot(d, u);
if ((t < (-0.05f32)) || (t > (len + 0.05f32))) || (m::absf(((u.X * d.Y) - (u.Y * d.X))) > ((*(*p).Wall.p()) + 0.25f32)) {
break 'c1;
}
{
let __a2 = &(*(*p).Openings.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut h: Ref<Hole> = (*__x2).clone();
if (*h.Edge.p()) == e {
worst = m::maxf(worst, (((((*h.Width.p()) / 2f32) + 0.06f32) + 0.35f32) - m::absf((t - (*h.At.p())))));
}
}
}
}
e += 1;
}
}
return worst;

unreachable!()
}
/// InteriorPlanner.cs:1312
pub unsafe fn Reach(f: &Ref<InteriorPlanner_Front>, alongB: bool, pos: f32, lo: f32, hi: f32, wings: &List<Ref<InteriorPlanner_Wing>>) -> (f32, f32) {
let __t1 = InteriorPlanner::Reach_2(f, alongB, pos, lo, hi); let mut l: f32 = __t1.0;
let mut h: f32 = __t1.1;

if (((*wings).is_null())) || ((*wings).Count() == 0i32) {
return (l, h);
}
#[inline]
unsafe fn InWing(wings: &List<Ref<InteriorPlanner_Wing>>, side: i32, q: NVector2) -> bool {
{
let __a2 = wings;
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut w: Ref<InteriorPlanner_Wing> = (*__x2).clone();
if (((*w.Side.p()) == side) && (!((*w.Poly.p()).is_null()))) && InteriorPlanner::InPoly(&((*w.Poly.p()).clone()), q) {
return true;
}
}
}
return false;

unreachable!()
}
if (alongB && (h > (hi + 0.01f32))) && InWing(wings, 2i32, InteriorPlanner_Front::L(&*(*f), pos, ((*(*f).B.p()) + 0.3f32))) {
h = hi;
}
if ((!alongB) && (h > (hi + 0.01f32))) && InWing(wings, 1i32, InteriorPlanner_Front::L(&*(*f), ((*(*f).A.p()) + 0.3f32), pos)) {
h = hi;
}
if ((!alongB) && (l < (lo - 0.01f32))) && InWing(wings, 3i32, InteriorPlanner_Front::L(&*(*f), (-0.3f32), pos)) {
l = lo;
}
return (l, h);

unreachable!()
}
/// InteriorPlanner.cs:1328
pub unsafe fn Reach_2(f: &Ref<InteriorPlanner_Front>, alongB: bool, pos: f32, lo: f32, hi: f32) -> (f32, f32) {
if ((*(*f).Inner.p()).is_null()) {
return (lo, hi);
}
let mut end: f32 = (if alongB { (*(*f).B.p()) } else { (*(*f).A.p()) });
let mut outLo: bool = (lo < 0.01f32);
let mut outHi: bool = (hi > (end - 0.01f32));
if (!outLo) && (!outHi) {
return (lo, hi);
}
let mut bestLo: f32 = f32::MIN;
let mut bestHi: f32 = f32::MAX;
let mut n: i32 = (*(*f).Inner.p()).Length();
{
let mut i: i32 = 0i32;
'l1: while i < n {
'c1: {
let __t2 = InteriorPlanner_Front::Inv(&*(*f), (*(*(*f).Inner.p()).at(i))); let mut a0: f32 = __t2.0;
let mut b0: f32 = __t2.1;

let __t3 = InteriorPlanner_Front::Inv(&*(*f), (*(*(*f).Inner.p()).at(((i + 1i32) % n)))); let mut a1: f32 = __t3.0;
let mut b1: f32 = __t3.1;

let mut u0: f32 = (if alongB { a0 } else { b0 });
let mut u1: f32 = (if alongB { a1 } else { b1 });
let mut v0: f32 = (if alongB { b0 } else { a0 });
let mut v1: f32 = (if alongB { b1 } else { a1 });
if (((u0 - pos) * (u1 - pos)) > 0f32) || (m::absf((u1 - u0)) < 1E-06f32) {
break 'c1;
}
let mut v: f32 = (v0 + (((v1 - v0) * (pos - u0)) / (u1 - u0)));
if (v <= (lo + 0.01f32)) && (v > bestLo) {
bestLo = v;
}
if (v >= (hi - 0.01f32)) && (v < bestHi) {
bestHi = v;
}
}
i += 1;
}
}
return ((if outLo && (bestLo > f32::MIN) { bestLo } else { lo }), (if outHi && (bestHi < f32::MAX) { bestHi } else { hi }));

unreachable!()
}
/// InteriorPlanner.cs:1356
pub unsafe fn Furnish(p: &Ref<InteriorPlan>, f: &Ref<InteriorPlanner_Front>, sp: &Ref<StoreyPlan>, r: &Ref<InteriorPlanner_FRoom>, rng: &Random, stair: InteriorPlanner_Box, rich: bool, pre: Nullable<InteriorPlanner_Box>, preClear: Nullable<InteriorPlanner_Box>) {
let mut blocked: List<InteriorPlanner_Box> = { let mut __o1 = ListV::<InteriorPlanner_Box>::new(); __o1.Add(stair);__o1 };
let mut furn: List<InteriorPlanner_Box> = ListV::<InteriorPlanner_Box>::new();
{
let __a2 = &(*(*r).Doors.p());
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut side: i32 = (*__x2).0;
let mut at: f32 = (*__x2).1;
let mut half: f32 = (*__x2).2;

blocked.Add(InteriorPlanner::Swing(r, side, at, half));
}
}
let mut pb: InteriorPlanner_Box = zero::<InteriorPlanner_Box>();
if pre.has && { pb = pre.v; true } {
furn.Add(pb);
}
let mut pc: InteriorPlanner_Box = zero::<InteriorPlanner_Box>();
if preClear.has && { pc = preClear.v; true } {
blocked.Add(pc);
}
#[inline]
unsafe fn Free(blocked: &List<InteriorPlanner_Box>, furn: &List<InteriorPlanner_Box>, bx: InteriorPlanner_Box, m_: f32) -> bool {
{
let __a3 = blocked;
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut t: InteriorPlanner_Box = (*__x3);
if InteriorPlanner_Box::Hits((&raw const bx).cast_mut(), t, m_) {
return false;
}
}
}
{
let __a4 = furn;
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut t: InteriorPlanner_Box = (*__x4);
if InteriorPlanner_Box::Hits((&raw const bx).cast_mut(), t, m_) {
return false;
}
}
}
return true;

unreachable!()
}
#[inline]
unsafe fn L(f: &Ref<InteriorPlanner_Front>, a: f32, b: f32) -> NVector2 {
InteriorPlanner_Front::L(&*(*f), a, b)
}
#[inline]
unsafe fn Off(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, p: &Ref<InteriorPlan>, side: i32) -> f32 {
(if InteriorPlanner::WallKind(f, r, side) == 1i32 { ((if (*(*p).Wood.p()) { 0.04f32 } else { 0.06f32 }) + 0.02f32) } else { 0.02f32 })
}
#[inline]
unsafe fn Against(r: &Ref<InteriorPlanner_FRoom>, f: &Ref<InteriorPlanner_Front>, p: &Ref<InteriorPlan>, side: i32, at: f32, w: f32, d: f32) -> InteriorPlanner_Box {
InteriorPlanner::Against(r, side, at, w, (d + Off(f, r, p, side)))
}
#[inline]
unsafe fn Depth(r: &Ref<InteriorPlanner_FRoom>, side: i32) -> f32 {
(if (side % 2i32) == 0i32 { InteriorPlanner_FRoom::get_Dp(&*(*r)) } else { InteriorPlanner_FRoom::get_Wd(&*(*r)) })
}
#[inline]
unsafe fn Backed(r: &Ref<InteriorPlanner_FRoom>, f: &Ref<InteriorPlanner_Front>, p: &Ref<InteriorPlan>, side: i32, at: f32) -> (NVector2, NVector2) {
let mut o: f32 = Off(f, r, p, side);
return { let __w5 = side; if (__w5 == 0i32) { (L(f, at, ((*(*r).B0.p()) + o)), InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32)) } else if (__w5 == 2i32) { (L(f, at, ((*(*r).B1.p()) - o)), InteriorPlanner_Front::Dir(&*(*f), 0f32, (-1f32))) } else if (__w5 == 1i32) { (L(f, ((*(*r).A1.p()) - o), at), InteriorPlanner_Front::Dir(&*(*f), (-1f32), 0f32)) } else { (L(f, ((*(*r).A0.p()) + o), at), InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32)) } };

unreachable!()
}
#[inline]
unsafe fn WindowBefore(r: &Ref<InteriorPlanner_FRoom>, side: i32, at: f32, w: f32, tall: bool) -> bool {
{
let __a6 = &(*(*r).Windows.p());
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut ws: i32 = (*__x6).0;
let mut wat: f32 = (*__x6).1;
let mut wh: f32 = (*__x6).2;
let mut sill: f32 = (*__x6).3;

if ((ws == side) && (m::absf((wat - at)) < (((w / 2f32) + wh) + 0.1f32))) && (tall || (sill < 0.7f32)) {
return true;
}
}
}
return false;

unreachable!()
}
#[inline]
unsafe fn Wall(f: &Ref<InteriorPlanner_Front>, r: &Ref<InteriorPlanner_FRoom>, furn: &List<InteriorPlanner_Box>, stair: InteriorPlanner_Box, rng: &Random, sp: &Ref<StoreyPlan>, p: &Ref<InteriorPlan>, blocked: &List<InteriorPlanner_Box>, piece: &Str, w: f32, d: f32, tall: bool, cloth: i32, before: f32) -> bool {
let mut cands: List<(i32, f32)> = ListV::<(i32, f32)>::new();
{
let mut side: i32 = 0i32;
'l7: while side < 4i32 {
'c7: {
if (InteriorPlanner::WallKind(f, r, side) == 0i32) || (Depth(r, side) < ((d + Off(f, r, p, side)) + before)) {
break 'c7;
}
let mut lo: f32 = (if (side % 2i32) == 0i32 { (*(*r).A0.p()) } else { (*(*r).B0.p()) });
let mut hi: f32 = (if (side % 2i32) == 0i32 { (*(*r).A1.p()) } else { (*(*r).B1.p()) });
{
let mut at: f32 = ((lo + (w / 2f32)) + 0.05f32);
'l8: while at <= (((hi - (w / 2f32)) - 0.05f32) + 0.001f32) {
'c8: {
let mut bx: InteriorPlanner_Box = Against(r, f, p, side, at, w, d);
if (!Free(blocked, furn, bx, 0.05f32)) || WindowBefore(r, side, at, w, tall) {
break 'c8;
}
let mut room: InteriorPlanner_Box = Against(r, f, p, side, at, w, (d + before));
let mut ok: bool = true;
{
let __a9 = furn;
let mut __i9 = 0i32;
'l9: while __i9 < __a9.Count() {
let __x9 = __a9.at(__i9);
__i9 += 1;
let mut t: InteriorPlanner_Box = (*__x9);
if InteriorPlanner_Box::Hits((&raw const room).cast_mut(), t, 0f32) {
ok = false;
break 'l9;
}
}
}
if (!ok) || InteriorPlanner_Box::Hits((&raw const room).cast_mut(), stair, 0f32) {
break 'c8;
}
cands.Add((side, at));
}
at += 0.2f32;
}
}
}
side += 1;
}
}
if cands.Count() == 0i32 {
return false;
}
let __t10 = (*cands.at(((*rng).Next_1((cands.Count()))))); let mut cs: i32 = __t10.0;
let mut cat: f32 = __t10.1;

(*furn).Add(Against(r, f, p, cs, cat, w, d));
let __t11 = Backed(r, f, p, cs, cat); let mut origin: NVector2 = __t11.0;
let mut facing: NVector2 = __t11.1;

let mut centred: bool = (*InteriorPlanner_CentredPieces.p()).Contains(piece);
(*(*sp).Items.p()).Add(({ let mut __o12 = Item::make(); (*__o12.Piece.p()) = (*piece).clone();(*__o12.P.p()) = (if centred { (origin + (facing * (d / 2f32))) } else { origin });(*__o12.Facing.p()) = facing;(*__o12.W.p()) = w;(*__o12.D.p()) = d;(*__o12.Room.p()) = (*(*r).Kind.p());(*__o12.Cloth.p()) = cloth;(*__o12.Back.p()) = (!centred);__o12 }));
return true;

unreachable!()
}
#[inline]
unsafe fn Bed(r: &Ref<InteriorPlanner_FRoom>, f: &Ref<InteriorPlanner_Front>, stair: InteriorPlanner_Box, furn: &List<InteriorPlanner_Box>, sp: &Ref<StoreyPlan>, p: &Ref<InteriorPlan>, blocked: &List<InteriorPlanner_Box>, rng: &Random, cloth: i32) -> bool {
let mut bw: f32 = 1.05f32;
let mut bd: f32 = 2.05f32;
let mut nw: f32 = 0.45f32;
let mut nd: f32 = 0.4f32;
let mut ds: i32 = (if (*(*r).Doors.p()).Count() > 0i32 { (*(*(*r).Doors.p()).at(0i32)).0 } else { 0i32 });
{
let __a13 = &(Arr::<i32>::of([((ds + 2i32) % 4i32), ((ds + 1i32) % 4i32), ((ds + 3i32) % 4i32), ds]));
let __n13 = __a13.Length();
let mut __i13 = 0i32;
'l13: while __i13 < __n13 {
let __x13 = __a13.ptr().add(__i13 as usize);
__i13 += 1;
let mut side: i32 = (*__x13);
if (InteriorPlanner::WallKind(f, r, side) == 0i32) || (Depth(r, side) < ((2.05f32 + Off(f, r, p, side)) + 0.65f32)) {
continue 'l13;
}
let mut lo: f32 = (if (side % 2i32) == 0i32 { (*(*r).A0.p()) } else { (*(*r).B0.p()) });
let mut hi: f32 = (if (side % 2i32) == 0i32 { (*(*r).A1.p()) } else { (*(*r).B1.p()) });
let mut mid: f32 = ((lo + hi) / 2f32);
{
let mut dm: f32 = 0f32;
'l14: while dm <= ((hi - lo) / 2f32) {
{
{
let __a15 = &(if dm == 0f32 { Arr::<f32>::of([mid]) } else { Arr::<f32>::of([(mid - dm), (mid + dm)]) });
let __n15 = __a15.Length();
let mut __i15 = 0i32;
'l15: while __i15 < __n15 {
let __x15 = __a15.ptr().add(__i15 as usize);
__i15 += 1;
let mut at: f32 = (*__x15);
if (((at - 0.525f32) - 0.6f32) < (lo - 0.001f32)) || (((at + 0.525f32) + 0.6f32) > (hi + 0.001f32)) {
continue 'l15;
}
let mut bx: InteriorPlanner_Box = Against(r, f, p, side, at, 1.05f32, 2.05f32);
if (!Free(blocked, furn, bx, 0.05f32)) || WindowBefore(r, side, at, 1.05f32, false) {
continue 'l15;
}
let mut room: InteriorPlanner_Box = Against(r, f, p, side, at, 2.25f32, 2.65f32);
let mut ok: bool = (!InteriorPlanner_Box::Hits((&raw const room).cast_mut(), stair, 0f32));
{
let __a16 = furn;
let mut __i16 = 0i32;
'l16: while __i16 < __a16.Count() {
let __x16 = __a16.at(__i16);
__i16 += 1;
let mut t: InteriorPlanner_Box = (*__x16);
if InteriorPlanner_Box::Hits((&raw const room).cast_mut(), t, 0f32) {
ok = false;
break 'l16;
}
}
}
if !ok {
continue 'l15;
}
(*furn).Add(bx);
let __t17 = Backed(r, f, p, side, at); let mut origin: NVector2 = __t17.0;
let mut facing: NVector2 = __t17.1;

(*(*sp).Items.p()).Add(({ let mut __o18 = Item::make(); (*__o18.Piece.p()) = s!("f_bed");(*__o18.P.p()) = origin;(*__o18.Facing.p()) = facing;(*__o18.W.p()) = 1.05f32;(*__o18.D.p()) = 2.05f32;(*__o18.Room.p()) = (*(*r).Kind.p());(*__o18.Cloth.p()) = cloth;(*__o18.Back.p()) = true;__o18 }));
{
let __a19 = &(Arr::<i32>::of([(-1i32), 1i32]));
let __n19 = __a19.Length();
let mut __i19 = 0i32;
'l19: while __i19 < __n19 {
let __x19 = __a19.ptr().add(__i19 as usize);
__i19 += 1;
let mut sg: i32 = (*__x19);
let mut nat: f32 = (at + ((sg as f32) * 0.78999996f32));
let mut nb: InteriorPlanner_Box = Against(r, f, p, side, nat, 0.45f32, 0.4f32);
if !Free(blocked, furn, nb, 0.02f32) {
continue 'l19;
}
(*furn).Add(nb);
let __t20 = Backed(r, f, p, side, nat); let mut no: NVector2 = __t20.0;
let mut nf: NVector2 = __t20.1;

(*(*sp).Items.p()).Add(({ let mut __o21 = Item::make(); (*__o21.Piece.p()) = s!("f_nightstand");(*__o21.P.p()) = no;(*__o21.Facing.p()) = nf;(*__o21.W.p()) = 0.45f32;(*__o21.D.p()) = 0.4f32;(*__o21.Room.p()) = (*(*r).Kind.p());(*__o21.Back.p()) = true;__o21 }));
}
}
return true;
}
}
}
dm += 0.2f32;
}
}
}
}
return Wall(f, r, furn, stair, rng, sp, p, blocked, &s!("f_bed"), 1.05f32, 2.05f32, false, cloth, 0.6f32);

unreachable!()
}
#[inline]
unsafe fn Centre(r: &Ref<InteriorPlanner_FRoom>, furn: &List<InteriorPlanner_Box>, f: &Ref<InteriorPlanner_Front>, sp: &Ref<StoreyPlan>, rng: &Random, blocked: &List<InteriorPlanner_Box>, piece: &Str, w: f32, d: f32, cloth: i32, chairs: bool, flat: bool, backed: bool) -> bool {
let mut ds: i32 = (if (*(*r).Doors.p()).Count() > 0i32 { (*(*(*r).Doors.p()).at(0i32)).0 } else { (-1i32) });
{
let __a22 = &(if backed && (ds >= 0i32) { Arr::<bool>::of([((ds % 2i32) == 0i32), ((ds % 2i32) != 0i32)]) } else { Arr::<bool>::of([(InteriorPlanner_FRoom::get_Wd(&*(*r)) >= InteriorPlanner_FRoom::get_Dp(&*(*r))), (InteriorPlanner_FRoom::get_Wd(&*(*r)) < InteriorPlanner_FRoom::get_Dp(&*(*r)))]) });
let __n22 = __a22.Length();
let mut __i22 = 0i32;
'l22: while __i22 < __n22 {
let __x22 = __a22.ptr().add(__i22 as usize);
__i22 += 1;
let mut alongA: bool = (*__x22);
let mut hw: f32 = ((if alongA { w } else { d }) / 2f32);
let mut hd: f32 = ((if alongA { d } else { w }) / 2f32);
let mut side: f32 = (if flat { 0.4f32 } else { (if chairs { 0.95f32 } else { 0.85f32 }) });
let mut ends: f32 = (if flat { 0.4f32 } else { (if chairs { 0.8f32 } else { 0.85f32 }) });
let mut ma: f32 = (if alongA { ends } else { side });
let mut mb: f32 = (if alongA { side } else { ends });
if (InteriorPlanner_FRoom::get_Wd(&*(*r)) < (2f32 * (hw + ma))) || (InteriorPlanner_FRoom::get_Dp(&*(*r)) < (2f32 * (hd + mb))) {
continue 'l22;
}
let mut mca: f32 = (((*(*r).A0.p()) + (*(*r).A1.p())) / 2f32);
let mut mcb: f32 = (((*(*r).B0.p()) + (*(*r).B1.p())) / 2f32);
let mut ca: f32 = 0f32;
let mut cb: f32 = 0f32;
let mut bestD: f32 = f32::MAX;
{
let mut da: f32 = (-1.2f32);
'l23: while da <= 1.21f32 {
{
{
let mut db: f32 = (-1.2f32);
'l24: while db <= 1.21f32 {
'c24: {
let mut qa: f32 = (mca + da);
let mut qb: f32 = (mcb + db);
let mut dist: f32 = ((da * da) + (db * db));
if ((((dist >= bestD) || ((qa - hw) < ((*(*r).A0.p()) + ma))) || ((qa + hw) > ((*(*r).A1.p()) - ma))) || ((qb - hd) < ((*(*r).B0.p()) + mb))) || ((qb + hd) > ((*(*r).B1.p()) - mb)) {
break 'c24;
}
let mut q: InteriorPlanner_Box = InteriorPlanner_Box::new((qa - hw), (qb - hd), (qa + hw), (qb + hd));
let mut ok: bool = (if flat { Free(blocked, furn, q, 0f32) } else { Free(blocked, furn, q, 0.1f32) });
if ok && (!flat) {
let mut way: InteriorPlanner_Box = InteriorPlanner_Box::new(((qa - hw) - ma), ((qb - hd) - mb), ((qa + hw) + ma), ((qb + hd) + mb));
{
let __a25 = furn;
let mut __i25 = 0i32;
'l25: while __i25 < __a25.Count() {
let __x25 = __a25.at(__i25);
__i25 += 1;
let mut t: InteriorPlanner_Box = (*__x25);
if InteriorPlanner_Box::Hits((&raw const way).cast_mut(), t, 0f32) {
ok = false;
break 'l25;
}
}
}
}
if ok {
ca = qa;
cb = qb;
bestD = dist;
}
}
db += 0.2f32;
}
}
}
da += 0.2f32;
}
}
if bestD == f32::MAX {
continue 'l22;
}
let mut bx: InteriorPlanner_Box = InteriorPlanner_Box::new((ca - hw), (cb - hd), (ca + hw), (cb + hd));
if !flat {
(*furn).Add(bx);
}
let mut face: NVector2 = (if alongA { InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32) } else { InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32) });
let mut at: NVector2 = L(f, ca, cb);
if backed {
face = { let __w26 = ds; if (__w26 == 0i32) { InteriorPlanner_Front::Dir(&*(*f), 0f32, (-1f32)) } else if (__w26 == 2i32) { InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32) } else if (__w26 == 1i32) { InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32) } else if (__w26 == 3i32) { InteriorPlanner_Front::Dir(&*(*f), (-1f32), 0f32) } else { face } };
if alongA != ((ds % 2i32) == 0i32) {
face = (if alongA { InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32) } else { InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32) });
}
at -= face * (d / 2f32);
}
(*(*sp).Items.p()).Add(({ let mut __o27 = Item::make(); (*__o27.Piece.p()) = (*piece).clone();(*__o27.P.p()) = at;(*__o27.Facing.p()) = face;(*__o27.W.p()) = w;(*__o27.D.p()) = d;(*__o27.Room.p()) = (*(*r).Kind.p());(*__o27.Cloth.p()) = cloth;(*__o27.Back.p()) = backed;__o27 }));
if !chairs {
return true;
}
let mut per: i32 = (if w >= 1.5f32 { 2i32 } else { 1i32 });
{
let mut s_: i32 = (-1i32);
'l28: while s_ <= 1i32 {
{
{
let mut k: i32 = 0i32;
'l29: while k < per {
'c29: {
let mut off: f32 = (if per == 1i32 { 0f32 } else { (if k == 0i32 { (-0.4f32) } else { 0.4f32 }) });
let mut da: f32 = (if alongA { off } else { ((s_ as f32) * (hw + 0.35f32)) });
let mut db: f32 = (if alongA { ((s_ as f32) * (hd + 0.35f32)) } else { off });
let mut cbx: InteriorPlanner_Box = InteriorPlanner_Box::new(((ca + da) - 0.22f32), ((cb + db) - 0.22f32), ((ca + da) + 0.22f32), ((cb + db) + 0.22f32));
if (!Free(blocked, furn, cbx, 0f32)) || ((*rng).NextDouble() < 0.15f64) {
break 'c29;
}
(*furn).Add(cbx);
let mut toTable: NVector2 = (if alongA { InteriorPlanner_Front::Dir(&*(*f), 0f32, ((-s_) as f32)) } else { InteriorPlanner_Front::Dir(&*(*f), ((-s_) as f32), 0f32) });
(*(*sp).Items.p()).Add(({ let mut __o30 = Item::make(); (*__o30.Piece.p()) = s!("f_chair");(*__o30.P.p()) = L(f, (ca + da), (cb + db));(*__o30.Facing.p()) = toTable;(*__o30.W.p()) = 0.45f32;(*__o30.D.p()) = 0.45f32;(*__o30.Room.p()) = (*(*r).Kind.p());__o30 }));
}
k += 1;
}
}
}
s_ += 2i32;
}
}
return true;
}
}
return false;

unreachable!()
}
#[inline]
unsafe fn WallTable(sp: &Ref<StoreyPlan>, f: &Ref<InteriorPlanner_Front>, furn: &List<InteriorPlanner_Box>, r: &Ref<InteriorPlanner_FRoom>, stair: InteriorPlanner_Box, rng: &Random, p: &Ref<InteriorPlan>, blocked: &List<InteriorPlanner_Box>, piece: &Str, w: f32, d: f32, chairs: bool, backed: bool) -> bool {
let mut n0: i32 = (*(*sp).Items.p()).Count();
if !Wall(f, r, furn, stair, rng, sp, p, blocked, piece, w, d, false, 0i32, (if chairs { 1.3f32 } else { 0.9f32 })) {
return false;
}
let mut it: Ref<Item> = (*(*(*sp).Items.p()).at(n0)).clone();
let mut fc: NVector2 = (*it.Facing.p());
let mut along: NVector2 = NVector2::new((-(fc.Y)), (fc.X));
if !chairs {
return true;
}
let mut mid: NVector2 = (if backed { ((*it.P.p()) + (fc * (d / 2f32))) } else { (*it.P.p()) });
{
let __a31 = &(if w >= 1.5f32 { Arr::<f32>::of([(-0.4f32), 0.4f32]) } else { Arr::<f32>::of([0f32]) });
let __n31 = __a31.Length();
let mut __i31 = 0i32;
'l31: while __i31 < __n31 {
let __x31 = __a31.ptr().add(__i31 as usize);
__i31 += 1;
let mut off: f32 = (*__x31);
let mut q: NVector2 = ((mid + (fc * ((d / 2f32) + 0.35f32))) + (along * off));
let __t32 = InteriorPlanner_Front::Inv(&*(*f), q); let mut qa: f32 = __t32.0;
let mut qb: f32 = __t32.1;

let mut cbx: InteriorPlanner_Box = InteriorPlanner_Box::new((qa - 0.22f32), (qb - 0.22f32), (qa + 0.22f32), (qb + 0.22f32));
if !Free(blocked, furn, cbx, 0f32) {
continue 'l31;
}
(*furn).Add(cbx);
(*(*sp).Items.p()).Add(({ let mut __o33 = Item::make(); (*__o33.Piece.p()) = s!("f_chair");(*__o33.P.p()) = q;(*__o33.Facing.p()) = (-fc);(*__o33.W.p()) = 0.45f32;(*__o33.D.p()) = 0.45f32;(*__o33.Room.p()) = (*(*r).Kind.p());__o33 }));
}
}
return true;

unreachable!()
}
#[inline]
unsafe fn Lantern(r: &Ref<InteriorPlanner_FRoom>, sp: &Ref<StoreyPlan>, f: &Ref<InteriorPlanner_Front>) {
let mut ca: f32 = (((*(*r).A0.p()) + (*(*r).A1.p())) / 2f32);
let mut cb: f32 = (((*(*r).B0.p()) + (*(*r).B1.p())) / 2f32);
(*(*sp).Items.p()).Add(({ let mut __o34 = Item::make(); (*__o34.Piece.p()) = s!("f_lantern");(*__o34.P.p()) = L(f, ca, cb);(*__o34.Facing.p()) = InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32);(*__o34.W.p()) = 0.3f32;(*__o34.D.p()) = 0.3f32;(*__o34.Y.p()) = (*(*sp).Clear.p());(*__o34.Room.p()) = (*(*r).Kind.p());__o34 }));
}
#[inline]
unsafe fn Hammock(r: &Ref<InteriorPlanner_FRoom>, furn: &List<InteriorPlanner_Box>, sp: &Ref<StoreyPlan>, rng: &Random, f: &Ref<InteriorPlanner_Front>, stair: InteriorPlanner_Box, blocked: &List<InteriorPlanner_Box>, p: &Ref<InteriorPlan>) {
let mut fitA: bool = ((InteriorPlanner_FRoom::get_Wd(&*(*r)) >= 2.4f32) && (InteriorPlanner_FRoom::get_Wd(&*(*r)) <= 4.6f32));
let mut fitB: bool = ((InteriorPlanner_FRoom::get_Dp(&*(*r)) >= 2.4f32) && (InteriorPlanner_FRoom::get_Dp(&*(*r)) <= 4.6f32));
#[inline]
unsafe fn Hang(furn: &List<InteriorPlanner_Box>, sp: &Ref<StoreyPlan>, r: &Ref<InteriorPlanner_FRoom>, rng: &Random, bx: InteriorPlanner_Box, at: NVector2, facing: NVector2, w: f32) {
(*furn).Add(bx);
(*(*sp).Items.p()).Add(({ let mut __o35 = Item::make(); (*__o35.Piece.p()) = s!("f_hammock");(*__o35.P.p()) = at;(*__o35.Facing.p()) = facing;(*__o35.W.p()) = w;(*__o35.D.p()) = 0.9f32;(*__o35.Room.p()) = (*(*r).Kind.p());(*__o35.Cloth.p()) = (*rng).Next_1(2i32);__o35 }));
}
if fitA || fitB {
let mut alongA: bool = (if fitA && fitB { (InteriorPlanner_FRoom::get_Wd(&*(*r)) >= InteriorPlanner_FRoom::get_Dp(&*(*r))) } else { fitA });
let mut half: f32 = m::minf(1.3f32, (((if alongA { InteriorPlanner_FRoom::get_Wd(&*(*r)) } else { InteriorPlanner_FRoom::get_Dp(&*(*r)) }) / 2f32) - 0.05f32));
let mut lo: f32 = (if alongA { (*(*r).B0.p()) } else { (*(*r).A0.p()) });
let mut hi: f32 = (if alongA { (*(*r).B1.p()) } else { (*(*r).A1.p()) });
{
let __a36 = &(Arr::<(f32, i32)>::of([((hi - 0.8f32), (if alongA { 2i32 } else { 1i32 })), ((lo + 0.8f32), (if alongA { 0i32 } else { 3i32 }))]));
let __n36 = __a36.Length();
let mut __i36 = 0i32;
'l36: while __i36 < __n36 {
let __x36 = __a36.ptr().add(__i36 as usize);
__i36 += 1;
let mut at: f32 = (*__x36).0;
let mut end: i32 = (*__x36).1;

if InteriorPlanner::WallKind(f, r, end) == 0i32 {
continue 'l36;
}
let mut ca: f32 = (if alongA { (((*(*r).A0.p()) + (*(*r).A1.p())) / 2f32) } else { at });
let mut cb: f32 = (if alongA { at } else { (((*(*r).B0.p()) + (*(*r).B1.p())) / 2f32) });
let mut bx: InteriorPlanner_Box = (if alongA { InteriorPlanner_Box::new((ca - half), (cb - 0.45f32), (ca + half), (cb + 0.45f32)) } else { InteriorPlanner_Box::new((ca - 0.45f32), (cb - half), (ca + 0.45f32), (cb + half)) });
if !Free(blocked, furn, bx, 0f32) {
continue 'l36;
}
Hang(furn, sp, r, rng, bx, L(f, ca, cb), (if alongA { InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32) } else { InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32) }), (2f32 * half));
return;
}
}
}
let mut cands: List<(i32, f32)> = ListV::<(i32, f32)>::new();
{
let mut side: i32 = 0i32;
'l37: while side < 4i32 {
'c37: {
if (InteriorPlanner::WallKind(f, r, side) == 0i32) || (Depth(r, side) < ((0.9f32 + Off(f, r, p, side)) + 0.9f32)) {
break 'c37;
}
let mut lo: f32 = (if (side % 2i32) == 0i32 { (*(*r).A0.p()) } else { (*(*r).B0.p()) });
let mut hi: f32 = (if (side % 2i32) == 0i32 { (*(*r).A1.p()) } else { (*(*r).B1.p()) });
{
let mut at: f32 = (lo + 1.35f32);
'l38: while at <= ((hi - 1.35f32) + 0.001f32) {
'c38: {
if !Free(blocked, furn, Against(r, f, p, side, at, 2.6f32, 0.9f32), 0.05f32) {
break 'c38;
}
let mut room: InteriorPlanner_Box = Against(r, f, p, side, at, 2.6f32, 1.8f32);
let mut ok: bool = (!InteriorPlanner_Box::Hits((&raw const room).cast_mut(), stair, 0f32));
{
let __a39 = furn;
let mut __i39 = 0i32;
'l39: while __i39 < __a39.Count() {
let __x39 = __a39.at(__i39);
__i39 += 1;
let mut t: InteriorPlanner_Box = (*__x39);
if InteriorPlanner_Box::Hits((&raw const room).cast_mut(), t, 0f32) {
ok = false;
break 'l39;
}
}
}
if ok {
cands.Add((side, at));
}
}
at += 0.2f32;
}
}
}
side += 1;
}
}
if cands.Count() == 0i32 {
return;
}
let __t40 = (*cands.at(((*rng).Next_1((cands.Count()))))); let mut cs: i32 = __t40.0;
let mut cat: f32 = __t40.1;

let __t41 = Backed(r, f, p, cs, cat); let mut origin: NVector2 = __t41.0;
let mut facing: NVector2 = __t41.1;

Hang(furn, sp, r, rng, Against(r, f, p, cs, cat, 2.6f32, 0.9f32), (origin + (facing * 0.45f32)), facing, 2.6f32);
}
#[inline]
unsafe fn Pews(r: &Ref<InteriorPlanner_FRoom>, furn: &List<InteriorPlanner_Box>, sp: &Ref<StoreyPlan>, f: &Ref<InteriorPlanner_Front>, stair: InteriorPlanner_Box, rng: &Random, p: &Ref<InteriorPlan>, blocked: &List<InteriorPlanner_Box>) {
if !WallAt(furn, r, f, sp, p, blocked, &s!("f_altar"), 1.9f32, 0.9f32, 2i32, (((*(*r).A0.p()) + (*(*r).A1.p())) / 2f32), 1i32) {
Wall(f, r, furn, stair, rng, sp, p, blocked, &s!("f_altar"), 1.9f32, 0.9f32, false, 1i32, 0.75f32);
}
let mut aisle: f32 = 1.4f32;
let mut two: bool = ((((InteriorPlanner_FRoom::get_Wd(&*(*r)) - aisle) - 0.8f32) / 2f32) >= 1.2f32);
let mut pew: f32 = (if two { m::minf(2.4f32, (((InteriorPlanner_FRoom::get_Wd(&*(*r)) - aisle) - 0.8f32) / 2f32)) } else { m::minf(2.4f32, (InteriorPlanner_FRoom::get_Wd(&*(*r)) - 1.6f32)) });
let mut ca: f32 = (((*(*r).A0.p()) + (*(*r).A1.p())) / 2f32);
{
let mut bb: f32 = ((*(*r).B0.p()) + 2.6f32);
'l42: while bb < ((*(*r).B1.p()) - 3.2f32) {
{
{
let __a43 = &(if two { Arr::<f32>::of([((ca - (aisle / 2f32)) - (pew / 2f32)), ((ca + (aisle / 2f32)) + (pew / 2f32))]) } else { Arr::<f32>::of([(ca + 0.2f32)]) });
let __n43 = __a43.Length();
let mut __i43 = 0i32;
'l43: while __i43 < __n43 {
let __x43 = __a43.ptr().add(__i43 as usize);
__i43 += 1;
let mut a: f32 = (*__x43);
let mut bx: InteriorPlanner_Box = InteriorPlanner_Box::new((a - (pew / 2f32)), (bb - 0.25f32), (a + (pew / 2f32)), (bb + 0.25f32));
if !Free(blocked, furn, bx, 0.05f32) {
continue 'l43;
}
(*furn).Add(bx);
(*(*sp).Items.p()).Add(({ let mut __o44 = Item::make(); (*__o44.Piece.p()) = s!("f_pew");(*__o44.P.p()) = L(f, a, bb);(*__o44.Facing.p()) = InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32);(*__o44.W.p()) = pew;(*__o44.D.p()) = 0.5f32;(*__o44.Room.p()) = (*(*r).Kind.p());__o44 }));
}
}
}
bb += 1.05f32;
}
}
}
#[inline]
unsafe fn WallAt(furn: &List<InteriorPlanner_Box>, r: &Ref<InteriorPlanner_FRoom>, f: &Ref<InteriorPlanner_Front>, sp: &Ref<StoreyPlan>, p: &Ref<InteriorPlan>, blocked: &List<InteriorPlanner_Box>, piece: &Str, w: f32, d: f32, side: i32, at: f32, cloth: i32) -> bool {
let mut bx: InteriorPlanner_Box = Against(r, f, p, side, at, w, d);
if !Free(blocked, furn, bx, 0.05f32) {
return false;
}
(*furn).Add(bx);
let __t45 = { let __w46 = side; if (__w46 == 0i32) { (L(f, at, (*(*r).B0.p())), InteriorPlanner_Front::Dir(&*(*f), 0f32, 1f32)) } else if (__w46 == 2i32) { (L(f, at, (*(*r).B1.p())), InteriorPlanner_Front::Dir(&*(*f), 0f32, (-1f32))) } else if (__w46 == 1i32) { (L(f, (*(*r).A1.p()), at), InteriorPlanner_Front::Dir(&*(*f), (-1f32), 0f32)) } else { (L(f, (*(*r).A0.p()), at), InteriorPlanner_Front::Dir(&*(*f), 1f32, 0f32)) } }; let mut origin: NVector2 = __t45.0;
let mut facing: NVector2 = __t45.1;

(*(*sp).Items.p()).Add(({ let mut __o47 = Item::make(); (*__o47.Piece.p()) = (*piece).clone();(*__o47.P.p()) = origin;(*__o47.Facing.p()) = facing;(*__o47.W.p()) = w;(*__o47.D.p()) = d;(*__o47.Room.p()) = (*(*r).Kind.p());(*__o47.Cloth.p()) = cloth;(*__o47.Back.p()) = true;__o47 }));
return true;

unreachable!()
}
let mut Paint: i32 = 0i32;
let mut Linen: i32 = 1i32;
's48: {
let __w48 = (*(*r).Kind.p());
if __w48 == RoomKind::Salle {
if rich {
Centre(r, &furn, f, sp, rng, &blocked, &s!("f_rug"), 2f32, 1.4f32, 0i32, false, true, false);
}
if !Centre(r, &furn, f, sp, rng, &blocked, &s!("f_table"), 1.6f32, 0.8f32, 0i32, true, false, false) {
WallTable(sp, f, &furn, r, stair, rng, p, &blocked, &s!("f_table"), 1.6f32, 0.8f32, true, false);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_cupboard"), 1.3f32, 0.6f32, true, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_bench"), 1.4f32, 0.38f32, false, 0i32, 0.75f32);
if (*rng).NextDouble() < 0.6f64 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
}
Lantern(r, sp, f);
break 's48;
} else if __w48 == RoomKind::Cuisine {
if !Centre(r, &furn, f, sp, rng, &blocked, &s!("f_table"), 1.6f32, 0.8f32, 0i32, true, false, false) {
WallTable(sp, f, &furn, r, stair, rng, p, &blocked, &s!("f_table"), 1.6f32, 0.8f32, true, false);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_barrel"), 0.7f32, 0.7f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_sacks"), 0.9f32, 0.8f32, false, 1i32, 0.75f32);
break 's48;
} else if __w48 == RoomKind::Chambre {
Bed(r, f, stair, &furn, sp, p, &blocked, rng, 0i32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chest"), 0.95f32, 0.55f32, false, 0i32, 0.75f32);
if InteriorPlanner_FRoom::get_Area(&*(*r)) > 9f32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_cupboard"), 1.3f32, 0.6f32, true, 0i32, 0.75f32);
}
if rich {
Centre(r, &furn, f, sp, rng, &blocked, &s!("f_rug"), 2f32, 1.4f32, 0i32, false, true, false);
}
if (*rng).NextDouble() < 0.5f64 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chair"), 0.45f32, 0.45f32, false, 0i32, 0.75f32);
}
break 's48;
} else if __w48 == RoomKind::Boutique {
if !Centre(r, &furn, f, sp, rng, &blocked, &s!("f_counter"), 2.1f32, 0.65f32, 0i32, false, false, true) {
WallTable(sp, f, &furn, r, stair, rng, p, &blocked, &s!("f_counter"), 2.1f32, 0.65f32, false, true);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_sacks"), 0.9f32, 0.8f32, false, 1i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_barrel"), 0.7f32, 0.7f32, false, 0i32, 0.75f32);
Lantern(r, sp, f);
break 's48;
} else if __w48 == RoomKind::Reserve || __w48 == RoomKind::Grenier {
{
let mut k: i32 = 0i32;
'l49: while k < 5i32 {
{
let mut pick: i32 = (*rng).Next_1(3i32);
if pick == 0i32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_crate"), 0.85f32, 0.85f32, false, 0i32, 0.75f32);
} else if pick == 1i32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_barrel"), 0.7f32, 0.7f32, false, 0i32, 0.75f32);
} else {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_sacks"), 0.9f32, 0.8f32, false, 1i32, 0.75f32);
}
}
k += 1;
}
}
if (*(*r).Kind.p()) == RoomKind::Reserve {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
}
break 's48;
} else if __w48 == RoomKind::Halle {
{
let mut k: i32 = 0i32;
'l50: while k < 14i32 {
{
let mut pick: i32 = (*rng).Next_1(3i32);
if pick == 0i32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_crate"), 0.85f32, 0.85f32, false, 0i32, 0.75f32);
} else if pick == 1i32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_barrel"), 0.7f32, 0.7f32, false, 0i32, 0.75f32);
} else {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_sacks"), 0.9f32, 0.8f32, false, 1i32, 0.75f32);
}
}
k += 1;
}
}
Lantern(r, sp, f);
break 's48;
} else if __w48 == RoomKind::Bureau {
if !Centre(r, &furn, f, sp, rng, &blocked, &s!("f_table"), 1.6f32, 0.8f32, 0i32, false, false, false) {
WallTable(sp, f, &furn, r, stair, rng, p, &blocked, &s!("f_table"), 1.6f32, 0.8f32, false, false);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chest"), 0.95f32, 0.55f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chair"), 0.45f32, 0.45f32, false, 0i32, 0.75f32);
break 's48;
} else if __w48 == RoomKind::Nef {
Pews(r, &furn, sp, f, stair, rng, p, &blocked);
Lantern(r, sp, f);
break 's48;
} else if __w48 == RoomKind::Piece {
if InteriorPlanner_FRoom::get_Area(&*(*r)) > 24f32 {
Bed(r, f, stair, &furn, sp, p, &blocked, rng, 0i32);
Hammock(r, &furn, sp, rng, f, stair, &blocked, p);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_bench"), 1.4f32, 0.38f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_barrel"), 0.7f32, 0.7f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("p_crate"), 0.85f32, 0.85f32, false, 0i32, 0.75f32);
} else if (InteriorPlanner_FRoom::get_Area(&*(*r)) >= 8f32) && ((*rng).NextDouble() < 0.5f64) {
Bed(r, f, stair, &furn, sp, p, &blocked, rng, 0i32);
} else {
Hammock(r, &furn, sp, rng, f, stair, &blocked, p);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chest"), 0.95f32, 0.55f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_shelf"), 1.2f32, 0.35f32, true, 0i32, 0.75f32);
if !Centre(r, &furn, f, sp, rng, &blocked, &s!("f_table"), 1.6f32, 0.8f32, 0i32, false, false, false) {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_bench"), 1.4f32, 0.38f32, false, 0i32, 0.75f32);
}
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_stool"), 0.4f32, 0.4f32, false, 0i32, 0.75f32);
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_sacks"), 0.9f32, 0.8f32, false, 1i32, 0.75f32);
break 's48;
} else if __w48 == RoomKind::Hall || __w48 == RoomKind::Palier {
if InteriorPlanner_FRoom::get_Area(&*(*r)) > 7f32 {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_bench"), 1.4f32, 0.38f32, false, 0i32, 0.75f32);
}
if ((*(*r).Kind.p()) == RoomKind::Hall) && ((*rng).NextDouble() < 0.5f64) {
Wall(f, r, &furn, stair, rng, sp, p, &blocked, &s!("f_chest"), 0.95f32, 0.55f32, false, 0i32, 0.75f32);
}
break 's48;
}
}
}
}
/// InteriorPlanner.cs:1734
pub static InteriorPlanner_CentredPieces: Lazy<HashSet<Str>> = Lazy::new(|| unsafe { { let mut __o1 = HashSetV::<Str>::new(); __o1.Add(s!("f_bench"));__o1.Add(s!("f_chair"));__o1.Add(s!("f_stool"));__o1.Add(s!("p_barrel"));__o1.Add(s!("p_crate"));__o1.Add(s!("f_sacks"));__o1.Add(s!("f_table"));__o1.Add(s!("f_rug"));__o1.Add(s!("f_hammock"));__o1.Add(s!("f_pew"));__o1 } });
impl InteriorPlanner {
/// InteriorPlanner.cs:1738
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
/// InteriorPlanner.cs:1746
pub unsafe fn Inset(p: &Arr<NVector2>, d: f32) -> Arr<NVector2> {
let mut n: i32 = (*p).Length();
let mut res: Arr<NVector2> = Arr::<NVector2>::new(n);
{
let mut k: i32 = 0i32;
'l1: while k < n {
{
let mut e0: NVector2 = NVector2::Normalize(((*(*p).at(k)) - (*(*p).at((((k + n) - 1i32) % n)))));
let mut e1: NVector2 = NVector2::Normalize(((*(*p).at(((k + 1i32) % n))) - (*(*p).at(k))));
let mut n0: NVector2 = NVector2::new((-(e0.Y)), (e0.X));
let mut n1: NVector2 = NVector2::new((-(e1.Y)), (e1.X));
let mut c: f32 = (1f32 + NVector2::Dot(n0, n1));
(*res.at(k)) = ((*(*p).at(k)) + (((n0 + n1) / m::maxf(c, 0.3f32)) * d));
}
k += 1;
}
}
return res;

unreachable!()
}
/// InteriorPlanner.cs:1762
#[inline]
pub unsafe fn InPoly(poly: &Arr<NVector2>, q: NVector2) -> bool {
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
/// InteriorPlanner.cs:1771
pub unsafe fn Simplify(p: &Arr<NVector2>) -> Arr<NVector2> {
let mut pts: List<NVector2> = ListV::<NVector2>::from_vec((*p).slice().to_vec());
let mut changed: bool = true;
'l1: while changed && (pts.Count() > 3i32) {
changed = false;
{
let mut i: i32 = 0i32;
'l2: while (i < pts.Count()) && (pts.Count() > 3i32) {
{
let mut a: NVector2 = (*pts.at((((i + pts.Count()) - 1i32) % pts.Count())));
let mut c: NVector2 = (*pts.at(i));
let mut d: NVector2 = (*pts.at(((i + 1i32) % pts.Count())));
let mut l0: f32 = NVector2::Distance(a, c);
let mut l1: f32 = NVector2::Distance(c, d);
let mut tiny: bool = ((l0 < 0.3f32) || (l1 < 0.3f32));
let mut turn: f32 = (if (l0 > 0.0001f32) && (l1 > 0.0001f32) { m::absf(m::atan2f(InteriorPlanner::Cross((c - a), (d - c)), NVector2::Dot((c - a), (d - c)))) } else { 0f32 });
if tiny || (turn < 0.06981317f32) {
pts.RemoveAt(i);
changed = true;
i -= 1;
}
}
i += 1;
}
}
}
return pts.ToArray();

unreachable!()
}
/// InteriorPlanner.cs:1792
#[inline]
pub unsafe fn Cross(a: NVector2, b: NVector2) -> f32 {
((a.X * b.Y) - (a.Y * b.X))
}
/// InteriorPlanner.cs:1795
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
/// InteriorPlanner.cs:1811
pub unsafe fn Inscribed(poly: &Arr<NVector2>) -> (f32, f32, f32, f32) {
let mut C: f32 = 0.1f32;
let mut minx: f32 = f32::MAX;
let mut miny: f32 = f32::MAX;
let mut maxx: f32 = f32::MIN;
let mut maxy: f32 = f32::MIN;
{
let __a1 = poly;
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut q: NVector2 = (*__x1);
minx = m::minf(minx, (q.X));
miny = m::minf(miny, (q.Y));
maxx = m::maxf(maxx, (q.X));
maxy = m::maxf(maxy, (q.Y));
}
}
let mut nx: i32 = m::f32_i32((((maxx - minx) / 0.1f32).ceil()));
let mut ny: i32 = m::f32_i32((((maxy - miny) / 0.1f32).ceil()));
if (nx <= 0i32) || (ny <= 0i32) {
return (minx, miny, minx, miny);
}
let mut h: Arr<i32> = Arr::<i32>::new(nx);
let mut lo: Arr<bool> = Arr::<bool>::new(nx);
let mut hi: Arr<bool> = Arr::<bool>::new(nx);
let mut xs: List<f32> = ListV::<f32>::new();
let mut stC: Arr<i32> = Arr::<i32>::new((nx + 1i32));
let mut stH: Arr<i32> = Arr::<i32>::new((nx + 1i32));
let mut bestArea: i32 = 0i32;
let mut best: (i32, i32, i32, i32) = (0i32, 0i32, (-1i32), (-1i32));
#[inline]
unsafe fn Row(xs: &List<f32>, poly: &Arr<NVector2>, minx: f32, C: f32, nx: i32, y: f32, inside: &Arr<bool>) {
array_clear(&(*inside), 0i32, ((*inside).Length()));
(*xs).Clear();
{
let mut i: i32 = 0i32;
'l2: while i < (*poly).Length() {
'c2: {
let mut a: NVector2 = (*(*poly).at(i));
let mut b: NVector2 = (*(*poly).at(((i + 1i32) % (*poly).Length())));
if (a.Y > y) == (b.Y > y) {
break 'c2;
}
(*xs).Add((a.X + (((b.X - a.X) * (y - a.Y)) / (b.Y - a.Y))));
}
i += 1;
}
}
(*xs).Sort();
{
let mut k: i32 = 0i32;
'l3: while (k + 1i32) < (*xs).Count() {
{
let mut c0: i32 = m::f32_i32((((((*(*xs).at(k)) - minx) / 0.1f32) - 0.0001f32).ceil()));
let mut c1: i32 = (m::f32_i32((((((*(*xs).at((k + 1i32))) - minx) / 0.1f32) + 0.0001f32).floor())) - 1i32);
{
let mut c: i32 = m::maxi(0i32, c0);
'l4: while c <= m::mini((nx - 1i32), c1) {
(*(*inside).at(c)) = true;
c += 1;
}
}
}
k += 2i32;
}
}
}
{
let mut row: i32 = 0i32;
'l5: while row < ny {
{
Row(&xs, poly, minx, C, nx, ((miny + ((row as f32) * 0.1f32)) + 0.001f32), &lo);
Row(&xs, poly, minx, C, nx, ((miny + (((row + 1i32) as f32) * 0.1f32)) - 0.001f32), &hi);
{
let mut c: i32 = 0i32;
'l6: while c < nx {
(*h.at(c)) = (if (*lo.at(c)) && (*hi.at(c)) { ((*h.at(c)) + 1i32) } else { 0i32 });
c += 1;
}
}
let mut top: i32 = 0i32;
{
let mut c: i32 = 0i32;
'l7: while c <= nx {
{
let mut hc: i32 = (if c < nx { (*h.at(c)) } else { 0i32 });
let mut start: i32 = c;
'l8: while (top > 0i32) && ((*stH.at((top - 1i32))) > hc) {
top -= 1;
let mut area: i32 = ((*stH.at(top)) * (c - (*stC.at(top))));
if area > bestArea {
bestArea = area;
best = ((*stC.at(top)), ((row - (*stH.at(top))) + 1i32), (c - 1i32), row);
}
start = (*stC.at(top));
}
if (hc > 0i32) && ((top == 0i32) || ((*stH.at((top - 1i32))) < hc)) {
(*stC.at(top)) = start;
(*stH.at(top)) = hc;
top += 1;
}
}
c += 1;
}
}
}
row += 1;
}
}
if bestArea == 0i32 {
let mut cx: f32 = ((minx + maxx) / 2f32);
let mut cy: f32 = ((miny + maxy) / 2f32);
return (cx, cy, cx, cy);
}
return ((minx + (((best.0) as f32) * 0.1f32)), (miny + (((best.1) as f32) * 0.1f32)), (minx + (((best.2 + 1i32) as f32) * 0.1f32)), (miny + (((best.3 + 1i32) as f32) * 0.1f32)));

unreachable!()
}
}
