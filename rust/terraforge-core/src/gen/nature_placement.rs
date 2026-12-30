//! World/NaturePlacement.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// NaturePlacement.cs:24
pub struct NaturePlacement {}

/// NaturePlacement.cs:29
pub struct NaturePlacement_Square {
pub Ix: F<i64>,
pub Iz: F<i64>,
pub Chunk: F<Ref<KitChunk>>,
pub Walk: F<Ref<WalkMap>>,
pub Casters: F<List<Vector3>>,
pub Things: F<i32>,
pub Groups: F<i32>,
pub Tall: F<i32>,
pub Low: F<i32>,
pub Seen: F<bool>,
pub Notes: F<List<(Str, f64, f64)>>,
pub Lo: F<f32>,
pub Hi: F<f32>,
}
impl Body for NaturePlacement_Square {
fn mark(&self, r: &mut Region) { self.Chunk.mark(r); self.Walk.mark(r); self.Casters.mark(r); self.Notes.mark(r); }
}
impl NaturePlacement_Square {
pub unsafe fn make() -> Ref<NaturePlacement_Square> {
let __o: Ref<NaturePlacement_Square> = Ref::new(zero());
*__o.Chunk.p() = KitChunk::make();
*__o.Casters.p() = ListV::<Vector3>::new();
*__o.Lo.p() = f32::MAX;
*__o.Hi.p() = f32::MIN;
__o
}
}

/// NaturePlacement.cs:46
pub static NaturePlacement_Noting: F<bool> = F::new(false);
/// NaturePlacement.cs:77
pub static NaturePlacement__keepClear: LazyVF<Arr<(f64, f64)>> = LazyVF::new(|| unsafe { VF::new(Arr::<(f64, f64)>::new(0)) });
impl NaturePlacement {
/// NaturePlacement.cs:79
#[inline]
pub unsafe fn KeepClear(pts: &Arr<(f64, f64)>) {
NaturePlacement__keepClear.set({ let __c1 = (*pts).clone(); if __c1.is_null() { Arr::<(f64, f64)>::new(0) } else { __c1 } });
false;
}
/// NaturePlacement.cs:82
#[inline]
pub unsafe fn HeroDraw(ix: i64, iz: i64) -> f32 {
NaturePlacement::R(NaturePlacement::Hash(ix, iz, 20048u32), 1u32)
}
/// NaturePlacement.cs:86
#[inline]
pub unsafe fn SiteOf(ix: i64, iz: i64, x: *mut f64, z: *mut f64, h: *mut u32) -> bool {
let mut ci: i64 = NaturePlacement::FloorDiv(ix, 6i64);
let mut cj: i64 = NaturePlacement::FloorDiv(iz, 6i64);
(*h) = NaturePlacement::Hash(ci, cj, 20862u32);
(*x) = (((((ci * 6i64) as f64) + 0.5f64) + ((NaturePlacement::R((*h), 2u32) * 5f32) as f64)) * 64f64);
(*z) = (((((cj * 6i64) as f64) + 0.5f64) + ((NaturePlacement::R((*h), 3u32) * 5f32) as f64)) * 64f64);
return (((NaturePlacement::R((*h), 1u32) < 0.55f32) && (m::f64_i64((((*x) / 64f64).floor())) == ix)) && (m::f64_i64((((*z) / 64f64).floor())) == iz));

unreachable!()
}
/// NaturePlacement.cs:97
#[inline]
pub unsafe fn CoastDraw(ix: i64, iz: i64) -> bool {
(NaturePlacement::R(NaturePlacement::Hash(ix, iz, 20050u32), 1u32) < 0.05f32)
}
/// NaturePlacement.cs:99
#[inline]
pub unsafe fn FloorDiv(a: i64, b: i64) -> i64 {
(if a >= 0i64 { (a / b) } else { (-((((-a) + b) - 1i64) / b)) })
}
/// NaturePlacement.cs:101
#[inline]
pub unsafe fn Place(ix: i64, iz: i64) -> Ref<NaturePlacement_Square> {
let mut b: Ref<NaturePlacement_Build> = NaturePlacement_Build::new(ix, iz);
NaturePlacement_Build::Run(&*b);
return (*b.Sq.p()).clone();

unreachable!()
}
}
/// NaturePlacement.cs:110
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NaturePlacement_Spot {
pub H: f32,
pub Slope: f32,
pub Dx: f32,
pub Dz: f32,
pub Water: f32,
pub Bank: f32,
pub Flow: f32,
pub Wet: f32,
pub Ice: f32,
pub Bar: f32,
pub Isl: i32,
pub Ok: bool,
}
impl Val for NaturePlacement_Spot {
const PLAIN: bool = true;
}
impl NaturePlacement_Spot {
pub unsafe fn make() -> NaturePlacement_Spot {
let mut __o: NaturePlacement_Spot = zero();
__o
}
}

/// NaturePlacement.cs:121
pub struct NaturePlacement_Build {
pub Sq: F<Ref<NaturePlacement_Square>>,
pub _x0: F<f64>,
pub _z0: F<f64>,
pub _f: F<Ref<TerrainSampler_Field>>,
pub _h: F<Arr<f32>>,
pub _wl: F<Arr<f32>>,
pub _bl: F<Arr<f32>>,
pub _flow: F<Arr<f32>>,
pub _wet: F<Arr<f32>>,
pub _ice: F<Arr<f32>>,
pub _bar: F<Arr<f32>>,
pub _isl: F<Arr<i32>>,
pub _taken: F<List<(f64, f64, f32)>>,
pub _snow: F<f32>,
pub _sand: F<f32>,
pub _tone: F<f32>,
}
impl Body for NaturePlacement_Build {
fn mark(&self, r: &mut Region) { self.Sq.mark(r); self._f.mark(r); self._h.mark(r); self._wl.mark(r); self._bl.mark(r); self._flow.mark(r); self._wet.mark(r); self._ice.mark(r); self._bar.mark(r); self._isl.mark(r); self._taken.mark(r); }
}
impl NaturePlacement_Build {
pub unsafe fn make() -> Ref<NaturePlacement_Build> {
let __o: Ref<NaturePlacement_Build> = Ref::new(zero());
*__o._h.p() = Arr::<f32>::new(961i32);
*__o._wl.p() = Arr::<f32>::new(961i32);
*__o._bl.p() = Arr::<f32>::new(961i32);
*__o._flow.p() = Arr::<f32>::new(961i32);
*__o._wet.p() = Arr::<f32>::new(961i32);
*__o._ice.p() = Arr::<f32>::new(961i32);
*__o._bar.p() = Arr::<f32>::new(961i32);
*__o._isl.p() = Arr::<i32>::new(961i32);
*__o._taken.p() = ListV::<(f64, f64, f32)>::new();
*__o._tone.p() = 1f32;
__o
}
}

/// NaturePlacement.cs:133
pub static NaturePlacement_Build_White: Lazy<Color> = Lazy::new(|| unsafe { Color::new(1f32, 1f32, 1f32, 1f32) });
impl NaturePlacement_Build {
/// NaturePlacement.cs:135
#[inline]
pub unsafe fn new(ix: i64, iz: i64) -> Ref<NaturePlacement_Build> {
let __made: Ref<NaturePlacement_Build> = NaturePlacement_Build::make();
let this: &NaturePlacement_Build = &*__made;
put_in(&raw mut (*this.Sq.p()), shared_in(this), { let mut __o1 = NaturePlacement_Square::make(); (*__o1.Ix.p()) = ix;(*__o1.Iz.p()) = iz;__o1 });
(*this._x0.p()) = ((ix as f64) * 64f64);
(*this._z0.p()) = ((iz as f64) * 64f64);
put_in(&raw mut (*this._f.p()), shared_in(this), TerrainSampler::GetField((((*this._x0.p()) - 28f64) - 2f64), (((*this._z0.p()) - 28f64) - 2f64), ((((*this._x0.p()) + 64f64) + 28f64) + 2f64), ((((*this._z0.p()) + 64f64) + 28f64) + 2f64)));
(*(*(*this.Sq.p()).Chunk.p()).Centre.p()) = Vector3::new(32f32, 0f32, 32f32);
put_in(&raw mut (*(*(*this.Sq.p()).Chunk.p()).Extra.p()), (*(*this.Sq.p()).Chunk.p()).is_shared(), DictV::<NVector2, f32>::new());
__made
}
/// NaturePlacement.cs:144
pub unsafe fn Run(this: &NaturePlacement_Build) {
if TerrainSampler_Field::get_IsEmpty(&*(*this._f.p())) {
return;
}
let mut land: bool = false;
{
let mut j: i32 = 0i32;
'l1: while j < 31i32 {
{
{
let mut i: i32 = 0i32;
'l2: while i < 31i32 {
{
let mut k: i32 = ((j * 31i32) + i);
let mut x: f64 = (((*this._x0.p()) - 28f64) + ((i as f64) * 4f64));
let mut z: f64 = (((*this._z0.p()) - 28f64) + ((j as f64) * 4f64));
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut y: f32 = TerrainSampler::Sample_2(&(*this._f.p()), x, z, true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if PlaceGrounds::get_Any() {
y = PlaceGrounds::Adjust(x, z, y);
}
(*(*this._h.p()).at(k)) = y;
(*(*this._isl.p()).at(k)) = dd;
(*(*this._wl.p()).at(k)) = inf.WaterLevel;
(*(*this._bl.p()).at(k)) = inf.BankLevel;
(*(*this._flow.p()).at(k)) = inf.Flow;
(*(*this._wet.p()).at(k)) = inf.Wet;
(*(*this._ice.p()).at(k)) = inf.Ice;
(*(*this._bar.p()).at(k)) = inf.Bar;
land = land | ((dd >= 0i32) && (y > (-5f32)));
}
i += 1;
}
}
}
j += 1;
}
}
if !land {
return;
}
(*this._snow.p()) = HydrologySystem::SnowLine(((*this._x0.p()) + 32f64), ((*this._z0.p()) + 32f64));
(*this._sand.p()) = 0.6f32;
{
let __a3 = &(*(*this._f.p()).Islands.p());
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut isl: Ref<TerrainSampler_CellIsland> = (*__x3).clone();
(*this._sand.p()) = ((*isl.Surface.p()).stepHeight * (*isl.Surface.p()).beachScale);
break 'l3;
}
}
NaturePlacement_Build::Site(this);
NaturePlacement_Build::Coast(this);
NaturePlacement_Build::Hero(this);
NaturePlacement_Build::Groups(this);
{
let __a4 = &((*(*(*this.Sq.p()).Chunk.p()).Insts.p()).clone());
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut it: KitInst = (*__x4).clone();
if MegaPack_Item::Triangles(&*TownKit::PackItem(it.Piece), 2i32) > 0i32 {
(*(*this.Sq.p()).Seen.p()) = true;
break 'l4;
}
}
}
}
/// NaturePlacement.cs:169
#[inline]
pub unsafe fn At(this: &NaturePlacement_Build, a: &Arr<f32>, x: f64, z: f64) -> f32 {
let mut fx: f64 = m::clampd((((x - (*this._x0.p())) + 28f64) / 4f64), 0f64, 29.9999f64);
let mut fz: f64 = m::clampd((((z - (*this._z0.p())) + 28f64) / 4f64), 0f64, 29.9999f64);
let mut ix: i32 = m::f64_i32(fx);
let mut iz: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (ix as f64)) as f32);
let mut tz: f32 = ((fz - (iz as f64)) as f32);
let mut k: i32 = ((iz * 31i32) + ix);
let mut p: f32 = ((*(*a).at(k)) + (((*(*a).at((k + 1i32))) - (*(*a).at(k))) * tx));
let mut q: f32 = ((*(*a).at((k + 31i32))) + (((*(*a).at(((k + 31i32) + 1i32))) - (*(*a).at((k + 31i32)))) * tx));
return (p + ((q - p) * tz));

unreachable!()
}
/// NaturePlacement.cs:179
#[inline]
pub unsafe fn Look(this: &NaturePlacement_Build, x: f64, z: f64) -> NaturePlacement_Spot {
let mut ix: i32 = m::f64_i32(m::clampd((((x - (*this._x0.p())) + 28f64) / 4f64), 0f64, 29.9999f64));
let mut iz: i32 = m::f64_i32(m::clampd((((z - (*this._z0.p())) + 28f64) / 4f64), 0f64, 29.9999f64));
let mut k: i32 = ((iz * 31i32) + ix);
let mut dx: f32 = ((NaturePlacement_Build::At(this, &(*this._h.p()), (x + 1.5f64), z) - NaturePlacement_Build::At(this, &(*this._h.p()), (x - 1.5f64), z)) / 3f32);
let mut dz: f32 = ((NaturePlacement_Build::At(this, &(*this._h.p()), x, (z + 1.5f64)) - NaturePlacement_Build::At(this, &(*this._h.p()), x, (z - 1.5f64))) / 3f32);
#[inline]
unsafe fn Max4(k: i32, a: &Arr<f32>) -> f32 {
m::maxf(m::maxf((*(*a).at(k)), (*(*a).at((k + 1i32)))), m::maxf((*(*a).at((k + 31i32))), (*(*a).at(((k + 31i32) + 1i32)))))
}
return { let mut __o1 = zero::<NaturePlacement_Spot>(); __o1.H = NaturePlacement_Build::At(this, &(*this._h.p()), x, z);__o1.Dx = dx;__o1.Dz = dz;__o1.Slope = ((dx * dx) + (dz * dz)).sqrt();__o1.Water = Max4(k, &(*this._wl.p()));__o1.Bank = Max4(k, &(*this._bl.p()));__o1.Flow = Max4(k, &(*this._flow.p()));__o1.Wet = Max4(k, &(*this._wet.p()));__o1.Ice = Max4(k, &(*this._ice.p()));__o1.Bar = Max4(k, &(*this._bar.p()));__o1.Isl = (*(*this._isl.p()).at(k));__o1.Ok = (((((*(*this._isl.p()).at(k)) >= 0i32) && ((*(*this._isl.p()).at((k + 1i32))) >= 0i32)) && ((*(*this._isl.p()).at((k + 31i32))) >= 0i32)) && ((*(*this._isl.p()).at(((k + 31i32) + 1i32))) >= 0i32));__o1 };

unreachable!()
}
/// NaturePlacement.cs:194
#[inline]
pub unsafe fn Relief(this: &NaturePlacement_Build, x: f64, z: f64, h: f32) -> f32 {
let mut s_: f32 = 0f32;
{
let mut a: i32 = 0i32;
'l1: while a < 8i32 {
{
let __t2 = m::sincos((((a as f64) * 3.141592653589793f64) / 4f64)); let mut sn: f64 = __t2.0;
let mut cs: f64 = __t2.1;

s_ += NaturePlacement_Build::At(this, &(*this._h.p()), (x + (20f64 * cs)), (z + (20f64 * sn)));
}
a += 1;
}
}
return (h - (s_ / 8f32));

unreachable!()
}
/// NaturePlacement.cs:203
#[inline]
pub unsafe fn Free(this: &NaturePlacement_Build, x: f64, z: f64, r: f32) -> bool {
{
let __a1 = &(*this._taken.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut tx: f64 = (*__x1).0;
let mut tz: f64 = (*__x1).1;
let mut tr: f32 = (*__x1).2;

let mut dx: f64 = (tx - x);
let mut dz: f64 = (tz - z);
let mut d: f64 = ((tr + r) as f64);
if ((dx * dx) + (dz * dz)) < (d * d) {
return false;
}
}
}
return true;

unreachable!()
}
/// NaturePlacement.cs:218
pub unsafe fn Lay(this: &NaturePlacement_Build, name: &Str, x: f64, z: f64, rot: f32, s_: f32, lean: f32, sink: f32, hard: bool, under: f32, maxSlope: f32, room: f32, tint: Nullable<Color>, raise: f32) -> bool {
let mut piece: i32 = TownKit::Index(name);
let mut it: Ref<MegaPack_Item> = (if piece >= 0i32 { TownKit::PackItem(piece) } else { zero::<Ref<MegaPack_Item>>() });
if (it.is_null()) {
return false;
}
if (SettlementMask::Blocks(x, z) || PlaceGrounds::BlocksVegetation(x, z)) || DigState::IsDugAt(x, z) {
return false;
}
let mut box_: Aabb = MegaPack_Item::get_Box(&*it);
let mut w: f32 = (m::maxf((box_.Size.X), (box_.Size.Z)) * s_);
if PlaceGrounds::get_Any() && (PlaceGrounds::Crowded(x, z, (1.2f32 + (0.5f32 * w))) || (PlaceGrounds::Distance(x, z) <= 0f64)) {
return false;
}
let mut tree: bool = MegaPack_Item::Has(&*it, &s!("tree"));
let mut r: f32 = (if tree { 0.8f32 } else { (((0.5f32 * w) * room) * 0.8f32) });
if hard && (!NaturePlacement_Build::Free(this, x, z, r)) {
return false;
}
if hard || tree {
{
let __a1 = &(NaturePlacement__keepClear.get());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut kx: f64 = (*__x1).0;
let mut kz: f64 = (*__x1).1;

if (m::absd((kx - x)) + m::absd((kz - z))) < ((4f32 + (0.6f32 * w)) as f64) {
return false;
}
}
}
}
let mut sp: NaturePlacement_Spot = NaturePlacement_Build::Look(this, x, z);
if ((!(sp.Ok)) || (sp.Slope > maxSlope)) || (sp.Ice > 0.05f32) {
return false;
}
let mut dd: i32 = zero::<i32>();
let mut inf: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut y: f32 = TerrainSampler::Sample_2(&(*this._f.p()), x, z, true, (&raw const dd).cast_mut(), (&raw const inf).cast_mut());
if dd < 0i32 {
return false;
}
if PlaceGrounds::get_Any() {
y = PlaceGrounds::Adjust(x, z, y);
}
if m::absf((y - sp.H)) > 0.35f32 {
y = sp.H;
}
let mut wl: f32 = m::maxf((inf.WaterLevel), (if y < 0.8f32 { 0f32 } else { f32::NEG_INFINITY }));
if (wl - y) > under {
return false;
}
let mut slope: f32 = m::minf((sp.Slope), 1.2f32);
let mut up: Vector3 = Vector3::Up;
if (lean > 0f32) && (slope > 0.01f32) {
up = Vector3::new(((-(sp.Dx)) * lean), 1f32, (sp.Dz * lean)).Normalized();
}
let __t2 = m::sincosf(rot); let mut sn: f32 = __t2.0;
let mut cs: f32 = __t2.1;

let mut ax: Vector3 = Vector3::new(cs, 0f32, (-sn));
ax = (ax - (up * ax.Dot(up))).Normalized();
let mut az: Vector3 = (ax.Cross(up)).Normalized();
let mut hang: f32 = (((1f32 - lean) * slope) * (if tree { 0.35f32 } else { (0.28f32 * w) }));
let mut top: f32 = ((box_.End()).Y * s_);
y += (raise - (sink * top)) - hang;
let mut c: NVector2 = NVector2::new(((x - (*this._x0.p())) as f32), (((z - (*this._z0.p())) as f32) - 64f32));
let mut xf: Transform3D = Transform3D::new(Basis::new((ax * s_), (up * s_), (az * s_)), Vector3::new((c.X), y, (-(c.Y))));
let mut home: NVector2 = NVector2::new(m::clampf((c.X), 0.02f32, 63.98f32), m::clampf((c.Y), (-63.98f32), (-0.02f32)));
let mut th: u32 = NaturePlacement::Hash(m::f64_i64(((x * 20f64).round_ties_even())), m::f64_i64(((z * 20f64).round_ties_even())), 28897u32);
let mut tone: f32 = ((*this._tone.p()) * (0.88f32 + (0.24f32 * NaturePlacement::R(th, 1u32))));
let mut tn: Color = { let __c3 = tint; if __c3.has { __c3.v } else { (if (*name) == s!("n_leaflitter") { (*NaturePlacement_Build_Dead.p()) } else { (*NaturePlacement_Build_White.p()) }) } };
((*(*(*this.Sq.p()).Chunk.p()).Insts.p()).clone()).Add(({ let mut __o4 = zero::<KitInst>(); __o4.Piece = piece;__o4.Xf = xf;__o4.Tint = Color::new(m::minf(1f32, (((tn.R * tone) * 0.8f32) * (0.97f32 + (0.06f32 * NaturePlacement::R(th, 2u32))))), m::minf(1f32, ((tn.G * tone) * 0.8f32)), m::minf(1f32, (((tn.B * tone) * 0.8f32) * (0.95f32 + (0.08f32 * NaturePlacement::R(th, 3u32))))), 1f32);__o4.Paint = (*NaturePlacement_Build_White.p());__o4.Centre = home;__o4 }));
(*(*this.Sq.p()).Things.p()) += 1;
(*(*this.Sq.p()).Lo.p()) = m::minf((*(*this.Sq.p()).Lo.p()), y);
(*(*this.Sq.p()).Hi.p()) = m::maxf((*(*this.Sq.p()).Hi.p()), (y + top));
let mut big: f32 = m::maxf((w * (if MegaPack_Item::Has(&*it, &s!("plant")) { 0.8f32 } else { 1f32 })), top);
let mut extra: f32 = (if NaturePlacement::IsFar(&it, s_) { 0f32 } else { m::clampf(((big - 1.2f32) * 2.4f32), 0f32, 10f32) });
if extra > 0.5f32 {
(*(*(*this.Sq.p()).Chunk.p()).Extra.p()).set(home, extra);
(*(*(*this.Sq.p()).Chunk.p()).SquareExtra.p()) = m::maxf((*(*(*this.Sq.p()).Chunk.p()).SquareExtra.p()), extra);
let mut q: i32 = ((if home.X < 32f32 { 0i32 } else { 1i32 }) + (if (-(home.Y)) < 32f32 { 0i32 } else { 2i32 }));
(*(*(*(*this.Sq.p()).Chunk.p()).QuarterExtra.p()).at(q)) = m::maxf((*(*(*(*this.Sq.p()).Chunk.p()).QuarterExtra.p()).at(q)), extra);
}
if NaturePlacement::IsFar(&it, s_) {
(*(*this.Sq.p()).Tall.p()) += 1;
} else {
(*(*this.Sq.p()).Low.p()) += 1;
}
if hard {
(*this._taken.p()).Add((x, z, r));
}
if (hard && (*it.Solid.p())) || tree {
if (*(*this.Sq.p()).Walk.p()).is_null() { put_in(&raw mut (*(*this.Sq.p()).Walk.p()), (*this.Sq.p()).is_shared(), WalkMap::make()); }
if tree {
WalkMap::Round(&*((*(*this.Sq.p()).Walk.p()).clone()), c, m::clampf((0.05f32 * top), 0.18f32, 0.7f32), (y - 0.5f32), (y + top));
} else if !((*it.Feet.p()).is_null()) {
MegaPack_Item::Stop(&*it, &((*(*this.Sq.p()).Walk.p()).clone()), c, NVector2::new(cs, sn), NVector2::new(sn, (-cs)), s_, s_, y);
} else if top > 0.45f32 {
let mut hx: f32 = ((0.4f32 * box_.Size.X) * s_);
let mut hz: f32 = ((0.4f32 * box_.Size.Z) * s_);
let mut mx: f32 = ((box_.Position.X + (box_.Size.X / 2f32)) * s_);
let mut mz: f32 = ((box_.Position.Z + (box_.Size.Z / 2f32)) * s_);
let mut ex: NVector2 = NVector2::new(cs, sn);
let mut ez: NVector2 = NVector2::new(sn, (-cs));
if { let __m5 = (hx / m::maxf(hz, 0.01f32)); ((__m5 > 0.7f32) && (__m5 < 1.4f32)) } {
WalkMap::Round(&*((*(*this.Sq.p()).Walk.p()).clone()), ((c + (ex * mx)) + (ez * mz)), ((hx + hz) / 2f32), (y - 0.5f32), (y + (0.85f32 * top)));
} else {
let mut o: NVector2 = ((c + (ex * mx)) + (ez * mz));
WalkMap::Block(&*((*(*this.Sq.p()).Walk.p()).clone()), &(Arr::<NVector2>::of([((o - (ex * hx)) - (ez * hz)), ((o + (ex * hx)) - (ez * hz)), ((o + (ex * hx)) + (ez * hz)), ((o - (ex * hx)) + (ez * hz))])), (y - 0.5f32), (y + (0.85f32 * top)));
}
}
}
let mut laid: KitInst = (*(*(*(*this.Sq.p()).Chunk.p()).Insts.p()).last(1i32)).clone();
let mut cast: Arr<Vector3> = zero::<Arr<Vector3>>();
if NaturePlacement::Casts((&raw const laid).cast_mut()) && { let __m6 = KitAssembler::CasterFor(piece); (!__m6.is_null() && { cast = __m6.clone(); true }) } {
{
let __a7 = &cast;
let __n7 = __a7.Length();
let mut __i7 = 0i32;
'l7: while __i7 < __n7 {
let __x7 = __a7.ptr().add(__i7 as usize);
__i7 += 1;
let mut v: Vector3 = (*__x7);
(*(*this.Sq.p()).Casters.p()).Add((xf * v));
}
}
}
return true;

unreachable!()
}
/// NaturePlacement.cs:300
#[inline]
pub unsafe fn Noted(this: &NaturePlacement_Build, what: &Str, x: f64, z: f64) -> bool {
NaturePlacement_Build::Note(this, what, x, z);
return true;

unreachable!()
}
/// NaturePlacement.cs:301
#[inline]
pub unsafe fn Note(this: &NaturePlacement_Build, what: &Str, x: f64, z: f64) {
if (*NaturePlacement_Noting.p()) {
({ if (*(*this.Sq.p()).Notes.p()).is_null() { put_in(&raw mut (*(*this.Sq.p()).Notes.p()), (*this.Sq.p()).is_shared(), ListV::<(Str, f64, f64)>::new()); } (*(*this.Sq.p()).Notes.p()).clone() }).Add(((*what).clone(), x, z));
}
}
/// NaturePlacement.cs:305
pub unsafe fn Some(this: &NaturePlacement_Build, h: u32, k0: i32, n: i32, x: f64, z: f64, dir: f32, along: f32, across: f32, s0: f32, s1: f32, names: &Arr<Str>, lean: f32, sink: f32, hard: bool, under: f32, maxSlope: f32, tint: Nullable<Color>) -> i32 {
let mut put: i32 = 0i32;
let __t1 = m::sincosf(dir); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

{
let mut i: i32 = 0i32;
'l2: while i < n {
{
let mut q: u32 = NaturePlacement::Mix(h, ((k0 * 97i32) + i));
let mut near: f32 = (if n <= 1i32 { 0f32 } else { (0.35f32 + ((0.65f32 * (i as f32)) / ((n as f32) - 1f32))) });
let mut u: f32 = ((along * near) * NaturePlacement::Gauss(q, 1u32));
let mut v: f32 = ((across * near) * NaturePlacement::Gauss(q, 3u32));
let mut size: f32 = (s0 + ((s1 - s0) * m::clampf(((0.5f32 + (0.28f32 * NaturePlacement::Gauss(q, 5u32))) + (0.25f32 * (0.5f32 - near))), 0f32, 1f32)));
let mut name: Str = (*(*names).at((m::f32_i32((NaturePlacement::R(q, 7u32) * (((*names).Length()) as f32))) % (*names).Length()))).clone();
if NaturePlacement_Build::Lay(this, &name, ((x + ((cs * u) as f64)) - ((sn * v) as f64)), ((z + ((sn * u) as f64)) + ((cs * v) as f64)), (NaturePlacement::R(q, 8u32) * 6.2831855f32), size, lean, sink, hard, under, maxSlope, 0.75f32, tint, 0f32) {
put += 1;
}
}
i += 1;
}
}
return put;

unreachable!()
}
/// NaturePlacement.cs:321
#[inline]
pub unsafe fn Slow(x: f64, z: f64, cell: f64, ox: f64, oz: f64) -> f32 {
NoiseTextures::LatticeNoise(((x / cell) + ox), ((z / cell) + oz), 2i32, 1337u32)
}
}
/// NaturePlacement.cs:325
pub static NaturePlacement_Build_Ferns: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_fern_a"), s!("n_fern_b"), s!("n_fern_a"), s!("n_fern_c")]) });
/// NaturePlacement.cs:325
pub static NaturePlacement_Build_FernB: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_fern_b")]) });
/// NaturePlacement.cs:325
pub static NaturePlacement_Build_FernA: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_fern_a"), s!("n_fern_a"), s!("n_fern_c")]) });
/// NaturePlacement.cs:325
pub static NaturePlacement_Build_FernC: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_fern_c")]) });
/// NaturePlacement.cs:326
pub static NaturePlacement_Build_Dead: Lazy<Color> = Lazy::new(|| unsafe { Color::new(0.58f32, 0.62f32, 0.62f32, 1f32) });
/// NaturePlacement.cs:327
pub static NaturePlacement_Build_Litter: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_leaflitter")]) });
/// NaturePlacement.cs:327
pub static NaturePlacement_Build_Moss: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_moss")]) });
/// NaturePlacement.cs:327
pub static NaturePlacement_Build_Mush: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_mushrooms")]) });
/// NaturePlacement.cs:327
pub static NaturePlacement_Build_Ivy: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_ivy_ground")]) });
/// NaturePlacement.cs:328
pub static NaturePlacement_Build_MossRocks: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_moss_a"), s!("n_moss_b"), s!("n_moss_c"), s!("n_moss_d")]) });
/// NaturePlacement.cs:328
pub static NaturePlacement_Build_MossSmall: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_moss_a"), s!("n_moss_c"), s!("n_moss_c")]) });
/// NaturePlacement.cs:328
pub static NaturePlacement_Build_Rocks: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_rock_a"), s!("n_rock_b"), s!("n_rock_c"), s!("n_rock_d")]) });
/// NaturePlacement.cs:328
pub static NaturePlacement_Build_RockSmall: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_rock_a"), s!("n_rock_c"), s!("n_rock_c")]) });
/// NaturePlacement.cs:329
pub static NaturePlacement_Build_Grass: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_grass_patch"), s!("n_grass_a"), s!("n_grass_b")]) });
/// NaturePlacement.cs:329
pub static NaturePlacement_Build_GrassB: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_grass_b"), s!("n_grass_a")]) });
/// NaturePlacement.cs:329
pub static NaturePlacement_Build_Flowers: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_flowers_patch"), s!("n_flowers_patch"), s!("n_flowers_a")]) });
/// NaturePlacement.cs:330
pub static NaturePlacement_Build_Shrubs: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_shrub"), s!("n_shrub"), s!("n_shrub_big")]) });
/// NaturePlacement.cs:330
pub static NaturePlacement_Build_Sea: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_sea_a"), s!("n_sea_b")]) });
/// NaturePlacement.cs:330
pub static NaturePlacement_Build_Coral: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_coral_a"), s!("n_coral_b")]) });
/// NaturePlacement.cs:330
pub static NaturePlacement_Build_Drift: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("n_drift_a"), s!("n_drift_b"), s!("n_drift_pile")]) });
impl NaturePlacement_Build {
/// NaturePlacement.cs:332
pub unsafe fn Groups(this: &NaturePlacement_Build) {
let mut tries: i32 = 50i32;
{
let mut k: i32 = 0i32;
'l1: while k < 50i32 {
'c1: {
let mut h: u32 = NaturePlacement::Hash((((*(*this.Sq.p()).Ix.p()) * 521i64) + (k as i64)), (*(*this.Sq.p()).Iz.p()), 27137u32);
let mut x: f64 = ((*this._x0.p()) + ((NaturePlacement::R(h, 1u32) * 64f32) as f64));
let mut z: f64 = ((*this._z0.p()) + ((NaturePlacement::R(h, 2u32) * 64f32) as f64));
let mut s_: NaturePlacement_Spot = NaturePlacement_Build::Look(this, x, z);
if (((!(s_.Ok)) || (s_.Ice > 0.02f32)) || (s_.H > ((*this._snow.p()) * 0.92f32))) || (s_.H < (-4f32)) {
break 'c1;
}
let mut place: f64 = (if PlaceGrounds::get_Any() { PlaceGrounds::Distance(x, z) } else { 1000000f64 });
if place <= 0f64 {
break 'c1;
}
let mut draw: f32 = NaturePlacement::R(h, 3u32);
let mut contour: f32 = m::atan2f((s_.Dx), (-(s_.Dz)));
let mut down: f32 = m::atan2f((-(s_.Dz)), (-(s_.Dx)));
let mut river: bool = ((!((s_.Bank) == f32::NEG_INFINITY)) || (!((s_.Water) == f32::NEG_INFINITY)));
let mut dry: f32 = (if river { (s_.H - m::maxf((s_.Water), (s_.Bank))) } else { s_.H });
(*this._tone.p()) = 1f32;
if river && (dry < 1.8f32) {
if draw < 0.75f32 {
NaturePlacement_Build::Water(this, h, x, z, s_, dry, contour, down);
}
break 'c1;
}
(*this._tone.p()) = 1.22f32;
if s_.H < (((*this._sand.p()) * 1.5f32) + 1.6f32) {
NaturePlacement_Build::Shore(this, h, x, z, s_, draw, contour, down);
break 'c1;
}
if (s_.Wet > 0.15f32) || (s_.Bar > 0.1f32) {
break 'c1;
}
let mut forest: f32 = (if (*VegetationPlacement_RealForests.p()) { VegetationPlacement::ForestReal(x, z, s_.H) } else { VegetationPlacement::ForestMask(x, z) });
let mut wild: f32 = (0.35f32 + (0.65f32 * NaturePlacement::Smooth(20f32, 220f32, (m::mind(place, 100000f64) as f32))));
let mut alt: f32 = (s_.H / m::maxf(1f32, (*this._snow.p())));
(*this._tone.p()) = (if forest > 0.5f32 { 0.86f32 } else { 1.06f32 });
if forest > 0.5f32 {
NaturePlacement_Build::Woods(this, h, x, z, s_, (draw / wild), alt, forest, contour, down);
} else {
NaturePlacement_Build::Open(this, h, x, z, s_, (draw / wild), alt, forest, contour, down);
}
}
k += 1;
}
}
}
/// NaturePlacement.cs:366
pub unsafe fn Woods(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, draw: f32, alt: f32, forest: f32, contour: f32, down: f32) {
let mut rich: f32 = NaturePlacement_Build::Slow(x, z, 46f64, 7f64, 23f64);
let mut kind: f32 = NaturePlacement_Build::Slow(x, z, 70f64, 41f64, 3f64);
let mut damp: f32 = m::clampf((0.5f32 - (0.22f32 * NaturePlacement_Build::Relief(this, x, z, s_.H))), 0f32, 1f32);
let mut share: f32 = (0.32f32 + (0.68f32 * NaturePlacement::Smooth(0.32f32, 0.58f32, rich)));
if draw > (share * (1f32 - NaturePlacement::Smooth(0.62f32, 0.8f32, alt))) {
return;
}
(*(*this.Sq.p()).Groups.p()) += 1;
let mut pick: f32 = NaturePlacement::R(h, 9u32);
let mut low: bool = (alt < 0.33f32);
if s_.Slope > 0.62f32 {
if pick < 0.5f32 {
NaturePlacement_Build::Outcrop(this, h, x, z, s_, &(*NaturePlacement_Build_MossRocks.p()), &(*NaturePlacement_Build_MossSmall.p()), true, down);
} else {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 2.6f32, 1.2f32, 0.7f32, 1.2f32, &(*NaturePlacement_Build_Ferns.p()), 0.45f32, 0.04f32, false, (-0.25f32), 1.1f32, zero::<Nullable<Color>>());
}
return;
}
if pick < 0.3f32 {
NaturePlacement_Build::Note(this, &s!("fougeres"), x, z);
let mut of: Arr<Str> = (if kind < 0.45f32 { (*NaturePlacement_Build_FernB.p()).clone() } else { (if kind < 0.55f32 { (*NaturePlacement_Build_Ferns.p()).clone() } else { (*NaturePlacement_Build_FernA.p()).clone() }) });
NaturePlacement_Build::Some(this, h, 1i32, (5i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 9f32))), x, z, contour, 3f32, 1.7f32, 0.65f32, 1.35f32, &of, 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 11u32) < 0.6f32 {
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 2.4f32, 1.8f32, 0.9f32, 1.5f32, &(*NaturePlacement_Build_Litter.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
if NaturePlacement::R(h, 12u32) < 0.35f32 {
NaturePlacement_Build::Some(this, h, 3i32, 3i32, x, z, contour, 3f32, 2f32, 0.5f32, 0.8f32, &(*NaturePlacement_Build_FernC.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
} else if (pick < 0.44f32) && low {
NaturePlacement_Build::Note(this, &s!("feuilles"), x, z);
let mut of: Arr<Str> = (if kind < 0.36f32 { Arr::<Str>::of([s!("n_taro")]) } else { (if kind < 0.46f32 { Arr::<Str>::of([s!("n_monstera")]) } else { (if kind < 0.56f32 { Arr::<Str>::of([s!("n_caladium"), s!("n_caladium"), s!("n_taro")]) } else { Arr::<Str>::of([s!("n_palm_s"), s!("n_fanpalm")]) }) }) });
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32(((NaturePlacement::R(h, 10u32) + damp) * 3f32))), x, z, contour, 2f32, 1.3f32, 0.6f32, 1.15f32, &of, 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 11u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 2.4f32, 1.6f32, 0.6f32, 1f32, &(*NaturePlacement_Build_Ferns.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
if NaturePlacement::R(h, 12u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 3i32, 2i32, x, z, contour, 2f32, 1.6f32, 0.9f32, 1.4f32, &(*NaturePlacement_Build_Litter.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
} else if pick < 0.44f32 {
NaturePlacement_Build::Grove(this, h, x, z, contour, &(Arr::<Str>::of([s!("n_treefern")])), (1i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), 2.2f32, 0.75f32, 1.25f32, &(*NaturePlacement_Build_FernB.p()));
} else if pick < 0.54f32 {
NaturePlacement_Build::NurseLog(this, h, x, z, s_, contour, down);
} else if pick < 0.68f32 {
NaturePlacement_Build::Outcrop(this, h, x, z, s_, &(*NaturePlacement_Build_MossRocks.p()), &(*NaturePlacement_Build_MossSmall.p()), true, down);
} else if pick < 0.75f32 {
NaturePlacement_Build::Note(this, &s!("souche"), x, z);
let mut what: Str = (if NaturePlacement::R(h, 10u32) < 0.45f32 { s!("n_stump_b") } else { (if NaturePlacement::R(h, 10u32) < 0.8f32 { s!("n_stump_a") } else { s!("n_roots") }) });
if !NaturePlacement_Build::Lay(this, &what, x, z, (NaturePlacement::R(h, 13u32) * 6.2831855f32), (0.55f32 + (0.4f32 * NaturePlacement::R(h, 14u32))), 0.6f32, 0.08f32, true, (-0.25f32), 0.5f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
return;
}
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 11u32) * 3f32))), x, z, contour, 1.6f32, 1.3f32, 0.6f32, 1f32, &(*NaturePlacement_Build_Ferns.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 12u32) < 0.6f32 {
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 1.2f32, 1.1f32, 0.6f32, 1f32, &(*NaturePlacement_Build_Mush.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
NaturePlacement_Build::Some(this, h, 3i32, 2i32, x, z, contour, 1.4f32, 1.3f32, 0.8f32, 1.3f32, &(*NaturePlacement_Build_Litter.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if ((pick < 0.81f32) && low) && NaturePlacement_Build::Noted(this, &s!("bananiers"), x, z) {
NaturePlacement_Build::Grove(this, h, x, z, contour, &(Arr::<Str>::of([s!("n_banana_a"), s!("n_banana_c"), s!("n_banana_b"), s!("n_banana_c")])), (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), 1.9f32, 0.7f32, 1.1f32, &(if NaturePlacement::R(h, 11u32) < 0.5f32 { Arr::<Str>::of([s!("n_heliconia")]) } else { Arr::<Str>::of([s!("n_taro"), s!("n_caladium")]) }));
} else if (((pick < 0.85f32) && low) && (s_.Slope < 0.3f32)) && NaturePlacement_Build::Noted(this, &s!("bambou"), x, z) {
NaturePlacement_Build::Grove(this, h, x, z, contour, &(Arr::<Str>::of([s!("n_bamboo")])), (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), 1.7f32, 0.8f32, 1.3f32, &(*NaturePlacement_Build_Litter.p()));
} else if (pick < 0.89f32) && low {
NaturePlacement_Build::Grove(this, h, x, z, contour, &(Arr::<Str>::of([s!("n_heliconia"), s!("n_heliconia"), s!("n_strelitzia"), s!("n_croton"), s!("n_cordyline")])), (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), 1.6f32, 0.75f32, 1.2f32, &(*NaturePlacement_Build_Ferns.p()));
} else if (pick < 0.91f32) && (s_.Slope < 0.28f32) {
NaturePlacement_Build::Lay(this, &(if low { s!("n_scene_jungle") } else { s!("n_scene_brook") }), x, z, (NaturePlacement::R(h, 13u32) * 6.2831855f32), (0.9f32 + (0.25f32 * NaturePlacement::R(h, 14u32))), 0.9f32, 0.03f32, true, (-0.25f32), 0.35f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
} else {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 2.6f32, 1.8f32, 0.9f32, 1.7f32, &(if NaturePlacement::R(h, 11u32) < 0.55f32 { (*NaturePlacement_Build_Litter.p()).clone() } else { (*NaturePlacement_Build_Ivy.p()).clone() }), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 2f32, 1.6f32, 0.6f32, 1.1f32, &(*NaturePlacement_Build_Moss.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 3i32, 2i32, x, z, contour, 2.4f32, 1.8f32, 0.5f32, 0.9f32, &(*NaturePlacement_Build_FernC.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
}
/// NaturePlacement.cs:426
pub unsafe fn Open(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, draw: f32, alt: f32, forest: f32, contour: f32, down: f32) {
let mut rich: f32 = NaturePlacement_Build::Slow(x, z, 58f64, 3f64, 61f64);
let mut kind: f32 = NaturePlacement_Build::Slow(x, z, 90f64, 17f64, 29f64);
let mut rel: f32 = NaturePlacement_Build::Relief(this, x, z, s_.H);
let mut stony: f32 = ((NaturePlacement::Smooth(0.25f32, 0.6f32, s_.Slope) + (0.5f32 * NaturePlacement::Smooth(0.5f32, 2.5f32, rel))) + (0.6f32 * NaturePlacement::Smooth(0.45f32, 0.75f32, alt)));
let mut share: f32 = ((0.2f32 + (0.62f32 * NaturePlacement::Smooth(0.38f32, 0.62f32, rich))) * (1f32 - (0.65f32 * NaturePlacement::Smooth(0.6f32, 0.85f32, alt))));
if draw > (share + (0.18f32 * stony)) {
return;
}
(*(*this.Sq.p()).Groups.p()) += 1;
let mut pick: f32 = NaturePlacement::R(h, 9u32);
if pick < (0.22f32 + (0.34f32 * stony)) {
if (alt > 0.4f32) || (s_.Slope > 0.5f32) {
if NaturePlacement::R(h, 15u32) < 0.3f32 {
NaturePlacement_Build::Ledge(this, h, x, z, s_, down);
} else {
NaturePlacement_Build::Outcrop(this, h, x, z, s_, &(*NaturePlacement_Build_Rocks.p()), &(*NaturePlacement_Build_RockSmall.p()), false, down);
}
} else {
NaturePlacement_Build::Outcrop(this, h, x, z, s_, &(*NaturePlacement_Build_Rocks.p()), &(*NaturePlacement_Build_RockSmall.p()), false, down);
}
return;
}
if alt > 0.5f32 {
if pick < 0.8f32 {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 2.8f32, 1.6f32, 0.6f32, 1f32, &(*NaturePlacement_Build_GrassB.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else {
NaturePlacement_Build::Some(this, h, 1i32, 2i32, x, z, contour, 1.5f32, 1.2f32, 0.7f32, 1.2f32, &(Arr::<Str>::of([s!("n_stones")])), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
return;
}
if pick < 0.6f32 {
NaturePlacement_Build::Note(this, &s!("herbes"), x, z);
NaturePlacement_Build::Some(this, h, 1i32, (4i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 6f32))), x, z, contour, 3.6f32, 1.9f32, 0.8f32, 1.35f32, &(*NaturePlacement_Build_Grass.p()), 0.7f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
if kind > 0.48f32 {
NaturePlacement_Build::Some(this, h, 2i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 11u32) * 3f32))), x, z, contour, 2.6f32, 1.6f32, 0.75f32, 1.1f32, &(*NaturePlacement_Build_Flowers.p()), 0.7f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
} else if pick < 0.76f32 {
NaturePlacement_Build::Note(this, &s!("fleurs"), x, z);
let mut of: Arr<Str> = (if (alt > 0.24f32) && (kind < 0.5f32) { Arr::<Str>::of([s!("n_lavender")]) } else { (*NaturePlacement_Build_Flowers.p()).clone() });
NaturePlacement_Build::Some(this, h, 1i32, (4i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 6f32))), x, z, contour, 2.4f32, 1.4f32, 0.8f32, 1.25f32, &of, 0.7f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.92f32 {
NaturePlacement_Build::Note(this, &s!("buissons"), x, z);
let mut of: Arr<Str> = (if NaturePlacement::R(h, 11u32) < 0.62f32 { (*NaturePlacement_Build_Shrubs.p()).clone() } else { (if kind < 0.46f32 { Arr::<Str>::of([s!("n_hibiscus"), s!("n_shrub")]) } else { (if kind < 0.55f32 { Arr::<Str>::of([s!("n_jasmine"), s!("n_shrub")]) } else { Arr::<Str>::of([s!("n_bougain"), s!("n_shrub"), s!("n_bougain_coral")]) }) }) });
NaturePlacement_Build::Some(this, h, 1i32, (1i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 1.9f32, 1.3f32, 0.7f32, 1.35f32, &of, 0.15f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, x, z, contour, 2.2f32, 1.7f32, 0.8f32, 1.1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if (pick < 0.96f32) && (s_.Slope > 0.15f32) {
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 1.8f32, 1.2f32, 0.7f32, 1.3f32, &(Arr::<Str>::of([s!("n_agave")])), 0.4f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if s_.Slope < 0.28f32 {
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(h, 12u32) < 0.65f32 { s!("n_scene_glade") } else { s!("n_scene_dry") }), x, z, (NaturePlacement::R(h, 13u32) * 6.2831855f32), (0.9f32 + (0.25f32 * NaturePlacement::R(h, 14u32))), 0.9f32, 0.03f32, true, (-0.25f32), 0.35f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
}
/// NaturePlacement.cs:477
pub unsafe fn Outcrop(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, big: &Arr<Str>, small: &Arr<Str>, shade: bool, down: f32) {
NaturePlacement_Build::Note(this, &(if shade { s!("rochers_moussus") } else { s!("rochers") }), x, z);
let mut size: f32 = m::expf((0.05f32 + (0.34f32 * NaturePlacement::Gauss(h, 20u32))));
size = (m::clampf(size, 0.5f32, 2.1f32) * (if s_.Slope > 0.4f32 { 1.15f32 } else { 1f32 }));
let mut first: Str = (if NaturePlacement::R(h, 21u32) < 0.16f32 { (if shade { s!("n_rocks_moss_a") } else { s!("n_rocks_a") }) } else { (if NaturePlacement::R(h, 21u32) < 0.27f32 { (if shade { s!("n_slabs_moss") } else { s!("n_slabs") }) } else { (*(*big).at((m::f32_i32((NaturePlacement::R(h, 22u32) * (((*big).Length()) as f32))) % (*big).Length()))).clone() }) });
if first.Length() > 8i32 {
size = m::clampf(size, 0.6f32, 1.15f32);
}
if !NaturePlacement_Build::Lay(this, &first, x, z, (NaturePlacement::R(h, 23u32) * 6.2831855f32), size, 0.55f32, 0.2f32, true, (-0.25f32), 1.15f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
return;
}
let __t1 = m::sincosf(down); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

if NaturePlacement::R(h, 24u32) < 0.55f32 {
let mut a: f32 = (down + (1.6f32 * NaturePlacement::Gauss(h, 25u32)));
let mut d: f32 = ((0.9f32 * size) + 0.5f32);
NaturePlacement_Build::Lay(this, &((*(*big).at((m::f32_i32((NaturePlacement::R(h, 27u32) * (((*big).Length()) as f32))) % (*big).Length()))).clone()), (x + ((d * m::cosf(a)) as f64)), (z + ((d * m::sinf(a)) as f64)), (NaturePlacement::R(h, 28u32) * 6.2831855f32), (size * (0.4f32 + (0.3f32 * NaturePlacement::R(h, 29u32)))), 0.6f32, 0.22f32, true, (-0.25f32), 1.15f32, 0.55f32, zero::<Nullable<Color>>(), 0f32);
}
let mut n: i32 = (1i32 + m::f32_i32((NaturePlacement::R(h, 30u32) * (if s_.Slope > 0.3f32 { 6f32 } else { 3.4f32 }))));
let mut run: f32 = (1.4f32 + (3.6f32 * m::minf((s_.Slope), 0.8f32)));
NaturePlacement_Build::Some(this, h, 5i32, n, (x + (((cs * run) * 0.8f32) as f64)), (z + (((sn * run) * 0.8f32) as f64)), down, (run * 0.7f32), 0.9f32, 0.25f32, 0.65f32, small, 0.8f32, 0.2f32, true, (-0.25f32), 1.1f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 31u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 6i32, (1i32 + m::f32_i32((NaturePlacement::R(h, 32u32) * 2f32))), (x + ((cs * run) as f64)), (z + ((sn * run) as f64)), down, (run * 0.6f32), 1f32, 0.7f32, 1.1f32, &(Arr::<Str>::of([(if shade { s!("n_stones_moss") } else { s!("n_stones") })])), 1f32, 0f32, false, (-0.25f32), 0.8f32, zero::<Nullable<Color>>());
}
if shade {
NaturePlacement_Build::Some(this, h, 7i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 33u32) * 3f32))), x, z, (down + 1.57f32), ((1.1f32 * size) + 0.4f32), ((0.8f32 * size) + 0.3f32), 0.6f32, 1f32, &(*NaturePlacement_Build_Ferns.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 34u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 8i32, 2i32, x, z, down, size, size, 0.6f32, 1.1f32, &(*NaturePlacement_Build_Moss.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
} else if s_.H < (0.5f32 * (*this._snow.p())) {
NaturePlacement_Build::Some(this, h, 7i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 33u32) * 4f32))), x, z, (down + 1.57f32), ((1.1f32 * size) + 0.4f32), ((0.8f32 * size) + 0.3f32), 0.7f32, 1.1f32, &(if NaturePlacement::R(h, 35u32) < 0.2f32 { Arr::<Str>::of([s!("n_agave"), s!("n_grass_b")]) } else { (*NaturePlacement_Build_GrassB.p()).clone() }), 0.5f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
}
/// NaturePlacement.cs:504
#[inline]
pub unsafe fn Ledge(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, down: f32) {
let mut cols: bool = (s_.Slope > 0.55f32);
NaturePlacement_Build::Note(this, &(if cols { s!("basalte") } else { s!("dalles") }), x, z);
if !NaturePlacement_Build::Lay(this, &(if cols { (if NaturePlacement::R(h, 21u32) < 0.5f32 { s!("n_basalt_a") } else { s!("n_basalt_b") }) } else { s!("n_slabs") }), x, z, ((down - 1.5707964f32) + (0.25f32 * NaturePlacement::Gauss(h, 22u32))), ((if cols { 0.95f32 } else { 0.75f32 }) + (0.55f32 * NaturePlacement::R(h, 23u32))), (if cols { 0.3f32 } else { 0.7f32 }), (if cols { 0.32f32 } else { 0.15f32 }), true, (-0.25f32), 1.2f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
return;
}
let __t1 = m::sincosf(down); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

NaturePlacement_Build::Some(this, h, 3i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 24u32) * 4f32))), (x + ((cs * 3.2f32) as f64)), (z + ((sn * 3.2f32) as f64)), down, 1.6f32, 1.5f32, 0.3f32, 0.7f32, &(*NaturePlacement_Build_RockSmall.p()), 0.8f32, 0.2f32, true, (-0.25f32), 1.1f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 4i32, 2i32, (x + ((cs * 3.4f32) as f64)), (z + ((sn * 3.4f32) as f64)), down, 1.4f32, 1.5f32, 0.7f32, 1.1f32, &(Arr::<Str>::of([s!("n_stones")])), 1f32, 0f32, false, (-0.25f32), 0.8f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:515
pub unsafe fn NurseLog(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, contour: f32, down: f32) {
let mut a: f32 = (if (s_.Slope > 0.15f32) && (NaturePlacement::R(h, 20u32) < 0.6f32) { (down + (0.5f32 * (NaturePlacement::R(h, 21u32) - 0.5f32))) } else { (NaturePlacement::R(h, 21u32) * 6.2831855f32) });
let mut size: f32 = (0.8f32 + (0.55f32 * NaturePlacement::R(h, 22u32)));
if !NaturePlacement_Build::Lay(this, &s!("n_log"), x, z, a, size, 1f32, 0.12f32, true, (-0.25f32), 0.6f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
return;
}
NaturePlacement_Build::Note(this, &s!("tronc"), x, z);
let __t1 = m::sincosf(a); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

{
let mut i: i32 = 0i32;
'l2: while i < (3i32 + m::f32_i32((NaturePlacement::R(h, 23u32) * 4f32))) {
{
let mut q: u32 = NaturePlacement::Mix(h, (60i32 + i));
let mut u: f32 = (((NaturePlacement::R(q, 1u32) - 0.5f32) * 4.6f32) * size);
let mut v: f32 = (((if NaturePlacement::R(q, 2u32) < 0.5f32 { (-1f32) } else { 1f32 }) * (0.5f32 + (0.7f32 * NaturePlacement::R(q, 3u32)))) * size);
let mut what: Str = (if NaturePlacement::R(q, 4u32) < 0.68f32 { (*(*NaturePlacement_Build_Ferns.p()).at((m::f32_i32((NaturePlacement::R(q, 5u32) * 4f32)) % 4i32))).clone() } else { (if NaturePlacement::R(q, 4u32) < 0.84f32 { s!("n_mushrooms") } else { s!("n_moss") }) });
NaturePlacement_Build::Lay(this, &what, ((x + ((cs * u) as f64)) - ((sn * v) as f64)), ((z + ((sn * u) as f64)) + ((cs * v) as f64)), (NaturePlacement::R(q, 6u32) * 6.2831855f32), (0.55f32 + (0.5f32 * NaturePlacement::R(q, 7u32))), (if ((what.at(2i32)) as i32) == 102i32 { 0.3f32 } else { 1f32 }), 0.02f32, false, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
i += 1;
}
}
if NaturePlacement::R(h, 24u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 4i32, (1i32 + m::f32_i32((NaturePlacement::R(h, 25u32) * 2f32))), x, z, a, 2.6f32, 1.6f32, 0.4f32, 0.8f32, &(*NaturePlacement_Build_MossSmall.p()), 0.6f32, 0.2f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
NaturePlacement_Build::Some(this, h, 5i32, 2i32, x, z, a, 2f32, 1.2f32, 0.9f32, 1.4f32, &(*NaturePlacement_Build_Litter.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:534
#[inline]
pub unsafe fn Grove(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, dir: f32, tall: &Arr<Str>, n: i32, spread: f32, s0: f32, s1: f32, foot: &Arr<Str>) {
if NaturePlacement_Build::Some(this, h, 1i32, n, x, z, dir, spread, (spread * 0.7f32), s0, s1, tall, 0.12f32, 0.02f32, false, (-0.25f32), 0.6f32, zero::<Nullable<Color>>()) == 0i32 {
return;
}
NaturePlacement_Build::Some(this, h, 2i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 40u32) * 3f32))), x, z, dir, (spread * 1.3f32), spread, 0.55f32, 0.95f32, foot, (if (*foot) == (*NaturePlacement_Build_Litter.p()) { 1f32 } else { 0.3f32 }), 0.02f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:542
pub unsafe fn Water(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, dry: f32, contour: f32, down: f32) {
let mut rich: f32 = NaturePlacement_Build::Slow(x, z, 27f64, 31f64, 7f64);
let mut alt: f32 = (s_.H / m::maxf(1f32, (*this._snow.p())));
let mut pick: f32 = NaturePlacement::R(h, 9u32);
if (NaturePlacement::R(h, 4u32) > (0.22f32 + (0.78f32 * NaturePlacement::Smooth(0.36f32, 0.6f32, rich)))) || (alt > 0.6f32) {
return;
}
let mut calm: bool = (s_.Flow < 0.02f32);
(*(*this.Sq.p()).Groups.p()) += 1;
if dry < (-0.2f32) {
if (((calm && (dry > (-1.6f32))) && (dry < (-0.35f32))) && (s_.Flow < 0.004f32)) && (alt < 0.3f32) {
{
let mut i: i32 = 0i32;
'l1: while i < (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))) {
'c1: {
let mut q: u32 = NaturePlacement::Mix(h, (30i32 + i));
let mut px: f64 = (x + (1.8f64 * (NaturePlacement::Gauss(q, 1u32) as f64)));
let mut pz: f64 = (z + (1.8f64 * (NaturePlacement::Gauss(q, 3u32) as f64)));
let mut wl: f32 = NaturePlacement_Build::At(this, &(*this._wl.p()), px, pz);
let mut y: f32 = NaturePlacement_Build::At(this, &(*this._h.p()), px, pz);
if (wl.is_nan() || wl.is_infinite()) || ((wl - y) < 0.3f32) {
break 'c1;
}
NaturePlacement_Build::Lay(this, &s!("n_lilies"), px, pz, (NaturePlacement::R(q, 5u32) * 6.2831855f32), (0.7f32 + (0.5f32 * NaturePlacement::R(q, 6u32))), 0f32, 0f32, false, 2.5f32, 0.9f32, 0.75f32, zero::<Nullable<Color>>(), ((wl - y) + 0.02f32));
}
i += 1;
}
}
}
return;
}
if (calm && (dry < 0.55f32)) && (alt < 0.35f32) {
NaturePlacement_Build::Note(this, &s!("roseaux"), x, z);
let mut of: Arr<Str> = (if pick < 0.45f32 { Arr::<Str>::of([s!("n_reeds_patch"), s!("n_reeds")]) } else { (if pick < 0.75f32 { Arr::<Str>::of([s!("n_papyrus")]) } else { Arr::<Str>::of([s!("n_taro"), s!("n_papyrus")]) }) });
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 5f32))), x, z, contour, 2.8f32, 0.6f32, 0.75f32, 1.15f32, &of, 0.1f32, 0.03f32, false, 0.45f32, 0.9f32, zero::<Nullable<Color>>());
return;
}
if pick < 0.42f32 {
NaturePlacement_Build::Note(this, &s!("ruisseau"), x, z);
if (((pick < 0.12f32) && (!calm)) && (alt < 0.45f32)) && (s_.Slope < 0.5f32) {
NaturePlacement_Build::Lay(this, &s!("n_rocks_moss_b"), x, z, (contour + (0.4f32 * NaturePlacement::Gauss(h, 14u32))), (0.75f32 + (0.4f32 * NaturePlacement::R(h, 12u32))), 0.7f32, 0.22f32, true, 0.5f32, 0.7f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
return;
}
if (pick < 0.16f32) && (s_.Slope < 0.3f32) {
NaturePlacement_Build::Lay(this, &s!("n_scene_brook"), x, z, contour, (0.85f32 + (0.3f32 * NaturePlacement::R(h, 12u32))), 0.9f32, 0.05f32, true, 0.2f32, 0.4f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
return;
}
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 2.2f32, 0.9f32, 0.35f32, 1.1f32, &(if alt < 0.45f32 { (*NaturePlacement_Build_MossRocks.p()).clone() } else { (*NaturePlacement_Build_Rocks.p()).clone() }), 0.5f32, 0.28f32, true, 0.5f32, 1.1f32, zero::<Nullable<Color>>());
if alt < 0.45f32 {
NaturePlacement_Build::Some(this, h, 2i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 11u32) * 3f32))), x, z, contour, 2f32, 1f32, 0.6f32, 1.05f32, &(*NaturePlacement_Build_Ferns.p()), 0.4f32, 0.04f32, false, (-0.25f32), 1.1f32, zero::<Nullable<Color>>());
}
} else if (pick < 0.8f32) && (alt < 0.35f32) {
NaturePlacement_Build::Note(this, &s!("berge"), x, z);
let mut kind: f32 = NaturePlacement_Build::Slow(x, z, 40f64, 11f64, 19f64);
let mut of: Arr<Str> = (if kind < 0.42f32 { Arr::<Str>::of([s!("n_taro"), s!("n_fern_b")]) } else { (if kind < 0.5f32 { Arr::<Str>::of([s!("n_strelitzia"), s!("n_heliconia")]) } else { (if kind < 0.58f32 { Arr::<Str>::of([s!("n_fern_b"), s!("n_fern_a"), s!("n_treefern")]) } else { Arr::<Str>::of([s!("n_monstera"), s!("n_palm_s"), s!("n_taro")]) }) }) });
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 5f32))), x, z, contour, 2.8f32, 0.9f32, 0.7f32, 1.2f32, &of, 0.25f32, 0.04f32, false, (-0.25f32), 1f32, zero::<Nullable<Color>>());
if NaturePlacement::R(h, 11u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 2f32, 0.8f32, 0.4f32, 0.8f32, &(*NaturePlacement_Build_MossSmall.p()), 0.5f32, 0.25f32, true, 0.3f32, 1.1f32, zero::<Nullable<Color>>());
}
} else if (pick < 0.9f32) && (alt < 0.5f32) {
NaturePlacement_Build::Lay(this, &s!("n_log"), x, z, (down + (0.9f32 * (NaturePlacement::R(h, 12u32) - 0.5f32))), (0.7f32 + (0.4f32 * NaturePlacement::R(h, 13u32))), 1f32, 0.15f32, true, 0.4f32, 0.6f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
} else {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 2.4f32, 0.9f32, 0.7f32, 1.1f32, &(*NaturePlacement_Build_GrassB.p()), 0.4f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
}
/// NaturePlacement.cs:592
pub unsafe fn Shore(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, s_: NaturePlacement_Spot, draw: f32, contour: f32, down: f32) {
let mut pick: f32 = NaturePlacement::R(h, 9u32);
let mut rich: f32 = NaturePlacement_Build::Slow(x, z, 38f64, 5f64, 13f64);
let mut sandy: bool = (s_.Slope < 0.3f32);
(*(*this.Sq.p()).Groups.p()) += 1;
if s_.H < (-0.55f32) {
if ((s_.H < (-3.6f32)) || (draw > 0.45f32)) || (rich < 0.42f32) {
return;
}
if pick < 0.55f32 {
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 2.2f32, 1.4f32, 0.6f32, 1.3f32, &(*NaturePlacement_Build_Coral.p()), 0.7f32, 0.05f32, false, 6f32, 0.9f32, zero::<Nullable<Color>>());
} else {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 1.8f32, 1.2f32, 0.6f32, 1.1f32, &(Arr::<Str>::of([s!("n_kelp")])), 0.3f32, 0.02f32, false, 6f32, 0.9f32, zero::<Nullable<Color>>());
}
if NaturePlacement::R(h, 11u32) < 0.5f32 {
NaturePlacement_Build::Some(this, h, 2i32, 2i32, x, z, contour, 1.8f32, 1.4f32, 0.5f32, 1f32, &(*NaturePlacement_Build_Sea.p()), 0.7f32, 0.25f32, true, 6f32, 0.9f32, zero::<Nullable<Color>>());
}
return;
}
let mut forest: f32 = (if (*VegetationPlacement_RealForests.p()) { VegetationPlacement::ForestReal(x, z, 4f32) } else { VegetationPlacement::ForestMask(x, z) });
if s_.H < ((0.45f32 * (*this._sand.p())) + 0.05f32) {
if ((s_.Slope < 0.045f32) && (forest > 0.55f32)) && (NaturePlacement_Build::Slow(x, z, 160f64, 71f64, 37f64) > 0.6f32) {
if (draw > 0.6f32) || (s_.H > 0.12f32) {
return;
}
NaturePlacement_Build::Note(this, &s!("mangrove"), x, z);
let __t1 = m::sincosf(contour); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

{
let mut i: i32 = 0i32;
'l2: while i < (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 5f32))) {
{
let mut q: u32 = NaturePlacement::Mix(h, (80i32 + i));
let mut u: f32 = (6.5f32 * NaturePlacement::Gauss(q, 1u32));
let mut v: f32 = (2.6f32 * NaturePlacement::Gauss(q, 3u32));
let mut px: f64 = ((x + ((cs * u) as f64)) - ((sn * v) as f64));
let mut pz: f64 = ((z + ((sn * u) as f64)) + ((cs * v) as f64));
if { let __m3 = NaturePlacement_Build::At(this, &(*this._h.p()), px, pz); ((__m3 < 0.1f32) && (__m3 > (-0.9f32))) } {
NaturePlacement_Build::Lay(this, &s!("n_mangrove"), px, pz, (NaturePlacement::R(q, 5u32) * 6.2831855f32), (0.55f32 + (0.5f32 * NaturePlacement::R(q, 6u32))), 0f32, 0.03f32, true, 1f32, 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
}
i += 1;
}
}
return;
}
if (if sandy { ((draw > 0.14f32) || (rich < 0.5f32)) } else { (draw > 0.7f32) }) {
return;
}
NaturePlacement_Build::Note(this, &s!("rochers_mer"), x, z);
if (!sandy) && (pick < 0.35f32) {
NaturePlacement_Build::Lay(this, &s!("n_sea_group"), x, z, (NaturePlacement::R(h, 12u32) * 6.2831855f32), (0.7f32 + (0.6f32 * NaturePlacement::R(h, 13u32))), 0.6f32, 0.2f32, true, 1.4f32, 1.1f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 2.6f32, 1.3f32, 0.45f32, 1.2f32, &(*NaturePlacement_Build_Sea.p()), 0.6f32, 0.25f32, true, 1.4f32, 1.1f32, zero::<Nullable<Color>>());
return;
}
if (s_.H < (1.25f32 * (*this._sand.p()))) && sandy {
if draw > (0.1f32 + (0.5f32 * NaturePlacement::Smooth(0.42f32, 0.64f32, rich))) {
return;
}
NaturePlacement_Build::Note(this, &s!("laisse"), x, z);
if pick < 0.5f32 {
if !NaturePlacement_Build::Lay(this, &((*(*NaturePlacement_Build_Drift.p()).at((m::f32_i32((NaturePlacement::R(h, 12u32) * 3f32)) % 3i32))).clone()), x, z, (contour + (0.5f32 * NaturePlacement::Gauss(h, 13u32))), (0.6f32 + (0.6f32 * NaturePlacement::R(h, 15u32))), 1f32, 0.1f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
return;
}
if NaturePlacement::R(h, 16u32) < 0.6f32 {
NaturePlacement_Build::Some(this, h, 1i32, 2i32, x, z, contour, 2.2f32, 0.5f32, 0.6f32, 1f32, &(Arr::<Str>::of([s!("n_shells"), s!("n_drift_b"), s!("n_shells")])), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
} else if pick < 0.68f32 {
NaturePlacement_Build::Some(this, h, 1i32, (1i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 2f32))), x, z, contour, 1.8f32, 0.5f32, 0.7f32, 1.1f32, &(Arr::<Str>::of([s!("n_shells")])), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.8f32 {
NaturePlacement_Build::Some(this, h, 1i32, 1i32, x, z, contour, 1.5f32, 0.6f32, 0.8f32, 1f32, &(Arr::<Str>::of([s!("n_coconuts")])), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.86f32 {
NaturePlacement_Build::Lay(this, &s!("n_scene_beach"), x, z, (contour + (if NaturePlacement::R(h, 12u32) < 0.5f32 { 0f32 } else { 3.1415927f32 })), (0.9f32 + (0.2f32 * NaturePlacement::R(h, 13u32))), 0.9f32, 0.03f32, true, (-0.25f32), 0.3f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
} else if pick < 0.9f32 {
let mut what: Str = (if NaturePlacement::R(h, 12u32) < 0.3f32 { s!("s_barrel_dark") } else { (if NaturePlacement::R(h, 12u32) < 0.5f32 { s!("s_crate_small") } else { (if NaturePlacement::R(h, 12u32) < 0.75f32 { s!("h_buoys") } else { s!("h_net_pile") }) }) });
NaturePlacement_Build::Lay(this, &what, x, z, (NaturePlacement::R(h, 13u32) * 6.2831855f32), 0.95f32, 1f32, (if ((what.at(0i32)) as i32) == 115i32 { 0.3f32 } else { 0.02f32 }), true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
} else {
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 2.4f32, 0.7f32, 0.5f32, 0.9f32, &(*NaturePlacement_Build_Sea.p()), 0.6f32, 0.35f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
return;
}
if draw > (0.16f32 + (0.55f32 * NaturePlacement::Smooth(0.4f32, 0.62f32, rich))) {
return;
}
if !sandy {
NaturePlacement_Build::Outcrop(this, h, x, z, s_, &(*NaturePlacement_Build_Rocks.p()), &(*NaturePlacement_Build_RockSmall.p()), false, down);
return;
}
if pick < 0.3f32 {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 4f32))), x, z, contour, 3f32, 0.9f32, 0.8f32, 1.5f32, &(*NaturePlacement_Build_Ivy.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.52f32 {
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 2.2f32, 0.9f32, 0.6f32, 1.1f32, &(*NaturePlacement_Build_Shrubs.p()), 0.15f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, x, z, contour, 2.6f32, 1.1f32, 0.7f32, 1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.7f32 {
NaturePlacement_Build::Some(this, h, 1i32, (3i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 5f32))), x, z, contour, 2.8f32, 1f32, 0.7f32, 1.1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if pick < 0.8f32 {
NaturePlacement_Build::Some(this, h, 1i32, (2i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 2f32))), x, z, contour, 1.8f32, 0.9f32, 0.6f32, 1.1f32, &(Arr::<Str>::of([s!("n_agave")])), 0.4f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if (pick < 0.9f32) && (draw < 0.35f32) {
NaturePlacement_Build::Note(this, &s!("cocotiers"), x, z);
let mut n: i32 = (1i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 2.3f32)));
{
let mut i: i32 = 0i32;
'l4: while i < n {
{
let mut q: u32 = NaturePlacement::Mix(h, (70i32 + i));
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(q, 1u32) < 0.7f32 { s!("n_palm_a") } else { s!("n_palm_b") }), (x + (2.4f64 * (NaturePlacement::Gauss(q, 2u32) as f64))), (z + (1.8f64 * (NaturePlacement::Gauss(q, 4u32) as f64))), (down + (0.7f32 * NaturePlacement::Gauss(q, 6u32))), (0.75f32 + (0.35f32 * NaturePlacement::R(q, 8u32))), 0.2f32, 0.01f32, true, (-0.25f32), 0.4f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
i += 1;
}
}
NaturePlacement_Build::Lay(this, &s!("n_coconuts"), (x + 0.8f64), (z + 0.6f64), (NaturePlacement::R(h, 12u32) * 6.2831855f32), 0.9f32, 1f32, 0f32, false, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
} else {
NaturePlacement_Build::Some(this, h, 1i32, (1i32 + m::f32_i32((NaturePlacement::R(h, 10u32) * 3f32))), x, z, contour, 2f32, 1.2f32, 0.4f32, 1f32, &(*NaturePlacement_Build_Rocks.p()), 0.6f32, 0.25f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
}
/// NaturePlacement.cs:683
pub unsafe fn Hero(this: &NaturePlacement_Build) {
if NaturePlacement::HeroDraw((*(*this.Sq.p()).Ix.p()), (*(*this.Sq.p()).Iz.p())) >= 0.11f32 {
return;
}
let mut h: u32 = NaturePlacement::Hash((*(*this.Sq.p()).Ix.p()), (*(*this.Sq.p()).Iz.p()), 20049u32);
{
let mut t: i32 = 0i32;
'l1: while t < 6i32 {
'c1: {
let mut x: f64 = ((*this._x0.p()) + ((0.12f64 + (0.76f64 * (NaturePlacement::R(h, (10u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut z: f64 = ((*this._z0.p()) + ((0.12f64 + (0.76f64 * (NaturePlacement::R(h, (11u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut s_: NaturePlacement_Spot = NaturePlacement_Build::Look(this, x, z);
let mut alt: f32 = (s_.H / m::maxf(1f32, (*this._snow.p())));
if (((((!(s_.Ok)) || (s_.Slope > 0.42f32)) || (s_.H < (((*this._sand.p()) * 1.5f32) + 1.5f32))) || (s_.Wet > 0.1f32)) || (!((s_.Water) == f32::NEG_INFINITY))) || (alt > 0.7f32) {
break 'c1;
}
if PlaceGrounds::get_Any() && (PlaceGrounds::Distance(x, z) < 14f64) {
break 'c1;
}
let mut forest: f32 = (if (*VegetationPlacement_RealForests.p()) { VegetationPlacement::ForestReal(x, z, s_.H) } else { VegetationPlacement::ForestMask(x, z) });
let mut woods: bool = (forest > 0.5f32);
let mut pick: f32 = NaturePlacement::R(h, 30u32);
let mut what: Str = (if alt > 0.42f32 { s!("n_dead_tree") } else { (if woods { (if pick < 0.75f32 { s!("n_tree_old") } else { s!("n_dead_tree") }) } else { (if pick < 0.36f32 { s!("n_tree_flame") } else { (if pick < 0.62f32 { s!("n_tree_old") } else { (if pick < 0.8f32 { s!("n_tree_square") } else { (if pick < 0.9f32 { s!("n_tree_frangipani") } else { s!("n_dead_tree") }) }) }) }) }) });
let mut size: f32 = (if what == s!("n_tree_old") { (0.85f32 + (0.4f32 * NaturePlacement::R(h, 31u32))) } else { (0.85f32 + (0.3f32 * NaturePlacement::R(h, 31u32))) });
if !NaturePlacement_Build::Lay(this, &what, x, z, (NaturePlacement::R(h, 32u32) * 6.2831855f32), size, 0.1f32, 0.01f32, true, (-0.25f32), 0.45f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
break 'c1;
}
NaturePlacement_Build::Note(this, &(if what == s!("n_dead_tree") { s!("arbre_mort") } else { (if woods { s!("grand_arbre") } else { s!("arbre_seul") }) }), x, z);
(*this._taken.p()).Add((x, z, 1.6f32));
if ((what == s!("n_tree_old")) && woods) && (alt < 0.33f32) {
{
let mut i: i32 = 0i32;
'l2: while i < (1i32 + m::f32_i32((NaturePlacement::R(h, 33u32) * 3f32))) {
{
let mut a: f32 = (NaturePlacement::R(h, (34u32 + (i as u32))) * 6.2831855f32);
let mut d: f32 = ((2.2f32 + (1.6f32 * NaturePlacement::R(h, (38u32 + (i as u32))))) * size);
NaturePlacement_Build::Lay(this, &s!("n_lianas"), (x + ((d as f64) * m::cos((a as f64)))), (z + ((d as f64) * m::sin((a as f64)))), (a + 1.5707964f32), (0.8f32 + (0.3f32 * NaturePlacement::R(h, (42u32 + (i as u32))))), 0f32, 0f32, false, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), ((5.9f32 + (0.15f32 * d)) * size));
}
i += 1;
}
}
}
if what == s!("n_dead_tree") {
NaturePlacement_Build::Some(this, h, 1i32, 3i32, x, z, 0f32, 2.2f32, 1.8f32, 0.5f32, 1f32, &(*NaturePlacement_Build_Rocks.p()), 0.6f32, 0.22f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else if woods {
NaturePlacement_Build::Some(this, h, 1i32, 7i32, x, z, 0f32, 3.2f32, 2.6f32, 0.7f32, 1.2f32, &(*NaturePlacement_Build_Ferns.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, x, z, 0f32, 3f32, 2.6f32, 1f32, 1.6f32, &(*NaturePlacement_Build_Litter.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 3i32, 2i32, x, z, 0f32, 2.6f32, 2.4f32, 0.6f32, 1.1f32, &(*NaturePlacement_Build_MossRocks.p()), 0.6f32, 0.2f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else {
NaturePlacement_Build::Some(this, h, 1i32, 6i32, x, z, 0f32, 3.2f32, 2.8f32, 0.8f32, 1.2f32, &(*NaturePlacement_Build_Grass.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, x, z, 0f32, 3.4f32, 2.8f32, 0.8f32, 1.1f32, &(*NaturePlacement_Build_Flowers.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
return;
}
t += 1;
}
}
}
/// NaturePlacement.cs:718
pub unsafe fn Site(this: &NaturePlacement_Build) {
let mut x: f64 = zero::<f64>();
let mut z: f64 = zero::<f64>();
let mut h: u32 = zero::<u32>();
if !NaturePlacement::SiteOf((*(*this.Sq.p()).Ix.p()), (*(*this.Sq.p()).Iz.p()), (&raw const x).cast_mut(), (&raw const z).cast_mut(), (&raw const h).cast_mut()) {
return;
}
let mut bx: f64 = 0f64;
let mut bz: f64 = 0f64;
let mut best: f32 = 1f32;
let mut bs: NaturePlacement_Spot = zero::<NaturePlacement_Spot>();
{
let mut t: i32 = 0i32;
'l1: while t < 14i32 {
'c1: {
let mut px: f64 = ((*this._x0.p()) + ((0.16f64 + (0.68f64 * (NaturePlacement::R(h, (40u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut pz: f64 = ((*this._z0.p()) + ((0.16f64 + (0.68f64 * (NaturePlacement::R(h, (41u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut s_: NaturePlacement_Spot = NaturePlacement_Build::Look(this, px, pz);
if ((((!(s_.Ok)) || (s_.H < (((*this._sand.p()) * 1.5f32) + 0.8f32))) || (s_.Wet > 0.1f32)) || (!((s_.Water) == f32::NEG_INFINITY))) || (s_.H > (0.62f32 * (*this._snow.p()))) {
break 'c1;
}
if PlaceGrounds::get_Any() && (PlaceGrounds::Distance(px, pz) < 45f64) {
break 'c1;
}
let mut worst: f32 = s_.Slope;
{
let mut a: i32 = 0i32;
'l2: while a < 6i32 {
{
let __t3 = m::sincos((((a as f64) * 3.141592653589793f64) / 3f64)); let mut sn: f64 = __t3.0;
let mut cs: f64 = __t3.1;

worst = m::maxf(worst, ((NaturePlacement_Build::Look(this, (px + (5f64 * cs)), (pz + (5f64 * sn)))).Slope));
}
a += 1;
}
}
if worst < best {
best = worst;
bx = px;
bz = pz;
bs = s_;
}
}
t += 1;
}
}
if best > 0.26f32 {
return;
}
let mut forest: f32 = (if (*VegetationPlacement_RealForests.p()) { VegetationPlacement::ForestReal(bx, bz, bs.H) } else { VegetationPlacement::ForestMask(bx, bz) });
let mut rot: f32 = (NaturePlacement::R(h, 80u32) * 6.2831855f32);
let mut pick: f32 = NaturePlacement::R(h, 81u32);
let mut alt: f32 = (bs.H / m::maxf(1f32, (*this._snow.p())));
(*(*this.Sq.p()).Groups.p()) += 1;
if alt > 0.36f32 {
NaturePlacement_Build::Note(this, &s!("cairn"), bx, bz);
if pick < 0.55f32 {
NaturePlacement_Build::Lay(this, &s!("g_cairn"), bx, bz, rot, (1.1f32 + (0.5f32 * NaturePlacement::R(h, 82u32))), 0.2f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Some(this, h, 1i32, 3i32, bx, bz, rot, 2f32, 1.6f32, 0.4f32, 0.8f32, &(*NaturePlacement_Build_Rocks.p()), 0.6f32, 0.2f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
} else {
NaturePlacement_Build::Lay(this, &s!("g_sight"), bx, bz, rot, 1.2f32, 0f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("g_sight_low"), (bx + (3.1f64 * m::cos((rot as f64)))), (bz + (3.1f64 * m::sin((rot as f64)))), (rot + 0.2f32), 1.1f32, 0f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
return;
}
if (pick < 0.62f32) && NaturePlacement_Build::Noted(this, &s!("ruine"), bx, bz) {
NaturePlacement_Build::Ruin(this, h, bx, bz, rot, forest);
return;
}
if (pick < 0.8f32) && NaturePlacement_Build::Noted(this, &s!("camp"), bx, bz) {
NaturePlacement_Build::OldCamp(this, h, bx, bz, rot, (forest > 0.5f32));
return;
}
if pick < 0.9f32 {
NaturePlacement_Build::Note(this, &s!("stele"), bx, bz);
NaturePlacement_Build::Lay(this, &s!("ru_stele"), bx, bz, rot, 1.2f32, 0f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("g_shells"), (bx + (1.3f64 * m::cos(((rot as f64) - 1.4f64)))), (bz + (1.3f64 * m::sin(((rot as f64) - 1.4f64)))), rot, 1f32, 1f32, 0f32, false, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("g_knots"), (bx + (2f64 * m::cos(((rot as f64) + 1.9f64)))), (bz + (2f64 * m::sin(((rot as f64) + 1.9f64)))), (rot + 0.4f32), 1f32, 0f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Some(this, h, 1i32, 5i32, bx, bz, rot, 3f32, 2.4f32, 0.7f32, 1.1f32, &(if forest > 0.5f32 { (*NaturePlacement_Build_Ferns.p()).clone() } else { (*NaturePlacement_Build_Grass.p()).clone() }), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
return;
}
NaturePlacement_Build::Lay(this, &s!("g_boundary"), bx, bz, rot, 1.15f32, 0f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
if NaturePlacement::R(h, 83u32) < 0.6f32 {
NaturePlacement_Build::Lay(this, &s!("g_placard"), (bx + (2.4f64 * m::cos(((rot as f64) + 0.7f64)))), (bz + (2.4f64 * m::sin(((rot as f64) + 0.7f64)))), (rot + 0.3f32), 1f32, 0f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Some(this, h, 1i32, 4i32, bx, bz, rot, 2.4f32, 2f32, 0.8f32, 1.1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:765
pub unsafe fn Coast(this: &NaturePlacement_Build) {
if (!NaturePlacement::CoastDraw((*(*this.Sq.p()).Ix.p()), (*(*this.Sq.p()).Iz.p()))) || ((*(*this.Sq.p()).Groups.p()) > 0i32) {
return;
}
let mut h: u32 = NaturePlacement::Hash((*(*this.Sq.p()).Ix.p()), (*(*this.Sq.p()).Iz.p()), 49317u32);
let mut pick: f32 = NaturePlacement::R(h, 1u32);
let __t1 = (if pick < 0.3f32 { (s!("epave"), 0.7f32, 2.6f32, 0.2f32) } else { (if pick < 0.54f32 { (s!("batterie"), 1.8f32, 18f32, 0.3f32) } else { (if pick < 0.76f32 { (s!("arche"), (-0.35f32), 0.9f32, 0.34f32) } else { (s!("halte"), 0.8f32, 3f32, 0.2f32) }) }) }); let mut what: Str = __t1.0.clone();
let mut low: f32 = __t1.1;
let mut high: f32 = __t1.2;
let mut steep: f32 = __t1.3;

let mut bx: f64 = 0f64;
let mut bz: f64 = 0f64;
let mut best: f32 = steep;
{
let mut t: i32 = 0i32;
'l2: while t < 40i32 {
'c2: {
let mut px: f64 = ((*this._x0.p()) + ((0.06f64 + (0.88f64 * (NaturePlacement::R(h, (40u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut pz: f64 = ((*this._z0.p()) + ((0.06f64 + (0.88f64 * (NaturePlacement::R(h, (41u32 + ((t as u32) * 2u32))) as f64))) * 64f64));
let mut s_: NaturePlacement_Spot = NaturePlacement_Build::Look(this, px, pz);
if ((((!(s_.Ok)) || (s_.H < low)) || (s_.H > high)) || (!((s_.Water) == f32::NEG_INFINITY))) || (!((s_.Bank) == f32::NEG_INFINITY)) {
break 'c2;
}
if PlaceGrounds::get_Any() && (PlaceGrounds::Distance(px, pz) < 60f64) {
break 'c2;
}
let mut sea: (f32, f32) = zero::<(f32, f32)>();
if { let __m3 = NaturePlacement_Build::ToSea(this, px, pz); (!(__m3.has && { sea = __m3.v; true })) } || ((what == s!("arche")) && (sea.1 > 14f32)) {
break 'c2;
}
let mut worst: f32 = s_.Slope;
{
let mut a: i32 = 0i32;
'l4: while a < 6i32 {
{
let __t5 = m::sincos((((a as f64) * 3.141592653589793f64) / 3f64)); let mut sn: f64 = __t5.0;
let mut cs: f64 = __t5.1;

worst = m::maxf(worst, ((NaturePlacement_Build::Look(this, (px + (4f64 * cs)), (pz + (4f64 * sn)))).Slope));
}
a += 1;
}
}
if worst < best {
best = worst;
bx = px;
bz = pz;
}
}
t += 1;
}
}
if (bx == 0f64) && (bz == 0f64) {
return;
}
let mut to: f32 = { let __c6 = { let __q7 = NaturePlacement_Build::ToSea(this, bx, bz); if __q7.has { Nullable::some(__q7.v.0) } else { zero::<Nullable<f32>>() } }; if __c6.has { __c6.v } else { 0f32 } };
(*this._tone.p()) = 1.15f32;
(*(*this.Sq.p()).Groups.p()) += 1;
NaturePlacement_Build::Note(this, &what, bx, bz);
's8: {
let __w8 = what.clone();
if __w8 == s!("epave") {
NaturePlacement_Build::OldWreck(this, h, bx, bz, ((to + 2.4f32) + (1.2f32 * NaturePlacement::R(h, 2u32))));
break 's8;
} else if __w8 == s!("batterie") {
NaturePlacement_Build::Battery(this, h, bx, bz, to);
break 's8;
} else if __w8 == s!("arche") {
if !NaturePlacement_Build::Lay(this, &s!("n_natural_arch"), bx, bz, (to + (0.35f32 * NaturePlacement::Gauss(h, 3u32))), (1.05f32 + (0.4f32 * NaturePlacement::R(h, 5u32))), 0f32, 0.07f32, true, 0.9f32, 0.5f32, 0.75f32, zero::<Nullable<Color>>(), 0f32) {
break 's8;
}
NaturePlacement_Build::Some(this, h, 1i32, 4i32, (bx + (7f64 * m::cos((to as f64)))), (bz + (7f64 * m::sin((to as f64)))), to, 4.5f32, 3.4f32, 0.6f32, 1.3f32, &(*NaturePlacement_Build_Sea.p()), 0.4f32, 0.2f32, true, 2.4f32, 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, (bx - (6f64 * m::cos((to as f64)))), (bz - (6f64 * m::sin((to as f64)))), to, 3f32, 3.4f32, 0.5f32, 0.9f32, &(*NaturePlacement_Build_Rocks.p()), 0.6f32, 0.2f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
break 's8;
} else {
NaturePlacement_Build::Halt(this, h, bx, bz, to);
break 's8;
}
}
}
/// NaturePlacement.cs:804
#[inline]
pub unsafe fn ToSea(this: &NaturePlacement_Build, x: f64, z: f64) -> Nullable<(f32, f32)> {
let mut best: f32 = f32::MAX;
let mut way: f32 = 0f32;
{
let mut a: i32 = 0i32;
'l1: while a < 16i32 {
{
let mut w: f32 = (((a as f32) * 6.2831855f32) / 16f32);
let __t2 = m::sincosf(w); let mut sn: f32 = __t2.0;
let mut cs: f32 = __t2.1;

{
let mut d: f32 = 4f32;
'l3: while (d <= 26f32) && (d < best) {
if NaturePlacement_Build::At(this, &(*this._h.p()), (x + ((d * cs) as f64)), (z + ((d * sn) as f64))) < (-0.05f32) {
best = d;
way = w;
}
d += 4f32;
}
}
}
a += 1;
}
}
return (if best < 100f32 { Nullable::some((way, best)) } else { Nullable::none() });

unreachable!()
}
/// NaturePlacement.cs:818
pub unsafe fn Halt(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, to: f32) {
let __t1 = m::sincosf(to); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

#[inline]
unsafe fn X(x: f64, cs: f32, sn: f32, u: f32, v: f32) -> f64 {
((x + ((cs * u) as f64)) - ((sn * v) as f64))
}
#[inline]
unsafe fn Z(z: f64, sn: f32, cs: f32, u: f32, v: f32) -> f64 {
((z + ((sn * u) as f64)) + ((cs * v) as f64))
}
NaturePlacement_Build::Lay(this, &s!("b_pirogue_land"), X(x, cs, sn, 1f32, 0f32), Z(z, sn, cs, 1f32, 0f32), ((to + 3.1415927f32) + (0.2f32 * NaturePlacement::Gauss(h, 11u32))), 1f32, 1f32, 0f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
if NaturePlacement::R(h, 13u32) < 0.4f32 {
NaturePlacement_Build::Lay(this, &s!("b_pirogue_land"), X(x, cs, sn, 1.4f32, 2.8f32), Z(z, sn, cs, 1.4f32, 2.8f32), ((to + 3.1415927f32) + (0.2f32 * NaturePlacement::Gauss(h, 14u32))), 0.85f32, 1f32, 0f32, true, (-0.25f32), 0.9f32, 0.4f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Lay(this, &s!("h_net_rack"), X(x, cs, sn, (-2.6f32), (-3.6f32)), Z(z, sn, cs, (-2.6f32), (-3.6f32)), ((to + 1.5707964f32) + 0.3f32), 1f32, 0.3f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("g_hearth"), X(x, cs, sn, (-4.2f32), 1.6f32), Z(z, sn, cs, (-4.2f32), 1.6f32), to, 1f32, 0.7f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("s_bench_log"), X(x, cs, sn, (-6f32), 1.9f32), Z(z, sn, cs, (-6f32), 1.9f32), (to + 1.5707964f32), 1f32, 0.5f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("g_shells"), X(x, cs, sn, (-3f32), 3.9f32), Z(z, sn, cs, (-3f32), 3.9f32), (to + 1f32), 1f32, 1f32, 0f32, false, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(h, 15u32) < 0.5f32 { s!("s_basket_coconut") } else { s!("s_basket_tall") }), X(x, cs, sn, (-5.2f32), (-0.6f32)), Z(z, sn, cs, (-5.2f32), (-0.6f32)), to, 1f32, 0.6f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
if NaturePlacement::R(h, 16u32) < 0.5f32 {
NaturePlacement_Build::Lay(this, &s!("g_traps"), X(x, cs, sn, (-1.2f32), 5f32), Z(z, sn, cs, (-1.2f32), 5f32), (to + 0.8f32), 1f32, 0.6f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
if NaturePlacement::R(h, 17u32) < 0.6f32 {
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(h, 18u32) < 0.5f32 { s!("g_leanto") } else { s!("g_hammock") }), X(x, cs, sn, (-7.4f32), (-3.2f32)), Z(z, sn, cs, (-7.4f32), (-3.2f32)), (to + 1.5707964f32), 1f32, 0f32, 0.02f32, true, (-0.25f32), 0.3f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Some(this, h, 1i32, 3i32, X(x, cs, sn, (-7f32), 2f32), Z(z, sn, cs, (-7f32), 2f32), (to + 1.5707964f32), 4f32, 1.6f32, 0.7f32, 1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:838
pub unsafe fn Ruin(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, rot: f32, forest: f32) {
let __t1 = m::sincosf(rot); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

#[inline]
unsafe fn X(x: f64, cs: f32, sn: f32, u: f32, v: f32) -> f64 {
((x + ((cs * u) as f64)) - ((sn * v) as f64))
}
#[inline]
unsafe fn Z(z: f64, sn: f32, cs: f32, u: f32, v: f32) -> f64 {
((z + ((sn * u) as f64)) + ((cs * v) as f64))
}
#[inline]
unsafe fn L(this: &NaturePlacement_Build, rot: f32, x: f64, cs: f32, sn: f32, z: f64, n: &Str, u: f32, v: f32, a: f32, s_: f32, lean: f32, sink: f32, hard: bool) -> bool {
NaturePlacement_Build::Lay(this, n, X(x, cs, sn, u, v), Z(z, sn, cs, u, v), (rot + a), s_, lean, sink, hard, (-0.25f32), 0.9f32, 0.6f32, zero::<Nullable<Color>>(), 0f32)
}
let mut pick: f32 = NaturePlacement::R(h, 90u32);
if pick < 0.44f32 {
L(this, rot, x, cs, sn, z, &s!("ru_floor"), 0.6f32, 0.4f32, 0f32, 1.1f32, 0.5f32, 0.02f32, false);
L(this, rot, x, cs, sn, z, &s!("ru_corner"), (-3.4f32), (-2.6f32), 0f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &(if NaturePlacement::R(h, 91u32) < 0.5f32 { s!("ru_wall_a") } else { s!("ru_wall_b") }), 2.6f32, (-2.9f32), 0f32, 1f32, 0f32, 0.05f32, true);
if NaturePlacement::R(h, 92u32) < 0.7f32 {
L(this, rot, x, cs, sn, z, &s!("ru_chimney"), 4.4f32, 1.2f32, 1.5707964f32, 1f32, 0f32, 0.05f32, true);
}
if NaturePlacement::R(h, 93u32) < 0.6f32 {
L(this, rot, x, cs, sn, z, &s!("ru_wall_low"), (-3.6f32), 3f32, 1.5707964f32, 1f32, 0f32, 0.05f32, true);
}
L(this, rot, x, cs, sn, z, &s!("ru_blocks_a"), 1.2f32, 1.8f32, (NaturePlacement::R(h, 94u32) * 6f32), 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_b"), (-0.8f32), (-5f32), (NaturePlacement::R(h, 95u32) * 6f32), 1f32, 0f32, 0.05f32, true);
} else if pick < 0.6f32 {
L(this, rot, x, cs, sn, z, &s!("ru_tower"), 0f32, 0f32, 0f32, 1.1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_wall_low"), 5.4f32, (-0.8f32), 0.1f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_a"), 1.8f32, (-4.6f32), 1f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_b"), (-4.2f32), 2.2f32, 2f32, 1f32, 0f32, 0.05f32, true);
} else if pick < 0.76f32 {
L(this, rot, x, cs, sn, z, &s!("ru_mill"), 0f32, 0f32, 0f32, 1.1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_wall_b"), (-0.6f32), (-5.2f32), 0f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_well"), 5.6f32, 1.6f32, 0f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_b"), (-4.4f32), 1.6f32, 1.2f32, 1f32, 0f32, 0.05f32, true);
} else if pick < 0.9f32 {
L(this, rot, x, cs, sn, z, &s!("ru_arch"), 0f32, 0f32, 0f32, 1.05f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_columns"), 0.8f32, 5.6f32, 0f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_stairs"), (-5f32), 1.8f32, 0.2f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_a"), 3.8f32, 1.8f32, 0.7f32, 1f32, 0f32, 0.05f32, true);
} else {
L(this, rot, x, cs, sn, z, &s!("ru_well"), 0f32, 0f32, 0f32, 1.1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_wall_low"), (-4f32), (-1.2f32), 0.3f32, 1f32, 0f32, 0.05f32, true);
L(this, rot, x, cs, sn, z, &s!("ru_blocks_a"), 2.8f32, 2.2f32, 0.7f32, 1f32, 0f32, 0.05f32, true);
}
let mut q: u32 = NaturePlacement::Mix(h, 9i32);
NaturePlacement_Build::Lay(this, &(if forest > 0.5f32 { s!("n_tree_old") } else { (if NaturePlacement::R(q, 1u32) < 0.5f32 { s!("n_tree_flame") } else { s!("n_tree_square") }) }), X(x, cs, sn, (-6.4f32), 4.4f32), Z(z, sn, cs, (-6.4f32), 4.4f32), (NaturePlacement::R(q, 2u32) * 6.28f32), 0.8f32, 0.1f32, 0.01f32, true, (-0.25f32), 0.4f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Some(this, q, 1i32, 9i32, x, z, rot, 4.4f32, 3.4f32, 0.6f32, 1.2f32, &(if forest > 0.5f32 { (*NaturePlacement_Build_Ferns.p()).clone() } else { (*NaturePlacement_Build_Grass.p()).clone() }), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, q, 2i32, 4i32, x, z, rot, 3.6f32, 3f32, 0.8f32, 1.4f32, &(*NaturePlacement_Build_Ivy.p()), 1f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, q, 3i32, 3i32, x, z, rot, 4.6f32, 3.6f32, 0.7f32, 1.2f32, &(*NaturePlacement_Build_Shrubs.p()), 0.15f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, q, 4i32, 3i32, x, z, rot, 3.4f32, 2.8f32, 0.7f32, 1.2f32, &(if forest > 0.5f32 { (*NaturePlacement_Build_Moss.p()).clone() } else { (*NaturePlacement_Build_Flowers.p()).clone() }), 0.9f32, 0f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:893
pub unsafe fn OldCamp(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, rot: f32, woods: bool) {
let __t1 = m::sincosf(rot); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

#[inline]
unsafe fn X(x: f64, cs: f32, sn: f32, u: f32, v: f32) -> f64 {
((x + ((cs * u) as f64)) - ((sn * v) as f64))
}
#[inline]
unsafe fn Z(z: f64, sn: f32, cs: f32, u: f32, v: f32) -> f64 {
((z + ((sn * u) as f64)) + ((cs * v) as f64))
}
NaturePlacement_Build::Lay(this, &s!("g_campfire"), x, z, rot, 1f32, 0.6f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(h, 90u32) < 0.6f32 { s!("g_leanto") } else { s!("g_tent") }), X(x, cs, sn, 0.2f32, 3.6f32), Z(z, sn, cs, 0.2f32, 3.6f32), (rot + 0.12f32), 1f32, 0f32, 0.02f32, true, (-0.25f32), 0.3f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("s_bench_log"), X(x, cs, sn, (-2.3f32), (-0.3f32)), Z(z, sn, cs, (-2.3f32), (-0.3f32)), (rot - 1.45f32), 1f32, 0.5f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("s_crate_small"), X(x, cs, sn, 2.2f32, 2.4f32), Z(z, sn, cs, 2.2f32, 2.4f32), (rot + 0.5f32), 1f32, 0.7f32, 0.04f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
if NaturePlacement::R(h, 91u32) < 0.7f32 {
NaturePlacement_Build::Lay(this, &s!("s_barrel_dark"), X(x, cs, sn, 2.9f32, 1.5f32), Z(z, sn, cs, 2.9f32, 1.5f32), rot, 1f32, 0.6f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
if NaturePlacement::R(h, 92u32) < 0.6f32 {
NaturePlacement_Build::Lay(this, &s!("s_woodpile"), X(x, cs, sn, (-3.2f32), 2.8f32), Z(z, sn, cs, (-3.2f32), 2.8f32), (rot + 0.4f32), 0.7f32, 0.5f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
if NaturePlacement::R(h, 93u32) < 0.5f32 {
NaturePlacement_Build::Lay(this, &s!("g_toolrack"), X(x, cs, sn, 4.4f32, 3.8f32), Z(z, sn, cs, 4.4f32, 3.8f32), (rot - 0.5f32), 1f32, 0.2f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
if NaturePlacement::R(h, 94u32) < 0.5f32 {
NaturePlacement_Build::Lay(this, &s!("g_pit"), X(x, cs, sn, (-5.6f32), (-4f32)), Z(z, sn, cs, (-5.6f32), (-4f32)), rot, 1.1f32, 0.9f32, 0f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Some(this, h, 1i32, 5i32, x, z, rot, 5f32, 4f32, 0.6f32, 1.1f32, &(if woods { (*NaturePlacement_Build_Ferns.p()).clone() } else { (*NaturePlacement_Build_Grass.p()).clone() }), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:911
#[inline]
pub unsafe fn OldWreck(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, rot: f32) {
let __t1 = m::sincosf(rot); let mut sn: f32 = __t1.0;
let mut cs: f32 = __t1.1;

#[inline]
unsafe fn X(x: f64, cs: f32, sn: f32, u: f32, v: f32) -> f64 {
((x + ((cs * u) as f64)) - ((sn * v) as f64))
}
#[inline]
unsafe fn Z(z: f64, sn: f32, cs: f32, u: f32, v: f32) -> f64 {
((z + ((sn * u) as f64)) + ((cs * v) as f64))
}
NaturePlacement_Build::Lay(this, &s!("w_bow"), X(x, cs, sn, 1.5f32, 0f32), Z(z, sn, cs, 1.5f32, 0f32), rot, 0.95f32, 0.1f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.7f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("w_ribs"), X(x, cs, sn, (-8.5f32), 1.2f32), Z(z, sn, cs, (-8.5f32), 1.2f32), (rot + 0.15f32), 0.9f32, 0.3f32, 0.06f32, true, (-0.25f32), 0.9f32, 0.6f32, zero::<Nullable<Color>>(), 0f32);
if NaturePlacement::R(h, 90u32) < 0.6f32 {
NaturePlacement_Build::Lay(this, &s!("w_boat"), X(x, cs, sn, (-1.5f32), (-6.5f32)), Z(z, sn, cs, (-1.5f32), (-6.5f32)), (rot + 1.2f32), 1f32, 0.8f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
}
NaturePlacement_Build::Lay(this, &s!("w_rudder"), X(x, cs, sn, 4.5f32, 5f32), Z(z, sn, cs, 4.5f32, 5f32), (rot + 2.1f32), 1f32, 0.8f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.75f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Some(this, h, 1i32, 5i32, x, z, rot, 5f32, 3.4f32, 0.5f32, 1f32, &(*NaturePlacement_Build_Drift.p()), 1f32, 0.06f32, true, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 6i32, x, z, rot, 5f32, 4f32, 0.7f32, 1.1f32, &(*NaturePlacement_Build_GrassB.p()), 0.6f32, 0.05f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
/// NaturePlacement.cs:925
pub unsafe fn Battery(this: &NaturePlacement_Build, h: u32, x: f64, z: f64, rot: f32) {
let mut a: f32 = rot;
let mut low: f32 = f32::MAX;
{
let mut i: i32 = 0i32;
'l1: while i < 12i32 {
{
let __t2 = m::sincosf((((i as f32) * 6.2831855f32) / 12f32)); let mut s1: f32 = __t2.0;
let mut c1: f32 = __t2.1;

let mut y: f32 = NaturePlacement_Build::At(this, &(*this._h.p()), (x + ((26f32 * c1) as f64)), (z + ((26f32 * s1) as f64)));
if y < low {
low = y;
a = (((i as f32) * 6.2831855f32) / 12f32);
}
}
i += 1;
}
}
let __t3 = m::sincosf(a); let mut sn: f32 = __t3.0;
let mut cs: f32 = __t3.1;

#[inline]
unsafe fn X(x: f64, cs: f32, sn: f32, u: f32, v: f32) -> f64 {
((x + ((cs * u) as f64)) - ((sn * v) as f64))
}
#[inline]
unsafe fn Z(z: f64, sn: f32, cs: f32, u: f32, v: f32) -> f64 {
((z + ((sn * u) as f64)) + ((cs * v) as f64))
}
let mut face: f32 = (a + 1.5707964f32);
NaturePlacement_Build::Lay(this, &s!("ru_wall_low"), X(x, cs, sn, 2.6f32, (-2.9f32)), Z(z, sn, cs, 2.6f32, (-2.9f32)), face, 1f32, 0f32, 0.08f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("ru_wall_low"), X(x, cs, sn, 2.6f32, 2.9f32), Z(z, sn, cs, 2.6f32, 2.9f32), face, 1f32, 0f32, 0.08f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("ru_gun"), X(x, cs, sn, 0.2f32, (-2.4f32)), Z(z, sn, cs, 0.2f32, (-2.4f32)), (face + 0.1f32), 1.15f32, 0.3f32, 0.02f32, true, (-0.25f32), 0.9f32, 0.6f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &(if NaturePlacement::R(h, 90u32) < 0.5f32 { s!("ru_gun") } else { s!("h_guns") }), X(x, cs, sn, 0f32, 2.2f32), Z(z, sn, cs, 0f32, 2.2f32), (face - 0.35f32), 1.1f32, 0.5f32, 0.03f32, true, (-0.25f32), 0.9f32, 0.6f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("ru_blocks_a"), X(x, cs, sn, 3.8f32, 0.4f32), Z(z, sn, cs, 3.8f32, 0.4f32), a, 1f32, 0.6f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Lay(this, &s!("ru_blocks_b"), X(x, cs, sn, (-2.8f32), 0.6f32), Z(z, sn, cs, (-2.8f32), 0.6f32), (a + 1f32), 0.9f32, 0.6f32, 0.05f32, true, (-0.25f32), 0.9f32, 0.5f32, zero::<Nullable<Color>>(), 0f32);
NaturePlacement_Build::Some(this, h, 1i32, 6i32, x, z, a, 3.6f32, 4f32, 0.7f32, 1.1f32, &(*NaturePlacement_Build_Grass.p()), 0.3f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
NaturePlacement_Build::Some(this, h, 2i32, 3i32, x, z, a, 3.4f32, 4f32, 0.7f32, 1.1f32, &(*NaturePlacement_Build_Shrubs.p()), 0.15f32, 0.04f32, false, (-0.25f32), 0.9f32, zero::<Nullable<Color>>());
}
}
impl NaturePlacement {
/// NaturePlacement.cs:947
#[inline]
pub unsafe fn Casts(it: *mut KitInst) -> bool {
let mut p: Ref<MegaPack_Item> = TownKit::PackItem((*it).Piece);
let mut top: f32 = ((MegaPack_Item::get_Box(&*p).End()).Y * ((*it).Xf.Basis.Y()).Length());
return (MegaPack_Item::Has(&*p, &s!("tree")) || (if MegaPack_Item::Has(&*p, &s!("plant")) { (top > 1.5f32) } else { (top > 0.45f32) }));

unreachable!()
}
/// NaturePlacement.cs:955
#[inline]
pub unsafe fn IsFar(it: &Ref<MegaPack_Item>, s_: f32) -> bool {
((MegaPack_Item::Has(&*(*it), &s!("tree")) || MegaPack_Item::Has(&*(*it), &s!("landmark"))) && ((m::maxf((MegaPack_Item::get_Box(&*(*it)).Size.Y), (0.6f32 * m::maxf((MegaPack_Item::get_Box(&*(*it)).Size.X), (MegaPack_Item::get_Box(&*(*it)).Size.Z)))) * s_) > 3f32))
}
/// NaturePlacement.cs:959
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// NaturePlacement.cs:965
#[inline]
pub unsafe fn Hash(x: i64, z: i64, seed: u32) -> u32 {
{
let mut h: u64 = ((((x as u64) * 11400714819323198485u64) ^ ((z as u64) * 14029467366897019727u64)) ^ ((seed as u64) * 1609587929392839161u64));
h ^= h >> 31i32;
h *= 13787848793156543929u64;
h ^= h >> 29i32;
return ((h >> 16i32) as u32);
}

unreachable!()
}
/// NaturePlacement.cs:975
#[inline]
pub unsafe fn Mix(mut h: u32, k: i32) -> u32 {
{
h ^= (k as u32) * 2654435761u32;
h ^= h >> 15i32;
h *= 739982445u32;
h ^= h >> 12i32;
h *= 695872825u32;
h ^= h >> 15i32;
return h;
}

unreachable!()
}
/// NaturePlacement.cs:985
#[inline]
pub unsafe fn R(h: u32, k: u32) -> f32 {
{
let mut v: u32 = (h ^ (k * 2654435769u32));
v ^= v >> 16i32;
v *= 2146121005u32;
v ^= v >> 15i32;
v *= 2221713035u32;
v ^= v >> 16i32;
return (((v & 16777215u32) as f32) / 16777216f32);
}

unreachable!()
}
/// NaturePlacement.cs:996
#[inline]
pub unsafe fn Gauss(h: u32, k: u32) -> f32 {
let mut u1: f32 = m::maxf(NaturePlacement::R(h, k), (1E-07f32));
let mut u2: f32 = NaturePlacement::R(h, (k + 101u32));
return m::clampf((((-2f32) * m::logf(u1)).sqrt() * m::cosf((6.2831855f32 * u2))), (-2.2f32), 2.2f32);

unreachable!()
}
}
