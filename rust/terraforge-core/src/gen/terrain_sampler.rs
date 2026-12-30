//! Logic/TerrainSampler.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// TerrainSampler.cs:22
pub struct TerrainSampler {}

/// TerrainSampler.cs:24
pub static TerrainSampler_HScale: F<f32> = F::new(1f32);
/// TerrainSampler.cs:25
pub static TerrainSampler_VScale: F<f32> = F::new(1f32);
/// TerrainSampler.cs:26
pub static TerrainSampler_CoastScale: F<f32> = F::new(1f32);
/// TerrainSampler.cs:27
pub static TerrainSampler_DetailAmount: F<f32> = F::new(0.0);
impl TerrainSampler {
/// TerrainSampler.cs:29
#[inline]
pub unsafe fn get_FloorDepth() -> f32 {
((-2f32) * (*TerrainSampler_VScale.p()))
}
/// TerrainSampler.cs:30
#[inline]
pub unsafe fn get_CellSize() -> f32 {
(100f32 * (*TerrainSampler_HScale.p()))
}
}
/// TerrainSampler.cs:33
pub static TerrainSampler_CellCache: Lazy<CDict<(i32, i32), (Ref<TerrainSampler_CellIsland>, i32)>> = Lazy::new(|| unsafe { CDictV::<(i32, i32), (Ref<TerrainSampler_CellIsland>, i32)>::new() });
/// TerrainSampler.cs:35
pub struct TerrainSampler_CellIsland {
pub Ox: F<f32>,
pub Oz: F<f32>,
pub Bound: F<f32>,
pub BoundSq: F<f32>,
pub Fn: F<Dl<dyn Fn(f32, f32) -> f32>>,
pub HeightScale: F<f32>,
pub Surface: F<IslandSurface>,
pub Gx: F<i32>,
pub Gz: F<i32>,
pub CenterX: F<f64>,
pub CenterZ: F<f64>,
pub RadiusWorld: F<f64>,
pub Stretch: F<f32>,
pub Relief: F<Ref<SkeletonRelief>>,
pub GrainMul: F<Arr<f32>>,
pub GrainX0: F<f64>,
pub GrainZ0: F<f64>,
pub GrainN: F<i32>,
pub Hydro: VF<Ref<IslandHydrology>>,
pub HydroRequested: F<i32>,
pub Epoch: F<i32>,
}
impl Body for TerrainSampler_CellIsland {
fn mark(&self, r: &mut Region) { self.Fn.mark(r); self.Relief.mark(r); self.GrainMul.mark(r); self.Hydro.mark(r); }
}
impl TerrainSampler_CellIsland {
pub unsafe fn make() -> Ref<TerrainSampler_CellIsland> {
let __o: Ref<TerrainSampler_CellIsland> = Ref::new(zero());
*__o.Stretch.p() = 1f32;
__o
}
}

impl TerrainSampler {
/// TerrainSampler.cs:61
#[inline]
pub unsafe fn get_Epoch() -> i32 {
(*TerrainSampler__epoch.p())
}
}
/// TerrainSampler.cs:62
pub static TerrainSampler__epoch: F<i32> = F::new(0);
/// TerrainSampler.cs:65
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TerrainSampler_HydroInfo {
pub Ice: f32,
pub Wet: f32,
pub Bar: f32,
pub WaterLevel: f32,
pub Flow: f32,
pub BankLevel: f32,
pub CliffTop: f32,
pub Missing: bool,
pub MissingGx: i32,
pub MissingGz: i32,
}
impl Val for TerrainSampler_HydroInfo {
const PLAIN: bool = true;
}
impl TerrainSampler_HydroInfo {
pub unsafe fn make() -> TerrainSampler_HydroInfo {
let mut __o: TerrainSampler_HydroInfo = zero();
__o
}
}

impl TerrainSampler_HydroInfo {
/// TerrainSampler.cs:79
#[inline]
pub unsafe fn get_MissingKey(this: *mut TerrainSampler_HydroInfo) -> i64 {
TerrainSampler::IslandKey((*this).MissingGx, (*this).MissingGz)
}
}
/// TerrainSampler.cs:83
pub struct TerrainSampler_Field {
pub Islands: F<Arr<Ref<TerrainSampler_CellIsland>>>,
pub Surfaces: F<Arr<IslandSurface>>,
}
impl Body for TerrainSampler_Field {
fn mark(&self, r: &mut Region) { self.Islands.mark(r); self.Surfaces.mark(r); }
}
impl TerrainSampler_Field {
pub unsafe fn make() -> Ref<TerrainSampler_Field> {
let __o: Ref<TerrainSampler_Field> = Ref::new(zero());
__o
}
}

impl TerrainSampler_Field {
/// TerrainSampler.cs:87
#[inline]
pub unsafe fn get_IsEmpty(this: &TerrainSampler_Field) -> bool {
((*this.Islands.p()).Length() == 0i32)
}
}
impl TerrainSampler {
/// TerrainSampler.cs:90
#[inline]
pub unsafe fn get_DefaultSurface() -> IslandSurface {
{ let mut __o1 = zero::<IslandSurface>(); __o1.stepHeight = (0.2f32 * (*TerrainSampler_CoastScale.p()));__o1.beachScale = 1.2f32;__o1.vegetationHeight = TerrainSampler::AltitudeCurve(4f32);__o1.maxHexHeight = 0f32;__o1.grassThresh = 0.65f32;__o1.maxSlope = 0.45f32;__o1.sandbank = false;__o1 }
}
/// TerrainSampler.cs:108
#[inline]
pub unsafe fn Invalidate() {
{ interlocked_i32(TerrainSampler__epoch.p()).fetch_add(1, SeqCst).wrapping_add(1); };
}
/// TerrainSampler.cs:111
pub unsafe fn Configure(hScale: f32, vScale: f32) {
TerrainSampler::Invalidate();
HydrologySystem::Reset(((m::maxf(1f32, hScale) >= 30f32) && (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_NO_HYDRO")) != s!("1"))));
(*TerrainSampler_HScale.p()) = m::maxf(1f32, hScale);
(*TerrainSampler_VScale.p()) = m::maxf(1f32, vScale);
(*TerrainSampler_CoastScale.p()) = m::minf((*TerrainSampler_VScale.p()), 3f32);
(*TerrainSampler_DetailAmount.p()) = m::clampf((((*TerrainSampler_HScale.p()) - 1f32) / 30f32), 0f32, 1f32);
(*TerrainSampler_CellCache.p()).Clear();
TerrainSampler::BuildInverseAltitude();
TerrainSampler::Invalidate();
();
if TerrainSampler::get_ReliefTrialOn() {
let mut s_: WorldSeed = IslandSystem::GetCurrentSeed();
crate::hand::SkeletonRelief_Begin(s_.x, s_.y);
}
}
/// TerrainSampler.cs:134
#[inline]
pub unsafe fn GetCellIsland(cgx: i32, cgz: i32) -> Ref<TerrainSampler_CellIsland> {
let mut epoch: i32 = (*TerrainSampler__epoch.p());
let mut cached: (Ref<TerrainSampler_CellIsland>, i32) = zero::<(Ref<TerrainSampler_CellIsland>, i32)>();
if (*TerrainSampler_CellCache.p()).TryGetValue(&(cgx, cgz), (&raw const cached).cast_mut()) && (cached.1 == epoch) {
return cached.0.clone();
}
let mut result: Ref<TerrainSampler_CellIsland> = TerrainSampler::MakeCellIsland(cgx, cgz, epoch);
let mut sc: (i32, i32) = zero::<(i32, i32)>();
if ((((!(result.is_null())) && TerrainSampler::get_ReliefTrialOn()) && { let __m1 = (*IslandSystem_StartCell.p()); (__m1.has && { sc = __m1.v; true }) }) && (sc.0 == cgx)) && (sc.1 == cgz) {
TerrainSampler::AttachRelief(&result);
}
(*TerrainSampler_CellCache.p()).set((cgx, cgz), (result.clone(), epoch));
return result;

unreachable!()
}
/// TerrainSampler.cs:152
pub unsafe fn StartGameRelief(coarse: f64, cx: *mut f64, cz: *mut f64, halfM: *mut f64) -> Dl<dyn Fn(f64, f64) -> f32> {
(*cx) = { let __v1 = { let __v2 = 0f64; (*halfM) = __v2; __v2 }; (*cz) = __v1; __v1 };
let mut sc: (i32, i32) = zero::<(i32, i32)>();
if ((*TerrainSampler_HScale.p()) < 30f32) || { let __m3 = (*IslandSystem_StartCell.p()); (!(__m3.has && { sc = __m3.v; true })) } {
return zero::<Dl<dyn Fn(f64, f64) -> f32>>();
}
let mut isl: Ref<TerrainSampler_CellIsland> = TerrainSampler::MakeCellIsland(sc.0, sc.1, (*TerrainSampler__epoch.p()));
if (isl.is_null()) {
return zero::<Dl<dyn Fn(f64, f64) -> f32>>();
}
(*cx) = (*isl.CenterX.p());
(*cz) = (*isl.CenterZ.p());
(*halfM) = ((((*isl.Bound.p()) as f64) * ((*TerrainSampler_HScale.p()) as f64)) + 3000f64);
let mut k: f32 = (coarse as f32);
return { let isl = isl.clone(); Dl::<dyn Fn(f64, f64) -> f32>::new(std::sync::Arc::new(move |x: f64, z: f64| -> f32 { let mut h: f32 = TerrainSampler::BaseOf(&isl, x, z);
if ((k > 0f32) && (h > 0.5f32)) && ((*TerrainSampler_DetailAmount.p()) > 0f32) {
h += k * TerrainSampler::DetailCoarse(x, z, h);
}
return h;

unreachable!()
 })) };

unreachable!()
}
/// TerrainSampler.cs:192
pub unsafe fn MakeCellIsland(cgx: i32, cgz: i32, epoch: i32) -> Ref<TerrainSampler_CellIsland> {
let mut p: Ref<WorldParams> = IslandSystem::GetCurrentParams();
let mut seed: WorldSeed = IslandSystem::GetCurrentSeed();
let mut result: Ref<TerrainSampler_CellIsland> = zero::<Ref<TerrainSampler_CellIsland>>();
let mut cell: CellClassification_CellInfo = CellClassification::GetCellInfoAt(cgx, cgz, &p, seed);
if CellClassification::IsLand(cell.type_) {
let mut parent: Ref<MegaIslandSystem_MegaIslandInfo> = MegaIslandSystem::FindParentMegaIsland(cgx, cgz, &p, seed);
if ((parent.is_null())) || (((*parent.centerGx.p()) == cgx) && ((*parent.centerGz.p()) == cgz)) {
let mut half: i32 = ((*p.gridSize.p()) / 2i32);
let mut island: Ref<IslandSystem_IslandResult> = IslandSystem::GetIslandDataAt(cgx, cgz);
let mut lp: IslandLocalParams = (*island.localParams.p());
let mut mega: Ref<MegaIslandSystem_MegaIslandInfo> = MegaIslandSystem::GetMegaIslandCenterInfo(cgx, cgz, &p, seed);
let mut fn_: Dl<dyn Fn(f32, f32) -> f32> = (*island.baseHeightFn.p()).clone();
let mut stretch: f32 = 1f32;
if (*GenExperiments_Elongate.p()) {
let mut e: f32 = (1.6f32 + (0.8f32 * TerrainSampler::Hash((cgx as i64), (cgz as i64), 1771u32)));
let mut th: f32 = (3.1415927f32 * TerrainSampler::Hash((cgx as i64), (cgz as i64), 1773u32));
let mut a: f32 = e.sqrt();
let mut ca: f32 = m::cosf(th);
let mut sa: f32 = m::sinf(th);
let mut f0: Dl<dyn Fn(f32, f32) -> f32> = fn_.clone();
fn_ = { let f0 = f0.clone(); Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(move |lx: f32, lz: f32| -> f32 { let mut u: f32 = (((lx * ca) + (lz * sa)) / a);
let mut v: f32 = ((((-lx) * sa) + (lz * ca)) * a);
return (f0.f())(((u * ca) - (v * sa)), ((u * sa) + (v * ca)));

unreachable!()
 })) };
stretch = a;
}
let mut bound: f32 = (((1.6f32 * lp.radius) + 15f32) * stretch);
let mut vegH: f32 = TerrainSampler::AltitudeCurve((lp.vegetationHeight * (if TerrainSampler::get_UseAltitudeCurve() { 2.1f32 } else { 1f32 })));
let mut digTop: f32 = (if TerrainSampler::get_UseAltitudeCurve() { m::maxf(TerrainSampler::AltitudeCurve(lp.maxHexHeight), (0.75f32 * vegH)) } else { TerrainSampler::AltitudeCurve(lp.maxHexHeight) });
result = { let mut __o1 = TerrainSampler_CellIsland::make(); (*__o1.Ox.p()) = (((cgx - half) as f32) * 100f32);(*__o1.Oz.p()) = (((cgz - half) as f32) * 100f32);(*__o1.Bound.p()) = bound;(*__o1.BoundSq.p()) = (bound * bound);(*__o1.Fn.p()) = fn_.clone();(*__o1.Stretch.p()) = stretch;(*__o1.Gx.p()) = cgx;(*__o1.Gz.p()) = cgz;(*__o1.Epoch.p()) = epoch;(*__o1.CenterX.p()) = ((((cgx - half) as f64) * 100f64) * ((*TerrainSampler_HScale.p()) as f64));(*__o1.CenterZ.p()) = ((((cgz - half) as f64) * 100f64) * ((*TerrainSampler_HScale.p()) as f64));(*__o1.RadiusWorld.p()) = (((lp.radius) as f64) * ((*TerrainSampler_HScale.p()) as f64));(*__o1.HeightScale.p()) = (if !(mega.is_null()) { (1f32 + (((*mega.radius.p()) - 1f32) * 0.3f32)) } else { 1f32 });(*__o1.Surface.p()) = { let mut __o2 = zero::<IslandSurface>(); __o2.stepHeight = (lp.stepHeight * (*TerrainSampler_CoastScale.p()));__o2.beachScale = lp.beachScale;__o2.vegetationHeight = vegH;__o2.maxHexHeight = digTop;__o2.grassThresh = lp.grassThresh;__o2.maxSlope = lp.maxSlope;__o2.sandbank = lp.sandbankMode;__o2 };__o1 };
}
}
return result;

unreachable!()
}
/// TerrainSampler.cs:264
#[inline]
pub unsafe fn get_ReliefTrialOn() -> bool {
(((*GenExperiments_Squelette.p()) && ((*TerrainSampler_HScale.p()) >= 30f32)) && (!(!(*IslandSystem_StartCell.p()).has)))
}
/// TerrainSampler.cs:271
pub unsafe fn AttachRelief(isl: &Ref<TerrainSampler_CellIsland>) {
let mut s_: WorldSeed = IslandSystem::GetCurrentSeed();
let mut rel: Ref<SkeletonRelief> = crate::hand::SkeletonRelief_Get(s_.x, s_.y);
if (rel.is_null()) {
crate::hand::SkeletonRelief_Begin(s_.x, s_.y);
rel = crate::hand::SkeletonRelief_Get(s_.x, s_.y);
}
if (rel.is_null()) {
return;
}
(*rel.CenterX.p()) = (*(*isl).CenterX.p());
(*rel.CenterZ.p()) = (*(*isl).CenterZ.p());
put_in(&raw mut (*(*isl).Relief.p()), (*isl).is_shared(), rel.clone());
(*(*isl).HeightScale.p()) = 1f32;
(*(*isl).Stretch.p()) = (m::maxd(1f64, (((*rel.LandRadius.p()) + 1500f64) / (1.3f64 * (*(*isl).RadiusWorld.p())))) as f32);
let mut b: f32 = ((((*rel.LandRadius.p()) + 3000f64) / ((*TerrainSampler_HScale.p()) as f64)) as f32);
if b > (*(*isl).Bound.p()) {
(*(*isl).Bound.p()) = b;
(*(*isl).BoundSq.p()) = (b * b);
}
if (*GenExperiments_Spectacle.p()) && ((*rel.MaxHeight.p()) > 0f32) {
let mut vegH: f32 = (0.7f32 * (*rel.MaxHeight.p()));
if vegH < (*(*isl).Surface.p()).vegetationHeight {
(*(*isl).Surface.p()).vegetationHeight = vegH;
}
(*(*isl).Surface.p()).maxHexHeight = m::minf(((*(*isl).Surface.p()).maxHexHeight), (0.75f32 * (*(*isl).Surface.p()).vegetationHeight));
}
}
}
/// TerrainSampler.cs:301
pub static TerrainSampler__invAlt: Lazy<Arr<f32>> = Lazy::new(|| unsafe { Arr::<f32>::new(0) });
impl TerrainSampler {
/// TerrainSampler.cs:304
pub unsafe fn BuildInverseAltitude() {
if !TerrainSampler::get_UseAltitudeCurve() {
TerrainSampler__invAlt.put(Arr::<f32>::new(0));
return;
}
let mut count: i32 = (m::f32_i32(((TerrainSampler::get_MaxAltitude() * 2f32) / 0.25f32)) + 2i32);
let mut lut: Arr<f32> = Arr::<f32>::new(count);
let mut lo: f32 = 0f32;
{
let mut k: i32 = 1i32;
'l1: while k < count {
{
let mut target: f32 = ((k as f32) * 0.25f32);
let mut hi: f32 = (lo + 1f32);
'l2: while TerrainSampler::AltitudeCurve(hi) < target {
hi += 1f32;
}
{
let mut it: i32 = 0i32;
'l3: while it < 40i32 {
{
let mut mid: f32 = (0.5f32 * (lo + hi));
if TerrainSampler::AltitudeCurve(mid) < target {
lo = mid;
} else {
hi = mid;
}
}
it += 1;
}
}
(*lut.at(k)) = (0.5f32 * (lo + hi));
}
k += 1;
}
}
TerrainSampler__invAlt.put(lut.clone());
}
/// TerrainSampler.cs:325
#[inline]
pub unsafe fn InverseAltitude(m_: f32) -> f32 {
let mut lut: Arr<f32> = (*TerrainSampler__invAlt.p()).clone();
if lut.Length() < 2i32 {
return (m_ / (*TerrainSampler_VScale.p()));
}
let mut f: f32 = (m_ / 0.25f32);
let mut k: i32 = m::f32_i32(f);
if k >= (lut.Length() - 1i32) {
return ((*lut.last(1i32)) + ((m_ - (((lut.Length() - 1i32) as f32) * 0.25f32)) / (*TerrainSampler_VScale.p())));
}
return ((*lut.at(k)) + (((*lut.at((k + 1i32))) - (*lut.at(k))) * (f - (k as f32))));

unreachable!()
}
/// TerrainSampler.cs:336
pub unsafe fn GetField(minX: f64, minZ: f64, maxX: f64, maxZ: f64) -> Ref<TerrainSampler_Field> {
let mut p: Ref<WorldParams> = IslandSystem::GetCurrentParams();
let mut half: i32 = ((*p.gridSize.p()) / 2i32);
let mut cell: f64 = (TerrainSampler::get_CellSize() as f64);
let mut margin: i32 = 4i32;
let mut gx0: i32 = ((m::f64_i32((((minX / cell) + 0.5f64).floor())) + half) - 4i32);
let mut gx1: i32 = ((m::f64_i32((((maxX / cell) + 0.5f64).floor())) + half) + 4i32);
let mut gz0: i32 = ((m::f64_i32((((minZ / cell) + 0.5f64).floor())) + half) - 4i32);
let mut gz1: i32 = ((m::f64_i32((((maxZ / cell) + 0.5f64).floor())) + half) + 4i32);
gx0 = m::maxi(gx0, 0i32);
gz0 = m::maxi(gz0, 0i32);
gx1 = m::mini(gx1, ((*p.gridSize.p()) - 1i32));
gz1 = m::mini(gz1, ((*p.gridSize.p()) - 1i32));
let mut rMinX: f64 = (minX / ((*TerrainSampler_HScale.p()) as f64));
let mut rMaxX: f64 = (maxX / ((*TerrainSampler_HScale.p()) as f64));
let mut rMinZ: f64 = (minZ / ((*TerrainSampler_HScale.p()) as f64));
let mut rMaxZ: f64 = (maxZ / ((*TerrainSampler_HScale.p()) as f64));
let mut islands: List<Ref<TerrainSampler_CellIsland>> = ListV::<Ref<TerrainSampler_CellIsland>>::new();
{
let mut gz: i32 = gz0;
'l1: while gz <= gz1 {
{
{
let mut gx: i32 = gx0;
'l2: while gx <= gx1 {
'c2: {
let mut isl: Ref<TerrainSampler_CellIsland> = TerrainSampler::GetCellIsland(gx, gz);
if (isl.is_null()) {
break 'c2;
}
let mut dx: f64 = m::maxd(m::maxd((rMinX - ((*isl.Ox.p()) as f64)), (((*isl.Ox.p()) as f64) - rMaxX)), 0f64);
let mut dz: f64 = m::maxd(m::maxd((rMinZ - ((*isl.Oz.p()) as f64)), (((*isl.Oz.p()) as f64) - rMaxZ)), 0f64);
if ((dx * dx) + (dz * dz)) > ((*isl.BoundSq.p()) as f64) {
break 'c2;
}
islands.Add((isl.clone()));
if islands.Count() >= 254i32 {
break 'l2;
}
}
gx += 1;
}
}
}
gz += 1;
}
}
let mut surfaces: Arr<IslandSurface> = Arr::<IslandSurface>::new(islands.Count());
{
let mut i: i32 = 0i32;
'l3: while i < surfaces.Length() {
(*surfaces.at(i)) = (*(*islands.at(i)).Surface.p());
i += 1;
}
}
return { let mut __o4 = TerrainSampler_Field::make(); (*__o4.Islands.p()) = islands.ToArray();(*__o4.Surfaces.p()) = surfaces.clone();__o4 };

unreachable!()
}
/// TerrainSampler.cs:374
#[inline]
pub unsafe fn Sample(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, withDetail: bool, dominant: *mut i32) -> f32 {
TerrainSampler::Sample_2(f, x, z, withDetail, dominant, (&mut zero::<TerrainSampler_HydroInfo>() as *mut _))
}
}
/// TerrainSampler.cs:383 [ThreadStatic]
pub static TerrainSampler_LodSpacing: PerThread<f32> = PerThread::new(|| { thread_local!(static X: F<f32> = const { F::new(0.0) }); X.with(|x| x.p()) });
impl TerrainSampler {
/// TerrainSampler.cs:387
#[inline]
pub unsafe fn LodKeep(width: f32) -> f32 {
(if (*TerrainSampler_LodSpacing.p()) <= 0f32 { 1f32 } else { (1f32 - TerrainSampler::SmoothStep((width * 0.3f32), (width * 0.6f32), (*TerrainSampler_LodSpacing.p()))) })
}
/// TerrainSampler.cs:391
#[inline]
pub unsafe fn Sample_2(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, withDetail: bool, dominant: *mut i32, info: *mut TerrainSampler_HydroInfo) -> f32 {
TerrainSampler::Sample_3(f, x, z, withDetail, dominant, info, true)
}
/// TerrainSampler.cs:395
pub unsafe fn Sample_3(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, withDetail: bool, dominant: *mut i32, info: *mut TerrainSampler_HydroInfo, rivers: bool) -> f32 {
(*info) = { let mut __o1 = zero::<TerrainSampler_HydroInfo>(); __o1.WaterLevel = f32::NEG_INFINITY;__o1.BankLevel = f32::NEG_INFINITY;__o1 };
let mut best: f32 = zero::<f32>();
let mut second: i32 = zero::<i32>();
let mut secondH: f32 = zero::<f32>();
let mut fineDetail: f32 = zero::<f32>();
let mut hm: f32 = TerrainSampler::SampleCore_2(f, x, z, (if withDetail { 2i32 } else { 0i32 }), dominant, (&raw const best).cast_mut(), (&raw const second).cast_mut(), (&raw const secondH).cast_mut(), (&raw const fineDetail).cast_mut());
let mut hBase: f32 = hm;
if ((*dominant) < 0i32) || (!(*HydrologySystem_Enabled.p())) {
return hm;
}
let mut isl1: Ref<TerrainSampler_CellIsland> = (*(*(*f).Islands.p()).at((*dominant))).clone();
let mut hy1: Ref<IslandHydrology> = crate::hand::HydrologySystem_TryGet(&isl1);
if ((hy1.is_null())) && HydrologySystem::WillHaveHydrology(&isl1) {
(*info).Missing = true;
(*info).MissingGx = (*isl1.Gx.p());
(*info).MissingGz = (*isl1.Gz.p());
}
let mut d1: f32 = 0f32;
let mut ice1: f32 = 0f32;
let mut lm1: f32 = 0f32;
let mut ll1: f32 = 0f32;
let mut ln1: f32 = 0f32;
let mut gh1: f32 = 0f32;
let mut ok1: bool = ((!(hy1.is_null())) && IslandHydrology::SampleGrid_2(&*hy1, x, z, (&raw const d1).cast_mut(), (&raw const ice1).cast_mut(), (&raw const lm1).cast_mut(), (&raw const ll1).cast_mut(), (&raw const ln1).cast_mut(), (&raw const gh1).cast_mut()));
let mut w1: f32 = 1f32;
let mut w2: f32 = 0f32;
let mut d2: f32 = 0f32;
let mut ice2: f32 = 0f32;
let mut lm2: f32 = 0f32;
let mut ll2: f32 = 0f32;
let mut ln2: f32 = 0f32;
let mut gh2: f32 = 0f32;
let mut ok2: bool = false;
let mut hy2: Ref<IslandHydrology> = zero::<Ref<IslandHydrology>>();
if second >= 0i32 {
let mut isl2: Ref<TerrainSampler_CellIsland> = (*(*(*f).Islands.p()).at(second)).clone();
hy2 = crate::hand::HydrologySystem_TryGet(&isl2);
let mut ddx: f64 = (x - (*isl2.CenterX.p()));
let mut ddz: f64 = (z - (*isl2.CenterZ.p()));
let mut rr: f64 = ((*isl2.RadiusWorld.p()) * 1.35f64);
if (((hy2.is_null())) && HydrologySystem::WillHaveHydrology(&isl2)) && (((ddx * ddx) + (ddz * ddz)) < (rr * rr)) {
(*info).Missing = true;
(*info).MissingGx = (*isl2.Gx.p());
(*info).MissingGz = (*isl2.Gz.p());
}
ok2 = ((!(hy2.is_null())) && IslandHydrology::SampleGrid_2(&*hy2, x, z, (&raw const d2).cast_mut(), (&raw const ice2).cast_mut(), (&raw const lm2).cast_mut(), (&raw const ll2).cast_mut(), (&raw const ln2).cast_mut(), (&raw const gh2).cast_mut()));
if (best - secondH) < 2f32 {
w2 = m::expf(((-(TerrainSampler::AltitudeCurve(best) - TerrainSampler::AltitudeCurve(secondH))) / 25f32));
}
}
if (!ok1) && (!ok2) {
return hm;
}
let mut inv: f32 = (1f32 / (w1 + w2));
hm += ((if ok1 { (d1 * w1) } else { 0f32 }) + (if ok2 { (d2 * w2) } else { 0f32 })) * inv;
(*info).Ice = (((if ok1 { (ice1 * w1) } else { 0f32 }) + (if ok2 { (ice2 * w2) } else { 0f32 })) * inv);
let mut fineLeft: f32 = 1f32;
if (ok1 && (ln1 > 0f32)) || (ok2 && (ln2 > 0f32)) {
let mut use1: bool = (ok1 && ((ln1 >= ln2) || (!ok2)));
let mut ln: f32 = (if use1 { ln1 } else { ln2 });
let mut gh: f32 = (if use1 { gh1 } else { gh2 });
let mut ll: f32 = (if use1 { ll1 } else { ll2 });
hm = TerrainSampler::LakeShore(hm, ln, gh, ll);
fineLeft = (1f32 - TerrainSampler::SmoothStep(0f32, 0.9f32, ln));
}
let mut shapeW: f32 = (if (*GenExperiments_Any.p()) && ok1 { ((1f32 - TerrainSampler::SmoothStep(0f32, 0.15f32, m::maxf(ln1, (if ok2 { ln2 } else { 0f32 })))) * IslandHydrology::GridEdgeFade(&*hy1, x, z)) } else { 0f32 });
let mut shape: bool = (shapeW > 0f32);
if shape && (*GenExperiments_Coasts.p()) {
{ let __o3 = hm; let __r4 = ((GenExperiments::ApplyCoasts(&hy1, x, z, hm) - hm) * shapeW); hm = __o3 + __r4; }
}
let mut seaTook: bool = false;
let mut cliffZone: f32 = 0f32;
if shape && (*GenExperiments_Cliffs.p()) {
let mut rubble: f32 = zero::<f32>();
let mut wallTop: f32 = zero::<f32>();
let mut hc: f32 = (hm + ((CoastCliffs::Apply_2(&hy1, x, z, hm, (hm - fineDetail), (&raw const rubble).cast_mut(), (&raw const cliffZone).cast_mut(), (&raw const wallTop).cast_mut()) - hm) * shapeW));
seaTook = (hc < (hm - 0.01f32));
hm = hc;
if rubble > 0f32 {
(*info).Bar = m::maxf(((*info).Bar), (rubble * shapeW));
}
if (wallTop > 0f32) && (shapeW > 0.5f32) {
(*info).CliffTop = wallTop;
}
}
let mut lm: f32 = m::maxf((if ok1 { lm1 } else { 0f32 }), (if ok2 { lm2 } else { 0f32 }));
if ok1 && (lm1 > 0.5f32) {
(*info).WaterLevel = ll1;
}
if ok2 && (lm2 > 0.5f32) {
(*info).WaterLevel = m::maxf(((*info).WaterLevel), ll2);
}
if lm > 0f32 {
(*info).Wet = m::clampf((lm * 1.6f32), 0f32, 1f32);
}
let mut hLake: f32 = hm;
if ok1 {
IslandHydrology::SampleDeltas(&*hy1, x, z, (&raw const hm).cast_mut());
}
if ok2 {
IslandHydrology::SampleDeltas(&*hy2, x, z, (&raw const hm).cast_mut());
}
let mut ravKeep: f32 = 1f32;
if (hm > (-8f32)) && (ok1 || ok2) {
let mut fineKeep: f32 = 1f32;
if ok1 {
IslandHydrology::RiverKeep(&*hy1, x, z, (&raw const fineKeep).cast_mut(), (&raw const ravKeep).cast_mut());
}
if ok2 {
let mut fk2: f32 = zero::<f32>();
let mut rk2: f32 = zero::<f32>();
IslandHydrology::RiverKeep(&*hy2, x, z, (&raw const fk2).cast_mut(), (&raw const rk2).cast_mut());
fineKeep = m::minf(fineKeep, fk2);
ravKeep = m::minf(ravKeep, rk2);
}
if fineDetail != 0f32 {
let mut off: f32 = ((fineDetail * (1f32 - fineKeep)) * fineLeft);
hm -= off;
hLake -= off;
}
}
let mut hPre: f32 = hm;
let mut gorgeRock: f32 = 0f32;
if (hm > (-8f32)) && rivers {
let mut h0: f32 = hm;
if ok1 {
let mut hr: f32 = h0;
let mut wet: f32 = zero::<f32>();
let mut wl: f32 = zero::<f32>();
let mut bar: f32 = zero::<f32>();
let mut fs: f32 = zero::<f32>();
let mut rock: f32 = zero::<f32>();
let mut bl: f32 = zero::<f32>();
IslandHydrology::SampleRiversAndRock_2(&*hy1, x, z, (&raw const hr).cast_mut(), (&raw const wet).cast_mut(), (&raw const wl).cast_mut(), (&raw const bar).cast_mut(), (&raw const fs).cast_mut(), (&raw const rock).cast_mut(), (&raw const bl).cast_mut());
hm = hr;
(*info).BankLevel = bl;
if (*GenExperiments_Gorges.p()) && (rock > 1.5f32) {
gorgeRock = rock;
}
if wet > (*info).Wet {
(*info).Wet = wet;
}
if wl > (*info).WaterLevel {
(*info).WaterLevel = wl;
(*info).Flow = fs;
}
(*info).Bar = m::maxf(((*info).Bar), bar);
}
if ok2 {
let mut hr: f32 = h0;
let mut wet: f32 = zero::<f32>();
let mut wl: f32 = zero::<f32>();
let mut bar2: f32 = zero::<f32>();
let mut fs2: f32 = zero::<f32>();
IslandHydrology::SampleRivers_4(&*hy2, x, z, (&raw const hr).cast_mut(), (&raw const wet).cast_mut(), (&raw const wl).cast_mut(), (&raw const bar2).cast_mut(), (&raw const fs2).cast_mut());
(*info).Bar = m::maxf(((*info).Bar), bar2);
if hr != h0 {
hm = (if ok1 && (hm != h0) { m::minf(hm, hr) } else { hr });
}
if wet > (*info).Wet {
(*info).Wet = wet;
}
if wl > (*info).WaterLevel {
(*info).WaterLevel = wl;
(*info).Flow = fs2;
}
}
}
if ((*info).WaterLevel) == f32::NEG_INFINITY {
if (ok1 && (lm1 > 0.02f32)) && (hLake < ll1) {
(*info).WaterLevel = ll1;
}
if (ok2 && (lm2 > 0.02f32)) && (hLake < ll2) {
(*info).WaterLevel = m::maxf(((*info).WaterLevel), ll2);
}
}
if cliffZone > 0f32 {
ravKeep = m::minf(ravKeep, (1f32 - cliffZone));
}
let mut dRav: f32 = (if shape && (*GenExperiments_Ravines.p()) { (GenExperiments::RavinesFaded(&hy1, x, z, hPre, ravKeep) * shapeW) } else { 0f32 });
hm += dRav;
if (((gorgeRock + dRav) > 1.5f32) && (gorgeRock > 0f32)) && ((*info).CliffTop == 0f32) {
(*info).CliffTop = (-(gorgeRock + dRav));
}
let mut lnMax: f32 = m::maxf((if ok1 { ln1 } else { 0f32 }), (if ok2 { ln2 } else { 0f32 }));
if (lnMax > 0f32) && (hm > hLake) {
hm += (hLake - hm) * TerrainSampler::SmoothStep(0f32, 0.5f32, lnMax);
}
if lnMax > 0f32 {
(*info).Bar *= 1f32 - TerrainSampler::SmoothStep(0f32, 0.4f32, lnMax);
}
if ((hBase > 0f32) && (hm < 0.05f32)) && (!seaTook) {
hm += (0.05f32 - hm) * TerrainSampler::SmoothStep(0f32, 5f32, hBase);
}
if lm > 0.02f32 {
let mut lll: f32 = (if ok1 && (lm1 >= lm2) { ll1 } else { ll2 });
if !(lll == f32::NEG_INFINITY) {
let mut bedW: f32 = (TerrainSampler::SmoothStep((-0.3f32), 0.4f32, (lll - hm)) * TerrainSampler::SmoothStep(0.02f32, 0.06f32, lm));
(*info).Wet += (1f32 - (*info).Wet) * bedW;
if lll > (*info).BankLevel {
(*info).BankLevel = lll;
}
}
}
return hm;

unreachable!()
}
/// TerrainSampler.cs:551
#[inline]
pub unsafe fn LakeShore(h: f32, ln: f32, gh: f32, ll: f32) -> f32 {
let mut aboveWater: f32 = (if ll == f32::NEG_INFINITY { 1f32 } else { TerrainSampler::SmoothStep((ll + 0.3f32), (ll + 3f32), gh) });
let mut dip: f32 = (if ll == f32::NEG_INFINITY { (-0.5f32) } else { (-m::maxf(0f32, m::minf(0.5f32, ((gh - ll) - 0.4f32)))) });
let mut shore: f32 = (gh + (m::clampf((h - gh), dip, 2f32) * aboveWater));
return (h + ((shore - h) * TerrainSampler::SmoothStep(0f32, 0.9f32, ln)));

unreachable!()
}
/// TerrainSampler.cs:567
#[inline]
pub unsafe fn IslandKey(gx: i32, gz: i32) -> i64 {
(((gx as i64) << 32i32) | ((gz as u32) as i64))
}
/// TerrainSampler.cs:570
#[inline]
pub unsafe fn SampleBase(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, withDetail: bool, dominant: *mut i32) -> f32 {
TerrainSampler::SampleCore(f, x, z, withDetail, dominant, (&mut zero::<f32>() as *mut _), (&mut zero::<i32>() as *mut _), (&mut zero::<f32>() as *mut _))
}
/// TerrainSampler.cs:573
#[inline]
pub unsafe fn SampleCore(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, withDetail: bool, dominant: *mut i32, best: *mut f32, second: *mut i32, secondH: *mut f32) -> f32 {
TerrainSampler::SampleCore_2(f, x, z, (if withDetail { 2i32 } else { 0i32 }), dominant, best, second, secondH, (&mut zero::<f32>() as *mut _))
}
/// TerrainSampler.cs:581
pub unsafe fn SampleCore_2(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, detail: i32, dominant: *mut i32, best: *mut f32, second: *mut i32, secondH: *mut f32, fine: *mut f32) -> f32 {
(*fine) = 0f32;
let mut floor: f32 = (-2f32);
let mut wx: f64 = ((x + (((TerrainSampler::ValueNoiseD((x / 760f64), (z / 760f64), 811u32) as f64) - 0.5f64) * 160f64)) + (((TerrainSampler::ValueNoiseD((x / 260f64), (z / 260f64), 813u32) as f64) - 0.5f64) * 60f64));
let mut wz: f64 = ((z + (((TerrainSampler::ValueNoiseD(((x / 760f64) + 17.3f64), ((z / 760f64) - 9.1f64), 817u32) as f64) - 0.5f64) * 160f64)) + (((TerrainSampler::ValueNoiseD(((x / 260f64) + 5.7f64), ((z / 260f64) + 3.3f64), 819u32) as f64) - 0.5f64) * 60f64));
let mut xo: f32 = ((wx / ((*TerrainSampler_HScale.p()) as f64)) as f32);
let mut zo: f32 = ((wz / ((*TerrainSampler_HScale.p()) as f64)) as f32);
(*best) = floor;
(*dominant) = (-1i32);
(*second) = (-1i32);
(*secondH) = floor;
let mut islands: Arr<Ref<TerrainSampler_CellIsland>> = (*(*f).Islands.p()).clone();
let mut reliefM: f32 = 0f32;
let mut fromRelief: bool = false;
{
let mut i: i32 = 0i32;
'l1: while i < islands.Length() {
'c1: {
let mut isl: Ref<TerrainSampler_CellIsland> = (*islands.at(i)).clone();
let mut h: f32 = zero::<f32>();
let mut m_: f32 = 0f32;
if !((*isl.Relief.p()).is_null()) {
m_ = SkeletonRelief::Sample(&*((*isl.Relief.p()).clone()), x, z);
h = (if m_ > 0f32 { TerrainSampler::InverseAltitude(m_) } else { (m_ / (*TerrainSampler_VScale.p())) });
} else {
let mut lx: f32 = (xo - (*isl.Ox.p()));
let mut lz: f32 = (zo - (*isl.Oz.p()));
if ((lx * lx) + (lz * lz)) > (*isl.BoundSq.p()) {
break 'c1;
}
h = ((*isl.Fn.p()).f())(lx, lz);
if ((*isl.HeightScale.p()) != 1f32) && (h > floor) {
let mut heightAboveFloor: f32 = (h - floor);
let mut altitudeRatio: f32 = m::minf(1f32, (m::maxf(0f32, h) / 3f32));
let mut progressiveScale: f32 = (1f32 + (((*isl.HeightScale.p()) - 1f32) * (altitudeRatio * altitudeRatio)));
h = (floor + (heightAboveFloor * progressiveScale));
}
}
if h > ((*best) + 1E-05f32) {
(*second) = (*dominant);
(*secondH) = (*best);
(*best) = h;
(*dominant) = i;
fromRelief = (!((*isl.Relief.p()).is_null()));
reliefM = m_;
} else if h > (*secondH) {
(*second) = i;
(*secondH) = h;
}
}
i += 1;
}
}
let mut hm: f32 = (if fromRelief { reliefM } else { (if (*best) >= 0f32 { TerrainSampler::AltitudeCurve((*best)) } else { ((*best) * (*TerrainSampler_VScale.p())) }) });
if fromRelief {
if ((detail > 1i32) && ((*TerrainSampler_DetailAmount.p()) > 0f32)) && (hm > 0.5f32) {
(*fine) = TerrainSampler::DetailFine(x, z, hm);
hm += (*fine);
}
} else if ((detail > 0i32) && ((*TerrainSampler_DetailAmount.p()) > 0f32)) && (hm > 0.5f32) {
let mut coarse: f32 = TerrainSampler::DetailCoarse(x, z, hm);
if (*GenExperiments_Piste.p()) == 1i32 {
coarse *= 0.5f32;
}
if detail > 1i32 {
(*fine) = TerrainSampler::DetailFine(x, z, hm);
}
if (*GenExperiments_Grain.p()) && ((*dominant) >= 0i32) {
let mut gm: f32 = TerrainSampler::GrainMultiplier(&((*islands.at((*dominant))).clone()), x, z);
coarse *= gm;
(*fine) *= gm;
}
hm += coarse + (*fine);
}
return hm;

unreachable!()
}
}
/// TerrainSampler.cs:672
pub static TerrainSampler_GrainSlopeDeg: Lazy<Arr<f32>> = Lazy::new(|| unsafe { Arr::<f32>::of([2.5f32, 10f32, 20f32, 30f32, 40f32]) });
/// TerrainSampler.cs:673
pub static TerrainSampler_GrainSlopeK: Lazy<Arr<f32>> = Lazy::new(|| unsafe { Arr::<f32>::of([0.62f32, 1.15f32, 2.26f32, 3.42f32, 3.19f32]) });
impl TerrainSampler {
/// TerrainSampler.cs:675
pub unsafe fn GrainMultiplier(isl: &Ref<TerrainSampler_CellIsland>, x: f64, z: f64) -> f32 {
let mut g: Arr<f32> = (*(*isl).GrainMul.p()).clone();
if (g.is_null()) {
{
let __g = lock_ref(isl);
if ((*(*isl).GrainMul.p()).is_null()) {
TerrainSampler::BuildGrain(isl);
}
}
g = (*(*isl).GrainMul.p()).clone();
}
let mut n: i32 = (*(*isl).GrainN.p());
let mut fx: f64 = ((x - (*(*isl).GrainX0.p())) / 250f64);
let mut fz: f64 = ((z - (*(*isl).GrainZ0.p())) / 250f64);
let mut i: i32 = m::f64_i32((fx.floor()));
let mut j: i32 = m::f64_i32((fz.floor()));
if (((i < 0i32) || (j < 0i32)) || (i >= (n - 1i32))) || (j >= (n - 1i32)) {
return 1f32;
}
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut a: f32 = ((*g.at(((j * n) + i))) + (((*g.at((((j * n) + i) + 1i32))) - (*g.at(((j * n) + i)))) * tx));
let mut b: f32 = ((*g.at((((j + 1i32) * n) + i))) + (((*g.at(((((j + 1i32) * n) + i) + 1i32))) - (*g.at((((j + 1i32) * n) + i)))) * tx));
return (a + ((b - a) * tz));

unreachable!()
}
/// TerrainSampler.cs:699
pub unsafe fn BaseOf(isl: &Ref<TerrainSampler_CellIsland>, x: f64, z: f64) -> f32 {
if !((*(*isl).Relief.p()).is_null()) {
return m::maxf(SkeletonRelief::Sample(&*((*(*isl).Relief.p()).clone()), x, z), TerrainSampler::get_FloorDepth());
}
let mut wx: f64 = ((x + (((TerrainSampler::ValueNoiseD((x / 760f64), (z / 760f64), 811u32) as f64) - 0.5f64) * 160f64)) + (((TerrainSampler::ValueNoiseD((x / 260f64), (z / 260f64), 813u32) as f64) - 0.5f64) * 60f64));
let mut wz: f64 = ((z + (((TerrainSampler::ValueNoiseD(((x / 760f64) + 17.3f64), ((z / 760f64) - 9.1f64), 817u32) as f64) - 0.5f64) * 160f64)) + (((TerrainSampler::ValueNoiseD(((x / 260f64) + 5.7f64), ((z / 260f64) + 3.3f64), 819u32) as f64) - 0.5f64) * 60f64));
let mut lx: f32 = (((wx / ((*TerrainSampler_HScale.p()) as f64)) as f32) - (*(*isl).Ox.p()));
let mut lz: f32 = (((wz / ((*TerrainSampler_HScale.p()) as f64)) as f32) - (*(*isl).Oz.p()));
let mut floor: f32 = (-2f32);
if ((lx * lx) + (lz * lz)) > (*(*isl).BoundSq.p()) {
return (floor * (*TerrainSampler_VScale.p()));
}
let mut h: f32 = ((*(*isl).Fn.p()).f())(lx, lz);
if ((*(*isl).HeightScale.p()) != 1f32) && (h > floor) {
let mut altitudeRatio: f32 = m::minf(1f32, (m::maxf(0f32, h) / 3f32));
h = (floor + ((h - floor) * (1f32 + (((*(*isl).HeightScale.p()) - 1f32) * (altitudeRatio * altitudeRatio)))));
}
return (if h >= 0f32 { TerrainSampler::AltitudeCurve(h) } else { (h * (*TerrainSampler_VScale.p())) });

unreachable!()
}
/// TerrainSampler.cs:716
pub unsafe fn BuildGrain(isl: &Ref<TerrainSampler_CellIsland>) {
let mut half: f64 = (((*(*isl).Bound.p()) * (*TerrainSampler_HScale.p())) as f64);
let mut n: i32 = m::maxi(8i32, (m::f64_i32((((2f64 * half) / 250f64).ceil())) + 1i32));
let mut x0: f64 = ((*(*isl).CenterX.p()) - half);
let mut z0: f64 = ((*(*isl).CenterZ.p()) - half);
let mut h: Arr<f32> = Arr::<f32>::new((n * n));
parallel_for(0i32, n, 0, |j: i32| { {
let mut i: i32 = 0i32;
'l1: while i < n {
{
{ let __a2 = &h; let __a2i = ((j * n) + i); let __a2v = TerrainSampler::BaseOf(isl, (x0 + ((i as f64) * 250f64)), (z0 + ((j as f64) * 250f64))); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
 });
let mut sm: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut j: i32 = 0i32;
'l3: while j < n {
{
{
let mut i: i32 = 0i32;
'l4: while i < n {
{
let mut sum: f32 = 0f32;
let mut c: i32 = 0i32;
{
let mut dj: i32 = (-1i32);
'l5: while dj <= 1i32 {
{
{
let mut di: i32 = (-1i32);
'l6: while di <= 1i32 {
'c6: {
let mut ii: i32 = (i + di);
let mut jj: i32 = (j + dj);
if (((ii < 0i32) || (jj < 0i32)) || (ii >= n)) || (jj >= n) {
break 'c6;
}
sum += (*h.at(((jj * n) + ii)));
c += 1;
}
di += 1;
}
}
}
dj += 1;
}
}
(*sm.at(((j * n) + i))) = (sum / (c as f32));
}
i += 1;
}
}
}
j += 1;
}
}
let mut curv: Arr<f32> = Arr::<f32>::new((n * n));
let mut slope: Arr<f32> = Arr::<f32>::new((n * n));
let mut sumC2: f64 = 0f64;
let mut land: i32 = 0i32;
{
let mut j: i32 = 1i32;
'l7: while j < (n - 1i32) {
{
{
let mut i: i32 = 1i32;
'l8: while i < (n - 1i32) {
{
let mut k: i32 = ((j * n) + i);
let mut gx: f32 = (((*h.at((k + 1i32))) - (*h.at((k - 1i32)))) / 500f32);
let mut gz: f32 = (((*h.at((k + n))) - (*h.at((k - n)))) / 500f32);
(*slope.at(k)) = (m::atanf((((gx * gx) + (gz * gz)).sqrt())) * 57.29578f32);
(*curv.at(k)) = ((((((*sm.at((k + 1i32))) + (*sm.at((k - 1i32)))) + (*sm.at((k + n)))) + (*sm.at((k - n)))) - (4f32 * (*sm.at(k)))) / 62500f32);
if (*h.at(k)) > 1f32 {
sumC2 += ((*curv.at(k)) * (*curv.at(k))) as f64;
land += 1;
}
}
i += 1;
}
}
}
j += 1;
}
}
let mut t: f32 = (if land > 0i32 { (0.5f32 * (((sumC2 / (land as f64)).sqrt()) as f32)) } else { 1f32 });
let mut mul: Arr<f32> = Arr::<f32>::new((n * n));
let mut oldSum: f64 = 0f64;
let mut newSum: f64 = 0f64;
{
let mut k: i32 = 0i32;
'l9: while k < mul.Length() {
'c9: {
if (*h.at(k)) <= 1f32 {
(*mul.at(k)) = 1f32;
break 'c9;
}
let mut sk: f32 = TerrainSampler::Interp(&(*TerrainSampler_GrainSlopeDeg.p()), &(*TerrainSampler_GrainSlopeK.p()), (*slope.at(k)));
let mut ck: f32 = (if (*curv.at(k)) > t { 1.21f32 } else { (if (*curv.at(k)) < (-t) { 1.2f32 } else { 0.93f32 }) });
let mut grow: f32 = (1f32 + ((*h.at(k)) / 600f32));
let mut nw: f32 = ((grow.sqrt() * sk) * ck);
(*mul.at(k)) = (nw / grow);
oldSum += grow as f64;
newSum += nw as f64;
}
k += 1;
}
}
let mut norm: f32 = (if newSum > 0f64 { ((oldSum / newSum) as f32) } else { 1f32 });
{
let mut k: i32 = 0i32;
'l10: while k < mul.Length() {
if (*h.at(k)) > 1f32 {
(*mul.at(k)) *= norm;
}
k += 1;
}
}
(*(*isl).GrainX0.p()) = x0;
(*(*isl).GrainZ0.p()) = z0;
(*(*isl).GrainN.p()) = n;
put_in(&raw mut (*(*isl).GrainMul.p()), (*isl).is_shared(), mul.clone());
}
/// TerrainSampler.cs:775
#[inline]
pub unsafe fn Interp(xs: &Arr<f32>, ys: &Arr<f32>, v: f32) -> f32 {
if v <= (*(*xs).at(0i32)) {
return (*(*ys).at(0i32));
}
{
let mut k: i32 = 1i32;
'l1: while k < (*xs).Length() {
if v <= (*(*xs).at(k)) {
return ((*(*ys).at((k - 1i32))) + ((((*(*ys).at(k)) - (*(*ys).at((k - 1i32)))) * (v - (*(*xs).at((k - 1i32))))) / ((*(*xs).at(k)) - (*(*xs).at((k - 1i32))))));
}
k += 1;
}
}
return (*(*ys).last(1i32));

unreachable!()
}
/// TerrainSampler.cs:787
#[inline]
pub unsafe fn SampleHydroBase(f: &Ref<TerrainSampler_Field>, x: f64, z: f64, dominant: *mut i32) -> f32 {
TerrainSampler::SampleCore_2(f, x, z, 1i32, dominant, (&mut zero::<f32>() as *mut _), (&mut zero::<i32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _))
}
/// TerrainSampler.cs:800
#[inline]
pub unsafe fn get_UseAltitudeCurve() -> bool {
((*TerrainSampler_VScale.p()) >= 10f32)
}
/// TerrainSampler.cs:801
#[inline]
pub unsafe fn get_MaxAltitude() -> f32 {
((4000f32 * (*TerrainSampler_VScale.p())) / 28f32)
}
/// TerrainSampler.cs:805
#[inline]
pub unsafe fn AltitudeCurve(hOrig: f32) -> f32 {
if (!TerrainSampler::get_UseAltitudeCurve()) || (hOrig <= 0f32) {
return (hOrig * (*TerrainSampler_VScale.p()));
}
let mut s_: f32 = ((*TerrainSampler_VScale.p()) / 28f32);
let mut p: f32 = m::maxf(0f32, ((hOrig - 30f32) / 90f32));
return (s_ * ((2720f32 * (1f32 - m::expf(((-hOrig) / 42f32)))) + ((1500f32 * p) * p)));

unreachable!()
}
/// TerrainSampler.cs:818
pub unsafe fn DetailCoarse(x: f64, z: f64, h: f32) -> f32 {
let mut land: f32 = TerrainSampler::SmoothStep(1.5f32, 30f32, h);
if land <= 0f32 {
return 0f32;
}
let mut amp: f32 = (((*TerrainSampler_DetailAmount.p()) * land) * (1f32 + (h / 600f32)));
let mut d: f32 = 0f32;
let mut mountain: f32 = TerrainSampler::SmoothStep(60f32, 500f32, h);
if mountain > 0f32 {
let mut rr: f32 = (((TerrainSampler::Ridge((x / 2600f64), (z / 2600f64), 51u32) * 0.5f32) + (TerrainSampler::Ridge((x / 1150f64), (z / 1150f64), 61u32) * 0.33f32)) + (TerrainSampler::Ridge((x / 470f64), (z / 470f64), 71u32) * 0.17f32));
d += (((((rr - 0.5f32) * h) * 0.5f32) * mountain) * (if (*GenExperiments_Ridges.p()) { 0.35f32 } else { 1f32 })) / m::maxf(amp, 0.001f32);
}
d += (TerrainSampler::Ridge((x / 420f64), (z / 420f64), 11u32) - 0.45f32) * 22f32;
return (d * amp);

unreachable!()
}
/// TerrainSampler.cs:846
#[inline]
pub unsafe fn DetailFine(x: f64, z: f64, h: f32) -> f32 {
let mut land: f32 = TerrainSampler::SmoothStep(1.5f32, 30f32, h);
if land <= 0f32 {
return 0f32;
}
let mut amp: f32 = (((*TerrainSampler_DetailAmount.p()) * land) * m::minf((1f32 + (h / 600f32)), 2.2f32));
let mut d: f32 = ((TerrainSampler::ValueNoise((x / 130f64), (z / 130f64), 23u32) - 0.5f32) * 7f32);
d += (TerrainSampler::ValueNoise((x / 37f64), (z / 37f64), 37u32) - 0.5f32) * 1.8f32;
d += (TerrainSampler::ValueNoise((x / 11f64), (z / 11f64), 41u32) - 0.5f32) * 0.35f32;
return (d * amp);

unreachable!()
}
/// TerrainSampler.cs:857
#[inline]
pub unsafe fn SmoothStepF(a: f32, b: f32, v: f32) -> f32 {
TerrainSampler::SmoothStep(a, b, v)
}
/// TerrainSampler.cs:858
#[inline]
pub unsafe fn ValueNoiseD(x: f64, z: f64, seed: u32) -> f32 {
TerrainSampler::ValueNoise(x, z, seed)
}
/// TerrainSampler.cs:860
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// TerrainSampler.cs:866
#[inline]
pub unsafe fn Hash(x: i64, z: i64, seed: u32) -> f32 {
{
let mut h: u64 = ((((x as u64) * 11400714819323198485u64) ^ ((z as u64) * 14029467366897019727u64)) ^ ((seed as u64) * 1609587929392839161u64));
h ^= h >> 31i32;
h *= 13787848793156543929u64;
h ^= h >> 29i32;
return (((h >> 40i32) as f32) / 16777216f32);
}

unreachable!()
}
/// TerrainSampler.cs:878
#[inline]
pub unsafe fn ValueNoise(x: f64, z: f64, seed: u32) -> f32 {
let mut fx0: f64 = x.floor();
let mut fz0: f64 = z.floor();
let mut ix: i64 = m::f64_i64(fx0);
let mut iz: i64 = m::f64_i64(fz0);
let mut tx: f32 = ((x - fx0) as f32);
let mut tz: f32 = ((z - fz0) as f32);
tx = ((tx * tx) * (3f32 - (2f32 * tx)));
tz = ((tz * tz) * (3f32 - (2f32 * tz)));
let mut a: f32 = TerrainSampler::Hash(ix, iz, seed);
let mut b: f32 = TerrainSampler::Hash((ix + 1i64), iz, seed);
let mut c: f32 = TerrainSampler::Hash(ix, (iz + 1i64), seed);
let mut d: f32 = TerrainSampler::Hash((ix + 1i64), (iz + 1i64), seed);
let mut ab: f32 = (a + ((b - a) * tx));
let mut cd: f32 = (c + ((d - c) * tx));
return (ab + ((cd - ab) * tz));

unreachable!()
}
/// TerrainSampler.cs:891
#[inline]
pub unsafe fn Ridge(x: f64, z: f64, seed: u32) -> f32 {
let mut n: f32 = ((TerrainSampler::ValueNoise(x, z, seed) * 0.65f32) + (TerrainSampler::ValueNoise((x * 2.03f64), (z * 2.03f64), (seed + 7u32)) * 0.35f32));
let mut r: f32 = (1f32 - m::absf(((n * 2f32) - 1f32)));
return (r * r);

unreachable!()
}
}
