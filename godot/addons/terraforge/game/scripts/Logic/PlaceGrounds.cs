using System;
using System.Collections.Generic;
using System.Numerics;
using TreasureDigger.Logic.Settlements;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// The ground of a settlement, painted from its plan on a world-anchored raster: paved streets and squares, dirt
    /// roads and paths, fields, bare ground (yards, clearings, under the buildings). Four coverage channels, 0 to 255.
    /// The terrain reads it per vertex (TerrainBuilders.BuildNode: CUSTOM1), the vegetation and the dig cells keep off
    /// it. Built on a worker thread, never changed once published.
    /// </summary>
    public sealed class PlaceGround
    {
        public const int Paved = 0, Way = 1, Field = 2, Bare = 3;

        public double X0, Z0;     // world corner (cell centres at X0 + (i + 0.5) Cell)
        public float Cell;
        public int W, H;
        public byte[][] Levels;   // mip levels, 4 bytes per cell: paved, way, field, bare
        public byte[] Room;       // per cell (level 0): the distance to the nearest building, in quarters of a metre (255: far)
        public float[] Carve;     // per cell (level 0): the ground's offset where a path is cut into a slope (m), or null
        public float[] Base;      // per cell (level 0): the ground at the cell's centre where Carve was set (NaN: not read)
        public float[] LevelH;    // per cell (level 0): the height a levelled square holds the ground at (NaN: none), or null
        public string Name;

        public double MaxX => X0 + W * Cell;
        public double MaxZ => Z0 + H * Cell;

        public bool Covers(double x, double z) => x >= X0 && z >= Z0 && x < MaxX && z < MaxZ;

        /// <summary>The four channels at a point (bilinear), from the mip level matching <paramref name="footprint"/>
        /// metres (the vertex spacing of the mesh asking).</summary>
        public void Sample(double x, double z, float footprint, Span<float> c)
        {
            int lv = 0;
            float cell = Cell;
            while (lv < Levels.Length - 1 && cell * 1.5f < footprint) { lv++; cell *= 2f; }
            int w = Math.Max(1, W >> lv), h = Math.Max(1, H >> lv);
            var d = Levels[lv];
            double fx = (x - X0) / cell - 0.5, fz = (z - Z0) / cell - 0.5;
            int i = (int)Math.Floor(fx), j = (int)Math.Floor(fz);
            float tx = (float)(fx - i), tz = (float)(fz - j);
            for (int k = 0; k < 4; k++) c[k] = 0f;
            for (int dj = 0; dj <= 1; dj++)
                for (int di = 0; di <= 1; di++)
                {
                    int ii = i + di, jj = j + dj;
                    if (ii < 0 || jj < 0 || ii >= w || jj >= h) continue;
                    float wgt = (di == 0 ? 1f - tx : tx) * (dj == 0 ? 1f - tz : tz);
                    int o = (jj * w + ii) * 4;
                    for (int k = 0; k < 4; k++) c[k] += d[o + k] * wgt;
                }
            for (int k = 0; k < 4; k++) c[k] /= 255f;
        }

        /// <summary>
        /// The ground at a point given its height h as it was: each of the four cells round it says the height it holds
        /// (a levelled square's) or h moved by its offset (a path's cut, a bank), blended bilinearly. A square is level
        /// to the centimetre: as offsets from the cells' centres, the ground's own small relief came through, the stalls
        /// found it uneven by half a metre (v90).
        /// </summary>
        public float Adjust(double x, double z, float h)
        {
            if (Carve == null && LevelH == null) return h;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            int i = (int)Math.Floor(fx), j = (int)Math.Floor(fz);
            if (i < -1 || j < -1 || i >= W || j >= H) return h;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            float v = 0f;
            for (int dj = 0; dj <= 1; dj++)
                for (int di = 0; di <= 1; di++)
                {
                    int ii = i + di, jj = j + dj;
                    float wgt = (di == 0 ? 1f - tx : tx) * (dj == 0 ? 1f - tz : tz);
                    float c = h;
                    if (ii >= 0 && jj >= 0 && ii < W && jj < H)
                    {
                        int o = jj * W + ii;
                        if (LevelH != null && !float.IsNaN(LevelH[o])) c = LevelH[o];
                        // (a carved cell holds the height it was cut or filled to: as an offset from the ground at the
                        // point asked, a path on a slope of 1 in 1 came out 80 cm up or down from one metre to the next,
                        // its edges in teeth, the player's v92 capture 1)
                        else if (Carve != null) c = Base != null && !float.IsNaN(Base[o]) ? Base[o] + Carve[o] : h + Carve[o];
                    }
                    v += c * wgt;
                }
            return v;
        }

        /// <summary>The ground's offset at a point (bilinear) where a path is cut into its slope (CarvePaths), else 0.</summary>
        public float CarveAt(double x, double z)
        {
            if (Carve == null) return 0f;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            int i = (int)Math.Floor(fx), j = (int)Math.Floor(fz);
            if (i < -1 || j < -1 || i >= W || j >= H) return 0f;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            float v = 0f;
            for (int dj = 0; dj <= 1; dj++)
                for (int di = 0; di <= 1; di++)
                {
                    int ii = i + di, jj = j + dj;
                    if (ii < 0 || jj < 0 || ii >= W || jj >= H) continue;
                    v += Carve[jj * W + ii] * (di == 0 ? 1f - tx : tx) * (dj == 0 ? 1f - tz : tz);
                }
            return v;
        }

        /// <summary>
        /// The paths cut into the slopes they cross (the player's v89: "les chemins ne sont pas creusés"; a band of dirt
        /// painted on a hillside): flat across at the height of their middle (as graded, or evened out along them) a
        /// metre wider than the path on each side (the terrain's vertices are 2 m apart: on a narrower bench, now one
        /// vertex now two fell on it and its edges came out in teeth, the player's v92 capture 1), then a bank back to
        /// the ground, 50 degrees cut into the slope above, 40 degrees filled below, eased into the slope within 6 m;
        /// 5 m deep at most, never under the water, fading out within 2 to 4 m of a building. Each cell keeps the height
        /// it was set to (Base). <paramref name="G"/>: the ground (plan frame).
        /// </summary>
        public void CarvePaths(SettlementPlan plan, Func<Vector2, float> G, float water)
        {
            const float cutSlope = 1.2f, fillSlope = 0.85f, reach = 6f, ease = 2.5f, deepest = 5f;
            float half = plan.Radius;
            int n = W;
            var off = new float[W * H];
            var bas = CreateNaN(W * H);
            var near = new float[W * H];
            Array.Fill(near, float.MaxValue);
            bool any = false;
            foreach (var r in plan.Roads)
            {
                if (r.Class != RoadClass.Path || r.Implicit || r.Pts.Count < 2) continue;
                // (level across a metre wider than the path: the terrain's vertices are 2 m apart, a bank between two of
                // them came up over its edge, a bench narrower than two of them showed in teeth)
                float hw = Math.Max(2f, Math.Max(r.Width, 1.6f) / 2f + 1f);
                List<Vector2> pts;
                float[] hc;
                if (r.Ys != null && r.Ys.Length == r.Pts.Count)
                {
                    // its heights as graded (SettlementMeshes.GradePaths: monotone between its real turns, the bumps cut
                    // and the hollows filled, v91)
                    pts = r.Pts;
                    hc = r.Ys;
                }
                else
                {
                    // its middle every metre, the heights evened out along it (over 7 m)
                    pts = new List<Vector2>();
                    for (int k = 0; k + 1 < r.Pts.Count; k++)
                    {
                        float len = Vector2.Distance(r.Pts[k], r.Pts[k + 1]);
                        int m = Math.Max(1, (int)MathF.Ceiling(len));
                        for (int i = 0; i < m; i++) pts.Add(Vector2.Lerp(r.Pts[k], r.Pts[k + 1], i / (float)m));
                    }
                    pts.Add(r.Pts[^1]);
                    var raw = new float[pts.Count];
                    for (int i = 0; i < pts.Count; i++) raw[i] = G(pts[i]);
                    hc = new float[pts.Count];
                    for (int i = 0; i < pts.Count; i++)
                    {
                        float sum = 0f; int c = 0;
                        for (int k = -3; k <= 3; k++) { int j = Math.Clamp(i + k, 0, pts.Count - 1); sum += raw[j]; c++; }
                        hc[i] = sum / c;
                    }
                }
                for (int k = 0; k + 1 < pts.Count; k++)
                {
                    var a = pts[k];
                    var b = pts[k + 1];
                    var ab = b - a;
                    float len2 = Math.Max(ab.LengthSquared(), 1e-6f);
                    float pad = hw + reach + Cell;
                    int i0 = Math.Max(0, (int)Math.Floor((Math.Min(a.X, b.X) - pad + half) / Cell));
                    int i1 = Math.Min(n - 1, (int)Math.Ceiling((Math.Max(a.X, b.X) + pad + half) / Cell));
                    int j0 = Math.Max(0, (int)Math.Floor((Math.Min(a.Y, b.Y) - pad + half) / Cell));
                    int j1 = Math.Min(H - 1, (int)Math.Ceiling((Math.Max(a.Y, b.Y) + pad + half) / Cell));
                    for (int j = j0; j <= j1; j++)
                        for (int i = i0; i <= i1; i++)
                        {
                            var p = new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell);
                            float t = Math.Clamp(Vector2.Dot(p - a, ab) / len2, 0f, 1f);
                            float d = Vector2.Distance(p, a + ab * t);
                            int o = j * n + i;
                            if (d > hw + reach || d >= near[o]) continue;
                            float target = hc[k] + (hc[k + 1] - hc[k]) * t;
                            float g = G(p);
                            float e = Math.Max(0f, d - hw);
                            float v = g > target ? Math.Min(0f, target + e * cutSlope - g) : Math.Max(0f, target - e * fillSlope - g);
                            v = Math.Clamp(v, -deepest, deepest);
                            // (eased into the slope at the end of its reach, not a step back up to it)
                            if (e > reach - ease) v *= 1f - SmoothStep((e - (reach - ease)) / ease);
                            if (g + v < water + 0.2f) v = Math.Min(0f, Math.Max(v, water + 0.2f - g));
                            // (away from the buildings: their plinths go down to the ground as it was)
                            if (Room != null) v *= Math.Clamp((Room[o] / 4f - 2f) / 2f, 0f, 1f);
                            near[o] = d;
                            off[o] = v;
                            bas[o] = g;
                            if (MathF.Abs(v) > 0.05f) any = true;
                        }
                }
            }
            Carve = any ? off : null;
            Base = any ? bas : null;
        }

        private static float SmoothStep(float t) { t = Math.Clamp(t, 0f, 1f); return t * t * (3f - 2f * t); }

        /// <summary>
        /// The ground cut back under the stairs and their landings (only lowered): to 30 cm under the steps' line across
        /// them and 1.2 m more on each side (the terrain's vertices are 2 m apart), a bank of 2 in 1 beyond, 5 m deep at
        /// most. A flight across a slope had its uphill end in the ground (the player's v91 captures 2 and 3), a landing
        /// flat on a slope the next flight's first steps. <paramref name="flights"/>: (a, ya, b, yb, half width, depth
        /// under the line); <paramref name="pads"/>: (corners, height). The cells changed.
        /// </summary>
        public int CarveUnder(SettlementPlan plan, List<(Vector2 a, float ya, Vector2 b, float yb, float half, float under)> flights, List<(Vector2[] poly, float y)> pads, Func<Vector2, float> G)
        {
            const float flat = 1.2f, bank = 2f, reach = 6f, maxCut = 5f;
            float half = plan.Radius;
            var off = Carve ?? new float[W * H];
            var bas = Base ?? CreateNaN(W * H);
            int changed = 0;
            void Lower(int o, Vector2 p, float target)
            {
                if (LevelH != null && !float.IsNaN(LevelH[o])) return;
                float g = G(p);
                float want = Math.Max(target, g - maxCut);
                if (g + off[o] <= want) return;
                off[o] = want - g;
                bas[o] = g;
                changed++;
            }
            foreach (var (a, ya, b, yb, hw, under) in flights)
            {
                var ab = b - a;
                float len2 = Math.Max(ab.LengthSquared(), 1e-6f);
                float pad = hw + flat + reach + Cell;
                int i0 = Math.Max(0, (int)Math.Floor((Math.Min(a.X, b.X) - pad + half) / Cell));
                int i1 = Math.Min(W - 1, (int)Math.Ceiling((Math.Max(a.X, b.X) + pad + half) / Cell));
                int j0 = Math.Max(0, (int)Math.Floor((Math.Min(a.Y, b.Y) - pad + half) / Cell));
                int j1 = Math.Min(H - 1, (int)Math.Ceiling((Math.Max(a.Y, b.Y) + pad + half) / Cell));
                for (int j = j0; j <= j1; j++)
                    for (int i = i0; i <= i1; i++)
                    {
                        var p = new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell);
                        float t = Math.Clamp(Vector2.Dot(p - a, ab) / len2, 0f, 1f);
                        float d = Vector2.Distance(p, a + ab * t);
                        if (d > hw + flat + reach) continue;
                        float y = ya + (yb - ya) * t - under;
                        Lower(j * W + i, p, y + Math.Max(0f, d - hw - flat) * bank);
                    }
            }
            foreach (var (poly, y) in pads)
            {
                if (poly == null || poly.Length < 3) continue;
                float minX = float.MaxValue, maxX = float.MinValue, minY = float.MaxValue, maxY = float.MinValue;
                foreach (var q in poly) { minX = Math.Min(minX, q.X); maxX = Math.Max(maxX, q.X); minY = Math.Min(minY, q.Y); maxY = Math.Max(maxY, q.Y); }
                float pad = flat + reach + Cell;
                int i0 = Math.Max(0, (int)Math.Floor((minX - pad + half) / Cell)), i1 = Math.Min(W - 1, (int)Math.Ceiling((maxX + pad + half) / Cell));
                int j0 = Math.Max(0, (int)Math.Floor((minY - pad + half) / Cell)), j1 = Math.Min(H - 1, (int)Math.Ceiling((maxY + pad + half) / Cell));
                for (int j = j0; j <= j1; j++)
                    for (int i = i0; i <= i1; i++)
                    {
                        var p = new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell);
                        float d = PolyDist(poly, p);
                        if (d > flat + reach) continue;
                        Lower(j * W + i, p, y - 0.35f + Math.Max(0f, d - flat) * bank);
                    }
            }
            if (changed > 0) { Carve = off; Base = bas; }
            return changed;
        }

        /// <summary>From p to a convex polygon: 0 inside, else to its nearest edge.</summary>
        private static float PolyDist(Vector2[] poly, Vector2 p)
        {
            bool inside = true;
            float best = float.MaxValue;
            int m = poly.Length;
            float sign = 0f;
            for (int k = 0; k < m; k++)
            {
                var a = poly[k];
                var b = poly[(k + 1) % m];
                var ab = b - a;
                float cr = ab.X * (p.Y - a.Y) - ab.Y * (p.X - a.X);
                if (cr != 0f)
                {
                    if (sign == 0f) sign = MathF.Sign(cr);
                    else if (MathF.Sign(cr) != sign) inside = false;
                }
                float t = Math.Clamp(Vector2.Dot(p - a, ab) / Math.Max(ab.LengthSquared(), 1e-6f), 0f, 1f);
                best = Math.Min(best, Vector2.Distance(p, a + ab * t));
            }
            return inside ? 0f : best;
        }

        /// <summary>
        /// The rock cut back under the lair's galleries where it still comes up to their planks once they are laid on the
        /// game's ground (a ribbed wall: earth showed in the middle of a gallery, the player's v89 capture): within the
        /// deck's band and a metre more (the terrain's vertices are 2 m apart), the ground lowered to 35 cm under the
        /// deck, by 1.5 m at most, a steep bank beyond. The number of cells cut.
        /// </summary>
        public int CarveDecks(SettlementPlan plan, IEnumerable<(List<Vector2> line, float half, float deck)> decks, Func<Vector2, float> G)
        {
            float half = plan.Radius;
            int n = W;
            var off = Carve ?? new float[W * H];
            var bas = Base ?? CreateNaN(W * H);
            int cut = 0;
            foreach (var (line, hw, deck) in decks)
            {
                if (line == null) continue;
                float band = hw + 1.3f, floor = deck - 0.35f;
                for (int k = 0; k + 1 < line.Count; k++)
                {
                    var a = line[k];
                    var b = line[k + 1];
                    var ab = b - a;
                    float len2 = Math.Max(ab.LengthSquared(), 1e-6f);
                    float pad = band + 1f + Cell;
                    int i0 = Math.Max(0, (int)Math.Floor((Math.Min(a.X, b.X) - pad + half) / Cell));
                    int i1 = Math.Min(n - 1, (int)Math.Ceiling((Math.Max(a.X, b.X) + pad + half) / Cell));
                    int j0 = Math.Max(0, (int)Math.Floor((Math.Min(a.Y, b.Y) - pad + half) / Cell));
                    int j1 = Math.Min(H - 1, (int)Math.Ceiling((Math.Max(a.Y, b.Y) + pad + half) / Cell));
                    for (int j = j0; j <= j1; j++)
                        for (int i = i0; i <= i1; i++)
                        {
                            var p = new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell);
                            float t = Math.Clamp(Vector2.Dot(p - a, ab) / len2, 0f, 1f);
                            float d = Vector2.Distance(p, a + ab * t);
                            if (d > band + 1f) continue;
                            int o = j * n + i;
                            float g0 = G(p);
                            float lim = Math.Max(floor + Math.Max(0f, d - band) * 2f, g0 - 1.5f);
                            if (g0 + off[o] <= lim) continue;
                            off[o] = lim - g0;
                            bas[o] = g0;
                            cut++;
                        }
                }
            }
            if (cut > 0) { Carve = off; Base = bas; }
            return cut;
        }

        /// <summary>
        /// Squares levelled where they were set on uneven ground (SettlementMeshes.FitPlazas: each with its height): the
        /// ground inside at that height, cut or filled by 3.5 m at most, a bank at 45 degrees round it out to 3 m (over a
        /// path's cut). The cells changed.
        /// </summary>
        public int LevelPlazas(SettlementPlan plan, List<(List<Vector2> poly, float y)> levels, Func<Vector2, float> G)
        {
            if (levels == null || levels.Count == 0) return 0;
            float half = plan.Radius;
            var off = Carve ?? new float[W * H];
            var bas = Base ?? CreateNaN(W * H);
            int changed = 0;
            foreach (var (poly, y) in levels)
            {
                if (poly == null || poly.Count < 3) continue;
                float minX = float.MaxValue, maxX = float.MinValue, minY = float.MaxValue, maxY = float.MinValue;
                foreach (var p in poly) { minX = Math.Min(minX, p.X); maxX = Math.Max(maxX, p.X); minY = Math.Min(minY, p.Y); maxY = Math.Max(maxY, p.Y); }
                int i0 = Math.Max(0, (int)Math.Floor((minX - 3f + half) / Cell)), i1 = Math.Min(W - 1, (int)Math.Ceiling((maxX + 3f + half) / Cell));
                int j0 = Math.Max(0, (int)Math.Floor((minY - 3f + half) / Cell)), j1 = Math.Min(H - 1, (int)Math.Ceiling((maxY + 3f + half) / Cell));
                int m = poly.Count;
                for (int j = j0; j <= j1; j++)
                    for (int i = i0; i <= i1; i++)
                    {
                        var p = new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell);
                        bool inside = false;
                        float d2 = float.MaxValue;
                        for (int k = 0; k < m; k++)
                        {
                            var a = poly[k];
                            var b = poly[(k + 1) % m];
                            if (((a.Y <= p.Y && b.Y > p.Y) || (b.Y <= p.Y && a.Y > p.Y)) && a.X + (p.Y - a.Y) / (b.Y - a.Y) * (b.X - a.X) > p.X) inside = !inside;
                            var ab = b - a;
                            float t = Math.Clamp(Vector2.Dot(p - a, ab) / Math.Max(ab.LengthSquared(), 1e-6f), 0f, 1f);
                            d2 = Math.Min(d2, Vector2.DistanceSquared(p, a + ab * t));
                        }
                        float d = inside ? 0f : MathF.Sqrt(d2);
                        if (d > 3f) continue;
                        float g = G(p);
                        float v = g > y + d ? y + d - g : g < y - d ? y - d - g : 0f;
                        v = Math.Clamp(v, -3.5f, 3.5f);
                        int o = j * W + i;
                        if (inside)
                        {
                            LevelH ??= CreateNaN(W * H);
                            LevelH[o] = Math.Clamp(y, g - 3.5f, g + 3.5f);
                        }
                        else if (MathF.Abs(v) <= MathF.Abs(off[o])) continue;
                        off[o] = v;
                        bas[o] = g;
                        if (MathF.Abs(v) > 0.05f) changed++;
                    }
            }
            Carve = off;
            Base = bas;
            return changed;
        }

        private static float[] CreateNaN(int n) { var a = new float[n]; Array.Fill(a, float.NaN); return a; }

        /// <summary>
        /// What stands on the water or was moved since the ground was painted (the quays, the piers, the bridges, the lair's houses
        /// moved with their galleries) keeps the plants and the rocks off it as the buildings do (Room): boulders came up through the
        /// piers' planks and the quay's paving.
        /// </summary>
        public void KeepClear(List<Vector2[]> polys, float half)
        {
            if (Room == null) return;
            const float reach = 6f;
            foreach (var poly in polys)
            {
                if (poly == null || poly.Length < 3) continue;
                float minX = float.MaxValue, maxX = float.MinValue, minY = float.MaxValue, maxY = float.MinValue;
                foreach (var q in poly) { minX = Math.Min(minX, q.X); maxX = Math.Max(maxX, q.X); minY = Math.Min(minY, q.Y); maxY = Math.Max(maxY, q.Y); }
                int i0 = Math.Max(0, (int)Math.Floor((minX - reach + half) / Cell)), i1 = Math.Min(W - 1, (int)Math.Ceiling((maxX + reach + half) / Cell));
                int j0 = Math.Max(0, (int)Math.Floor((minY - reach + half) / Cell)), j1 = Math.Min(H - 1, (int)Math.Ceiling((maxY + reach + half) / Cell));
                for (int j = j0; j <= j1; j++)
                    for (int i = i0; i <= i1; i++)
                    {
                        float d = PolyDist(poly, new Vector2(-half + (i + 0.5f) * Cell, -half + (j + 0.5f) * Cell));
                        byte v = (byte)Math.Min(255f, d * 4f);
                        int o = j * W + i;
                        if (v < Room[o]) Room[o] = v;
                    }
            }
        }

        /// <summary>Is there a building within <paramref name="room"/> metres of this point?</summary>
        public bool Crowded(double x, double z, float room)
        {
            if (Room == null || !Covers(x, z)) return false;
            int i = (int)((x - X0) / Cell), j = (int)((z - Z0) / Cell);
            return i >= 0 && j >= 0 && i < W && j < H && Room[j * W + i] < room * 4f;
        }

        /// <summary>Each cell's distance to the nearest marked one, in quarters of a metre (two-pass chamfer).</summary>
        private static byte[] Distances(byte[] m, int w, int h, float cell)
        {
            var d = new float[w * h];
            for (int o = 0; o < w * h; o++) d[o] = m[o] > 0 ? 0f : 1e9f;
            const float D2 = 1.4142f;
            for (int j = 0; j < h; j++)
                for (int i = 0; i < w; i++)
                {
                    int o = j * w + i;
                    float v = d[o];
                    if (i > 0) v = Math.Min(v, d[o - 1] + 1f);
                    if (j > 0)
                    {
                        v = Math.Min(v, d[o - w] + 1f);
                        if (i > 0) v = Math.Min(v, d[o - w - 1] + D2);
                        if (i < w - 1) v = Math.Min(v, d[o - w + 1] + D2);
                    }
                    d[o] = v;
                }
            for (int j = h - 1; j >= 0; j--)
                for (int i = w - 1; i >= 0; i--)
                {
                    int o = j * w + i;
                    float v = d[o];
                    if (i < w - 1) v = Math.Min(v, d[o + 1] + 1f);
                    if (j < h - 1)
                    {
                        v = Math.Min(v, d[o + w] + 1f);
                        if (i < w - 1) v = Math.Min(v, d[o + w + 1] + D2);
                        if (i > 0) v = Math.Min(v, d[o + w - 1] + D2);
                    }
                    d[o] = v;
                }
            var res = new byte[w * h];
            for (int o = 0; o < w * h; o++) res[o] = (byte)Math.Min(255f, d[o] * cell * 4f);
            return res;
        }

        /// <summary>The raster of a plan: cells of <paramref name="cell"/> metres over the plan's square.</summary>
        public static PlaceGround FromPlan(SettlementPlan plan, float cell)
        {
            float half = plan.Radius;
            int n = (int)Math.Ceiling(2f * half / cell);
            var g = new PlaceGround { X0 = plan.OriginX - half, Z0 = plan.OriginZ - half, Cell = cell, W = n, H = n, Name = plan.Name };
            var paved = new byte[n * n];
            var way = new byte[n * n];
            var field = new byte[n * n];
            var bare = new byte[n * n];
            var town = new byte[n * n];   // inside the built area (ways there are paved)
            // (plan frame: x east, y north, origin at the plan's centre; cell (i, j) centre at -half + (i + 0.5) cell)
            void Fill(IReadOnlyList<Vector2> poly, byte[] dst, byte v)
            {
                if (poly == null || poly.Count < 3) return;
                float minY = float.MaxValue, maxY = float.MinValue;
                foreach (var p in poly) { minY = Math.Min(minY, p.Y); maxY = Math.Max(maxY, p.Y); }
                int j0 = Math.Max(0, (int)Math.Floor((minY + half) / cell)), j1 = Math.Min(n - 1, (int)Math.Ceiling((maxY + half) / cell));
                var xs = new List<float>();
                for (int j = j0; j <= j1; j++)
                {
                    float y = -half + (j + 0.5f) * cell;
                    xs.Clear();
                    for (int k = 0; k < poly.Count; k++)
                    {
                        var a = poly[k];
                        var b = poly[(k + 1) % poly.Count];
                        if ((a.Y <= y && b.Y > y) || (b.Y <= y && a.Y > y))
                            xs.Add(a.X + (y - a.Y) / (b.Y - a.Y) * (b.X - a.X));
                    }
                    xs.Sort();
                    for (int k = 0; k + 1 < xs.Count; k += 2)
                    {
                        int i0 = Math.Max(0, (int)Math.Ceiling((xs[k] + half) / cell - 0.5f));
                        int i1 = Math.Min(n - 1, (int)Math.Floor((xs[k + 1] + half) / cell - 0.5f));
                        for (int i = i0; i <= i1; i++) { int o = j * n + i; if (dst[o] < v) dst[o] = v; }
                    }
                }
            }
            void FillMask(IReadOnlyList<Vector2> poly, byte[] dst) => Fill(poly, dst, 255);
            // Each cell's coverage by a polygon, a ramp 2 m wide across its edges, added up (two polygons sharing an edge
            // leave no seam). The terrain reads this at its vertices, 2 m apart: a mask filled cell by cell drew its
            // staircase along the yards, a lane between two gardens zigzagged once their walls were gone (v89).
            void Cover(IReadOnlyList<Vector2> poly, float[] dst)
            {
                if (poly == null || poly.Count < 3) return;
                const float ramp = 2f;
                float minX = float.MaxValue, maxX = float.MinValue, minY = float.MaxValue, maxY = float.MinValue;
                foreach (var p in poly) { minX = Math.Min(minX, p.X); maxX = Math.Max(maxX, p.X); minY = Math.Min(minY, p.Y); maxY = Math.Max(maxY, p.Y); }
                int i0 = Math.Max(0, (int)Math.Floor((minX - ramp + half) / cell)), i1 = Math.Min(n - 1, (int)Math.Ceiling((maxX + ramp + half) / cell));
                int j0 = Math.Max(0, (int)Math.Floor((minY - ramp + half) / cell)), j1 = Math.Min(n - 1, (int)Math.Ceiling((maxY + ramp + half) / cell));
                int m = poly.Count;
                for (int j = j0; j <= j1; j++)
                {
                    float y = -half + (j + 0.5f) * cell;
                    for (int i = i0; i <= i1; i++)
                    {
                        float x = -half + (i + 0.5f) * cell;
                        bool inside = false;
                        float d2 = float.MaxValue;
                        for (int k = 0; k < m; k++)
                        {
                            var a = poly[k];
                            var b = poly[(k + 1) % m];
                            if (((a.Y <= y && b.Y > y) || (b.Y <= y && a.Y > y)) && a.X + (y - a.Y) / (b.Y - a.Y) * (b.X - a.X) > x) inside = !inside;
                            float abx = b.X - a.X, aby = b.Y - a.Y;
                            float t = Math.Clamp(((x - a.X) * abx + (y - a.Y) * aby) / Math.Max(abx * abx + aby * aby, 1e-6f), 0f, 1f);
                            float dx = a.X + abx * t - x, dy = a.Y + aby * t - y;
                            d2 = Math.Min(d2, dx * dx + dy * dy);
                        }
                        float sd = MathF.Sqrt(d2);
                        float cov = Math.Clamp(0.5f + (inside ? sd : -sd) / ramp, 0f, 1f);
                        if (cov > 0f) dst[j * n + i] += cov;
                    }
                }
            }
            static byte Byte(float v, float scale = 255f) => (byte)(Math.Clamp(v, 0f, 1f) * scale + 0.5f);
            // A band along a polyline, soft across its edges (a ramp of up to 2 m, as Cover: 1 m drew a diagonal path's
            // edge in steps of the terrain's vertices).
            void Stamp(IReadOnlyList<Vector2> pts, float width, byte[] dst)
            {
                float r = width * 0.5f;
                float ramp = Math.Min(2f, 2f * r);
                for (int k = 0; k + 1 < pts.Count; k++)
                {
                    var a = pts[k];
                    var b = pts[k + 1];
                    var ab = b - a;
                    float len2 = Math.Max(ab.LengthSquared(), 1e-6f);
                    float pad = r + ramp * 0.5f + cell;
                    int i0 = Math.Max(0, (int)Math.Floor((Math.Min(a.X, b.X) - pad + half) / cell));
                    int i1 = Math.Min(n - 1, (int)Math.Ceiling((Math.Max(a.X, b.X) + pad + half) / cell));
                    int j0 = Math.Max(0, (int)Math.Floor((Math.Min(a.Y, b.Y) - pad + half) / cell));
                    int j1 = Math.Min(n - 1, (int)Math.Ceiling((Math.Max(a.Y, b.Y) + pad + half) / cell));
                    for (int j = j0; j <= j1; j++)
                        for (int i = i0; i <= i1; i++)
                        {
                            var p = new Vector2(-half + (i + 0.5f) * cell, -half + (j + 0.5f) * cell);
                            float t = Math.Clamp(Vector2.Dot(p - a, ab) / len2, 0f, 1f);
                            float d = Vector2.Distance(p, a + ab * t);
                            float cov = Math.Clamp(0.5f + (r - d) / ramp, 0f, 1f);
                            byte v = (byte)(cov * 255f);
                            int o = j * n + i;
                            if (dst[o] < v) dst[o] = v;
                        }
                }
            }

            foreach (var tc in plan.TownCells) FillMask(tc, town);
            // Paved: the town between its blocks, its squares and quays (their edges anti-aliased, Cover).
            var townF = new float[n * n];
            foreach (var tc in plan.TownCells) Cover(tc, townF);
            var blockF = new float[n * n];
            foreach (var (poly, _) in plan.Blocks) Cover(poly, blockF);
            var plazaF = new float[n * n];
            foreach (var pz in plan.Plazas) Cover(pz, plazaF);
            if (plan.QuayLines != null)
                foreach (var ql in plan.QuayLines)
                    for (int i = 0; i + 1 < ql.Pts.Count; i++) Cover(new[] { ql.Back[i], ql.Back[i + 1], ql.Face[i + 1], ql.Face[i] }, plazaF);
            for (int o = 0; o < paved.Length; o++)
                paved[o] = Byte(Math.Max(Math.Min(1f, townF[o]) * (1f - Math.Min(1f, blockF[o])), plazaF[o]));
            // Ways: paved in town and along the quays, dirt elsewhere.
            var ways = new byte[n * n];
            foreach (var r in plan.Roads)
            {
                if (r.Implicit || r.Class == RoadClass.Boardwalk || r.Class == RoadClass.RopeBridge) continue;
                if (r.Class == RoadClass.Quay) { Stamp(r.Pts, Math.Max(r.Width, 4f), paved); continue; }
                if (r.Bridge && r.Class == RoadClass.Street) { Stamp(r.Pts, r.Width, paved); continue; }   // (the way to a town's bridge)
                Stamp(r.Pts, Math.Max(r.Width, 1.6f), ways);
            }
            for (int o = 0; o < ways.Length; o++)
            {
                if (ways[o] == 0) continue;
                if (town[o] > 0) { if (paved[o] < ways[o]) paved[o] = ways[o]; }
                else way[o] = ways[o];
            }
            // Fields and kitchen gardens.
            var fieldF = new float[n * n];
            foreach (var (poly, _, _) in plan.Plots) Cover(poly, fieldF);
            foreach (var gd in plan.Gardens) Cover(gd, fieldF);
            for (int o = 0; o < field.Length; o++) field[o] = Byte(fieldF[o]);
            // Bare: yards in the blocks (half: dirt and grass), clearings, the ground under the buildings.
            for (int o = 0; o < bare.Length; o++) bare[o] = Byte(blockF[o], 128f);
            // (clearings: trampled bare in the middle, dirt and grass toward a ragged edge; round discs looked drawn
            // with a compass, the Ligue's camp and the fort, v78)
            foreach (var (c, rad) in plan.Clearings)
            {
                uint hs = (uint)(int)MathF.Round(c.X * 3.1f) * 0x9E3779B1u ^ (uint)(int)MathF.Round(c.Y * 1.7f) * 0x85EBCA77u;
                float p1 = (hs & 1023) / 1023f * MathF.Tau, p2 = ((hs >> 10) & 1023) / 1023f * MathF.Tau, p3 = ((hs >> 20) & 1023) / 1023f * MathF.Tau;
                float Wob(float a) => 1f + 0.13f * MathF.Sin(2f * a + p1) + 0.08f * MathF.Sin(3f * a + p2) + 0.05f * MathF.Sin(7f * a + p3);
                const int nk = 40;
                var outer = new Vector2[nk];
                var inner = new Vector2[nk];
                for (int k = 0; k < nk; k++)
                {
                    float a = k * MathF.Tau / nk;
                    var u = new Vector2(MathF.Cos(a), MathF.Sin(a));
                    outer[k] = c + u * (rad * Wob(a));
                    inner[k] = c + u * (rad * 0.62f * Wob(a + 1.3f));
                }
                Fill(outer, bare, 120);
                FillMask(inner, bare);
            }
            foreach (var b in plan.Buildings)
            {
                if (b.Stilts) continue;
                FillMask(b.Corners(0.6f), bare);
            }
            // how far each cell is from a building, on piles or not: no tree within 5.5 m (their crowns), no bush within
            // 1.8 m (palms grew through the roofs, the stilt houses had no room kept at all, v86)
            var built = new byte[n * n];
            foreach (var b in plan.Buildings) FillMask(b.Corners(), built);
            g.Room = Distances(built, n, n, cell);
            var lv0 = new byte[n * n * 4];
            for (int o = 0; o < n * n; o++)
            {
                lv0[o * 4 + Paved] = paved[o];
                lv0[o * 4 + Way] = way[o];
                lv0[o * 4 + Field] = (byte)(field[o] * (255 - Math.Max(paved[o], way[o])) / 255);
                lv0[o * 4 + Bare] = bare[o];
            }
            // Mip levels (box filter), down to about 50 m.
            var levels = new List<byte[]> { lv0 };
            int lw = n, lh = n;
            float lc = cell;
            while (lc < 48f && lw > 2 && lh > 2)
            {
                int nw = lw / 2, nh = lh / 2;
                var src = levels[^1];
                var dst = new byte[nw * nh * 4];
                for (int j = 0; j < nh; j++)
                    for (int i = 0; i < nw; i++)
                        for (int k = 0; k < 4; k++)
                        {
                            int s = src[((2 * j) * lw + 2 * i) * 4 + k] + src[((2 * j) * lw + 2 * i + 1) * 4 + k]
                                  + src[((2 * j + 1) * lw + 2 * i) * 4 + k] + src[((2 * j + 1) * lw + 2 * i + 1) * 4 + k];
                            dst[(j * nw + i) * 4 + k] = (byte)(s / 4);
                        }
                levels.Add(dst);
                lw = nw; lh = nh; lc *= 2f;
            }
            g.Levels = levels.ToArray();
            return g;
        }
    }

    /// <summary>
    /// The published settlement grounds (replaced as a whole, read from any thread), and the points that must stay
    /// diggable (the hunt's caches).
    /// </summary>
    public static class PlaceGrounds
    {
        private static PlaceGround[] _all = Array.Empty<PlaceGround>();
        private static (double x, double z)[] _keep = Array.Empty<(double, double)>();
        private static readonly object Lock = new();

        public static bool Any => _all.Length > 0;
        public static IReadOnlyList<PlaceGround> All => _all;

        /// <summary>The same in this engine alone.</summary>
        public static void Lay(PlaceGround g)
        {
            lock (Lock)
            {
                var a = new PlaceGround[_all.Length + 1];
                Array.Copy(_all, a, _all.Length);
                a[^1] = g;
                _all = a;
            }
        }

        public static void Clear()
        {
            lock (Lock) { _all = Array.Empty<PlaceGround>(); _keep = Array.Empty<(double, double)>(); }
            Native.PlaceGrounds_Clear();
        }

        /// <summary>The hunt's caches: the cells round them stay diggable whatever the ground.</summary>
        public static void KeepDiggable(IEnumerable<(double x, double z)> pts)
        {
            var l = new List<(double, double)>(pts);
            lock (Lock) _keep = l.ToArray();
            Native.PlaceGrounds_KeepDiggable(l);
        }

        /// <summary>Does any ground overlap the rectangle?</summary>
        /// <summary>The ground's offset where a settlement's path is cut into its slope (PlaceGround.CarvePaths).</summary>
        public static float CarveAt(double x, double z)
        {
            float v = 0f;
            foreach (var g in _all) if (g.Carve != null && g.Covers(x, z)) v += g.CarveAt(x, z);
            return v;
        }

        /// <summary>The ground at a point given its height as it was: paths cut, banks, levelled squares (PlaceGround.Adjust).</summary>
        public static float Adjust(double x, double z, float h)
        {
            foreach (var g in _all) if ((g.Carve != null || g.LevelH != null) && g.Covers(x, z)) h = g.Adjust(x, z, h);
            return h;
        }

        public static bool Overlaps(double minX, double minZ, double maxX, double maxZ)
        {
            foreach (var g in _all)
                if (g.X0 < maxX && g.MaxX > minX && g.Z0 < maxZ && g.MaxZ > minZ) return true;
            return false;
        }

        /// <summary>The four channels at a point (the strongest of the places covering it), 0 when none.</summary>
        public static void Sample(double x, double z, float footprint, Span<float> c)
        {
            c[0] = c[1] = c[2] = c[3] = 0f;
            var a = _all;
            if (a.Length == 0) return;
            Span<float> t = stackalloc float[4];
            foreach (var g in a)
            {
                if (!g.Covers(x, z)) continue;
                g.Sample(x, z, footprint, t);
                for (int k = 0; k < 4; k++) c[k] = Math.Max(c[k], t[k]);
            }
        }

        /// <summary>A building within <paramref name="room"/> metres (no tree within 5.5 m, no bush within 1.8 m).</summary>
        public static bool Crowded(double x, double z, float room)
        {
            var all = _all;
            foreach (var g in all) if (g.Crowded(x, z, room)) return true;
            return false;
        }

        /// <summary>No trees, bushes or grass clumps: streets, roads, yards, buildings, fields.</summary>
        /// <summary>Metres to the nearest settlement's ground (its rectangle; 0 inside), MaxValue when none: the natural
        /// props thin out near the places (dead wood gathered for the fire, stones cleared from the fields).</summary>
        public static double Distance(double x, double z)
        {
            double best = double.MaxValue;
            foreach (var g in _all)
            {
                double dx = Math.Max(0.0, Math.Max(g.X0 - x, x - g.MaxX)), dz = Math.Max(0.0, Math.Max(g.Z0 - z, z - g.MaxZ));
                best = Math.Min(best, Math.Sqrt(dx * dx + dz * dz));
            }
            return best;
        }

        public static bool BlocksVegetation(double x, double z)
        {
            if (_all.Length == 0) return false;
            Span<float> c = stackalloc float[4];
            Sample(x, z, 0f, c);
            return c[PlaceGround.Paved] > 0.3f || c[PlaceGround.Way] > 0.3f || c[PlaceGround.Bare] > 0.3f || c[PlaceGround.Field] > 0.5f;
        }

        /// <summary>No dig cells (nor their grass) on streets, roads, yards or under the buildings, but round the hunt's
        /// caches.</summary>
        public static bool BlocksDigging(double x, double z)
        {
            if (_all.Length == 0) return false;
            Span<float> c = stackalloc float[4];
            Sample(x, z, 0f, c);
            if (!(c[PlaceGround.Paved] > 0.4f || c[PlaceGround.Way] > 0.4f || c[PlaceGround.Bare] > 0.6f)) return false;
            foreach (var (kx, kz) in _keep)
                if ((kx - x) * (kx - x) + (kz - z) * (kz - z) < 12.0 * 12.0) return false;
            return true;
        }
    }
}
