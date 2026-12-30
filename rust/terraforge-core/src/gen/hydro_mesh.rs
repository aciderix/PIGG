//! World/HydroMesh.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// HydroMesh.cs:18
pub struct HydroMesh {}

/// HydroMesh.cs:20
pub struct HydroMesh_Result {
pub Rivers: F<Ref<MeshArrays>>,
pub RiversFar: F<Ref<MeshArrays>>,
pub Lakes: F<Ref<MeshArrays>>,
pub Mist: F<Ref<MeshArrays>>,
pub Pools: F<Ref<MeshArrays>>,
pub Tiles: F<List<Ref<HydroMesh_Tile>>>,
}
impl Body for HydroMesh_Result {
fn mark(&self, r: &mut Region) { self.Rivers.mark(r); self.RiversFar.mark(r); self.Lakes.mark(r); self.Mist.mark(r); self.Pools.mark(r); self.Tiles.mark(r); }
}
impl HydroMesh_Result {
pub unsafe fn make() -> Ref<HydroMesh_Result> {
let __o: Ref<HydroMesh_Result> = Ref::new(zero());
*__o.Tiles.p() = ListV::<Ref<HydroMesh_Tile>>::new();
__o
}
}

/// HydroMesh.cs:27
pub struct HydroMesh_Tile {
pub MinX: F<f64>,
pub MinZ: F<f64>,
pub MaxX: F<f64>,
pub MaxZ: F<f64>,
pub Rivers: F<Ref<MeshArrays>>,
pub RiversFar: F<Ref<MeshArrays>>,
pub Lakes: F<Ref<MeshArrays>>,
pub Mist: F<Ref<MeshArrays>>,
pub Pools: F<Ref<MeshArrays>>,
}
impl Body for HydroMesh_Tile {
fn mark(&self, r: &mut Region) { self.Rivers.mark(r); self.RiversFar.mark(r); self.Lakes.mark(r); self.Mist.mark(r); self.Pools.mark(r); }
}
impl HydroMesh_Tile {
pub unsafe fn make() -> Ref<HydroMesh_Tile> {
let __o: Ref<HydroMesh_Tile> = Ref::new(zero());
__o
}
}

impl HydroMesh {
/// HydroMesh.cs:35
pub unsafe fn Build(hy: &Ref<IslandHydrology>, ax: f64, az: f64) -> Ref<HydroMesh_Result> {
let mut res: Ref<HydroMesh_Result> = HydroMesh_Result::make();
if !(*(*hy).HasFeatures.p()) {
return res;
}
let mut cur: Dict<Ref<RiverLine>, Ref<HydroMesh_Current>> = HydroMesh::Currents(hy);
put_in(&raw mut (*res.Rivers.p()), res.is_shared(), HydroMesh::BuildRivers(hy, ax, az, 0f32, 1i32, &cur));
put_in(&raw mut (*res.RiversFar.p()), res.is_shared(), HydroMesh::BuildRivers(hy, ax, az, 14f32, 4i32, &cur));
put_in(&raw mut (*res.Lakes.p()), res.is_shared(), HydroMesh::BuildLakes(hy, ax, az));
put_in(&raw mut (*res.Mist.p()), res.is_shared(), HydroMesh::BuildMist(hy, ax, az));
put_in(&raw mut (*res.Pools.p()), res.is_shared(), HydroMesh::BuildPools(hy, ax, az));
let mut tiles: Dict<(i32, i32), Ref<HydroMesh_Tile>> = DictV::<(i32, i32), Ref<HydroMesh_Tile>>::new();
#[inline]
unsafe fn T(tiles: &Dict<(i32, i32), Ref<HydroMesh_Tile>>, k: (i32, i32)) -> Ref<HydroMesh_Tile> {
let mut t: Ref<HydroMesh_Tile> = zero::<Ref<HydroMesh_Tile>>();
if !((*tiles).TryGetValue(&k, (&raw const t).cast_mut())) {
(*tiles).set(k, { let __v1 = { let mut __o2 = HydroMesh_Tile::make(); (*__o2.MinX.p()) = (((k.0) as f64) * 4096f64);(*__o2.MinZ.p()) = (((k.1) as f64) * 4096f64);(*__o2.MaxX.p()) = (((k.0 + 1i32) as f64) * 4096f64);(*__o2.MaxZ.p()) = (((k.1 + 1i32) as f64) * 4096f64);__o2 }; t = __v1.clone(); __v1 });
}
return t;

unreachable!()
}
{
let __a3 = &HydroMesh::Split(&((*res.Rivers.p()).clone()), ax, az);
let mut __i3 = -1i32;
'l3: loop {
__i3 = __a3.next(__i3);
if __i3 < 0 { break; }
let __x3 = KeyValuePair::new((*__a3.key(__i3)).clone(), (*__a3.val(__i3)).clone());
let mut kv: KeyValuePair<(i32, i32), Ref<MeshArrays>> = __x3.clone();
(*T(&tiles, kv.Key).Rivers.p()) = kv.Value.clone();
}
}
{
let __a4 = &HydroMesh::Split(&((*res.RiversFar.p()).clone()), ax, az);
let mut __i4 = -1i32;
'l4: loop {
__i4 = __a4.next(__i4);
if __i4 < 0 { break; }
let __x4 = KeyValuePair::new((*__a4.key(__i4)).clone(), (*__a4.val(__i4)).clone());
let mut kv: KeyValuePair<(i32, i32), Ref<MeshArrays>> = __x4.clone();
(*T(&tiles, kv.Key).RiversFar.p()) = kv.Value.clone();
}
}
{
let __a5 = &HydroMesh::Split(&((*res.Lakes.p()).clone()), ax, az);
let mut __i5 = -1i32;
'l5: loop {
__i5 = __a5.next(__i5);
if __i5 < 0 { break; }
let __x5 = KeyValuePair::new((*__a5.key(__i5)).clone(), (*__a5.val(__i5)).clone());
let mut kv: KeyValuePair<(i32, i32), Ref<MeshArrays>> = __x5.clone();
(*T(&tiles, kv.Key).Lakes.p()) = kv.Value.clone();
}
}
{
let __a6 = &HydroMesh::Split(&((*res.Mist.p()).clone()), ax, az);
let mut __i6 = -1i32;
'l6: loop {
__i6 = __a6.next(__i6);
if __i6 < 0 { break; }
let __x6 = KeyValuePair::new((*__a6.key(__i6)).clone(), (*__a6.val(__i6)).clone());
let mut kv: KeyValuePair<(i32, i32), Ref<MeshArrays>> = __x6.clone();
(*T(&tiles, kv.Key).Mist.p()) = kv.Value.clone();
}
}
{
let __a7 = &HydroMesh::Split(&((*res.Pools.p()).clone()), ax, az);
let mut __i7 = -1i32;
'l7: loop {
__i7 = __a7.next(__i7);
if __i7 < 0 { break; }
let __x7 = KeyValuePair::new((*__a7.key(__i7)).clone(), (*__a7.val(__i7)).clone());
let mut kv: KeyValuePair<(i32, i32), Ref<MeshArrays>> = __x7.clone();
(*T(&tiles, kv.Key).Pools.p()) = kv.Value.clone();
}
}
{
let __a8 = &Seq::List(tiles.Values());
let mut __i8 = 0i32;
'l8: while __i8 < __a8.Count() {
let __x8 = __a8.at(__i8);
__i8 += 1;
let mut t: Ref<HydroMesh_Tile> = (*__x8).clone();
let mut still: Ref<MeshArrays> = HydroMesh::Merge(&((*t.Lakes.p()).clone()), &((*t.Pools.p()).clone()));
let mut near: Ref<MeshArrays> = HydroMesh::Merge(&still, &((*t.Rivers.p()).clone()));
let mut far: Ref<MeshArrays> = HydroMesh::Merge(&still, &((*t.RiversFar.p()).clone()));
put_in(&raw mut (*t.Rivers.p()), t.is_shared(), near.clone());
put_in(&raw mut (*t.RiversFar.p()), t.is_shared(), far.clone());
put_in(&raw mut (*t.Lakes.p()), t.is_shared(), zero::<Ref<MeshArrays>>());
put_in(&raw mut (*t.Pools.p()), t.is_shared(), zero::<Ref<MeshArrays>>());
}
}
(*res.Tiles.p()).AddRange(Seq::List(tiles.Values()).slice());
return res;

unreachable!()
}
/// HydroMesh.cs:70
pub unsafe fn Merge(a: &Ref<MeshArrays>, b: &Ref<MeshArrays>) -> Ref<MeshArrays> {
if (((*a).is_null())) || ((*(*a).Indices.p()).Length() == 0i32) {
return (*b).clone();
}
if (((*b).is_null())) || ((*(*b).Indices.p()).Length() == 0i32) {
return (*a).clone();
}
let mut na: i32 = (*(*a).Vertices.p()).Length();
let mut nb: i32 = (*(*b).Vertices.p()).Length();
let mut m_: Ref<MeshArrays> = { let mut __o1 = MeshArrays::make(); (*__o1.Vertices.p()) = Arr::<Vector3>::new((na + nb));(*__o1.Normals.p()) = Arr::<Vector3>::new((na + nb));(*__o1.Colors.p()) = Arr::<Color>::new((na + nb));(*__o1.Uv.p()) = Arr::<Vector2>::new((na + nb));(*__o1.Uv2.p()) = Arr::<Vector2>::new((na + nb));(*__o1.Indices.p()) = Arr::<i32>::new(((*(*a).Indices.p()).Length() + (*(*b).Indices.p()).Length()));(*__o1.Custom1.p()) = Arr::<u8>::new(((na + nb) * 4i32));__o1 };
#[inline]
unsafe fn Copy(m_: &Ref<MeshArrays>, s_: &Ref<MeshArrays>, off: i32) {
array_copy(&((*(*s_).Vertices.p()).clone()), 0i32, &((*(*m_).Vertices.p()).clone()), off, ((*(*s_).Vertices.p()).Length()));
array_copy(&((*(*s_).Normals.p()).clone()), 0i32, &((*(*m_).Normals.p()).clone()), off, ((*(*s_).Normals.p()).Length()));
if !((*(*s_).Colors.p()).is_null()) {
array_copy(&((*(*s_).Colors.p()).clone()), 0i32, &((*(*m_).Colors.p()).clone()), off, ((*(*s_).Colors.p()).Length()));
}
if !((*(*s_).Uv.p()).is_null()) {
array_copy(&((*(*s_).Uv.p()).clone()), 0i32, &((*(*m_).Uv.p()).clone()), off, ((*(*s_).Uv.p()).Length()));
}
if !((*(*s_).Uv2.p()).is_null()) {
array_copy(&((*(*s_).Uv2.p()).clone()), 0i32, &((*(*m_).Uv2.p()).clone()), off, ((*(*s_).Uv2.p()).Length()));
}
if !((*(*s_).Custom1.p()).is_null()) {
array_copy(&((*(*s_).Custom1.p()).clone()), 0i32, &((*(*m_).Custom1.p()).clone()), (off * 4i32), ((*(*s_).Custom1.p()).Length()));
}
}
Copy(&m_, a, 0i32);
Copy(&m_, b, na);
array_copy(&((*(*a).Indices.p()).clone()), 0, &((*m_.Indices.p()).clone()), 0, ((*(*a).Indices.p()).Length()));
{
let mut i: i32 = 0i32;
'l2: while i < (*(*b).Indices.p()).Length() {
(*(*m_.Indices.p()).at(((*(*a).Indices.p()).Length() + i))) = ((*(*(*b).Indices.p()).at(i)) + na);
i += 1;
}
}
return m_;

unreachable!()
}
/// HydroMesh.cs:97
pub unsafe fn Split(a: &Ref<MeshArrays>, ax: f64, az: f64) -> Dict<(i32, i32), Ref<MeshArrays>> {
let mut outp: Dict<(i32, i32), Ref<MeshArrays>> = DictV::<(i32, i32), Ref<MeshArrays>>::new();
if (((*a).is_null())) || ((*(*a).Indices.p()).Length() == 0i32) {
return outp;
}
let mut groups: Dict<(i32, i32), List<i32>> = DictV::<(i32, i32), List<i32>>::new();
{
let mut t: i32 = 0i32;
'l1: while t < (*(*a).Indices.p()).Length() {
{
let mut c: Vector3 = ((((*(*(*a).Vertices.p()).at((*(*(*a).Indices.p()).at(t)))) + (*(*(*a).Vertices.p()).at((*(*(*a).Indices.p()).at((t + 1i32)))))) + (*(*(*a).Vertices.p()).at((*(*(*a).Indices.p()).at((t + 2i32)))))) / 3f32);
let mut wx: f64 = (ax + ((c.X) as f64));
let mut wz: f64 = (az - ((c.Z) as f64));
let mut k: (i32, i32) = (m::f64_i32(((wx / 4096f64).floor())), m::f64_i32(((wz / 4096f64).floor())));
let mut l: List<i32> = zero::<List<i32>>();
if !(groups.TryGetValue(&k, (&raw const l).cast_mut())) {
groups.set(k, { let __v2 = ListV::<i32>::new(); l = __v2.clone(); __v2 });
}
l.Add(t);
}
t += 3i32;
}
}
{
let __a3 = &groups;
let mut __i3 = -1i32;
'l3: loop {
__i3 = __a3.next(__i3);
if __i3 < 0 { break; }
let __x3 = KeyValuePair::new((*__a3.key(__i3)).clone(), (*__a3.val(__i3)).clone());
let mut kv: KeyValuePair<(i32, i32), List<i32>> = __x3.clone();
let mut map: Dict<i32, i32> = DictV::<i32, i32>::new();
let mut vi: List<i32> = ListV::<i32>::new();
let mut idx: Arr<i32> = Arr::<i32>::new((kv.Value.Count() * 3i32));
let mut o: i32 = 0i32;
{
let __a4 = &(kv.Value.clone());
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut t: i32 = (*__x4);
{
let mut q: i32 = 0i32;
'l5: while q < 3i32 {
{
let mut src: i32 = (*(*(*a).Indices.p()).at((t + q)));
let mut dst: i32 = zero::<i32>();
if !(map.TryGetValue(&src, (&raw const dst).cast_mut())) {
dst = vi.Count();
map.set(src, dst);
vi.Add(src);
}
{ let __a6 = &idx; let __a6i = { let __i7 = o; o = __i7 + 1; __i7 }; let __a6v = dst; *__a6.at(__a6i) = __a6v; }
}
q += 1;
}
}
}
}
let mut m_: Ref<MeshArrays> = { let mut __o8 = MeshArrays::make(); (*__o8.Indices.p()) = idx.clone();(*__o8.Vertices.p()) = Arr::<Vector3>::new(vi.Count());(*__o8.Normals.p()) = Arr::<Vector3>::new(vi.Count());__o8 };
if !((*(*a).Colors.p()).is_null()) {
put_in(&raw mut (*m_.Colors.p()), m_.is_shared(), Arr::<Color>::new(vi.Count()));
}
if !((*(*a).Uv.p()).is_null()) {
put_in(&raw mut (*m_.Uv.p()), m_.is_shared(), Arr::<Vector2>::new(vi.Count()));
}
if !((*(*a).Uv2.p()).is_null()) {
put_in(&raw mut (*m_.Uv2.p()), m_.is_shared(), Arr::<Vector2>::new(vi.Count()));
}
if !((*(*a).Custom1.p()).is_null()) {
put_in(&raw mut (*m_.Custom1.p()), m_.is_shared(), Arr::<u8>::new((vi.Count() * 4i32)));
}
{
let mut i: i32 = 0i32;
'l9: while i < vi.Count() {
{
let mut s_: i32 = (*vi.at(i));
(*(*m_.Vertices.p()).at(i)) = (*(*(*a).Vertices.p()).at(s_));
(*(*m_.Normals.p()).at(i)) = (*(*(*a).Normals.p()).at(s_));
if !((*m_.Colors.p()).is_null()) {
(*(*m_.Colors.p()).at(i)) = (*(*(*a).Colors.p()).at(s_));
}
if !((*m_.Uv.p()).is_null()) {
(*(*m_.Uv.p()).at(i)) = (*(*(*a).Uv.p()).at(s_));
}
if !((*m_.Uv2.p()).is_null()) {
(*(*m_.Uv2.p()).at(i)) = (*(*(*a).Uv2.p()).at(s_));
}
if !((*m_.Custom1.p()).is_null()) {
array_copy(&((*(*a).Custom1.p()).clone()), (s_ * 4i32), &((*m_.Custom1.p()).clone()), (i * 4i32), 4i32);
}
}
i += 1;
}
}
outp.set((kv.Key), m_.clone());
}
}
return outp;

unreachable!()
}
/// HydroMesh.cs:142
#[inline]
pub unsafe fn G(x: f64, y: f32, z: f64, ax: f64, az: f64) -> Vector3 {
Vector3::new(((x - ax) as f32), y, ((-(z - az)) as f32))
}
/// HydroMesh.cs:144
pub unsafe fn BuildRivers(hy: &Ref<IslandHydrology>, ax: f64, az: f64, minWidth: f32, stride: i32, cur: &Dict<Ref<RiverLine>, Ref<HydroMesh_Current>>) -> Ref<MeshArrays> {
let mut total: i32 = 0i32;
{
let __a1 = &(*(*hy).Rivers.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut r: Ref<RiverLine> = (*__x1).clone();
total += RiverLine::get_Count(&*r);
}
}
if total == 0i32 {
return zero::<Ref<MeshArrays>>();
}
let mut verts: List<Vector3> = ListV::<Vector3>::cap(((total * 2i32) + 64i32));
let mut norms: List<Vector3> = ListV::<Vector3>::cap(((total * 2i32) + 64i32));
let mut cols: List<Color> = ListV::<Color>::cap(((total * 2i32) + 64i32));
let mut uv: List<Vector2> = ListV::<Vector2>::cap(((total * 2i32) + 64i32));
let mut uv2: List<Vector2> = ListV::<Vector2>::cap(((total * 2i32) + 64i32));
let mut cus: List<u8> = ListV::<u8>::cap(((total * 8i32) + 64i32));
let mut idx: List<i32> = ListV::<i32>::cap((total * 6i32));
let mut cliffs: Ref<CoastCliffs_Field> = (if (*GenExperiments_Cliffs.p()) { CoastCliffs::Get(hy) } else { zero::<Ref<CoastCliffs_Field>>() });
let coastField: Var<Ref<TerrainSampler_Field>> = Var::new(zero::<Ref<TerrainSampler_Field>>());
#[inline]
unsafe fn Fallen(cliffs: &Ref<CoastCliffs_Field>, coastField: &Var<Ref<TerrainSampler_Field>>, hy: &Ref<IslandHydrology>, x: f64, z: f64, w: f32) -> f32 {
let mut cd: f32 = zero::<f32>();
let mut cr: f32 = zero::<f32>();
if ((((((*cliffs).is_null())) || (!CoastCliffs_Field::Sample(&*(*cliffs), x, z, (&raw const cd).cast_mut(), (&raw const cr).cast_mut(), (&mut zero::<f32>() as *mut _)))) || (cr < 1f32)) || (cd > ((cr * 2.6f32) + 400f32))) || (cd < (-150f32)) {
return w;
}
if (*coastField.p()).is_null() { (*coastField.p()) = TerrainSampler::GetField(IslandHydrology::get_MinX(&*(*hy)), IslandHydrology::get_MinZ(&*(*hy)), IslandHydrology::get_MaxX(&*(*hy)), IslandHydrology::get_MaxZ(&*(*hy))); }
let mut g: f32 = TerrainSampler::Sample(&((*coastField.p()).clone()), x, z, true, (&mut zero::<i32>() as *mut _));
if (w - g) < 3f32 {
return w;
}
return m::maxf((g + 0.4f32), 0.05f32);

unreachable!()
}
#[inline]
unsafe fn Perched(coastField: &Var<Ref<TerrainSampler_Field>>, hy: &Ref<IslandHydrology>, x: f64, z: f64, nx: f64, nz: f64, width: f32, w: f32) -> f32 {
if w > 8f32 {
return w;
}
if (*coastField.p()).is_null() { (*coastField.p()) = TerrainSampler::GetField(IslandHydrology::get_MinX(&*(*hy)), IslandHydrology::get_MinZ(&*(*hy)), IslandHydrology::get_MaxX(&*(*hy)), IslandHydrology::get_MaxZ(&*(*hy))); }
let mut low: f32 = f32::MAX;
let mut off: f32 = (width * 0.5f32);
{
let mut sg: i32 = (-1i32);
'l2: while sg <= 1i32 {
'c2: {
let mut px: f64 = (x + ((nx * (sg as f64)) * ((off as f64) + 3f64)));
let mut pz: f64 = (z + ((nz * (sg as f64)) * ((off as f64) + 3f64)));
let mut edge: f32 = IslandHydrology::WobbledHalf(off, IslandHydrology::BankWobble(px, pz), px, pz);
let mut d: f64 = ((m::maxf(off, edge) as f64) + 2.5f64);
let mut bi: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut g: f32 = TerrainSampler::Sample_2(&((*coastField.p()).clone()), (x + ((nx * (sg as f64)) * d)), (z + ((nz * (sg as f64)) * d)), true, (&mut zero::<i32>() as *mut _), (&raw const bi).cast_mut());
if ((!((bi.WaterLevel) == f32::NEG_INFINITY)) && (bi.WaterLevel > (g + 0.05f32))) && (g > 0.05f32) {
break 'c2;
}
low = m::minf(low, g);
}
sg += 2i32;
}
}
if low == f32::MAX {
return w;
}
return m::maxf(m::minf(w, (low + 0.08f32)), m::minf(w, 0.05f32));

unreachable!()
}
{
let __a3 = &(*(*hy).Rivers.p());
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut r0: Ref<RiverLine> = (*__x3).clone();
if minWidth > 0f32 {
let mut mw: f32 = 0f32;
{
let mut k: i32 = 0i32;
'l4: while k < RiverLine::get_Count(&*r0) {
mw = m::maxf(mw, (*(*r0.Width.p()).at(k)));
k += 1;
}
}
if (mw < minWidth) || (*r0.Still.p()) {
continue 'l3;
}
}
let mut rx: Ref<RiverLine> = HydroMesh::ExtendIntoWater(hy, &r0);
let mut shift: f32 = 0f32;
{
let mut q: i32 = 0i32;
'l5: while q < RiverLine::get_Count(&*rx) {
if ((*(*rx.X.p()).at(q)) == (*(*r0.X.p()).at(0i32))) && ((*(*rx.Z.p()).at(q)) == (*(*r0.Z.p()).at(0i32))) {
shift = ((*(*rx.Along.p()).at(q)) - (*(*r0.Along.p()).at(0i32)));
break 'l5;
}
q += 1;
}
}
let mut r: Ref<RiverLine> = HydroMesh::Decimate(&rx, stride);
let mut start: i32 = verts.Count();
let mut cr: Ref<HydroMesh_Current> = zero::<Ref<HydroMesh_Current>>();
(*cur).TryGetValue(&r0, (&raw const cr).cast_mut());
let mut fW: Arr<f32> = Arr::<f32>::new(RiverLine::get_Count(&*r));
let mut fD: Arr<f32> = Arr::<f32>::new(RiverLine::get_Count(&*r));
let mut fOff: Arr<f32> = Arr::<f32>::new(RiverLine::get_Count(&*r));
let mut fS: Arr<f32> = Arr::<f32>::new(RiverLine::get_Count(&*r));
{
let mut k: i32 = 0i32;
'l6: while k < RiverLine::get_Count(&*r) {
'c6: {
if stride <= 1i32 {
RiverForm::AtAlong(&r0, ((*(*r.Along.p()).at(k)) - shift), fW.at(k), fD.at(k), fOff.at(k), fS.at(k));
break 'c6;
}
let mut a0: f32 = (if k > 0i32 { (0.5f32 * ((*(*r.Along.p()).at((k - 1i32))) + (*(*r.Along.p()).at(k)))) } else { (*(*r.Along.p()).at(k)) });
let mut a1: f32 = (if (k + 1i32) < RiverLine::get_Count(&*r) { (0.5f32 * ((*(*r.Along.p()).at(k)) + (*(*r.Along.p()).at((k + 1i32))))) } else { (*(*r.Along.p()).at(k)) });
RiverForm::Span(&r0, (a0 - shift), (a1 - shift), fW.at(k), fD.at(k), fOff.at(k), fS.at(k));
}
k += 1;
}
}
let mut edgeX: Arr2<f64> = Arr2::<f64>::new(2i32, RiverLine::get_Count(&*r));
let mut edgeZ: Arr2<f64> = Arr2::<f64>::new(2i32, RiverLine::get_Count(&*r));
let mut edgeOff: Arr2<f32> = Arr2::<f32>::new(2i32, RiverLine::get_Count(&*r));
{
let mut sd: i32 = 0i32;
'l7: while sd < 2i32 {
{
let mut sg: f64 = (if sd == 0i32 { 1f64 } else { (-1f64) });
let mut qx: f64 = 0f64;
let mut qz: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l8: while k < RiverLine::get_Count(&*r) {
{
let mut a2: i32 = m::maxi(0i32, (k - 1i32));
let mut b2: i32 = m::mini((RiverLine::get_Count(&*r) - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*r.X.p()).at(b2)) - (*(*r.X.p()).at(a2)));
let mut tz: f64 = ((*(*r.Z.p()).at(b2)) - (*(*r.Z.p()).at(a2)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
tx = 1f64;
tz = 0f64;
tl = 1f64;
}
tx /= tl;
tz /= tl;
let mut nx: f64 = (-tz);
let mut nz: f64 = tx;
let mut hh: f32 = m::maxf(((((*(*r.Width.p()).at(k)) * (*fW.at(k))) * 0.5f32) * 1.45f32), 1.75f32);
let mut px: f64 = ((*(*r.X.p()).at(k)) + ((nx * sg) * (hh as f64)));
let mut pz: f64 = ((*(*r.Z.p()).at(k)) + ((nz * sg) * (hh as f64)));
if k > 0i32 {
let mut dx: f64 = ((*(*r.X.p()).at(k)) - (*(*r.X.p()).at((k - 1i32))));
let mut dz: f64 = ((*(*r.Z.p()).at(k)) - (*(*r.Z.p()).at((k - 1i32))));
if (((px - qx) * dx) + ((pz - qz) * dz)) <= (0.05f64 * ((dx * dx) + (dz * dz))) {
px = qx;
pz = qz;
}
}
qx = px;
qz = pz;
(*edgeX.at(sd, k)) = px;
(*edgeZ.at(sd, k)) = pz;
(*edgeOff.at(sd, k)) = (m::maxd(0f64, ((((px - (*(*r.X.p()).at(k))) * nx) + ((pz - (*(*r.Z.p()).at(k))) * nz)) * sg)) as f32);
}
k += 1;
}
}
}
sd += 1;
}
}
let mut ys: Arr<f32> = Arr::<f32>::new(RiverLine::get_Count(&*r));
{
let mut k: i32 = 0i32;
'l9: while k < RiverLine::get_Count(&*r) {
'c9: {
let mut onFallK: bool = ((!((*r.FallId.p()).is_null())) && (((*(*r.FallId.p()).at(k)) as i32) >= 0i32));
let mut lk: f32 = ((*(*r.W.p()).at(k)) + (*fOff.at(k)));
{ let __a10 = &ys; let __a10i = k; let __a10v = (if onFallK { (*(*r.W.p()).at(k)) } else { Fallen(&cliffs, &coastField, hy, (*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k)), lk) }); *__a10.at(__a10i) = __a10v; }
if onFallK || (*r.Still.p()) {
break 'c9;
}
let mut a: i32 = m::maxi(0i32, (k - 1i32));
let mut b: i32 = m::mini((RiverLine::get_Count(&*r) - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*r.X.p()).at(b)) - (*(*r.X.p()).at(a)));
let mut tz: f64 = ((*(*r.Z.p()).at(b)) - (*(*r.Z.p()).at(a)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
break 'c9;
}
let mut p: f32 = Perched(&coastField, hy, (*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k)), ((-tz) / tl), (tx / tl), ((*(*r.Width.p()).at(k)) * (*fW.at(k))), (*ys.at(k)));
if p < (*ys.at(k)) {
(*ys.at(k)) = p;
}
if (((k > 0i32) && ((*ys.at(k)) > (*ys.at((k - 1i32))))) && ((*ys.at((k - 1i32))) < (((*(*r.W.p()).at((k - 1i32))) + (*fOff.at((k - 1i32)))) - 0.01f32))) && (!((!((*r.FallId.p()).is_null())) && (((*(*r.FallId.p()).at((k - 1i32))) as i32) >= 0i32))) {
(*ys.at(k)) = (*ys.at((k - 1i32)));
}
if (*ys.at(k)) < 0.12f32 {
(*ys.at(k)) = 0.12f32;
}
if HydroMesh::RibbonDebug((*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k))) {
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[ribbon] "); Fmt::fmt_(&(*(*r.X.p()).at(k)), "0.0", &mut __s); __s.push_str(","); Fmt::fmt_(&(*(*r.Z.p()).at(k)), "0.0", &mut __s); __s.push_str(" k "); Fmt::fmt_(&k, "", &mut __s); __s.push_str(": level "); Fmt::fmt_(&(*(*r.W.p()).at(k)), "0.00", &mut __s); __s.push_str(" + form "); Fmt::fmt_(&(*fOff.at(k)), "0.00", &mut __s); __s.push_str(", fallen "); Fmt::fmt_(&Fallen(&cliffs, &coastField, hy, (*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k)), lk), "0.00", &mut __s); __s.push_str(", perched "); Fmt::fmt_(&p, "0.00", &mut __s); __s.push_str(", kept "); Fmt::fmt_(&(*ys.at(k)), "0.00", &mut __s); __s.push_str(", width "); Fmt::fmt_(&(*(*r.Width.p()).at(k)), "0.0", &mut __s); __s.push_str(" x"); Fmt::fmt_(&(*fW.at(k)), "0.00", &mut __s);  Str::new(&__s) }).or_empty(), false);
}
}
k += 1;
}
}
let mut len3: f32 = 0f32;
{
let mut k: i32 = 0i32;
'l11: while k < RiverLine::get_Count(&*r) {
{
if k > 0i32 {
let mut dl: f32 = ((*(*r.Along.p()).at(k)) - (*(*r.Along.p()).at((k - 1i32))));
let mut dw: f32 = ((*(*r.W.p()).at((k - 1i32))) - (*(*r.W.p()).at(k)));
len3 += ((dl * dl) + (dw * dw)).sqrt();
}
let mut a: i32 = m::maxi(0i32, (k - 1i32));
let mut b: i32 = m::mini((RiverLine::get_Count(&*r) - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*r.X.p()).at(b)) - (*(*r.X.p()).at(a)));
let mut tz: f64 = ((*(*r.Z.p()).at(b)) - (*(*r.Z.p()).at(a)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
tx = 1f64;
tz = 0f64;
tl = 1f64;
}
tx /= tl;
tz /= tl;
let mut nx: f64 = (-tz);
let mut nz: f64 = tx;
let mut half: f32 = m::maxf(((((*(*r.Width.p()).at(k)) * (*fW.at(k))) * 0.5f32) * 1.45f32), 1.75f32);
let mut y: f32 = (*ys.at(k));
let mut hl: f32 = (*edgeOff.at(0i32, k));
let mut hr: f32 = (*edgeOff.at(1i32, k));
verts.Add(HydroMesh::G((*edgeX.at(0i32, k)), y, (*edgeZ.at(0i32, k)), ax, az));
verts.Add(HydroMesh::G((*edgeX.at(1i32, k)), y, (*edgeZ.at(1i32, k)), ax, az));
let mut along: Vector3 = Vector3::new((tx as f32), ((-((*(*r.W.p()).at(a)) - (*(*r.W.p()).at(b)))) / (m::maxd(tl, 0.001f64) as f32)), ((-tz) as f32));
let mut across: Vector3 = Vector3::new((nx as f32), 0f32, ((-nz) as f32));
let mut nrm: Vector3 = (along.Cross(across)).Normalized();
if nrm.Y < 0f32 {
nrm = (-nrm);
}
norms.Add(nrm);
norms.Add(nrm);
let mut lmk: f32 = zero::<f32>();
IslandHydrology::SampleGrid(&*(*hy), (*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k)), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lmk).cast_mut(), (&mut zero::<f32>() as *mut _));
let mut rv: f32 = (1f32 - HydroMesh::Smooth(0.55f32, 0.9f32, lmk));
let mut toEnd: f32 = ((*(*r.Along.p()).at((RiverLine::get_Count(&*r) - 1i32))) - (*(*r.Along.p()).at(k)));
if (*r0.ToSea.p()) && ((*r.SeaFade.p()) > 0f32) {
rv *= HydroMesh::Smooth(0f32, (*r.SeaFade.p()), toEnd);
}
if (*r0.JoinWidth.p()) > 0f32 {
rv *= HydroMesh::Smooth(((*r0.JoinWidth.p()) * 0.12f32), (((*r0.JoinWidth.p()) * 0.5f32) + 2f32), toEnd);
}
if (!((*r.FallId.p()).is_null())) && (((*(*r.FallId.p()).at(k)) as i32) >= 0i32) {
let mut fl: Waterfall = (*(*(*hy).Falls.p()).at(((*(*r.FallId.p()).at(k)) as i32)));
let mut lx: f64 = ((*(*r.X.p()).at(k)) - fl.LipX);
let mut lz: f64 = ((*(*r.Z.p()).at(k)) - fl.LipZ);
if ((lx * fl.Tx) + (lz * fl.Tz)) > (((fl.Reach) as f64) + 0.5f64) {
let mut px: f64 = ((*(*r.X.p()).at(k)) - fl.PoolX);
let mut pz: f64 = ((*(*r.Z.p()).at(k)) - fl.PoolZ);
rv *= HydroMesh::Smooth((fl.PoolR * 0.55f32), (fl.PoolR * 1.05f32), ((((px * px) + (pz * pz)).sqrt()) as f32));
}
}
let mut c: Color = Color::new((m::clampf((*(*r.Slope.p()).at(k)), 0f32, 1.5f32) / 1.5f32), (*(*r.Foam.p()).at(k)), (if (*r.Still.p()) { 1f32 } else { (if (*IslandHydrology_TrialRivers.p()) { (0.02f32 + (0.15f32 * (*fD.at(k)))) } else { 0f32 }) }), (0.51f32 + (0.49f32 * rv)));
cols.Add(c);
cols.Add(c);
uv.Add(Vector2::new((0.5f32 - (hl / (2f32 * half))), len3));
uv.Add(Vector2::new((0.5f32 + (hr / (2f32 * half))), len3));
let mut w2: Vector2 = Vector2::new(((*(*r.Width.p()).at(k)) * (*fW.at(k))), ((*(*r.Along.p()).at((RiverLine::get_Count(&*r) - 1i32))) - (*(*r.Along.p()).at(k))));
uv2.Add(w2);
uv2.Add(w2);
let __t12 = (if !(cr.is_null()) { HydroMesh_Current::At(&*cr, &r0, ((*(*r.Along.p()).at(k)) - shift)) } else { (0f32, 0f32, 0f32, 0f32) }); let mut cd: f32 = __t12.0;
let mut ck: f32 = __t12.1;
let mut cx: f32 = __t12.2;
let mut ca: f32 = __t12.3;

let mut bd: u8 = (m::f64_i32((((m::clampf(cd, 0f32, 1f32) * 255f32) as f64).round_ties_even())) as u8);
let mut bk: u8 = (m::f64_i32(((((m::clampf(ck, (-1f32), 1f32) + 1f32) * 127.5f32) as f64).round_ties_even())) as u8);
let mut bx: u8 = (m::f64_i32(((((m::clampf(cx, (-1f32), 1f32) + 1f32) * 127.5f32) as f64).round_ties_even())) as u8);
let mut ba: u8 = (m::f64_i32((((m::clampf(ca, 0f32, 1f32) * 255f32) as f64).round_ties_even())) as u8);
cus.Add(bd);
cus.Add(bk);
cus.Add(bx);
cus.Add(ba);
cus.Add(bd);
cus.Add(bk);
cus.Add(bx);
cus.Add(ba);
}
k += 1;
}
}
{
let mut k: i32 = 0i32;
'l13: while k < (RiverLine::get_Count(&*r) - 1i32) {
{
let mut i0: i32 = (start + (k * 2i32));
idx.Add(i0);
idx.Add((i0 + 2i32));
idx.Add((i0 + 1i32));
idx.Add((i0 + 1i32));
idx.Add((i0 + 2i32));
idx.Add((i0 + 3i32));
}
k += 1;
}
}
}
}
return { let mut __o14 = MeshArrays::make(); (*__o14.Vertices.p()) = verts.ToArray();(*__o14.Normals.p()) = norms.ToArray();(*__o14.Colors.p()) = cols.ToArray();(*__o14.Uv.p()) = uv.ToArray();(*__o14.Uv2.p()) = uv2.ToArray();(*__o14.Custom1.p()) = cus.ToArray();(*__o14.Indices.p()) = idx.ToArray();__o14 };

unreachable!()
}
}
/// HydroMesh.cs:354
pub struct HydroMesh_Current {
pub Drift: F<Arr<f32>>,
pub Skew: F<Arr<f32>>,
pub ShearX: F<Arr<f32>>,
pub ShearA: F<Arr<f32>>,
}
impl Body for HydroMesh_Current {
fn mark(&self, r: &mut Region) { self.Drift.mark(r); self.Skew.mark(r); self.ShearX.mark(r); self.ShearA.mark(r); }
}
impl HydroMesh_Current {
pub unsafe fn make() -> Ref<HydroMesh_Current> {
let __o: Ref<HydroMesh_Current> = Ref::new(zero());
__o
}
}

impl HydroMesh_Current {
/// HydroMesh.cs:362
#[inline]
pub unsafe fn At(this: &HydroMesh_Current, r: &Ref<RiverLine>, along: f32) -> (f32, f32, f32, f32) {
let mut n: i32 = RiverLine::get_Count(&*(*r));
if n == 0i32 {
return (0f32, 0f32, 0f32, 0f32);
}
if along <= (*(*(*r).Along.p()).at(0i32)) {
return ((*(*this.Drift.p()).at(0i32)), (*(*this.Skew.p()).at(0i32)), (*(*this.ShearX.p()).at(0i32)), (*(*this.ShearA.p()).at(0i32)));
}
if along >= (*(*(*r).Along.p()).at((n - 1i32))) {
return ((*(*this.Drift.p()).at((n - 1i32))), (*(*this.Skew.p()).at((n - 1i32))), (*(*this.ShearX.p()).at((n - 1i32))), (*(*this.ShearA.p()).at((n - 1i32))));
}
let mut lo: i32 = 0i32;
let mut hi: i32 = (n - 1i32);
'l1: while (hi - lo) > 1i32 {
let mut mid: i32 = ((lo + hi) >> 1i32);
if (*(*(*r).Along.p()).at(mid)) <= along {
lo = mid;
} else {
hi = mid;
}
}
let mut t: f32 = ((along - (*(*(*r).Along.p()).at(lo))) / m::maxf(0.001f32, ((*(*(*r).Along.p()).at(hi)) - (*(*(*r).Along.p()).at(lo)))));
#[inline]
unsafe fn L(lo: i32, hi: i32, t: f32, a: &Arr<f32>) -> f32 {
((*(*a).at(lo)) + (((*(*a).at(hi)) - (*(*a).at(lo))) * t))
}
let mut sx: f32 = (if (*(*this.ShearA.p()).at(lo)) >= (*(*this.ShearA.p()).at(hi)) { (*(*this.ShearX.p()).at(lo)) } else { (*(*this.ShearX.p()).at(hi)) });
return (L(lo, hi, t, &(*this.Drift.p())), L(lo, hi, t, &(*this.Skew.p())), sx, L(lo, hi, t, &(*this.ShearA.p())));

unreachable!()
}
}
impl HydroMesh {
/// HydroMesh.cs:390
pub unsafe fn Currents(hy: &Ref<IslandHydrology>) -> Dict<Ref<RiverLine>, Ref<HydroMesh_Current>> {
let mut res: Dict<Ref<RiverLine>, Ref<HydroMesh_Current>> = DictV::<Ref<RiverLine>, Ref<HydroMesh_Current>>::new();
{
let __a1 = &(*(*hy).Rivers.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut r: Ref<RiverLine> = (*__x1).clone();
if (*r.Still.p()) || (RiverLine::get_Count(&*r) < 2i32) {
continue 'l1;
}
res.set((r.clone()), { let mut __o2 = HydroMesh_Current::make(); (*__o2.Drift.p()) = Arr::<f32>::new(RiverLine::get_Count(&*r));(*__o2.Skew.p()) = Arr::<f32>::new(RiverLine::get_Count(&*r));(*__o2.ShearX.p()) = Arr::<f32>::new(RiverLine::get_Count(&*r));(*__o2.ShearA.p()) = Arr::<f32>::new(RiverLine::get_Count(&*r));__o2 });
}
}
#[inline]
unsafe fn Carry(width: f32) -> f32 {
(100f32 + (8f32 * width))
}
{
let __a3 = &res;
let mut __i3 = -1i32;
'l3: loop {
__i3 = __a3.next(__i3);
if __i3 < 0 { break; }
let __x3 = KeyValuePair::new((*__a3.key(__i3)).clone(), (*__a3.val(__i3)).clone());
let mut r: Ref<RiverLine> = __x3.Key.clone();
let mut c: Ref<HydroMesh_Current> = __x3.Value.clone();

let mut d: f32 = 0f32;
{
let mut k: i32 = 0i32;
'l4: while k < RiverLine::get_Count(&*r) {
{
let mut p: f32 = m::minf((1.3f32 * (*(*r.Foam.p()).at(k))), 0.65f32);
if (!((*r.FallId.p()).is_null())) && (((*(*r.FallId.p()).at(k)) as i32) >= 0i32) {
let mut f: Waterfall = (*(*(*hy).Falls.p()).at(((*(*r.FallId.p()).at(k)) as i32)));
p = m::maxf(p, (if ((f.Kind) as i32) == 2i32 { m::clampf((0.25f32 + (0.04f32 * Waterfall::get_Height((&raw const f).cast_mut()))), 0.3f32, 0.7f32) } else { 1f32 }));
}
if (*IslandHydrology_TrialRivers.p()) && ((*(*r.Slope.p()).at(k)) > 0.004f32) {
let mut fd: f32 = zero::<f32>();
RiverForm::AtAlong(&r, (*(*r.Along.p()).at(k)), (&mut zero::<f32>() as *mut _), (&raw const fd).cast_mut(), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
p = m::maxf(p, (0.16f32 * m::clampf(((1f32 - fd) * 2.2f32), 0f32, 1f32)));
}
if k > 0i32 {
{ let __o6 = d; let __r7 = m::expf(((-((*(*r.Along.p()).at(k)) - (*(*r.Along.p()).at((k - 1i32))))) / Carry((*(*r.Width.p()).at(k))))); d = __o6 * __r7; }
}
d = m::maxf(d, p);
(*(*c.Drift.p()).at(k)) = d;
}
k += 1;
}
}
let mut lo: i32 = 0i32;
let mut sum: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l8: while k < RiverLine::get_Count(&*r) {
{
sum += (*(*r.Curv.p()).at(k)) as f64;
let mut win: f32 = m::maxf(20f32, (1.2f32 * (*(*r.Width.p()).at(k))));
'l9: while (lo < k) && (((*(*r.Along.p()).at(k)) - (*(*r.Along.p()).at(lo))) > win) {
sum -= (*(*r.Curv.p()).at(lo)) as f64;
lo += 1;
}
let mut kap: f32 = ((sum / (((k - lo) + 1i32) as f64)) as f32);
let mut steep: f32 = m::clampf((((*(*r.Slope.p()).at(k)) - 0.08f32) / 0.22f32), 0f32, 1f32);
(*(*c.Skew.p()).at(k)) = (m::clampf(((1.5f32 * (*(*r.Width.p()).at(k))) * kap), (-0.75f32), 0.75f32) * (1f32 - steep));
}
k += 1;
}
}
}
}
let mut C: f64 = 24f64;
let mut cells: Dict<(i64, i64), List<(Ref<RiverLine>, i32)>> = DictV::<(i64, i64), List<(Ref<RiverLine>, i32)>>::new();
{
let __a10 = &res;
let mut __i10 = -1i32;
'l10: loop {
__i10 = __a10.next(__i10);
if __i10 < 0 { break; }
let __x10 = KeyValuePair::new((*__a10.key(__i10)).clone(), (*__a10.val(__i10)).clone());
let mut r: Ref<RiverLine> = __x10.Key.clone();

{
let mut k: i32 = 0i32;
'l11: while k < RiverLine::get_Count(&*r) {
{
let mut key: (i64, i64) = (m::f64_i64((((*(*r.X.p()).at(k)) / 24f64).floor())), m::f64_i64((((*(*r.Z.p()).at(k)) / 24f64).floor())));
let mut l: List<(Ref<RiverLine>, i32)> = zero::<List<(Ref<RiverLine>, i32)>>();
if !(cells.TryGetValue(&key, (&raw const l).cast_mut())) {
cells.set(key, { let __v12 = ListV::<(Ref<RiverLine>, i32)>::new(); l = __v12.clone(); __v12 });
}
l.Add((r.clone(), k));
}
k += 1;
}
}
}
}
let mut joins: List<(Ref<RiverLine>, Ref<RiverLine>, i32, f32)> = ListV::<(Ref<RiverLine>, Ref<RiverLine>, i32, f32)>::new();
{
let __a13 = &res;
let mut __i13 = -1i32;
'l13: loop {
__i13 = __a13.next(__i13);
if __i13 < 0 { break; }
let __x13 = KeyValuePair::new((*__a13.key(__i13)).clone(), (*__a13.val(__i13)).clone());
let mut t: Ref<RiverLine> = __x13.Key.clone();

if ((*t.JoinWidth.p()) <= 0f32) || (RiverLine::get_Count(&*t) < 3i32) {
continue 'l13;
}
let mut e: i32 = (RiverLine::get_Count(&*t) - 1i32);
let mut reach: f64 = m::maxd(((((*t.JoinWidth.p()) as f64) * 0.75f64) + 6f64), 12f64);
let mut best: f64 = (reach * reach);
let mut br: Ref<RiverLine> = zero::<Ref<RiverLine>>();
let mut bk: i32 = (-1i32);
let mut cx0: i64 = m::f64_i64((((*(*t.X.p()).at(e)) / 24f64).floor()));
let mut cz0: i64 = m::f64_i64((((*(*t.Z.p()).at(e)) / 24f64).floor()));
let mut rad: i32 = m::f64_i32(((reach / 24f64).ceil()));
{
let mut gx: i64 = (cx0 - (rad as i64));
'l14: while gx <= (cx0 + (rad as i64)) {
{
{
let mut gz: i64 = (cz0 - (rad as i64));
'l15: while gz <= (cz0 + (rad as i64)) {
'c15: {
let mut l: List<(Ref<RiverLine>, i32)> = zero::<List<(Ref<RiverLine>, i32)>>();
if !(cells.TryGetValue(&(gx, gz), (&raw const l).cast_mut())) {
break 'c15;
}
{
let __a16 = &l;
let mut __i16 = 0i32;
'l16: while __i16 < __a16.Count() {
let __x16 = __a16.at(__i16);
__i16 += 1;
let mut r: Ref<RiverLine> = (*__x16).0.clone();
let mut k: i32 = (*__x16).1;

if r == t {
continue 'l16;
}
let mut dx: f64 = ((*(*r.X.p()).at(k)) - (*(*t.X.p()).at(e)));
let mut dz: f64 = ((*(*r.Z.p()).at(k)) - (*(*t.Z.p()).at(e)));
let mut d2: f64 = ((dx * dx) + (dz * dz));
if d2 < best {
best = d2;
br = r.clone();
bk = k;
}
}
}
}
gz += 1;
}
}
}
gx += 1;
}
}
if !(br.is_null()) {
joins.Add((t.clone(), br.clone(), bk, (*(*t.W.p()).at(e))));
}
}
}
joins.Sort_by(|a: &(Ref<RiverLine>, Ref<RiverLine>, i32, f32), b: &(Ref<RiverLine>, Ref<RiverLine>, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
{
let __a17 = &joins;
let mut __i17 = 0i32;
'l17: while __i17 < __a17.Count() {
let __x17 = __a17.at(__i17);
__i17 += 1;
let mut t: Ref<RiverLine> = (*__x17).0.clone();
let mut r: Ref<RiverLine> = (*__x17).1.clone();
let mut k: i32 = (*__x17).2;

let mut ct: Ref<HydroMesh_Current> = (*res.at(&t)).clone();
let mut cm: Ref<HydroMesh_Current> = (*res.at(&r)).clone();
let mut e: i32 = (RiverLine::get_Count(&*t) - 1i32);
let mut b: i32 = e;
'l18: while (b > 0i32) && (((*(*t.Along.p()).at(e)) - (*(*t.Along.p()).at(b))) < m::maxf((2f32 * (*(*t.Width.p()).at(e))), 15f32)) {
b -= 1;
}
let mut k0: i32 = m::maxi(0i32, (k - 1i32));
let mut k1: i32 = m::mini((RiverLine::get_Count(&*r) - 1i32), (k + 1i32));
let mut fx: f64 = ((*(*r.X.p()).at(k1)) - (*(*r.X.p()).at(k0)));
let mut fz: f64 = ((*(*r.Z.p()).at(k1)) - (*(*r.Z.p()).at(k0)));
let mut px: f64 = ((*(*t.X.p()).at(b)) - (*(*r.X.p()).at(k)));
let mut pz: f64 = ((*(*t.Z.p()).at(b)) - (*(*r.Z.p()).at(k)));
let mut side: f32 = (if ((fx * pz) - (fz * px)) > 0f64 { (-1f32) } else { 1f32 });
let mut wt: f32 = (*(*t.Width.p()).at(e));
let mut wu: f32 = m::maxf((*(*r.Width.p()).at(m::maxi(0i32, (k - 2i32)))), 0.5f32);
let mut wd: f32 = m::maxf((*(*r.Width.p()).at(m::mini((RiverLine::get_Count(&*r) - 1i32), (k + 2i32)))), wu);
let mut share: f32 = m::clampf(((wt * wt) / ((wt * wt) + (wu * wu))), 0.05f32, 0.95f32);
let mut xs0: f32 = (side * (1f32 - (2f32 * share)));
let mut input: f32 = (*(*ct.Drift.p()).at(e));
let mut strength: f32 = m::clampf(((0.3f32 + (1f32 * m::minf(share, (1f32 - share)))) + (0.4f32 * input)), 0f32, 1f32);
let mut fade: f32 = ((6f32 * wd) + 40f32);
let mut d: f32 = m::maxf((*(*cm.Drift.p()).at(k)), ((0.8f32 * input) + (0.15f32 * share.sqrt())));
{
let mut q: i32 = k;
'l19: while q < RiverLine::get_Count(&*r) {
{
if q > k {
{ let __o21 = d; let __r22 = m::expf(((-((*(*r.Along.p()).at(q)) - (*(*r.Along.p()).at((q - 1i32))))) / Carry((*(*r.Width.p()).at(q))))); d = __o21 * __r22; }
}
let mut s_: f32 = ((*(*r.Along.p()).at(q)) - (*(*r.Along.p()).at(k)));
let mut a: f32 = (strength * m::expf(((-s_) / fade)));
if a > (*(*cm.ShearA.p()).at(q)) {
(*(*cm.ShearA.p()).at(q)) = a;
(*(*cm.ShearX.p()).at(q)) = xs0;
}
if (d <= (*(*cm.Drift.p()).at(q))) && (a < 0.02f32) {
break 'l19;
}
(*(*cm.Drift.p()).at(q)) = m::maxf((*(*cm.Drift.p()).at(q)), d);
}
q += 1;
}
}
}
}
return res;

unreachable!()
}
}
/// HydroMesh.cs:502
pub static HydroMesh_RibbonDbg: Lazy<Arr<f64>> = Lazy::new(|| unsafe { HydroMesh::ParseRibbonDbg() });
impl HydroMesh {
/// HydroMesh.cs:503
#[inline]
pub unsafe fn ParseRibbonDbg() -> Arr<f64> {
let mut e: Str = terraforge_rt::par::GetEnvironmentVariable(&s!("TD_RIBBONDBG"));
if Str::IsNullOrEmpty(&e) {
return zero::<Arr<f64>>();
}
let mut v: Arr<Str> = e.Split(44u16, 0i32);
let mut ic: () = ();
return Arr::<f64>::of([terraforge_rt::text::f64_parse(&((*v.at(0i32)).clone())), terraforge_rt::text::f64_parse(&((*v.at(1i32)).clone())), terraforge_rt::text::f64_parse(&((*v.at(2i32)).clone()))]);

unreachable!()
}
/// HydroMesh.cs:511
#[inline]
pub unsafe fn RibbonDebug(x: f64, z: f64) -> bool {
((!((*HydroMesh_RibbonDbg.p()).is_null())) && ((((x - (*(*HydroMesh_RibbonDbg.p()).at(0i32))) * (x - (*(*HydroMesh_RibbonDbg.p()).at(0i32)))) + ((z - (*(*HydroMesh_RibbonDbg.p()).at(1i32))) * (z - (*(*HydroMesh_RibbonDbg.p()).at(1i32))))) < ((*(*HydroMesh_RibbonDbg.p()).at(2i32)) * (*(*HydroMesh_RibbonDbg.p()).at(2i32)))))
}
/// HydroMesh.cs:514
pub unsafe fn Decimate(r: &Ref<RiverLine>, stride: i32) -> Ref<RiverLine> {
if (stride <= 1i32) || (RiverLine::get_Count(&*(*r)) < (3i32 * stride)) {
return (*r).clone();
}
let mut keep: List<i32> = ListV::<i32>::new();
{
let mut k: i32 = 0i32;
'l1: while k < RiverLine::get_Count(&*(*r)) {
if (((k % stride) == 0i32) || (k == (RiverLine::get_Count(&*(*r)) - 1i32))) || ((!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32)) {
keep.Add(k);
}
k += 1;
}
}
let mut cnt: i32 = keep.Count();
let mut o: Ref<RiverLine> = { let mut __o2 = RiverLine::make(); (*__o2.X.p()) = Arr::<f64>::new(cnt);(*__o2.Z.p()) = Arr::<f64>::new(cnt);(*__o2.W.p()) = Arr::<f32>::new(cnt);(*__o2.Width.p()) = Arr::<f32>::new(cnt);(*__o2.Slope.p()) = Arr::<f32>::new(cnt);(*__o2.Foam.p()) = Arr::<f32>::new(cnt);(*__o2.Along.p()) = Arr::<f32>::new(cnt);(*__o2.Braid.p()) = Arr::<f32>::new(cnt);(*__o2.Curv.p()) = Arr::<f32>::new(cnt);(*__o2.Still.p()) = (*(*r).Still.p());(*__o2.ToSea.p()) = (*(*r).ToSea.p());(*__o2.JoinWidth.p()) = (*(*r).JoinWidth.p());(*__o2.SeaFade.p()) = (*(*r).SeaFade.p());(*__o2.FallId.p()) = (if !((*(*r).FallId.p()).is_null()) { Arr::<i16>::new(cnt) } else { zero::<Arr<i16>>() });__o2 };
{
let mut q: i32 = 0i32;
'l3: while q < cnt {
{
let mut k: i32 = (*keep.at(q));
(*(*o.X.p()).at(q)) = (*(*(*r).X.p()).at(k));
(*(*o.Z.p()).at(q)) = (*(*(*r).Z.p()).at(k));
(*(*o.W.p()).at(q)) = (*(*(*r).W.p()).at(k));
(*(*o.Width.p()).at(q)) = (*(*(*r).Width.p()).at(k));
(*(*o.Slope.p()).at(q)) = (*(*(*r).Slope.p()).at(k));
(*(*o.Foam.p()).at(q)) = (*(*(*r).Foam.p()).at(k));
(*(*o.Along.p()).at(q)) = (*(*(*r).Along.p()).at(k));
if !((*o.FallId.p()).is_null()) {
(*(*o.FallId.p()).at(q)) = (*(*(*r).FallId.p()).at(k));
}
}
q += 1;
}
}
return o;

unreachable!()
}
/// HydroMesh.cs:544
pub unsafe fn ExtendIntoWater(hy: &Ref<IslandHydrology>, r: &Ref<RiverLine>) -> Ref<RiverLine> {
if (*(*r).Still.p()) || (RiverLine::get_Count(&*(*r)) < 3i32) {
return (*r).clone();
}
#[inline]
unsafe fn InLake(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> bool {
let mut lm: f32 = zero::<f32>();
return (IslandHydrology::SampleGrid(&*(*hy), x, z, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lm).cast_mut(), (&mut zero::<f32>() as *mut _)) && (lm > 0.4f32));

unreachable!()
}
let mut pre: bool = InLake(hy, (*(*(*r).X.p()).at(0i32)), (*(*(*r).Z.p()).at(0i32)));
let mut e: i32 = (RiverLine::get_Count(&*(*r)) - 1i32);
let mut post: bool = (((*(*(*r).W.p()).at(e)) <= 0.1f32) || InLake(hy, (*(*(*r).X.p()).at(e)), (*(*(*r).Z.p()).at(e))));
if (!pre) && (!post) {
return (*r).clone();
}
let mut extS: f32 = m::maxf(25f32, ((*(*(*r).Width.p()).at(0i32)) * 1.6f32));
let mut extE: f32 = m::maxf(25f32, ((*(*(*r).Width.p()).at(e)) * 1.6f32));
if (*(*r).ToSea.p()) {
extE = m::maxf(60f32, ((*(*(*r).Width.p()).at(e)) * 2.5f32));
}
let mut steps: i32 = 4i32;
let mut np: i32 = (if pre { 4i32 } else { 0i32 });
let mut nq: i32 = (if post { 4i32 } else { 0i32 });
let mut cnt: i32 = ((RiverLine::get_Count(&*(*r)) + np) + nq);
let mut o: Ref<RiverLine> = { let mut __o1 = RiverLine::make(); (*__o1.X.p()) = Arr::<f64>::new(cnt);(*__o1.Z.p()) = Arr::<f64>::new(cnt);(*__o1.W.p()) = Arr::<f32>::new(cnt);(*__o1.Width.p()) = Arr::<f32>::new(cnt);(*__o1.Slope.p()) = Arr::<f32>::new(cnt);(*__o1.Foam.p()) = Arr::<f32>::new(cnt);(*__o1.Along.p()) = Arr::<f32>::new(cnt);(*__o1.Braid.p()) = Arr::<f32>::new(cnt);(*__o1.Curv.p()) = Arr::<f32>::new(cnt);(*__o1.Still.p()) = (*(*r).Still.p());(*__o1.ToSea.p()) = (*(*r).ToSea.p());(*__o1.SeaFade.p()) = (if post && (*(*r).ToSea.p()) { (extE * 1.6f32) } else { 0f32 });(*__o1.FallId.p()) = (if !((*(*r).FallId.p()).is_null()) { Arr::<i16>::new(cnt) } else { zero::<Arr<i16>>() });__o1 };
if !((*o.FallId.p()).is_null()) {
((*o.FallId.p()).clone()).Fill((-1i16));
}
let mut sx: f64 = ((*(*(*r).X.p()).at(0i32)) - (*(*(*r).X.p()).at(m::mini(2i32, e))));
let mut sz: f64 = ((*(*(*r).Z.p()).at(0i32)) - (*(*(*r).Z.p()).at(m::mini(2i32, e))));
let mut sl: f64 = m::maxd((1E-06f64), (((sx * sx) + (sz * sz)).sqrt()));
sx /= sl;
sz /= sl;
let mut ex: f64 = ((*(*(*r).X.p()).at(e)) - (*(*(*r).X.p()).at(m::maxi(0i32, (e - 2i32)))));
let mut ez: f64 = ((*(*(*r).Z.p()).at(e)) - (*(*(*r).Z.p()).at(m::maxi(0i32, (e - 2i32)))));
let mut el: f64 = m::maxd((1E-06f64), (((ex * ex) + (ez * ez)).sqrt()));
ex /= el;
ez /= el;
let mut q: i32 = 0i32;
{
let mut i: i32 = np;
'l2: while i >= 1i32 {
{
let mut d: f64 = (((extS * (i as f32)) / 4f32) as f64);
(*(*o.X.p()).at(q)) = ((*(*(*r).X.p()).at(0i32)) + (sx * d));
(*(*o.Z.p()).at(q)) = ((*(*(*r).Z.p()).at(0i32)) + (sz * d));
(*(*o.W.p()).at(q)) = (*(*(*r).W.p()).at(0i32));
(*(*o.Width.p()).at(q)) = (*(*(*r).Width.p()).at(0i32));
}
i -= 1;
q += 1;
}
}
{
let mut k: i32 = 0i32;
'l3: while k < RiverLine::get_Count(&*(*r)) {
(*(*o.X.p()).at(q)) = (*(*(*r).X.p()).at(k));
(*(*o.Z.p()).at(q)) = (*(*(*r).Z.p()).at(k));
(*(*o.W.p()).at(q)) = (*(*(*r).W.p()).at(k));
(*(*o.Width.p()).at(q)) = (*(*(*r).Width.p()).at(k));
(*(*o.Slope.p()).at(q)) = (*(*(*r).Slope.p()).at(k));
(*(*o.Foam.p()).at(q)) = (*(*(*r).Foam.p()).at(k));
if !((*o.FallId.p()).is_null()) {
(*(*o.FallId.p()).at(q)) = (*(*(*r).FallId.p()).at(k));
}
k += 1;
q += 1;
}
}
{
let mut i: i32 = 1i32;
'l4: while i <= nq {
{
let mut d: f64 = (((extE * (i as f32)) / 4f32) as f64);
(*(*o.X.p()).at(q)) = ((*(*(*r).X.p()).at(e)) + (ex * d));
(*(*o.Z.p()).at(q)) = ((*(*(*r).Z.p()).at(e)) + (ez * d));
(*(*o.W.p()).at(q)) = (*(*(*r).W.p()).at(e));
(*(*o.Width.p()).at(q)) = ((*(*(*r).Width.p()).at(e)) * (1f32 + (0.15f32 * (i as f32))));
}
i += 1;
q += 1;
}
}
{
let mut k: i32 = 1i32;
'l5: while k < cnt {
{
let mut dx: f64 = ((*(*o.X.p()).at(k)) - (*(*o.X.p()).at((k - 1i32))));
let mut dz: f64 = ((*(*o.Z.p()).at(k)) - (*(*o.Z.p()).at((k - 1i32))));
(*(*o.Along.p()).at(k)) = ((*(*o.Along.p()).at((k - 1i32))) + ((((dx * dx) + (dz * dz)).sqrt()) as f32));
}
k += 1;
}
}
return o;

unreachable!()
}
/// HydroMesh.cs:601
pub unsafe fn BuildLakes(hy: &Ref<IslandHydrology>, ax: f64, az: f64) -> Ref<MeshArrays> {
if (*(*hy).LakeLevels.p()).Length() == 0i32 {
return zero::<Ref<MeshArrays>>();
}
let mut n: i32 = (*(*hy).N.p());
let mut S: i32 = m::clampi(m::f64_i32((((*(*hy).Cell.p()) / 12f64).round_ties_even())), 2i32, 6i32);
let mut fc: f64 = ((*(*hy).Cell.p()) / (S as f64));
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField(IslandHydrology::get_MinX(&*(*hy)), IslandHydrology::get_MinZ(&*(*hy)), IslandHydrology::get_MaxX(&*(*hy)), IslandHydrology::get_MaxZ(&*(*hy)));
let mut verts: List<Vector3> = ListV::<Vector3>::new();
let mut cols: List<Color> = ListV::<Color>::new();
let mut idx: List<i32> = ListV::<i32>::new();
let mut corner: Dict<i64, i32> = DictV::<i64, i32>::new();
let mut open: HashSet<i32> = HashSetV::<i32>::new();
let mut dx: Arr<i32> = Arr::<i32>::of([1i32, (-1i32), 0i32, 0i32, 1i32, 1i32, (-1i32), (-1i32)]);
let mut dz: Arr<i32> = Arr::<i32>::of([0i32, 0i32, 1i32, (-1i32), 1i32, (-1i32), 1i32, (-1i32)]);
{
let mut lake: i32 = 0i32;
'l1: while lake < (*(*hy).LakeLevels.p()).Length() {
{
let mut level: f32 = (*(*(*hy).LakeLevels.p()).at(lake));
let mut id: u16 = ((lake + 1i32) as u16);
corner.Clear();
let mut cells: HashSet<i32> = HashSetV::<i32>::new();
{
let mut c: i32 = 0i32;
'l2: while c < (*(*hy).Lake.p()).Length() {
'c2: {
if ((*(*(*hy).Lake.p()).at(c)) as i32) != (id as i32) {
break 'c2;
}
cells.Add(c);
let mut x: i32 = (c % n);
let mut z: i32 = (c / n);
{
let mut k: i32 = 0i32;
'l3: while k < 8i32 {
{
let mut nx: i32 = (x + (*dx.at(k)));
let mut nz: i32 = (z + (*dz.at(k)));
if (((nx >= 0i32) && (nz >= 0i32)) && (nx < n)) && (nz < n) {
cells.Add(((nz * n) + nx));
}
}
k += 1;
}
}
}
c += 1;
}
}
#[inline]
unsafe fn V(n: i32, S: i32, corner: &Dict<i64, i32>, hy: &Ref<IslandHydrology>, fc: f64, level: f32, verts: &List<Vector3>, ax: f64, az: f64, cols: &List<Color>, open: &HashSet<i32>, field: &Ref<TerrainSampler_Field>, fi: i64, fj: i64) -> i32 {
let mut key: i64 = ((fj * (((n as i64) * (S as i64)) + 1i64)) + fi);
let mut vi: i32 = zero::<i32>();
if (*corner).TryGetValue(&key, (&raw const vi).cast_mut()) {
return vi;
}
let mut x: f64 = ((*(*hy).X0.p()) + ((fi as f64) * fc));
let mut z: f64 = ((*(*hy).Z0.p()) + ((fj as f64) * fc));
let mut lm0: f32 = zero::<f32>();
let mut ln0: f32 = zero::<f32>();
let mut gh0: f32 = zero::<f32>();
IslandHydrology::SampleGrid_2(&*(*hy), x, z, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lm0).cast_mut(), (&mut zero::<f32>() as *mut _), (&raw const ln0).cast_mut(), (&raw const gh0).cast_mut());
if lm0 > 0.999f32 {
let mut gi: f32 = HydroMesh::SampleGridHeight(hy, x, z);
if (level - gi) > 4f32 {
vi = (*verts).Count();
(*verts).Add(HydroMesh::G(x, level, z, ax, az));
(*cols).Add(Color::new(0f32, 1f32, m::clampf(((level - gi) / 30f32), 0f32, 1f32), 0f32));
(*corner).set(key, vi);
(*open).Add(vi);
return vi;
}
}
let mut t: f32 = TerrainSampler::Sample_3(field, x, z, true, (&mut zero::<i32>() as *mut _), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _), false);
let mut sd: f32 = (level - t);
let mut vis: f32 = HydroMesh::Smooth((-0.2f32), 0.5f32, sd);
let mut lmk: f32 = zero::<f32>();
IslandHydrology::SampleGrid(&*(*hy), x, z, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lmk).cast_mut(), (&mut zero::<f32>() as *mut _));
let mut y: f32 = level;
let mut tr: f32 = t;
let mut wl: f32 = zero::<f32>();
IslandHydrology::SampleRivers(&*(*hy), x, z, (&raw const tr).cast_mut(), (&mut zero::<f32>() as *mut _), (&raw const wl).cast_mut());
vis *= (if wl == f32::NEG_INFINITY { HydroMesh::Smooth(0.01f32, 0.05f32, lmk) } else { HydroMesh::Smooth(0.1f32, 0.45f32, lmk) });
if (!(wl == f32::NEG_INFINITY)) && (wl < (level - 0.05f32)) {
let mut tf: f32 = TerrainSampler::Sample_3(field, x, z, true, (&mut zero::<i32>() as *mut _), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _), true);
y = wl;
vis = (HydroMesh::Smooth((-0.1f32), 0.4f32, (wl - tf)) * HydroMesh::Smooth(0.02f32, 0.3f32, lmk));
sd = (wl - tf);
}
vi = (*verts).Count();
(*verts).Add(HydroMesh::G(x, y, z, ax, az));
(*cols).Add(Color::new(0f32, vis, m::clampf((m::maxf(0f32, sd) / 30f32), 0f32, 1f32), 0f32));
(*corner).set(key, vi);
return vi;

unreachable!()
}
{
let __a4 = &cells;
let mut __i4 = -1i32;
'l4: loop {
__i4 = __a4.next(__i4);
if __i4 < 0 { break; }
let mut c: i32 = (*__a4.key(__i4));
let mut i0: i64 = (((c % n) as i64) * (S as i64));
let mut j0: i64 = (((c / n) as i64) * (S as i64));
{
let mut qa: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, i0, j0);
let mut qb: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, (i0 + (S as i64)), j0);
let mut qc: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, i0, (j0 + (S as i64)));
let mut qd: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, (i0 + (S as i64)), (j0 + (S as i64)));
if ((open.Contains(&qa) && open.Contains(&qb)) && open.Contains(&qc)) && open.Contains(&qd) {
idx.Add(qa);
idx.Add(qc);
idx.Add(qb);
idx.Add(qb);
idx.Add(qc);
idx.Add(qd);
continue 'l4;
}
}
{
let mut sj: i32 = 0i32;
'l5: while sj < S {
{
{
let mut si: i32 = 0i32;
'l6: while si < S {
'c6: {
let mut a: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, (i0 + (si as i64)), (j0 + (sj as i64)));
let mut b: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, ((i0 + (si as i64)) + 1i64), (j0 + (sj as i64)));
let mut cc: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, (i0 + (si as i64)), ((j0 + (sj as i64)) + 1i64));
let mut d: i32 = V(n, S, &corner, hy, fc, level, &verts, ax, az, &cols, &open, &field, ((i0 + (si as i64)) + 1i64), ((j0 + (sj as i64)) + 1i64));
if ((((*cols.at(a)).G + (*cols.at(b)).G) + (*cols.at(cc)).G) + (*cols.at(d)).G) <= 0f32 {
break 'c6;
}
idx.Add(a);
idx.Add(cc);
idx.Add(b);
idx.Add(b);
idx.Add(cc);
idx.Add(d);
}
si += 1;
}
}
}
sj += 1;
}
}
}
}
}
lake += 1;
}
}
let mut normals: Arr<Vector3> = Arr::<Vector3>::new(verts.Count());
(normals.clone()).Fill(Vector3::Up);
return { let mut __o7 = MeshArrays::make(); (*__o7.Vertices.p()) = verts.ToArray();(*__o7.Normals.p()) = normals.clone();(*__o7.Colors.p()) = cols.ToArray();(*__o7.Custom1.p()) = Arr::<u8>::new((verts.Count() * 4i32));(*__o7.Indices.p()) = idx.ToArray();__o7 };

unreachable!()
}
/// HydroMesh.cs:711
#[inline]
pub unsafe fn SampleGridHeight(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> f32 {
let mut n: i32 = (*(*hy).N.p());
let mut fx: f64 = (((x - (*(*hy).X0.p())) / (*(*hy).Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*(*hy).Z0.p())) / (*(*hy).Cell.p())) - 0.5f64);
let mut i: i32 = m::clampi(m::f64_i32(fx), 0i32, (n - 2i32));
let mut j: i32 = m::clampi(m::f64_i32(fz), 0i32, (n - 2i32));
let mut tx: f32 = (m::clampd((fx - (i as f64)), 0f64, 1f64) as f32);
let mut tz: f32 = (m::clampd((fz - (j as f64)), 0f64, 1f64) as f32);
let mut c: i32 = ((j * n) + i);
let mut a: f32 = ((*(*(*hy).Height.p()).at(c)) + (((*(*(*hy).Height.p()).at((c + 1i32))) - (*(*(*hy).Height.p()).at(c))) * tx));
let mut b: f32 = ((*(*(*hy).Height.p()).at((c + n))) + (((*(*(*hy).Height.p()).at(((c + n) + 1i32))) - (*(*(*hy).Height.p()).at((c + n)))) * tx));
return (a + ((b - a) * tz));

unreachable!()
}
/// HydroMesh.cs:723
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// HydroMesh.cs:734
pub unsafe fn BuildPools(hy: &Ref<IslandHydrology>, ax: f64, az: f64) -> Ref<MeshArrays> {
let mut m_: i32 = (*(*hy).Falls.p()).Count();
if m_ == 0i32 {
return zero::<Ref<MeshArrays>>();
}
#[inline]
unsafe fn Res(f: *mut Waterfall) -> (i32, i32) {
(if ((*f).PoolR < 14f32) && (Waterfall::get_Height(f) < 20f32) { (16i32, 3i32) } else { (32i32, 5i32) })
}
let mut total: i32 = 0i32;
let mut start: Arr<i32> = Arr::<i32>::new(m_);
{
let mut i: i32 = 0i32;
'l1: while i < m_ {
{
(*start.at(i)) = total;
let __t2 = Res((&raw const (*(*(*hy).Falls.p()).at(i))).cast_mut()); let mut sg: i32 = __t2.0;
let mut rg: i32 = __t2.1;

total += 1i32 + (sg * rg);
}
i += 1;
}
}
let mut verts: Arr<Vector3> = Arr::<Vector3>::new(total);
let mut norms: Arr<Vector3> = Arr::<Vector3>::new(total);
let mut cols: Arr<Color> = Arr::<Color>::new(total);
let mut uv: Arr<Vector2> = Arr::<Vector2>::new(total);
let mut uv2: Arr<Vector2> = Arr::<Vector2>::new(total);
let mut idx: List<i32> = ListV::<i32>::cap((total * 6i32));
{
let mut i: i32 = 0i32;
'l3: while i < m_ {
{
let mut f: Waterfall = (*(*(*hy).Falls.p()).at(i));
let __t4 = Res((&raw const f).cast_mut()); let mut Seg: i32 = __t4.0;
let mut Rings: i32 = __t4.1;

let mut b: i32 = (*start.at(i));
let mut R: f32 = ((f.PoolR * 1.18f32) + 2f32);
let mut y: f32 = (f.Bottom + 0.04f32);
#[inline]
unsafe fn Set(verts: &Arr<Vector3>, y: f32, ax: f64, az: f64, norms: &Arr<Vector3>, f: Waterfall, cols: &Arr<Color>, uv: &Arr<Vector2>, uv2: &Arr<Vector2>, R: f32, v: i32, x: f64, z: f64, rr: f32) {
(*(*verts).at(v)) = HydroMesh::G(x, y, z, ax, az);
(*(*norms).at(v)) = Vector3::Up;
let mut fx: f64 = (x - f.FootX);
let mut fz: f64 = (z - f.FootZ);
let mut dFoot: f32 = ((((fx * fx) + (fz * fz)).sqrt()) as f32);
(*(*cols).at(v)) = Color::new(0f32, m::clampf((1.1f32 - (dFoot / (f.PoolR * 1.1f32))), 0.2f32, 1f32), 0.5f32, 1f32);
(*(*uv).at(v)) = Vector2::new((fx as f32), ((-fz) as f32));
let mut cx: f64 = (x - f.PoolX);
let mut cz: f64 = (z - f.PoolZ);
(*(*uv2).at(v)) = Vector2::new(R, ((IslandHydrology::PoolRadiusAt((&raw const f).cast_mut(), x, z) - 0.6f32) - ((((cx * cx) + (cz * cz)).sqrt()) as f32)));
}
Set(&verts, y, ax, az, &norms, f, &cols, &uv, &uv2, R, b, f.PoolX, f.PoolZ, 0f32);
{
let mut ring: i32 = 1i32;
'l5: while ring <= Rings {
{
{
let mut s_: i32 = 0i32;
'l6: while s_ < Seg {
{
let mut ang: f64 = (((s_ as f64) * 6.283185307179586f64) / (Seg as f64));
let mut rr: f32 = ((R * (ring as f32)) / (Rings as f32));
Set(&verts, y, ax, az, &norms, f, &cols, &uv, &uv2, R, (((b + 1i32) + ((ring - 1i32) * Seg)) + s_), (f.PoolX + (m::cos(ang) * (rr as f64))), (f.PoolZ + (m::sin(ang) * (rr as f64))), rr);
}
s_ += 1;
}
}
}
ring += 1;
}
}
{
let mut s_: i32 = 0i32;
'l7: while s_ < Seg {
{
let mut s1: i32 = ((s_ + 1i32) % Seg);
idx.Add(b);
idx.Add(((b + 1i32) + s1));
idx.Add(((b + 1i32) + s_));
}
s_ += 1;
}
}
{
let mut ring: i32 = 1i32;
'l8: while ring < Rings {
{
{
let mut s_: i32 = 0i32;
'l9: while s_ < Seg {
{
let mut s1: i32 = ((s_ + 1i32) % Seg);
let mut a0: i32 = (((b + 1i32) + ((ring - 1i32) * Seg)) + s_);
let mut a1: i32 = (((b + 1i32) + ((ring - 1i32) * Seg)) + s1);
let mut c0: i32 = (((b + 1i32) + (ring * Seg)) + s_);
let mut c1: i32 = (((b + 1i32) + (ring * Seg)) + s1);
idx.Add(a0);
idx.Add(a1);
idx.Add(c0);
idx.Add(a1);
idx.Add(c1);
idx.Add(c0);
}
s_ += 1;
}
}
}
ring += 1;
}
}
}
i += 1;
}
}
return { let mut __o10 = MeshArrays::make(); (*__o10.Vertices.p()) = verts.clone();(*__o10.Normals.p()) = norms.clone();(*__o10.Colors.p()) = cols.clone();(*__o10.Uv.p()) = uv.clone();(*__o10.Uv2.p()) = uv2.clone();(*__o10.Custom1.p()) = Arr::<u8>::new((verts.Length() * 4i32));(*__o10.Indices.p()) = idx.ToArray();__o10 };

unreachable!()
}
/// HydroMesh.cs:793
pub unsafe fn BuildMist(hy: &Ref<IslandHydrology>, ax: f64, az: f64) -> Ref<MeshArrays> {
let mut m_: i32 = (*(*hy).Mists.p()).Count();
if m_ == 0i32 {
return zero::<Ref<MeshArrays>>();
}
let mut verts: Arr<Vector3> = Arr::<Vector3>::new((m_ * 4i32));
let mut norms: Arr<Vector3> = Arr::<Vector3>::new((m_ * 4i32));
let mut uv: Arr<Vector2> = Arr::<Vector2>::new((m_ * 4i32));
let mut uv2: Arr<Vector2> = Arr::<Vector2>::new((m_ * 4i32));
let mut idx: Arr<i32> = Arr::<i32>::new((m_ * 6i32));
{
let mut i: i32 = 0i32;
'l1: while i < m_ {
{
let mut p: MistPoint = (*(*(*hy).Mists.p()).at(i));
let mut c: Vector3 = HydroMesh::G(p.X, p.Y, p.Z, ax, az);
let mut phase: f32 = ((((p.X * 0.013f64) + (p.Z * 0.007f64)) % 1f64) as f32);
{
let mut k: i32 = 0i32;
'l2: while k < 4i32 {
(*verts.at(((i * 4i32) + k))) = c;
(*norms.at(((i * 4i32) + k))) = Vector3::Up;
(*uv.at(((i * 4i32) + k))) = Vector2::new(((k & 1i32) as f32), ((k >> 1i32) as f32));
(*uv2.at(((i * 4i32) + k))) = Vector2::new((p.Size), phase);
k += 1;
}
}
let mut b: i32 = (i * 4i32);
(*idx.at(((i * 6i32) + 0i32))) = b;
(*idx.at(((i * 6i32) + 1i32))) = (b + 1i32);
(*idx.at(((i * 6i32) + 2i32))) = (b + 2i32);
(*idx.at(((i * 6i32) + 3i32))) = (b + 1i32);
(*idx.at(((i * 6i32) + 4i32))) = (b + 3i32);
(*idx.at(((i * 6i32) + 5i32))) = (b + 2i32);
}
i += 1;
}
}
return { let mut __o3 = MeshArrays::make(); (*__o3.Vertices.p()) = verts.clone();(*__o3.Normals.p()) = norms.clone();(*__o3.Uv.p()) = uv.clone();(*__o3.Uv2.p()) = uv2.clone();(*__o3.Indices.p()) = idx.clone();__o3 };

unreachable!()
}
}
