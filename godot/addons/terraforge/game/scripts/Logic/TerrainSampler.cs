using System;
using System.Collections.Concurrent;
using System.Collections.Generic;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// World-space terrain height function.
    ///
    /// The island shapes come from the exact Unity height functions (IslandSystem / IslandHeightmap),
    /// evaluated in the original units, then scaled:
    ///  - horizontally by <see cref="HScale"/> and vertically by <see cref="VScale"/>
    ///    (Tahiti preset: x90 / x18 -> mega islands ~40 km wide with ~2 km peaks);
    ///  - beach/coast thresholds by a gentler <see cref="CoastScale"/> so beaches stay a few meters high;
    ///  - plus procedural detail at human scale (an enlarged Unity relief would be perfectly smooth).
    ///
    /// Overlapping islands merge (height = max over every island reaching the point), which removes
    /// the chunk-border seams of the Unity version.
    /// All coordinates are world meters in the Unity orientation (left-handed, +Z forward), as doubles
    /// so kilometre-scale worlds keep their precision. Thread-safe.
    /// </summary>
    public static class TerrainSampler
    {
        public static float HScale { get; private set; } = 1f;
        public static float VScale { get; private set; } = 1f;
        public static float CoastScale { get; private set; } = 1f;
        public static float DetailAmount { get; private set; }

        public static float FloorDepth => GameConstants.OCEAN_FLOOR_DEPTH * VScale;
        public static float CellSize => GameConstants.TERRAIN_SIZE * HScale;

        // (each island with the world it was made for: see Invalidate; null where there is none)
        private static readonly ConcurrentDictionary<(int, int), (CellIsland Isl, int Epoch)> CellCache = new();

        public sealed class CellIsland
        {
            public float Ox, Oz;          // island center (original units)
            public float Bound, BoundSq;  // beyond this distance only sea floor (original units)
            public Func<float, float, float> Fn;
            public float HeightScale;     // progressive vertical scaling of large/mega islands (Unity)
            public IslandSurface Surface;
            // Hydrology (rivers, lakes, erosion, glaciers): computed in the background, see HydrologySystem.
            public int Gx, Gz;
            public double CenterX, CenterZ, RadiusWorld;   // world meters
            public float Stretch = 1f;    // trial "allonge": how far the island reaches along its rift axis (x radius)
            // trial "squelette" (the Île Mère only): its relief in metres, made like the real islands' (SkeletonRelief), in
            // place of Fn, the altitude curve and the kilometre-scale detail
            public SkeletonRelief Relief;
            // trial "grain": a 250 m grid of the factor the detail is multiplied by (see GrainMultiplier), built on first use
            internal float[] GrainMul;
            internal double GrainX0, GrainZ0;
            internal int GrainN;
            public volatile IslandHydrology Hydro;
            public int HydroRequested;
            // The world it was made for (TerrainSampler.Epoch then): one made before the world was made again (the
            // « Relief » button, another seed) is stale, whatever still holds it.
            public int Epoch;
        }

        /// <summary>Counts the worlds made (each <see cref="Configure"/>): what was made for an older one is stale.</summary>
        public static int Epoch => _epoch;
        private static volatile int _epoch;

        /// <summary>Water and ice at a terrain sample.</summary>
        public struct HydroInfo
        {
            public float Ice;          // glacier 0..1
            public float Wet;          // river bed / banks / lake shore 0..1
            public float Bar;          // exposed gravel / sand: point bars, braided beds 0..1
            public float WaterLevel;   // river or lake surface above this point (-inf = none)
            public float Flow;         // slope of that water (0: lakes, oxbows; rapids ~0.1 and more)
            public float BankLevel;    // the nearest river's water level, out to its banks (-inf = none): the band of earth
            public float CliffTop;     // rock walls the shader cuts per pixel: > 0 top of a sea cliff's sheer wall (CoastCliffs),
                                       // < 0 minus the level under which a gorge's walls are rock (rivers), 0 = none
            public bool Missing;       // hydrology not computed yet (sample will change)
            // Which island (two ints, NOT a long: a struct mixing a bool and a long, passed as out
            // parameter, made every terrain sample ~7x slower on .NET 8 - measured, see dev/SampleBench).
            public int MissingGx, MissingGz;
            public long MissingKey => IslandKey(MissingGx, MissingGz);
        }

        /// <summary>The islands that can affect a rectangle, plus their surface parameters.</summary>
        public sealed class Field
        {
            public CellIsland[] Islands;
            public IslandSurface[] Surfaces;
            public bool IsEmpty => Islands.Length == 0;
        }

        public static IslandSurface DefaultSurface => new IslandSurface
        {
            stepHeight = 0.2f * CoastScale,
            beachScale = 1.2f,
            vegetationHeight = AltitudeCurve(4f),
            maxHexHeight = 0f,
            grassThresh = 0.65f,
            maxSlope = 0.45f,
            sandbank = false,
        };

        /// <summary>
        /// The world is about to be made again (the « Relief » button, the Blendworks trial, another seed, a new scale):
        /// whatever is being made for the current one is stale from now on, and is neither used, nor kept on the disk, nor
        /// given to the next one. Call before changing anything the terrain depends on (v137: after a few presses of
        /// « Relief », a piece of terrain built for the other relief came back from the disk as a rectangle with walls of
        /// water, and the game relief got rivers worked out for another island's grid, cut into blades).
        /// </summary>
        public static void Invalidate() => Native.Epoch(System.Threading.Interlocked.Increment(ref _epoch));

        /// <summary>Call after IslandSystem.UpdateSystemParams.</summary>
        public static void Configure(float hScale, float vScale)
        {
            Invalidate();
            // (the rivers' queue emptied first: an island of the new world asked for its rivers before this emptied it
            // never got them, its request lost; v136)
            HydrologySystem.Reset(Math.Max(1f, hScale) >= 30f && System.Environment.GetEnvironmentVariable("TD_NO_HYDRO") != "1");
            HScale = Math.Max(1f, hScale);
            VScale = Math.Max(1f, vScale);
            CoastScale = Math.Min(VScale, 3f);
            DetailAmount = Math.Clamp((HScale - 1f) / 30f, 0f, 1f);
            CellCache.Clear();
            BuildInverseAltitude();
            // (the new world starts here: the islands made meanwhile, half with the old settings, are made again)
            Invalidate();
            Native.World(IslandSystem.GetCurrentParams(), IslandSystem.GetCurrentSeed(), hScale, vScale);
            // (trial "squelette": the Île Mère's relief made or read in the background from now on, see WorldManager)
            if (ReliefTrialOn)
            {
                var s = IslandSystem.GetCurrentSeed();
                SkeletonRelief.Begin(s.x, s.y);
            }
        }

        public static CellIsland GetCellIsland(int cgx, int cgz)
        {
            int epoch = _epoch;
            // (an entry put in for a world made again since, after the cache was emptied, is made again)
            if (CellCache.TryGetValue((cgx, cgz), out var cached) && cached.Epoch == epoch) return cached.Isl;
            var result = MakeCellIsland(cgx, cgz, epoch);
            if (result != null && ReliefTrialOn && IslandSystem.StartCell is { } sc && sc.gx == cgx && sc.gz == cgz) AttachRelief(result);
            CellCache[(cgx, cgz)] = (result, epoch);
            return result;
        }

        /// <summary>
        /// Trial "jeu + réel" (SkeletonRelief.FromGame, docs/essais/phase3.md section 2.23): the game's own relief of the
        /// Île Mère in metres at a world position, as the game shapes it without the trial (its Unity shape, the warp of its
        /// coasts, the altitude curve), with <paramref name="coarse"/> times its kilometre-scale detail (0: none, the
        /// erosion cuts its own valleys); the centre and the half side of a grid covering it with nine kilometres of sea
        /// round its reach. Null when the world has no Île Mère at the trial's scale.
        /// </summary>
        public static Func<double, double, float> StartGameRelief(double coarse, out double cx, out double cz, out double halfM)
        {
            cx = cz = halfM = 0;
            if (HScale < 30f || IslandSystem.StartCell is not { } sc) return null;
            var isl = MakeCellIsland(sc.gx, sc.gz, _epoch);
            if (isl == null) return null;
            cx = isl.CenterX;
            cz = isl.CenterZ;
            halfM = isl.Bound * (double)HScale + 3000.0;
            float k = (float)coarse;
            return (x, z) =>
            {
                float h = BaseOf(isl, x, z);
                if (k > 0f && h > 0.5f && DetailAmount > 0f) h += k * DetailCoarse(x, z, h);
                return h;
            };
        }

        /// <summary>
        /// Probes only (PROBE_MODE=layers, docs/essais/phase3.md section 2.24): the layers an island's game relief is made
        /// of at a world position, as SampleCore adds them for this island alone: its base (the Unity shape, the warp of its
        /// coasts, the altitude curve), its kilometre-scale detail (ridges of 2 600, 1 150, 470 and 420 m) and its fine
        /// detail (130, 37 and 11 m), in metres.
        /// </summary>
        public static void SampleLayers(CellIsland isl, double x, double z, out float baseH, out float coarse, out float fine)
        {
            baseH = BaseOf(isl, x, z);
            coarse = fine = 0f;
            if (isl.Relief != null || DetailAmount <= 0f || baseH <= 0.5f) return;
            coarse = DetailCoarse(x, z, baseH);
            if (GenExperiments.Piste == 1) coarse *= 0.5f;
            fine = DetailFine(x, z, baseH);
            if (GenExperiments.Grain)
            {
                float gm = GrainMultiplier(isl, x, z);
                coarse *= gm;
                fine *= gm;
            }
        }

        private static CellIsland MakeCellIsland(int cgx, int cgz, int epoch)
        {
            var p = IslandSystem.GetCurrentParams();
            var seed = IslandSystem.GetCurrentSeed();
            CellIsland result = null;
            var cell = CellClassification.GetCellInfoAt(cgx, cgz, p, seed);
            if (CellClassification.IsLand(cell.type))
            {
                // Islands swallowed by a mega island are replaced by it (as in Unity).
                var parent = MegaIslandSystem.FindParentMegaIsland(cgx, cgz, p, seed);
                if (parent == null || (parent.centerGx == cgx && parent.centerGz == cgz))
                {
                    int half = p.gridSize / 2;
                    var island = IslandSystem.GetIslandDataAt(cgx, cgz);
                    var lp = island.localParams;
                    var mega = MegaIslandSystem.GetMegaIslandCenterInfo(cgx, cgz, p, seed);
                    // Trial "allonge" (GenExperiments.Elongate): the island stretched along a rift axis, its area kept. The
                    // real high islands of the Île Mère's size are 1.1 to 4.4 times longer than wide (median 2.0;
                    // docs/essais/reel/iles.json); ours were round (1.1).
                    Func<float, float, float> fn = island.baseHeightFn;
                    float stretch = 1f;
                    if (GenExperiments.Elongate)
                    {
                        float e = 1.6f + 0.8f * Hash(cgx, cgz, 1771u);
                        float th = MathF.PI * Hash(cgx, cgz, 1773u);
                        float a = MathF.Sqrt(e), ca = MathF.Cos(th), sa = MathF.Sin(th);
                        var f0 = fn;
                        fn = (lx, lz) =>
                        {
                            float u = (lx * ca + lz * sa) / a, v = (-lx * sa + lz * ca) * a;
                            return f0(u * ca - v * sa, u * sa + v * ca);
                        };
                        stretch = a;
                    }
                    float bound = (1.6f * lp.radius + 15f) * stretch;
                    // Lush islands: the bare-rock line sits higher than a plain vertical scaling.
                    float vegH = AltitudeCurve(lp.vegetationHeight * (UseAltitudeCurve ? 2.1f : 1f));
                    // Diggable up to the meadows the terrain shader still draws (its rock line starts around
                    // 0.8 x the vegetation height). Raising the rock line had left the old limit at half of it,
                    // below every glacier tongue and mountain lake.
                    float digTop = UseAltitudeCurve ? Math.Max(AltitudeCurve(lp.maxHexHeight), 0.75f * vegH) : AltitudeCurve(lp.maxHexHeight);
                    result = new CellIsland
                    {
                        Ox = (cgx - half) * GameConstants.TERRAIN_SIZE,
                        Oz = (cgz - half) * GameConstants.TERRAIN_SIZE,
                        Bound = bound,
                        BoundSq = bound * bound,
                        Fn = fn,
                        Stretch = stretch,
                        Gx = cgx, Gz = cgz,
                        Epoch = epoch,
                        CenterX = (cgx - half) * (double)GameConstants.TERRAIN_SIZE * HScale,
                        CenterZ = (cgz - half) * (double)GameConstants.TERRAIN_SIZE * HScale,
                        RadiusWorld = lp.radius * (double)HScale,
                        HeightScale = mega != null ? 1.0f + (mega.radius - 1) * 0.3f : 1.0f,
                        Surface = new IslandSurface
                        {
                            stepHeight = lp.stepHeight * CoastScale,
                            beachScale = lp.beachScale,
                            vegetationHeight = vegH,
                            maxHexHeight = digTop,
                            grassThresh = lp.grassThresh,
                            maxSlope = lp.maxSlope,
                            sandbank = lp.sandbankMode,
                        },
                    };
                }
            }
            return result;
        }

        /// <summary>Trial "squelette" on at this scale (the relief is a 40 km island in metres: the Tahiti scale only).</summary>
        internal static bool ReliefTrialOn => GenExperiments.Squelette && HScale >= 30f && IslandSystem.StartCell != null;

        /// <summary>
        /// Trial "squelette": the Île Mère takes its relief from SkeletonRelief (waiting for it if it is still being made; the
        /// world waits for it before it samples anything, see WorldManager). Its reach grows to the relief's land (an
        /// elongated island goes beyond the round one's), and the river grid with it.
        /// </summary>
        private static void AttachRelief(CellIsland isl)
        {
            var s = IslandSystem.GetCurrentSeed();
            var rel = SkeletonRelief.Get(s.x, s.y);
            if (rel == null)
            {
                SkeletonRelief.Begin(s.x, s.y);
                rel = SkeletonRelief.Get(s.x, s.y);
            }
            if (rel == null) return;   // (failed: the island keeps its old shape)
            rel.CenterX = isl.CenterX;
            rel.CenterZ = isl.CenterZ;
            isl.Relief = rel;
            isl.HeightScale = 1f;
            isl.Stretch = (float)Math.Max(1.0, (rel.LandRadius + 1500.0) / (1.3 * isl.RadiusWorld));
            float b = (float)((rel.LandRadius + 3000.0) / HScale);
            if (b > isl.Bound) { isl.Bound = b; isl.BoundSq = b * b; }
            // (trial "spectaculaire", section 2.22: the bare rock over the upper slopes as on the game's own islands,
            // whatever the island's height: the terrain's rock line, 0.8 times the vegetation's height, at about 55 % of
            // the top; the dig and the meadows below it)
            if (GenExperiments.Spectacle && rel.MaxHeight > 0f)
            {
                float vegH = 0.7f * rel.MaxHeight;
                if (vegH < isl.Surface.vegetationHeight) isl.Surface.vegetationHeight = vegH;
                isl.Surface.maxHexHeight = Math.Min(isl.Surface.maxHexHeight, 0.75f * isl.Surface.vegetationHeight);
            }
        }

        // The altitude curve inverted (metres -> original units), every 25 cm: the trial's relief is in metres, the islands
        // are compared (the highest shapes the ground) in original units.
        private static float[] _invAlt = Array.Empty<float>();
        private const float InvAltStep = 0.25f;

        private static void BuildInverseAltitude()
        {
            if (!UseAltitudeCurve) { _invAlt = Array.Empty<float>(); return; }
            int count = (int)(MaxAltitude * 2f / InvAltStep) + 2;
            var lut = new float[count];
            float lo = 0f;
            for (int k = 1; k < count; k++)
            {
                float target = k * InvAltStep, hi = lo + 1f;
                while (AltitudeCurve(hi) < target) hi += 1f;
                for (int it = 0; it < 40; it++)
                {
                    float mid = 0.5f * (lo + hi);
                    if (AltitudeCurve(mid) < target) lo = mid; else hi = mid;
                }
                lut[k] = 0.5f * (lo + hi);
            }
            _invAlt = lut;
        }

        /// <summary>Original units giving <paramref name="m"/> metres (0 and above) through the altitude curve.</summary>
        public static float InverseAltitude(float m)
        {
            var lut = _invAlt;
            if (lut.Length < 2) return m / VScale;
            float f = m / InvAltStep;
            int k = (int)f;
            if (k >= lut.Length - 1) return lut[^1] + (m - (lut.Length - 1) * InvAltStep) / VScale;
            return lut[k] + (lut[k + 1] - lut[k]) * (f - k);
        }

        /// <summary>Islands reaching the world rectangle [minX, maxX] x [minZ, maxZ] (meters).</summary>
        public static Field GetField(double minX, double minZ, double maxX, double maxZ)
        {
            var p = IslandSystem.GetCurrentParams();
            int half = p.gridSize / 2;
            double cell = CellSize;
            const int margin = 4;
            int gx0 = (int)Math.Floor(minX / cell + 0.5) + half - margin;
            int gx1 = (int)Math.Floor(maxX / cell + 0.5) + half + margin;
            int gz0 = (int)Math.Floor(minZ / cell + 0.5) + half - margin;
            int gz1 = (int)Math.Floor(maxZ / cell + 0.5) + half + margin;
            gx0 = Math.Max(gx0, 0); gz0 = Math.Max(gz0, 0);
            gx1 = Math.Min(gx1, p.gridSize - 1); gz1 = Math.Min(gz1, p.gridSize - 1);

            // Rectangle in original units
            double rMinX = minX / HScale, rMaxX = maxX / HScale, rMinZ = minZ / HScale, rMaxZ = maxZ / HScale;
            var islands = new List<CellIsland>();
            for (int gz = gz0; gz <= gz1; gz++)
            {
                for (int gx = gx0; gx <= gx1; gx++)
                {
                    var isl = GetCellIsland(gx, gz);
                    if (isl == null) continue;
                    double dx = Math.Max(Math.Max(rMinX - isl.Ox, isl.Ox - rMaxX), 0);
                    double dz = Math.Max(Math.Max(rMinZ - isl.Oz, isl.Oz - rMaxZ), 0);
                    if (dx * dx + dz * dz > isl.BoundSq) continue;
                    islands.Add(isl);
                    if (islands.Count >= 254) break;
                }
            }
            var surfaces = new IslandSurface[islands.Count];
            for (int i = 0; i < surfaces.Length; i++) surfaces[i] = islands[i].Surface;
            return new Field { Islands = islands.ToArray(), Surfaces = surfaces };
        }

        /// <summary>
        /// Terrain height (meters) at a world position. <paramref name="dominant"/> is the index of the
        /// island shaping the point in <see cref="Field.Islands"/> (-1 = open sea floor).
        /// </summary>
        public static float Sample(Field f, double x, double z, bool withDetail, out int dominant)
            => Sample(f, x, z, withDetail, out dominant, out _);

        /// <summary>
        /// The vertex spacing of the terrain mesh being built on this thread (0: full detail, everything else). Relief
        /// narrower than about twice the spacing (the gullies and ribs of the sea cliffs and the coves' walls) is
        /// faded out on the coarser meshes far off: sampled every 8 to 16 m it turned into teeth and spikes on the
        /// skyline (v69). The finer mesh brings it back on the way in (the meshes morph into each other).
        /// </summary>
        [ThreadStatic] public static float LodSpacing;

        /// <summary>How much of a relief feature <paramref name="width"/> metres across the mesh being built keeps (1 at
        /// full detail).</summary>
        public static float LodKeep(float width)
            => LodSpacing <= 0f ? 1f : 1f - SmoothStep(width * 0.3f, width * 0.6f, LodSpacing);

        /// <summary>Final terrain: original relief + rivers, lakes, erosion and glaciers when computed.</summary>
        public static float Sample(Field f, double x, double z, bool withDetail, out int dominant, out HydroInfo info)
            => Sample(f, x, z, withDetail, out dominant, out info, true);

        /// <summary><paramref name="rivers"/> = false: terrain without river channels (lake shorelines).</summary>
        public static float Sample(Field f, double x, double z, bool withDetail, out int dominant, out HydroInfo info, bool rivers)
        {
            info = new HydroInfo { WaterLevel = float.NegativeInfinity, BankLevel = float.NegativeInfinity };
            float hm = SampleCore(f, x, z, withDetail ? 2 : 0, out dominant, out float best, out int second, out float secondH, out float fineDetail);
            float hBase = hm;
            if (dominant < 0 || !HydrologySystem.Enabled) return hm;

            var isl1 = f.Islands[dominant];
            var hy1 = HydrologySystem.TryGet(isl1);
            if (hy1 == null && HydrologySystem.WillHaveHydrology(isl1)) { info.Missing = true; info.MissingGx = isl1.Gx; info.MissingGz = isl1.Gz; }
            float d1 = 0f, ice1 = 0f, lm1 = 0f, ll1 = 0f, ln1 = 0f, gh1 = 0f;
            bool ok1 = hy1 != null && hy1.SampleGrid(x, z, out d1, out ice1, out lm1, out ll1, out ln1, out gh1);
            float w1 = 1f, w2 = 0f, d2 = 0f, ice2 = 0f, lm2 = 0f, ll2 = 0f, ln2 = 0f, gh2 = 0f;
            bool ok2 = false;
            IslandHydrology hy2 = null;
            // Second island: its lakes and rivers always count (they may lie where the first island is
            // the higher one); its height correction is blended near the crease where dominance switches.
            if (second >= 0)
            {
                var isl2 = f.Islands[second];
                hy2 = HydrologySystem.TryGet(isl2);
                double ddx = x - isl2.CenterX, ddz = z - isl2.CenterZ, rr = isl2.RadiusWorld * 1.35;
                if (hy2 == null && HydrologySystem.WillHaveHydrology(isl2) && ddx * ddx + ddz * ddz < rr * rr) { info.Missing = true; info.MissingGx = isl2.Gx; info.MissingGz = isl2.Gz; }
                ok2 = hy2 != null && hy2.SampleGrid(x, z, out d2, out ice2, out lm2, out ll2, out ln2, out gh2);
                if (best - secondH < 2f) w2 = MathF.Exp(-(AltitudeCurve(best) - AltitudeCurve(secondH)) / 25f);
            }
            if (!ok1 && !ok2) return hm;
            float inv = 1f / (w1 + w2);
            hm += ((ok1 ? d1 * w1 : 0f) + (ok2 ? d2 * w2 : 0f)) * inv;
            info.Ice = ((ok1 ? ice1 * w1 : 0f) + (ok2 ? ice2 * w2 : 0f)) * inv;
            // Lake shores follow the grid the lakes were computed on (keeps the water in its basin);
            // a little of the fine relief is kept above the waterline.
            float fineLeft = 1f;   // (how much of the fine relief is still in the ground)
            if ((ok1 && ln1 > 0f) || (ok2 && ln2 > 0f))
            {
                bool use1 = ok1 && (ln1 >= ln2 || !ok2);
                float ln = use1 ? ln1 : ln2, gh = use1 ? gh1 : gh2, ll = use1 ? ll1 : ll2;
                hm = LakeShore(hm, ln, gh, ll);
                fineLeft = 1f - SmoothStep(0f, 0.9f, ln);
            }

            // Terrain shaping (GenExperiments), not around lakes (their shores follow the grid): coasts before the
            // river beds (rivers cut notches through the cliffs), ravines after them (faded out near the rivers).
            // Faded out (not switched off) toward the lakes and the grid's edge: a hard switch left steps of up
            // to 30 m (ravines on one side of a line, none on the other).
            float shapeW = GenExperiments.Any && ok1 ? (1f - SmoothStep(0f, 0.15f, Math.Max(ln1, ok2 ? ln2 : 0f))) * hy1.GridEdgeFade(x, z) : 0f;
            bool shape = shapeW > 0f;
            if (shape && GenExperiments.Coasts) hm += (GenExperiments.ApplyCoasts(hy1, x, z, hm) - hm) * shapeW;
            bool seaTook = false;   // the sea cut this ground back: it may go under water
            float cliffZone = 0f;
            if (shape && GenExperiments.Cliffs)
            {
                float hc = hm + (CoastCliffs.Apply(hy1, x, z, hm, hm - fineDetail, out float rubble, out cliffZone, out float wallTop) - hm) * shapeW;
                seaTook = hc < hm - 0.01f;
                hm = hc;
                if (rubble > 0f) info.Bar = Math.Max(info.Bar, rubble * shapeW);   // cobbles at the cliff foot
                if (wallTop > 0f && shapeW > 0.5f) info.CliffTop = wallTop;       // the rock band, cut by the shader
            }

            // Lakes and river beds of both islands (each island owns its own rivers).
            float lm = Math.Max(ok1 ? lm1 : 0f, ok2 ? lm2 : 0f);
            if (ok1 && lm1 > 0.5f) info.WaterLevel = ll1;
            if (ok2 && lm2 > 0.5f) info.WaterLevel = Math.Max(info.WaterLevel, ll2);
            if (lm > 0f) info.Wet = Math.Clamp(lm * 1.6f, 0f, 1f);
            float hLake = hm;
            if (ok1) hy1.SampleDeltas(x, z, ref hm);
            if (ok2) hy2.SampleDeltas(x, z, ref hm);
            // Floodplains: the fine relief (below what the rivers were traced on) is smoothed out along each river,
            // over a width growing with the river (its sediments fill the hollows and bury the bumps).
            float ravKeep = 1f;
            if (hm > -8f && (ok1 || ok2))
            {
                float fineKeep = 1f;
                if (ok1) hy1.RiverKeep(x, z, out fineKeep, out ravKeep);
                if (ok2) { hy2.RiverKeep(x, z, out float fk2, out float rk2); fineKeep = Math.Min(fineKeep, fk2); ravKeep = Math.Min(ravKeep, rk2); }
                // (only what is left of it, and off the ground a lake's shore keeps to below: a lake's shore is the grid's already;
                // taken off twice, or its hollows given back, it left the banks up to 5 m under the water of the rivers there, v161)
                if (fineDetail != 0f)
                {
                    float off = fineDetail * (1f - fineKeep) * fineLeft;
                    hm -= off;
                    hLake -= off;
                }
            }
            float hPre = hm;
            float gorgeRock = 0f;   // the level under which a gorge's walls are rock (rivers), set below
            if (hm > -8f && rivers)
            {
                float h0 = hm;
                if (ok1)
                {
                    float hr = h0;
                    hy1.SampleRiversAndRock(x, z, ref hr, out float wet, out float wl, out float bar, out float fs, out float rock, out float bl);
                    hm = hr;
                    info.BankLevel = bl;
                    if (GenExperiments.Gorges && rock > 1.5f) gorgeRock = rock;
                    if (wet > info.Wet) info.Wet = wet;
                    if (wl > info.WaterLevel) { info.WaterLevel = wl; info.Flow = fs; }
                    info.Bar = Math.Max(info.Bar, bar);
                }
                if (ok2)
                {
                    float hr = h0;
                    hy2.SampleRivers(x, z, ref hr, out float wet, out float wl, out float bar2, out float fs2);
                    info.Bar = Math.Max(info.Bar, bar2);
                    if (hr != h0) hm = ok1 && hm != h0 ? Math.Min(hm, hr) : hr;
                    if (wet > info.Wet) info.Wet = wet;
                    if (wl > info.WaterLevel) { info.WaterLevel = wl; info.Flow = fs2; }
                }
            }
            // A lake goes on, past the half of its mask, to where the ground comes up through its level: its surface is drawn as far
            // (HydroMesh.BuildLakes). Told to end at the half, the strip beyond, up to 38 m deep along a steep shore, was dry ground
            // to the game: one walked on its bed, trees and paths went down into it (docs/AUDIT.md).
            if (float.IsNegativeInfinity(info.WaterLevel))
            {
                if (ok1 && lm1 > LakeEdge && hLake < ll1) info.WaterLevel = ll1;
                if (ok2 && lm2 > LakeEdge && hLake < ll2) info.WaterLevel = Math.Max(info.WaterLevel, ll2);
            }
            if (cliffZone > 0f) ravKeep = Math.Min(ravKeep, 1f - cliffZone);
            float dRav = shape && GenExperiments.Ravines ? GenExperiments.RavinesFaded(hy1, x, z, hPre, ravKeep) * shapeW : 0f;
            hm += dRav;
            // (the ravines cut after the rivers: the rock level moves with them, only the gorge's own cut is rock)
            if (gorgeRock + dRav > 1.5f && gorgeRock > 0f && info.CliffTop == 0f) info.CliffTop = -(gorgeRock + dRav);
            // Around lakes the river may only cut down, never raise: a river reaching or leaving a lake
            // carves its channel through the shore (water continuous with the lake), but its banks /
            // floodplain must not build a rim or a mound in front of the lake.
            float lnMax = Math.Max(ok1 ? ln1 : 0f, ok2 ? ln2 : 0f);
            if (lnMax > 0f && hm > hLake) hm += (hLake - hm) * SmoothStep(0f, 0.5f, lnMax);
            if (lnMax > 0f) info.Bar *= 1f - SmoothStep(0f, 0.4f, lnMax);   // no gravel bars on lake shores
            // Land stays land (no sea inside lakes / beds), but faded in over the first 2.5 m of the original relief: at full
            // strength right up to the original coastline (now over its first 5 m), the ground the erosion had taken below the sea near a river
            // mouth stood as a flat strip at 5 cm with a step of 5 m into the sea, drawn by the terrain mesh as a staircase
            // along the beach (the player's screenshot at 16572, -32506).
            if (hBase > 0f && hm < 0.05f && !seaTook) hm += (0.05f - hm) * SmoothStep(0f, 5f, hBase);
            // Lake beds: under a lake's water, as far as its surface is drawn (HydroMesh.BuildLakes: the ground below its
            // level), the ground is the bed. The wetness came from the mask alone (bed from mask 0.55 on), so the
            // shallow band along the shores showed grassy banks under up to 3 m of clear water.
            if (lm > LakeEdge)
            {
                float lll = ok1 && lm1 >= lm2 ? ll1 : ll2;
                if (!float.IsNegativeInfinity(lll))
                {
                    float bedW = SmoothStep(-0.3f, 0.4f, lll - hm) * SmoothStep(LakeEdge, 0.06f, lm);
                    info.Wet += (1f - info.Wet) * bedW;
                    // (the shader's pebbles under the water and earth along it go by the height over the level, v73)
                    if (lll > info.BankLevel) info.BankLevel = lll;
                }
            }
            return hm;
        }

        /// <summary>Where a lake's mask ends for good: 1 m from the middle of the dry cells round it, whose ground stands over its level.</summary>
        internal const float LakeEdge = 0.02f;

        /// <summary>The ground round a lake: the grid's (<paramref name="gh"/>) as far as the lake's shore weighs (<paramref name="ln"/>),
        /// a little of the fine relief kept above the waterline.</summary>
        internal static float LakeShore(float h, float ln, float gh, float ll)
        {
            float aboveWater = float.IsNegativeInfinity(ll) ? 1f : SmoothStep(ll + 0.3f, ll + 3f, gh);
            // Dry shore cells never dip below the lake level (the fine relief flooded meadows).
            float dip = float.IsNegativeInfinity(ll) ? -0.5f : -Math.Max(0f, Math.Min(0.5f, gh - ll - 0.4f));
            float shore = gh + Math.Clamp(h - gh, dip, 2f) * aboveWater;
            return h + (shore - h) * SmoothStep(0f, 0.9f, ln);
        }

        /// <summary>Height in the original Unity units (before the altitude curve), no detail.</summary>
        public static float SampleOriginal(Field f, double x, double z)
        {
            SampleCore(f, x, z, false, out _, out float best, out _, out _);
            return best;
        }

        public static long IslandKey(int gx, int gz) => ((long)gx << 32) | (uint)gz;

        /// <summary>Original relief only, before rivers, lakes and erosion (the hydrology itself uses SampleHydroBase).</summary>
        public static float SampleBase(Field f, double x, double z, bool withDetail, out int dominant)
            => SampleCore(f, x, z, withDetail, out dominant, out _, out _, out _);

        private static float SampleCore(Field f, double x, double z, bool withDetail, out int dominant,
            out float best, out int second, out float secondH)
            => SampleCore(f, x, z, withDetail ? 2 : 0, out dominant, out best, out second, out secondH, out _);

        /// <summary>
        /// detail 0: none; 1: the relief the hydrology grid can resolve (the rivers are traced on it); 2: all of it.
        /// <paramref name="fine"/> = the finer part included (river floodplains smooth it out, see Sample).
        /// </summary>
        private static float SampleCore(Field f, double x, double z, int detail, out int dominant,
            out float best, out int second, out float secondH, out float fine)
        {
            fine = 0f;
            float floor = GameConstants.OCEAN_FLOOR_DEPTH;
            // The island shapes are radial: a round island's coast ran straight for kilometres. A gentle domain warp
            // (+-110 m, 760 and 260 m wavelengths, never folding) makes coastlines and contours wander.
            double wx = x + (ValueNoiseD(x / 760.0, z / 760.0, 811u) - 0.5) * 160.0 + (ValueNoiseD(x / 260.0, z / 260.0, 813u) - 0.5) * 60.0;
            double wz = z + (ValueNoiseD(x / 760.0 + 17.3, z / 760.0 - 9.1, 817u) - 0.5) * 160.0 + (ValueNoiseD(x / 260.0 + 5.7, z / 260.0 + 3.3, 819u) - 0.5) * 60.0;
            float xo = (float)(wx / HScale), zo = (float)(wz / HScale);
            best = floor;
            dominant = -1;
            second = -1;
            secondH = floor;
            var islands = f.Islands;
            float reliefM = 0f;
            bool fromRelief = false;
            for (int i = 0; i < islands.Length; i++)
            {
                var isl = islands[i];
                float h, m = 0f;
                if (isl.Relief != null)
                {
                    // (trial "squelette": its own coastline and valleys, in metres, taken as they are: no warp)
                    m = isl.Relief.Sample(x, z);
                    h = m > 0f ? InverseAltitude(m) : m / VScale;
                }
                else
                {
                    float lx = xo - isl.Ox, lz = zo - isl.Oz;
                    if (lx * lx + lz * lz > isl.BoundSq) continue;
                    h = isl.Fn(lx, lz);
                    if (isl.HeightScale != 1.0f && h > floor)
                    {
                        // Same progressive scaling as the Unity ChunkBuilder for large/mega islands.
                        float heightAboveFloor = h - floor;
                        float altitudeRatio = Math.Min(1.0f, Math.Max(0f, h) / 3.0f);
                        float progressiveScale = 1.0f + (isl.HeightScale - 1.0f) * (altitudeRatio * altitudeRatio);
                        h = floor + heightAboveFloor * progressiveScale;
                    }
                }
                if (h > best + 1e-5f)
                {
                    second = dominant; secondH = best;
                    best = h;
                    dominant = i;
                    fromRelief = isl.Relief != null;
                    reliefM = m;
                }
                else if (h > secondH)
                {
                    second = i; secondH = h;
                }
            }

            float hm = fromRelief ? reliefM : best >= 0f ? AltitudeCurve(best) : best * VScale;
            if (fromRelief)
            {
                // The relief has its own valleys and grain down to its 60 m cells: only the finer detail is added (the
                // kilometre-scale ridges are the lattice the real islands lack, docs/essais/phase3.md section 2.5).
                if (detail > 1 && DetailAmount > 0f && hm > 0.5f)
                {
                    fine = DetailFine(x, z, hm);
                    hm += fine;
                }
            }
            else if (detail > 0 && DetailAmount > 0f && hm > 0.5f)
            {
                float coarse = DetailCoarse(x, z, hm);
                // (piste 1, phase3.md 2.25: the kilometre-scale detail, the noise of the heights, halved)
                if (GenExperiments.Piste == 1) coarse *= 0.5f;
                if (detail > 1) fine = DetailFine(x, z, hm);
                if (GenExperiments.Grain && dominant >= 0)
                {
                    float gm = GrainMultiplier(islands[dominant], x, z);
                    coarse *= gm;
                    fine *= gm;
                }
                hm += coarse + fine;
            }
            return hm;
        }

        // ------------------------------------------------------------------------------------
        // Trial "grain" (GenExperiments.Grain, docs/essais/phase3.md section 2.4): on the real islands the relief finer than
        // a kilometre follows the slope (0.62 of the island's median on the flat, 1.15 at 5-15 degrees, 2.26 at 15-25, 3.42 at
        // 25-35, 3.19 steeper) and the shape of the ground (1.33 in valley floors, 0.70 on the sides, 1.54 on crests;
        // docs/essais/reel/rugosite.json); ours grew with the height alone, the same grain everywhere. The detail is
        // multiplied by a factor read on a 250 m grid of the island's base relief (its slope over 500 m, its curvature
        // over 750 m), half the old growth with height kept, the island's mean detail unchanged.
        // ------------------------------------------------------------------------------------
        private static readonly float[] GrainSlopeDeg = { 2.5f, 10f, 20f, 30f, 40f };
        private static readonly float[] GrainSlopeK = { 0.62f, 1.15f, 2.26f, 3.42f, 3.19f };

        private static float GrainMultiplier(CellIsland isl, double x, double z)
        {
            var g = isl.GrainMul;
            if (g == null)
            {
                lock (isl)
                {
                    if (isl.GrainMul == null) BuildGrain(isl);
                }
                g = isl.GrainMul;
            }
            int n = isl.GrainN;
            double fx = (x - isl.GrainX0) / GrainCell, fz = (z - isl.GrainZ0) / GrainCell;
            int i = (int)Math.Floor(fx), j = (int)Math.Floor(fz);
            if (i < 0 || j < 0 || i >= n - 1 || j >= n - 1) return 1f;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            float a = g[j * n + i] + (g[j * n + i + 1] - g[j * n + i]) * tx;
            float b = g[(j + 1) * n + i] + (g[(j + 1) * n + i + 1] - g[(j + 1) * n + i]) * tx;
            return a + (b - a) * tz;
        }

        private const double GrainCell = 250.0;

        /// <summary>The island's base relief alone (the domain warp, its shape, the altitude curve: no detail).</summary>
        private static float BaseOf(CellIsland isl, double x, double z)
        {
            if (isl.Relief != null) return Math.Max(isl.Relief.Sample(x, z), FloorDepth);
            double wx = x + (ValueNoiseD(x / 760.0, z / 760.0, 811u) - 0.5) * 160.0 + (ValueNoiseD(x / 260.0, z / 260.0, 813u) - 0.5) * 60.0;
            double wz = z + (ValueNoiseD(x / 760.0 + 17.3, z / 760.0 - 9.1, 817u) - 0.5) * 160.0 + (ValueNoiseD(x / 260.0 + 5.7, z / 260.0 + 3.3, 819u) - 0.5) * 60.0;
            float lx = (float)(wx / HScale) - isl.Ox, lz = (float)(wz / HScale) - isl.Oz;
            float floor = GameConstants.OCEAN_FLOOR_DEPTH;
            if (lx * lx + lz * lz > isl.BoundSq) return floor * VScale;
            float h = isl.Fn(lx, lz);
            if (isl.HeightScale != 1.0f && h > floor)
            {
                float altitudeRatio = Math.Min(1.0f, Math.Max(0f, h) / 3.0f);
                h = floor + (h - floor) * (1.0f + (isl.HeightScale - 1.0f) * (altitudeRatio * altitudeRatio));
            }
            return h >= 0f ? AltitudeCurve(h) : h * VScale;
        }

        private static void BuildGrain(CellIsland isl)
        {
            double half = isl.Bound * HScale;
            int n = Math.Max(8, (int)Math.Ceiling(2.0 * half / GrainCell) + 1);
            double x0 = isl.CenterX - half, z0 = isl.CenterZ - half;
            var h = new float[n * n];
            System.Threading.Tasks.Parallel.For(0, n, j =>
            {
                for (int i = 0; i < n; i++) h[j * n + i] = BaseOf(isl, x0 + i * GrainCell, z0 + j * GrainCell);
            });
            // the curvature of the relief smoothed over about 750 m (a 3 x 3 box), its spread on the island
            var sm = new float[n * n];
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    float sum = 0f; int c = 0;
                    for (int dj = -1; dj <= 1; dj++)
                        for (int di = -1; di <= 1; di++)
                        {
                            int ii = i + di, jj = j + dj;
                            if (ii < 0 || jj < 0 || ii >= n || jj >= n) continue;
                            sum += h[jj * n + ii]; c++;
                        }
                    sm[j * n + i] = sum / c;
                }
            var curv = new float[n * n];
            var slope = new float[n * n];
            double sumC2 = 0; int land = 0;
            for (int j = 1; j < n - 1; j++)
                for (int i = 1; i < n - 1; i++)
                {
                    int k = j * n + i;
                    float gx = (h[k + 1] - h[k - 1]) / (float)(2 * GrainCell), gz = (h[k + n] - h[k - n]) / (float)(2 * GrainCell);
                    slope[k] = MathF.Atan(MathF.Sqrt(gx * gx + gz * gz)) * 57.29578f;
                    curv[k] = (sm[k + 1] + sm[k - 1] + sm[k + n] + sm[k - n] - 4f * sm[k]) / (float)(GrainCell * GrainCell);
                    if (h[k] > 1f) { sumC2 += curv[k] * curv[k]; land++; }
                }
            float t = land > 0 ? 0.5f * (float)Math.Sqrt(sumC2 / land) : 1f;
            // factor = (1 + h/600)^0.5 x slope factor x shape factor / (1 + h/600), scaled so that the island's mean detail
            // (the old (1 + h/600)) stays the same
            var mul = new float[n * n];
            double oldSum = 0, newSum = 0;
            for (int k = 0; k < mul.Length; k++)
            {
                if (h[k] <= 1f) { mul[k] = 1f; continue; }
                float sk = Interp(GrainSlopeDeg, GrainSlopeK, slope[k]);
                // (the shape factors relative to ours: the real islands' 1.33 / 0.70 / 1.54 against our 1.10 / 0.75 / 1.28)
                float ck = curv[k] > t ? 1.21f : curv[k] < -t ? 1.20f : 0.93f;
                float grow = 1f + h[k] / 600f;
                float nw = MathF.Sqrt(grow) * sk * ck;
                mul[k] = nw / grow;
                oldSum += grow; newSum += nw;
            }
            float norm = newSum > 0 ? (float)(oldSum / newSum) : 1f;
            for (int k = 0; k < mul.Length; k++) if (h[k] > 1f) mul[k] *= norm;
            isl.GrainX0 = x0; isl.GrainZ0 = z0; isl.GrainN = n;
            isl.GrainMul = mul;
        }

        private static float Interp(float[] xs, float[] ys, float v)
        {
            if (v <= xs[0]) return ys[0];
            for (int k = 1; k < xs.Length; k++)
                if (v <= xs[k]) return ys[k - 1] + (ys[k] - ys[k - 1]) * (v - xs[k - 1]) / (xs[k] - xs[k - 1]);
            return ys[^1];
        }

        /// <summary>
        /// Relief the rivers are traced on: the base relief with the detail the hydrology grid resolves
        /// (wavelengths of 420 m and more), sampled at every grid cell. The finer relief would only be noise there.
        /// </summary>
        public static float SampleHydroBase(Field f, double x, double z, out int dominant)
            => SampleCore(f, x, z, 1, out dominant, out _, out _, out _, out _);

        /// <summary>
        /// Large worlds: land altitudes follow a curve instead of a plain x VScale, in two parts:
        ///  * a saturating term (~2.7 km): steep coast, low Unity islands still get real mountains;
        ///  * a summit term (h - 30)^2 that takes over where the first one flattens: above ~40 Unity
        ///    units the slope stays ~30 m per unit, so the Unity mountain shapes are kept instead of
        ///    being crushed into rounded massifs, and the tallest volcanoes dominate their island
        ///    (72 units ~2.6 km, 120 units ~4 km, like Hawaii / Tenerife).
        /// The previous curve saturated alone: every summit flattened around 2-3 km and the slopes at
        /// the top were divided by 7, which spread the mountains out.
        /// </summary>
        public static bool UseAltitudeCurve => VScale >= 10f;
        public static float MaxAltitude => 4000f * VScale / 28f;
        private const float BaseHeight = 2720f, BaseK = 42f;              // meters, original units
        private const float PeakHeight = 1500f, PeakStart = 30f, PeakRange = 90f;

        public static float AltitudeCurve(float hOrig)
        {
            if (!UseAltitudeCurve || hOrig <= 0f) return hOrig * VScale;
            float s = VScale / 28f;
            float p = Math.Max(0f, (hOrig - PeakStart) / PeakRange);
            return s * (BaseHeight * (1f - MathF.Exp(-hOrig / BaseK)) + PeakHeight * p * p);
        }

        // ------------------------------------------------------------------------------------
        // Human-scale detail: ridges, gullies and bumps that an enlarged Unity relief lacks.
        // Fades in above the beaches and grows with altitude.
        // ------------------------------------------------------------------------------------
        /// <summary>Kilometre-scale detail (ridges and carved valleys, 420 m and more): the rivers see it.</summary>
        private static float DetailCoarse(double x, double z, float h)
        {
            float land = SmoothStep(1.5f, 30f, h);
            if (land <= 0f) return 0f;
            float amp = DetailAmount * land * (1f + h / 600f);
            float d = 0f;

            // Volcanic relief: networks of sharp ridges and carved valleys at kilometre scale,
            // proportional to the altitude (coastal plains stay gentle, summits get rugged).
            float mountain = SmoothStep(60f, 500f, h);
            if (mountain > 0f)
            {
                float rr = Ridge(x / 2600.0, z / 2600.0, 51u) * 0.5f
                         + Ridge(x / 1150.0, z / 1150.0, 61u) * 0.33f
                         + Ridge(x / 470.0, z / 470.0, 71u) * 0.17f;
                // (trial "cretes": turned down to a third, GenExperiments.Ridges: these isotropic ridges made bumps and
                // summits everywhere, 4.2 marked summits per 100 km² against 1.6 on the real islands)
                d += (rr - 0.5f) * h * 0.5f * mountain * (GenExperiments.Ridges ? 0.35f : 1f) / Math.Max(amp, 1e-3f);
            }

            d += (Ridge(x / 420.0, z / 420.0, 11u) - 0.45f) * 22f;
            return d * amp;
        }

        /// <summary>
        /// Fine detail (130, 37, 11 m): below what the hydrology grid resolves. Its growth with altitude is capped
        /// (x6 at 3 000 m made 20 m bumps and hollows along the mountain streams).
        /// </summary>
        private static float DetailFine(double x, double z, float h)
        {
            float land = SmoothStep(1.5f, 30f, h);
            if (land <= 0f) return 0f;
            float amp = DetailAmount * land * Math.Min(1f + h / 600f, 2.2f);
            float d = (ValueNoise(x / 130.0, z / 130.0, 23u) - 0.5f) * 7f;
            d += (ValueNoise(x / 37.0, z / 37.0, 37u) - 0.5f) * 1.8f;
            d += (ValueNoise(x / 11.0, z / 11.0, 41u) - 0.5f) * 0.35f;
            return d * amp;
        }

        public static float SmoothStepF(float a, float b, float v) => SmoothStep(a, b, v);
        public static float ValueNoiseD(double x, double z, uint seed) => ValueNoise(x, z, seed);

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        private static float Hash(long x, long z, uint seed)
        {
            unchecked
            {
                ulong h = (ulong)x * 0x9E3779B97F4A7C15UL ^ (ulong)z * 0xC2B2AE3D27D4EB4FUL ^ seed * 0x165667B19E3779F9UL;
                h ^= h >> 31;
                h *= 0xBF58476D1CE4E5B9UL;
                h ^= h >> 29;
                return (h >> 40) / 16777216f;
            }
        }

        private static float ValueNoise(double x, double z, uint seed)
        {
            double fx0 = Math.Floor(x), fz0 = Math.Floor(z);
            long ix = (long)fx0, iz = (long)fz0;
            float tx = (float)(x - fx0), tz = (float)(z - fz0);
            tx = tx * tx * (3f - 2f * tx);
            tz = tz * tz * (3f - 2f * tz);
            float a = Hash(ix, iz, seed), b = Hash(ix + 1, iz, seed);
            float c = Hash(ix, iz + 1, seed), d = Hash(ix + 1, iz + 1, seed);
            float ab = a + (b - a) * tx, cd = c + (d - c) * tx;
            return ab + (cd - ab) * tz;
        }

        private static float Ridge(double x, double z, uint seed)
        {
            float n = ValueNoise(x, z, seed) * 0.65f + ValueNoise(x * 2.03, z * 2.03, seed + 7u) * 0.35f;
            float r = 1f - Math.Abs(n * 2f - 1f);
            return r * r;
        }
    }
}
