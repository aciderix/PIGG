//! World/KitAssembler.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// KitAssembler.cs:10
#[derive(Clone)]
#[repr(C)]
pub struct KitInst {
pub Piece: i32,
pub Xf: Transform3D,
pub Tint: Color,
pub Paint: Color,
pub Base: f32,
pub VOff: f32,
pub Centre: NVector2,
pub Door: i32,
pub WorldUv: u8,
pub UOff: f32,
pub Deal: u16,
pub Leaf: bool,
pub House: Ref<KitHouse>,
pub Skin: u8,
pub Afloat: u8,
pub WinAt: NVector2,
pub WinIn: NVector2,
pub WinStorey: u8,
}
impl Val for KitInst {
const PLAIN: bool = false;
fn mark(&self, r: &mut Region) { self.House.mark(r); }
}
impl KitInst {
pub unsafe fn make() -> KitInst {
let mut __o: KitInst = zero();
__o
}
}

impl KitInst {
/// KitAssembler.cs:40
#[inline]
pub unsafe fn Share(this: *mut KitInst, local: Vector3) -> f32 {
(if (((*this).Afloat) as i32) == 0i32 { 0f32 } else { (if (((*this).Afloat) as i32) == 1i32 { 1f32 } else { m::clampf((local.Z / 4f32), 0f32, 1f32) }) })
}
}
/// KitAssembler.cs:50
pub struct KitDoor {
pub Id: F<i32>,
pub Piece: F<i32>,
pub Closed: F<Transform3D>,
pub Swing: F<f32>,
pub Width: F<f32>,
pub Height: F<f32>,
pub Base: F<f32>,
pub VOff: F<f32>,
pub Tint: F<Color>,
pub Paint: F<Color>,
pub Centre: F<NVector2>,
pub Wood: F<u8>,
pub House: F<i32>,
pub Gate: F<bool>,
pub Pair: F<Ref<KitDoor>>,
}
impl Body for KitDoor {
fn mark(&self, r: &mut Region) { self.Pair.mark(r); }
}
impl KitDoor {
pub unsafe fn make() -> Ref<KitDoor> {
let __o: Ref<KitDoor> = Ref::new(zero());
*__o.House.p() = (-1i32);
__o
}
}

/// KitAssembler.cs:67
pub static KitDoor__next: F<i32> = F::new(0);
impl KitDoor {
/// KitAssembler.cs:71
#[inline]
pub unsafe fn Restart(from: i32) {
(*KitDoor__next.p()) = from;
}
}
/// KitAssembler.cs:85
#[derive(Clone, Copy)]
#[repr(C)]
pub struct KitOpening {
pub Edge: i32,
pub Storey: i32,
pub S0: f32,
pub Width: f32,
pub Kind: OpeningKind,
}
impl Val for KitOpening {
const PLAIN: bool = true;
}
impl KitOpening {
pub unsafe fn make() -> KitOpening {
let mut __o: KitOpening = zero();
__o
}
}

/// KitAssembler.cs:96
pub struct KitHouse {
pub Index: F<i32>,
pub B: F<Ref<Building>>,
pub Poly: F<Arr<NVector2>>,
pub Reversed: F<bool>,
pub Front: F<i32>,
pub FloorY: F<f32>,
pub Storey: F<f32>,
pub Psy: F<f32>,
pub Floors: F<i32>,
pub Wood: F<bool>,
pub Planks: F<u8>,
pub Tint: F<Color>,
pub Paint: F<Color>,
pub Openings: F<List<KitOpening>>,
pub DoorXf: F<Transform3D>,
pub DoorPiece: F<i32>,
pub LeafPiece: F<i32>,
pub DoorAt: F<NVector2>,
pub DoorOut: F<NVector2>,
pub Door: F<Ref<KitDoor>>,
pub DoorHalf: F<f32>,
pub DoorHeight: F<f32>,
}
impl Body for KitHouse {
fn mark(&self, r: &mut Region) { self.B.mark(r); self.Poly.mark(r); self.Openings.mark(r); self.Door.mark(r); }
}
impl KitHouse {
pub unsafe fn make() -> Ref<KitHouse> {
let __o: Ref<KitHouse> = Ref::new(zero());
*__o.Openings.p() = ListV::<KitOpening>::new();
*__o.DoorPiece.p() = (-1i32);
*__o.LeafPiece.p() = (-1i32);
*__o.DoorHalf.p() = 0.55f32;
*__o.DoorHeight.p() = 2.35f32;
__o
}
}

/// KitAssembler.cs:119
pub struct KitGeo {
pub V: F<List<Vector3>>,
pub N: F<List<Vector3>>,
pub Uv: F<List<Vector2>>,
pub Uv2: F<List<Vector2>>,
pub Tint: F<List<Color>>,
pub Centre: F<List<NVector2>>,
pub Paint: F<List<f32>>,
pub NearOnly: F<List<bool>>,
pub MidOnly: F<List<bool>>,
}
impl Body for KitGeo {
fn mark(&self, r: &mut Region) { self.V.mark(r); self.N.mark(r); self.Uv.mark(r); self.Uv2.mark(r); self.Tint.mark(r); self.Centre.mark(r); self.Paint.mark(r); self.NearOnly.mark(r); self.MidOnly.mark(r); }
}
impl KitGeo {
pub unsafe fn make() -> Ref<KitGeo> {
let __o: Ref<KitGeo> = Ref::new(zero());
*__o.V.p() = ListV::<Vector3>::new();
*__o.N.p() = ListV::<Vector3>::new();
*__o.Uv.p() = ListV::<Vector2>::new();
*__o.Uv2.p() = ListV::<Vector2>::new();
*__o.Tint.p() = ListV::<Color>::new();
*__o.Centre.p() = ListV::<NVector2>::new();
*__o.Paint.p() = ListV::<f32>::new();
*__o.NearOnly.p() = ListV::<bool>::new();
*__o.MidOnly.p() = ListV::<bool>::new();
__o
}
}

/// KitAssembler.cs:211
pub struct KitChunk {
pub Ix: F<i32>,
pub Iz: F<i32>,
pub Insts: F<List<KitInst>>,
pub Geo: F<Ref<KitGeo>>,
pub Centre: F<Vector3>,
pub Buildings: F<i32>,
pub Extra: F<Dict<NVector2, f32>>,
pub QuarterExtra: F<Arr<f32>>,
pub SquareExtra: F<f32>,
pub Wood: F<Dict<NVector2, u8>>,
pub WoodBase: F<u8>,
}
impl Body for KitChunk {
fn mark(&self, r: &mut Region) { self.Insts.mark(r); self.Geo.mark(r); self.Extra.mark(r); self.QuarterExtra.mark(r); self.Wood.mark(r); }
}
impl KitChunk {
pub unsafe fn make() -> Ref<KitChunk> {
let __o: Ref<KitChunk> = Ref::new(zero());
*__o.Insts.p() = ListV::<KitInst>::new();
*__o.Geo.p() = KitGeo::make();
*__o.QuarterExtra.p() = Arr::<f32>::new(4i32);
__o
}
}

/// KitAssembler.cs:3896
pub struct KitMesher {}

/// KitAssembler.cs:3898
pub static KitMesher__band: F<i32> = F::new((-2i32));
/// KitAssembler.cs:3898
pub static KitMesher__cornice: F<i32> = F::new((-2i32));
/// KitAssembler.cs:3901
pub static KitMesher_Tally: Lazy<CDict<(i32, i32), (i32, i64)>> = Lazy::new(|| unsafe { (if terraforge_rt::par::GetEnvironmentVariable(&s!("TD_KITLOG")) == s!("1") { CDictV::<(i32, i32), (i32, i64)>::new() } else { zero::<CDict<(i32, i32), (i32, i64)>>() }) });
impl KitMesher {
/// KitAssembler.cs:3929
pub unsafe fn Build(ch: &Ref<KitChunk>, lod: i32, quarter: i32, level: &Dl<dyn Fn(&KitInst) -> i32>, light: bool) -> Ref<MeshArrays> {
if (*KitMesher__band.p()) == (-2i32) {
(*KitMesher__band.p()) = TownKit::Index(&s!("m_band"));
(*KitMesher__cornice.p()) = TownKit::Index(&s!("m_cornice"));
}
let mut x0: f32 = (((*(*ch).Ix.p()) as f32) * 64f32);
let mut z0: f32 = (((*(*ch).Iz.p()) as f32) * 64f32);
let mut half: f32 = 32f32;
#[inline]
unsafe fn Keep(quarter: i32, x0: f32, half: f32, z0: f32, c: NVector2) -> bool {
if quarter < 0i32 {
return true;
}
let mut qx: i32 = (if (c.X - x0) < half { 0i32 } else { 1i32 });
let mut qz: i32 = (if ((-(c.Y)) - z0) < half { 0i32 } else { 1i32 });
return ((qx + (2i32 * qz)) == quarter);

unreachable!()
}
#[inline]
unsafe fn Of(level: &Dl<dyn Fn(&KitInst) -> i32>, lod: i32, light: bool, it: *mut KitInst) -> i32 {
if !((*level).is_null()) {
return ((*level).f())(&((*it).clone()));
}
if lod == 0i32 {
return TownKit::NearLod((*it).Piece, (*it).Base, light);
}
return (if ((*it).Piece == (*KitMesher__band.p())) || ((*it).Piece == (*KitMesher__cornice.p())) { (-1i32) } else { TownKit::MidLod((*it).Piece) });

unreachable!()
}
let mut nv: i32 = 0i32;
let mut ni: i32 = 0i32;
{
let __a1 = &(*(*ch).Insts.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut it: KitInst = (*__x1).clone();
let mut lv: i32 = Of(level, lod, light, (&raw const it).cast_mut());
if (lv < 0i32) || (!Keep(quarter, x0, half, z0, it.Centre)) {
continue 'l1;
}
let mut d: Ref<TownKit_Piece> = TownKit::Data(it.Piece, lv);
nv += (*d.V.p()).Length();
ni += (*d.I.p()).Length();
if !((*KitMesher_Tally.p()).is_null()) {
(*KitMesher_Tally.p()).AddOrUpdate((it.Piece, lod), (1i32, (((*d.I.p()).Length() / 3i32) as i64)), |_0_: &(i32, i32), o_: &(i32, i64)| -> (i32, i64) { let mut __: (i32, i32) = *_0_;
let mut o: (i32, i64) = *o_;
((o.0 + 1i32), (o.1 + (((*d.I.p()).Length() / 3i32) as i64)))
 });
}
}
}
let mut g: Ref<KitGeo> = (*(*ch).Geo.p()).clone();
let mut gt: i32 = (*g.NearOnly.p()).Count();
#[inline]
unsafe fn Out(lod: i32, g: &Ref<KitGeo>, t: i32) -> bool {
(((lod > 0i32) && (*(*(*g).NearOnly.p()).at(t))) || ((lod == 0i32) && (*(*(*g).MidOnly.p()).at(t))))
}
{
let mut t: i32 = 0i32;
'l2: while t < gt {
if (!Out(lod, &g, t)) && Keep(quarter, x0, half, z0, (*(*g.Centre.p()).at((t * 3i32)))) {
nv += 3i32;
ni += 3i32;
}
t += 1;
}
}
let mut V: Arr<Vector3> = Arr::<Vector3>::new(nv);
let mut N: Arr<Vector3> = Arr::<Vector3>::new(nv);
let mut T: Arr<f32> = Arr::<f32>::new((nv * 4i32));
let mut C: Arr<Color> = Arr::<Color>::new(nv);
let mut U: Arr<Vector2> = Arr::<Vector2>::new(nv);
let mut U2: Arr<Vector2> = Arr::<Vector2>::new(nv);
let mut Cu: Arr<f32> = Arr::<f32>::new((nv * 4i32));
let mut Cw: Arr<u8> = Arr::<u8>::new((nv * 4i32));
let mut Cx: Arr<f32> = (if lod == 0i32 { Arr::<f32>::new((nv * 4i32)) } else { zero::<Arr<f32>>() });
let mut I: Arr<i32> = Arr::<i32>::new(ni);
let mut ov: i32 = 0i32;
let mut oi: i32 = 0i32;
{
let __a3 = &(*(*ch).Insts.p());
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut it: KitInst = (*__x3).clone();
let mut lv: i32 = Of(level, lod, light, (&raw const it).cast_mut());
if (lv < 0i32) || (!Keep(quarter, x0, half, z0, it.Centre)) {
continue 'l3;
}
let mut d: Ref<TownKit_Piece> = TownKit::Data(it.Piece, lv);
let mut pack: bool = TownKit::OfPack(it.Piece);
let mut opening: f32 = TownKit::Opening(it.Piece);
let mut b: Basis = it.Xf.Basis;
let mut nb: Basis = (b.Inverse()).Transposed();
let mut o: Vector3 = it.Xf.Origin;
let mut packed: f32 = KitMesher::Pack(it.Paint);
let mut cl: Color = Color::new((it.Tint.R), (it.Tint.G), (it.Tint.B), (1f32 - (KitMesher::ExtraOf(ch, it.Centre) / 64f32)));
let mut cx: f32 = it.Centre.X;
let mut cz: f32 = (-(it.Centre.Y));
let mut wood: u8 = KitMesher::WoodOf(ch, it.Centre);
let mut leaf: u8 = (if ((it.Door != 0i32) || it.Leaf) && (it.Piece == KitMesher::get_WoodDoorLeaf()) { 255u8 } else { 0u8 });
let mut room: u32 = (if (lod == 0i32) && (!(it.House.is_null())) { WindowRooms::Pack(&(it.House.clone()), it.WinAt, it.WinIn, ((it.WinStorey) as i32)) } else { 0u32 });
let mut more: Vector4 = (if room != 0u32 { WindowRooms::PackMore(&(it.House.clone()), it.WinAt, it.WinIn, ((it.WinStorey) as i32)) } else { zero::<Vector4>() });
{
let mut k: i32 = 0i32;
'l4: while k < (*d.V.p()).Length() {
'c4: {
let mut v: i32 = (ov + k);
(*V.at(v)) = ((b * (*(*d.V.p()).at(k))) + o);
(*N.at(v)) = (nb * (*(*d.N.p()).at(k))).Normalized();
if !((*d.T.p()).is_null()) {
let mut t: Vector3 = (b * Vector3::new((*(*d.T.p()).at((k * 4i32))), (*(*d.T.p()).at(((k * 4i32) + 1i32))), (*(*d.T.p()).at(((k * 4i32) + 2i32))))).Normalized();
(*T.at((v * 4i32))) = t.X;
(*T.at(((v * 4i32) + 1i32))) = t.Y;
(*T.at(((v * 4i32) + 2i32))) = t.Z;
(*T.at(((v * 4i32) + 3i32))) = (*(*d.T.p()).at(((k * 4i32) + 3i32)));
} else {
(*T.at((v * 4i32))) = 1f32;
(*T.at(((v * 4i32) + 3i32))) = 1f32;
}
(*C.at(v)) = cl;
let mut lay: f32 = (*(*d.Uv2.p()).at(k)).X;
(*U.at(v)) = (if pack && (lay > 49f32) { (*(*d.Uv.p()).at(k)) } else { ((*(*d.Uv.p()).at(k)) + Vector2::new((if (lay > 2.5f32) && (lay < 4.5f32) { it.UOff } else { 0f32 }), (it.VOff))) });
if (((it.WorldUv) as i32) == 1i32) || ((((it.WorldUv) as i32) == 2i32) && ((*(*d.Uv2.p()).at(k)).X < 0.5f32)) {
let mut nw: Vector3 = (*N.at(v));
if m::absf((nw.Y)) < (if ((it.WorldUv) as i32) == 1i32 { 0.95f32 } else { 0.7f32 }) {
let mut tw: Vector3 = Vector3::new((nw.Z), 0f32, (-(nw.X))).Normalized();
(*U.at(v)) = Vector2::new(((*V.at(v)).Dot(tw) / 2f32), (1f32 - ((*V.at(v)).Y / 2f32)));
} else {
(*U.at(v)) = Vector2::new(((*V.at(v)).X / 2f32), ((*V.at(v)).Z / 2f32));
}
}
(*U2.at(v)) = Vector2::new(lay, (if lay > 79.5f32 { (*(*d.Uv2.p()).at(k)).Y } else { ((*(*d.Uv2.p()).at(k)).Y + it.Base) }));
if ((((it.Skin) as i32) != 0i32) && (lay < 0.5f32)) && (m::absf(((*N.at(v)).Y)) < 0.7f32) {
let mut nw: Vector3 = (*N.at(v));
let mut tw: Vector3 = Vector3::new((nw.Z), 0f32, (-(nw.X))).Normalized();
(*U.at(v)) = KitMesher::SkinUv((*V.at(v)), tw, it.Centre);
(*U2.at(v)).X = (((49i32 + ((it.Skin) as i32)) as f32) + lay);
}
(*Cu.at((v * 4i32))) = packed;
(*Cu.at(((v * 4i32) + 1i32))) = cx;
(*Cu.at(((v * 4i32) + 2i32))) = cz;
(*Cu.at(((v * 4i32) + 3i32))) = (if it.Door != 0i32 { ((it.Door) as f32) } else { (if ((it.Afloat) as i32) != 0i32 { ((-3f32) - KitInst::Share((&raw const it).cast_mut(), (*(*d.V.p()).at(k)))) } else { opening }) });
if (room != 0u32) && (m::absf(((*(*d.Uv2.p()).at(k)).X - 9f32)) < 0.5f32) {
(*Cw.at((v * 4i32))) = ((room & 255u32) as u8);
(*Cw.at(((v * 4i32) + 1i32))) = (((room >> 8i32) & 255u32) as u8);
(*Cw.at(((v * 4i32) + 2i32))) = (((room >> 16i32) & 255u32) as u8);
(*Cw.at(((v * 4i32) + 3i32))) = ((room >> 24i32) as u8);
if !(Cx.is_null()) {
(*Cx.at((v * 4i32))) = more.X;
(*Cx.at(((v * 4i32) + 1i32))) = more.Y;
(*Cx.at(((v * 4i32) + 2i32))) = more.Z;
(*Cx.at(((v * 4i32) + 3i32))) = more.W;
}
break 'c4;
}
(*Cw.at((v * 4i32))) = wood;
(*Cw.at(((v * 4i32) + 1i32))) = ((((it.Deal) as i32) >> 8i32) as u8);
(*Cw.at(((v * 4i32) + 2i32))) = ((((it.Deal) as i32) & 255i32) as u8);
(*Cw.at(((v * 4i32) + 3i32))) = leaf;
}
k += 1;
}
}
{
let mut k: i32 = 0i32;
'l5: while k < (*d.I.p()).Length() {
(*I.at((oi + k))) = ((*(*d.I.p()).at(k)) + ov);
k += 1;
}
}
ov += (*d.V.p()).Length();
oi += (*d.I.p()).Length();
}
}
{
let mut t: i32 = 0i32;
'l6: while t < gt {
'c6: {
if Out(lod, &g, t) || (!Keep(quarter, x0, half, z0, (*(*g.Centre.p()).at((t * 3i32))))) {
break 'c6;
}
{
let mut j: i32 = 0i32;
'l7: while j < 3i32 {
{
let mut k: i32 = ((t * 3i32) + j);
let mut v: i32 = ov;
(*V.at(v)) = (*(*g.V.p()).at(k));
(*N.at(v)) = (*(*g.N.p()).at(k));
let mut tn: Vector3 = (if m::absf(((*(*g.N.p()).at(k)).Y)) > 0.95f32 { Vector3::Right } else { (Vector3::Up.Cross((*(*g.N.p()).at(k)))).Normalized() });
(*T.at((v * 4i32))) = tn.X;
(*T.at(((v * 4i32) + 1i32))) = tn.Y;
(*T.at(((v * 4i32) + 2i32))) = tn.Z;
(*T.at(((v * 4i32) + 3i32))) = 1f32;
let mut gt0: Color = (*(*g.Tint.p()).at(k));
(*C.at(v)) = Color::new((gt0.R), (gt0.G), (gt0.B), (1f32 - (KitMesher::ExtraOf(ch, (*(*g.Centre.p()).at(k))) / 64f32)));
(*U.at(v)) = (*(*g.Uv.p()).at(k));
(*U2.at(v)) = (*(*g.Uv2.p()).at(k));
(*Cu.at((v * 4i32))) = (*(*g.Paint.p()).at(k));
(*Cu.at(((v * 4i32) + 1i32))) = (*(*g.Centre.p()).at(k)).X;
(*Cu.at(((v * 4i32) + 2i32))) = (-((*(*g.Centre.p()).at(k)).Y));
(*Cw.at((v * 4i32))) = KitMesher::WoodOf(ch, (*(*g.Centre.p()).at(k)));
{ let __a8 = &I; let __a8i = { let __i9 = oi; oi = __i9 + 1; __i9 }; let __a8v = v; *__a8.at(__a8i) = __a8v; }
ov += 1;
}
j += 1;
}
}
}
t += 1;
}
}
let mut res: Ref<MeshArrays> = { let mut __o10 = MeshArrays::make(); (*__o10.Vertices.p()) = V.clone();(*__o10.Normals.p()) = N.clone();(*__o10.Tangents.p()) = T.clone();(*__o10.Colors.p()) = C.clone();(*__o10.Uv.p()) = U.clone();(*__o10.Uv2.p()) = U2.clone();(*__o10.Custom0.p()) = Cu.clone();(*__o10.Custom1.p()) = Cw.clone();(*__o10.Custom2.p()) = Cx.clone();(*__o10.Indices.p()) = I.clone();__o10 };
KitMesher::SplitFlora(&res);
(*res.Compressed.p()) = (!((*level).is_null()));
if lod != 0i32 {
if !((*res.Third.p()).is_null()) {
KitMesher::Compact(&res);
}
return res;
}
res = KitMesher::SplitGlass(&res);
put_in(&raw mut (*res.Custom2.p()), res.is_shared(), zero::<Arr<f32>>());
if !((*res.Third.p()).is_null()) {
KitMesher::Compact(&res);
}
return res;

unreachable!()
}
/// KitAssembler.cs:4093
pub unsafe fn Compact(m_: &Ref<MeshArrays>) {
let mut n: i32 = (*(*m_).Vertices.p()).Length();
let mut k: i32 = 0i32;
let mut to: Arr<i32> = Arr::<i32>::new(n);
(to.clone()).Fill((-1i32));
{
let __a1 = &((*(*m_).Indices.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut i: i32 = (*__x1);
if (*to.at(i)) < 0i32 {
(*to.at(i)) = 0i32;
}
}
}
{
let mut i: i32 = 0i32;
'l2: while i < n {
{
if (*to.at(i)) == 0i32 {
{ let __a3 = &to; let __a3i = i; let __a3v = { let __i4 = k; k = __i4 + 1; __i4 }; *__a3.at(__a3i) = __a3v; }
}
}
i += 1;
}
}
if k == n {
return;
}
let mut V: Arr<Vector3> = Arr::<Vector3>::new(k);
let mut N: Arr<Vector3> = Arr::<Vector3>::new(k);
let mut C: Arr<Color> = Arr::<Color>::new(k);
let mut U: Arr<Vector2> = Arr::<Vector2>::new(k);
let mut U2: Arr<Vector2> = Arr::<Vector2>::new(k);
let mut T: Arr<f32> = Arr::<f32>::new((k * 4i32));
let mut C0: Arr<f32> = Arr::<f32>::new((k * 4i32));
let mut C1: Arr<u8> = (if !((*(*m_).Custom1.p()).is_null()) { Arr::<u8>::new((k * 4i32)) } else { zero::<Arr<u8>>() });
{
let mut i: i32 = 0i32;
'l5: while i < n {
'c5: {
let mut j: i32 = (*to.at(i));
if j < 0i32 {
break 'c5;
}
(*V.at(j)) = (*(*(*m_).Vertices.p()).at(i));
(*N.at(j)) = (*(*(*m_).Normals.p()).at(i));
(*C.at(j)) = (*(*(*m_).Colors.p()).at(i));
(*U.at(j)) = (*(*(*m_).Uv.p()).at(i));
(*U2.at(j)) = (*(*(*m_).Uv2.p()).at(i));
array_copy(&((*(*m_).Tangents.p()).clone()), (i * 4i32), &T, (j * 4i32), 4i32);
array_copy(&((*(*m_).Custom0.p()).clone()), (i * 4i32), &C0, (j * 4i32), 4i32);
if !(C1.is_null()) {
array_copy(&((*(*m_).Custom1.p()).clone()), (i * 4i32), &C1, (j * 4i32), 4i32);
}
}
i += 1;
}
}
{
let mut t: i32 = 0i32;
'l6: while t < (*(*m_).Indices.p()).Length() {
(*(*(*m_).Indices.p()).at(t)) = (*to.at((*(*(*m_).Indices.p()).at(t))));
t += 1;
}
}
put_in(&raw mut (*(*m_).Vertices.p()), (*m_).is_shared(), V.clone());
put_in(&raw mut (*(*m_).Normals.p()), (*m_).is_shared(), N.clone());
put_in(&raw mut (*(*m_).Colors.p()), (*m_).is_shared(), C.clone());
put_in(&raw mut (*(*m_).Uv.p()), (*m_).is_shared(), U.clone());
put_in(&raw mut (*(*m_).Uv2.p()), (*m_).is_shared(), U2.clone());
put_in(&raw mut (*(*m_).Tangents.p()), (*m_).is_shared(), T.clone());
put_in(&raw mut (*(*m_).Custom0.p()), (*m_).is_shared(), C0.clone());
put_in(&raw mut (*(*m_).Custom1.p()), (*m_).is_shared(), C1.clone());
}
/// KitAssembler.cs:4121
#[inline]
pub unsafe fn SkinUv(p: Vector3, tw: Vector3, centre: NVector2) -> Vector2 {
let mut h: u32 = RichDecor::Draw(centre, 31u32);
return Vector2::new(((p.Dot(tw) / 4f32) + (((h & 63u32) as f32) / 64f32)), (((-(p.Y)) / 4f32) + ((((h >> 8i32) & 63u32) as f32) / 64f32)));

unreachable!()
}
/// KitAssembler.cs:4129
pub unsafe fn SplitFlora(m_: &Ref<MeshArrays>) {
let mut I: Arr<i32> = (*(*m_).Indices.p()).clone();
#[inline]
unsafe fn Leaf(layer: f32) -> bool {
(layer > 79.5f32)
}
let mut n: i32 = 0i32;
{
let mut t: i32 = 0i32;
'l1: while (t + 2i32) < I.Length() {
if Leaf((*(*(*m_).Uv2.p()).at((*I.at(t)))).X) {
n += 3i32;
}
t += 3i32;
}
}
if n == 0i32 {
return;
}
let mut keep: Arr<i32> = Arr::<i32>::new((I.Length() - n));
let mut map: Dict<i32, i32> = DictV::<i32, i32>::new();
let mut ix: Arr<i32> = Arr::<i32>::new(n);
let mut k: i32 = 0i32;
let mut j: i32 = 0i32;
{
let mut t: i32 = 0i32;
'l2: while (t + 2i32) < I.Length() {
'c2: {
if !Leaf((*(*(*m_).Uv2.p()).at((*I.at(t)))).X) {
{ let __a3 = &keep; let __a3i = { let __i4 = k; k = __i4 + 1; __i4 }; let __a3v = (*I.at(t)); *__a3.at(__a3i) = __a3v; }
{ let __a5 = &keep; let __a5i = { let __i6 = k; k = __i6 + 1; __i6 }; let __a5v = (*I.at((t + 1i32))); *__a5.at(__a5i) = __a5v; }
{ let __a7 = &keep; let __a7i = { let __i8 = k; k = __i8 + 1; __i8 }; let __a7v = (*I.at((t + 2i32))); *__a7.at(__a7i) = __a7v; }
break 'c2;
}
{
let mut e: i32 = 0i32;
'l9: while e < 3i32 {
{
let mut v: i32 = (*I.at((t + e)));
let mut q: i32 = zero::<i32>();
if !(map.TryGetValue(&v, (&raw const q).cast_mut())) {
map.set(v, { let __v10 = map.Count(); q = __v10; __v10 });
}
{ let __a11 = &ix; let __a11i = { let __i12 = j; j = __i12 + 1; __i12 }; let __a11v = q; *__a11.at(__a11i) = __a11v; }
}
e += 1;
}
}
}
t += 3i32;
}
}
let mut nv: i32 = map.Count();
let mut f: Ref<MeshArrays> = { let mut __o13 = MeshArrays::make(); (*__o13.Vertices.p()) = Arr::<Vector3>::new(nv);(*__o13.Normals.p()) = Arr::<Vector3>::new(nv);(*__o13.Colors.p()) = Arr::<Color>::new(nv);(*__o13.Uv.p()) = Arr::<Vector2>::new(nv);(*__o13.Uv2.p()) = Arr::<Vector2>::new(nv);(*__o13.Custom0.p()) = Arr::<f32>::new((nv * 4i32));(*__o13.Indices.p()) = ix.clone();__o13 };
{
let __a14 = &map;
let mut __i14 = -1i32;
'l14: loop {
__i14 = __a14.next(__i14);
if __i14 < 0 { break; }
let __x14 = KeyValuePair::new((*__a14.key(__i14)).clone(), (*__a14.val(__i14)).clone());
let mut v: i32 = __x14.Key;
let mut q: i32 = __x14.Value;

(*(*f.Vertices.p()).at(q)) = (*(*(*m_).Vertices.p()).at(v));
(*(*f.Normals.p()).at(q)) = (*(*(*m_).Normals.p()).at(v));
(*(*f.Colors.p()).at(q)) = (*(*(*m_).Colors.p()).at(v));
(*(*f.Uv.p()).at(q)) = (*(*(*m_).Uv.p()).at(v));
(*(*f.Uv2.p()).at(q)) = (*(*(*m_).Uv2.p()).at(v));
array_copy(&((*(*m_).Custom0.p()).clone()), (v * 4i32), &((*f.Custom0.p()).clone()), (q * 4i32), 4i32);
}
}
put_in(&raw mut (*(*m_).Indices.p()), (*m_).is_shared(), keep.clone());
(*f.Compressed.p()) = true;
put_in(&raw mut (*(*m_).Third.p()), (*m_).is_shared(), f.clone());
}
}
/// KitAssembler.cs:4162
pub static KitMesher__woodDoorLeaf: F<i32> = F::new(i32::MIN);
impl KitMesher {
/// KitAssembler.cs:4163
#[inline]
pub unsafe fn get_WoodDoorLeaf() -> i32 {
(if (*KitMesher__woodDoorLeaf.p()) != i32::MIN { (*KitMesher__woodDoorLeaf.p()) } else { { let __v1 = TownKit::Index(&s!("w_door_leaf")); (*KitMesher__woodDoorLeaf.p()) = __v1; __v1 } })
}
/// KitAssembler.cs:4167
pub unsafe fn SplitGlass(m_: &Ref<MeshArrays>) -> Ref<MeshArrays> {
let mut I: Arr<i32> = (*(*m_).Indices.p()).clone();
#[inline]
unsafe fn Glass(layer: f32) -> bool {
(m::absf((layer - 9f32)) < 0.5f32)
}
let mut glass: i32 = 0i32;
{
let mut t: i32 = 0i32;
'l1: while (t + 2i32) < I.Length() {
if Glass((*(*(*m_).Uv2.p()).at((*I.at(t)))).X) {
glass += 1;
}
t += 3i32;
}
}
if glass == 0i32 {
return (*m_).clone();
}
let mut n: i32 = (glass * 3i32);
let mut keep: Arr<i32> = Arr::<i32>::new((I.Length() - n));
let mut g: Ref<MeshArrays> = { let mut __o2 = MeshArrays::make(); (*__o2.Vertices.p()) = Arr::<Vector3>::new(n);(*__o2.Normals.p()) = Arr::<Vector3>::new(n);(*__o2.Tangents.p()) = Arr::<f32>::new((n * 4i32));(*__o2.Colors.p()) = Arr::<Color>::new(n);(*__o2.Uv.p()) = Arr::<Vector2>::new(n);(*__o2.Uv2.p()) = Arr::<Vector2>::new(n);(*__o2.Custom0.p()) = Arr::<f32>::new((n * 4i32));(*__o2.Indices.p()) = Arr::<i32>::new(n);(*__o2.Custom1.p()) = (if !((*(*m_).Custom1.p()).is_null()) { Arr::<u8>::new((n * 4i32)) } else { zero::<Arr<u8>>() });(*__o2.Custom2.p()) = (if !((*(*m_).Custom2.p()).is_null()) { Arr::<f32>::new((n * 4i32)) } else { zero::<Arr<f32>>() });__o2 };
let mut k: i32 = 0i32;
let mut j: i32 = 0i32;
{
let mut t: i32 = 0i32;
'l3: while (t + 2i32) < I.Length() {
'c3: {
if !Glass((*(*(*m_).Uv2.p()).at((*I.at(t)))).X) {
{ let __a4 = &keep; let __a4i = { let __i5 = k; k = __i5 + 1; __i5 }; let __a4v = (*I.at(t)); *__a4.at(__a4i) = __a4v; }
{ let __a6 = &keep; let __a6i = { let __i7 = k; k = __i7 + 1; __i7 }; let __a6v = (*I.at((t + 1i32))); *__a6.at(__a6i) = __a6v; }
{ let __a8 = &keep; let __a8i = { let __i9 = k; k = __i9 + 1; __i9 }; let __a8v = (*I.at((t + 2i32))); *__a8.at(__a8i) = __a8v; }
break 'c3;
}
{
let mut e: i32 = 0i32;
'l10: while e < 3i32 {
{
let mut v: i32 = (*I.at((t + e)));
(*(*g.Vertices.p()).at(j)) = (*(*(*m_).Vertices.p()).at(v));
(*(*g.Normals.p()).at(j)) = (*(*(*m_).Normals.p()).at(v));
(*(*g.Colors.p()).at(j)) = (*(*(*m_).Colors.p()).at(v));
(*(*g.Uv.p()).at(j)) = (*(*(*m_).Uv.p()).at(v));
(*(*g.Uv2.p()).at(j)) = (*(*(*m_).Uv2.p()).at(v));
array_copy(&((*(*m_).Tangents.p()).clone()), (v * 4i32), &((*g.Tangents.p()).clone()), (j * 4i32), 4i32);
array_copy(&((*(*m_).Custom0.p()).clone()), (v * 4i32), &((*g.Custom0.p()).clone()), (j * 4i32), 4i32);
if !((*g.Custom1.p()).is_null()) {
array_copy(&((*(*m_).Custom1.p()).clone()), (v * 4i32), &((*g.Custom1.p()).clone()), (j * 4i32), 4i32);
}
if !((*g.Custom2.p()).is_null()) {
array_copy(&((*(*m_).Custom2.p()).clone()), (v * 4i32), &((*g.Custom2.p()).clone()), (j * 4i32), 4i32);
}
(*(*g.Indices.p()).at(j)) = j;
j += 1;
}
e += 1;
}
}
}
t += 3i32;
}
}
put_in(&raw mut (*(*m_).Indices.p()), (*m_).is_shared(), keep.clone());
put_in(&raw mut (*(*m_).Second.p()), (*m_).is_shared(), g.clone());
return (*m_).clone();

unreachable!()
}
/// KitAssembler.cs:4204
#[inline]
pub unsafe fn ExtraOf(ch: &Ref<KitChunk>, centre: NVector2) -> f32 {
let mut e: f32 = zero::<f32>();
return (if ((!((*(*ch).Extra.p()).is_null())) && ((*(*ch).Extra.p()).Count() > 0i32)) && ((*(*ch).Extra.p()).clone()).TryGetValue(&centre, (&raw const e).cast_mut()) { e } else { 0f32 });

unreachable!()
}
/// KitAssembler.cs:4214
#[inline]
pub unsafe fn WoodOf(ch: &Ref<KitChunk>, centre: NVector2) -> u8 {
let mut w: u8 = zero::<u8>();
return (if (!((*(*ch).Wood.p()).is_null())) && ((*(*ch).Wood.p()).clone()).TryGetValue(&centre, (&raw const w).cast_mut()) { w } else { (*(*ch).WoodBase.p()) });

unreachable!()
}
/// KitAssembler.cs:4216
#[inline]
pub unsafe fn Pack(c: Color) -> f32 {
let mut r: i32 = m::clampi(m::f32_i32(((c.R * 255f32).round_ties_even())), 0i32, 255i32);
let mut g: i32 = m::clampi(m::f32_i32(((c.G * 255f32).round_ties_even())), 0i32, 255i32);
let mut b: i32 = m::clampi(m::f32_i32(((c.B * 255f32).round_ties_even())), 0i32, 255i32);
return ((((r * 65536i32) + (g * 256i32)) + b) as f32);

unreachable!()
}
}
