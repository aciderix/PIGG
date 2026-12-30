//! Logic/IslandHeightmap.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// IslandHeightmap.cs:8
pub struct IslandHeightmap {}

impl IslandHeightmap {
/// IslandHeightmap.cs:10
#[inline]
pub unsafe fn SmoothStep01(mut t: f32) -> f32 {
t = Mathf::Clamp01(t);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// IslandHeightmap.cs:16
pub unsafe fn CalculateIslandHeight(x: f32, z: f32, islandSeed: WorldSeed, radiusMultiplier: f32, localParams: IslandLocalParams, currentParams: &Ref<WorldParams>, peaks: &List<Ref<PeakData>>) -> f32 {
let mut noiseScale: f32 = (1f32 / Mathf::Max(1f32, (radiusMultiplier * 0.7f32)));
let mut warpFreq: f32 = (0.018f32 * noiseScale);
let mut warpAmp: f32 = (localParams.radius * 0.18f32);
let mut nx: f32 = ((NoiseUtils::valueNoise((x * warpFreq), (z * warpFreq), islandSeed) - 0.5f32) * 2f32);
let mut nz: f32 = ((NoiseUtils::valueNoise(((x + 200f32) * warpFreq), ((z - 200f32) * warpFreq), islandSeed) - 0.5f32) * 2f32);
let mut wx: f32 = (x + (nx * warpAmp));
let mut wz: f32 = (z + (nz * warpAmp));
let mut R: f32 = localParams.radius;
let mut r: f32 = Mathf::Sqrt(((wx * wx) + (wz * wz)));
let mut angle: f32 = Mathf::Atan2(wz, wx);
let mut centerDist: f32 = Mathf::Min(1f32, (r / (R * 0.3f32)));
let mut smoothFactor: f32 = (centerDist * centerDist);
let mut sinA: f32 = Mathf::Sin(angle);
let mut cosA: f32 = Mathf::Cos(angle);
let mut sin2A: f32 = ((2f32 * sinA) * cosA);
let mut cos2A: f32 = ((cosA * cosA) - (sinA * sinA));
let mut cos2: f32 = (cosA * cosA);
let mut cos4: f32 = (cos2 * cos2);
let mut sin5A: f32 = (sinA * (((16f32 * cos4) - (12f32 * cos2)) + 1f32));
let mut sin4A: f32 = ((2f32 * sin2A) * cos2A);
let mut cos4A: f32 = ((cos2A * cos2A) - (sin2A * sin2A));
let mut sin8A: f32 = ((2f32 * sin4A) * cos4A);
let mut l1: f32 = ((Mathf::Sin((islandSeed.x * 0.01f32)) * cos2A) + (Mathf::Cos((islandSeed.x * 0.01f32)) * sin2A));
let mut l2: f32 = ((Mathf::Sin((islandSeed.y * 0.01f32)) * cos2A) + (Mathf::Cos((islandSeed.y * 0.01f32)) * sin5A));
let mut l3: f32 = ((Mathf::Sin((islandSeed.x * 0.02f32)) * cos2A) + (Mathf::Cos((islandSeed.x * 0.02f32)) * sin8A));
let mut angleOffset1: f32 = ((Mathf::Sin((angle * 4f32)) * 5f32) + (Mathf::Cos((angle * 2f32)) * 3f32));
let mut angleOffset2: f32 = ((Mathf::Sin((angle * 5f32)) * 3f32) + (Mathf::Cos((angle * 5f32)) * 2f32));
let mut c1: f32 = ((NoiseUtils::valueNoise(((x * 0.08f32) + angleOffset1), ((z * 0.08f32) + angleOffset1), islandSeed) * 0.025f32) * smoothFactor);
let mut c2: f32 = ((NoiseUtils::valueNoise(((x * 0.15f32) + angleOffset2), ((z * 0.15f32) + angleOffset2), islandSeed) * 0.015f32) * smoothFactor);
let mut trigReduction: f32 = (1f32 / Mathf::Max(1f32, (radiusMultiplier * 0.6f32)));
let mut l1_scaled: f32 = (((l1 * 0.05f32) * smoothFactor) * trigReduction);
let mut l2_scaled: f32 = (((l2 * 0.025f32) * smoothFactor) * trigReduction);
let mut l3_scaled: f32 = (((l3 * 0.015f32) * smoothFactor) * trigReduction);
let mut effR: f32 = (R * (((((1f32 + l1_scaled) + l2_scaled) + l3_scaled) + c1) + c2));
let mut norm: f32 = (r / effR);
let mut e1: f32 = (NoiseUtils::valueNoise(((x * 0.15f32) * noiseScale), ((z * 0.15f32) * noiseScale), islandSeed) * 0.18f32);
let mut e2: f32 = (NoiseUtils::valueNoise(((x * 0.35f32) * noiseScale), ((z * 0.35f32) * noiseScale), islandSeed) * 0.08f32);
let mut baseFall: f32 = (1f32 - ((norm + e1) + e2));
let mut sin2: f32 = (sinA * sinA);
let mut sin3A: f32 = (sinA * (3f32 - (4f32 * sin2)));
let mut megaIslandReduction: f32 = (1f32 / Mathf::Max(1f32, (radiusMultiplier * 0.8f32)));
let mut angleVariation: f32 = (((sin3A * 0.05f32) * smoothFactor) * megaIslandReduction);
let mut radialOffset1: f32 = ((Mathf::Sin((angle * 4f32)) * 4f32) + (Mathf::Cos((angle * 3f32)) * 3.5f32));
let mut radialOffset2: f32 = ((Mathf::Sin((angle * 7f32)) * 2.5f32) + (Mathf::Cos((angle * 5f32)) * 2f32));
let mut radialNoise: f32 = ((NoiseUtils::valueNoise(((x * 0.06f32) + radialOffset1), ((z * 0.06f32) + radialOffset1), islandSeed) * 0.1f32) + (NoiseUtils::valueNoise(((x * 0.12f32) + radialOffset2), ((z * 0.12f32) + radialOffset2), islandSeed) * 0.05f32));
let mut falloffVariation: f32 = ((((radialNoise - 0.5f32) * 0.12f32) * smoothFactor) * megaIslandReduction);
let mut distanceRatio: f32 = Mathf::Min(1f32, (r / effR));
let mut interiorFactor: f32 = (1f32 - (distanceRatio * distanceRatio));
let mut sizeFactor: f32 = Mathf::Min(1f32, ((localParams.radius - 12f32) / 35f32));
let mut maxSoftening: f32 = Mathf::Lerp(1f32, 0.6f32, sizeFactor);
let mut centerSoftening: f32 = (interiorFactor * (1.8f32 * maxSoftening));
let mut h_base: f32 = zero::<f32>();
if baseFall > 0f32 {
let mut baseExponent: f32 = (2.8f32 - centerSoftening);
let mut variedExponent: f32 = (baseExponent * ((1f32 + angleVariation) + falloffVariation));
h_base = (Mathf::Pow(baseFall, variedExponent) * 3.2f32);
} else {
let mut depthFactor: f32 = (0.8f32 + (R / 7.5f32));
h_base = ((-depthFactor) * Mathf::Pow((-baseFall), 2f32));
}
let mut h: f32 = h_base;
if (localParams.mountainAmp > 0f32) && ((*peaks).Count() > 0i32) {
let mut mtData: MountainUtils_MountainResult = MountainUtils::CalculateMountainHeight(x, z, h, peaks, islandSeed, localParams, currentParams, 0f32);
h += mtData.height;
}
let mut mountainZoneFactor: f32 = 1f32;
if (radiusMultiplier > 2f32) && ((*peaks).Count() > 0i32) {
let mut minDistanceToMountain: f32 = f32::MAX;
let mut maxMountainSigma: f32 = 0f32;
{
let __a1 = peaks;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut peak: Ref<PeakData> = (*__x1).clone();
let mut dx: f32 = (x - (*peak.x.p()));
let mut dz: f32 = (z - (*peak.z.p()));
let mut dist: f32 = Mathf::Sqrt(((dx * dx) + (dz * dz)));
minDistanceToMountain = Mathf::Min(minDistanceToMountain, dist);
maxMountainSigma = Mathf::Max(maxMountainSigma, (*peak.sigma.p()));
}
}
let mut innerRadius: f32 = (maxMountainSigma * 2.5f32);
let mut outerRadius: f32 = (maxMountainSigma * 3.5f32);
if minDistanceToMountain > innerRadius {
if minDistanceToMountain < outerRadius {
let mut transitionWidth: f32 = (outerRadius - innerRadius);
mountainZoneFactor = (1f32 - ((minDistanceToMountain - innerRadius) / transitionWidth));
} else {
mountainZoneFactor = 0f32;
}
}
}
let mut heightAttenuationFactor: f32 = 1f32;
let mut heightAttenuationT: f32 = 0f32;
if (radiusMultiplier > 2f32) && ((*peaks).Count() > 0i32) {
let mut minDistanceToMountain: f32 = f32::MAX;
let mut maxMountainSigma: f32 = 0f32;
{
let __a2 = peaks;
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut p: Ref<PeakData> = (*__x2).clone();
let mut distSq: f32 = (((x - (*p.x.p())) * (x - (*p.x.p()))) + ((z - (*p.z.p())) * (z - (*p.z.p()))));
if distSq < minDistanceToMountain {
minDistanceToMountain = distSq;
}
if (*p.sigma.p()) > maxMountainSigma {
maxMountainSigma = (*p.sigma.p());
}
}
}
minDistanceToMountain = Mathf::Sqrt(minDistanceToMountain);
let mut fullHeightRadius: f32 = (maxMountainSigma * 2f32);
let mut transitionRadius: f32 = (maxMountainSigma * 5f32);
if minDistanceToMountain > fullHeightRadius {
if minDistanceToMountain < transitionRadius {
let mut transitionWidth: f32 = (transitionRadius - fullHeightRadius);
heightAttenuationT = ((minDistanceToMountain - fullHeightRadius) / transitionWidth);
heightAttenuationFactor = (1f32 - (heightAttenuationT * heightAttenuationT));
} else {
heightAttenuationT = 1f32;
heightAttenuationFactor = 0f32;
}
}
}
if heightAttenuationFactor < 1f32 {
let mut t: f32 = heightAttenuationT;
let mut blend: f32 = (t * t);
let mut shallowDepth: f32 = (-0.3f32);
let mut deepDepth: f32 = (-1.8f32);
let mut targetHeight: f32 = Mathf::Lerp(shallowDepth, deepDepth, t);
h = Mathf::Lerp(h, targetHeight, blend);
}
let mut maxNoiseReduction: f32 = Mathf::Lerp(0.7f32, 0.3f32, sizeFactor);
let mut noiseReduction: f32 = (1f32 - (interiorFactor * maxNoiseReduction));
let mut NOISE_SCALE: f32 = (0.12f32 * noiseScale);
{ let __o4 = h; let __r5 = (((((NoiseUtils::valueNoise((x * NOISE_SCALE), (z * NOISE_SCALE), islandSeed) - 0.5f32) * 2f32) * localParams.noiseAmp) * noiseReduction) * mountainZoneFactor); h = __o4 + __r5; }
{ let __o7 = h; let __r8 = ((((NoiseUtils::valueNoise(((x * 0.25f32) * noiseScale), ((z * 0.25f32) * noiseScale), islandSeed) - 0.5f32) * 0.35f32) * noiseReduction) * mountainZoneFactor); h = __o7 + __r8; }
let mut angleC: f32 = (3f32 * sinA);
{ let __o10 = h; let __r11 = ((((NoiseUtils::valueNoise((((x * 0.5f32) * noiseScale) + angleC), (((z * 0.5f32) * noiseScale) - angleC), islandSeed) - 0.5f32) * 0.15f32) * noiseReduction) * mountainZoneFactor); h = __o10 + __r11; }
let mut maxDist: f32 = (effR * 0.92f32);
if r > maxDist {
let mut t: f32 = Mathf::Clamp01(((r - maxDist) / (effR * 0.2f32)));
h = Mathf::Lerp(h, h_base, (t * t));
}
let mut hBeforeShore: f32 = h;
let mut distanceToNearestMountain2: f32 = f32::MAX;
{
let __a12 = peaks;
let mut __i12 = 0i32;
'l12: while __i12 < __a12.Count() {
let __x12 = __a12.at(__i12);
__i12 += 1;
let mut peak: Ref<PeakData> = (*__x12).clone();
let mut dx: f32 = (x - (*peak.x.p()));
let mut dz: f32 = (z - (*peak.z.p()));
let mut distToMountain: f32 = Mathf::Sqrt(((dx * dx) + (dz * dz)));
distanceToNearestMountain2 = Mathf::Min(distanceToNearestMountain2, distToMountain);
}
}
let mut mountainInfluenceRadius: f32 = (15f32 * radiusMultiplier);
let mut mountainExclusionFactor: f32 = Mathf::Clamp01(((distanceToNearestMountain2 - (mountainInfluenceRadius * 0.5f32)) / (mountainInfluenceRadius * 0.5f32)));
let mut above: f32 = (hBeforeShore - 0f32);
let mut maxBlendHeight: f32 = localParams.shoreBlend;
if ((above > 0f32) && (above < maxBlendHeight)) && (mountainExclusionFactor > 0.01f32) {
let mut distanceFromEdge: f32 = Mathf::Max(0f32, (effR - r));
let mut maxBlendWorldWidth: f32 = Mathf::Min((localParams.radius * 0.3f32), 25f32);
let mut edgeBlend: f32 = (1f32 - IslandHeightmap::SmoothStep01(((distanceFromEdge - (maxBlendWorldWidth * 0.6f32)) / (maxBlendWorldWidth * 0.4f32))));
let mut slopeApprox: f32 = (above / Mathf::Max(0.5f32, (distanceFromEdge + 0.001f32)));
let mut minSlope: f32 = 0.2f32;
let mut maxSlope: f32 = 1.5f32;
let mut steep01: f32 = Mathf::Clamp01(((slopeApprox - minSlope) / (maxSlope - minSlope)));
let mut heightFactor: f32 = (1f32 - (above / maxBlendHeight));
let mut slopeReduction: f32 = (1f32 - (steep01 * 0.7f32));
let mut k: f32 = (((heightFactor * mountainExclusionFactor) * slopeReduction) * edgeBlend);
h = Mathf::Lerp(hBeforeShore, 0f32, (k * k));
} else {
h = hBeforeShore;
}
if (*(*currentParams).fractalNoiseEnabled.p()) && ((*(*currentParams).fractalNoiseAmplitude.p()) > 0f32) {
let mut fractalSeed: WorldSeed = WorldSeed::new((islandSeed.x + 500.5f32), (islandSeed.y + 300.3f32));
let mut fbmValue: f32 = NoiseUtils::fractalNoise(x, z, fractalSeed, (*(*currentParams).fractalNoiseOctaves.p()), (*(*currentParams).fractalNoiseScale.p()), (*(*currentParams).fractalNoiseLacunarity.p()), (*(*currentParams).fractalNoisePersistence.p()));
let mut heightAboveWater: f32 = (h - 0f32);
let mut waterlineStabilizationZone: f32 = 1f32;
let mut distanceFromWaterline: f32 = Mathf::Abs(heightAboveWater);
let mut waterlineStabilization: f32 = 1f32;
if distanceFromWaterline < waterlineStabilizationZone {
waterlineStabilization = (distanceFromWaterline / waterlineStabilizationZone);
waterlineStabilization = ((waterlineStabilization * waterlineStabilization) * waterlineStabilization);
}
if heightAboveWater >= 0f32 {
let mut heightInfluence: f32 = Mathf::Min(1f32, (heightAboveWater / 2f32));
let mut amplitude: f32 = (((*(*currentParams).fractalNoiseAmplitude.p()) * (0.3f32 + (0.7f32 * heightInfluence))) * waterlineStabilization);
h += (fbmValue * amplitude) * mountainZoneFactor;
} else {
let mut depth: f32 = Mathf::Abs(heightAboveWater);
let mut maxSmoothDepth: f32 = 3f32;
let mut depthRatio: f32 = Mathf::Min(1f32, (depth / maxSmoothDepth));
let mut smoothFactor2: f32 = ((*(*currentParams).fractalNoiseUnderwaterSmoothness.p()) * (depthRatio * depthRatio));
let mut underwaterAmplitude: f32 = ((((*(*currentParams).fractalNoiseAmplitude.p()) * (1f32 - smoothFactor2)) * 0.2f32) * waterlineStabilization);
h += (fbmValue * underwaterAmplitude) * mountainZoneFactor;
}
}
if (localParams.mountainAmp > 0f32) && (localParams.mountainDeform > 0f32) {
let mut heightAboveWater: f32 = (h - 0f32);
if heightAboveWater > 0.2f32 {
let mut hybridSeed: WorldSeed = WorldSeed::new((islandSeed.x + 1717.3f32), (islandSeed.y + 3434.7f32));
let mut hm: f32 = NoiseUtils::hybridMultifractal((x * 0.08f32), (z * 0.08f32), hybridSeed, 0.85f32, 2.1f32, 4i32, 0.9f32, 1f32);
let mut hmCentered: f32 = ((hm - 0.5f32) * 2f32);
let mut altitudeFactor: f32 = Mathf::Clamp01((heightAboveWater / 4f32));
let mut deformStrength: f32 = (((localParams.mountainDeform * localParams.mountainAmp) * altitudeFactor) * mountainZoneFactor);
let mut megaNerf: f32 = (1f32 / Mathf::Max(1f32, (radiusMultiplier * 0.7f32)));
let mut finalAmp: f32 = ((*(*currentParams).fractalNoiseAmplitude.p()) * 0.6f32);
h += ((hmCentered * finalAmp) * deformStrength) * megaNerf;
}
}
let mut distanceFromSeaLevel: f32 = Mathf::Abs((h - 0f32));
let mut shorelineNoiseZone: f32 = 1f32;
if distanceFromSeaLevel < shorelineNoiseZone {
let mut shorelineInfluence: f32 = (1f32 - (distanceFromSeaLevel / shorelineNoiseZone));
let mut smoothInfluence: f32 = (shorelineInfluence * shorelineInfluence);
let mut shorelineSeed: WorldSeed = WorldSeed::new((islandSeed.x + 999.9f32), (islandSeed.y + 777.7f32));
let mut shorelineNoise: f32 = NoiseUtils::fractalNoise(x, z, shorelineSeed, 3i32, 0.08f32, 2f32, 0.5f32);
let mut shorelineAmplitude: f32 = (0.4f32 * smoothInfluence);
h += shorelineNoise * shorelineAmplitude;
}
if (*peaks).Count() > 0i32 {
let mut nearMountain: f32 = (1f32 - IslandHeightmap::SmoothStep01(((distanceToNearestMountain2 - (mountainInfluenceRadius * 0.8f32)) / (mountainInfluenceRadius * 0.2f32))));
let mut belowSea: f32 = (1f32 - IslandHeightmap::SmoothStep01(((hBeforeShore + 0.3f32) / 0.3f32)));
let mut w: f32 = (nearMountain * belowSea);
if w > 0f32 {
h = Mathf::Lerp(h, Mathf::Min(h, 0f32), w);
}
}
h *= localParams.heightGain;
if localParams.sandbankMode && (h >= 0f32) {
let mut h_above: f32 = (h - 0f32);
if h_above < 0.05f32 {
let mut t: f32 = (h_above / 0.05f32);
h = (h - ((1f32 - t) * 0.02f32));
}
}
let mut dist_to_floor: f32 = (h - (-2f32));
if dist_to_floor < 1.99f32 {
let mut t: f32 = (1f32 - Mathf::Clamp01((dist_to_floor / 1.99f32)));
h = Mathf::Lerp(h, (-2f32), (t * t));
}
return Mathf::Max(h, (-2f32));

unreachable!()
}
}
