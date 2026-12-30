//! Logic/MegaIslandSystem.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// MegaIslandSystem.cs:5
pub struct MegaIslandSystem {}

/// MegaIslandSystem.cs:7
pub static MegaIslandSystem_megaIslandCentersCache: Lazy<CDict<(i32, i32), Ref<MegaIslandSystem_MegaIslandInfo>>> = Lazy::new(|| unsafe { CDictV::<(i32, i32), Ref<MegaIslandSystem_MegaIslandInfo>>::new() });
/// MegaIslandSystem.cs:9
pub struct MegaIslandSystem_MegaIslandInfo {
pub centerGx: F<i32>,
pub centerGz: F<i32>,
pub radius: F<f32>,
pub distance: F<f32>,
}
impl Body for MegaIslandSystem_MegaIslandInfo {
fn mark(&self, r: &mut Region) { }
}
impl MegaIslandSystem_MegaIslandInfo {
pub unsafe fn make() -> Ref<MegaIslandSystem_MegaIslandInfo> {
let __o: Ref<MegaIslandSystem_MegaIslandInfo> = Ref::new(zero());
__o
}
}

impl MegaIslandSystem {
/// MegaIslandSystem.cs:17
#[inline]
pub unsafe fn ClearCache() {
(*MegaIslandSystem_megaIslandCentersCache.p()).Clear();
}
/// MegaIslandSystem.cs:28
pub unsafe fn GetMegaIslandCenterInfo(gx: i32, gz: i32, currentParams: &Ref<WorldParams>, currentWorldSeed: WorldSeed) -> Ref<MegaIslandSystem_MegaIslandInfo> {
let mut cacheKey: (i32, i32) = (gx, gz);
let mut cached: Ref<MegaIslandSystem_MegaIslandInfo> = zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
if (*MegaIslandSystem_megaIslandCentersCache.p()).TryGetValue(&cacheKey, (&raw const cached).cast_mut()) {
return cached;
}
let mut sc: (i32, i32) = zero::<(i32, i32)>();
if { let __m1 = (*IslandSystem_StartCell.p()); (__m1.has && { sc = __m1.v; true }) } {
if (sc.0 == gx) && (sc.1 == gz) {
let mut start: Ref<MegaIslandSystem_MegaIslandInfo> = { let mut __o2 = MegaIslandSystem_MegaIslandInfo::make(); (*__o2.centerGx.p()) = gx;(*__o2.centerGz.p()) = gz;(*__o2.radius.p()) = 5f32;(*__o2.distance.p()) = 0f32;__o2 };
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, start.clone());
return start;
}
let mut ddx: i32 = (gx - sc.0);
let mut ddz: i32 = (gz - sc.1);
if (((ddx * ddx) + (ddz * ddz)) as f32) <= 25f32 {
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, zero::<Ref<MegaIslandSystem_MegaIslandInfo>>());
return zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
}
}
let mut multiChunkRatio: f32 = ((*(*currentParams).largeIslandRatio.p()) + (*(*currentParams).megaIslandRatio.p()));
if multiChunkRatio < 0.01f32 {
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, zero::<Ref<MegaIslandSystem_MegaIslandInfo>>());
return zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
}
let mut cellInfo: CellClassification_CellInfo = CellClassification::GetCellInfoAt(gx, gz, currentParams, currentWorldSeed);
if cellInfo.type_ != CellType::Island {
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, zero::<Ref<MegaIslandSystem_MegaIslandInfo>>());
return zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
}
let mut grid_half_size: i32 = ((*(*currentParams).gridSize.p()) / 2i32);
let mut grid_centered_x: i32 = (gx - grid_half_size);
let mut grid_centered_z: i32 = (gz - grid_half_size);
let mut typeNoise: f32 = NoiseUtils::valueNoise(((grid_centered_x as f32) * 0.25f32), ((grid_centered_z as f32) * 0.25f32), WorldSeed::new((currentWorldSeed.x + 888f32), (currentWorldSeed.y + 666f32)));
let mut radiusNoise: f32 = NoiseUtils::valueNoise(((grid_centered_x as f32) * 0.3f32), ((grid_centered_z as f32) * 0.3f32), WorldSeed::new((currentWorldSeed.x + 999f32), (currentWorldSeed.y + 777f32)));
let mut totalRatio: f32 = ((((*(*currentParams).smallIslandRatio.p()) + (*(*currentParams).mediumIslandRatio.p())) + (*(*currentParams).largeIslandRatio.p())) + (*(*currentParams).megaIslandRatio.p()));
let mut normSmall: f32 = ((*(*currentParams).smallIslandRatio.p()) / totalRatio);
let mut normMedium: f32 = ((*(*currentParams).mediumIslandRatio.p()) / totalRatio);
let mut normLarge: f32 = ((*(*currentParams).largeIslandRatio.p()) / totalRatio);
let mut mediumThreshold: f32 = (normSmall + normMedium);
let mut largeThreshold: f32 = ((normSmall + normMedium) + normLarge);
let mut finalRadius: f32 = zero::<f32>();
if typeNoise < mediumThreshold {
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, zero::<Ref<MegaIslandSystem_MegaIslandInfo>>());
return zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
} else if typeNoise < largeThreshold {
let mut baseRadius: f32 = 2f32;
let mut noiseVariation: f32 = ((radiusNoise - 0.5f32) * 2f32);
finalRadius = Mathf::Max(2f32, Mathf::Min(3f32, Mathf::Round((baseRadius + noiseVariation))));
} else {
let mut baseRadius: f32 = 4f32;
let mut noiseVariation: f32 = ((radiusNoise - 0.5f32) * 2f32);
finalRadius = Mathf::Max(3f32, Mathf::Min(5f32, Mathf::Round((baseRadius + noiseVariation))));
}
let mut requiredMargin: i32 = Mathf::CeilToInt((finalRadius * 1.3f32));
if (((gx < requiredMargin) || (gx >= ((*(*currentParams).gridSize.p()) - requiredMargin))) || (gz < requiredMargin)) || (gz >= ((*(*currentParams).gridSize.p()) - requiredMargin)) {
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, zero::<Ref<MegaIslandSystem_MegaIslandInfo>>());
return zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
}
let mut result: Ref<MegaIslandSystem_MegaIslandInfo> = { let mut __o3 = MegaIslandSystem_MegaIslandInfo::make(); (*__o3.centerGx.p()) = gx;(*__o3.centerGz.p()) = gz;(*__o3.radius.p()) = finalRadius;(*__o3.distance.p()) = 0f32;__o3 };
(*MegaIslandSystem_megaIslandCentersCache.p()).set(cacheKey, result.clone());
return result;

unreachable!()
}
/// MegaIslandSystem.cs:110
pub unsafe fn FindParentMegaIsland(gx: i32, gz: i32, currentParams: &Ref<WorldParams>, currentWorldSeed: WorldSeed) -> Ref<MegaIslandSystem_MegaIslandInfo> {
let mut selfInfo: Ref<MegaIslandSystem_MegaIslandInfo> = MegaIslandSystem::GetMegaIslandCenterInfo(gx, gz, currentParams, currentWorldSeed);
if !(selfInfo.is_null()) {
return selfInfo;
}
let mut sc: (i32, i32) = zero::<(i32, i32)>();
if { let __m1 = (*IslandSystem_StartCell.p()); (__m1.has && { sc = __m1.v; true }) } {
let mut ddx: i32 = (gx - sc.0);
let mut ddz: i32 = (gz - sc.1);
let mut d: f32 = Mathf::Sqrt((((ddx * ddx) + (ddz * ddz)) as f32));
if d <= 3.2f32 {
return { let mut __o2 = MegaIslandSystem_MegaIslandInfo::make(); (*__o2.centerGx.p()) = sc.0;(*__o2.centerGz.p()) = sc.1;(*__o2.radius.p()) = 5f32;(*__o2.distance.p()) = d;__o2 };
}
}
let mut MAX_SEARCH_RADIUS: i32 = 5i32;
let mut closestCenter: Ref<MegaIslandSystem_MegaIslandInfo> = zero::<Ref<MegaIslandSystem_MegaIslandInfo>>();
let mut minDistance: f32 = f32::MAX;
let mut grid_half_size: i32 = ((*(*currentParams).gridSize.p()) / 2i32);
{
let mut dx: i32 = (-5i32);
'l3: while dx <= 5i32 {
{
{
let mut dz: i32 = (-5i32);
'l4: while dz <= 5i32 {
'c4: {
if (dx == 0i32) && (dz == 0i32) {
break 'c4;
}
let mut centerGx: i32 = (gx + dx);
let mut centerGz: i32 = (gz + dz);
if (((centerGx < 0i32) || (centerGx >= (*(*currentParams).gridSize.p()))) || (centerGz < 0i32)) || (centerGz >= (*(*currentParams).gridSize.p())) {
break 'c4;
}
let mut centerInfo: Ref<MegaIslandSystem_MegaIslandInfo> = MegaIslandSystem::GetMegaIslandCenterInfo(centerGx, centerGz, currentParams, currentWorldSeed);
if (centerInfo.is_null()) {
break 'c4;
}
let mut distance: f32 = Mathf::Sqrt((((dx * dx) + (dz * dz)) as f32));
let mut shapeNoise: f32 = NoiseUtils::valueNoise(((((centerGx - grid_half_size) as f32) * 0.5f32) + ((dx as f32) * 0.3f32)), ((((centerGz - grid_half_size) as f32) * 0.5f32) + ((dz as f32) * 0.3f32)), WorldSeed::new((currentWorldSeed.x + 555f32), (currentWorldSeed.y + 333f32)));
let mut organicRadiusFactor: f32 = (0.7f32 + (shapeNoise * 0.6f32));
let mut effectiveRadius: f32 = ((*centerInfo.radius.p()) * organicRadiusFactor);
if (distance <= effectiveRadius) && (distance < minDistance) {
minDistance = distance;
closestCenter = { let mut __o5 = MegaIslandSystem_MegaIslandInfo::make(); (*__o5.centerGx.p()) = (*centerInfo.centerGx.p());(*__o5.centerGz.p()) = (*centerInfo.centerGz.p());(*__o5.radius.p()) = (*centerInfo.radius.p());(*__o5.distance.p()) = distance;__o5 };
}
}
dz += 1;
}
}
}
dx += 1;
}
}
return closestCenter;

unreachable!()
}
}
