using System.Collections.Generic;

namespace TreasureDigger.Logic
{
    public static class MountainUtils
    {
        public struct MountainPreset
        {
            public float f1, f2, nf, a1, a2, na;
        }

        public static readonly MountainPreset[] DEFORM_PRESETS = new MountainPreset[]
        {
            new MountainPreset { f1 = 3.2f, f2 = 5.7f, nf = 6.0f, a1 = 0.04f, a2 = 0.02f, na = 0.06f },
            new MountainPreset { f1 = 4.1f, f2 = 7.3f, nf = 5.0f, a1 = 0.04f, a2 = 0.02f, na = 0.06f },
            new MountainPreset { f1 = 2.8f, f2 = 4.9f, nf = 7.5f, a1 = 0.05f, a2 = 0.02f, na = 0.07f },
            new MountainPreset { f1 = 5.5f, f2 = 2.1f, nf = 8.0f, a1 = 0.03f, a2 = 0.03f, na = 0.06f },
            new MountainPreset { f1 = 3.8f, f2 = 6.8f, nf = 4.5f, a1 = 0.04f, a2 = 0.02f, na = 0.07f },
            new MountainPreset { f1 = 6.2f, f2 = 8.4f, nf = 6.2f, a1 = 0.03f, a2 = 0.02f, na = 0.06f },
        };

        public struct MountainResult
        {
            public float height;
            public float peakAmplitude;
        }

        public static List<PeakData> GeneratePeaks(WorldSeed islandSeed, NoiseUtils.PRNG rng, float radius, float radiusMultiplier, IslandLocalParams localParams)
        {
            int peak_count = Mathf.Max(0, Mathf.FloorToInt(localParams.mountainCount));
            List<PeakData> peaks = new List<PeakData>();

            for (int i = 0; i < peak_count; i++)
            {
                float ang = rng.Next() * Mathf.PI * 2;
                float rad = rng.Next() * radius * 0.9f;
                float x = Mathf.Cos(ang) * rad;
                float z = Mathf.Sin(ang) * rad;
                float a = 0.6f + 0.7f * rng.Next();
                float baseSigma = localParams.mountainSigma * (0.7f + 0.6f * rng.Next()) * radiusMultiplier;
                float anisotropy = 1.3f + rng.Next() * 0.9f;
                float sigmaMajor = baseSigma * anisotropy;
                float sigmaMinor = baseSigma / anisotropy;
                float ridgeAngle = rng.Next() * Mathf.PI * 2;

                peaks.Add(new PeakData
                {
                    x = x,
                    z = z,
                    a = a,
                    sigma = baseSigma,
                    sigmaMajor = sigmaMajor,
                    sigmaMinor = sigmaMinor,
                    ridgeDirCos = Mathf.Cos(ridgeAngle),
                    ridgeDirSin = Mathf.Sin(ridgeAngle),
                    id = i,
                    deformAngle = ridgeAngle,
                    groovePhase = rng.Next() * Mathf.PI * 2
                });
            }
            return peaks;
        }

        public static MountainResult CalculateMountainHeight(
            float x, float z,
            float h,
            List<PeakData> peaks,
            WorldSeed islandSeed,
            IslandLocalParams localParams,
            WorldParams currentParams,
            float SEA_LEVEL)
        {
            float m = 0;
            float maxPeakAmplitude = 0;

            foreach (var p in peaks)
            {
                maxPeakAmplitude = Mathf.Max(maxPeakAmplitude, p.a);
                float dx = x - p.x;
                float dz = z - p.z;
                float rx = dx * p.ridgeDirCos + dz * p.ridgeDirSin;
                float rz = -dx * p.ridgeDirSin + dz * p.ridgeDirCos;
                float d2_elliptic = (rx * rx) / (p.sigmaMajor * p.sigmaMajor) + (rz * rz) / (p.sigmaMinor * p.sigmaMinor);
                float peakHeightComponent_base = p.a * Mathf.Exp(-0.5f * d2_elliptic);
                float provisionalHeight = h + (peakHeightComponent_base * 4.2f * localParams.mountainAmp);

                float mountainTopStart = SEA_LEVEL + 2.5f;
                float mountainTopEnd = SEA_LEVEL + 7.0f;
                float t_altitude = Mathf.Clamp01((provisionalHeight - mountainTopStart) / (mountainTopEnd - mountainTopStart));
                float t_altitude_smooth = t_altitude * t_altitude;

                float gamma_low = 1.0f;
                float gamma_high = 1.9f;
                float gammaPeak = Mathf.Lerp(gamma_low, gamma_high, t_altitude_smooth);

                float normalized = Mathf.Clamp01(peakHeightComponent_base / p.a);
                float sharpenedNormalized = Mathf.Pow(normalized, gammaPeak);
                float peakHeightComponent = p.a * sharpenedNormalized;

                m += peakHeightComponent;

                float sigma2_5_elliptic = 2.5f * 2.5f;
                if (d2_elliptic < sigma2_5_elliptic && t_altitude > 0.01f)
                {
                    float peakAngle = Mathf.Atan2(rz, rx);
                    float influence = Mathf.Exp(-0.5f * d2_elliptic / 1.5f);
                    float euclideanDist = Mathf.Sqrt(dx * dx + dz * dz);
                    float smoothedInfluence = influence * Mathf.Min(1, euclideanDist / (p.sigma * 0.5f));
                    var preset = DEFORM_PRESETS[p.id % DEFORM_PRESETS.Length];
                    float rotatedAngle = peakAngle + p.deformAngle;

                    float ridgeSideRaw = Mathf.Abs(rz) / (p.sigmaMinor * 0.6f);
                    float ridgeSideFactor = Mathf.Clamp01(ridgeSideRaw);
                    ridgeSideFactor *= ridgeSideFactor;

                    float striationNoise = NoiseUtils.valueNoise(rx * 0.08f + islandSeed.x * 0.13f, rz * 0.08f + islandSeed.y * 0.17f, islandSeed);
                    float striationMod = 0.5f + 0.5f * striationNoise;

                    // Godot port fix: non-integer multiples of the angle around the peak jumped where it wraps (a seam
                    // on every mountain's flank); rounded to whole multiples, continuous all round.
                    float d1 = Mathf.Sin(rotatedAngle * Mathf.Round(preset.f1)) * preset.a1;
                    float d2val = Mathf.Sin(rotatedAngle * Mathf.Round(preset.f2)) * preset.a2;
                    float d3 = (NoiseUtils.valueNoise(Mathf.Cos(rotatedAngle) * preset.nf, Mathf.Sin(rotatedAngle) * preset.nf, islandSeed) - 0.5f) * 2.0f * preset.na;

                    float d = (d1 + d2val + d3);
                    d *= smoothedInfluence * ridgeSideFactor * striationMod;

                    float maxStep = 0.08f;
                    d = Mathf.Clamp(d, -maxStep, maxStep);
                    float irregularityAmplitude = p.a * localParams.mountainDeform * t_altitude_smooth;
                    m += d * irregularityAmplitude;
                }
            }

            if (currentParams.ridgedEnabled && m > 0.01f && localParams.mountainDeform > 0.05f)
            {
                float ridgeValue = NoiseUtils.ridgedMultifractal(
                    x * currentParams.ridgedScale,
                    z * currentParams.ridgedScale,
                    islandSeed,
                    currentParams.ridgedH,
                    2.0f,
                    currentParams.ridgedOctaves,
                    currentParams.ridgedOffset,
                    currentParams.ridgedGain
                );
                float ridgeInfluence = Mathf.Clamp01(m / (maxPeakAmplitude * peaks.Count));
                float ridgeContribution = ridgeValue * ridgeInfluence * localParams.mountainDeform * currentParams.ridgedIntensity;
                m += ridgeContribution;
            }

            return new MountainResult { height = m * 4.2f * localParams.mountainAmp, peakAmplitude = maxPeakAmplitude };
        }
    }
}
