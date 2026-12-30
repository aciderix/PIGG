using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>
    /// Meshes of an island's fresh water (worker thread), relative to an anchor point (world Unity
    /// coordinates), converted to Godot (x, y, -z):
    ///  * rivers: one ribbon per river line at the water level, 12% wider than the bed so its edges tuck
    ///    under the banks. UV = (across 0..1, distance along the river in m), UV2.x = width (m),
    ///    COLOR = (slope, foam, 0, 1). Steep sections become waterfalls in the shader;
    ///  * lakes: flat surface at the lake level over the lake cells (+1 ring under the shore),
    ///    COLOR.b = depth / 30 m, COLOR.a = 0 (lake mode);
    ///  * mist: one camera-facing quad per waterfall base, UV = corner, UV2 = (size, phase).
    /// </summary>
    public static class HydroMesh
    {
        public sealed class Result
        {
            public MeshArrays Rivers, RiversFar, Lakes, Mist, Pools;
            public readonly List<Tile> Tiles = new();
        }

        /// <summary>Square piece of an island's water: shown as soon as the terrain under it is up to date.</summary>
        public sealed class Tile
        {
            public double MinX, MinZ, MaxX, MaxZ;   // world (Unity) metres
            public MeshArrays Rivers, RiversFar, Lakes, Mist, Pools;
        }

        public const double TileSize = 4096.0;

        public static Result Build(IslandHydrology hy, double ax, double az)
        {
            var res = new Result();
            if (!hy.HasFeatures) return res;
            var cur = Currents(hy);
            res.Rivers = BuildRivers(hy, ax, az, 0f, 1, cur);
            // Far LOD: only rivers wide enough to be seen kilometres away, one point in four.
            res.RiversFar = BuildRivers(hy, ax, az, 14f, 4, cur);
            res.Lakes = BuildLakes(hy, ax, az);
            res.Mist = BuildMist(hy, ax, az);
            res.Pools = BuildPools(hy, ax, az);
            var tiles = new Dictionary<(int, int), Tile>();
            Tile T((int, int) k)
            {
                if (!tiles.TryGetValue(k, out var t))
                    tiles[k] = t = new Tile { MinX = k.Item1 * TileSize, MinZ = k.Item2 * TileSize, MaxX = (k.Item1 + 1) * TileSize, MaxZ = (k.Item2 + 1) * TileSize };
                return t;
            }
            foreach (var kv in Split(res.Rivers, ax, az)) T(kv.Key).Rivers = kv.Value;
            foreach (var kv in Split(res.RiversFar, ax, az)) T(kv.Key).RiversFar = kv.Value;
            foreach (var kv in Split(res.Lakes, ax, az)) T(kv.Key).Lakes = kv.Value;
            foreach (var kv in Split(res.Mist, ax, az)) T(kv.Key).Mist = kv.Value;
            foreach (var kv in Split(res.Pools, ax, az)) T(kv.Key).Pools = kv.Value;
            // One draw per tile and LOD: lakes and rivers share the material, so they are merged.
            foreach (var t in tiles.Values)
            {
                var still = Merge(t.Lakes, t.Pools);
                var near = Merge(still, t.Rivers);
                var far = Merge(still, t.RiversFar);
                t.Rivers = near; t.RiversFar = far; t.Lakes = null; t.Pools = null;
            }
            res.Tiles.AddRange(tiles.Values);
            return res;
        }

        private static MeshArrays Merge(MeshArrays a, MeshArrays b)
        {
            if (a == null || a.Indices.Length == 0) return b;
            if (b == null || b.Indices.Length == 0) return a;
            int na = a.Vertices.Length, nb = b.Vertices.Length;
            var m = new MeshArrays
            {
                Vertices = new Vector3[na + nb], Normals = new Vector3[na + nb], Colors = new Color[na + nb],
                Uv = new Vector2[na + nb], Uv2 = new Vector2[na + nb], Indices = new int[a.Indices.Length + b.Indices.Length],
                Custom1 = new byte[(na + nb) * 4],   // (the rivers' current; none on lakes and pools)
            };
            void Copy(MeshArrays s, int off)
            {
                Array.Copy(s.Vertices, 0, m.Vertices, off, s.Vertices.Length);
                Array.Copy(s.Normals, 0, m.Normals, off, s.Normals.Length);
                if (s.Colors != null) Array.Copy(s.Colors, 0, m.Colors, off, s.Colors.Length);
                if (s.Uv != null) Array.Copy(s.Uv, 0, m.Uv, off, s.Uv.Length);
                if (s.Uv2 != null) Array.Copy(s.Uv2, 0, m.Uv2, off, s.Uv2.Length);
                if (s.Custom1 != null) Array.Copy(s.Custom1, 0, m.Custom1, off * 4, s.Custom1.Length);
            }
            Copy(a, 0); Copy(b, na);
            Array.Copy(a.Indices, m.Indices, a.Indices.Length);
            for (int i = 0; i < b.Indices.Length; i++) m.Indices[a.Indices.Length + i] = b.Indices[i] + na;
            return m;
        }

        /// <summary>Splits a mesh into world tiles by triangle centroid (vertices re-indexed per tile).</summary>
        private static Dictionary<(int, int), MeshArrays> Split(MeshArrays a, double ax, double az)
        {
            var outp = new Dictionary<(int, int), MeshArrays>();
            if (a == null || a.Indices.Length == 0) return outp;
            var groups = new Dictionary<(int, int), List<int>>();
            for (int t = 0; t < a.Indices.Length; t += 3)
            {
                var c = (a.Vertices[a.Indices[t]] + a.Vertices[a.Indices[t + 1]] + a.Vertices[a.Indices[t + 2]]) / 3f;
                double wx = ax + c.X, wz = az - c.Z;
                var k = ((int)Math.Floor(wx / TileSize), (int)Math.Floor(wz / TileSize));
                if (!groups.TryGetValue(k, out var l)) groups[k] = l = new List<int>();
                l.Add(t);
            }
            foreach (var kv in groups)
            {
                var map = new Dictionary<int, int>();
                var vi = new List<int>();
                var idx = new int[kv.Value.Count * 3];
                int o = 0;
                foreach (int t in kv.Value)
                    for (int q = 0; q < 3; q++)
                    {
                        int src = a.Indices[t + q];
                        if (!map.TryGetValue(src, out int dst)) { dst = vi.Count; map[src] = dst; vi.Add(src); }
                        idx[o++] = dst;
                    }
                var m = new MeshArrays { Indices = idx, Vertices = new Vector3[vi.Count], Normals = new Vector3[vi.Count] };
                if (a.Colors != null) m.Colors = new Color[vi.Count];
                if (a.Uv != null) m.Uv = new Vector2[vi.Count];
                if (a.Uv2 != null) m.Uv2 = new Vector2[vi.Count];
                if (a.Custom1 != null) m.Custom1 = new byte[vi.Count * 4];
                for (int i = 0; i < vi.Count; i++)
                {
                    int s = vi[i];
                    m.Vertices[i] = a.Vertices[s]; m.Normals[i] = a.Normals[s];
                    if (m.Colors != null) m.Colors[i] = a.Colors[s];
                    if (m.Uv != null) m.Uv[i] = a.Uv[s];
                    if (m.Uv2 != null) m.Uv2[i] = a.Uv2[s];
                    if (m.Custom1 != null) Array.Copy(a.Custom1, s * 4, m.Custom1, i * 4, 4);
                }
                outp[kv.Key] = m;
            }
            return outp;
        }

        private static Vector3 G(double x, float y, double z, double ax, double az) => new((float)(x - ax), y, (float)(-(z - az)));

        private static MeshArrays BuildRivers(IslandHydrology hy, double ax, double az, float minWidth, int stride, Dictionary<RiverLine, Current> cur)
        {
            int total = 0;
            foreach (var r in hy.Rivers) total += r.Count;
            if (total == 0) return null;
            var verts = new List<Vector3>(total * 2 + 64);
            var norms = new List<Vector3>(total * 2 + 64);
            var cols = new List<Color>(total * 2 + 64);
            var uv = new List<Vector2>(total * 2 + 64);
            var uv2 = new List<Vector2>(total * 2 + 64);
            var cus = new List<byte>(total * 8 + 64);
            var idx = new List<int>(total * 6);
            // Rivers reaching a cliffed coast: the hydrology traced them on the coast before the sea cut it back, so their
            // last stretch may run where there is now a cliff, a beach or the sea, metres above the ground (the player's
            // "flying water" at 16572, -32506: 12 m over the beach, then over the sea). There they fall down the cliff
            // (a hanging valley, as on the Na Pali coast) and run on at the level of the ground, down to the sea. Only
            // where the coast was cut back (the terrain is sampled there only), never on the falls' own curtains.
            var cliffs = GenExperiments.Cliffs ? CoastCliffs.Get(hy) : null;
            TerrainSampler.Field coastField = null;
            float Fallen(double x, double z, float w)
            {
                if (cliffs == null || !cliffs.Sample(x, z, out float cd, out float cr, out _) || cr < 1f || cd > cr * 2.6f + 400f || cd < -150f) return w;
                coastField ??= TerrainSampler.GetField(hy.MinX, hy.MinZ, hy.MaxX, hy.MaxZ);
                float g = TerrainSampler.Sample(coastField, x, z, true, out _);
                if (w - g < 3f) return w;
                return Math.Max(g + 0.4f, 0.05f);
            }
            // The water never floats above its banks (v74: at a river mouth on the flat coastal plain, the ground just past
            // the water's edge lay 0.3 to 1.9 m under the river's level, carved by the reach below or lowered with the
            // coast: seen from the side, the sheet of water hung in the air, the player's screenshot at 4561, -30522).
            // Where a bank is lower, the water drops to it and its edge meets the bed's slope; never under the sea. Read
            // just past the water's own wobbling edge (Hydrology.WobbledHalf), in the lowlands only (higher up the levels
            // were fitted to the banks: Hydrology.FitLevelsToBanks).
            // (a bank under another river's water, a tributary at a confluence, is water, not a bank: skipped)
            float Perched(double x, double z, double nx, double nz, float width, float w)
            {
                if (w > 8f) return w;
                coastField ??= TerrainSampler.GetField(hy.MinX, hy.MinZ, hy.MaxX, hy.MaxZ);
                float low = float.MaxValue;
                float off = width * 0.5f;
                for (int sg = -1; sg <= 1; sg += 2)
                {
                    double px = x + nx * sg * (off + 3.0), pz = z + nz * sg * (off + 3.0);
                    float edge = IslandHydrology.WobbledHalf(off, IslandHydrology.BankWobble(px, pz), px, pz);
                    double d = Math.Max(off, edge) + 2.5;
                    float g = TerrainSampler.Sample(coastField, x + nx * sg * d, z + nz * sg * d, true, out _, out var bi);
                    if (!float.IsNegativeInfinity(bi.WaterLevel) && bi.WaterLevel > g + 0.05f && g > 0.05f) continue;
                    low = Math.Min(low, g);
                }
                if (low == float.MaxValue) return w;
                return Math.Max(Math.Min(w, low + 0.08f), Math.Min(w, 0.05f));
            }
            foreach (var r0 in hy.Rivers)
            {
                if (minWidth > 0f)
                {
                    float mw = 0f;
                    for (int k = 0; k < r0.Count; k++) mw = Math.Max(mw, r0.Width[k]);
                    if (mw < minWidth || r0.Still) continue;
                }
                var rx = ExtendIntoWater(hy, r0);
                // the river trial's form along the course (RiverForm, read by distance along the river itself, as its bed is
                // carved: a river run on into a lake upstream starts its own distances further on); far away, through one
                // point in four, the widest and highest over the points it skips
                float shift = 0f;
                for (int q = 0; q < rx.Count; q++) if (rx.X[q] == r0.X[0] && rx.Z[q] == r0.Z[0]) { shift = rx.Along[q] - r0.Along[0]; break; }
                var r = Decimate(rx, stride);
                int start = verts.Count;
                cur.TryGetValue(r0, out var cr);
                var fW = new float[r.Count]; var fD = new float[r.Count]; var fOff = new float[r.Count]; var fS = new float[r.Count];
                for (int k = 0; k < r.Count; k++)
                {
                    if (stride <= 1) { RiverForm.AtAlong(r0, r.Along[k] - shift, out fW[k], out fD[k], out fOff[k], out fS[k]); continue; }
                    float a0 = k > 0 ? 0.5f * (r.Along[k - 1] + r.Along[k]) : r.Along[k], a1 = k + 1 < r.Count ? 0.5f * (r.Along[k] + r.Along[k + 1]) : r.Along[k];
                    RiverForm.Span(r0, a0 - shift, a1 - shift, out fW[k], out fD[k], out fOff[k], out fS[k]);
                }
                // Bends: on the inner side of a sharp bend of a wide river the edge of the ribbon runs backwards (100 m wide,
                // turning by 44 degrees within 33 m near a mouth): it folded over itself, a double layer of water with
                // straight edges, the player's "folds" (v74). There the inner edge stops where it would turn back and the
                // ribbon pivots round that point, a fan, until the edge runs forward again: the inner corner of the bed
                // (the beds are cut round the segments, their inner edges meet at a corner too). The across coordinate
                // stays in metres from the centre line (the shader cuts the banks with it).
                var edgeX = new double[2, r.Count];
                var edgeZ = new double[2, r.Count];
                var edgeOff = new float[2, r.Count];
                for (int sd = 0; sd < 2; sd++)
                {
                    double sg = sd == 0 ? 1.0 : -1.0;   // 0: left of the flow, 1: right
                    double qx = 0, qz = 0;
                    for (int k = 0; k < r.Count; k++)
                    {
                        int a2 = Math.Max(0, k - 1), b2 = Math.Min(r.Count - 1, k + 1);
                        double tx = r.X[b2] - r.X[a2], tz = r.Z[b2] - r.Z[a2], tl = Math.Sqrt(tx * tx + tz * tz);
                        if (tl < 1e-6) { tx = 1; tz = 0; tl = 1; }
                        tx /= tl; tz /= tl;
                        double nx = -tz, nz = tx;
                        float hh = Math.Max(r.Width[k] * fW[k] * 0.5f * 1.45f, 1.75f);
                        double px = r.X[k] + nx * sg * hh, pz = r.Z[k] + nz * sg * hh;
                        if (k > 0)
                        {
                            double dx = r.X[k] - r.X[k - 1], dz = r.Z[k] - r.Z[k - 1];
                            if ((px - qx) * dx + (pz - qz) * dz <= 0.05 * (dx * dx + dz * dz)) { px = qx; pz = qz; }   // would run back: pivot
                        }
                        qx = px; qz = pz;
                        edgeX[sd, k] = px; edgeZ[sd, k] = pz;
                        edgeOff[sd, k] = (float)Math.Max(0.0, ((px - r.X[k]) * nx + (pz - r.Z[k]) * nz) * sg);
                    }
                }
                // The water's height at each point: its level, fallen down a cut coast, lowered to banks lower than it
                // (and then no higher downstream: a surface that dips and rises again would be a pit in the water).
                // (The river trial: its level a little lower across each pool from the start, as the bed is carved; added
                // after the banks were compared with the level without it, a pool's water went down twice where a bar
                // was low beside it, and stayed down to the next riffle and beyond: water short of its banks, v124.)
                var ys = new float[r.Count];
                for (int k = 0; k < r.Count; k++)
                {
                    bool onFallK = r.FallId != null && r.FallId[k] >= 0;
                    float lk = r.W[k] + fOff[k];
                    ys[k] = onFallK ? r.W[k] : Fallen(r.X[k], r.Z[k], lk);
                    if (onFallK || r.Still) continue;
                    int a = Math.Max(0, k - 1), b = Math.Min(r.Count - 1, k + 1);
                    double tx = r.X[b] - r.X[a], tz = r.Z[b] - r.Z[a], tl = Math.Sqrt(tx * tx + tz * tz);
                    if (tl < 1e-6) continue;
                    float p = Perched(r.X[k], r.Z[k], -tz / tl, tx / tl, r.Width[k] * fW[k], ys[k]);
                    if (p < ys[k]) ys[k] = p;
                    if (k > 0 && ys[k] > ys[k - 1] && ys[k - 1] < r.W[k - 1] + fOff[k - 1] - 0.01f && !(r.FallId != null && r.FallId[k - 1] >= 0)) ys[k] = ys[k - 1];
                    // (at a mouth the river's level comes down to the sea's, 5 cm over it, and so does its bed, which land never
                    // goes below: water and sand at one height flickered in a comb, v124. A few centimetres of water over that
                    // sand, then: it covers the flat bed and stops where the sand rises.)
                    if (ys[k] < 0.12f) ys[k] = 0.12f;
                    if (RibbonDebug(r.X[k], r.Z[k]))
                        GD.Print($"[ribbon] {r.X[k]:0.0},{r.Z[k]:0.0} k {k}: level {r.W[k]:0.00} + form {fOff[k]:0.00}, fallen {Fallen(r.X[k], r.Z[k], lk):0.00}, perched {p:0.00}, kept {ys[k]:0.00}, width {r.Width[k]:0.0} x{fW[k]:0.00}");
                }
                float len3 = 0f;   // texture length along the water, falls included (no stretched curtain)
                for (int k = 0; k < r.Count; k++)
                {
                    if (k > 0)
                    {
                        float dl = r.Along[k] - r.Along[k - 1], dw = r.W[k - 1] - r.W[k];
                        len3 += MathF.Sqrt(dl * dl + dw * dw);
                    }
                    int a = Math.Max(0, k - 1), b = Math.Min(r.Count - 1, k + 1);
                    double tx = r.X[b] - r.X[a], tz = r.Z[b] - r.Z[a];
                    double tl = Math.Sqrt(tx * tx + tz * tz);
                    if (tl < 1e-6) { tx = 1; tz = 0; tl = 1; }
                    tx /= tl; tz /= tl;
                    double nx = -tz, nz = tx;                      // left of the flow (Unity xz)
                    // wider than the bed (the shader stops the water at the bed's wobbling edge), at least the narrowest
                    // bed a trickle gets (IslandHydrology.MinBedHalf 1.6 m: same formula in freshwater.gdshader)
                    float half = Math.Max(r.Width[k] * fW[k] * 0.5f * 1.45f, 1.75f);
                    float y = ys[k];
                    float hl = edgeOff[0, k], hr = edgeOff[1, k];
                    verts.Add(G(edgeX[0, k], y, edgeZ[0, k], ax, az));
                    verts.Add(G(edgeX[1, k], y, edgeZ[1, k], ax, az));
                    // Normal of the inclined ribbon (waterfalls face the viewer, not the sky).
                    var along = new Vector3((float)tx, -(r.W[a] - r.W[b]) / (float)Math.Max(tl, 1e-3), (float)-tz);
                    var across = new Vector3((float)nx, 0f, (float)-nz);
                    var nrm = along.Cross(across).Normalized();
                    if (nrm.Y < 0) nrm = -nrm;
                    norms.Add(nrm); norms.Add(nrm);
                    // COLOR.a in [0.51, 1]: river flag + visibility. Over a lake the ribbon fades out exactly
                    // where the lake surface fades in (same mask): one continuous water surface, no double layer.
                    hy.SampleGrid(r.X[k], r.Z[k], out _, out _, out float lmk, out _);
                    float rv = 1f - Smooth(0.55f, 0.9f, lmk);   // overlaps the lake fade-in (no half-transparent gap)
                    float toEnd = r.Along[r.Count - 1] - r.Along[k];
                    if (r0.ToSea && r.SeaFade > 0f) rv *= Smooth(0f, r.SeaFade, toEnd);                     // dissolves into the sea
                    // tributary: fades out under the main river only (fully visible up to its bank: below a confluence fall
                    // the pool's outflow vanished before it reached the river)
                    if (r0.JoinWidth > 0f) rv *= Smooth(r0.JoinWidth * 0.12f, r0.JoinWidth * 0.5f + 2f, toEnd);
                    // Below a fall the plunge pool disc carries the water: the ribbon fades out under it
                    // (the lip and the falling curtain stay).
                    if (r.FallId != null && r.FallId[k] >= 0)
                    {
                        var fl = hy.Falls[r.FallId[k]];
                        double lx = r.X[k] - fl.LipX, lz = r.Z[k] - fl.LipZ;
                        if (lx * fl.Tx + lz * fl.Tz > fl.Reach + 0.5)
                        {
                            double px = r.X[k] - fl.PoolX, pz = r.Z[k] - fl.PoolZ;
                            rv *= Smooth(fl.PoolR * 0.55f, fl.PoolR * 1.05f, (float)Math.Sqrt(px * px + pz * pz));
                        }
                    }
                    // (the trial: the slope steep over a riffle, level across a pool; COLOR.b its depth's factor, 0.02 + 0.15 x, under
                    // the plunge pools' 0.5 and the still water's 1: freshwater.gdshader)
                    // (the river's own slope: steepened by the form over each riffle it drew a waterfall's curtain on a step, v124,
                    // then rows of still white ledges across riffles, v125; the shader knows the riffles by their depth, COLOR.b)
                    var c = new Color(Math.Clamp(r.Slope[k], 0f, 1.5f) / 1.5f, r.Foam[k],
                                      r.Still ? 1f : IslandHydrology.TrialRivers ? 0.02f + 0.15f * fD[k] : 0f, 0.51f + 0.49f * rv);
                    cols.Add(c); cols.Add(c);
                    uv.Add(new Vector2(0.5f - hl / (2f * half), len3));
                    uv.Add(new Vector2(0.5f + hr / (2f * half), len3));
                    var w2 = new Vector2(r.Width[k] * fW[k], r.Along[r.Count - 1] - r.Along[k]);   // width, distance to end
                    uv2.Add(w2); uv2.Add(w2);
                    // CUSTOM1: the current there (Currents), read on the river itself by its distance along it
                    var (cd, ck, cx, ca) = cr != null ? cr.At(r0, r.Along[k] - shift) : (0f, 0f, 0f, 0f);
                    byte bd = (byte)Math.Round(Math.Clamp(cd, 0f, 1f) * 255f), bk = (byte)Math.Round((Math.Clamp(ck, -1f, 1f) + 1f) * 127.5f);
                    byte bx = (byte)Math.Round((Math.Clamp(cx, -1f, 1f) + 1f) * 127.5f), ba = (byte)Math.Round(Math.Clamp(ca, 0f, 1f) * 255f);
                    cus.Add(bd); cus.Add(bk); cus.Add(bx); cus.Add(ba);
                    cus.Add(bd); cus.Add(bk); cus.Add(bx); cus.Add(ba);
                }
                for (int k = 0; k < r.Count - 1; k++)
                {
                    int i0 = start + k * 2;
                    idx.Add(i0); idx.Add(i0 + 2); idx.Add(i0 + 1);
                    idx.Add(i0 + 1); idx.Add(i0 + 2); idx.Add(i0 + 3);
                }
            }
            return new MeshArrays { Vertices = verts.ToArray(), Normals = norms.ToArray(), Colors = cols.ToArray(), Uv = uv.ToArray(), Uv2 = uv2.ToArray(), Custom1 = cus.ToArray(), Indices = idx.ToArray() };
        }

        /// <summary>The current along one river (Currents), one value per point of the river line.</summary>
        public sealed class Current
        {
            public float[] Drift;    // 0..1: foam carried by the water
            public float[] Skew;     // -1..1: where the deep, fast thread runs (> 0: towards the right bank)
            public float[] ShearX;   // -1..1 across the water: the line where a tributary's water meets the river's
            public float[] ShearA;   // 0..1: how marked that line is

            /// <summary>The values at a distance along the river (between its points; its ends beyond them).</summary>
            public (float drift, float skew, float shearX, float shearA) At(RiverLine r, float along)
            {
                int n = r.Count;
                if (n == 0) return (0f, 0f, 0f, 0f);
                if (along <= r.Along[0]) return (Drift[0], Skew[0], ShearX[0], ShearA[0]);
                if (along >= r.Along[n - 1]) return (Drift[n - 1], Skew[n - 1], ShearX[n - 1], ShearA[n - 1]);
                int lo = 0, hi = n - 1;
                while (hi - lo > 1) { int mid = (lo + hi) >> 1; if (r.Along[mid] <= along) lo = mid; else hi = mid; }
                float t = (along - r.Along[lo]) / Math.Max(1e-3f, r.Along[hi] - r.Along[lo]);
                float L(float[] a) => a[lo] + (a[hi] - a[lo]) * t;
                // (the shear line's position: the stronger point's, not a blend of two lines)
                float sx = ShearA[lo] >= ShearA[hi] ? ShearX[lo] : ShearX[hi];
                return (L(Drift), L(Skew), sx, L(ShearA));
            }
        }

        /// <summary>
        /// The current of every river (freshwater.gdshader, CUSTOM1; phase3.md section 3.6, the player: « Poursuit »):
        ///  * the foam the water carries (Drift): made where it churns, under the falls (their curtains, pools and gorges),
        ///    in rapids, over riffles, at confluences, and carried downstream, thinning out over 100 m plus 8 times the
        ///    river's width (wide, slow rivers carry it further); a tributary hands its own on to the river it joins;
        ///  * bends (Skew): the fast, deep thread swings to the outer bank, a little after the bend's apex (the curvature
        ///    over the last 1.2 widths upstream), the inner bank shoals; the surface water runs towards the outer bank and
        ///    gathers floating foam there (helical flow, J. Thomson 1876). Less so in steep torrents;
        ///  * confluences (ShearX, ShearA): below a junction each river's water keeps to its own side for a while, a line of
        ///    foam where they meet (the shear layer, Best 1987), at the share of the channel the tributary's flow takes
        ///    (flows taken as the square of the widths), fading over 6 widths and 40 m.
        /// </summary>
        public static Dictionary<RiverLine, Current> Currents(IslandHydrology hy)
        {
            var res = new Dictionary<RiverLine, Current>();
            foreach (var r in hy.Rivers)
            {
                if (r.Still || r.Count < 2) continue;
                res[r] = new Current { Drift = new float[r.Count], Skew = new float[r.Count], ShearX = new float[r.Count], ShearA = new float[r.Count] };
            }
            static float Carry(float width) => 100f + 8f * width;
            // the foam each river makes itself, carried down it
            foreach (var (r, c) in res)
            {
                float d = 0f;
                for (int k = 0; k < r.Count; k++)
                {
                    float p = Math.Min(1.3f * r.Foam[k], 0.65f);   // rapids (and the white water below a fall: Hydrology.CutFall)
                    if (r.FallId != null && r.FallId[k] >= 0)
                    {
                        var f = hy.Falls[r.FallId[k]];
                        p = Math.Max(p, f.Kind == FallKind.CascadeStep ? Math.Clamp(0.25f + 0.04f * f.Height, 0.3f, 0.7f) : 1f);
                    }
                    if (IslandHydrology.TrialRivers && r.Slope[k] > 0.004f)
                    {
                        RiverForm.AtAlong(r, r.Along[k], out _, out float fd, out _, out _);
                        p = Math.Max(p, 0.16f * Math.Clamp((1f - fd) * 2.2f, 0f, 1f));   // a riffle breaking over its stones
                    }
                    if (k > 0) d *= MathF.Exp(-(r.Along[k] - r.Along[k - 1]) / Carry(r.Width[k]));
                    d = Math.Max(d, p);
                    c.Drift[k] = d;
                }
                // bends: the curvature over the last 1.2 widths (at least 20 m) upstream
                int lo = 0;
                double sum = 0;
                for (int k = 0; k < r.Count; k++)
                {
                    sum += r.Curv[k];
                    float win = Math.Max(20f, 1.2f * r.Width[k]);
                    while (lo < k && r.Along[k] - r.Along[lo] > win) { sum -= r.Curv[lo]; lo++; }
                    float kap = (float)(sum / (k - lo + 1));
                    float steep = Math.Clamp((r.Slope[k] - 0.08f) / 0.22f, 0f, 1f);
                    c.Skew[k] = Math.Clamp(1.5f * r.Width[k] * kap, -0.75f, 0.75f) * (1f - steep);
                }
            }
            // confluences: each tributary's end on the river it joins (found again by its place: the link is not kept with
            // the rivers), from the highest junction down, so that a tributary has its own tributaries' foam before it
            // hands it on
            const double C = 24.0;
            var cells = new Dictionary<(long, long), List<(RiverLine r, int k)>>();
            foreach (var (r, _) in res)
                for (int k = 0; k < r.Count; k++)
                {
                    var key = ((long)Math.Floor(r.X[k] / C), (long)Math.Floor(r.Z[k] / C));
                    if (!cells.TryGetValue(key, out var l)) cells[key] = l = new List<(RiverLine, int)>();
                    l.Add((r, k));
                }
            var joins = new List<(RiverLine t, RiverLine r, int k, float level)>();
            foreach (var (t, _) in res)
            {
                if (t.JoinWidth <= 0f || t.Count < 3) continue;
                int e = t.Count - 1;
                double reach = Math.Max(t.JoinWidth * 0.75 + 6.0, 12.0), best = reach * reach;
                RiverLine br = null; int bk = -1;
                long cx0 = (long)Math.Floor(t.X[e] / C), cz0 = (long)Math.Floor(t.Z[e] / C);
                int rad = (int)Math.Ceiling(reach / C);
                for (long gx = cx0 - rad; gx <= cx0 + rad; gx++)
                    for (long gz = cz0 - rad; gz <= cz0 + rad; gz++)
                    {
                        if (!cells.TryGetValue((gx, gz), out var l)) continue;
                        foreach (var (r, k) in l)
                        {
                            if (r == t) continue;
                            double dx = r.X[k] - t.X[e], dz = r.Z[k] - t.Z[e], d2 = dx * dx + dz * dz;
                            if (d2 < best) { best = d2; br = r; bk = k; }
                        }
                    }
                if (br != null) joins.Add((t, br, bk, t.W[e]));
            }
            joins.Sort((a, b) => b.level.CompareTo(a.level));
            foreach (var (t, r, k, _) in joins)
            {
                var ct = res[t]; var cm = res[r];
                int e = t.Count - 1;
                // the side it comes from: where a point of the tributary 2 widths back lies from the river's flow
                int b = e;
                while (b > 0 && t.Along[e] - t.Along[b] < Math.Max(2f * t.Width[e], 15f)) b--;
                int k0 = Math.Max(0, k - 1), k1 = Math.Min(r.Count - 1, k + 1);
                double fx = r.X[k1] - r.X[k0], fz = r.Z[k1] - r.Z[k0];
                double px = t.X[b] - r.X[k], pz = t.Z[b] - r.Z[k];
                float side = fx * pz - fz * px > 0 ? -1f : 1f;   // (left of the flow: the across coordinate's low side)
                // (the river's width just above the junction: its own flow; just below: both)
                float wt = t.Width[e], wu = Math.Max(r.Width[Math.Max(0, k - 2)], 0.5f), wd = Math.Max(r.Width[Math.Min(r.Count - 1, k + 2)], wu);
                float share = Math.Clamp(wt * wt / (wt * wt + wu * wu), 0.05f, 0.95f);
                float xs0 = side * (1f - 2f * share);
                float input = ct.Drift[e];
                float strength = Math.Clamp(0.3f + 0.5f * 2f * Math.Min(share, 1f - share) + 0.4f * input, 0f, 1f);
                float fade = 6f * wd + 40f;
                // its foam, and the churn where the two meet, carried down the river
                float d = Math.Max(cm.Drift[k], 0.8f * input + 0.15f * MathF.Sqrt(share));
                for (int q = k; q < r.Count; q++)
                {
                    if (q > k) d *= MathF.Exp(-(r.Along[q] - r.Along[q - 1]) / Carry(r.Width[q]));
                    float s = r.Along[q] - r.Along[k];
                    float a = strength * MathF.Exp(-s / fade);
                    if (a > cm.ShearA[q]) { cm.ShearA[q] = a; cm.ShearX[q] = xs0; }
                    if (d <= cm.Drift[q] && a < 0.02f) break;
                    cm.Drift[q] = Math.Max(cm.Drift[q], d);
                }
            }
            return res;
        }

        /// <summary>TD_RIBBONDBG="x,z,radius": the ribbon's level at its points near there, step by step (the probes).</summary>
        private static readonly double[] RibbonDbg = ParseRibbonDbg();
        private static double[] ParseRibbonDbg()
        {
            var e = System.Environment.GetEnvironmentVariable("TD_RIBBONDBG");
            if (string.IsNullOrEmpty(e)) return null;
            var v = e.Split(',');
            var ic = System.Globalization.CultureInfo.InvariantCulture;
            return new[] { double.Parse(v[0], ic), double.Parse(v[1], ic), double.Parse(v[2], ic) };
        }
        private static bool RibbonDebug(double x, double z) =>
            RibbonDbg != null && (x - RibbonDbg[0]) * (x - RibbonDbg[0]) + (z - RibbonDbg[1]) * (z - RibbonDbg[1]) < RibbonDbg[2] * RibbonDbg[2];

        private static RiverLine Decimate(RiverLine r, int stride)
        {
            if (stride <= 1 || r.Count < 3 * stride) return r;
            var keep = new List<int>();
            // Every point of a fall is kept: the curtain and the step stay sharp far away.
            for (int k = 0; k < r.Count; k++)
                if (k % stride == 0 || k == r.Count - 1 || (r.FallId != null && r.FallId[k] >= 0)) keep.Add(k);
            int cnt = keep.Count;
            var o = new RiverLine
            {
                X = new double[cnt], Z = new double[cnt], W = new float[cnt], Width = new float[cnt], Slope = new float[cnt],
                Foam = new float[cnt], Along = new float[cnt], Braid = new float[cnt], Curv = new float[cnt],
                Still = r.Still, ToSea = r.ToSea, JoinWidth = r.JoinWidth, SeaFade = r.SeaFade,
                FallId = r.FallId != null ? new short[cnt] : null,
            };
            for (int q = 0; q < cnt; q++)
            {
                int k = keep[q];
                o.X[q] = r.X[k]; o.Z[q] = r.Z[k]; o.W[q] = r.W[k]; o.Width[q] = r.Width[k];
                o.Slope[q] = r.Slope[k]; o.Foam[q] = r.Foam[k]; o.Along[q] = r.Along[k];
                if (o.FallId != null) o.FallId[q] = r.FallId[k];
            }
            return o;
        }

        /// <summary>
        /// A river that starts in a lake or ends in a lake / the sea is prolonged ~40 m into that water at
        /// its level: the ribbon's soft end then lies over the lake / sea instead of on the shore (where
        /// both surfaces were transparent and the bed showed dry between them).
        /// </summary>
        private static RiverLine ExtendIntoWater(IslandHydrology hy, RiverLine r)
        {
            if (r.Still || r.Count < 3) return r;
            bool InLake(double x, double z) => hy.SampleGrid(x, z, out _, out _, out float lm, out _) && lm > 0.4f;
            bool pre = InLake(r.X[0], r.Z[0]);
            int e = r.Count - 1;
            bool post = r.W[e] <= 0.1f || InLake(r.X[e], r.Z[e]);
            if (!pre && !post) return r;
            float extS = Math.Max(25f, r.Width[0] * 1.6f), extE = Math.Max(25f, r.Width[e] * 1.6f);
            if (r.ToSea) extE = Math.Max(60f, r.Width[e] * 2.5f);
            const int steps = 4;
            int np = (pre ? steps : 0), nq = (post ? steps : 0);
            int cnt = r.Count + np + nq;
            var o = new RiverLine
            {
                X = new double[cnt], Z = new double[cnt], W = new float[cnt], Width = new float[cnt], Slope = new float[cnt],
                Foam = new float[cnt], Along = new float[cnt], Braid = new float[cnt], Curv = new float[cnt], Still = r.Still, ToSea = r.ToSea,
                SeaFade = post && r.ToSea ? extE * 1.6f : 0f,
                FallId = r.FallId != null ? new short[cnt] : null,
            };
            if (o.FallId != null) Array.Fill(o.FallId, (short)-1);
            double sx = r.X[0] - r.X[Math.Min(2, e)], sz = r.Z[0] - r.Z[Math.Min(2, e)];
            double sl = Math.Max(1e-6, Math.Sqrt(sx * sx + sz * sz)); sx /= sl; sz /= sl;
            double ex = r.X[e] - r.X[Math.Max(0, e - 2)], ez = r.Z[e] - r.Z[Math.Max(0, e - 2)];
            double el = Math.Max(1e-6, Math.Sqrt(ex * ex + ez * ez)); ex /= el; ez /= el;
            int q = 0;
            for (int i = np; i >= 1; i--, q++)
            {
                double d = extS * i / steps;
                o.X[q] = r.X[0] + sx * d; o.Z[q] = r.Z[0] + sz * d; o.W[q] = r.W[0]; o.Width[q] = r.Width[0];
            }
            for (int k = 0; k < r.Count; k++, q++)
            {
                o.X[q] = r.X[k]; o.Z[q] = r.Z[k]; o.W[q] = r.W[k]; o.Width[q] = r.Width[k];
                o.Slope[q] = r.Slope[k]; o.Foam[q] = r.Foam[k];
                if (o.FallId != null) o.FallId[q] = r.FallId[k];
            }
            for (int i = 1; i <= nq; i++, q++)
            {
                double d = extE * i / steps;
                o.X[q] = r.X[e] + ex * d; o.Z[q] = r.Z[e] + ez * d; o.W[q] = r.W[e]; o.Width[q] = r.Width[e] * (1f + 0.15f * i);
            }
            for (int k = 1; k < cnt; k++)
            {
                double dx = o.X[k] - o.X[k - 1], dz = o.Z[k] - o.Z[k - 1];
                o.Along[k] = o.Along[k - 1] + (float)Math.Sqrt(dx * dx + dz * dz);
            }
            return o;
        }


        /// <summary>
        /// Lake surfaces on a fine mesh (~12 m) over the lake cells and their shore ring. Each vertex knows
        /// the FINAL terrain (rivers carved, fine detail): COLOR.g = visibility (0 where the ground rises
        /// above the water, and where a river leaving the lake already runs below the lake level, so the
        /// lake never floats over its outlet), COLOR.b = depth / 30 m.
        /// </summary>
        private static MeshArrays BuildLakes(IslandHydrology hy, double ax, double az)
        {
            if (hy.LakeLevels.Length == 0) return null;
            int n = hy.N;
            int S = Math.Clamp((int)Math.Round(hy.Cell / 12.0), 2, 6);
            double fc = hy.Cell / S;
            var field = TerrainSampler.GetField(hy.MinX, hy.MinZ, hy.MaxX, hy.MaxZ);
            var verts = new List<Vector3>();
            var cols = new List<Color>();
            var idx = new List<int>();
            var corner = new Dictionary<long, int>();
            var open = new HashSet<int>();
            int[] dx = { 1, -1, 0, 0, 1, 1, -1, -1 }, dz = { 0, 0, 1, -1, 1, -1, 1, -1 };
            for (int lake = 0; lake < hy.LakeLevels.Length; lake++)
            {
                float level = hy.LakeLevels[lake];
                ushort id = (ushort)(lake + 1);
                corner.Clear();
                var cells = new HashSet<int>();
                for (int c = 0; c < hy.Lake.Length; c++)
                {
                    if (hy.Lake[c] != id) continue;
                    cells.Add(c);
                    int x = c % n, z = c / n;
                    for (int k = 0; k < 8; k++)
                    {
                        int nx = x + dx[k], nz = z + dz[k];
                        if (nx >= 0 && nz >= 0 && nx < n && nz < n) cells.Add(nz * n + nx);
                    }
                }
                int V(long fi, long fj)
                {
                    long key = fj * ((long)n * S + 1) + fi;
                    if (corner.TryGetValue(key, out int vi)) return vi;
                    double x = hy.X0 + fi * fc, z = hy.Z0 + fj * fc;
                    // Open water (well inside the lake, deeper than 4 m on the grid): no terrain sampling.
                    hy.SampleGrid(x, z, out _, out _, out float lm0, out _, out float ln0, out float gh0);
                    if (lm0 > 0.999f)
                    {
                        float gi = SampleGridHeight(hy, x, z);
                        if (level - gi > 4f)
                        {
                            vi = verts.Count;
                            verts.Add(G(x, level, z, ax, az));
                            cols.Add(new Color(0f, 1f, Math.Clamp((level - gi) / 30f, 0f, 1f), 0f));
                            corner[key] = vi;
                            open.Add(vi);
                            return vi;
                        }
                    }
                    // Shoreline from the terrain WITHOUT river channels: a channel cut through the shore is
                    // filled by the river ribbon, not flooded by the lake.
                    float t = TerrainSampler.Sample(field, x, z, true, out _, out _, false);
                    float sd = level - t;
                    float vis = Smooth(-0.2f, 0.5f, sd);
                    hy.SampleGrid(x, z, out _, out _, out float lmk, out _);
                    // Outlet: where a river leaving the lake runs below the lake level, the lake surface bends
                    // down to the river surface (one continuous water sheet), visible only where it stays above
                    // the final (carved) terrain.
                    float y = level;
                    float tr = t;
                    hy.SampleRivers(x, z, ref tr, out _, out float wl);
                    // ... to where the ground comes up through it, as far as the lake's outline goes (the smoothed grid mask): faded
                    // out from the half of that outline on, the water of a steep shore ended up to 22 m over the ground (v161). Under a
                    // river's ribbon, fading in where that fades out.
                    vis *= float.IsNegativeInfinity(wl) ? Smooth(0.5f * TerrainSampler.LakeEdge, 0.05f, lmk) : Smooth(0.1f, 0.45f, lmk);
                    if (!float.IsNegativeInfinity(wl) && wl < level - 0.05f)
                    {
                        float tf = TerrainSampler.Sample(field, x, z, true, out _, out _, true);
                        y = wl;
                        vis = Smooth(-0.1f, 0.4f, wl - tf) * Smooth(0.02f, 0.3f, lmk);
                        sd = wl - tf;
                    }
                    vi = verts.Count;
                    verts.Add(G(x, y, z, ax, az));
                    cols.Add(new Color(0f, vis, Math.Clamp(Math.Max(0f, sd) / 30f, 0f, 1f), 0f));
                    corner[key] = vi;
                    return vi;
                }
                foreach (int c in cells)
                {
                    long i0 = (long)(c % n) * S, j0 = (long)(c / n) * S;
                    // Open water (all four corners deep inside the lake): one quad for the whole cell
                    // (the surface is flat there, no crack against finer shore quads).
                    {
                        int qa = V(i0, j0), qb = V(i0 + S, j0), qc = V(i0, j0 + S), qd = V(i0 + S, j0 + S);
                        if (open.Contains(qa) && open.Contains(qb) && open.Contains(qc) && open.Contains(qd))
                        {
                            idx.Add(qa); idx.Add(qc); idx.Add(qb);
                            idx.Add(qb); idx.Add(qc); idx.Add(qd);
                            continue;
                        }
                    }
                    for (int sj = 0; sj < S; sj++)
                        for (int si = 0; si < S; si++)
                        {
                            int a = V(i0 + si, j0 + sj), b = V(i0 + si + 1, j0 + sj);
                            int cc = V(i0 + si, j0 + sj + 1), d = V(i0 + si + 1, j0 + sj + 1);
                            // Fully hidden quads are dropped.
                            if (cols[a].G + cols[b].G + cols[cc].G + cols[d].G <= 0f) continue;
                            idx.Add(a); idx.Add(cc); idx.Add(b);
                            idx.Add(b); idx.Add(cc); idx.Add(d);
                        }
                }
            }
            var normals = new Vector3[verts.Count];
            Array.Fill(normals, Vector3.Up);
            return new MeshArrays { Vertices = verts.ToArray(), Normals = normals, Colors = cols.ToArray(), Custom1 = new byte[verts.Count * 4], Indices = idx.ToArray() };
        }

        private static float SampleGridHeight(IslandHydrology hy, double x, double z)
        {
            int n = hy.N;
            double fx = (x - hy.X0) / hy.Cell - 0.5, fz = (z - hy.Z0) / hy.Cell - 0.5;
            int i = Math.Clamp((int)fx, 0, n - 2), j = Math.Clamp((int)fz, 0, n - 2);
            float tx = (float)Math.Clamp(fx - i, 0, 1), tz = (float)Math.Clamp(fz - j, 0, 1);
            int c = j * n + i;
            float a = hy.Height[c] + (hy.Height[c + 1] - hy.Height[c]) * tx;
            float b = hy.Height[c + n] + (hy.Height[c + n + 1] - hy.Height[c + n]) * tx;
            return a + (b - a) * tz;
        }

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        /// <summary>
        /// Plunge pools: a disc of churning water at the pool level of each fall (river material, pool mode:
        /// COLOR.b = 0.5). COLOR.g = foam (white under the curtain), UV = metres from the foot of the fall,
        /// UV2 = (radius, distance to the ragged rim of the basin: < 0 outside, faded out there).
        /// </summary>
        private static MeshArrays BuildPools(IslandHydrology hy, double ax, double az)
        {
            int m = hy.Falls.Count;
            if (m == 0) return null;
            // Small pools (the steps of a run of cascades) on a coarser disc: hundreds of them per island.
            static (int seg, int rings) Res(in Waterfall f) => f.PoolR < 14f && f.Height < 20f ? (16, 3) : (32, 5);
            int total = 0;
            var start = new int[m];
            for (int i = 0; i < m; i++) { start[i] = total; var (sg, rg) = Res(hy.Falls[i]); total += 1 + sg * rg; }
            var verts = new Vector3[total];
            var norms = new Vector3[total];
            var cols = new Color[total];
            var uv = new Vector2[total];
            var uv2 = new Vector2[total];
            var idx = new List<int>(total * 6);
            for (int i = 0; i < m; i++)
            {
                var f = hy.Falls[i];
                var (Seg, Rings) = Res(f);
                int b = start[i];
                float R = f.PoolR * 1.18f + 2f, y = f.Bottom + 0.04f;
                void Set(int v, double x, double z, float rr)
                {
                    verts[v] = G(x, y, z, ax, az);
                    norms[v] = Vector3.Up;
                    double fx = x - f.FootX, fz = z - f.FootZ;
                    float dFoot = (float)Math.Sqrt(fx * fx + fz * fz);
                    cols[v] = new Color(0f, Math.Clamp(1.1f - dFoot / (f.PoolR * 1.1f), 0.2f, 1f), 0.5f, 1f);
                    uv[v] = new Vector2((float)fx, (float)-fz);
                    // The water stops at the basin wall (ragged like it): never a flat sheet over the gorge floor.
                    double cx = x - f.PoolX, cz = z - f.PoolZ;
                    uv2[v] = new Vector2(R, IslandHydrology.PoolRadiusAt(in f, x, z) - 0.6f - (float)Math.Sqrt(cx * cx + cz * cz));
                }
                Set(b, f.PoolX, f.PoolZ, 0f);
                for (int ring = 1; ring <= Rings; ring++)
                    for (int s = 0; s < Seg; s++)
                    {
                        double ang = s * Math.Tau / Seg;
                        float rr = R * ring / Rings;
                        Set(b + 1 + (ring - 1) * Seg + s, f.PoolX + Math.Cos(ang) * rr, f.PoolZ + Math.Sin(ang) * rr, rr);
                    }
                for (int s = 0; s < Seg; s++)
                {
                    int s1 = (s + 1) % Seg;
                    idx.Add(b); idx.Add(b + 1 + s1); idx.Add(b + 1 + s);
                }
                for (int ring = 1; ring < Rings; ring++)
                    for (int s = 0; s < Seg; s++)
                    {
                        int s1 = (s + 1) % Seg;
                        int a0 = b + 1 + (ring - 1) * Seg + s, a1 = b + 1 + (ring - 1) * Seg + s1;
                        int c0 = b + 1 + ring * Seg + s, c1 = b + 1 + ring * Seg + s1;
                        idx.Add(a0); idx.Add(a1); idx.Add(c0);
                        idx.Add(a1); idx.Add(c1); idx.Add(c0);
                    }
            }
            return new MeshArrays { Vertices = verts, Normals = norms, Colors = cols, Uv = uv, Uv2 = uv2, Custom1 = new byte[verts.Length * 4], Indices = idx.ToArray() };
        }

        private static MeshArrays BuildMist(IslandHydrology hy, double ax, double az)
        {
            int m = hy.Mists.Count;
            if (m == 0) return null;
            var verts = new Vector3[m * 4];
            var norms = new Vector3[m * 4];
            var uv = new Vector2[m * 4];
            var uv2 = new Vector2[m * 4];
            var idx = new int[m * 6];
            for (int i = 0; i < m; i++)
            {
                var p = hy.Mists[i];
                var c = G(p.X, p.Y, p.Z, ax, az);
                float phase = (float)((p.X * 0.013 + p.Z * 0.007) % 1.0);
                for (int k = 0; k < 4; k++)
                {
                    verts[i * 4 + k] = c;
                    norms[i * 4 + k] = Vector3.Up;
                    uv[i * 4 + k] = new Vector2(k & 1, k >> 1);
                    uv2[i * 4 + k] = new Vector2(p.Size, phase);
                }
                int b = i * 4;
                idx[i * 6 + 0] = b; idx[i * 6 + 1] = b + 1; idx[i * 6 + 2] = b + 2;
                idx[i * 6 + 3] = b + 1; idx[i * 6 + 4] = b + 3; idx[i * 6 + 5] = b + 2;
            }
            return new MeshArrays { Vertices = verts, Normals = norms, Uv = uv, Uv2 = uv2, Indices = idx };
        }
    }
}
