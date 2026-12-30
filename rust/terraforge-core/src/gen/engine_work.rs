//! World/EngineWork.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// EngineWork.cs:16
pub struct EngineWork {}

/// EngineWork.cs:20
pub struct EngineWork_NodeResult {
pub Data: F<Ref<TerrainNodeData>>,
pub Arrays: F<Ref<MeshArrays>>,
pub OccVertices: F<Arr<Vector3>>,
pub OccIndices: F<Arr<i32>>,
pub Cached: F<bool>,
pub Stale: F<bool>,
pub SampleMs: F<f64>,
pub MeshMs: F<f64>,
}
impl Body for EngineWork_NodeResult {
fn mark(&self, r: &mut Region) { self.Data.mark(r); self.Arrays.mark(r); self.OccVertices.mark(r); self.OccIndices.mark(r); }
}
impl EngineWork_NodeResult {
pub unsafe fn make() -> Ref<EngineWork_NodeResult> {
let __o: Ref<EngineWork_NodeResult> = Ref::new(zero());
__o
}
}

impl EngineWork {
/// EngineWork.cs:34
pub unsafe fn Node(cx: f64, cz: f64, size: f64, n: i32, occluder: i32, slowMs: i32, whole: bool) -> Ref<EngineWork_NodeResult> {
let mut res: Ref<EngineWork_NodeResult> = EngineWork_NodeResult::make();
let mut t0: i64 = terraforge_rt::par::GetTimestamp();
let mut epoch: i32 = TerrainSampler::get_Epoch();
let mut file: Str = NodeCache::PathFor(cx, cz, size, n);
let mut data: Ref<TerrainNodeData> = NodeCache::TryLoad(&file);
(*res.Cached.p()) = (!(data.is_null()));
if (data.is_null()) {
data = TerrainBuilders::BuildNode(cx, cz, size, n);
if slowMs > 0i32 {
terraforge_rt::par::Sleep(slowMs);
}
if TerrainSampler::get_Epoch() == epoch {
NodeCache::Save(&data, &file);
} else {
(*res.Stale.p()) = true;
}
}
TerrainBuilders::CarvePlaces(&data);
TerrainBuilders::PaintPlaces(&data);
(*res.SampleMs.p()) = TimeSpan::since(t0).TotalMilliseconds();
let mut t1: i64 = terraforge_rt::par::GetTimestamp();
if !(*data.IsEmpty.p()) {
put_in(&raw mut (*res.Arrays.p()), res.is_shared(), TerrainNodeMesh::Build(&data));
if occluder > 0i32 {
let __t1 = TerrainNodeMesh::Occluder(&((*res.Arrays.p()).clone()), n, occluder); put_in(&raw mut (*res.OccVertices.p()), res.is_shared(), __t1.0.clone()); put_in(&raw mut (*res.OccIndices.p()), res.is_shared(), __t1.1.clone()); 
}
}
(*res.MeshMs.p()) = TimeSpan::since(t1).TotalMilliseconds();
if !whole {
TerrainNodeData::KeepBounds(&*data);
}
put_in(&raw mut (*res.Data.p()), res.is_shared(), data.clone());
return res;

unreachable!()
}
/// EngineWork.cs:74
#[inline]
pub unsafe fn Depths(minX: f64, minZ: f64, res: i32, cell: f64) -> Arr<f32> {
TerrainBuilders::BuildHeightMap(minX, minZ, res, cell)
}
/// EngineWork.cs:77
#[inline]
pub unsafe fn Water(gx: i32, gz: i32, ax: f64, az: f64) -> Ref<HydroMesh_Result> {
let mut hy: Ref<IslandHydrology> = HydrologySystem::Get(gx, gz);
return (if (hy.is_null()) { zero::<Ref<HydroMesh_Result>>() } else { HydroMesh::Build(&hy, ax, az) });

unreachable!()
}
}
/// EngineWork.cs:85
pub static EngineWork__species: F<List<Ref<VegSpecies>>> = F::new(unsafe { std::mem::zeroed() });
impl EngineWork {
/// EngineWork.cs:87
#[inline]
pub unsafe fn Species(list: &List<Ref<VegSpecies>>) {
EngineWork__species.put((*list).clone());
}
/// EngineWork.cs:90
#[inline]
pub unsafe fn Plants(layer: i32, x0: f64, z0: f64, size: f64, spacing: f64) -> Ref<VegetationPlacement_Result> {
(if ((*EngineWork__species.p()).is_null()) { zero::<Ref<VegetationPlacement_Result>>() } else { VegetationPlacement::Place(&Seq::of_list(&((*EngineWork__species.p()).clone())), layer, x0, z0, size, spacing) })
}
/// EngineWork.cs:94
#[inline]
pub unsafe fn Climate(gx: i32, gz: i32) -> Arr<u8> {
let mut hy: Ref<IslandHydrology> = HydrologySystem::Get(gx, gz);
return (if (hy.is_null()) { zero::<Arr<u8>>() } else { ForestClimate::Work(&hy) });

unreachable!()
}
/// EngineWork.cs:101
#[inline]
pub unsafe fn Wild(ix: i64, iz: i64) -> Ref<NaturePlacement_Square> {
NaturePlacement::Place(ix, iz)
}
/// EngineWork.cs:104
#[inline]
pub unsafe fn WildMesh(chunk: &Ref<KitChunk>, ring: i32, q: i32) -> Ref<MeshArrays> {
KitMesher::Build(chunk, 1i32, (if ring == 0i32 { q } else { (-1i32) }), &EngineWork::NatLevel(ring), false)
}
/// EngineWork.cs:107
#[inline]
pub unsafe fn NatLevel(ring: i32) -> Dl<dyn Fn(&KitInst) -> i32> {
#[inline]
unsafe fn Tall(it: *mut KitInst, p: *mut Ref<MegaPack_Item>) -> bool {
(*p) = TownKit::PackItem((*it).Piece);
return NaturePlacement::IsFar(&((*p).clone()), ((*it).Xf.Basis.Y()).Length());

unreachable!()
}
return { let __w1 = ring; if (__w1 == 0i32) { { Dl::<dyn Fn(&KitInst) -> i32>::new(std::sync::Arc::new(move |it: &KitInst| -> i32 { (if Tall((&raw const (*it)).cast_mut(), (&mut zero::<Ref<MegaPack_Item>>() as *mut _)) { (-1i32) } else { 0i32 })
 })) } } else if (__w1 == 1i32) { { Dl::<dyn Fn(&KitInst) -> i32>::new(std::sync::Arc::new(move |it: &KitInst| -> i32 { let mut p: Ref<MegaPack_Item> = zero::<Ref<MegaPack_Item>>();
return (if Tall((&raw const (*it)).cast_mut(), (&raw const p).cast_mut()) { (-1i32) } else { (if MegaPack_Item::Triangles(&*p, 1i32) > 0i32 { 1i32 } else { 2i32 }) });

unreachable!()
 })) } } else if (__w1 == 2i32) { { Dl::<dyn Fn(&KitInst) -> i32>::new(std::sync::Arc::new(move |it: &KitInst| -> i32 { let mut p: Ref<MegaPack_Item> = zero::<Ref<MegaPack_Item>>();
return (if (Tall((&raw const (*it)).cast_mut(), (&raw const p).cast_mut()) || MegaPack_Item::Has(&*p, &s!("small"))) || (MegaPack_Item::Triangles(&*p, 2i32) == 0i32) { (-1i32) } else { 2i32 });

unreachable!()
 })) } } else { { Dl::<dyn Fn(&KitInst) -> i32>::new(std::sync::Arc::new(move |it: &KitInst| -> i32 { (if Tall((&raw const (*it)).cast_mut(), (&mut zero::<Ref<MegaPack_Item>>() as *mut _)) { (ring - 3i32) } else { (-1i32) })
 })) } } };

unreachable!()
}
/// EngineWork.cs:473
#[inline]
pub unsafe fn Settings(rivers: bool, proportions: bool, rich: bool, climate: bool, realForests: bool, stands: bool, treeDensity: f32, blendworks: bool) {
(*IslandHydrology_TrialRivers.p()) = rivers;
(*RealProportions_On.p()) = proportions;
(*RichDecor_On.p()) = rich;
(*ForestClimate_On.p()) = climate;
(*VegetationPlacement_RealForests.p()) = realForests;
(*VegetationPlacement_Stands.p()) = stands;
(*VegetationPlacement_TreeDensity.p()) = treeDensity;
(*WorldManager_BlendworksTrial.p()) = blendworks;
}
}
