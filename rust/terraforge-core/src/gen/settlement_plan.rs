//! Logic/Settlements/SettlementPlan.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// SettlementPlan.cs:17
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct BuildingKind(pub i32);
impl BuildingKind {
pub const House: BuildingKind = BuildingKind(0i32);
pub const Warehouse: BuildingKind = BuildingKind(1i32);
pub const Landmark: BuildingKind = BuildingKind(2i32);
pub const Hut: BuildingKind = BuildingKind(3i32);
pub const Tent: BuildingKind = BuildingKind(4i32);
pub const Shed: BuildingKind = BuildingKind(5i32);
pub const Tower: BuildingKind = BuildingKind(6i32);
pub const Shelter: BuildingKind = BuildingKind(7i32);
}
plain_val!(BuildingKind);
impl Key for BuildingKind { fn hash_(&self) -> u64 { self.0.hash_() } fn eq_(&self, o: &Self) -> bool { self.0 == o.0 } }
impl Ord_ for BuildingKind { fn cmp_(&self, o: &Self) -> i32 { self.0.cmp_(&o.0) } }
impl Fmt for BuildingKind { fn fmt_(&self, f: &str, o: &mut String) { match self.0 { 0i32 => o.push_str("House"), 1i32 => o.push_str("Warehouse"), 2i32 => o.push_str("Landmark"), 3i32 => o.push_str("Hut"), 4i32 => o.push_str("Tent"), 5i32 => o.push_str("Shed"), 6i32 => o.push_str("Tower"), 7i32 => o.push_str("Shelter"), _ => Fmt::fmt_(&self.0, f, o) } } }

/// SettlementPlan.cs:21
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct District(pub i32);
impl District {
pub const Town: District = District(0i32);
pub const Docks: District = District(1i32);
pub const LowerTown: District = District(2i32);
pub const HighTown: District = District(3i32);
pub const Slums: District = District(4i32);
pub const Outskirts: District = District(5i32);
}
plain_val!(District);
impl Key for District { fn hash_(&self) -> u64 { self.0.hash_() } fn eq_(&self, o: &Self) -> bool { self.0 == o.0 } }
impl Ord_ for District { fn cmp_(&self, o: &Self) -> i32 { self.0.cmp_(&o.0) } }
impl Fmt for District { fn fmt_(&self, f: &str, o: &mut String) { match self.0 { 0i32 => o.push_str("Town"), 1i32 => o.push_str("Docks"), 2i32 => o.push_str("LowerTown"), 3i32 => o.push_str("HighTown"), 4i32 => o.push_str("Slums"), 5i32 => o.push_str("Outskirts"), _ => Fmt::fmt_(&self.0, f, o) } } }

/// SettlementPlan.cs:43
pub struct Building {
pub C: F<NVector2>,
pub Dir: F<NVector2>,
pub W: F<f32>,
pub D: F<f32>,
pub Floors: F<i32>,
pub Level: F<f32>,
pub DoorSlot: F<i8>,
pub Kind: F<BuildingKind>,
pub District: F<District>,
pub Number: F<i32>,
pub Poly: F<Arr<NVector2>>,
pub Stilts: F<bool>,
pub Deck: F<Arr<NVector2>>,
pub Ruin: F<bool>,
pub Owner: F<Ref<Building>>,
}
impl Body for Building {
fn mark(&self, r: &mut Region) { self.Poly.mark(r); self.Deck.mark(r); self.Owner.mark(r); }
}
impl Building {
pub unsafe fn make() -> Ref<Building> {
let __o: Ref<Building> = Ref::new(zero());
*__o.Floors.p() = 1i32;
*__o.Level.p() = m::NANF;
*__o.DoorSlot.p() = (-1i8);
__o
}
}

impl Building {
/// SettlementPlan.cs:61
pub unsafe fn Corners(this: &Building, grow: f32) -> Arr<NVector2> {
if !((*this.Poly.p()).is_null()) {
if grow == 0f32 {
return (*this.Poly.p()).clone();
}
let mut g: Arr<NVector2> = Arr::<NVector2>::new((*this.Poly.p()).Length());
{
let mut i: i32 = 0i32;
'l1: while i < (*this.Poly.p()).Length() {
{
let mut d: NVector2 = ((*(*this.Poly.p()).at(i)) - (*this.C.p()));
let mut l: f32 = d.Length();
(*g.at(i)) = (if l > 0.0001f32 { ((*(*this.Poly.p()).at(i)) + ((d / l) * grow)) } else { (*(*this.Poly.p()).at(i)) });
}
i += 1;
}
}
return g;
}
let mut n: NVector2 = NVector2::new((-((*this.Dir.p()).Y)), ((*this.Dir.p()).X));
let mut hw: f32 = (((*this.W.p()) / 2f32) + grow);
let mut hd: f32 = (((*this.D.p()) / 2f32) + grow);
return Arr::<NVector2>::of([(((*this.C.p()) - ((*this.Dir.p()) * hw)) - (n * hd)), (((*this.C.p()) + ((*this.Dir.p()) * hw)) - (n * hd)), (((*this.C.p()) + ((*this.Dir.p()) * hw)) + (n * hd)), (((*this.C.p()) - ((*this.Dir.p()) * hw)) + (n * hd))]);

unreachable!()
}
}
