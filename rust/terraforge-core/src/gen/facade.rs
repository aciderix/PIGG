//! Logic/Interiors/Facade.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// Facade.cs:8
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct OpeningKind(pub i32);
impl OpeningKind {
pub const None: OpeningKind = OpeningKind(0i32);
pub const Door: OpeningKind = OpeningKind(1i32);
pub const Window: OpeningKind = OpeningKind(2i32);
pub const Shop: OpeningKind = OpeningKind(3i32);
pub const Balcony: OpeningKind = OpeningKind(4i32);
}
plain_val!(OpeningKind);
impl Key for OpeningKind { fn hash_(&self) -> u64 { self.0.hash_() } fn eq_(&self, o: &Self) -> bool { self.0 == o.0 } }
impl Ord_ for OpeningKind { fn cmp_(&self, o: &Self) -> i32 { self.0.cmp_(&o.0) } }
impl Fmt for OpeningKind { fn fmt_(&self, f: &str, o: &mut String) { match self.0 { 0i32 => o.push_str("None"), 1i32 => o.push_str("Door"), 2i32 => o.push_str("Window"), 3i32 => o.push_str("Shop"), 4i32 => o.push_str("Balcony"), _ => Fmt::fmt_(&self.0, f, o) } } }

/// Facade.cs:16
pub struct Facade {}

impl Facade {
/// Facade.cs:20
#[inline]
pub unsafe fn Openings(front: bool, len: f32) -> i32 {
if len < 2.2f32 {
return 0i32;
}
if front {
return m::maxi(1i32, m::f32_i32((len / 2.9f32)));
}
return (if len < 3.6f32 { 0i32 } else { m::maxi(1i32, m::f32_i32((len / 2.9f32))) });

unreachable!()
}
/// Facade.cs:28
#[inline]
pub unsafe fn Centre(len: f32, i: i32, w: i32) -> f32 {
((len * ((i as f32) + 0.5f32)) / (w as f32))
}
/// Facade.cs:32
#[inline]
pub unsafe fn Door(b: &Ref<Building>, w: i32) -> i32 {
(if (((*(*b).DoorSlot.p()) as i32) >= 0i32) && (((*(*b).DoorSlot.p()) as i32) < w) { ((*(*b).DoorSlot.p()) as i32) } else { (w / 2i32) })
}
/// Facade.cs:38
pub unsafe fn Kind(b: &Ref<Building>, front: bool, i: i32, w: i32, storey: i32, wood: bool) -> OpeningKind {
let mut mid: i32 = Facade::Door(b, w);
if wood {
return (if ((storey == 0i32) && front) && (i == mid) { OpeningKind::Door } else { OpeningKind::Window });
}
if (*(*b).Kind.p()) == BuildingKind::Warehouse {
return (if storey == 0i32 { (if front { (if i == mid { OpeningKind::Door } else { OpeningKind::Shop }) } else { OpeningKind::Window }) } else { OpeningKind::Window });
}
if (*(*b).Kind.p()) == BuildingKind::Landmark {
return (if ((storey == 0i32) && front) && (i == mid) { OpeningKind::Door } else { OpeningKind::Window });
}
if storey == 0i32 {
if !front {
return OpeningKind::Window;
}
if i == mid {
return OpeningKind::Door;
}
return (if { let __m1 = (*(*b).District.p()); ((__m1 == District::Docks) || (__m1 == District::LowerTown)) } { OpeningKind::Shop } else { OpeningKind::Window });
}
if ((((front && (storey == 1i32)) && { let __m2 = (*(*b).District.p()); ((__m2 == District::Town) || (__m2 == District::HighTown)) }) && (w >= 3i32)) && ((w % 2i32) == 1i32)) && (i == mid) {
return OpeningKind::Balcony;
}
return OpeningKind::Window;

unreachable!()
}
/// Facade.cs:57
#[inline]
pub unsafe fn Hole(k: OpeningKind, wood: bool, wide: bool) -> (f32, f32, f32, f32) {
if wood {
return (if k == OpeningKind::Door { (0.55f32, 1.45f32, 0f32, 2f32) } else { (0.6f32, 1.4f32, 1f32, 1.8f32) });
}
if wide && (k == OpeningKind::Door) {
return (0.15f32, 1.85f32, 0f32, 2.75f32);
}
return { let __w1 = k; if (__w1 == OpeningKind::Door) { (0.45f32, 1.55f32, 0f32, 2.35f32) } else if (__w1 == OpeningKind::Shop) { (0.2f32, 1.8f32, 0f32, 2.3f32) } else if (__w1 == OpeningKind::Balcony) { (0.5f32, 1.5f32, 0f32, 2.3f32) } else { (0.55f32, 1.45f32, 0.9f32, 2.3f32) } };

unreachable!()
}
/// Facade.cs:71
#[inline]
pub unsafe fn Hash(p: NVector2) -> u32 {
let mut h: u32 = (((m::f32_i32(((p.X * 7.31f32).round_ties_even())) as u32) * 2654435761u32) ^ ((m::f32_i32(((p.Y * 3.17f32).round_ties_even())) as u32) * 2246822519u32));
h ^= h >> 15i32;
h *= 739982445u32;
h ^= h >> 12i32;
return h;

unreachable!()
}
/// Facade.cs:80
#[inline]
pub unsafe fn HasHearth(b: &Ref<Building>) -> bool {
((((*(*b).Kind.p()) == BuildingKind::House) && (!((Facade::Storeys(b)).2))) && ((Facade::Hash((*(*b).C.p())) % 3u32) != 0u32))
}
/// Facade.cs:84
#[inline]
pub unsafe fn Storeys(b: &Ref<Building>) -> (i32, f32, bool) {
let mut wood: bool = (((*(*b).Stilts.p()) || { let __m1 = (*(*b).Kind.p()); ((__m1 == BuildingKind::Hut) || (__m1 == BuildingKind::Shed)) }) || ((*(*b).District.p()) == District::Slums));
let mut floors: i32 = m::clampi((*(*b).Floors.p()), 1i32, (if wood { 2i32 } else { 4i32 }));
let mut rst: f32 = zero::<f32>();
let mut storey: f32 = (if wood { 2.6f32 } else { (if (*(*b).Kind.p()) == BuildingKind::Landmark { 4.8f32 } else { (if { let __m2 = RealProportions::StoreyOf((*(*b).Kind.p()), (*(*b).District.p())); ((__m2 > 0f32) && { rst = __m2; true }) } { rst } else { 3f32 }) }) });
return (floors, storey, wood);

unreachable!()
}
}
