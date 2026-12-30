using System;
using System.Collections.Concurrent;

namespace TreasureDigger.Logic
{
    public static class IslandSystem
    {
        private static WorldParams currentParams;
        private static WorldSeed currentWorldSeed;
        private static readonly ConcurrentDictionary<(int, int), IslandResult> islandDataCache = new();

        public class IslandResult
        {
            public IslandLocalParams localParams;
            public Func<float, float, float> baseHeightFn;
        }

        /// <summary>
        /// World scale factor (new): the generator keeps working in the original Unity units and the
        /// result is scaled uniformly by this factor (1 = Unity size, 3 = islands up to ~1.4 km).
        /// </summary>
        public static float WorldScale { get; private set; } = 1f;

        public static void UpdateSystemParams(WorldParams paramsObj, WorldSeed seed, float worldScale = 1f)
        {
            currentParams = paramsObj;
            currentWorldSeed = seed;
            WorldScale = worldScale > 0 ? worldScale : 1f;
            islandDataCache.Clear();
            MegaIslandSystem.ClearCache();
            StartCell = FindStartCell(paramsObj, seed);
            ParamsHash = Fingerprint(paramsObj, worldScale);
        }

        /// <summary>
        /// The Île Mère: the island cell nearest to the world centre, where the game starts. Always made
        /// a mega island of the largest kind (about 40 km across, high relief), which swallows the islands
        /// that would overlap it.
        /// </summary>
        public static (int gx, int gz)? StartCell { get; private set; }
        public const float StartRadiusMultiplier = 5f;
        private const string StartIslandVersion = "ile-mere-1";

        private static (int, int)? FindStartCell(WorldParams p, WorldSeed seed)
        {
            if (p == null) return null;
            int half = p.gridSize / 2;
            for (int r = 0; r <= 12; r++)
                for (int dx = -r; dx <= r; dx++)
                    for (int dz = -r; dz <= r; dz++)
                    {
                        if (Math.Max(Math.Abs(dx), Math.Abs(dz)) != r) continue;
                        if (CellClassification.GetCellInfoAt(half + dx, half + dz, p, seed).type == CellType.Island) return (half + dx, half + dz);
                    }
            return null;
        }

        /// <summary>Deterministic fingerprint of every generation parameter (disk cache keys).</summary>
        public static string ParamsHash { get; private set; } = "0";

        private static string Fingerprint(WorldParams p, float scale)
        {
            ulong h = 1469598103934665603UL;
            void Mix(string s) { foreach (char c in s) { h ^= c; h *= 1099511628211UL; } }
            Mix(StartIslandVersion);
            if (GenExperiments.Squelette) Mix("squelette-" + SkeletonRelief.Version);   // (the trial's Île Mère: a world apart)
            if (GenExperiments.Decoupe) Mix("decoupe");
            if (GenExperiments.Spectacle) Mix("spectacle");
            if (GenExperiments.JeuReel) Mix("jeureel");
            if (GenExperiments.Piste > 0) Mix(GenExperiments.PisteTag(GenExperiments.Piste));
            Mix(scale.ToString("R", System.Globalization.CultureInfo.InvariantCulture));
            if (p != null)
                foreach (var f in typeof(WorldParams).GetFields(System.Reflection.BindingFlags.Public | System.Reflection.BindingFlags.Instance))
                {
                    Mix(f.Name);
                    Mix(System.Convert.ToString(f.GetValue(p), System.Globalization.CultureInfo.InvariantCulture) ?? "");
                }
            return h.ToString("x16");
        }

        public static WorldParams GetCurrentParams() => currentParams;
        public static WorldSeed GetCurrentSeed() => currentWorldSeed;

        public static IslandResult GetIslandDataAt(int gx, int gz)
        {
            var cacheKey = (gx, gz);
            if (islandDataCache.TryGetValue(cacheKey, out IslandResult cached)) return cached;

            var megaIslandInfo = MegaIslandSystem.GetMegaIslandCenterInfo(gx, gz, currentParams, currentWorldSeed);
            float radiusMultiplier = megaIslandInfo != null ? megaIslandInfo.radius : 1f;

            int grid_half_size = currentParams.gridSize / 2;
            int grid_centered_x = gx - grid_half_size;
            int grid_centered_z = gz - grid_half_size;

            float typeNoise = NoiseUtils.valueNoise(grid_centered_x * 0.25f, grid_centered_z * 0.25f, new WorldSeed(currentWorldSeed.x + 888, currentWorldSeed.y + 666));

            float totalRatio = currentParams.smallIslandRatio + currentParams.mediumIslandRatio + currentParams.largeIslandRatio + currentParams.megaIslandRatio;
            float normSmall = currentParams.smallIslandRatio / totalRatio;
            float normMedium = currentParams.mediumIslandRatio / totalRatio;
            float normLarge = currentParams.largeIslandRatio / totalRatio;

            float mediumThreshold = normSmall + normMedium;
            float largeThreshold = normSmall + normMedium + normLarge;

            float rMin, rMax, shMin, shMax, bsMin, bsMax, hgMin, hgMax, bcMin, bcMax, sbMin, sbMax, naMin, naMax, maMin, maMax, mcMin, mcMax, msMin, msMax, mdMin, mdMax, vhMin, vhMax;
            var p = currentParams;
            bool start = StartCell is { } sc && sc.gx == gx && sc.gz == gz;
            if (start) typeNoise = 1f;   // the Île Mère is always of the mega kind

            if (typeNoise < normSmall)
            {
                rMin = p.small_radiusMin; rMax = p.small_radiusMax;
                shMin = p.small_stepHeightMin; shMax = p.small_stepHeightMax;
                bsMin = p.small_beachScaleMin; bsMax = p.small_beachScaleMax;
                hgMin = p.small_heightGainMin; hgMax = p.small_heightGainMax;
                bcMin = p.small_bandContrastMin; bcMax = p.small_bandContrastMax;
                sbMin = p.small_shoreBlendMin; sbMax = p.small_shoreBlendMax;
                naMin = p.small_noiseAmpMin; naMax = p.small_noiseAmpMax;
                maMin = p.small_mountainAmpMin; maMax = p.small_mountainAmpMax;
                mcMin = p.small_mountainCountMin; mcMax = p.small_mountainCountMax;
                msMin = p.small_mountainSigmaMin; msMax = p.small_mountainSigmaMax;
                mdMin = p.small_mountainDeformMin; mdMax = p.small_mountainDeformMax;
                vhMin = p.small_vegetationHeightMin; vhMax = p.small_vegetationHeightMax;
            }
            else if (typeNoise < mediumThreshold)
            {
                rMin = p.medium_radiusMin; rMax = p.medium_radiusMax;
                shMin = p.medium_stepHeightMin; shMax = p.medium_stepHeightMax;
                bsMin = p.medium_beachScaleMin; bsMax = p.medium_beachScaleMax;
                hgMin = p.medium_heightGainMin; hgMax = p.medium_heightGainMax;
                bcMin = p.medium_bandContrastMin; bcMax = p.medium_bandContrastMax;
                sbMin = p.medium_shoreBlendMin; sbMax = p.medium_shoreBlendMax;
                naMin = p.medium_noiseAmpMin; naMax = p.medium_noiseAmpMax;
                maMin = p.medium_mountainAmpMin; maMax = p.medium_mountainAmpMax;
                mcMin = p.medium_mountainCountMin; mcMax = p.medium_mountainCountMax;
                msMin = p.medium_mountainSigmaMin; msMax = p.medium_mountainSigmaMax;
                mdMin = p.medium_mountainDeformMin; mdMax = p.medium_mountainDeformMax;
                vhMin = p.medium_vegetationHeightMin; vhMax = p.medium_vegetationHeightMax;
            }
            else if (typeNoise < largeThreshold)
            {
                rMin = p.large_radiusMin; rMax = p.large_radiusMax;
                shMin = p.large_stepHeightMin; shMax = p.large_stepHeightMax;
                bsMin = p.large_beachScaleMin; bsMax = p.large_beachScaleMax;
                hgMin = p.large_heightGainMin; hgMax = p.large_heightGainMax;
                bcMin = p.large_bandContrastMin; bcMax = p.large_bandContrastMax;
                sbMin = p.large_shoreBlendMin; sbMax = p.large_shoreBlendMax;
                naMin = p.large_noiseAmpMin; naMax = p.large_noiseAmpMax;
                maMin = p.large_mountainAmpMin; maMax = p.large_mountainAmpMax;
                mcMin = p.large_mountainCountMin; mcMax = p.large_mountainCountMax;
                msMin = p.large_mountainSigmaMin; msMax = p.large_mountainSigmaMax;
                mdMin = p.large_mountainDeformMin; mdMax = p.large_mountainDeformMax;
                vhMin = p.large_vegetationHeightMin; vhMax = p.large_vegetationHeightMax;
            }
            else
            {
                rMin = p.mega_radiusMin; rMax = p.mega_radiusMax;
                shMin = p.mega_stepHeightMin; shMax = p.mega_stepHeightMax;
                bsMin = p.mega_beachScaleMin; bsMax = p.mega_beachScaleMax;
                hgMin = p.mega_heightGainMin; hgMax = p.mega_heightGainMax;
                bcMin = p.mega_bandContrastMin; bcMax = p.mega_bandContrastMax;
                sbMin = p.mega_shoreBlendMin; sbMax = p.mega_shoreBlendMax;
                naMin = p.mega_noiseAmpMin; naMax = p.mega_noiseAmpMax;
                maMin = p.mega_mountainAmpMin; maMax = p.mega_mountainAmpMax;
                mcMin = p.mega_mountainCountMin; mcMax = p.mega_mountainCountMax;
                msMin = p.mega_mountainSigmaMin; msMax = p.mega_mountainSigmaMax;
                mdMin = p.mega_mountainDeformMin; mdMax = p.mega_mountainDeformMax;
                vhMin = p.mega_vegetationHeightMin; vhMax = p.mega_vegetationHeightMax;
            }

            WorldSeed characteristics_seed = new WorldSeed(currentWorldSeed.x + 10.1f, currentWorldSeed.y - 20.2f);
            float characteristics_noise = NoiseUtils.hash(grid_centered_x, grid_centered_z, characteristics_seed);
            if (start) characteristics_noise = 0.85f + 0.15f * characteristics_noise;   // large, high, mountainous

            float calculated_radius = Mathf.Lerp(rMin, rMax, characteristics_noise) * radiusMultiplier;
            float stepHeightRaw = Mathf.Lerp(shMin, shMax, characteristics_noise);
            float beachScaleRaw = Mathf.Lerp(bsMin, bsMax, characteristics_noise);
            float sizeFactor = Mathf.Clamp01((calculated_radius - 12.0f) / 35.0f);
            float stepHeight = Mathf.Lerp(stepHeightRaw, stepHeightRaw * 0.7f, sizeFactor);
            float beachScale = Mathf.Lerp(beachScaleRaw, beachScaleRaw * 0.5f, sizeFactor);
            float maxBeachHeight = 1.5f;
            float beachHeight = stepHeight * beachScale;
            float clampFactor = Mathf.Min(1.0f, maxBeachHeight / Mathf.Max(0.001f, beachHeight));

            IslandLocalParams localParams = new IslandLocalParams();
            localParams.radius = calculated_radius;
            localParams.stepHeight = stepHeight;
            localParams.beachScale = beachScale * clampFactor;
            localParams.heightGain = Mathf.Lerp(hgMin, hgMax, characteristics_noise);
            localParams.bandContrast = Mathf.Lerp(bcMin, bcMax, characteristics_noise);
            localParams.shoreBlend = Mathf.Lerp(sbMin, sbMax, characteristics_noise);
            localParams.noiseAmp = Mathf.Lerp(naMin, naMax, characteristics_noise);
            localParams.mountainAmp = Mathf.Lerp(maMin, maMax, characteristics_noise);
            localParams.mountainCount = Mathf.Round(Mathf.Lerp(mcMin, mcMax, characteristics_noise));
            localParams.mountainSigma = Mathf.Lerp(msMin, msMax, characteristics_noise);
            localParams.mountainDeform = Mathf.Lerp(mdMin, mdMax, characteristics_noise);
            localParams.vegetationHeight = Mathf.Lerp(vhMin, vhMax, characteristics_noise);
            localParams.transitionWidth = Mathf.Lerp(0.3f, 1.2f, (calculated_radius - 10.0f) / 35.0f);
            localParams.slopeSensitivity = 0.6f;
            localParams.maxHexHeight = Mathf.Lerp(vhMin, vhMax, characteristics_noise) * 0.85f;
            localParams.edges = p.edges;
            localParams.hexR = p.hexR;
            localParams.hexGap = p.hexGap;
            localParams.maxSlope = p.maxSlope;
            localParams.grassThresh = p.grassThresh;
            localParams.beachGrassBlend = p.beachGrassBlend;
            localParams.sandbankMode = false;

            var cellInfo = CellClassification.GetCellInfoAt(gx, gz, currentParams, currentWorldSeed);
            localParams.sandbankMode = (cellInfo.type == CellType.Sandbank);

            if (localParams.sandbankMode)
            {
                localParams.mountainAmp = 0;
                localParams.mountainCount = 0;
                localParams.heightGain = 0.22f;
                localParams.stepHeight = 0.05f;
                localParams.edges = false;
                localParams.bandContrast = 0;
                localParams.noiseAmp = 0.6f;
                localParams.grassThresh = 1.0f;
                localParams.maxSlope = 1.0f;
                localParams.shoreBlend = 2.0f;
            }

            WorldSeed island_seed = new WorldSeed(currentWorldSeed.x + grid_centered_x * 133.7f, currentWorldSeed.y + grid_centered_z * 73.31f);
            float maxAllowedRadius = radiusMultiplier > 1 ? localParams.radius : GameConstants.TERRAIN_SIZE / 2 - 1;
            float effective_radius = Mathf.Min(localParams.radius, maxAllowedRadius);

            // Seed for the PRNG
            float seed_number = (island_seed.x + island_seed.y) * 1e6f;
            var rng = new NoiseUtils.PRNG(seed_number);
            var peaks = MountainUtils.GeneratePeaks(island_seed, rng, effective_radius, radiusMultiplier, localParams);

            var paramsSnapshot = currentParams;
            var lp = localParams;
            Func<float, float, float> baseHeightFn = (x, z) =>
                IslandHeightmap.CalculateIslandHeight(x, z, island_seed, radiusMultiplier, lp, paramsSnapshot, peaks);

            var result = new IslandResult { localParams = localParams, baseHeightFn = baseHeightFn };
            islandDataCache[cacheKey] = result;
            return result;
        }
    }
}
