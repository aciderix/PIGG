using System;
using System.Collections.Generic;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>
    /// The Blendworks trial (v123, the player: « fait un comparatif et test in game version actuelle vs améliorée par ses
    /// techniques et outils »; WorldManager.BlendworksTrial, the « Essai Blendworks » button): stones made by Blendworks
    /// (tools/blendworks/props_bw.py: shaped by their history, talus, shore or river) laid by Blendworks' own laws, as its
    /// shore_stones command lays them (bridge/blendworks_bridge/stone_plan.py), rewritten here for the phone:
    ///  * where: in groups, never in rows nor rings, a Thomas cluster process (Neyman and Scott 1958): group centres at
    ///    random in a band, a Poisson number of stones round each at Gaussian offsets; the band of a shore runs from 0.3 m
    ///    under the water line to 2 m above it (rivers, lakes; the sea where the shore is not sand), soft at its edges;
    ///  * which size: lognormal (Krumbein 1936: normal on the phi scale), the range over four standard deviations of the log,
    ///    half of the variance between groups (a flood sorts what it carries: the stones of a group are alike);
    ///  * how worked: the share of round stones falls as exp(-height above the water / 0.8 m), plus each group's own history:
    ///    angular high on the bank, round in the water;
    ///  * how lying: on its broadest side, following the ground to 70 %, leaning up to 12 degrees, sunk by 15 to 50 % of its
    ///    height; none in another (discs of 0.85 of its size, the biggest first).
    /// The same law at the foot of the walls (fresh blocks of talus, bigger away from the wall: fall sorting, v113) and on the
    /// beaches (shells along the wrack line). Every group is drawn from a world grid: the near layer (6, stones under 35 cm,
    /// shells) and the far one (7) see the same groups and keep their own sizes, so a small stone is never inside a big one.
    /// </summary>
    public static partial class PropPlacement
    {
        // Habitats of the trial's species: big stones (layer 7), small stones and shells (layer 6)
        public const int RBwBig = 40, RBwSmall = 41, RBwShell = 42;

        // Blendworks' shore_stones defaults (commands/shore_stones.py, stone_plan.py, liquid_masks.py), but its shore_width
        // (2 m, for a lake's gentle shore) set to our banks: the terrain shader's band of earth along a river or a lake runs
        // to ~1.3 m above the water (TerrainBuilders.ShaderWetness), the grass above it; 1.5 m on a rocky sea shore
        private const float BwShoreWidth = 1.2f, BwSeaWidth = 1.5f, BwShoreDepth = 0.3f, BwEdge = 0.15f;
        private const float BwGroups = 0.03f, BwPerGroup = 8f, BwSigma = 0.5f;
        private const float BwSizeLow = 0.12f, BwSizeHigh = 0.9f, BwSorting = 0.5f;
        private const float BwWorked = 0.8f, BwHistorySd = 0.2f, BwJitter = 0.08f;
        private const float BwBurialLo = 0.15f, BwBurialHi = 0.5f;
        // the near layer's stones are those under this size (m)
        private const float BwSmall = 0.35f;
        // the world grids of the group centres (m): shores, talus, beaches
        private const double BwCellShore = 4.0, BwCellTalus = 6.0, BwCellBeach = 5.0;

        private struct BwStone
        {
            public double X, Z;
            public float H, Size, Burial, Rot, Nx, Nz;
            public int Kind;      // 0 stone, 1 shell
            public int Class;     // stones: 0 talus, 1 shore, 2 river (Blendworks' histories); shells: 0 conch, 1 fan
            public uint Id;       // (the order among equal sizes)
        }

        /// <summary>Blendworks' shore mask (liquid_masks.band, mode shore) of a point dry metres above the water line, the band
        /// width metres wide above it.</summary>
        private static float BwBand(float dry, float width)
        {
            float rising = Math.Clamp((dry + BwShoreDepth) / Math.Min(BwEdge, width * 0.25f), 0f, 1f);
            float falling = Math.Clamp((width - dry) / BwEdge, 0f, 1f);
            return rising * falling;
        }

        /// <summary>A standard normal number from two uniforms of a hash (Box-Muller).</summary>
        private static float Gauss(uint h, uint k)
        {
            float u1 = Math.Max(R(h, k), 1e-7f), u2 = R(h, k + 101u);
            return MathF.Sqrt(-2f * MathF.Log(u1)) * MathF.Cos(MathF.Tau * u2);
        }

        /// <summary>A Poisson number of mean m (Knuth), at least one: a group has a stone.</summary>
        private static int Poisson1(uint h, float m)
        {
            float l = MathF.Exp(-m), p = 1f;
            int k = 0;
            while (k < 40) { p *= R(h, 200u + (uint)k); if (p <= l) break; k++; }
            return Math.Max(1, k);
        }

        /// <summary>Blendworks' lognormal size from a standard score (stone_plan.sizes_from).</summary>
        private static float LogSize(float score, float low, float high)
        {
            float lo = MathF.Log(low), hi = MathF.Log(high);
            return MathF.Exp(Math.Clamp(0.5f * (lo + hi) + (hi - lo) / 4f * score, lo, hi));
        }

        private static void Blendworks(Ctx c)
        {
            int big = -1, small = -1, shell = -1;
            for (int s = 0; s < c.Sp.Count; s++)
            {
                if (!c.Sp[s].Prop) continue;
                if (c.Sp[s].Habitat == RBwBig) big = s;
                else if (c.Sp[s].Habitat == RBwSmall) small = s;
                else if (c.Sp[s].Habitat == RBwShell) shell = s;
            }
            if (big < 0 || small < 0) return;
            long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
            double x0 = c.X0, z0 = c.Z0, size = c.Size;
            // Heights, water and bank levels on a 4 m grid over the patch and 60 m round it (the walls above a point)
            const double g = 4.0, mg = 60.0;
            double gx0 = x0 - mg, gz0 = z0 - mg;
            int gn = (int)Math.Round((size + 2.0 * mg) / g) + 1;
            var gh = new float[gn * gn]; var gok = new bool[gn * gn]; var gbl = new float[gn * gn]; var gwl = new float[gn * gn];
            var gwet = new float[gn * gn]; var gisl = new int[gn * gn];
            for (int j = 0; j < gn; j++)
                for (int i = 0; i < gn; i++)
                {
                    int k = j * gn + i;
                    float hh = TerrainSampler.Sample(c.Field, gx0 + i * g, gz0 + j * g, true, out int dd, out var inf);
                    if (PlaceGrounds.Any) hh = PlaceGrounds.Adjust(gx0 + i * g, gz0 + j * g, hh);
                    gh[k] = hh; gok[k] = dd >= 0; gbl[k] = inf.BankLevel; gwl[k] = inf.WaterLevel; gwet[k] = inf.Wet; gisl[k] = dd;
                }
            int Cell(double x, double z)
            {
                int ix = (int)Math.Clamp((x - gx0) / g, 0, gn - 1.0001), iz = (int)Math.Clamp((z - gz0) / g, 0, gn - 1.0001);
                return iz * gn + ix;
            }
            float H(double x, double z)
            {
                double fx = Math.Clamp((x - gx0) / g, 0, gn - 1.0001), fz = Math.Clamp((z - gz0) / g, 0, gn - 1.0001);
                int ix = (int)fx, iz = (int)fz;
                float tx = (float)(fx - ix), tz = (float)(fz - iz);
                int k = iz * gn + ix;
                float a = gh[k] + (gh[k + 1] - gh[k]) * tx, b = gh[k + gn] + (gh[k + gn + 1] - gh[k + gn]) * tx;
                return a + (b - a) * tz;
            }
            // the ground's slope (tan) and gradient at a point, from the grid
            float Slope(double x, double z, out float dhx, out float dhz)
            {
                dhx = (H(x + 1.5, z) - H(x - 1.5, z)) / 3f; dhz = (H(x, z + 1.5) - H(x, z - 1.5)) / 3f;
                return MathF.Sqrt(dhx * dhx + dhz * dhz);
            }
            var stones = new List<BwStone>(256);
            double reach = 6.0;   // groups whose stones may reach the patch (3 sigma and a stone)
            int nGroups = 0, nShore = 0, nTalusGroups = 0, nTalus = 0, nShells = 0;

            // ---- the shores of rivers, lakes and the sea (shore_stones)
            {
                long i0 = (long)Math.Floor((x0 - reach) / BwCellShore), i1 = (long)Math.Floor((x0 + size + reach) / BwCellShore);
                long j0 = (long)Math.Floor((z0 - reach) / BwCellShore), j1 = (long)Math.Floor((z0 + size + reach) / BwCellShore);
                float pGroup = (float)(BwGroups * BwCellShore * BwCellShore);   // (0.48: a group in about half the cells)
                for (long j = j0; j <= j1; j++)
                    for (long i = i0; i <= i1; i++)
                    {
                        uint hg = Hash(i, j, 0xB1E5D0u);
                        if (R(hg, 1) > pGroup) continue;
                        double px = (i + R(hg, 2)) * BwCellShore, pz = (j + R(hg, 3)) * BwCellShore;
                        int k = Cell(px, pz);
                        if (!gok[k]) continue;
                        float ph = H(px, pz);
                        float wline = WaterLine(c, gbl[k], gwet[k], gisl[k], ph, Slope(px, pz, out _, out _), out float width);
                        if (float.IsNegativeInfinity(wline)) continue;
                        // (Blendworks draws the centres among the band's points: kept as the band holds them)
                        if (R(hg, 4) > BwBand(ph - wline, width)) continue;
                        nGroups++;
                        float groupScore = Gauss(hg, 5), history = BwHistorySd * Gauss(hg, 7);
                        int n = Poisson1(hg, BwPerGroup);
                        for (int q = 0; q < n; q++)
                        {
                            uint hq = hg * 2654435761u + (uint)(q + 1) * 40503u;
                            double qx = px, qz = pz;
                            if (q > 0) { qx += BwSigma * Gauss(hq, 1); qz += BwSigma * Gauss(hq, 3); }   // (the first at the centre)
                            if (qx < x0 - 1.5 || qx >= x0 + size + 1.5 || qz < z0 - 1.5 || qz >= z0 + size + 1.5) continue;
                            float qh = TerrainSampler.Sample(c.Field, qx, qz, true, out int dd, out var inf);
                            if (dd < 0) continue;
                            if (PlaceGrounds.Any) qh = PlaceGrounds.Adjust(qx, qz, qh);
                            float qslope = Slope(qx, qz, out float dhx, out float dhz);
                            if (Math.Abs(qh - H(qx, qz)) > 0.12f) qh = MeshHeight(c, qx, qz);   // (a sharp bank: on its drawn face)
                            float wl = WaterLine(c, inf.BankLevel, inf.Wet, dd, qh, qslope, out float qwidth);
                            if (float.IsNegativeInfinity(wl)) continue;
                            float dry = qh - wl;
                            if (R(hq, 5) >= BwBand(dry, qwidth)) continue;
                            if (qslope > 1.1f || Blocked(qx, qz)) continue;
                            float score = MathF.Sqrt(BwSorting) * groupScore + MathF.Sqrt(1f - BwSorting) * Gauss(hq, 7);
                            float transport = Math.Clamp(MathF.Exp(-Math.Max(dry, 0f) / BwWorked) + history + BwJitter * Gauss(hq, 9), 0f, 1f);
                            stones.Add(new BwStone
                            {
                                X = qx, Z = qz, H = qh, Size = LogSize(score, BwSizeLow, BwSizeHigh), Class = (int)MathF.Round(transport * 2f),
                                Burial = BwBurialLo + (BwBurialHi - BwBurialLo) * R(hq, 11), Rot = R(hq, 12) * MathF.Tau, Nx = -dhx, Nz = dhz, Id = hq,
                            });
                        }
                    }
            }

            nShore = stones.Count;
            // ---- the foot of the walls: blocks fallen from them, fresh (talus), the big ones rolled furthest
            {
                long i0 = (long)Math.Floor((x0 - 10.0) / BwCellTalus), i1 = (long)Math.Floor((x0 + size + 10.0) / BwCellTalus);
                long j0 = (long)Math.Floor((z0 - 10.0) / BwCellTalus), j1 = (long)Math.Floor((z0 + size + 10.0) / BwCellTalus);
                const float pGroup = 0.35f;   // (0.0097 groups a square metre of the ground near a wall)
                for (long j = j0; j <= j1; j++)
                    for (long i = i0; i <= i1; i++)
                    {
                        uint hg = Hash(i, j, 0x7A1D5u);
                        if (R(hg, 1) > pGroup) continue;
                        double px = (i + R(hg, 2)) * BwCellTalus, pz = (j + R(hg, 3)) * BwCellTalus;
                        int k = Cell(px, pz);
                        if (!gok[k]) continue;
                        float ph = H(px, pz);
                        float rel = Apron(H, px, pz, ph, out float hw);
                        if (rel > 1.1f) continue;
                        if (gwl[k] > ph - 0.4f || ph < -1.2f) continue;   // (not in the rivers and lakes: their shores have them)
                        nTalusGroups++;
                        float groupScore = Gauss(hg, 5) + 1.2f * (rel - 0.5f);   // (fall sorting: bigger away from the wall)
                        int n = Poisson1(hg, 6f);
                        float sigma = Math.Clamp(0.06f * hw, 0.8f, 2.0f);
                        for (int q = 0; q < n; q++)
                        {
                            uint hq = hg * 2654435761u + (uint)(q + 1) * 69069u;
                            double qx = px, qz = pz;
                            if (q > 0) { qx += sigma * Gauss(hq, 1); qz += sigma * Gauss(hq, 3); }
                            if (qx < x0 - 2.5 || qx >= x0 + size + 2.5 || qz < z0 - 2.5 || qz >= z0 + size + 2.5) continue;
                            float qslope = Slope(qx, qz, out float dhx, out float dhz);
                            if (qslope > 1.0f || Blocked(qx, qz)) continue;
                            float qh = TerrainSampler.Sample(c.Field, qx, qz, true, out int dd, out var inf);
                            if (dd < 0 || inf.WaterLevel > qh - 0.4f || qh < -1.2f) continue;
                            if (PlaceGrounds.Any) qh = PlaceGrounds.Adjust(qx, qz, qh);
                            if (Math.Abs(qh - H(qx, qz)) > 0.12f) qh = MeshHeight(c, qx, qz);
                            float score = MathF.Sqrt(BwSorting) * groupScore + MathF.Sqrt(1f - BwSorting) * Gauss(hq, 7);
                            stones.Add(new BwStone
                            {
                                X = qx, Z = qz, H = qh, Size = LogSize(score, 0.25f, 1.6f), Class = R(hq, 9) < 0.85f ? 0 : 1,
                                Burial = 0.1f + 0.25f * R(hq, 11), Rot = R(hq, 12) * MathF.Tau, Nx = -dhx, Nz = dhz, Id = hq,
                            });
                        }
                    }
            }

            nTalus = stones.Count - nShore;
            // ---- the beaches: shells along the wrack line, in groups (the same law)
            if (shell >= 0 && c.Layer == c.Sp[shell].Layer)
            {
                long i0 = (long)Math.Floor((x0 - reach) / BwCellBeach), i1 = (long)Math.Floor((x0 + size + reach) / BwCellBeach);
                long j0 = (long)Math.Floor((z0 - reach) / BwCellBeach), j1 = (long)Math.Floor((z0 + size + reach) / BwCellBeach);
                for (long j = j0; j <= j1; j++)
                    for (long i = i0; i <= i1; i++)
                    {
                        uint hg = Hash(i, j, 0x5E11u);
                        if (R(hg, 1) > 0.6f) continue;   // (0.024 groups a square metre of the wrack line's sand)
                        double px = (i + R(hg, 2)) * BwCellBeach, pz = (j + R(hg, 3)) * BwCellBeach;
                        int k = Cell(px, pz);
                        if (!gok[k] || !float.IsNegativeInfinity(gbl[k])) continue;   // (the sea's beaches, not a river's)
                        float sandTop = SandTop(c, gisl[k]);
                        float ph = H(px, pz);
                        if (ph < 0.45f * sandTop || ph > 1.3f * sandTop || Slope(px, pz, out _, out _) > 0.3f) continue;
                        int n = Poisson1(hg, 5f);
                        float groupScore = Gauss(hg, 5);
                        for (int q = 0; q < n; q++)
                        {
                            uint hq = hg * 2654435761u + (uint)(q + 1) * 977u;
                            double qx = px + 1.0 * Gauss(hq, 1), qz = pz + 1.0 * Gauss(hq, 3);
                            if (qx < x0 - 1 || qx >= x0 + size + 1 || qz < z0 - 1 || qz >= z0 + size + 1) continue;
                            float qslope = Slope(qx, qz, out float dhx, out float dhz);
                            float qh = TerrainSampler.Sample(c.Field, qx, qz, true, out int dd, out _);
                            if (dd < 0 || qh < 0.4f * sandTop || qh > 1.4f * sandTop || qslope > 0.3f || Blocked(qx, qz)) continue;
                            float score = MathF.Sqrt(BwSorting) * groupScore + MathF.Sqrt(1f - BwSorting) * Gauss(hq, 7);
                            stones.Add(new BwStone
                            {
                                X = qx, Z = qz, H = qh, Size = LogSize(score, 0.08f, 0.26f), Kind = 1, Class = R(hq, 9) < 0.4f ? 0 : 1,
                                Burial = 0.05f + 0.2f * R(hq, 11), Rot = R(hq, 12) * MathF.Tau, Nx = -dhx, Nz = dhz, Id = hq,
                            });
                        }
                    }
            }

            nShells = stones.Count - nShore - nTalus;
            // ---- in the water (v124, the player: « ya pas de pierres et rochers dans l'eau ? »): the blocks of the cut banks'
            // slumps and the boulders of the steep beds, walked down each river from its source (the same for every patch)
            int beforeRiver = stones.Count;
            foreach (var isl in c.Field.Islands)
            {
                var hy = isl.Hydro;
                if (hy == null) continue;
                for (int ri = 0; ri < hy.Rivers.Count; ri++) BwRiver(c, hy, hy.Rivers[ri], ri, isl.Gx * 7919 + isl.Gz, stones);
            }
            int nRiver = stones.Count - beforeRiver;
            // ---- none in another: the biggest first (stone_plan.thin_to_disks), then each to its layer, in its patch
            stones.Sort((a, b) => a.Size != b.Size ? b.Size.CompareTo(a.Size) : a.Id.CompareTo(b.Id));
            var occ = new Dictionary<long, List<(float x, float z, float r)>>();
            int before = c.Res.Count, thinned = 0;
            foreach (var st in stones)
            {
                if (Taken(occ, st.X, st.Z, st.Size)) { thinned++; continue; }
                Occupy(occ, st.X, st.Z, st.Size);
                int s = st.Kind == 1 ? shell : st.Size < BwSmall ? small : big;
                if (s < 0 || c.Sp[s].Layer != c.Layer) continue;
                int v = st.Kind == 1 ? st.Class
                      : s == big ? st.Class * 2 + (int)(st.Id >> 7 & 1)
                      : st.Class == 2 ? 2 + (int)(st.Id >> 7 & 1) : st.Class;
                Emit(c, s, Math.Min(v, c.Sp[s].Variants.Length - 1), st.X, st.Z, st.H, st.Rot, st.Size, st.Nx, st.Nz, sinkShare: st.Burial);
            }
            if (System.Environment.GetEnvironmentVariable("TD_PROPLOG") == "1" && stones.Count > 0)
                Godot.GD.Print($"[bw] patch {c.Layer} at {x0:0},{z0:0}: shores {nGroups} groups {nShore} stones, talus {nTalusGroups} groups {nTalus} stones, "
                               + $"{nShells} shells, {nRiver} in the water; {thinned} one in another; {c.Res.Count - before} laid in this layer; "
                               + $"{System.Diagnostics.Stopwatch.GetElapsedTime(t0).TotalMilliseconds:0} ms");
        }

        /// <summary>
        /// The stones in a river's water (v124): walked down the river, segment by segment from its source, so every patch
        /// sees the same ones.
        ///  * Slumps (Blendworks bank_form): where a bend cuts its outer bank (intensity over 0.5), the bank fails in slumps,
        ///    a Poisson number of 0.12 per metre, each 0.6 to 1.5 m long, their blocks resting at the toe (Thorne 1990). Theirs
        ///    are a heap of soil in the ground mesh; ours, too small for the 2 m terrain mesh, are a heap of fresh blocks at
        ///    the water's edge, partly in it.
        ///  * Boulders of the steep beds (3 % and more: step-pools and cascades, Montgomery and Buffington 1997): Blendworks
        ///    has no rule for them; its law of groups is applied (Thomas clusters, sizes lognormal and sorted by group, no
        ///    rows), their size from what the flow cannot move (Shields 1936: about 12 times the depth times the slope), each
        ///    group's first a key stone big enough to stand out of the water (the steps' key stones), the others kept only
        ///    when they stand out of it (hidden otherwise), none in the falls' curtains and pools.
        /// </summary>
        private static void BwRiver(Ctx c, IslandHydrology hy, RiverLine r, int ri, int isl, List<BwStone> stones)
        {
            if (r.Still || r.Count < 2) return;
            var bx = Box(r);
            const double m = 6.0;
            if (bx[2] < c.X0 - m || bx[0] > c.X0 + c.Size + m || bx[3] < c.Z0 - m || bx[1] > c.Z0 + c.Size + m) return;
            for (int k = 0; k + 1 < r.Count; k++)
            {
                double ax = r.X[k], az = r.Z[k], tx = r.X[k + 1] - ax, tz = r.Z[k + 1] - az;
                double len = Math.Sqrt(tx * tx + tz * tz);
                if (len < 1e-3) continue;
                // (this segment near the patch: its stones land within a width of it; the river trial widens its riffles)
                RiverForm.At(r, k, 0f, out float fw0, out _, out _, out _);
                RiverForm.At(r, k + 1, 0f, out float fw1, out _, out _, out _);
                float half = Math.Max(0.5f * Math.Max(r.Width[k] * fw0, r.Width[k + 1] * fw1), 1.6f);
                double near = half * 1.5 + 3.0;
                if (Math.Max(ax, ax + tx) < c.X0 - near || Math.Min(ax, ax + tx) > c.X0 + c.Size + near
                    || Math.Max(az, az + tz) < c.Z0 - near || Math.Min(az, az + tz) > c.Z0 + c.Size + near) continue;
                if (r.FallId != null && (r.FallId[k] >= 0 || r.FallId[k + 1] >= 0)) continue;   // (the falls' own reaches)
                tx /= len; tz /= len;
                double lx = -tz, lz = tx;                     // left of the flow
                float S = Math.Max(0f, 0.5f * (r.Slope[k] + r.Slope[k + 1]));
                float kap = 0.5f * (r.Curv[k] + r.Curv[k + 1]);
                float braid = 0.5f * (r.Braid[k] + r.Braid[k + 1]);
                float bend = Math.Clamp((10f - 1f / Math.Max(Math.Abs(kap) * 2f * half, 1e-4f)) / 8f, 0f, 1f) * (1f - braid);
                double ox = kap > 0f ? -lx : lx, oz = kap > 0f ? -lz : lz;   // toward the outer bank (turning left: the right)
                float depthC = 0.5f + half * 0.09f;
                uint hs = Hash(isl * 131 + ri, k, 0x5A0B7u);
                // the slumps of the cut bank
                if (bend > 0.5f)
                {
                    int ns = Poisson0(hs, 0.12f * (float)len);
                    for (int e = 0; e < ns; e++)
                    {
                        uint he = hs * 2654435761u + (uint)(e + 1) * 7919u;
                        double u = R(he, 1) * len;
                        float slumpLen = 0.6f + 0.9f * R(he, 2);
                        int nb = 3 + (int)(R(he, 3) * 4f);
                        float groupScore = Gauss(he, 4);
                        for (int q = 0; q < nb; q++)
                        {
                            uint hq = he * 40503u + (uint)(q + 1) * 69069u;
                            double along = u + (R(hq, 1) - 0.5) * slumpLen;
                            double across = half - 0.15 + 0.3 * Gauss(hq, 2) * 0.5;   // (at the toe, either side of the edge)
                            double qx = ax + tx * along + ox * across, qz = az + tz * along + oz * across;
                            if (!InPatch(c, qx, qz, 1.0)) continue;
                            float lvl = LevelOn(r, k, along, len);
                            float size = LogSize(MathF.Sqrt(BwSorting) * groupScore + MathF.Sqrt(1f - BwSorting) * Gauss(hq, 4), 0.15f, 0.6f);
                            AddInWater(c, stones, qx, qz, lvl, size, 0.2f + 0.2f * R(hq, 6), R(hq, 7) < 0.8f ? 0 : 1, hq);
                        }
                    }
                }
                // the boulders of the steep beds
                if (S >= 0.03f && braid < 0.3f)
                {
                    float rate = Math.Min(0.04f + 0.8f * (S - 0.03f), 0.12f);
                    int ng = Poisson0(hs ^ 0x9E3779B9u, rate * (float)len);
                    float dMax = Math.Clamp(12f * depthC * S, 0.35f, 1.8f);   // (Shields: what the flow cannot move)
                    for (int e = 0; e < ng; e++)
                    {
                        uint he = (hs ^ 0x9E3779B9u) * 2654435761u + (uint)(e + 1) * 977u;
                        double u = R(he, 1) * len;
                        double c0 = (R(he, 2) - 0.5) * 1.2 * half;
                        int nb = Poisson1(he, 4f);
                        float groupScore = Gauss(he, 3);
                        for (int q = 0; q < nb; q++)
                        {
                            uint hq = he * 40503u + (uint)(q + 1) * 2654435761u;
                            double along = u + (q == 0 ? 0.0 : 0.5 * half * Gauss(hq, 1));
                            double across = Math.Clamp(c0 + (q == 0 ? 0.0 : 0.35 * half * Gauss(hq, 3)), -0.95 * half, 0.95 * half);
                            double qx = ax + tx * along + lx * across, qz = az + tz * along + lz * across;
                            if (!InPatch(c, qx, qz, 1.5)) continue;
                            if (NearPool(hy, qx, qz)) continue;
                            float lvl = LevelOn(r, k, along, len);
                            float size = LogSize(MathF.Sqrt(BwSorting) * groupScore + MathF.Sqrt(1f - BwSorting) * Gauss(hq, 5), 0.4f * dMax, 1.6f * dMax);
                            float burial = 0.15f + 0.2f * R(hq, 6);
                            // the group's key stone (the first): one the floods could not move, standing out of the water
                            // as the steps' key stones do (Church and Zimmermann 2007): as big as the depth there asks, up to 2.4 m
                            if (q == 0)
                            {
                                float hb = TerrainSampler.Sample(c.Field, qx, qz, true, out int db, out _);
                                if (db >= 0) size = Math.Clamp(Math.Max(size, (lvl - hb + 0.12f + 0.25f * R(hq, 8)) / (0.5f * (1f - burial))), 0.4f, 2.4f);
                            }
                            AddInWater(c, stones, qx, qz, lvl, size, burial, S > 0.1f && R(hq, 7) < 0.35f ? 1 : 2, hq);
                        }
                    }
                }
                // the riffles' stone clusters (the river trial): over a riffle the bed is coarse and shallow, its biggest
                // stones break the surface, each with a few smaller ones lodged against its upstream face and beside it (stone
                // clusters, Brayshaw 1984); none across a pool (RiverForm: a riffle every 5 to 7 widths)
                if (IslandHydrology.TrialRivers && braid < 0.3f)
                {
                    uint hr = hs ^ 0x3C6EF372u;
                    // (0.03 clusters a square metre of riffle: about 5 on a riffle of a river 8 m wide, 28 on one 20 m wide)
                    int nc = Poisson0(hr, 0.03f * 2f * half * (float)len);
                    for (int e = 0; e < nc; e++)
                    {
                        uint he = hr * 2654435761u + (uint)(e + 1) * 40503u;
                        double u = R(he, 1) * len;
                        float tu = (float)(u / len);
                        RiverForm.At(r, k, tu, out float wk, out float dk, out float off, out _);
                        float rif = Math.Clamp((1f - dk) * 2.2f, 0f, 1f);   // (depth's factor 0.5 over a riffle's crest)
                        if (R(he, 2) >= rif) continue;
                        float hHere = Math.Max(0.5f * (r.Width[k] + (r.Width[k + 1] - r.Width[k]) * tu) * wk, 1.6f);
                        double c0 = (R(he, 3) * 2.0 - 1.0) * 0.85 * hHere;
                        float lvl = r.W[k] + (r.W[k + 1] - r.W[k]) * tu + off;
                        float sMax = Math.Min(0.6f + 0.12f * hHere, 1.6f);
                        int nb = 1 + Poisson0(he ^ 0x85EBCA6Bu, 2.5f);
                        for (int q = 0; q < nb; q++)
                        {
                            uint hq = he * 69069u + (uint)(q + 1) * 2654435761u;
                            double along = u - (q == 0 ? 0.0 : 0.25 + 0.9 * R(hq, 1));
                            double across = c0 + (q == 0 ? 0.0 : 0.45 * Gauss(hq, 2));
                            if (Math.Abs(across) > 0.95 * hHere) continue;
                            double qx = ax + tx * along + lx * across, qz = az + tz * along + lz * across;
                            if (!InPatch(c, qx, qz, 1.0)) continue;
                            if (NearPool(hy, qx, qz)) continue;
                            float burial = 0.2f + 0.2f * R(hq, 6);
                            float size = q == 0 ? LogSize(Gauss(hq, 4), 0.35f, sMax) : LogSize(Gauss(hq, 4), 0.15f, 0.5f * sMax);
                            if (q == 0)   // (the obstacle: as big as the depth there asks to break the surface)
                            {
                                float hb = TerrainSampler.Sample(c.Field, qx, qz, true, out int db, out _);
                                // (its top 12 to 37 cm out of the water: just breaking the surface, a big one read as a flat slab)
                                if (db >= 0) size = Math.Clamp(Math.Max(size, (lvl - hb + 0.12f + 0.25f * R(hq, 8)) / (0.5f * (1f - burial))), 0.3f, sMax);
                            }
                            AddInWater(c, stones, qx, qz, lvl, size, burial, 2, hq);
                        }
                    }
                }
            }
        }

        /// <summary>The water's level at <paramref name="along"/> metres down segment k (of length len), with the river
        /// trial's form (RiverForm: a little lower across a pool), as the bed is carved and the ribbon drawn.</summary>
        private static float LevelOn(RiverLine r, int k, double along, double len)
        {
            float t = (float)Math.Clamp(along / len, 0.0, 1.0);
            RiverForm.At(r, k, t, out _, out _, out float off, out _);
            return r.W[k] + (r.W[k + 1] - r.W[k]) * t + off;
        }

        /// <summary>
        /// The ground as the terrain's finest mesh draws it (2 m cells, straight between their corners). On a sharp bank the
        /// exact height stood a stone in the air in front of the drawn face, or sank it into it (v125, the player's « pierre
        /// volante »): the stones sit where the eye sees the ground.
        /// </summary>
        private static float MeshHeight(Ctx c, double x, double z)
        {
            const double m = 2.0;
            double fx = Math.Floor(x / m) * m, fz = Math.Floor(z / m) * m;
            float tx = (float)((x - fx) / m), tz = (float)((z - fz) / m);
            float At(double sx, double sz)
            {
                float hh = TerrainSampler.Sample(c.Field, sx, sz, true, out _);
                return PlaceGrounds.Any ? PlaceGrounds.Adjust(sx, sz, hh) : hh;
            }
            float h00 = At(fx, fz), h10 = At(fx + m, fz), h01 = At(fx, fz + m), h11 = At(fx + m, fz + m);
            float a = h00 + (h10 - h00) * tx, b = h01 + (h11 - h01) * tx;
            return a + (b - a) * tz;
        }

        private static bool InPatch(Ctx c, double x, double z, double margin) =>
            x >= c.X0 - margin && x < c.X0 + c.Size + margin && z >= c.Z0 - margin && z < c.Z0 + c.Size + margin;

        /// <summary>Within a waterfall's curtain or plunge pool (none there: the v117 ring of blocks round the pools).</summary>
        private static bool NearPool(IslandHydrology hy, double x, double z)
        {
            foreach (var f in hy.Falls)
            {
                double r = f.PoolR + 3.0, dx = x - f.PoolX, dz = z - f.PoolZ;
                if (dx * dx + dz * dz < r * r) return true;
                double lx = x - f.LipX, lz = z - f.LipZ;
                if (lx * lx + lz * lz < (f.Width * 0.5 + 3.0) * (f.Width * 0.5 + 3.0)) return true;
            }
            return false;
        }

        /// <summary>A stone of the river at (x, z) on the bed there, kept only if it stands out of the water (about half its
        /// size tall, sunk by burial): a stone under the water is not seen. (The river trial's water is clear in the
        /// shallows: a stone whose top is within 30 cm of the surface is seen through it.)</summary>
        private static void AddInWater(Ctx c, List<BwStone> stones, double x, double z, float lvl, float size, float burial, int cls, uint id)
        {
            if (Blocked(x, z)) return;
            TerrainSampler.Sample(c.Field, x, z, true, out int dd, out _);
            if (dd < 0) return;
            float h = MeshHeight(c, x, z);
            if (h + 0.5f * size * (1f - burial) < lvl + (IslandHydrology.TrialRivers ? -0.3f : 0.06f)) return;
            stones.Add(new BwStone { X = x, Z = z, H = h, Size = size, Burial = burial, Rot = R(id, 9) * MathF.Tau, Class = cls, Id = id });
        }

        /// <summary>A Poisson number of mean m (Knuth; 0 allowed).</summary>
        private static int Poisson0(uint h, float m)
        {
            if (m <= 0f) return 0;
            float l = MathF.Exp(-Math.Min(m, 30f)), p = 1f;
            int k = 0;
            while (k < 60) { p *= R(h, 300u + (uint)k); if (p <= l) break; k++; }
            return k;
        }

        /// <summary>The level of the water a shore point belongs to and its band's width: its river's or lake's where their
        /// banks are (wet: the shader's earth), else the sea's (0) on a rocky shore, else none (-inf): a sandy beach takes
        /// shells, not stones.</summary>
        private static float WaterLine(Ctx c, float bankLevel, float wet, int island, float h, float slope, out float width)
        {
            width = BwShoreWidth;
            if (!float.IsNegativeInfinity(bankLevel)) return wet >= 0.5f || h < bankLevel ? bankLevel : float.NegativeInfinity;
            width = BwSeaWidth;
            if (h > BwSeaWidth + 0.5f || h < -BwShoreDepth - 0.5f) return float.NegativeInfinity;
            bool sand = slope < 0.3f && h < 1.4f * SandTop(c, island);
            return sand ? float.NegativeInfinity : 0f;
        }

        private static float SandTop(Ctx c, int island)
        {
            if (island < 0 || island >= c.Field.Islands.Length) return 0.6f;
            var surf = c.Field.Islands[island].Surface;
            return surf.stepHeight * surf.beachScale;
        }

        /// <summary>Where a point lies on the apron of fallen blocks under a wall (the v113 rule, docs/recherches/decors_naturels.md):
        /// its distance from the wall's foot over the apron's length (0.4 of the wall's height, 4 to 25 m), 99 when no wall
        /// of 5 m or more stands above it within 56 m; hw its height.</summary>
        private static float Apron(Func<double, double, float> H, double x, double z, float h, out float hw)
        {
            hw = 0f;
            double lgx = (H(x + 6, z) - H(x - 6, z)) / 12.0, lgz = (H(x, z + 6) - H(x, z - 6)) / 12.0;
            double lgl = Math.Sqrt(lgx * lgx + lgz * lgz);
            if (lgl < 0.05) return 99f;
            double ux = lgx / lgl, uz = lgz / lgl;
            float slope = (float)Math.Sqrt(Math.Pow((H(x + 1.5, z) - H(x - 1.5, z)) / 3.0, 2) + Math.Pow((H(x, z + 1.5) - H(x, z - 1.5)) / 3.0, 2));
            if (slope > 1.0f) return 99f;
            float pd = 0f, ph = h;
            for (int q = 0; q < WallSteps.Length; q++)
            {
                float d = WallSteps[q], hd = H(x + ux * d, z + uz * d);
                if ((hd - ph) / (d - pd) > 1.0f)
                {
                    float top = hd, dt = d;
                    for (int q2 = q + 1; q2 < WallSteps.Length; q2++)
                    {
                        float d2 = WallSteps[q2], h2 = H(x + ux * d2, z + uz * d2);
                        if ((h2 - top) / (d2 - dt) < 0.7f) break;
                        top = h2; dt = d2;
                    }
                    hw = top - ph;
                    if (hw < 5f) return 99f;
                    return pd / Math.Clamp(0.4f * hw, 4f, 25f);
                }
                pd = d; ph = hd;
            }
            return 99f;
        }
    }
}
