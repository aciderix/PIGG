using System.Collections.Generic;

namespace TreasureDigger.Logic
{
/// <summary>Port of the Unity IslandHeightmap (same operations, same order), with the step
/// discontinuities of the original smoothed (marked "Godot port fix").</summary>

public static class IslandHeightmap
{
    private static float SmoothStep01(float t)
    {
        t = Mathf.Clamp01(t);
        return t * t * (3f - 2f * t);
    }

    public static float CalculateIslandHeight(
        float x,
        float z,
        WorldSeed islandSeed,
        float radiusMultiplier,
        IslandLocalParams localParams,
        WorldParams currentParams,
        List<PeakData> peaks
    )
    {
        float noiseScale = 1.0f / Mathf.Max(1f, radiusMultiplier * 0.7f);

        float warpFreq = 0.018f * noiseScale;
        float warpAmp = localParams.radius * 0.18f;
        float nx = (NoiseUtils.valueNoise(x * warpFreq, z * warpFreq, islandSeed) - 0.5f) * 2.0f;
        float nz = (NoiseUtils.valueNoise((x + 200.0f) * warpFreq, (z - 200.0f) * warpFreq, islandSeed) - 0.5f) * 2.0f;

        float wx = x + nx * warpAmp;
        float wz = z + nz * warpAmp;
        float R = localParams.radius;
        float r = Mathf.Sqrt(wx * wx + wz * wz);
        float angle = Mathf.Atan2(wz, wx);
        float centerDist = Mathf.Min(1, r / (R * 0.3f));
        float smoothFactor = centerDist * centerDist;

        float sinA = Mathf.Sin(angle);
        float cosA = Mathf.Cos(angle);
        float sin2A = 2 * sinA * cosA;
        float cos2A = cosA * cosA - sinA * sinA;
        float cos2 = cosA * cosA;
        float cos4 = cos2 * cos2;
        float sin5A = sinA * (16 * cos4 - 12 * cos2 + 1);
        float sin4A = 2 * sin2A * cos2A;
        float cos4A = cos2A * cos2A - sin2A * sin2A;
        float sin8A = 2 * sin4A * cos4A;

        float l1 = Mathf.Sin(islandSeed.x * .01f) * cos2A + Mathf.Cos(islandSeed.x * .01f) * sin2A;
        float l2 = Mathf.Sin(islandSeed.y * .01f) * cos2A + Mathf.Cos(islandSeed.y * .01f) * sin5A;
        float l3 = Mathf.Sin(islandSeed.x * .02f) * cos2A + Mathf.Cos(islandSeed.x * .02f) * sin8A;

        // Godot port fix: Unity used non-integer multiples of the angle here and below (3.7, 2.3, 5.1, ...). The angle
        // wraps from +pi to -pi due west of the island centre, where those terms jumped: a break line ran west from
        // every island (notched coast, offset sea shelf). Integer multiples (same look) are continuous.
        float angleOffset1 = Mathf.Sin(angle * 4f) * 5.0f + Mathf.Cos(angle * 2f) * 3.0f;
        float angleOffset2 = Mathf.Sin(angle * 5f) * 3.0f + Mathf.Cos(angle * 5f) * 2.0f;
        float c1 = NoiseUtils.valueNoise(x * 0.08f + angleOffset1, z * 0.08f + angleOffset1, islandSeed) * 0.025f * smoothFactor;
        float c2 = NoiseUtils.valueNoise(x * 0.15f + angleOffset2, z * 0.15f + angleOffset2, islandSeed) * 0.015f * smoothFactor;

        float trigReduction = 1.0f / Mathf.Max(1.0f, radiusMultiplier * 0.6f);
        float l1_scaled = l1 * 0.05f * smoothFactor * trigReduction;
        float l2_scaled = l2 * 0.025f * smoothFactor * trigReduction;
        float l3_scaled = l3 * 0.015f * smoothFactor * trigReduction;
        float effR = R * (1.0f + l1_scaled + l2_scaled + l3_scaled + c1 + c2);
        float norm = r / effR;

        float e1 = NoiseUtils.valueNoise(x * .15f * noiseScale, z * .15f * noiseScale, islandSeed) * .18f;
        float e2 = NoiseUtils.valueNoise(x * .35f * noiseScale, z * .35f * noiseScale, islandSeed) * .08f;
        float baseFall = 1 - (norm + e1 + e2);

        float sin2 = sinA * sinA;
        float sin3A = sinA * (3 - 4 * sin2);
        float megaIslandReduction = 1.0f / Mathf.Max(1.0f, radiusMultiplier * 0.8f);
        float angleVariation = sin3A * 0.05f * smoothFactor * megaIslandReduction;

        float radialOffset1 = Mathf.Sin(angle * 4f) * 4.0f + Mathf.Cos(angle * 3f) * 3.5f;
        float radialOffset2 = Mathf.Sin(angle * 7f) * 2.5f + Mathf.Cos(angle * 5f) * 2.0f;
        float radialNoise = NoiseUtils.valueNoise(x * 0.06f + radialOffset1, z * 0.06f + radialOffset1, islandSeed) * 0.1f +
                            NoiseUtils.valueNoise(x * 0.12f + radialOffset2, z * 0.12f + radialOffset2, islandSeed) * 0.05f;
        float falloffVariation = (radialNoise - 0.5f) * 0.12f * smoothFactor * megaIslandReduction;

        float distanceRatio = Mathf.Min(1.0f, r / effR);
        float interiorFactor = (1.0f - distanceRatio * distanceRatio);
        float sizeFactor = Mathf.Min(1.0f, (localParams.radius - 12.0f) / 35.0f);
        float maxSoftening = Mathf.Lerp(1.0f, 0.6f, sizeFactor);
        float centerSoftening = interiorFactor * (1.8f * maxSoftening);

        float h_base;
        if (baseFall > 0)
        {
            float baseExponent = 2.8f - centerSoftening;
            float variedExponent = baseExponent * (1.0f + angleVariation + falloffVariation);
            h_base = Mathf.Pow(baseFall, variedExponent) * 3.2f;
        }
        else
        {
            float depthFactor = 0.8f + (R / 7.5f);
            h_base = -depthFactor * Mathf.Pow(-baseFall, 2.0f);
        }
        float h = h_base;

        if (localParams.mountainAmp > 0 && peaks.Count > 0)
        {
            var mtData = MountainUtils.CalculateMountainHeight(x, z, h, peaks, islandSeed, localParams, currentParams, GameConstants.SEA_LEVEL);
            h += mtData.height;
        }

        float mountainZoneFactor = 1.0f;
        if (radiusMultiplier > 2 && peaks.Count > 0)
        {
            float minDistanceToMountain = float.MaxValue;
            float maxMountainSigma = 0;
            foreach (var peak in peaks)
            {
                float dx = x - peak.x;
                float dz = z - peak.z;
                float dist = Mathf.Sqrt(dx * dx + dz * dz);
                minDistanceToMountain = Mathf.Min(minDistanceToMountain, dist);
                maxMountainSigma = Mathf.Max(maxMountainSigma, peak.sigma);
            }
            float innerRadius = maxMountainSigma * 2.5f;
            float outerRadius = maxMountainSigma * 3.5f;
            if (minDistanceToMountain > innerRadius)
            {
                if (minDistanceToMountain < outerRadius)
                {
                    float transitionWidth = outerRadius - innerRadius;
                    mountainZoneFactor = 1.0f - (minDistanceToMountain - innerRadius) / transitionWidth;
                }
                else
                {
                    mountainZoneFactor = 0.0f;
                }
            }
        }

        float heightAttenuationFactor = 1.0f;
        float heightAttenuationT = 0.0f;

        if (radiusMultiplier > 2 && peaks.Count > 0)
        {
            float minDistanceToMountain = float.MaxValue;
            float maxMountainSigma = 0;
            foreach(var p in peaks)
            {
                float distSq = (x - p.x) * (x - p.x) + (z - p.z) * (z - p.z);
                if(distSq < minDistanceToMountain) minDistanceToMountain = distSq;
                if(p.sigma > maxMountainSigma) maxMountainSigma = p.sigma;
            }
            minDistanceToMountain = Mathf.Sqrt(minDistanceToMountain);

            float fullHeightRadius = maxMountainSigma * 2.0f;
            float transitionRadius = maxMountainSigma * 5.0f;

            if (minDistanceToMountain > fullHeightRadius)
            {
                if (minDistanceToMountain < transitionRadius)
                {
                    float transitionWidth = transitionRadius - fullHeightRadius;
                    heightAttenuationT = (minDistanceToMountain - fullHeightRadius) / transitionWidth;
                    heightAttenuationFactor = 1.0f - (heightAttenuationT * heightAttenuationT);
                }
                else
                {
                    heightAttenuationT = 1.0f;
                    heightAttenuationFactor = 0.0f;
                }
            }
        }

        if (heightAttenuationFactor < 1.0f)
        {
            float t = heightAttenuationT;
            float blend = t * t;
            float shallowDepth = GameConstants.SEA_LEVEL - 0.3f;
            float deepDepth = GameConstants.OCEAN_FLOOR_DEPTH + 0.2f;
            float targetHeight = Mathf.Lerp(shallowDepth, deepDepth, t);
            h = Mathf.Lerp(h, targetHeight, blend);
        }

        float maxNoiseReduction = Mathf.Lerp(0.7f, 0.3f, sizeFactor);
        float noiseReduction = 1.0f - (interiorFactor * maxNoiseReduction);
        float NOISE_SCALE = 0.12f * noiseScale;
        h += (NoiseUtils.valueNoise(x * NOISE_SCALE, z * NOISE_SCALE, islandSeed) - 0.5f) * 2.0f * localParams.noiseAmp * noiseReduction * mountainZoneFactor;
        h += (NoiseUtils.valueNoise(x * 0.25f * noiseScale, z * 0.25f * noiseScale, islandSeed) - 0.5f) * 0.35f * noiseReduction * mountainZoneFactor;
        // (Godot port fix: the angle itself as a noise offset jumped by 2 pi there too)
        float angleC = 3.0f * sinA;
        h += (NoiseUtils.valueNoise(x * 0.5f * noiseScale + angleC, z * 0.5f * noiseScale - angleC, islandSeed) - 0.5f) * 0.15f * noiseReduction * mountainZoneFactor;

        float maxDist = effR * 0.92f;
        if (r > maxDist)
        {
            float t = Mathf.Clamp01((r - maxDist) / (effR * 0.20f));
            h = Mathf.Lerp(h, h_base, t * t);
        }

        float hBeforeShore = h;
        float distanceToNearestMountain2 = float.MaxValue;
        foreach (var peak in peaks)
        {
            float dx = x - peak.x;
            float dz = z - peak.z;
            float distToMountain = Mathf.Sqrt(dx * dx + dz * dz);
            distanceToNearestMountain2 = Mathf.Min(distanceToNearestMountain2, distToMountain);
        }

        float mountainInfluenceRadius = 15.0f * radiusMultiplier;
        float mountainExclusionFactor = Mathf.Clamp01(
            (distanceToNearestMountain2 - mountainInfluenceRadius * 0.5f) / (mountainInfluenceRadius * 0.5f)
        );

        float above = hBeforeShore - GameConstants.SEA_LEVEL;
        float maxBlendHeight = localParams.shoreBlend;

        if (above > 0.0f && above < maxBlendHeight && mountainExclusionFactor > 0.01f)
        {
            float distanceFromEdge = Mathf.Max(0, effR - r);
            float maxBlendWorldWidth = Mathf.Min(localParams.radius * 0.3f, 25.0f);
            // Godot port fix: Unity switched abruptly from "flattened" to "not flattened" at
            // maxBlendWorldWidth, which made a step (~2 m in Unity, much more once the world is
            // scaled). The flattening now fades out smoothly instead.
            float edgeBlend = 1.0f - SmoothStep01((distanceFromEdge - maxBlendWorldWidth * 0.6f) / (maxBlendWorldWidth * 0.4f));
            float slopeApprox = above / Mathf.Max(0.5f, distanceFromEdge + 0.001f);
            float minSlope = 0.2f;
            float maxSlope = 1.5f;
            float steep01 = Mathf.Clamp01((slopeApprox - minSlope) / (maxSlope - minSlope));
            float heightFactor = 1.0f - (above / maxBlendHeight);
            float slopeReduction = 1.0f - (steep01 * 0.7f);
            float k = heightFactor * mountainExclusionFactor * slopeReduction * edgeBlend;
            h = Mathf.Lerp(hBeforeShore, GameConstants.SEA_LEVEL, k * k);
        }
        else
        {
            h = hBeforeShore;
        }

        if (currentParams.fractalNoiseEnabled && currentParams.fractalNoiseAmplitude > 0)
        {
            WorldSeed fractalSeed = new WorldSeed(islandSeed.x + 500.5f, islandSeed.y + 300.3f);
            float fbmValue = NoiseUtils.fractalNoise(
                x, z,
                fractalSeed,
                currentParams.fractalNoiseOctaves,
                currentParams.fractalNoiseScale,
                currentParams.fractalNoiseLacunarity,
                currentParams.fractalNoisePersistence
            );

            float heightAboveWater = h - GameConstants.SEA_LEVEL;
            float waterlineStabilizationZone = 1.0f;
            float distanceFromWaterline = Mathf.Abs(heightAboveWater);
            float waterlineStabilization = 1.0f;

            if (distanceFromWaterline < waterlineStabilizationZone)
            {
                waterlineStabilization = (distanceFromWaterline / waterlineStabilizationZone);
                waterlineStabilization = waterlineStabilization * waterlineStabilization * waterlineStabilization;
            }

            if (heightAboveWater >= 0)
            {
                float heightInfluence = Mathf.Min(1.0f, heightAboveWater / 2.0f);
                float amplitude = currentParams.fractalNoiseAmplitude * (0.3f + 0.7f * heightInfluence) * waterlineStabilization;
                h += fbmValue * amplitude * mountainZoneFactor;

            }
            else
            {
                float depth = Mathf.Abs(heightAboveWater);
                float maxSmoothDepth = 3.0f;
                float depthRatio = Mathf.Min(1.0f, depth / maxSmoothDepth);
                float smoothFactor2 = currentParams.fractalNoiseUnderwaterSmoothness * (depthRatio * depthRatio);
                float underwaterAmplitude = currentParams.fractalNoiseAmplitude * (1.0f - smoothFactor2) * 0.2f * waterlineStabilization;
                h += fbmValue * underwaterAmplitude * mountainZoneFactor;
            }
        }

        if (localParams.mountainAmp > 0 && localParams.mountainDeform > 0)
        {
            float heightAboveWater = h - GameConstants.SEA_LEVEL;
            if (heightAboveWater > 0.2f)
            {
                WorldSeed hybridSeed = new WorldSeed(islandSeed.x + 1717.3f, islandSeed.y + 3434.7f);
                float hm = NoiseUtils.hybridMultifractal(x * 0.08f, z * 0.08f, hybridSeed, 0.85f, 2.1f, 4, 0.9f, 1.0f);
                float hmCentered = (hm - 0.5f) * 2.0f;
                float altitudeFactor = Mathf.Clamp01(heightAboveWater / 4.0f);
                float deformStrength = localParams.mountainDeform * localParams.mountainAmp * altitudeFactor * mountainZoneFactor;
                float megaNerf = 1.0f / Mathf.Max(1.0f, radiusMultiplier * 0.7f);
                float finalAmp = currentParams.fractalNoiseAmplitude * 0.6f;
                h += hmCentered * finalAmp * deformStrength * megaNerf;
            }
        }

        float distanceFromSeaLevel = Mathf.Abs(h - GameConstants.SEA_LEVEL);
        float shorelineNoiseZone = 1.0f;

        if (distanceFromSeaLevel < shorelineNoiseZone)
        {
            float shorelineInfluence = 1.0f - (distanceFromSeaLevel / shorelineNoiseZone);
            float smoothInfluence = shorelineInfluence * shorelineInfluence;
            WorldSeed shorelineSeed = new WorldSeed(islandSeed.x + 999.9f, islandSeed.y + 777.7f);
            float shorelineNoise = NoiseUtils.fractalNoise(x, z, shorelineSeed, 3, 0.08f, 2.0f, 0.5f);
            float shorelineAmplitude = 0.4f * smoothInfluence;
            h += shorelineNoise * shorelineAmplitude;
        }

        if (peaks.Count > 0)
        {
            // Godot port fix: smooth version of Unity's hard "clamp to sea level near mountains"
            // (it created steps at the influence radius and where hBeforeShore crossed 0).
            float nearMountain = 1.0f - SmoothStep01((distanceToNearestMountain2 - mountainInfluenceRadius * 0.8f) / (mountainInfluenceRadius * 0.2f));
            float belowSea = 1.0f - SmoothStep01((hBeforeShore + 0.3f) / 0.3f);
            float w = nearMountain * belowSea;
            if (w > 0f) h = Mathf.Lerp(h, Mathf.Min(h, GameConstants.SEA_LEVEL), w);
        }

        h *= localParams.heightGain;

        if (localParams.sandbankMode && h >= GameConstants.SEA_LEVEL)
        {
            float h_above = h - GameConstants.SEA_LEVEL;
            if (h_above < 0.05f)
            {
                float t = h_above / 0.05f;
                h = h - ((1.0f - t) * 0.02f);
            }
        }

        float dist_to_floor = h - GameConstants.OCEAN_FLOOR_DEPTH;
        if (dist_to_floor < 1.99f)
        {
            float t = 1 - Mathf.Clamp01(dist_to_floor / 1.99f);
            h = Mathf.Lerp(h, GameConstants.OCEAN_FLOOR_DEPTH, t * t);
        }
        return Mathf.Max(h, GameConstants.OCEAN_FLOOR_DEPTH);
    }
}
}
