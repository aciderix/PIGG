using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Sea cliffs carved into the coast (experiment "cliffs", TD_GEN=cliffs; see docs/recherches/falaises.md). The sea
    /// eats the land back and the cliff is where the retreat cuts into the relief: the terrain is only ever lowered,
    /// never raised, so a cliff is as high as the ground it cuts through. How far the coast retreats is worked out
    /// once per island on its hydrology grid: exposure to the swell (open sea in each direction, weighted by the
    /// wave climate), how open the coast is (headlands take the waves, bays keep their beaches), a reef where a wide
    /// shallow shelf lies offshore (it breaks the waves), no cliff at the river mouths (beaches, estuaries). The wall
    /// itself is shaped per sample: a cliff line wandering at every scale (headlands, coves, buttresses and gullies),
    /// near-vertical risers and ledges (the lava flows), a rounded top, a rocky bench at its foot or deep water
    /// where the cliff plunges, scree aprons where the rock is weak, and stacks where knots of hard rock were left
    /// standing in front of the cliff.
    /// </summary>
    public static class CoastCliffs
    {
        /// <summary>The coast's retreat on an island's hydrology grid.</summary>
        public sealed class Field
        {
            public int N;
            public double X0, Z0, Cell;
            public float[] D;        // signed distance to the coast (m): inland > 0
            public float[] R;        // retreat (m), carried inland from the coast
            public float[] Plunge;   // 0: a bench at the foot of the cliff; 1: deep water right below it
            public float[] Expo, Open, Reef, Mouth, Rise;   // the coastal cells' analysis (for maps and stats)
            public bool[] Coast;
            public readonly List<Bowl> Bowls = new();   // round coves hollowed out behind the cliffs
            public bool OnRelief;    // trial "squelette": the island's own shoreface, see ApplyCoast
            public string Stats = "";

            /// <summary>Bilinear lookup (cell centres); false outside the grid.</summary>
            public bool Sample(double x, double z, out float d, out float r, out float plunge)
            {
                d = r = plunge = 0f;
                double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
                if (fx < 0 || fz < 0 || fx >= N - 1 || fz >= N - 1) return false;
                int i = (int)fx, j = (int)fz;
                float tx = (float)(fx - i), tz = (float)(fz - j);
                int c = j * N + i;
                float Bl(float[] a) => (a[c] * (1 - tx) + a[c + 1] * tx) * (1 - tz) + (a[c + N] * (1 - tx) + a[c + N + 1] * tx) * tz;
                d = Bl(D); r = Bl(R); plunge = Bl(Plunge);
                return true;
            }
        }

        /// <summary>
        /// A round cove hollowed out behind a cliffed coast (as at Lulworth Cove, or the calanques): the sea broke
        /// through the hard rock of the coast at a weak point and emptied the softer rock behind it in a bowl, walls
        /// all round it but a narrow entrance. Its floor is shallow (a few houses on stilts would fit) or deep (boats
        /// come in), every other one.
        /// </summary>
        public sealed class Bowl
        {
            public double X, Z;            // centre
            public float Radius;           // centre to the foot of its walls (m)
            public double SeaX, SeaZ;      // unit vector from the centre out through the entrance
            public float ChannelLength;    // centre to the outer end of the entrance (m)
            public float ChannelHalf;      // half width of the entrance (m)
            public float EdgeDepth, Floor; // water depth at the foot of the walls, in the middle (m)
            public float Rim;              // lowest ground round it (m): the walls' height
            public bool Deep;
            public (float ox, float oz, float r)[] Lobes;   // the cove as a union of lobes: offsets from the centre, radii
            public float Extent;           // centre to the farthest foot of its walls (m)
            public double MouthX => X + SeaX * ChannelLength;
            public double MouthZ => Z + SeaZ * ChannelLength;
            public override string ToString() => $"round cove at {X:0},{Z:0}: radius {Radius:0} m, walls {Rim:0} m, entrance {ChannelHalf * 2f:0} m wide, {(Deep ? "deep" : "shallow")} ({Floor:0.0} m)";
        }

        private static readonly ConditionalWeakTable<IslandHydrology, Lazy<Field>> Fields = new();

        public static Field Get(IslandHydrology hy)
        {
            if (hy == null || !hy.HasFeatures || hy.Height == null) return null;
            return Fields.GetValue(hy, h => new Lazy<Field>(() => Build(h))).Value;
        }

        // The wave climate: the main swell comes from the east-north-east (the trades), a long swell from the
        // south-south-west (the far southern storms), a little wind sea from everywhere.
        private const float MainX = 0.93f, MainZ = 0.37f, SouthX = -0.35f, SouthZ = -0.94f;
        private const float RetreatMax = 210f;

        private static Field Build(IslandHydrology hy)
        {
            var watch = System.Diagnostics.Stopwatch.StartNew();
            int n = hy.N;
            float cell = (float)hy.Cell;
            var H = hy.Height;
            var lake = hy.Lake;
            bool Sea(int c) => H[c] <= 0f && (lake == null || lake[c] == 0);
            var f = new Field { N = n, X0 = hy.X0, Z0 = hy.Z0, Cell = hy.Cell, D = new float[n * n], R = new float[n * n], Plunge = new float[n * n],
                                Expo = new float[n * n], Open = new float[n * n], Reef = new float[n * n], Mouth = new float[n * n], Rise = new float[n * n], Coast = new bool[n * n] };
            var toSea = Chamfer(n, cell, Sea, out _);
            var toLand = Chamfer(n, cell, c => !Sea(c), out _);
            var toDeep = Chamfer(n, cell, c => H[c] < -25f && (lake == null || lake[c] == 0), out _);
            for (int c = 0; c < n * n; c++) f.D[c] = Sea(c) ? -(toLand[c] - cell * 0.5f) : toSea[c] - cell * 0.5f;
            // River mouths (beaches, estuaries).
            var mouths = new List<(double x, double z)>();
            foreach (var r in hy.Rivers)
            {
                if (!r.ToSea || r.Still || r.Count < 2) continue;
                mouths.Add((r.X[r.Count - 1], r.Z[r.Count - 1]));
            }
            // ---- the coastal cells: exposure, openness, reef, mouths, and the retreat they lead to
            const int K = 16;
            var weight = new float[K];
            var dirX = new float[K]; var dirZ = new float[K];
            float wsum = 0f;
            for (int k = 0; k < K; k++)
            {
                float a = k * MathF.PI * 2f / K;
                dirX[k] = MathF.Cos(a); dirZ[k] = MathF.Sin(a);
                float m = Math.Max(0f, dirX[k] * MainX + dirZ[k] * MainZ), s = Math.Max(0f, dirX[k] * SouthX + dirZ[k] * SouthZ);
                weight[k] = 0.12f + m * m + 0.6f * s * s;
                wsum += weight[k];
            }
            var r0 = new float[n * n];
            // (trial "squelette": the relief comes with its own wave-cut cliffs, calibrated on the real islands, and its
            // river grid lies on its 60 m cells; see below)
            bool onRelief = TerrainSampler.GetCellIsland(hy.Gx, hy.Gz)?.Relief != null;
            f.OnRelief = onRelief;
            var geo = GenExperiments.Geo ? Geology.Get(hy) : null;
            float geoBand(double gx, double gz) { geo.Sample(gx, gz, out float band, out _, out _); return band; }
            int coastCells = 0, cliffCells = 0, reefCells = 0;
            for (int j = 1; j < n - 1; j++)
                for (int i = 1; i < n - 1; i++)
                {
                    int c = j * n + i;
                    if (Sea(c) || toSea[c] > cell * 1.6f) continue;
                    f.Coast[c] = true;
                    coastCells++;
                    float e = 0f; int open = 0;
                    for (int k = 0; k < K; k++)
                    {
                        float fetch = 0f;
                        bool left = false;
                        for (float t = 1.5f; ; t += 1.5f)
                        {
                            int ci = (int)MathF.Round(i + dirX[k] * t), cj = (int)MathF.Round(j + dirZ[k] * t);
                            if (ci < 0 || cj < 0 || ci >= n || cj >= n || t * cell > 14000f) { fetch = 14000f; break; }
                            int cc = cj * n + ci;
                            if (Sea(cc)) { left = true; continue; }
                            if (left || t > 3f) { fetch = left ? t * cell : 0f; break; }
                        }
                        e += weight[k] * MathF.Sqrt(Math.Min(fetch, 12000f) / 12000f);
                        if (fetch > 1500f) open++;
                    }
                    e /= wsum;
                    float o = open / (float)K;
                    float shelf = toDeep[c];
                    float reef = SmoothStep(300f, 900f, shelf);
                    double cx = f.X0 + (i + 0.5) * cell, cz = f.Z0 + (j + 0.5) * cell, md = double.MaxValue;
                    foreach (var (mx, mz) in mouths) md = Math.Min(md, (mx - cx) * (mx - cx) + (mz - cz) * (mz - cz));
                    float mouth = 1f - SmoothStep(220f, 520f, (float)Math.Sqrt(md));
                    // How the land rises behind the shore (a low coast keeps its beach and dunes: no cliff to cut), and
                    // how thick the land is (an islet is not cut away).
                    float rise = 0f, inland = 0f;
                    int rr6 = (int)MathF.Ceiling(650f / cell);
                    for (int dj = -rr6; dj <= rr6; dj++)
                        for (int di = -rr6; di <= rr6; di++)
                        {
                            int ii = i + di, jj = j + dj;
                            if (ii < 0 || jj < 0 || ii >= n || jj >= n || di * di + dj * dj > rr6 * rr6) continue;
                            int cc = jj * n + ii;
                            if (Sea(cc)) continue;
                            inland = Math.Max(inland, toSea[cc]);
                            if (Math.Abs(di) <= 2 && Math.Abs(dj) <= 2) rise = Math.Max(rise, H[cc]);
                        }
                    f.Expo[c] = e; f.Open[c] = o; f.Reef[c] = reef; f.Mouth[c] = mouth; f.Rise[c] = rise;
                    float rr = RetreatMax * MathF.Pow(e, 1.2f) * (0.2f + 0.8f * o * o) * (1f - 0.9f * reef) * (1f - mouth) * SmoothStep(5f, 22f, rise);
                    // The most exposed headlands (the swell all along the horizon, no reef) have retreated much further:
                    // the sea has cut tall cliffs into the high ground behind them (Na Pali, north Molokai).
                    rr *= 1f + 1.6f * SmoothStep(0.55f, 0.8f, e) * SmoothStep(0.35f, 0.6f, o);
                    // (experiment "geo": the soft lava flows fall back into bays, the hard ones stand out in headlands)
                    if (geo != null) rr *= 0.8f + 0.4f * geoBand(cx, cz);
                    if (onRelief) rr *= 0.6f;   // (its 100 m cliffs went from 43 to 51 % of the coast with the full retreat)
                    rr = Math.Min(rr, 0.4f * inland);
                    r0[c] = rr;
                    f.Plunge[c] = 1f - SmoothStep(70f, 260f, shelf);
                    if (rr > 25f) cliffCells++;
                    if (reef > 0.5f) reefCells++;
                }
            // Smoothed along the coast (each coastal cell with its coastal neighbours), then carried inland from the
            // nearest coastal cell.
            for (int it = 0; it < 3; it++)
            {
                var tmp = (float[])r0.Clone();
                for (int j = 1; j < n - 1; j++)
                    for (int i = 1; i < n - 1; i++)
                    {
                        int c = j * n + i;
                        if (!f.Coast[c]) continue;
                        float s = 0f; int cnt = 0;
                        for (int dj = -1; dj <= 1; dj++)
                            for (int di = -1; di <= 1; di++)
                            {
                                int cc = c + dj * n + di;
                                if (f.Coast[cc]) { s += tmp[cc]; cnt++; }
                            }
                        r0[c] = s / cnt;
                    }
            }
            Chamfer(n, cell, c => f.Coast[c], out int[] src);
            for (int c = 0; c < n * n; c++)
            {
                int s = src[c];
                if (s < 0) continue;
                f.R[c] = r0[s];
                if (!f.Coast[c]) f.Plunge[c] = f.Plunge[s];
            }
            // The retreat carried inland from the nearest coastal cell is constant over each one's patch: where two
            // neighbours' retreats differ, the cliff line jumped across the patches' border, a step at right angles on
            // the bench in front of it that the surf followed (trial "squelette", the player's cove at 4967, -30104,
            // v133). Smoothed there over about 2 cells.
            if (onRelief)
            {
                var tmp = new float[n * n];
                for (int pass = 0; pass < 3; pass++)
                {
                    for (int j = 0; j < n; j++)
                        for (int i = 0; i < n; i++)
                        {
                            int c = j * n + i;
                            float a0 = f.R[j * n + Math.Max(i - 1, 0)], a2 = f.R[j * n + Math.Min(i + 1, n - 1)];
                            tmp[c] = 0.25f * a0 + 0.5f * f.R[c] + 0.25f * a2;
                        }
                    for (int j = 0; j < n; j++)
                        for (int i = 0; i < n; i++)
                        {
                            int c = j * n + i;
                            float a0 = tmp[Math.Max(j - 1, 0) * n + i], a2 = tmp[Math.Min(j + 1, n - 1) * n + i];
                            f.R[c] = 0.25f * a0 + 0.5f * tmp[c] + 0.25f * a2;
                        }
                }
            }
            // ---- round coves (see Bowl): behind a retreating coast where the land is high and broad all round, away
            // from the river mouths and the lakes, a few per island, far apart.
            float Hs(double x, double z)
            {
                double fx = (x - f.X0) / cell - 0.5, fz = (z - f.Z0) / cell - 0.5;
                if (fx < 0 || fz < 0 || fx >= n - 1 || fz >= n - 1) return -100f;
                int i0 = (int)fx, j0 = (int)fz, c0 = j0 * n + i0;
                float tx = (float)(fx - i0), tz = (float)(fz - j0);
                if (lake != null && (lake[c0] != 0 || lake[c0 + 1] != 0 || lake[c0 + n] != 0 || lake[c0 + n + 1] != 0)) return -100f;
                return (H[c0] * (1 - tx) + H[c0 + 1] * tx) * (1 - tz) + (H[c0 + n] * (1 - tx) + H[c0 + n + 1] * tx) * tz;
            }
            var bowlCand = new List<(float score, Bowl b)>();
            for (int j = 2; j < n - 2; j++)
                for (int i = 2; i < n - 2; i++)
                {
                    int c = j * n + i;
                    if (!f.Coast[c] || r0[c] < 30f || f.Mouth[c] > 0.02f) continue;
                    float ix = f.D[c + 1] - f.D[c - 1], iz = f.D[c + n] - f.D[c - n], il = MathF.Sqrt(ix * ix + iz * iz);
                    if (il < 1e-3f) continue;
                    ix /= il; iz /= il;
                    uint hs = Hash((uint)i, (uint)j);
                    float rad = 80f + 45f * ((hs & 1023u) / 1023f);
                    float wallThick = 40f + 20f * (((hs >> 10) & 1023u) / 1023f);
                    double cx0 = f.X0 + (i + 0.5) * cell, cz0 = f.Z0 + (j + 0.5) * cell;
                    float inward = r0[c] + wallThick + rad;
                    double bx = cx0 + ix * inward, bz = cz0 + iz * inward;
                    float hc = Hs(bx, bz), far = Hs(bx + ix * (rad + 160f), bz + iz * (rad + 160f));
                    if (hc < 15f || far < 22f) continue;
                    float ring = float.MaxValue;
                    for (int k = 0; k < 16 && ring >= 22f; k++)
                    {
                        double a = k * Math.PI / 8;
                        ring = Math.Min(ring, Hs(bx + Math.Cos(a) * (rad + 45f), bz + Math.Sin(a) * (rad + 45f)));
                    }
                    if (ring < 22f) continue;
                    // ... and not at the foot of a mountainside: behind the cove the land rises gently (no more than ~0.35
                    // over the next 250 m, as round Lulworth): under a steep hillside the cove's back wall had to climb a
                    // hundred metres or more, a ring of cliff round it (v70)
                    float behind = 0f;
                    for (int k = -2; k <= 2; k++)
                    {
                        double a = Math.Atan2(iz, ix) + k * 0.35;
                        behind = Math.Max(behind, Hs(bx + Math.Cos(a) * (rad + 300f), bz + Math.Sin(a) * (rad + 300f)));
                    }
                    if (behind - ring > 90f) continue;
                    // no river mouth or river near it
                    bool wet = false;
                    foreach (var (mx, mz) in mouths) if ((mx - bx) * (mx - bx) + (mz - bz) * (mz - bz) < (rad + 300f) * (rad + 300f)) { wet = true; break; }
                    if (wet) continue;
                    // The entrance runs on until the sea bed is well down (the grid's own shore is a cell or two off the
                    // real one: a fixed length stopped short of the sea and left a strip of land across it, cut into
                    // spires at its ends, v69).
                    float chan = inward;
                    // (to just past the shore: run on to where the grid's sea bed is 8 m down, it cut a straight trench across
                    // the shallows in front of the cove)
                    for (float t = inward; t < inward + 600f; t += 8f) { chan = t; if (Hs(bx - ix * t, bz - iz * t) < -1.5f) break; }
                    var b = new Bowl
                    {
                        X = bx, Z = bz, Radius = rad, SeaX = -ix, SeaZ = -iz, ChannelLength = chan + 30f,
                        ChannelHalf = 13f + 9f * (((hs >> 20) & 1023u) / 1023f), Rim = ring,
                    };
                    // Not a circle: the soft rock was emptied unevenly, wider at the back (as at Lulworth), in two or
                    // three lobes run together.
                    uint h2 = Hash(hs, 0x5bd1e995u), h3 = Hash(h2, 0x27d4eb2fu);
                    float F(uint v, int sh) => ((v >> sh) & 255u) / 255f;
                    float side = (h2 & 1u) == 0 ? 1f : -1f;
                    float latX = iz, latZ = -ix;   // across the cove (perpendicular to the way out)
                    var lobes = new List<(float, float, float)> { (0f, 0f, rad) };
                    {
                        float lat = side * rad * (0.45f + 0.25f * F(h2, 1)), back = rad * (0.1f + 0.3f * F(h2, 9));
                        lobes.Add((latX * lat + ix * back, latZ * lat + iz * back, rad * (0.5f + 0.25f * F(h2, 17))));
                    }
                    if (F(h3, 0) < 0.65f)
                    {
                        float lat = -side * rad * (0.3f + 0.3f * F(h3, 8)), back = rad * (0.35f + 0.25f * F(h3, 16));
                        lobes.Add((latX * lat + ix * back, latZ * lat + iz * back, rad * (0.45f + 0.2f * F(h3, 24))));
                    }
                    b.Lobes = lobes.ToArray();
                    foreach (var (ox, oz, r) in b.Lobes) b.Extent = Math.Max(b.Extent, MathF.Sqrt(ox * ox + oz * oz) + r);
                    b.Extent *= 1.12f;
                    bowlCand.Add((Math.Min(ring, 75f) + 12f * ((hs >> 5 & 255u) / 255f), b));
                }
            bowlCand.Sort((a, b) => b.score.CompareTo(a.score));
            foreach (var (_, b) in bowlCand)
            {
                if (f.Bowls.Count >= 5 || !GenExperiments.Bowls) break;
                bool near = false;
                foreach (var o in f.Bowls) if ((o.X - b.X) * (o.X - b.X) + (o.Z - b.Z) * (o.Z - b.Z) < 3000.0 * 3000.0) { near = true; break; }
                if (near) continue;
                b.Deep = f.Bowls.Count % 2 == 0;
                b.EdgeDepth = b.Deep ? 2.5f : 0.5f;
                b.Floor = b.Deep ? 8.5f : 2.6f;
                f.Bowls.Add(b);
            }
            f.Stats = $"{coastCells} coastal cells, {cliffCells} with a cliff (retreat > 25 m, {100f * cliffCells / Math.Max(1, coastCells):0}%), {reefCells} behind a reef, {mouths.Count} river mouths, {f.Bowls.Count} round coves, worked out in {watch.ElapsedMilliseconds} ms";
            return f;
        }

        /// <summary>Two-pass chamfer distance (m) from the cells the predicate picks, with the nearest of them.</summary>
        private static float[] Chamfer(int n, float cell, Func<int, bool> seed, out int[] src)
        {
            var d = new float[n * n];
            src = new int[n * n];
            for (int c = 0; c < n * n; c++) { bool s = seed(c); d[c] = s ? 0f : 1e9f; src[c] = s ? c : -1; }
            float a = cell, b = cell * 1.41421f;
            void Relax(int c, int o, float w, float[] dd, int[] ss)
            {
                if (dd[o] + w < dd[c]) { dd[c] = dd[o] + w; ss[c] = ss[o]; }
            }
            var sr = src;
            for (int j = 0; j < n; j++)
                for (int i = 0; i < n; i++)
                {
                    int c = j * n + i;
                    if (i > 0) Relax(c, c - 1, a, d, sr);
                    if (j > 0) Relax(c, c - n, a, d, sr);
                    if (i > 0 && j > 0) Relax(c, c - n - 1, b, d, sr);
                    if (i < n - 1 && j > 0) Relax(c, c - n + 1, b, d, sr);
                }
            for (int j = n - 1; j >= 0; j--)
                for (int i = n - 1; i >= 0; i--)
                {
                    int c = j * n + i;
                    if (i < n - 1) Relax(c, c + 1, a, d, sr);
                    if (j < n - 1) Relax(c, c + n, a, d, sr);
                    if (i < n - 1 && j < n - 1) Relax(c, c + n + 1, b, d, sr);
                    if (i > 0 && j < n - 1) Relax(c, c + n - 1, b, d, sr);
                }
            return d;
        }

        /// <summary>
        /// The ground at a point once the sea has cut the coast back: unchanged far from a retreating coast; on the
        /// strip the sea took, a rocky bench at the waterline (or deep water below a plunging cliff), descending
        /// seaward; at the cliff line, the wall; behind it, the ground as it was.
        /// <paramref name="wallTop"/>: the height of the top of the sheer wall around this point (0 = no wall), a smooth
        /// field the terrain shader cuts the rock band with (see terrain_body.gdshaderinc).
        /// </summary>
        public static float Apply(IslandHydrology hy, double x, double z, float h, out float rubble, out float wallZone, out float wallTop)
            => Apply(hy, x, z, h, h, out rubble, out wallZone, out wallTop);

        /// <summary><paramref name="hSmooth"/>: the same ground without its fine relief (the scree and the cobbles at the
        /// cliffs' foot are laid out on it, see ApplyCoast).</summary>
        public static float Apply(IslandHydrology hy, double x, double z, float h, float hSmooth, out float rubble, out float wallZone, out float wallTop)
        {
            float cut = ApplyCoast(hy, x, z, h, hSmooth, out rubble, out wallZone, out wallTop);
            if (h < -12f || h > 1200f) return cut;
            var f = Get(hy);
            if (f == null || f.Bowls.Count == 0) return cut;
            float hill = hy.GridGradient(x, z, out float hgx, out float hgz) ? MathF.Sqrt(hgx * hgx + hgz * hgz) : 0.3f;   // the hillside's slope
            foreach (var b in f.Bowls)
            {
                float bc = BowlCut(b, x, z, h, hill, out float br, out float bzone, out float btop);
                if (bc >= h) continue;
                cut = Math.Min(cut, bc);
                rubble = Math.Max(rubble, br);
                wallZone = Math.Max(wallZone, bzone);
                wallTop = Math.Max(wallTop, btop);
            }
            return cut;
        }

        /// <summary>
        /// The ground in and round a round cove (see <see cref="Bowl"/>): its floor under water, deeper toward the
        /// middle; sheer walls in bands all round (72 to 78 degrees), their rim wandering (buttresses, recesses), the
        /// top rounded into the ground behind; the entrance a narrow channel through the outer cliff. Only lowers.
        /// </summary>
        private static float BowlCut(Bowl b, double x, double z, float h, float hill, out float rubble, out float zone, out float top)
        {
            rubble = 0f; zone = 0f; top = 0f;
            double dx = x - b.X, dz = z - b.Z;
            double along = dx * b.SeaX + dz * b.SeaZ, across = -dx * b.SeaZ + dz * b.SeaX;
            double d = Math.Sqrt(dx * dx + dz * dz);
            // (far enough out for the slope over the walls to meet the hillside the cove is cut into: stopped at 95 to
            // 120 m, it left a step there, a long crease with a clean top on the map, v69)
            if (d > b.Extent + 620 && !(along > 0 && along < b.ChannelLength + 20 && Math.Abs(across) < b.ChannelHalf + 620)) return h;
            // The outline: the lobes run together, measured from a warped point (no circle, no straight line), the rim
            // wandering at three scales (bays and spurs, buttresses, blocks fallen out).
            double wx = x + (Noise(x, z, 110.0, 891u) - 0.5) * 46.0, wz = z + (Noise(x, z, 110.0, 893u) - 0.5) * 46.0;
            float ub = 1e6f;
            foreach (var (ox, oz, r) in b.Lobes)
            {
                double lx = wx - (b.X + ox), lz = wz - (b.Z + oz);
                ub = SmoothMin(ub, (float)Math.Sqrt(lx * lx + lz * lz) - r, 30f);
            }
            // (nothing finer than ~40 m along the rim: the terrain mesh has a vertex every 4 to 8 m a little way off,
            // and finer wiggles of a wall turned into teeth and spikes, v69)
            ub -= b.Radius * 0.28f * (Noise(x, z, 70.0, 881u) - 0.5f);
            ub += (Noise(x, z, 41.0, 883u) - 0.5f) * 10f * TerrainSampler.LodKeep(30f);
            // The entrance: a gap through the outer cliff, bending, wider and narrower along its way.
            float uc = 1e6f;
            if (along > 0 && along < b.ChannelLength)
            {
                // wider toward the sea: the entrance opens out between rounded headlands
                float half = b.ChannelHalf * (0.65f + 0.7f * Noise(x, z, 45.0, 885u)) * (1f + 1.6f * SmoothStep(b.ChannelLength - 90f, b.ChannelLength, (float)along));
                uc = (float)Math.Abs(across + (Noise(x, z, 80.0, 887u) - 0.5) * 30.0) - half;
                uc = Math.Max(uc, (float)(along - b.ChannelLength));
            }
            // The entrance opens into the cove without a sharp corner, and no thin blade of rock is left between them
            // (a union smooth over 40 m eats any sliver up to ~20 m thick where the two cuts nearly meet).
            float u = SmoothMin(ub, uc, 40f);
            if (u > 600f) return h;
            // The rock: hard in some stretches (sheer walls, bands of the lava flows), soft in others (steep slopes that
            // plants hold, gullies, scree at the foot); harder toward the entrance, softer at the back (Lulworth again).
            // All read at the foot of the wall below the point (along the line from the cove's centre), the same all the
            // way up the profile: read at the point itself, the hardness changed going up the slope and the ground
            // stepped up where the rock turned hard, a long scarp standing back from the water with a clean top (the
            // player's view from above, mapped, v69). The rock changes along the rim, not up the wall.
            double rdx = d > 1.0 ? dx / d : 0.0, rdz = d > 1.0 ? dz / d : 0.0;
            double px = x - rdx * u, pz = z - rdz * u;
            double alongF = (px - b.X) * b.SeaX + (pz - b.Z) * b.SeaZ;
            float toSea = (float)Math.Clamp(alongF / Math.Max(1.0, b.Extent), -1.0, 1.0);
            float hard = Math.Clamp(0.75f * SmoothStep(0.25f, 0.75f, Noise(px, pz, 130.0, 897u)) + 0.35f * (0.5f + 0.5f * toSea) - 0.05f, 0f, 1f);
            // The wall's profile: sheer on hard rock (with spurs: steeper and gentler along the rim) for half to most
            // of its height, then a rounded shoulder at 33 to 47 degrees that plants hold (no clean cut at the top, v69);
            // on soft rock a low wall under a steep slope.
            float k = Lerp(0.9f, 3.0f + 1.8f * Noise(px, pz, 95.0, 889u), hard) * (0.8f + 0.4f * Noise(px, pz, 60.0, 909u));
            // Where the old ground is low (a beach, a dune, the shore the entrance cuts through), there is no rock face
            // to stand: a slope of sand and shingle, 10 to 20 degrees. Sheer through a beach 1 to 4 m high, the cut
            // stood as a little wall that the terrain mesh drew as a row of teeth (v71, the player's screenshot at
            // -3798, -1771).
            k = Lerp(0.22f + 0.15f * Noise(x, z, 30.0, 925u), k, SmoothStep(4f, 11f, h + b.EdgeDepth));
            float wallH = Math.Max(6f, (b.Rim + b.EdgeDepth) * (0.85f + 0.3f * Noise(px, pz, 90.0, 915u)));
            float hLow = Lerp(5f, wallH * (0.5f + 0.35f * Noise(px, pz, 48.0, 907u)), SmoothStep(0.2f, 0.85f, hard));
            float kTop = 0.65f + 0.4f * Noise(px, pz, 170.0, 847u);
            float topU = hLow / k + Math.Max(0f, wallH - hLow) / kTop;   // how far back the wall's top lies
            // Gullies cut down the walls, straight down the face (measured at the foot of the wall below the point),
            // on through the top in notches; rounded ribs between them.
            if (d > 1.0)
            {
                double fx = x - dx / d * u, fz = z - dz / d * u;
                // (one every 40 to 60 m, about 12 m wide; ribs as wide: narrower ones made teeth far off)
                double gx = fx + (Noise(fx, fz, 50.0, 861u) - 0.5) * 24.0, gz = fz + (Noise(fx, fz, 50.0, 863u) - 0.5) * 24.0;
                float gully = 1f - SmoothStep(0.03f, 0.09f, MathF.Abs(Noise(gx, gz, 42.0, 865u) - 0.5f));
                float rib = MathF.Abs(Noise(gx, gz, 28.0, 871u) - 0.5f) * 2f;
                // They deepen gradually from the foot (over 1.6 times their depth): a ramp steeper than that folded the
                // ground over itself, a slot of water into the wall and a thin blade beside it (mapped, v69).
                float lod = TerrainSampler.LodKeep(14f);
                float gd = (4f + 9f * Noise(fx, fz, 64.0, 867u)) * (1.2f - 0.6f * hard) * lod;
                // ... and stop a little behind the wall's top, 50 m up the slope at most: where the hillside behind rises
                // as steeply as the slope over the wall, that top never came and they ran on up the hill in slots
                // (short red dashes all over the hillside on the map, v69).
                float stopU = Math.Min(topU, hLow / k + 50f);
                // (over 4 times their depth: over 1.6 the floor at a gully's mouth flattened into a gentle ramp, painted
                // as sand and grass, a little cone at the foot of each gully, v70; under 1 it folded over itself)
                float onWall = SmoothStep(0f, 4f * gd + 8f, u) * (1f - SmoothStep(stopU + 4f, stopU + 22f, u));
                u -= onWall * gully * gd;
                u += onWall * (1f - gully) * rib * (1.5f + 2.5f * hard) * lod;
            }
            float rough = (Noise(x, z, 11.0, 821u) - 0.5f) * 0.8f;
            float depth = b.EdgeDepth + Math.Min(b.Floor - b.EdgeDepth, Math.Max(0f, -u) * (b.Deep ? 0.08f : 0.04f));
            // the entrance shoals toward its outer end (no trench dug across the sea bed)
            if (along > b.Radius) depth = Lerp(depth, b.EdgeDepth, SmoothStep(b.Radius, b.ChannelLength, (float)along));
            float floor = -depth + rough + (Noise(x, z, 35.0, 905u) - 0.5f) * 0.8f;
            // Beaches of sand and shingle here and there at the back, where the soft rock comes down to the water.
            float backness = d > 1.0 ? (float)(-along / d) : 0f;
            float beach0 = SmoothStep(0.15f, 0.6f, backness) * SmoothStep(0.4f, 0.6f, Noise(x, z, 80.0, 903u)) * (1f - hard);
            // (only real beaches: a partial one left a cone of sand with grass on top at the foot of each gully, v69;
            // where it fades out, a fan of dark cobbles instead)
            float beach = SmoothStep(0.45f, 0.8f, beach0);
            // (every limit of the cobbles smooth and broken by a noise: a hard condition, read at the terrain mesh's
            // vertices, drew their edge as a staircase of 4 to 8 m on the sand, the player's "brown geometric patches", v71)
            float ragged = 0.75f + 0.5f * Noise(x, z, 13.0, 927u);
            rubble = Math.Max(rubble, 0.9f * SmoothStep(0.05f, 0.25f, beach0) * (1f - SmoothStep(0.35f, 0.6f, beach))
                                      * SmoothStep(-14f * ragged, -5f, u) * (1f - SmoothStep(1f, 5f, u)));
            if (beach > 0f && u > -32f) floor = Lerp(floor, Math.Max(floor, Lerp(-0.6f, 0.9f, SmoothStep(-30f, -3f, u))), beach);
            float foot = -b.EdgeDepth * (1f - beach) + 0.6f * beach + rough;
            float flow = 9f + 9f * Noise(px, pz, 330.0, 825u);
            float ph = Noise(px, pz, 140.0, 829u) * 6f;
            float uu = Math.Max(u, 0f);
            float sheer = foot + uu * k + flow / MathF.Tau * 0.5f * hard * (MathF.Sin(uu * k / flow * MathF.Tau + ph) - MathF.Sin(ph));
            // a ragged staircase over the wall, rounding up more and more steeply behind it so that it meets the hillside
            // within a few tens of metres whatever its slope (a constant slope ran on under a steep hillside and the cut
            // ended in a ring of cliff 300 m round the cove, v70)
            float vTopB = Math.Max(0f, uu - hLow / k);
            float upper = foot + hLow + Ledges(uu - hLow / k, kTop, px, pz) + 0.02f * vTopB * vTopB;
            float wall = SmoothMin(sheer, upper, 4f);
            float cut = u <= 0f ? floor : SmoothMax(floor, wall, 2.5f);
            cut = Lerp(cut, h, SmoothStep(520f, 600f, u));   // (a safety: the slope meets the hillside well before)
            cut = SmoothMin(h, cut, 12f);   // the top rounded into the ground behind
            // Scree at the foot of the soft stretches: aprons at about 35 degrees leaning on the wall.
            if (hard < 0.6f && u > -18f && u < 16f)
            {
                float apron = 3f + 18f * (0.6f - hard) * Noise(x, z, 40.0, 901u) * 1.6f;
                float scree = foot + 0.3f + (u + apron) * 0.7f + rough * 0.6f;
                float stop = foot + apron * 0.7f + 3f;
                float c2 = Math.Max(cut, Math.Min(Math.Min(scree, stop), h));
                rubble = Math.Max(rubble, SmoothStep(0.1f, 1.2f, c2 - cut));
                cut = c2;
            }
            // Out at sea (where the old ground was already under water) the entrance is at most a shallow scour in the
            // shelf, its sides gentle: carried on at the cove's depth with sheer sides, it drew a straight trench 250 m
            // out across the shallows, the player's "alley" (v71).
            if (h < 0.5f)
            {
                float scour = (b.Deep ? 2.2f : 1.0f) * (1f - SmoothStep(-16f, 6f, u));
                cut = Lerp(cut, Math.Max(cut, h - scour), SmoothStep(0.5f, -1.0f, h));
            }
            zone = 1f - SmoothStep(25f, 60f, u);
            // cobbles at the foot only where it stands out of the water (the walls plunging into the sea have none)
            rubble = Math.Max(rubble, SmoothStep(-12f * ragged, -5f, u) * (1f - SmoothStep(1f, 5f, u)) * 0.8f * (1f - beach) * SmoothStep(-0.5f, 0.5f, foot));
            // The rock band's top all along the wall, down to the water (the gullies' feet near the sea, ground a metre
            // or two high, had none: little tufts of sand and grass at the foot of each gully, v69); beaches keep their sand.
            if (u > -10f && u < 45f && beach < 0.3f) top = Math.Max(6f, foot + hLow);   // (bare rock up to the spray's reach)
            return Math.Min(h, cut);
        }

        /// <summary>
        /// The ground over the top of a sheer wall, from the wall's top (<paramref name="v"/> = 0, height 0) back toward
        /// the plateau: a slope of <paramref name="kTop"/> on average, broken into ledges where blocks fell away (a riser,
        /// then a tread), 6 to 14 m deep, their edges wandering along the cliff (<paramref name="px"/>, <paramref name="pz"/>:
        /// the foot of the wall, the same all up the profile). The player's sketch: not a right angle against the grass but a
        /// ragged staircase. Ledges narrower than the terrain mesh can draw fade into the plain slope far off.
        /// </summary>
        private static float Ledges(float v, float kTop, double px, double pz)
        {
            float avg = v * kTop;
            float stepW = 6f + 8f * Noise(px, pz, 45.0, 917u);
            // Near the wall's top only (the ledges die out up the slope: all the way up the hillside they made terraces).
            float near = 1f - SmoothStep(20f, 55f, v);
            float lod = TerrainSampler.LodKeep(stepW) * near;
            if (lod <= 0f || v <= 0f) return avg;
            float phase = 1.7f * Noise(px, pz, 38.0, 919u);
            uint seed = (uint)(Noise(px, pz, 60.0, 921u) * 65535f);
            // Every ledge its own: some a sharp step, some hardly one; edges unevenly spaced (a slow wobble of the step
            // count, never enough to run backwards). Regular, they read as terraces.
            float S(float t)
            {
                float fl = MathF.Floor(t), f = t - fl;
                uint hh = Hash((uint)(int)fl + 1000u, seed);
                float amp = 0.25f + 0.75f * ((hh & 255u) / 255f);
                float a = 0.25f + 0.4f * (((hh >> 8) & 255u) / 255f);
                return fl + f + (SmoothStep(a, 0.97f, f) - f) * amp;
            }
            float wob(float vv) => 0.3f * (TerrainSampler.ValueNoiseD(vv / (stepW * 1.7f), px / 60.0 + pz / 85.0, 923u) - 0.5f);
            float stepped = kTop * stepW * (S(v / stepW + phase + wob(v)) - S(phase + wob(0f)));
            return avg + (stepped - avg) * lod;
        }

        private static uint Hash(uint a, uint b)
        {
            uint hh = a * 0x9E3779B1u ^ (b + 0x7F4A7C15u) * 0x85EBCA77u;
            hh ^= hh >> 15; hh *= 0x2C1B3C6Du; hh ^= hh >> 12; hh *= 0x297A2D39u; hh ^= hh >> 15;
            return hh;
        }

        private static float ApplyCoast(IslandHydrology hy, double x, double z, float h, float hSmooth, out float rubble, out float wallZone, out float wallTop)
        {
            rubble = 0f;
            wallZone = 0f;
            wallTop = 0f;
            if (h < -12f || h > 1200f) return h;
            var f = Get(hy);
            if (f == null || !f.Sample(x, z, out float D, out float R, out float plunge)) return h;
            if (R < 0.5f || D < -100f || D > R * 1.6f + 160f) return h;
            // How much of the cut the sea floor takes: all of it down to 5 m deep and 70 m out, none beyond 12 m deep or
            // 100 m out, faded in between (v66: stopped dead at 6 m deep, the cut left a step along that contour, a
            // line of teeth on the sea floor in front of the cliffs, the player's screenshot at 12351, 27085).
            float seaFade = SmoothStep(-12f, -5f, h) * SmoothStep(-100f, -70f, D);
            // (trial "squelette": the island has a real shoreface, shallow and smooth; the bench fades into it by the
            // depth alone: faded out 70 to 100 m off by the grid's distance field, its edge ran in right angles across the
            // shallows, v134)
            if (f.OnRelief) seaFade = SmoothStep(-4f, -1f, h);
            // ... and faded in with the retreat (it switched on at a retreat of 3 m: where the field crossed that value, a
            // straight edge ran across the sea floor, the field being carried from coastal cell to coastal cell on a grid
            // of 65 m; with the step down to the bench, the player's patchwork of shallows and deep water, v70).
            seaFade *= SmoothStep(0.5f, 25f, R);
            // The cliff line wanders at every scale: headlands and coves, then buttresses and gullies, then the
            // jagged edge where joints open.
            // (Nothing finer than ~20 m: the terrain mesh has a vertex every 2 m near the camera, 4 to 8 m farther,
            // and finer wiggles of a sharp edge turned into saw teeth.)
            float n1 = Noise(x, z, 1150.0, 811u), n2 = Noise(x, z, 270.0, 813u) - 0.5f, n3 = Noise(x, z, 52.0, 815u) - 0.5f;
            float n4 = Noise(x, z, 23.0, 817u) - 0.5f;
            var geo = GenExperiments.Geo ? Geology.Get(hy) : null;
            float geoBand = 0f, geoLine = 0f, geoDyke = 0f;
            if (geo != null) geo.Sample(x, z, out geoBand, out geoLine, out geoDyke);
            // The headlands and bays: from the rock where it is known (experiment "geo": the soft lava flows fall back
            // into bays, the hard ones stand out in headlands, 0.45 to 1.55 times the retreat), else from a noise.
            float reach = (geo != null ? R * (0.45f + 1.1f * geoBand) + R * 0.12f * n2 : R * (0.6f + 0.8f * n1) + R * 0.4f * n2)
                          + 20f * n3 + 7f * n4 * TerrainSampler.LodKeep(23f);
            // Small buttresses and recesses (joints, fallen blocks), no finer than the mesh can draw near the camera.
            reach += (Noise(x, z, 7.0, 849u) - 0.5f) * 3f * TerrainSampler.LodKeep(10f);
            // Buttresses jutting out and bays set back (~40 m).
            reach -= (Noise(x, z, 41.0, 869u) - 0.5f) * 10f * TerrainSampler.LodKeep(30f);
            // Coves bitten back where the rock is broken (a fault, a weak flow): the line of the cliff stops following
            // the old coast. (Gullies notched by a sharp ridged noise came every 10 m or so: saw teeth.)
            float cove;
            if (geo != null)
            {
                // The sea follows the faults' crushed zones and the dykes' jointed contacts in narrow inlets (geos); a
                // dyke's core stands out in a rib.
                cove = geoLine;
                reach += geoLine * (25f + 0.6f * R) - geoDyke * (10f + 0.3f * R);
            }
            else
            {
                cove = SmoothStep(0.58f, 0.82f, Noise(x, z, 190.0, 841u));
                reach += cove * (35f + 0.9f * R);
            }
            if (reach < 3f || D > reach + 110f) return h;
            // How far up from the real shore a point lies: its height over the slope of the coast (the island grid's
            // own shore is a cell or two off the real one). The cut follows the ground's real contours: the wall
            // stands where the land reaches the height the retreat leaves, its ledges level like the lava flows.
            if (!hy.GridGradient(x, z, out float gx, out float gz)) return h;
            float gl = MathF.Sqrt(gx * gx + gz * gz);
            float slope = Math.Max(0.08f, gl);
            // Where the sea has cut deepest the sheer wall is taller and steeper (up to 60 m, near 80 degrees); taller
            // too where the mountains come down to the sea (a steep coast: the sheer face runs on up the flank, 60 to
            // 100 m, as on the exposed coasts of high volcanic islands).
            float tall = SmoothStep(60f, 150f, R);
            float k = 2.4f + 1.4f * Noise(x, z, 95.0, 827u) + 1.2f * tall;     // the sheer wall: 67 to 75 degrees (80)
            float steepCoast = SmoothStep(0.2f, 0.5f, slope);
            float hLow = (9f + 15f * Noise(x, z, 210.0, 845u)) * (1f + 1.5f * tall) * (1f + 1.5f * steepCoast);
            // An eroded top: the sheer wall stops at 50 to 80% of the height it would reach (where it meets the old
            // ground: a smooth field, the same all down the profile), and the rest is the rounded slope over the wall
            // that plants hold. Sheer to the very top, a wall 100 m high ended in a clean cut against the grass (v69).
            if (k > slope + 0.3f)
            {
                float footE = Lerp(0.7f, -4.5f, plunge);
                float fullH = Math.Max(0f, (slope * reach - footE) / (k - slope)) * k;
                hLow = Math.Min(hLow, Math.Max(6f, fullH * (0.5f + 0.3f * Noise(x, z, 55.0, 913u))));
            }
            // The relief of the face, as the sea cuts along joints and dykes: gullies and chimneys where a joint was
            // cut deeper (one every 45 m or so along the coast, ~15 m wide at the top and ~7 m at the floor, 5 to 15 m
            // deep, up to 27 m on tall walls; not every one), rounded ribs between them, smaller chimneys and ribs
            // every 17 m. Stripes that run down the island's slope: the same all up a profile, so a gully runs
            // straight up the face, notches its top and fades out a little behind it.
            // (v72 read a warped 2D noise where the point's profile met the foot of the wall; that point slid along the
            // profile wherever the old ground was not as steep as the island's grid says, and the gullies wandered
            // across the bench, cutting trenches along the coast that left thin blades of rock 10 to 15 m tall
            // standing in front of the wall: the player's brown triangles at 17080, -32039. Sampled in place, they had
            // wound across the ground behind the cliff in trenches. The saw teeth an earlier try blamed on gullies
            // came from the colours: see the shader.)
            float u0S = hSmooth / slope - reach;
            float onFace = 1f - SmoothStep(hLow / k + 4f, hLow / k + 16f, u0S);
            if (onFace > 0f && !GenExperiments.NoGully)
            {
                float keep = TerrainSampler.LodKeep(14f);
                float v = keep > 0f ? GenExperiments.DownhillStripes(hy, x, z, 46f, 951u) : 0f;
                float v2 = keep > 0f ? GenExperiments.DownhillStripes(hy, x, z, 17f, 953u) : 0f;
                float gully = SmoothStep(0.45f, 0.9f, v) * SmoothStep(0.3f, 0.45f, Noise(x, z, 90.0, 955u));
                float gDepth = (5f + 10f * SmoothStep(0.4f, 0.75f, Noise(x, z, 64.0, 867u))) * (1f + 0.8f * tall);
                float rib = SmoothStep(-0.2f, -0.9f, v) * (3.5f + 4f * tall) + v2 * 1.5f;
                reach += onFace * (gully * gDepth - rib) * keep;
            }
            float u = h / slope - reach;   // metres inland of the foot of the cliff
            // The same without the ground's fine relief: in front of the wall, on the bench the sea cut, u follows the
            // old ground's bumps (half a metre over a slope of 0.1 to 0.3 moves it by 2 to 5 m) and the scree and the
            // cobbles laid out on it came in patches flipping every 3 m, a staircase on the beaches (v71).
            float uS = u - (h - hSmooth) / slope;
            // the foot of the cliff below the point (the ledges' pattern is read there, the same all up the profile)
            double lfx = gl > 1e-4f ? x - gx / gl * u : x, lfz = gl > 1e-4f ? z - gz / gl * u : z;
            // On the wall and just behind its top, the slope-driven ravines are kept off (on a near-vertical face they
            // dug deep, regular saw teeth).
            wallZone = 1f - SmoothStep(25f, 60f, u);
            // The foot: a rocky bench a little above the sea, or deep water where the cliff plunges; it descends
            // gently seaward (about 3 degrees) once past the cliff's own debris.
            float rough = (Noise(x, z, 11.0, 821u) - 0.5f) * 1.1f;
            float foot = Lerp(0.7f, -4.5f, plunge) + rough;
            float bench = foot + Math.Max(-3f, Math.Min(0f, u + 16f) * 0.055f);   // (no deeper than 3 m under the foot)
            // The wall: a sheer lower wall of rock in bands steeper and gentler in turn (the lava flows; no sharp
            // step: on a mesh with a vertex every 2 to 8 m a step turns into saw teeth), and above it a gentler
            // slope (about 45 degrees) that plants hold: the slope-over-wall profile of many tropical sea cliffs.
            // A sharp top edge seen along the coast became a staircase on the terrain grid; this one does not.
            float flow = 10f + 10f * Noise(x, z, 330.0, 825u);                 // band height (m)
            float kTop = 0.85f + 0.45f * Noise(x, z, 170.0, 847u);             // the slope above it: 40 to 52 degrees
            float uu = Math.Max(u, 0f);
            float ph = Noise(x, z, 140.0, 829u) * 6f;
            float sheer = foot + uu * k + flow / MathF.Tau * 0.55f * (MathF.Sin(uu * k / flow * MathF.Tau + ph) - MathF.Sin(ph));
            float vTopC = Math.Max(0f, uu - hLow / k);   // (rounding up behind the wall: it meets steep coasts too)
            float upper = foot + hLow + Ledges(uu - hLow / k, kTop, lfx, lfz) + 0.02f * vTopC * vTopC;   // a ragged staircase over the wall
            float wall = SmoothMin(sheer, upper, 4f);
            // The top of the sheer wall, as a smooth field: hLow above the foot, or lower where the old ground (a
            // ramp of the coast's slope, foot of the wall at u = 0) meets the wall first. Drawn per vertex, the
            // band of rock followed the tall triangles of the wall into saw teeth; the shader cuts it by height.
            if (k > slope + 0.3f)
            {
                float meet = Math.Max(0f, (slope * reach - foot) / (k - slope));
                float topH = foot + Math.Min(hLow, meet * k);
                // (on the wall and a little in front of it only: set out to 100 m on the sea floor and over the beaches,
                // the field coloured them where the shader read it, v70)
                if (topH > 1.5f && topH - Math.Max(foot, 0f) > 2f && u > -12f) wallTop = topH;
            }
            wall = u <= 0f ? bench : SmoothMax(bench, wall, 2.5f);   // the foot of the wall rounded into the bench
            float cut = SmoothMin(h, wall, 9f);   // the top rounded into the ground behind (a lip, not a sliced edge)
            // Scree at the foot where the rock is weak: an apron at about 35 degrees leaning on the wall.
            float weak = Noise(x, z, 150.0, 831u);
            if (weak > 0.45f && uS > -18f && uS < 14f && !GenExperiments.NoScree)
            {
                float apron = 3f + 22f * (weak - 0.45f);
                float scree = foot + 0.3f + (uS + apron) * 0.7f + rough * 0.6f;
                float top = foot + apron * 0.7f + 4f;
                float c2 = Math.Max(cut, Math.Min(Math.Min(scree, top), h));
                // (by the scree's own height over the bench, on the smooth ground: by its height over the cut, which
                // follows the old ground's bumps, it flipped on and off every few metres)
                rubble = Math.Max(rubble, SmoothStep(0.1f, 1.2f, Math.Min(Math.Min(scree, top), hSmooth) - foot - 0.3f));
                cut = c2;
            }
            // Cobbles and boulders on the bench at the foot of the wall (not grass).
            // (a band hugging the foot, its edge ragged and gradual, faded where the bench barely cut the ground: a hard
            // condition, read at the mesh's vertices, drew staircases of cobbles on the beaches, v71)
            float raggedC = 0.7f + 0.6f * Noise(x, z, 13.0, 927u);
            rubble = Math.Max(rubble, SmoothStep(-16f * raggedC, -4f, uS) * (1f - SmoothStep(1f, 5f, uS)) * SmoothStep(0.1f, 1.5f, hSmooth - foot));
            // Stacks: knots of hard rock left standing in front of the cliff, their tops the old ground worn down to 14
            // to 40 m above the bench (v66: the old ground of the steep coasts behind the tallest cliffs stood as a
            // tower 100 m high and a few metres wide, the player's "strange pylon" at 17406, -31769), flanks less sheer.
            if (u < -9f && R > 45f)
            {
                // (no detail under ~25 m and flanks that widen downward: knots drawn by 5 and 17 m noises stood as
                // thin spikes on the coarser meshes far off, teeth along the coast, v69)
                float rho = Noise(x, z, 60.0, 833u) * 0.75f + Noise(x, z, 26.0, 835u) * 0.25f;
                float keep = SmoothStep(0.72f, 0.86f, rho) * SmoothStep(-9f, -16f, u) * SmoothStep(45f, 70f, R);
                if (keep > 0f)
                {
                    float top = Math.Min(h, foot + 12f + 22f * Noise(x, z, 90.0, 839u));
                    // a rounded crown: the height follows the knot's strength (a dome, not a flat-topped pillar)
                    if (top > cut) cut += (top - cut) * keep * keep * (3f - 2f * keep);
                }
            }
            cut = Math.Min(h, cut);
            return seaFade >= 1f ? cut : h + (cut - h) * seaFade;
        }

        /// <summary>A sea cliff worth a look: where its wall stands, how high its top is, and which way the sea lies.</summary>
        public readonly record struct Wall(double X, double Z, float Top, double SeaX, double SeaZ);

        /// <summary>
        /// The tallest sheer walls of an island (for the probes and the dev map): each retreating coastal cell walked
        /// inland down to the cliff, its wall top worked out on the ground without the cliffs (the same with and
        /// without them), the tallest kept at least <paramref name="spacing"/> m apart. A few tenths of a second.
        /// </summary>
        public static List<Wall> TallestWalls(IslandHydrology hy, Func<double, double, float> ground, int count, double spacing, float minRetreat = 25f, float step = 4f)
        {
            var res = new List<Wall>();
            var f = Get(hy);
            if (f == null) return res;
            int n = f.N;
            var found = new List<Wall>();
            for (int c = 0; c < n * n; c++)
            {
                if (!f.Coast[c] || f.R[c] < minRetreat) continue;
                double x = f.X0 + (c % n + 0.5) * f.Cell, z = f.Z0 + (c / n + 0.5) * f.Cell;
                f.Sample(x + 30, z, out float dxp, out _, out _); f.Sample(x - 30, z, out float dxm, out _, out _);
                f.Sample(x, z + 30, out float dzp, out _, out _); f.Sample(x, z - 30, out float dzm, out _, out _);
                double sx = -(dxp - dxm), sz = -(dzp - dzm), sl = Math.Sqrt(sx * sx + sz * sz);
                if (sl < 1e-3) continue;
                sx /= sl; sz /= sl;
                float best = 0f; double bx = x, bz = z;
                for (float t = -20f; t <= f.R[c] * 2.5f + 80f; t += step)
                {
                    double px = x - sx * t, pz = z - sz * t;
                    Apply(hy, px, pz, ground(px, pz), out _, out _, out float wt);
                    if (wt > best) { best = wt; bx = px; bz = pz; }
                }
                if (best > 0f) found.Add(new Wall(bx, bz, best, sx, sz));
            }
            found.Sort((a, b) => b.Top.CompareTo(a.Top));
            foreach (var w in found)
            {
                if (res.Count >= count) break;
                bool far = true;
                foreach (var o in res) if ((o.X - w.X) * (o.X - w.X) + (o.Z - w.Z) * (o.Z - w.Z) < spacing * spacing) { far = false; break; }
                if (far) res.Add(w);
            }
            return res;
        }

        /// <summary>
        /// A cove the sea has bitten into a cliffed coast where the rock was broken (a fault, a weak flow): the cliff
        /// line steps back further there, walls on three sides, the old headlands on either hand, often a stack or two
        /// at its mouth. Places that want cliffs round them (the smugglers' lair, the stilt village of La Paume) are
        /// put in one.
        /// </summary>
        public sealed class Cove
        {
            public double MouthX, MouthZ;   // the middle of the mouth, on the old coast
            public double SeaX, SeaZ;       // unit vector from the cove out to sea
            public double BackX, BackZ;     // the foot of the wall at the back of the cove
            public float Length;            // mouth to back (m)
            public float Width;             // across the cove halfway in, from wall to wall (m)
            public float Top;               // the highest top of the sheer walls round the cove (m)
            public float Depth;             // water depth halfway in (m; below 0: a dry bench)
            public float Shallow;           // share of the cove's floor under 0.4 to 3.6 m of water (stilts)
            public float Strength;          // how far the cove is bitten in (0 to 1)
            public float Retreat;           // the coast's retreat there (m)
            public bool Round;              // a round cove behind a narrow entrance (see Bowl)
            public double CenterX, CenterZ; // the middle of the cove
            public readonly List<(double x, double z, float top)> Stacks = new();
            public override string ToString() => $"{(Round ? $"round (centre {CenterX:0},{CenterZ:0}) " : "")}cove at {MouthX:0},{MouthZ:0}: {Length:0} m deep, {Width:0} m wide, walls {Top:0} m, water {Depth:0.0} m halfway in (shallow {Shallow:0.00}), bite {Strength:0.00}, retreat {Retreat:0} m, {Stacks.Count} stacks";
        }

        /// <summary>
        /// The coves bitten into the island's cliffed coasts, the most bitten first (see <see cref="Cove"/>).
        /// <paramref name="ground"/>: the relief the cliffs cut (their walls are worked out on it, as in the terrain);
        /// <paramref name="final"/>: the terrain as it is (water depths, walls, stacks). <paramref name="max"/> coves at
        /// most. A few tenths of a second.
        /// </summary>
        public static List<Cove> Coves(IslandHydrology hy, Func<double, double, float> ground, Func<double, double, float> final, int max = 24, float minRetreat = 30f)
        {
            var res = new List<Cove>();
            var f = Get(hy);
            if (f == null) return res;
            int n = f.N;
            // Coastal cells of a retreating coast where the rock is broken (the noise that bites the coves back).
            var cand = new List<(float s, int c)>();
            for (int c = 0; c < n * n; c++)
            {
                if (!f.Coast[c] || f.R[c] < minRetreat) continue;
                double x = f.X0 + (c % n + 0.5) * f.Cell, z = f.Z0 + (c / n + 0.5) * f.Cell;
                float s = SmoothStep(0.58f, 0.82f, Noise(x, z, 190.0, 841u));
                if (s > 0.55f) cand.Add((s, c));
            }
            cand.Sort((a, b) => b.s.CompareTo(a.s));
            var tried = new List<(double x, double z)>();
            // The round coves first (walls all round, a narrow entrance): measured on the terrain as it is.
            foreach (var b in f.Bowls)
            {
                int cells = 0, shallow = 0;
                for (double ox = -b.Extent; ox <= b.Extent; ox += b.Extent / 8)
                    for (double oz = -b.Extent; oz <= b.Extent; oz += b.Extent / 8)
                    {
                        if (ox * ox + oz * oz > b.Extent * b.Extent * 0.8) continue;
                        float hh = final(b.X + ox, b.Z + oz);
                        if (hh > 0f) continue;
                        cells++;
                        if (hh < -0.4f && hh > -3.6f) shallow++;
                    }
                var rc = new Cove
                {
                    MouthX = b.MouthX, MouthZ = b.MouthZ, SeaX = b.SeaX, SeaZ = b.SeaZ, BackX = b.X - b.SeaX * b.Radius, BackZ = b.Z - b.SeaZ * b.Radius,
                    Length = b.ChannelLength + b.Radius, Width = b.Extent * 2f, Top = b.Rim, Depth = -final(b.X, b.Z),
                    Shallow = cells > 0 ? shallow / (float)cells : 0f, Strength = 1f, Retreat = b.Radius, Round = true, CenterX = b.X, CenterZ = b.Z,
                };
                res.Add(rc);
                tried.Add((b.MouthX, b.MouthZ));
                tried.Add((b.X, b.Z));
            }
            foreach (var (s, c) in cand)
            {
                if (res.Count >= max) break;
                double x = f.X0 + (c % n + 0.5) * f.Cell, z = f.Z0 + (c / n + 0.5) * f.Cell;
                bool near = false;
                foreach (var o in tried) if ((o.x - x) * (o.x - x) + (o.z - z) * (o.z - z) < 300.0 * 300.0) { near = true; break; }
                if (near) continue;
                tried.Add((x, z));
                // Out to sea: down the distance to the coast.
                f.Sample(x + 30, z, out float dxp, out _, out _); f.Sample(x - 30, z, out float dxm, out _, out _);
                f.Sample(x, z + 30, out float dzp, out _, out _); f.Sample(x, z - 30, out float dzm, out _, out _);
                double sx = -(dxp - dxm), sz = -(dzp - dzm), sl = Math.Sqrt(sx * sx + sz * sz);
                if (sl < 1e-3) continue;
                sx /= sl; sz /= sl;
                // The mouth: where the old coast meets the sea going out from the cell; the back: where the ground rises
                // out of the water again going in.
                double mx = x, mz = z;
                for (float t = 0f; t <= 160f; t += 4f)
                {
                    mx = x + sx * t; mz = z + sz * t;
                    if (ground(mx, mz) < 0f) break;
                }
                float back = -1f, top = 0f;
                for (float t = 4f; t <= f.R[c] * 2.6f + 140f; t += 3f)
                {
                    double px = mx - sx * t, pz = mz - sz * t;
                    Apply(hy, px, pz, ground(px, pz), out _, out _, out float wt);
                    top = Math.Max(top, wt);
                    if (back < 0f && final(px, pz) > 2f) back = t;
                    if (back >= 0f && t > back + 40f) break;
                }
                if (back < 25f) continue;   // a notch, not a cove
                double hx = mx - sx * back * 0.5, hz = mz - sz * back * 0.5;
                float depth = -final(hx, hz);
                // Across, halfway in: wall to wall (the ground rising out of the water on both hands).
                double ax = -sz, az = sx;
                float wl = 0f, wr = 0f;
                for (float t = 3f; t <= 260f; t += 3f) { wl = t; if (final(hx + ax * t, hz + az * t) > 2f) break; }
                for (float t = 3f; t <= 260f; t += 3f) { wr = t; if (final(hx - ax * t, hz - az * t) > 2f) break; }
                if (wl >= 260f || wr >= 260f) continue;   // open on one hand: a bay, not a cove
                // The floor: how much of it is shallow enough for houses on stilts; the tallest wall round it.
                int cells = 0, shallow = 0;
                for (float u = 0.1f; u < 0.95f; u += 0.1f)
                    for (float v = -0.9f; v <= 0.9f; v += 0.15f)
                    {
                        double half = v > 0 ? wl : wr;
                        double px = mx - sx * back * u + ax * half * v, pz = mz - sz * back * u + az * half * v;
                        float hh = final(px, pz);
                        if (hh > 0f) continue;
                        cells++;
                        if (hh < -0.4f && hh > -3.6f) shallow++;
                    }
                foreach (float side in new[] { 1f, -1f })
                    for (float t = 0f; t <= 50f; t += 5f)
                    {
                        double w0 = (side > 0 ? wl : wr) + t;
                        double px = hx + ax * side * w0, pz = hz + az * side * w0;
                        Apply(hy, px, pz, ground(px, pz), out _, out _, out float wt);
                        top = Math.Max(top, wt);
                    }
                var cv = new Cove
                {
                    MouthX = mx, MouthZ = mz, SeaX = sx, SeaZ = sz, BackX = mx - sx * back, BackZ = mz - sz * back,
                    Length = back, Width = wl + wr, Top = top, Depth = depth, Shallow = cells > 0 ? shallow / (float)cells : 0f,
                    Strength = s, Retreat = f.R[c], CenterX = hx, CenterZ = hz,
                };
                // Stacks inside the cove or off its mouth: rock standing out of the water with water nearly all round.
                float hw = (wl + wr) * 0.5f;
                for (float u = 0f; u <= 1.6f; u += 0.06f)
                    for (float v = -1.5f; v <= 1.5f; v += 0.06f)
                    {
                        double px = mx - sx * back * (1f - u) + ax * v * hw, pz = mz - sz * back * (1f - u) + az * v * hw;
                        float hh = final(px, pz);
                        if (hh < 6f) continue;
                        int low = 0;
                        for (int k = 0; k < 8; k++)
                        {
                            double a = k * Math.PI / 4;
                            if (final(px + Math.Cos(a) * 18, pz + Math.Sin(a) * 18) < 1.5f) low++;
                            if (low + (7 - k) < 7) break;
                        }
                        if (low < 7) continue;
                        bool dup = false;
                        foreach (var q in cv.Stacks) if ((q.x - px) * (q.x - px) + (q.z - pz) * (q.z - pz) < 22.0 * 22.0) { dup = true; break; }
                        if (!dup) cv.Stacks.Add((px, pz, hh));
                    }
                res.Add(cv);
            }
            return res;
        }

        private static float Noise(double x, double z, double scale, uint seed) => TerrainSampler.ValueNoiseD(x / scale, z / scale, seed);

        private static float Lerp(float a, float b, float t) => a + (b - a) * t;

        private static float SmoothMax(float a, float b, float k) => -SmoothMin(-a, -b, k);

        private static float SmoothMin(float a, float b, float k)
        {
            float hh = Math.Max(k - Math.Abs(a - b), 0f) / k;
            return Math.Min(a, b) - hh * hh * k * 0.25f;
        }

        private static float SmoothStep(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }
    }
}
