using System.Collections.Concurrent;

namespace TreasureDigger.Logic
{
    public static class MegaIslandSystem
    {
        private static readonly ConcurrentDictionary<(int, int), MegaIslandInfo> megaIslandCentersCache = new();

        public class MegaIslandInfo
        {
            public int centerGx;
            public int centerGz;
            public float radius;
            public float distance;
        }

        public static void ClearCache()
        {
            megaIslandCentersCache.Clear();
        }

        // In grid cells (100 units = 9 km): the Île Mère is ~2.2 cells in radius. No other mega island
        // centre within 5 cells (their land reaches 2.25 cells: no overlap, a strait of 4 km or more);
        // the islands within 3.2 cells are swallowed (they would touch its coast).
        private const float StartExclusion = 5f;
        private const float StartSwallow = 3.2f;

        public static MegaIslandInfo GetMegaIslandCenterInfo(int gx, int gz, WorldParams currentParams, WorldSeed currentWorldSeed)
        {
            var cacheKey = (gx, gz);
            if (megaIslandCentersCache.TryGetValue(cacheKey, out MegaIslandInfo cached)) return cached;
            if (IslandSystem.StartCell is { } sc)
            {
                if (sc.gx == gx && sc.gz == gz)
                {
                    var start = new MegaIslandInfo { centerGx = gx, centerGz = gz, radius = IslandSystem.StartRadiusMultiplier, distance = 0 };
                    megaIslandCentersCache[cacheKey] = start;
                    return start;
                }
                int ddx = gx - sc.gx, ddz = gz - sc.gz;
                if (ddx * ddx + ddz * ddz <= StartExclusion * StartExclusion)
                {
                    megaIslandCentersCache[cacheKey] = null;
                    return null;
                }
            }

            float multiChunkRatio = currentParams.largeIslandRatio + currentParams.megaIslandRatio;
            if (multiChunkRatio < 0.01f)
            {
                megaIslandCentersCache[cacheKey] = null;
                return null;
            }

            var cellInfo = CellClassification.GetCellInfoAt(gx, gz, currentParams, currentWorldSeed);
            if (cellInfo.type != CellType.Island)
            {
                megaIslandCentersCache[cacheKey] = null;
                return null;
            }

            int grid_half_size = currentParams.gridSize / 2;
            int grid_centered_x = gx - grid_half_size;
            int grid_centered_z = gz - grid_half_size;

            float typeNoise = NoiseUtils.valueNoise(grid_centered_x * 0.25f, grid_centered_z * 0.25f, new WorldSeed(currentWorldSeed.x + 888, currentWorldSeed.y + 666));
            float radiusNoise = NoiseUtils.valueNoise(grid_centered_x * 0.3f, grid_centered_z * 0.3f, new WorldSeed(currentWorldSeed.x + 999, currentWorldSeed.y + 777));

            float totalRatio = currentParams.smallIslandRatio + currentParams.mediumIslandRatio + currentParams.largeIslandRatio + currentParams.megaIslandRatio;
            float normSmall = currentParams.smallIslandRatio / totalRatio;
            float normMedium = currentParams.mediumIslandRatio / totalRatio;
            float normLarge = currentParams.largeIslandRatio / totalRatio;

            float mediumThreshold = normSmall + normMedium;
            float largeThreshold = normSmall + normMedium + normLarge;

            float finalRadius;

            if (typeNoise < mediumThreshold)
            {
                megaIslandCentersCache[cacheKey] = null;
                return null;
            }
            else if (typeNoise < largeThreshold)
            {
                float baseRadius = 2f;
                float noiseVariation = (radiusNoise - 0.5f) * 2.0f;
                finalRadius = Mathf.Max(2, Mathf.Min(3, Mathf.Round(baseRadius + noiseVariation)));
            }
            else
            {
                float baseRadius = 4f;
                float noiseVariation = (radiusNoise - 0.5f) * 2.0f;
                finalRadius = Mathf.Max(3, Mathf.Min(5, Mathf.Round(baseRadius + noiseVariation)));
            }

            int requiredMargin = Mathf.CeilToInt(finalRadius * 1.3f);
            if (gx < requiredMargin || gx >= currentParams.gridSize - requiredMargin ||
                gz < requiredMargin || gz >= currentParams.gridSize - requiredMargin)
            {
                megaIslandCentersCache[cacheKey] = null;
                return null;
            }

            var result = new MegaIslandInfo { centerGx = gx, centerGz = gz, radius = finalRadius, distance = 0 };
            megaIslandCentersCache[cacheKey] = result;
            return result;
        }

        public static MegaIslandInfo FindParentMegaIsland(int gx, int gz, WorldParams currentParams, WorldSeed currentWorldSeed)
        {
            var selfInfo = GetMegaIslandCenterInfo(gx, gz, currentParams, currentWorldSeed);
            if (selfInfo != null) return selfInfo;
            // The Île Mère swallows every island within its reach first.
            if (IslandSystem.StartCell is { } sc)
            {
                int ddx = gx - sc.gx, ddz = gz - sc.gz;
                float d = Mathf.Sqrt(ddx * ddx + ddz * ddz);
                if (d <= StartSwallow)
                    return new MegaIslandInfo { centerGx = sc.gx, centerGz = sc.gz, radius = IslandSystem.StartRadiusMultiplier, distance = d };
            }

            const int MAX_SEARCH_RADIUS = 5;
            MegaIslandInfo closestCenter = null;
            float minDistance = float.MaxValue;
            int grid_half_size = currentParams.gridSize / 2;

            for (int dx = -MAX_SEARCH_RADIUS; dx <= MAX_SEARCH_RADIUS; dx++)
            {
                for (int dz = -MAX_SEARCH_RADIUS; dz <= MAX_SEARCH_RADIUS; dz++)
                {
                    if (dx == 0 && dz == 0) continue;
                    int centerGx = gx + dx;
                    int centerGz = gz + dz;

                    if (centerGx < 0 || centerGx >= currentParams.gridSize ||
                        centerGz < 0 || centerGz >= currentParams.gridSize) continue;

                    var centerInfo = GetMegaIslandCenterInfo(centerGx, centerGz, currentParams, currentWorldSeed);
                    if (centerInfo == null) continue;

                    float distance = Mathf.Sqrt(dx * dx + dz * dz);

                    float shapeNoise = NoiseUtils.valueNoise(
                        (centerGx - grid_half_size) * 0.5f + dx * 0.3f,
                        (centerGz - grid_half_size) * 0.5f + dz * 0.3f,
                        new WorldSeed(currentWorldSeed.x + 555, currentWorldSeed.y + 333)
                    );

                    float organicRadiusFactor = 0.7f + shapeNoise * 0.6f;
                    float effectiveRadius = centerInfo.radius * organicRadiusFactor;

                    if (distance <= effectiveRadius && distance < minDistance)
                    {
                        minDistance = distance;
                        closestCenter = new MegaIslandInfo
                        {
                            centerGx = centerInfo.centerGx,
                            centerGz = centerInfo.centerGz,
                            radius = centerInfo.radius,
                            distance = distance
                        };
                    }
                }
            }
            return closestCenter;
        }
    }
}
