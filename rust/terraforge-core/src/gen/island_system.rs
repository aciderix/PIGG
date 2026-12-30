//! Logic/IslandSystem.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// IslandSystem.cs:6
pub struct IslandSystem {}

/// IslandSystem.cs:8
pub static IslandSystem_currentParams: F<Ref<WorldParams>> = F::new(unsafe { std::mem::zeroed() });
/// IslandSystem.cs:9
pub static IslandSystem_currentWorldSeed: F<WorldSeed> = F::new(unsafe { std::mem::zeroed() });
/// IslandSystem.cs:10
pub static IslandSystem_islandDataCache: Lazy<CDict<(i32, i32), Ref<IslandSystem_IslandResult>>> = Lazy::new(|| unsafe { CDictV::<(i32, i32), Ref<IslandSystem_IslandResult>>::new() });
/// IslandSystem.cs:12
pub struct IslandSystem_IslandResult {
pub localParams: F<IslandLocalParams>,
pub baseHeightFn: F<Dl<dyn Fn(f32, f32) -> f32>>,
}
impl Body for IslandSystem_IslandResult {
fn mark(&self, r: &mut Region) { self.baseHeightFn.mark(r); }
}
impl IslandSystem_IslandResult {
pub unsafe fn make() -> Ref<IslandSystem_IslandResult> {
let __o: Ref<IslandSystem_IslandResult> = Ref::new(zero());
__o
}
}

/// IslandSystem.cs:22
pub static IslandSystem_WorldScale: F<f32> = F::new(1f32);
impl IslandSystem {
/// IslandSystem.cs:24
#[inline]
pub unsafe fn UpdateSystemParams(paramsObj: &Ref<WorldParams>, seed: WorldSeed, worldScale: f32) {
IslandSystem_currentParams.put((*paramsObj).clone());
(*IslandSystem_currentWorldSeed.p()) = seed;
(*IslandSystem_WorldScale.p()) = (if worldScale > 0f32 { worldScale } else { 1f32 });
(*IslandSystem_islandDataCache.p()).Clear();
MegaIslandSystem::ClearCache();
(*IslandSystem_StartCell.p()) = { let __c = IslandSystem::FindStartCell(paramsObj, seed); if __c.has { Nullable::some(__c.v) } else { Nullable::none() } };
IslandSystem_ParamsHash.put(crate::hand::IslandSystem_Fingerprint(paramsObj, worldScale));
}
}
/// IslandSystem.cs:40
pub static IslandSystem_StartCell: F<Nullable<(i32, i32)>> = F::new(unsafe { std::mem::zeroed() });
impl IslandSystem {
/// IslandSystem.cs:44
#[inline]
pub unsafe fn FindStartCell(p: &Ref<WorldParams>, seed: WorldSeed) -> Nullable<(i32, i32)> {
if ((*p).is_null()) {
return Nullable::none();
}
let mut half: i32 = ((*(*p).gridSize.p()) / 2i32);
{
let mut r: i32 = 0i32;
'l1: while r <= 12i32 {
{
{
let mut dx: i32 = (-r);
'l2: while dx <= r {
{
{
let mut dz: i32 = (-r);
'l3: while dz <= r {
'c3: {
if m::maxi(m::absi(dx), m::absi(dz)) != r {
break 'c3;
}
if (CellClassification::GetCellInfoAt((half + dx), (half + dz), p, seed)).type_ == CellType::Island {
return Nullable::some(((half + dx), (half + dz)));
}
}
dz += 1;
}
}
}
dx += 1;
}
}
}
r += 1;
}
}
return Nullable::none();

unreachable!()
}
}
/// IslandSystem.cs:59
pub static IslandSystem_ParamsHash: Lazy<Str> = Lazy::new(|| unsafe { s!("0") });
impl IslandSystem {
/// IslandSystem.cs:81
#[inline]
pub unsafe fn GetCurrentParams() -> Ref<WorldParams> {
(*IslandSystem_currentParams.p()).clone()
}
/// IslandSystem.cs:82
#[inline]
pub unsafe fn GetCurrentSeed() -> WorldSeed {
(*IslandSystem_currentWorldSeed.p())
}
/// IslandSystem.cs:84
pub unsafe fn GetIslandDataAt(gx: i32, gz: i32) -> Ref<IslandSystem_IslandResult> {
let mut cacheKey: (i32, i32) = (gx, gz);
let mut cached: Ref<IslandSystem_IslandResult> = zero::<Ref<IslandSystem_IslandResult>>();
if (*IslandSystem_islandDataCache.p()).TryGetValue(&cacheKey, (&raw const cached).cast_mut()) {
return cached;
}
let mut megaIslandInfo: Ref<MegaIslandSystem_MegaIslandInfo> = MegaIslandSystem::GetMegaIslandCenterInfo(gx, gz, &((*IslandSystem_currentParams.p()).clone()), (*IslandSystem_currentWorldSeed.p()));
let mut radiusMultiplier: f32 = (if !(megaIslandInfo.is_null()) { (*megaIslandInfo.radius.p()) } else { 1f32 });
let mut grid_half_size: i32 = ((*(*IslandSystem_currentParams.p()).gridSize.p()) / 2i32);
let mut grid_centered_x: i32 = (gx - grid_half_size);
let mut grid_centered_z: i32 = (gz - grid_half_size);
let mut typeNoise: f32 = NoiseUtils::valueNoise(((grid_centered_x as f32) * 0.25f32), ((grid_centered_z as f32) * 0.25f32), WorldSeed::new(((*IslandSystem_currentWorldSeed.p()).x + 888f32), ((*IslandSystem_currentWorldSeed.p()).y + 666f32)));
let mut totalRatio: f32 = ((((*(*IslandSystem_currentParams.p()).smallIslandRatio.p()) + (*(*IslandSystem_currentParams.p()).mediumIslandRatio.p())) + (*(*IslandSystem_currentParams.p()).largeIslandRatio.p())) + (*(*IslandSystem_currentParams.p()).megaIslandRatio.p()));
let mut normSmall: f32 = ((*(*IslandSystem_currentParams.p()).smallIslandRatio.p()) / totalRatio);
let mut normMedium: f32 = ((*(*IslandSystem_currentParams.p()).mediumIslandRatio.p()) / totalRatio);
let mut normLarge: f32 = ((*(*IslandSystem_currentParams.p()).largeIslandRatio.p()) / totalRatio);
let mut mediumThreshold: f32 = (normSmall + normMedium);
let mut largeThreshold: f32 = ((normSmall + normMedium) + normLarge);
let mut rMin: f32 = zero::<f32>();
let mut rMax: f32 = zero::<f32>();
let mut shMin: f32 = zero::<f32>();
let mut shMax: f32 = zero::<f32>();
let mut bsMin: f32 = zero::<f32>();
let mut bsMax: f32 = zero::<f32>();
let mut hgMin: f32 = zero::<f32>();
let mut hgMax: f32 = zero::<f32>();
let mut bcMin: f32 = zero::<f32>();
let mut bcMax: f32 = zero::<f32>();
let mut sbMin: f32 = zero::<f32>();
let mut sbMax: f32 = zero::<f32>();
let mut naMin: f32 = zero::<f32>();
let mut naMax: f32 = zero::<f32>();
let mut maMin: f32 = zero::<f32>();
let mut maMax: f32 = zero::<f32>();
let mut mcMin: f32 = zero::<f32>();
let mut mcMax: f32 = zero::<f32>();
let mut msMin: f32 = zero::<f32>();
let mut msMax: f32 = zero::<f32>();
let mut mdMin: f32 = zero::<f32>();
let mut mdMax: f32 = zero::<f32>();
let mut vhMin: f32 = zero::<f32>();
let mut vhMax: f32 = zero::<f32>();
let mut p: Ref<WorldParams> = (*IslandSystem_currentParams.p()).clone();
let mut sc: (i32, i32) = zero::<(i32, i32)>();
let mut start: bool = (({ let __m1 = (*IslandSystem_StartCell.p()); (__m1.has && { sc = __m1.v; true }) } && (sc.0 == gx)) && (sc.1 == gz));
if start {
typeNoise = 1f32;
}
if typeNoise < normSmall {
rMin = (*p.small_radiusMin.p());
rMax = (*p.small_radiusMax.p());
shMin = (*p.small_stepHeightMin.p());
shMax = (*p.small_stepHeightMax.p());
bsMin = (*p.small_beachScaleMin.p());
bsMax = (*p.small_beachScaleMax.p());
hgMin = (*p.small_heightGainMin.p());
hgMax = (*p.small_heightGainMax.p());
bcMin = (*p.small_bandContrastMin.p());
bcMax = (*p.small_bandContrastMax.p());
sbMin = (*p.small_shoreBlendMin.p());
sbMax = (*p.small_shoreBlendMax.p());
naMin = (*p.small_noiseAmpMin.p());
naMax = (*p.small_noiseAmpMax.p());
maMin = (*p.small_mountainAmpMin.p());
maMax = (*p.small_mountainAmpMax.p());
mcMin = (*p.small_mountainCountMin.p());
mcMax = (*p.small_mountainCountMax.p());
msMin = (*p.small_mountainSigmaMin.p());
msMax = (*p.small_mountainSigmaMax.p());
mdMin = (*p.small_mountainDeformMin.p());
mdMax = (*p.small_mountainDeformMax.p());
vhMin = (*p.small_vegetationHeightMin.p());
vhMax = (*p.small_vegetationHeightMax.p());
} else if typeNoise < mediumThreshold {
rMin = (*p.medium_radiusMin.p());
rMax = (*p.medium_radiusMax.p());
shMin = (*p.medium_stepHeightMin.p());
shMax = (*p.medium_stepHeightMax.p());
bsMin = (*p.medium_beachScaleMin.p());
bsMax = (*p.medium_beachScaleMax.p());
hgMin = (*p.medium_heightGainMin.p());
hgMax = (*p.medium_heightGainMax.p());
bcMin = (*p.medium_bandContrastMin.p());
bcMax = (*p.medium_bandContrastMax.p());
sbMin = (*p.medium_shoreBlendMin.p());
sbMax = (*p.medium_shoreBlendMax.p());
naMin = (*p.medium_noiseAmpMin.p());
naMax = (*p.medium_noiseAmpMax.p());
maMin = (*p.medium_mountainAmpMin.p());
maMax = (*p.medium_mountainAmpMax.p());
mcMin = (*p.medium_mountainCountMin.p());
mcMax = (*p.medium_mountainCountMax.p());
msMin = (*p.medium_mountainSigmaMin.p());
msMax = (*p.medium_mountainSigmaMax.p());
mdMin = (*p.medium_mountainDeformMin.p());
mdMax = (*p.medium_mountainDeformMax.p());
vhMin = (*p.medium_vegetationHeightMin.p());
vhMax = (*p.medium_vegetationHeightMax.p());
} else if typeNoise < largeThreshold {
rMin = (*p.large_radiusMin.p());
rMax = (*p.large_radiusMax.p());
shMin = (*p.large_stepHeightMin.p());
shMax = (*p.large_stepHeightMax.p());
bsMin = (*p.large_beachScaleMin.p());
bsMax = (*p.large_beachScaleMax.p());
hgMin = (*p.large_heightGainMin.p());
hgMax = (*p.large_heightGainMax.p());
bcMin = (*p.large_bandContrastMin.p());
bcMax = (*p.large_bandContrastMax.p());
sbMin = (*p.large_shoreBlendMin.p());
sbMax = (*p.large_shoreBlendMax.p());
naMin = (*p.large_noiseAmpMin.p());
naMax = (*p.large_noiseAmpMax.p());
maMin = (*p.large_mountainAmpMin.p());
maMax = (*p.large_mountainAmpMax.p());
mcMin = (*p.large_mountainCountMin.p());
mcMax = (*p.large_mountainCountMax.p());
msMin = (*p.large_mountainSigmaMin.p());
msMax = (*p.large_mountainSigmaMax.p());
mdMin = (*p.large_mountainDeformMin.p());
mdMax = (*p.large_mountainDeformMax.p());
vhMin = (*p.large_vegetationHeightMin.p());
vhMax = (*p.large_vegetationHeightMax.p());
} else {
rMin = (*p.mega_radiusMin.p());
rMax = (*p.mega_radiusMax.p());
shMin = (*p.mega_stepHeightMin.p());
shMax = (*p.mega_stepHeightMax.p());
bsMin = (*p.mega_beachScaleMin.p());
bsMax = (*p.mega_beachScaleMax.p());
hgMin = (*p.mega_heightGainMin.p());
hgMax = (*p.mega_heightGainMax.p());
bcMin = (*p.mega_bandContrastMin.p());
bcMax = (*p.mega_bandContrastMax.p());
sbMin = (*p.mega_shoreBlendMin.p());
sbMax = (*p.mega_shoreBlendMax.p());
naMin = (*p.mega_noiseAmpMin.p());
naMax = (*p.mega_noiseAmpMax.p());
maMin = (*p.mega_mountainAmpMin.p());
maMax = (*p.mega_mountainAmpMax.p());
mcMin = (*p.mega_mountainCountMin.p());
mcMax = (*p.mega_mountainCountMax.p());
msMin = (*p.mega_mountainSigmaMin.p());
msMax = (*p.mega_mountainSigmaMax.p());
mdMin = (*p.mega_mountainDeformMin.p());
mdMax = (*p.mega_mountainDeformMax.p());
vhMin = (*p.mega_vegetationHeightMin.p());
vhMax = (*p.mega_vegetationHeightMax.p());
}
let mut characteristics_seed: WorldSeed = WorldSeed::new(((*IslandSystem_currentWorldSeed.p()).x + 10.1f32), ((*IslandSystem_currentWorldSeed.p()).y - 20.2f32));
let mut characteristics_noise: f32 = NoiseUtils::hash((grid_centered_x as f32), (grid_centered_z as f32), characteristics_seed);
if start {
characteristics_noise = (0.85f32 + (0.15f32 * characteristics_noise));
}
let mut calculated_radius: f32 = (Mathf::Lerp(rMin, rMax, characteristics_noise) * radiusMultiplier);
let mut stepHeightRaw: f32 = Mathf::Lerp(shMin, shMax, characteristics_noise);
let mut beachScaleRaw: f32 = Mathf::Lerp(bsMin, bsMax, characteristics_noise);
let mut sizeFactor: f32 = Mathf::Clamp01(((calculated_radius - 12f32) / 35f32));
let mut stepHeight: f32 = Mathf::Lerp(stepHeightRaw, (stepHeightRaw * 0.7f32), sizeFactor);
let mut beachScale: f32 = Mathf::Lerp(beachScaleRaw, (beachScaleRaw * 0.5f32), sizeFactor);
let mut maxBeachHeight: f32 = 1.5f32;
let mut beachHeight: f32 = (stepHeight * beachScale);
let mut clampFactor: f32 = Mathf::Min(1f32, (maxBeachHeight / Mathf::Max(0.001f32, beachHeight)));
let mut localParams: IslandLocalParams = zero::<IslandLocalParams>();
localParams.radius = calculated_radius;
localParams.stepHeight = stepHeight;
localParams.beachScale = (beachScale * clampFactor);
localParams.heightGain = Mathf::Lerp(hgMin, hgMax, characteristics_noise);
localParams.bandContrast = Mathf::Lerp(bcMin, bcMax, characteristics_noise);
localParams.shoreBlend = Mathf::Lerp(sbMin, sbMax, characteristics_noise);
localParams.noiseAmp = Mathf::Lerp(naMin, naMax, characteristics_noise);
localParams.mountainAmp = Mathf::Lerp(maMin, maMax, characteristics_noise);
localParams.mountainCount = Mathf::Round(Mathf::Lerp(mcMin, mcMax, characteristics_noise));
localParams.mountainSigma = Mathf::Lerp(msMin, msMax, characteristics_noise);
localParams.mountainDeform = Mathf::Lerp(mdMin, mdMax, characteristics_noise);
localParams.vegetationHeight = Mathf::Lerp(vhMin, vhMax, characteristics_noise);
localParams.transitionWidth = Mathf::Lerp(0.3f32, 1.2f32, ((calculated_radius - 10f32) / 35f32));
localParams.slopeSensitivity = 0.6f32;
localParams.maxHexHeight = (Mathf::Lerp(vhMin, vhMax, characteristics_noise) * 0.85f32);
localParams.edges = (*p.edges.p());
localParams.hexR = (*p.hexR.p());
localParams.hexGap = (*p.hexGap.p());
localParams.maxSlope = (*p.maxSlope.p());
localParams.grassThresh = (*p.grassThresh.p());
localParams.beachGrassBlend = (*p.beachGrassBlend.p());
localParams.sandbankMode = false;
let mut cellInfo: CellClassification_CellInfo = CellClassification::GetCellInfoAt(gx, gz, &((*IslandSystem_currentParams.p()).clone()), (*IslandSystem_currentWorldSeed.p()));
localParams.sandbankMode = (cellInfo.type_ == CellType::Sandbank);
if localParams.sandbankMode {
localParams.mountainAmp = 0f32;
localParams.mountainCount = 0f32;
localParams.heightGain = 0.22f32;
localParams.stepHeight = 0.05f32;
localParams.edges = false;
localParams.bandContrast = 0f32;
localParams.noiseAmp = 0.6f32;
localParams.grassThresh = 1f32;
localParams.maxSlope = 1f32;
localParams.shoreBlend = 2f32;
}
let mut island_seed: WorldSeed = WorldSeed::new(((*IslandSystem_currentWorldSeed.p()).x + ((grid_centered_x as f32) * 133.7f32)), ((*IslandSystem_currentWorldSeed.p()).y + ((grid_centered_z as f32) * 73.31f32)));
let mut maxAllowedRadius: f32 = (if radiusMultiplier > 1f32 { localParams.radius } else { 49f32 });
let mut effective_radius: f32 = Mathf::Min(localParams.radius, maxAllowedRadius);
let mut seed_number: f32 = ((island_seed.x + island_seed.y) * 1000000f32);
let mut rng: Ref<NoiseUtils_PRNG> = NoiseUtils_PRNG::new(seed_number);
let mut peaks: List<Ref<PeakData>> = MountainUtils::GeneratePeaks(island_seed, &rng, effective_radius, radiusMultiplier, localParams);
let mut paramsSnapshot: Ref<WorldParams> = (*IslandSystem_currentParams.p()).clone();
let mut lp: IslandLocalParams = localParams;
let mut baseHeightFn: Dl<dyn Fn(f32, f32) -> f32> = { let paramsSnapshot = paramsSnapshot.clone(); let peaks = peaks.clone(); Dl::<dyn Fn(f32, f32) -> f32>::new(std::sync::Arc::new(move |x: f32, z: f32| -> f32 { IslandHeightmap::CalculateIslandHeight(x, z, island_seed, radiusMultiplier, lp, &paramsSnapshot, &peaks)
 })) };
let mut result: Ref<IslandSystem_IslandResult> = { let mut __o2 = IslandSystem_IslandResult::make(); (*__o2.localParams.p()) = localParams;(*__o2.baseHeightFn.p()) = baseHeightFn.clone();__o2 };
(*IslandSystem_islandDataCache.p()).set(cacheKey, result.clone());
return result;

unreachable!()
}
}
