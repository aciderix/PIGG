//! Logic/MountainUtils.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// MountainUtils.cs:5
pub struct MountainUtils {}

/// MountainUtils.cs:7
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MountainUtils_MountainPreset {
pub f1: f32,
pub f2: f32,
pub nf: f32,
pub a1: f32,
pub a2: f32,
pub na: f32,
}
impl Val for MountainUtils_MountainPreset {
const PLAIN: bool = true;
}
impl MountainUtils_MountainPreset {
pub unsafe fn make() -> MountainUtils_MountainPreset {
let mut __o: MountainUtils_MountainPreset = zero();
__o
}
}

/// MountainUtils.cs:12
pub static MountainUtils_DEFORM_PRESETS: Lazy<Arr<MountainUtils_MountainPreset>> = Lazy::new(|| unsafe { Arr::<MountainUtils_MountainPreset>::of([{ let mut __o1 = zero::<MountainUtils_MountainPreset>(); __o1.f1 = 3.2f32;__o1.f2 = 5.7f32;__o1.nf = 6f32;__o1.a1 = 0.04f32;__o1.a2 = 0.02f32;__o1.na = 0.06f32;__o1 }, { let mut __o2 = zero::<MountainUtils_MountainPreset>(); __o2.f1 = 4.1f32;__o2.f2 = 7.3f32;__o2.nf = 5f32;__o2.a1 = 0.04f32;__o2.a2 = 0.02f32;__o2.na = 0.06f32;__o2 }, { let mut __o3 = zero::<MountainUtils_MountainPreset>(); __o3.f1 = 2.8f32;__o3.f2 = 4.9f32;__o3.nf = 7.5f32;__o3.a1 = 0.05f32;__o3.a2 = 0.02f32;__o3.na = 0.07f32;__o3 }, { let mut __o4 = zero::<MountainUtils_MountainPreset>(); __o4.f1 = 5.5f32;__o4.f2 = 2.1f32;__o4.nf = 8f32;__o4.a1 = 0.03f32;__o4.a2 = 0.03f32;__o4.na = 0.06f32;__o4 }, { let mut __o5 = zero::<MountainUtils_MountainPreset>(); __o5.f1 = 3.8f32;__o5.f2 = 6.8f32;__o5.nf = 4.5f32;__o5.a1 = 0.04f32;__o5.a2 = 0.02f32;__o5.na = 0.07f32;__o5 }, { let mut __o6 = zero::<MountainUtils_MountainPreset>(); __o6.f1 = 6.2f32;__o6.f2 = 8.4f32;__o6.nf = 6.2f32;__o6.a1 = 0.03f32;__o6.a2 = 0.02f32;__o6.na = 0.06f32;__o6 }]) });
/// MountainUtils.cs:22
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MountainUtils_MountainResult {
pub height: f32,
pub peakAmplitude: f32,
}
impl Val for MountainUtils_MountainResult {
const PLAIN: bool = true;
}
impl MountainUtils_MountainResult {
pub unsafe fn make() -> MountainUtils_MountainResult {
let mut __o: MountainUtils_MountainResult = zero();
__o
}
}

impl MountainUtils {
/// MountainUtils.cs:28
pub unsafe fn GeneratePeaks(islandSeed: WorldSeed, rng: &Ref<NoiseUtils_PRNG>, radius: f32, radiusMultiplier: f32, localParams: IslandLocalParams) -> List<Ref<PeakData>> {
let mut peak_count: i32 = Mathf::Max_2(0i32, Mathf::FloorToInt(localParams.mountainCount));
let mut peaks: List<Ref<PeakData>> = ListV::<Ref<PeakData>>::new();
{
let mut i: i32 = 0i32;
'l1: while i < peak_count {
{
let mut ang: f32 = ((NoiseUtils_PRNG::Next(&*(*rng)) * 3.1415927f32) * 2f32);
let mut rad: f32 = ((NoiseUtils_PRNG::Next(&*(*rng)) * radius) * 0.9f32);
let mut x: f32 = (Mathf::Cos(ang) * rad);
let mut z: f32 = (Mathf::Sin(ang) * rad);
let mut a: f32 = (0.6f32 + (0.7f32 * NoiseUtils_PRNG::Next(&*(*rng))));
let mut baseSigma: f32 = ((localParams.mountainSigma * (0.7f32 + (0.6f32 * NoiseUtils_PRNG::Next(&*(*rng))))) * radiusMultiplier);
let mut anisotropy: f32 = (1.3f32 + (NoiseUtils_PRNG::Next(&*(*rng)) * 0.9f32));
let mut sigmaMajor: f32 = (baseSigma * anisotropy);
let mut sigmaMinor: f32 = (baseSigma / anisotropy);
let mut ridgeAngle: f32 = ((NoiseUtils_PRNG::Next(&*(*rng)) * 3.1415927f32) * 2f32);
peaks.Add(({ let mut __o2 = PeakData::make(); (*__o2.x.p()) = x;(*__o2.z.p()) = z;(*__o2.a.p()) = a;(*__o2.sigma.p()) = baseSigma;(*__o2.sigmaMajor.p()) = sigmaMajor;(*__o2.sigmaMinor.p()) = sigmaMinor;(*__o2.ridgeDirCos.p()) = Mathf::Cos(ridgeAngle);(*__o2.ridgeDirSin.p()) = Mathf::Sin(ridgeAngle);(*__o2.id.p()) = i;(*__o2.deformAngle.p()) = ridgeAngle;(*__o2.groovePhase.p()) = ((NoiseUtils_PRNG::Next(&*(*rng)) * 3.1415927f32) * 2f32);__o2 }));
}
i += 1;
}
}
return peaks;

unreachable!()
}
/// MountainUtils.cs:64
pub unsafe fn CalculateMountainHeight(x: f32, z: f32, h: f32, peaks: &List<Ref<PeakData>>, islandSeed: WorldSeed, localParams: IslandLocalParams, currentParams: &Ref<WorldParams>, SEA_LEVEL: f32) -> MountainUtils_MountainResult {
let mut m_: f32 = 0f32;
let mut maxPeakAmplitude: f32 = 0f32;
{
let __a1 = peaks;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut p: Ref<PeakData> = (*__x1).clone();
maxPeakAmplitude = Mathf::Max(maxPeakAmplitude, (*p.a.p()));
let mut dx: f32 = (x - (*p.x.p()));
let mut dz: f32 = (z - (*p.z.p()));
let mut rx: f32 = ((dx * (*p.ridgeDirCos.p())) + (dz * (*p.ridgeDirSin.p())));
let mut rz: f32 = (((-dx) * (*p.ridgeDirSin.p())) + (dz * (*p.ridgeDirCos.p())));
let mut d2_elliptic: f32 = (((rx * rx) / ((*p.sigmaMajor.p()) * (*p.sigmaMajor.p()))) + ((rz * rz) / ((*p.sigmaMinor.p()) * (*p.sigmaMinor.p()))));
let mut peakHeightComponent_base: f32 = ((*p.a.p()) * Mathf::Exp(((-0.5f32) * d2_elliptic)));
let mut provisionalHeight: f32 = (h + ((peakHeightComponent_base * 4.2f32) * localParams.mountainAmp));
let mut mountainTopStart: f32 = (SEA_LEVEL + 2.5f32);
let mut mountainTopEnd: f32 = (SEA_LEVEL + 7f32);
let mut t_altitude: f32 = Mathf::Clamp01(((provisionalHeight - mountainTopStart) / (mountainTopEnd - mountainTopStart)));
let mut t_altitude_smooth: f32 = (t_altitude * t_altitude);
let mut gamma_low: f32 = 1f32;
let mut gamma_high: f32 = 1.9f32;
let mut gammaPeak: f32 = Mathf::Lerp(gamma_low, gamma_high, t_altitude_smooth);
let mut normalized: f32 = Mathf::Clamp01((peakHeightComponent_base / (*p.a.p())));
let mut sharpenedNormalized: f32 = Mathf::Pow(normalized, gammaPeak);
let mut peakHeightComponent: f32 = ((*p.a.p()) * sharpenedNormalized);
m_ += peakHeightComponent;
let mut sigma2_5_elliptic: f32 = 6.25f32;
if (d2_elliptic < sigma2_5_elliptic) && (t_altitude > 0.01f32) {
let mut peakAngle: f32 = Mathf::Atan2(rz, rx);
let mut influence: f32 = Mathf::Exp((((-0.5f32) * d2_elliptic) / 1.5f32));
let mut euclideanDist: f32 = Mathf::Sqrt(((dx * dx) + (dz * dz)));
let mut smoothedInfluence: f32 = (influence * Mathf::Min(1f32, (euclideanDist / ((*p.sigma.p()) * 0.5f32))));
let mut preset: MountainUtils_MountainPreset = (*(*MountainUtils_DEFORM_PRESETS.p()).at(((*p.id.p()) % (*MountainUtils_DEFORM_PRESETS.p()).Length())));
let mut rotatedAngle: f32 = (peakAngle + (*p.deformAngle.p()));
let mut ridgeSideRaw: f32 = (Mathf::Abs(rz) / ((*p.sigmaMinor.p()) * 0.6f32));
let mut ridgeSideFactor: f32 = Mathf::Clamp01(ridgeSideRaw);
ridgeSideFactor *= ridgeSideFactor;
let mut striationNoise: f32 = NoiseUtils::valueNoise(((rx * 0.08f32) + (islandSeed.x * 0.13f32)), ((rz * 0.08f32) + (islandSeed.y * 0.17f32)), islandSeed);
let mut striationMod: f32 = (0.5f32 + (0.5f32 * striationNoise));
let mut d1: f32 = (Mathf::Sin((rotatedAngle * Mathf::Round(preset.f1))) * preset.a1);
let mut d2val: f32 = (Mathf::Sin((rotatedAngle * Mathf::Round(preset.f2))) * preset.a2);
let mut d3: f32 = (((NoiseUtils::valueNoise((Mathf::Cos(rotatedAngle) * preset.nf), (Mathf::Sin(rotatedAngle) * preset.nf), islandSeed) - 0.5f32) * 2f32) * preset.na);
let mut d: f32 = ((d1 + d2val) + d3);
d *= (smoothedInfluence * ridgeSideFactor) * striationMod;
let mut maxStep: f32 = 0.08f32;
d = Mathf::Clamp(d, (-maxStep), maxStep);
let mut irregularityAmplitude: f32 = (((*p.a.p()) * localParams.mountainDeform) * t_altitude_smooth);
m_ += d * irregularityAmplitude;
}
}
}
if ((*(*currentParams).ridgedEnabled.p()) && (m_ > 0.01f32)) && (localParams.mountainDeform > 0.05f32) {
let mut ridgeValue: f32 = NoiseUtils::ridgedMultifractal((x * (*(*currentParams).ridgedScale.p())), (z * (*(*currentParams).ridgedScale.p())), islandSeed, (*(*currentParams).ridgedH.p()), 2f32, (*(*currentParams).ridgedOctaves.p()), (*(*currentParams).ridgedOffset.p()), (*(*currentParams).ridgedGain.p()));
let mut ridgeInfluence: f32 = Mathf::Clamp01((m_ / (maxPeakAmplitude * (((*peaks).Count()) as f32))));
let mut ridgeContribution: f32 = (((ridgeValue * ridgeInfluence) * localParams.mountainDeform) * (*(*currentParams).ridgedIntensity.p()));
m_ += ridgeContribution;
}
return { let mut __o2 = zero::<MountainUtils_MountainResult>(); __o2.height = ((m_ * 4.2f32) * localParams.mountainAmp);__o2.peakAmplitude = maxPeakAmplitude;__o2 };

unreachable!()
}
}
