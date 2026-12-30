using System;
using System.Collections.Generic;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>One plant species (a set of model variants sharing materials and placement rules).</summary>
    public sealed class VegSpecies
    {
        public string Name;
        public int Layer;               // 0 grass, 1 bushes, 2 trees
        public string[] Variants;       // mesh base names (meshes: Name_LOD1 / _LOD2 / billboard)
        public string LeafTexture, BarkTexture;
        public bool HasLods = true;     // false: a single mesh (grass)
        public string BillboardSuffix = "_Billboard";
        public float Density;           // plants per m2 at full suitability
        public float ScaleMin = 0.8f, ScaleMax = 1.2f;
        public float MaxSlope = 0.6f;
        public float MinHeight = 2f;    // metres above sea level
        public float MinAltFrac, MaxAltFrac;   // altitude band as a fraction of the climate snowline
        public float Forest;            // -1 meadows only .. 0 anywhere .. 1 forest clumps only
        public float SinkDepth;         // pushed into the ground (roots, coarse terrain LODs)
        public float AtlasCells = 3f;   // columns of the impostor atlas
        public int Habitat;             // 0 dry land; riverside: 1 calm shores (reeds), 2 still water surface (lilies), 3 torrent beds (boulders); props: PropPlacement.R*
        // Natural props (v113, PropPlacement): rocks, stones, logs; their meshes from res://addons/terraforge/game/assets/props/props.glb, each
        // variant its texture layer, its longest horizontal side and height (m, props.json), how much it leans with the
        // ground (0 upright, 1 on the slope)
        public bool Prop;
        public float[] VSize, VHeight;
        public float Tilt;
        // Each prop its own shape (v114, the player: « éléments peu variés et répétitifs »; ProtonScatter's
        // randomize_transforms): stretched on its three axes by up to ±Stretch, tipped by up to Roll radians about a
        // random level axis, turned by up to ±Spin about its own long axis (logs, branches); drawn from its position
        public float Stretch, Roll, Spin;
        public float Moss;              // the props shader's moss on its upper faces (0 none)
        public string PropSet = "props"; // its pieces' folder under res://assets (props_bw: the Blendworks trial, v123)
    }

    /// <summary>
    /// Deterministic placement of plants in a square patch (worker thread): jittered grid, one candidate
    /// per cell, the species picked by its suitability at that point (altitude relative to the climate,
    /// slope, beaches, river beds, glaciers, forest clumps). Same world seed -> same plants, nothing stored.
    /// </summary>
    public static class VegetationPlacement
    {
        /// <summary>The first layer of natural props (6 small: stones, branches; 7 rocks and wood).</summary>
        public const int PropLayer = 6;

        /// <summary>
        /// The trees' grid (layer 2, v150): cells of 6.4 m laid on the world (10240 of them over the floating origin's
        /// 65536 m), one candidate tree a cell, all its draws from one 32-bit hash of the cell's indices (TreeHash,
        /// TreeDraw). The ground's shader works the same trees out (tree_hash, tree_weights in terrain_common.gdshaderinc):
        /// the crowns it paints beyond the impostors are these trees, one for one, same species, size and place (the trial
        /// « canopée », docs/essais/forets.md). (Until v149: cells of the patch's spacing, 5.95 m, a 64-bit hash.)
        /// </summary>
        public const double TreeCell = 6.4;
        public const int TreeCells = 10240;
        /// <summary>The forest trees' density (pines and maples, layer 2): 2 with the HUD's « forêt dense » (trial « canopée »).
        /// Set before the trees are placed again (WorldManager.SetCanopy); the shader's tree_density follows it.</summary>
        public static float TreeDensity = 1f;

        /// <summary>A tree cell's hash: its indices modulo 10240 (the shader sees the world modulo 65536 m), the index
        /// x + 10240 z mixed by Wellons' lowbias32 (a bijection: no two cells alike). Same as tree_hash() in the shader.</summary>
        public static uint TreeHash(long gx, long gz)
        {
            unchecked
            {
                uint x = (uint)(((gx % TreeCells) + TreeCells) % TreeCells), z = (uint)(((gz % TreeCells) + TreeCells) % TreeCells);
                uint h = (x + z * (uint)TreeCells) ^ 0x2c1b3c6du;
                h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
                return h;
            }
        }

        /// <summary>Draw k (1 to 8) of a tree cell, in (0, 1): 1 to 4 the hash's four bytes (x, z in the cell, the chance a
        /// tree stands there, its species), 5 to 8 those of a second word (variant, turn, scale). As tree_u8() in the shader.</summary>
        public static float TreeDraw(uint h, uint k)
        {
            unchecked
            {
                if (k > 4) { h ^= 0x9e3779b9u; h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; }
                int b = (int)((k - 1) & 3);
                return (((h >> (8 * b)) & 0xFFu) + 0.5f) / 256f;
            }
        }

        public sealed class Result
        {
            // [species][variant] -> instances (x, y, z, rotation, scale, ground nx, nz) relative to the patch corner
            // in Godot axes (x, y, -z).
            public List<float>[][] Instances;
            public int Count;
        }

        public static Result Place(IReadOnlyList<VegSpecies> species, int layer, double x0, double z0, double size, double spacing)
        {
            if (layer >= PropLayer) return PropPlacement.Place(species, layer, x0, z0, size, spacing);
            var res = new Result { Instances = new List<float>[species.Count][] };
            for (int s = 0; s < species.Count; s++)
            {
                res.Instances[s] = new List<float>[species[s].Variants.Length];
                for (int v = 0; v < res.Instances[s].Length; v++) res.Instances[s][v] = new List<float>();
            }
            var field = TerrainSampler.GetField(x0 - 8, z0 - 8, x0 + size + 8, z0 + size + 8);
            if (field.IsEmpty) return res;
            // Terrain sampled once on a grid aligned with the terrain mesh vertices (2 m for grass, as the
            // finest terrain nodes; 4 m for shrubs / trees), then interpolated per candidate: ~10x fewer
            // samples than three per plant, and the plants follow the drawn (interpolated) surface.
            double g = layer == 0 ? 2.0 : layer == 4 ? 16.0 : layer == 5 ? 64.0 : 4.0;
            int gn = (int)Math.Round(size / g) + 1;
            var gh = new float[gn * gn]; var gwet = new float[gn * gn]; var gice = new float[gn * gn];
            var gbar = new float[gn * gn]; var gwl = new float[gn * gn]; var gok = new bool[gn * gn]; var gflow = new float[gn * gn];
            bool trialBanks = IslandHydrology.TrialRivers;   // (the river trial: plants down to the earth band, its height varying)
            var gsw = trialBanks ? new float[gn * gn] : null;
            for (int j = 0; j < gn; j++)
                for (int i = 0; i < gn; i++)
                {
                    int k = j * gn + i;
                    float hh = TerrainSampler.Sample(field, x0 + i * g, z0 + j * g, true, out int dd, out var inf);
                    // (on the banks of a path cut into its slope, as the terrain shows them: v89)
                    if (PlaceGrounds.Any) hh = PlaceGrounds.Adjust(x0 + i * g, z0 + j * g, hh);
                    gh[k] = hh; gok[k] = dd >= 0;
                    gwet[k] = inf.Wet; gice[k] = inf.Ice; gbar[k] = inf.Bar; gwl[k] = inf.WaterLevel; gflow[k] = inf.Flow;
                    if (gsw != null) gsw[k] = TerrainBuilders.ShaderWetness(inf, hh, x0 + i * g, z0 + j * g);
                }
            int n = (int)Math.Round(size / spacing);
            double cell = size / n;
            float cellArea = (float)(cell * cell);
            var weights = new float[species.Count];
            float snow = HydrologySystem.SnowLine(x0 + size / 2, z0 + size / 2);
            bool riparian = false;
            foreach (var sp in species) if (sp.Layer == layer && sp.Habitat != 0) riparian = true;
            // (the trees: their draws as the shader makes them, TreeDraw)
            bool trees = layer == 2;
            float Draw(uint h, uint k) => trees ? TreeDraw(h, k) : R(h, k);
            // One candidate at (px, pz), its draws from hsh; accept: its chance per unit of the summed suitability (plants a
            // square metre): the cell's area for the jittered grid, 1 / the densest species for the clumps.
            void Candidate(double px, double pz, uint hsh, float accept)
            {
                double fx = Math.Clamp((px - x0) / g, 0, gn - 1.0001), fz = Math.Clamp((pz - z0) / g, 0, gn - 1.0001);
                int ix = (int)fx, iz = (int)fz;
                float tx = (float)(fx - ix), tz = (float)(fz - iz);
                int k00 = iz * gn + ix, k10 = k00 + 1, k01 = k00 + gn, k11 = k01 + 1;
                if (!gok[k00] || !gok[k10] || !gok[k01] || !gok[k11]) return;
                float h0 = gh[k00] + (gh[k10] - gh[k00]) * tx, h1 = gh[k01] + (gh[k11] - gh[k01]) * tx;
                float h = h0 + (h1 - h0) * tz;
                // River / lake water over the corners (riverside plants): how many, its level and its slope.
                int wc = 0; float wsum = 0f, flow = 0f;
                void Corner(int kk) { if (gwl[kk] > gh[kk] + 0.05f) { wc++; wsum += gwl[kk]; flow = Math.Max(flow, gflow[kk]); } }
                if (riparian) { Corner(k00); Corner(k10); Corner(k01); Corner(k11); }
                float wlv = wc > 0 ? wsum / wc : float.NegativeInfinity;
                if (h < 1.5f && !(wc > 0 && wlv >= 1.5f)) return;
                if (layer != 2 && layer < 4 && DigState.IsDugAt(px, pz)) return;   // dug cells stay bare
                if (SettlementMask.Blocks(px, pz) || PlaceGrounds.BlocksVegetation(px, pz)) return;   // towns, streets, fields
                // room round the houses: trees (their crowns) 5.5 m, bushes 1.8 m
                if ((layer == 2 || layer >= 4) && PlaceGrounds.Crowded(px, pz, 5.5f)) return;
                if (layer == 1 && PlaceGrounds.Crowded(px, pz, 1.8f)) return;
                // Exclusions: the worst of the four corners (rivers, glaciers, gravel bars, water).
                float wet = Math.Max(Math.Max(gwet[k00], gwet[k10]), Math.Max(gwet[k01], gwet[k11]));
                float ice = Math.Max(Math.Max(gice[k00], gice[k10]), Math.Max(gice[k01], gice[k11]));
                float bar = Math.Max(Math.Max(gbar[k00], gbar[k10]), Math.Max(gbar[k01], gbar[k11]));
                float wl = Math.Max(Math.Max(gwl[k00], gwl[k10]), Math.Max(gwl[k01], gwl[k11]));
                // (the river trial, v124: the plants come down the lush bank to its band of earth, the shader's wetness 0.6,
                // whose height varies from place to place, TerrainBuilders.ShaderWetness: no empty margin along the rivers)
                bool landOk = gsw != null
                    ? !(Math.Max(Math.Max(gsw[k00], gsw[k10]), Math.Max(gsw[k01], gsw[k11])) > 0.6f || ice > 0.05f || bar > 0.3f || wl > h - 0.22f)
                    : !(wet > 0.15f || ice > 0.05f || bar > 0.1f || wl > h - 0.3f);
                if (!landOk && wc == 0) return;
                // Slope of the cell (bilinear patch gradient).
                float dhx = ((gh[k10] - gh[k00]) * (1 - tz) + (gh[k11] - gh[k01]) * tz) / (float)g;
                float dhz = (h1 - h0) / (float)g;
                float slope = MathF.Sqrt(dhx * dhx + dhz * dhz);
                float forest = RealForests ? ForestReal(px, pz, h) : ForestMask(px, pz);
                float? stand = null, climate = null;
                float total = 0f;
                for (int s = 0; s < species.Count; s++)
                {
                    var sp = species[s];
                    float w = 0f;
                    if (sp.Habitat != 0)
                    {
                        if (sp.Layer == layer && wc > 0 && ice < 0.05f)
                            w = sp.Density * Riparian(sp, wc, wlv - h, flow, slope, h / snow, px, pz);
                    }
                    else if (landOk && sp.Layer == layer && h >= sp.MinHeight && slope <= sp.MaxSlope)
                    {
                        float a = h / snow;
                        float band = Smooth(sp.MinAltFrac - 0.05f, sp.MinAltFrac + 0.05f, a) * (1f - Smooth(sp.MaxAltFrac - 0.06f, sp.MaxAltFrac + 0.04f, a));
                        float f = sp.Forest > 0f ? 0.04f + 0.96f * Smooth(1f - sp.Forest, 1.05f - sp.Forest * 0.5f, forest)
                                : sp.Forest < 0f ? 1f - 0.85f * forest * -sp.Forest : 1f;
                        float sl = 1f - Smooth(sp.MaxSlope * 0.6f, sp.MaxSlope, slope);
                        w = sp.Density * band * f * sl;
                        // Grass thins out toward the beach (sparse tufts at the top of the sand).
                        if (sp.Layer == 0 || sp.Layer == 3) w *= 0.3f + 0.7f * Smooth(sp.MinHeight, sp.MinHeight + 4f, h);
                        if (sp.Forest > 0f)
                        {
                            // Dense stands: hearts of the forest masses, mountain slopes, and the lowland
                            // belt behind the beaches (coastal forest).
                            float slopeBand = Smooth(0.15f, 0.35f, slope) * (1f - Smooth(0.75f, 0.95f, slope));   // mountain sides (tan slope ~10-40 deg)
                            float coastal = 1f - Smooth(8f, 45f, h);
                            float boost = 0.6f * Smooth(0.78f, 0.97f, forest) + 0.5f * slopeBand * Smooth(0.5f, 0.8f, forest) + 0.6f * coastal * Smooth(0.35f, 0.7f, forest);
                            w *= 1f + Math.Min(boost, 0.6f);   // at most x1.6 (triangle budget of the mid-range tree meshes)
                            // Open plains: flat ground outside the forest hearts stays clearer.
                            w *= 1f - 0.6f * (1f - Smooth(0.03f, 0.09f, slope)) * (1f - Smooth(0.7f, 0.9f, forest)) * (1f - coastal);
                            if (trees) w *= TreeDensity;   // (the trial's « forêt dense »)
                            if (trees && Stands) w *= StandBias(sp.Name, stand ??= Stand(px, pz));   // (v152: stands of one species)
                            if (trees && ForestClimate.On) w *= ForestClimate.Density(climate ??= ForestClimate.At(px, pz));   // (v152: the climate)
                        }
                    }
                    weights[s] = w;
                    total += w;
                }
                if (total <= 0f) return;
                // Probability that this cell holds a plant: expected count per cell (capped at 1).
                if (Draw(hsh, 3) > total * accept) return;
                float pick = Draw(hsh, 4) * total;
                int chosen = 0;
                for (int s = 0; s < species.Count; s++) { pick -= weights[s]; if (pick <= 0f) { chosen = s; break; } }
                var spc = species[chosen];
                int variant = (int)(Draw(hsh, 5) * spc.Variants.Length) % spc.Variants.Length;
                var list = res.Instances[chosen][variant];
                bool floating = spc.Habitat == 2;   // lily pads lie on the water
                list.Add((float)(px - x0));
                list.Add(floating ? wlv + 0.03f : h - spc.SinkDepth);
                list.Add((float)-(pz - z0));
                list.Add(Draw(hsh, 6) * MathF.Tau);
                list.Add(spc.ScaleMin + (spc.ScaleMax - spc.ScaleMin) * Draw(hsh, 7));
                // Ground normal (Godot axes, y = 1 implied): impostors and grass are lit like the slope.
                list.Add(floating ? 0f : -dhx);
                list.Add(floating ? 0f : dhz);
                res.Count++;
            }
            if (WorldManager.BlendworksTrial && (layer == 0 || layer == 3))
            {
                // The Blendworks trial (v123): the grass in clumps, as Blendworks' meadows (cover_sampling.clumped_candidates, a
                // Thomas process; its presets: tall grass in clumps of 14 within 0.9 m, patches of meadow at 9 m): clump centres
                // at random (a world grid, so patches agree at their edges), more in the meadow's rich patches, a Poisson number
                // of tufts round each at Gaussian offsets; each tuft kept as the place suits it, so the mean stays the old one.
                float dmax = 0f;
                foreach (var sp in species) if (sp.Layer == layer && sp.Habitat == 0) dmax = Math.Max(dmax, sp.Density);
                if (dmax <= 0f) return res;
                float perClump = layer == 0 ? 8f : 4f, sigma = layer == 0 ? 0.55f : 1.4f;
                double pc = layer == 0 ? 1.5 : 4.0;
                float pParent = dmax / perClump * (float)(pc * pc);
                double m = 3.0 * sigma;
                long i0 = (long)Math.Floor((x0 - m) / pc), i1 = (long)Math.Floor((x0 + size + m) / pc);
                long j0 = (long)Math.Floor((z0 - m) / pc), j1 = (long)Math.Floor((z0 + size + m) / pc);
                for (long j = j0; j <= j1; j++)
                    for (long i = i0; i <= i1; i++)
                    {
                        uint hp = Hash(i, j, (uint)(layer * 7919 + 0xC1u));
                        double cx = (i + R(hp, 1)) * pc, cz = (j + R(hp, 2)) * pc;
                        float rich = 0.35f + 1.3f * Smooth(0.3f, 0.7f, NoiseTextures.LatticeNoise(cx / 9.0 + 17.0, cz / 9.0 + 5.0, 3));
                        if (R(hp, 3) > pParent * rich) continue;
                        int nc = Poisson(hp, perClump);
                        for (int q = 0; q < nc; q++)
                        {
                            uint hq = hp * 2654435761u + (uint)(q + 1) * 40503u;
                            double qx = cx + sigma * Gauss(hq, 11), qz = cz + sigma * Gauss(hq, 13);
                            if (qx < x0 || qx >= x0 + size || qz < z0 || qz >= z0 + size) continue;
                            Candidate(qx, qz, hq, 1f / dmax);
                        }
                    }
                return res;
            }
            if (trees)
            {
                // The trees' grid on the world (TreeCell): the patch's corner falls on a cell's (256 m = 40 cells).
                long tx0 = (long)Math.Round(x0 / TreeCell), tz0 = (long)Math.Round(z0 / TreeCell);
                int tn = (int)Math.Round(size / TreeCell);
                float tArea = (float)(TreeCell * TreeCell);
                for (int j = 0; j < tn; j++)
                    for (int i = 0; i < tn; i++)
                    {
                        long gx = tx0 + i, gz = tz0 + j;
                        uint th = TreeHash(gx, gz);
                        Candidate((gx + TreeDraw(th, 1)) * TreeCell, (gz + TreeDraw(th, 2)) * TreeCell, th, tArea);
                    }
                return res;
            }
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    long gx = (long)Math.Floor(x0 / cell) + i, gz = (long)Math.Floor(z0 / cell) + j;
                    uint hsh = Hash(gx, gz, (uint)(layer * 7919 + 17));
                    double px = (gx + R(hsh, 1)) * cell, pz = (gz + R(hsh, 2)) * cell;
                    Candidate(px, pz, hsh, cellArea);
                }
            return res;
        }

        /// <summary>A standard normal number from two uniforms of a hash (Box-Muller).</summary>
        private static float Gauss(uint h, uint k)
        {
            float u1 = Math.Max(R(h, k), 1e-7f), u2 = R(h, k + 1u);
            return MathF.Sqrt(-2f * MathF.Log(u1)) * MathF.Cos(MathF.Tau * u2);
        }

        /// <summary>A Poisson number of mean m (Knuth).</summary>
        private static int Poisson(uint h, float m)
        {
            float l = MathF.Exp(-m), p = 1f;
            int k = 0;
            while (k < 40) { p *= R(h, 50u + (uint)k); if (p <= l) break; k++; }
            return k;
        }

        /// <summary>
        /// Suitability of a riverside species (0..1) for a cell with <paramref name="wc"/> corners under water,
        /// <paramref name="depth"/> metres of water over the cell's ground (negative: above the water line) and water
        /// sloping by <paramref name="flow"/>. Reeds: the shore of calm water (a cell across the water line, or very
        /// shallow); lilies: still water 0.3-2.5 m deep; boulders: the beds of torrents. Clumped (stands, colonies).
        /// </summary>
        private static float Riparian(VegSpecies sp, int wc, float depth, float flow, float slope, float alt, double x, double z)
        {
            float band = 1f - Smooth(sp.MaxAltFrac - 0.06f, sp.MaxAltFrac + 0.04f, alt);
            switch (sp.Habitat)
            {
                case 1:
                {
                    bool shore = wc < 4 || depth < 0.45f;
                    if (!shore || slope > sp.MaxSlope) return 0f;
                    float clump = Smooth(0.3f, 0.62f, NoiseTextures.LatticeNoise(x / 19.0 + 31.0, z / 19.0 + 7.0, 2));
                    return band * (1f - Smooth(0.008f, 0.025f, flow)) * (0.15f + 0.85f * clump);
                }
                case 2:
                {
                    if (wc < 4 || depth < 0.3f || depth > 2.5f) return 0f;
                    float colony = Smooth(0.48f, 0.66f, NoiseTextures.LatticeNoise(x / 23.0 + 3.0, z / 23.0 + 61.0, 2));
                    return band * (1f - Smooth(0.0015f, 0.004f, flow)) * colony;
                }
                default:
                {
                    if (depth > 1.6f) return 0f;
                    float clump = Smooth(0.25f, 0.6f, NoiseTextures.LatticeNoise(x / 9.0 + 13.0, z / 9.0 + 29.0, 2));
                    return band * Smooth(0.05f, 0.12f, flow) * (0.2f + 0.8f * clump);
                }
            }
        }

        /// <summary>(trial « forêt réelle », v151, docs/essais/forets.md section 8) The forests laid out as on the real high
        /// tropical islands (ESA WorldCover, 64 islands): forest on this share of the land by height (medians) and, where, by
        /// a noise of kilometre scales (cells of 2048 and 512 m) with the game's own forest noise (ForestMask's, 128 and 32 m)
        /// for the edges' detail: the noise cut at that share (its distribution on the land as a logistic, centre 0.498 and
        /// width 0.080), soft over a band round the cut (the trees' forest factor at half on it). One great forest round the
        /// mountain's middle slopes, clearings of every size, the coast more open and the high mountain bare, as the real
        /// islands (on the Île Mère's 64 m grid: edges 15 m a hectare against 17, 63 patches a 100 km² against 38, the
        /// largest holding 96 % of the forest against 98, 64 % of the land in forest). Same function as
        /// forest_real_value() in terrain_common.gdshaderinc. On when the HUD's « Forêt » is on « forêts réelles ».</summary>
        public static bool RealForests;
        public static float ForestReal(double x, double z, float h)
        {
            double big = HashNoise(x, z, 2048.0, 32, 4211u) * 0.6 + HashNoise(x + 700.0, z + 300.0, 512.0, 128, 4217u) * 0.4;
            double raw = NoiseTextures.LatticeNoise(x / 128.0, z / 128.0, 2) * 0.65 + NoiseTextures.LatticeNoise(x / 32.0 + 17.0, z / 32.0 + 9.0, 2) * 0.35;
            double n = 0.8 * big + 0.2 * raw;
            double q = 1.0 / (1.0 + Math.Exp(-(n - 0.498) / 0.080));
            return Smooth(-0.12f, 0.06f, (float)(RealForestShare(h) - q));
        }
        /// <summary>The share of the land under forest by height (m) on the real high tropical islands (WorldCover, medians of
        /// 64 islands, between the bands' centres).</summary>
        public static float RealForestShare(float h)
        {
            float R(float a, float b) => Math.Clamp((h - a) / (b - a), 0f, 1f);
            return 0.62f + 0.06f * R(0f, 50f) + 0.23f * R(50f, 175f) + 0.03f * R(175f, 375f) - 0.02f * R(375f, 625f)
                - 0.11f * R(625f, 875f) - 0.06f * R(875f, 1250f) - 0.25f * R(1250f, 1750f) - 0.42f * R(1750f, 2250f) - 0.08f * R(2250f, 2600f);
        }
        /// <summary>Value noise of cells `cell` m whose lattice repeats every `period` cells (period x cell = 65536 m, the
        /// floating origin's wrap: the ground's shader sees the world modulo 65536 m), NoiseTextures' hash on the cells.</summary>
        private static double HashNoise(double x, double z, double cell, int period, uint seed)
        {
            double fx = x / cell, fz = z / cell;
            double i0 = Math.Floor(fx), j0 = Math.Floor(fz);
            double tx = fx - i0, tz = fz - j0;
            tx = tx * tx * (3 - 2 * tx); tz = tz * tz * (3 - 2 * tz);
            int a0 = (int)(((long)i0 % period + period) % period), b0 = (int)(((long)j0 % period + period) % period);
            int a1 = (a0 + 1) % period, b1 = (b0 + 1) % period;
            double V(int a, int b) => NoiseTextures.Hash8((uint)a, (uint)b, seed) / 255.0;
            double u = V(a0, b0) + (V(a1, b0) - V(a0, b0)) * tx, w = V(a0, b1) + (V(a1, b1) - V(a0, b1)) * tx;
            return u + (w - u) * tz;
        }

        /// <summary>(v152, the forest trial's modes) Stands: a tree's stand (0..1, cells of 512 and 256 m; stand_value() in
        /// tree_look.gdshaderinc, the same function) leans its species one way where several could grow (the pines and the
        /// maples between 760 and 1 100 m): stands of pines, stands of maples, as on real mountains, instead of every tree drawn
        /// for itself. The same stand also shades the trees (tree_shade): lighter and yellower or darker and bluer.</summary>
        public static bool Stands;
        public static float Stand(double x, double z) =>
            (float)(HashNoise(x + 310.0, z + 190.0, 512.0, 128, 4241u) * 0.65 + HashNoise(x + 90.0, z + 470.0, 256.0, 256, 4243u) * 0.35);
        public static float StandBias(string species, float stand) => species == "pine" ? 0.4f + 1.2f * stand : species == "acer" ? 1.6f - 1.2f * stand : 1f;

        /// <summary>Forest clumps (kilometre and 100 m scales), 0..1.</summary>
        public static float ForestMask(double x, double z)
        {
            // Same function as forest_mask() in terrain.gdshader (lattice texture, blue channel): the
            // forests painted on distant terrain are exactly where the trees are placed.
            float n = NoiseTextures.LatticeNoise(x / 128.0, z / 128.0, 2) * 0.65f + NoiseTextures.LatticeNoise(x / 32.0 + 17.0, z / 32.0 + 9.0, 2) * 0.35f;
            return Smooth(0.42f, 0.62f, n);
        }

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static uint Hash(long x, long z, uint seed)
        {
            unchecked
            {
                ulong h = (ulong)x * 0x9E3779B97F4A7C15UL ^ (ulong)z * 0xC2B2AE3D27D4EB4FUL ^ seed * 0x165667B19E3779F9UL;
                h ^= h >> 31; h *= 0xBF58476D1CE4E5B9UL; h ^= h >> 29;
                return (uint)(h >> 16);
            }
        }

        private static float R(uint h, uint k)
        {
            unchecked
            {
                uint v = h ^ (k * 0x9E3779B9u);
                v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16;
                return (v & 0xFFFFFF) / 16777216f;
            }
        }
    }
}
