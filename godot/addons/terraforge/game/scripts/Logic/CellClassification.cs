namespace TreasureDigger.Logic
{
    public static class CellClassification
    {
        public struct CellInfo
        {
            public CellType type;
            public float noise;
        }

        public static CellInfo GetCellInfoAt(int gx, int gz, WorldParams currentParams, WorldSeed currentWorldSeed)
        {
            float noise_value = NoiseUtils.valueNoise(
                (gx - currentParams.gridSize / 2f) * currentParams.islandDensity,
                (gz - currentParams.gridSize / 2f) * currentParams.islandDensity,
                currentWorldSeed
            );

            const int ISLAND_EDGE_MARGIN = 3;
            if (gx < ISLAND_EDGE_MARGIN || gx >= currentParams.gridSize - ISLAND_EDGE_MARGIN ||
                gz < ISLAND_EDGE_MARGIN || gz >= currentParams.gridSize - ISLAND_EDGE_MARGIN)
            {
                return new CellInfo { type = CellType.Ocean, noise = noise_value };
            }

            CellType type = CellType.Island;
            if (noise_value < currentParams.oceanRatio) type = CellType.Ocean;
            else if (noise_value < currentParams.oceanRatio + currentParams.sandbankRatio) type = CellType.Sandbank;

            bool isCulled = false;
            if (type != CellType.Ocean)
            {
                int separation_radius = Mathf.Max(1, Mathf.FloorToInt(currentParams.islandSeparation));
                bool isLocalMaximum = true;
                int halfSize = currentParams.gridSize / 2;

                for (int offset_x = -separation_radius; offset_x <= separation_radius; offset_x++)
                {
                    for (int offset_z = -separation_radius; offset_z <= separation_radius; offset_z++)
                    {
                        if (offset_x == 0 && offset_z == 0) continue;
                        int neighbor_grid_x = gx + offset_x;
                        int neighbor_grid_z = gz + offset_z;

                        if (neighbor_grid_x < 0 || neighbor_grid_x >= currentParams.gridSize ||
                            neighbor_grid_z < 0 || neighbor_grid_z >= currentParams.gridSize) continue;

                        float neighbor_noise = NoiseUtils.valueNoise(
                            (neighbor_grid_x - halfSize) * currentParams.islandDensity,
                            (neighbor_grid_z - halfSize) * currentParams.islandDensity,
                            currentWorldSeed
                        );

                        bool neighbor_is_ocean = neighbor_noise < currentParams.oceanRatio;

                        if (!neighbor_is_ocean)
                        {
                            if (neighbor_noise > noise_value) { isLocalMaximum = false; break; }
                            // Tie-breaking
                            if (neighbor_noise == noise_value &&
                               (neighbor_grid_x < gx || (neighbor_grid_x == gx && neighbor_grid_z < gz)))
                            {
                                isLocalMaximum = false; break;
                            }
                        }
                    }
                    if (!isLocalMaximum) break;
                }
                if (!isLocalMaximum) isCulled = true;
            }

            return new CellInfo { type = isCulled ? CellType.Ocean : type, noise = noise_value };
        }

        public static bool IsLand(CellType t) => t == CellType.Island || t == CellType.Sandbank;
    }
}
