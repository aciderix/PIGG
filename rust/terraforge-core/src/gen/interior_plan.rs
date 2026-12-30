//! Logic/Interiors/InteriorPlan.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// InteriorPlan.cs:7
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(transparent)]
pub struct RoomKind(pub i32);
impl RoomKind {
pub const Hall: RoomKind = RoomKind(0i32);
pub const Salle: RoomKind = RoomKind(1i32);
pub const Cuisine: RoomKind = RoomKind(2i32);
pub const Chambre: RoomKind = RoomKind(3i32);
pub const Boutique: RoomKind = RoomKind(4i32);
pub const Reserve: RoomKind = RoomKind(5i32);
pub const Halle: RoomKind = RoomKind(6i32);
pub const Bureau: RoomKind = RoomKind(7i32);
pub const Nef: RoomKind = RoomKind(8i32);
pub const Piece: RoomKind = RoomKind(9i32);
pub const Palier: RoomKind = RoomKind(10i32);
pub const Grenier: RoomKind = RoomKind(11i32);
}
plain_val!(RoomKind);
impl Key for RoomKind { fn hash_(&self) -> u64 { self.0.hash_() } fn eq_(&self, o: &Self) -> bool { self.0 == o.0 } }
impl Ord_ for RoomKind { fn cmp_(&self, o: &Self) -> i32 { self.0.cmp_(&o.0) } }
impl Fmt for RoomKind { fn fmt_(&self, f: &str, o: &mut String) { match self.0 { 0i32 => o.push_str("Hall"), 1i32 => o.push_str("Salle"), 2i32 => o.push_str("Cuisine"), 3i32 => o.push_str("Chambre"), 4i32 => o.push_str("Boutique"), 5i32 => o.push_str("Reserve"), 6i32 => o.push_str("Halle"), 7i32 => o.push_str("Bureau"), 8i32 => o.push_str("Nef"), 9i32 => o.push_str("Piece"), 10i32 => o.push_str("Palier"), 11i32 => o.push_str("Grenier"), _ => Fmt::fmt_(&self.0, f, o) } } }

/// InteriorPlan.cs:14
pub struct InteriorPlan {
pub W: F<f32>,
pub D: F<f32>,
pub Wall: F<f32>,
pub Wood: F<bool>,
pub Storey: F<f32>,
pub Floors: F<i32>,
pub Front: F<i32>,
pub Outline: F<Arr<NVector2>>,
pub Origin: F<NVector2>,
pub Ax: F<NVector2>,
pub Ay: F<NVector2>,
pub Openings: F<List<Ref<Hole>>>,
pub Blocked: F<List<Ref<Hole>>>,
pub Storeys: F<List<Ref<StoreyPlan>>>,
pub Flue: F<Ref<Flue>>,
pub Kind: F<Str>,
pub Notes: F<List<Str>>,
}
impl Body for InteriorPlan {
fn mark(&self, r: &mut Region) { self.Outline.mark(r); self.Openings.mark(r); self.Blocked.mark(r); self.Storeys.mark(r); self.Flue.mark(r); self.Kind.mark(r); self.Notes.mark(r); }
}
impl InteriorPlan {
pub unsafe fn make() -> Ref<InteriorPlan> {
let __o: Ref<InteriorPlan> = Ref::new(zero());
*__o.Openings.p() = ListV::<Ref<Hole>>::new();
*__o.Blocked.p() = ListV::<Ref<Hole>>::new();
*__o.Storeys.p() = ListV::<Ref<StoreyPlan>>::new();
*__o.Kind.p() = s!("");
*__o.Notes.p() = ListV::<Str>::new();
__o
}
}

impl InteriorPlan {
/// InteriorPlan.cs:32
#[inline]
pub unsafe fn ToPlan(this: &InteriorPlan, p: NVector2) -> NVector2 {
(((*this.Origin.p()) + ((*this.Ax.p()) * p.X)) + ((*this.Ay.p()) * p.Y))
}
}
/// InteriorPlan.cs:37
pub struct Flue {
pub P: F<NVector2>,
pub Along: F<NVector2>,
pub Storey: F<i32>,
}
impl Body for Flue {
fn mark(&self, r: &mut Region) { }
}
impl Flue {
pub unsafe fn make() -> Ref<Flue> {
let __o: Ref<Flue> = Ref::new(zero());
__o
}
}

/// InteriorPlan.cs:45
pub struct Hole {
pub Edge: F<i32>,
pub Storey: F<i32>,
pub Index: F<i32>,
pub At: F<f32>,
pub Width: F<f32>,
pub Sill: F<f32>,
pub Head: F<f32>,
pub Kind: F<OpeningKind>,
}
impl Body for Hole {
fn mark(&self, r: &mut Region) { }
}
impl Hole {
pub unsafe fn make() -> Ref<Hole> {
let __o: Ref<Hole> = Ref::new(zero());
__o
}
}

/// InteriorPlan.cs:52
pub struct StoreyPlan {
pub Index: F<i32>,
pub Floor: F<f32>,
pub Clear: F<f32>,
pub Rooms: F<List<Ref<Room>>>,
pub Walls: F<List<Ref<Partition>>>,
pub Items: F<List<Ref<Item>>>,
pub Up: F<Ref<Flight>>,
pub Well: F<Arr<NVector2>>,
pub Rails: F<List<(NVector2, NVector2)>>,
}
impl Body for StoreyPlan {
fn mark(&self, r: &mut Region) { self.Rooms.mark(r); self.Walls.mark(r); self.Items.mark(r); self.Up.mark(r); self.Well.mark(r); self.Rails.mark(r); }
}
impl StoreyPlan {
pub unsafe fn make() -> Ref<StoreyPlan> {
let __o: Ref<StoreyPlan> = Ref::new(zero());
*__o.Rooms.p() = ListV::<Ref<Room>>::new();
*__o.Walls.p() = ListV::<Ref<Partition>>::new();
*__o.Items.p() = ListV::<Ref<Item>>::new();
*__o.Rails.p() = ListV::<(NVector2, NVector2)>::new();
__o
}
}

/// InteriorPlan.cs:65
pub struct Room {
pub Kind: F<RoomKind>,
pub Poly: F<Arr<NVector2>>,
}
impl Body for Room {
fn mark(&self, r: &mut Region) { self.Poly.mark(r); }
}
impl Room {
pub unsafe fn make() -> Ref<Room> {
let __o: Ref<Room> = Ref::new(zero());
__o
}
}

/// InteriorPlan.cs:77
pub struct Partition {
pub A: F<NVector2>,
pub B: F<NVector2>,
pub DoorAt: F<f32>,
pub HingeA: F<bool>,
pub SwingLeft: F<bool>,
pub Tag: F<Str>,
}
impl Body for Partition {
fn mark(&self, r: &mut Region) { self.Tag.mark(r); }
}
impl Partition {
pub unsafe fn make() -> Ref<Partition> {
let __o: Ref<Partition> = Ref::new(zero());
*__o.DoorAt.p() = (-1f32);
*__o.HingeA.p() = true;
*__o.SwingLeft.p() = true;
*__o.Tag.p() = s!("");
__o
}
}

/// InteriorPlan.cs:87
pub struct Flight {
pub Foot: F<NVector2>,
pub Dir: F<NVector2>,
pub Width: F<f32>,
pub Run: F<f32>,
pub Rise: F<f32>,
pub Ladder: F<bool>,
}
impl Body for Flight {
fn mark(&self, r: &mut Region) { }
}
impl Flight {
pub unsafe fn make() -> Ref<Flight> {
let __o: Ref<Flight> = Ref::new(zero());
__o
}
}

/// InteriorPlan.cs:103
pub struct Item {
pub Piece: F<Str>,
pub P: F<NVector2>,
pub Facing: F<NVector2>,
pub W: F<f32>,
pub D: F<f32>,
pub Y: F<f32>,
pub Room: F<RoomKind>,
pub Cloth: F<i32>,
pub Back: F<bool>,
}
impl Body for Item {
fn mark(&self, r: &mut Region) { self.Piece.mark(r); }
}
impl Item {
pub unsafe fn make() -> Ref<Item> {
let __o: Ref<Item> = Ref::new(zero());
__o
}
}

