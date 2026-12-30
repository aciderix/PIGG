using System;
using System.Collections.Generic;

namespace TreasureDigger.Logic
{
    /// <summary>Heights of one quadtree terrain node (square of <see cref="Size"/> meters).</summary>
    public sealed class TerrainNodeData
    {
        public const byte NoIsland = 255;

        public double CenterX, CenterZ;   // world meters, Unity orientation
        public double Size;
        public int N;                     // quads per side
        public int Ring;                  // extra samples around the node
        public bool IsEmpty;              // nothing but flat sea floor
        public float MinHeight, MaxHeight;
        public float[] Heights;           // (N + 1 + 2 Ring)^2
        public byte[] Dominant;           // (N + 1)^2
        public IslandSurface[] Surfaces;
        public IslandSurface Default;
        public byte[] Ice, Wet, Bar;      // (N + 1)^2, glacier / river-bank / gravel-bar amount (null = none)
        public float[] Top;               // (N + 1)^2, rock walls cut per pixel (HydroInfo.CliffTop; null = none)
        public byte[] Place;              // (N + 1)^2 x 4, settlement ground: paved, way, field, bare (PlaceGrounds; null = none)
        public bool MissingHydro;         // built before its island's hydrology was ready
        public long[] MissingKeys;        // which islands (TerrainSampler.IslandKey)

        public int Stride => N + 1 + 2 * Ring;
        public double Spacing => Size / N;
        public float HeightAt(int x, int y) => Heights[(y + Ring) * Stride + (x + Ring)];
        public float IceAt(int x, int y) => Ice == null ? 0f : Ice[y * (N + 1) + x] / 255f;
        public float WetAt(int x, int y) => Wet == null ? 0f : Wet[y * (N + 1) + x] / 255f;
        public float BarAt(int x, int y) => Bar == null ? 0f : Bar[y * (N + 1) + x] / 255f;
        public float TopAt(int x, int y) => Top == null ? 0f : Top[y * (N + 1) + x];
        public byte PlaceAt(int x, int y, int k) => Place == null ? (byte)0 : Place[(y * (N + 1) + x) * 4 + k];

        private float _steep = -1f;

        /// <summary>What the game goes on reading once the node's mesh is made (its bounds, its steepest slope, what it waits for): its
        /// samples let go.</summary>
        public void KeepBounds()
        {
            _ = Steep;
            Heights = null; Dominant = null; Surfaces = null; Ice = Wet = Bar = null; Top = null; Place = null;
        }

        /// <summary>The steepest rise between two neighbouring samples of the node (m per m), worked out once.</summary>
        public float Steep
        {
            get
            {
                if (_steep >= 0f) return _steep;
                float best = 0f;
                if (Heights != null)
                {
                    float inv = (float)(1.0 / Spacing);
                    for (int y = 0; y < N; y++)
                        for (int x = 0; x < N; x++)
                        {
                            float h = HeightAt(x, y);
                            best = Math.Max(best, Math.Max(Math.Abs(HeightAt(x + 1, y) - h), Math.Abs(HeightAt(x, y + 1) - h)) * inv);
                        }
                }
                return _steep = best;
            }
        }

        public IslandSurface SurfaceAt(int x, int y)
        {
            byte d = Dominant[y * (N + 1) + x];
            return d == NoIsland ? Default : Surfaces[d];
        }
    }

    public static class TerrainBuilders
    {
        public const int NodeRing = 8;

        // ------------------------------------------------------------------ terrain nodes

        /// <summary>
        /// Settlements: the ground painted from their plans (per vertex, filtered to the vertex spacing), into a node's
        /// data; also for a node read back from the disk cache, which does not keep it (v82: the squares and streets of
        /// the port came back as grass on the player's phone, the second time the game was started).
        /// </summary>
        public static void PaintPlaces(TerrainNodeData data)
        {
            if (data == null) return;
            data.Place = null;
            if (!PlaceGrounds.Any) return;
            int n = data.N, w = n + 1;
            double spacing = data.Size / n;
            double x0 = data.CenterX - data.Size / 2, z0 = data.CenterZ - data.Size / 2;
            if (!PlaceGrounds.Overlaps(x0 - spacing, z0 - spacing, x0 + data.Size + spacing, z0 + data.Size + spacing)) return;
            var place = new byte[w * w * 4];
            Span<float> pc = stackalloc float[4];
            bool anyPlace = false;
            float inv2 = (float)(0.5 / spacing);
            for (int y = 0; y <= n; y++)
                for (int x = 0; x <= n; x++)
                {
                    PlaceGrounds.Sample(x0 + x * spacing, z0 + y * spacing, (float)spacing, pc);
                    // none on a cliff (a market square was painted on a rock face, v89): squares, streets and fields fade
                    // out from slopes of 24 degrees to 39 (the square still lay over the cliff's rounded edge at 35 to
                    // 50), yards from 35 to 50, paths from 50 to 61 (a path up a steep slope lost its paint at 35, v89;
                    // as place_paint per pixel)
                    float keepFlat = 1f, keep = 1f, keepWay = 1f;
                    if (data.Heights != null)
                    {
                        float sx = (data.HeightAt(x + 1, y) - data.HeightAt(x - 1, y)) * inv2;
                        float sz = (data.HeightAt(x, y + 1) - data.HeightAt(x, y - 1)) * inv2;
                        float sl = MathF.Sqrt(sx * sx + sz * sz);
                        keepFlat = 1f - Math.Clamp((sl - 0.45f) / 0.35f, 0f, 1f);
                        keep = 1f - Math.Clamp((sl - 0.7f) / 0.5f, 0f, 1f);
                        keepWay = 1f - Math.Clamp((sl - 1.2f) / 0.6f, 0f, 1f);
                    }
                    int o = (y * w + x) * 4;
                    for (int k = 0; k < 4; k++)
                    {
                        float kk = k == PlaceGround.Paved || k == PlaceGround.Field ? keepFlat : k == PlaceGround.Way ? keepWay : keep;
                        byte v = (byte)Math.Clamp(pc[k] * kk * 255f, 0f, 255f);
                        place[o + k] = v;
                        if (v > 0) anyPlace = true;
                    }
                }
            if (anyPlace) data.Place = place;
        }

        /// <summary>
        /// The settlements' paths cut into their slopes (PlaceGrounds.CarveAt) into a node's heights, ring included: after
        /// it was cached (the cache keeps the ground as it was, the places come later), before its mesh. The walker's
        /// ground does the same (WorldManager.TryGetGroundHeight).
        /// </summary>
        public static void CarvePlaces(TerrainNodeData data)
        {
            if (data?.Heights == null || !PlaceGrounds.Any) return;
            double spacing = data.Size / data.N;
            double x0 = data.CenterX - data.Size / 2, z0 = data.CenterZ - data.Size / 2;
            double pad = data.Ring * spacing;
            if (!PlaceGrounds.Overlaps(x0 - pad, z0 - pad, x0 + data.Size + pad, z0 + data.Size + pad)) return;
            int st = data.Stride;
            for (int y = -data.Ring; y <= data.N + data.Ring; y++)
                for (int x = -data.Ring; x <= data.N + data.Ring; x++)
                {
                    int o = (y + data.Ring) * st + (x + data.Ring);
                    float hv = PlaceGrounds.Adjust(x0 + x * spacing, z0 + y * spacing, data.Heights[o]);
                    if (hv == data.Heights[o]) continue;
                    data.Heights[o] = hv;
                    if (x >= 0 && y >= 0 && x <= data.N && y <= data.N)
                    {
                        data.MinHeight = Math.Min(data.MinHeight, data.Heights[o]);
                        data.MaxHeight = Math.Max(data.MaxHeight, data.Heights[o]);
                    }
                }
        }

        public static TerrainNodeData BuildNode(double cx, double cz, double size, int n)
        {
            int ring = NodeRing;
            double spacing = size / n;
            double minX = cx - size / 2 - ring * spacing, maxX = cx + size / 2 + ring * spacing;
            double minZ = cz - size / 2 - ring * spacing, maxZ = cz + size / 2 + ring * spacing;
            var field = TerrainSampler.GetField(minX, minZ, maxX, maxZ);
            var data = new TerrainNodeData
            {
                CenterX = cx, CenterZ = cz, Size = size, N = n, Ring = ring,
                Default = TerrainSampler.DefaultSurface,
                Surfaces = field.Surfaces,
                MinHeight = TerrainSampler.FloorDepth,
                MaxHeight = TerrainSampler.FloorDepth,
            };
            if (field.IsEmpty)
            {
                data.IsEmpty = true;
                return data;
            }

            int stride = n + 1 + 2 * ring;
            int w = n + 1;
            var heights = new float[stride * stride];
            var dominant = new byte[w * w];
            var ice = new byte[w * w];
            var wet = new byte[w * w];
            var barA = new byte[w * w];
            var topA = new float[w * w];
            bool anyHydro = false, missing = false;
            HashSet<long> missingKeys = null;
            float floor = TerrainSampler.FloorDepth;
            float min = float.MaxValue, max = float.MinValue;
            bool any = false;
            double x0 = cx - size / 2, z0 = cz - size / 2;
            // Coarse nodes dip to the rivers crossing a vertex's footprint (see IslandHydrology.RiverDip).
            bool dip = spacing > 3.0;
            float dipR = (float)(spacing * 0.75);
            TerrainSampler.LodSpacing = (float)spacing;
            try
            {
            for (int y = -ring; y <= n + ring; y++)
            {
                double z = z0 + y * spacing;
                for (int x = -ring; x <= n + ring; x++)
                {
                    double xx = x0 + x * spacing;
                    float h = TerrainSampler.Sample(field, xx, z, true, out int dom, out var hi);
                    float hGround = h;   // (before the coarse meshes' dip: the wet trace keeps the banks' wetness)
                    if (dip && dom >= 0 && h > 1f && field.Islands[dom].Hydro is { } hyd && hyd.RiverDip(xx, z, dipR, out float lvl) && lvl > 0.5f && lvl - 0.4f < h)
                    {
                        h = lvl - 0.4f;
                        hi.Wet = Math.Max(hi.Wet, 0.7f);   // a wet trace where the ribbon is too thin to see
                    }
                    heights[(y + ring) * stride + (x + ring)] = h;
                    if (hi.Missing)
                    {
                        missing = true;
                        (missingKeys ??= new HashSet<long>()).Add(hi.MissingKey);
                    }
                    if (x >= 0 && x <= n && y >= 0 && y <= n)
                    {
                        dominant[y * w + x] = dom < 0 ? TerrainNodeData.NoIsland : (byte)dom;
                        if (hi.Ice > 0f || hi.Wet > 0f || hi.Bar > 0f || hi.CliffTop != 0f)
                        {
                            ice[y * w + x] = (byte)(Math.Clamp(hi.Ice, 0f, 1f) * 255f);
                            wet[y * w + x] = (byte)(Math.Clamp(ShaderWetness(hi, hGround, xx, z), 0f, 1f) * 255f);
                            barA[y * w + x] = (byte)(Math.Clamp(hi.Bar, 0f, 1f) * 255f);
                            topA[y * w + x] = hi.CliffTop;
                            anyHydro = true;
                        }
                        if (h < min) min = h;
                        if (h > max) max = h;
                    }
                    if (h > floor + 0.05f) any = true;
                }
            }
            }
            finally { TerrainSampler.LodSpacing = 0f; }
            data.IsEmpty = !any;
            data.Heights = heights;
            // (painted by the caller, after the places' paths are cut into these heights: the paint fades out on the
            // cliffs, a path cut across one keeps it, v89)
            data.Dominant = dominant;
            if (anyHydro) { data.Ice = ice; data.Wet = wet; data.Bar = barA; data.Top = topA; }
            data.MissingHydro = missing;
            if (missingKeys != null) data.MissingKeys = new List<long>(missingKeys).ToArray();
            data.MinHeight = min;
            data.MaxHeight = max;
            return data;
        }

        /// <summary>
        /// The wetness the terrain shader reads, one byte per vertex: the banks' wetness scaled to 0..0.6 (the lush, darker
        /// grass along the rivers), then a ladder by the height over the river's water: 0.6 at 1.6 m above it, 1 a
        /// quarter of a metre under it. The shader lays out grass, a band of earth along the waterline and pebbles under
        /// the water from it (v73: the pebbles reached a third of the width past the water, straight into the grass; the
        /// player wanted earth between them). Only near the river (the banks' wetness above ~0.5); lakes alike, their
        /// shores by the mask alone.
        /// The river trial (v124, the player: rivers « qui se fondent pas dans le décor », « comme des canaux artificiels »)
        /// gives the band of earth a height of its own from place to place, at the scale of 5 and 14 m: a tall bank of bare
        /// earth here (up to 2.2 m: a fresh cut, a trampled ford), there the grass coming down to the water (its roots
        /// holding the bank: a quarter of the banks), the pebbles squeezed with it (0.4 m above the water where the band is
        /// tall, half its height where it is low).
        /// </summary>
        public static float ShaderWetness(in TerrainSampler.HydroInfo hi, float h, double x = 0.0, double z = 0.0)
        {
            float bank = 0.6f * hi.Wet;
            float wl = !float.IsNegativeInfinity(hi.WaterLevel) ? hi.WaterLevel : hi.BankLevel;
            if (float.IsNegativeInfinity(wl) || hi.Wet < 0.5f) return bank;
            if (IslandHydrology.TrialRivers && h > wl)
            {
                float n = 0.6f * TerrainSampler.ValueNoiseD(x / 14.0, z / 14.0, 7177u) + 0.4f * TerrainSampler.ValueNoiseD(x / 5.0, z / 5.0, 7193u);
                float top = 0.12f + 2.1f * Smooth(0.35f, 0.8f, n);   // (the earth band's top over the water: 0.12 to 2.2 m)
                float pt = Math.Min(0.4f, 0.5f * top);                // (the pebbles')
                float e = h - wl;
                // (those two where the shader's ladder has them: 0.4 and 1.4 m)
                h = wl + (e <= pt ? e * (0.4f / pt) : 0.4f + (e - pt) * (1.0f / (top - pt)));
            }
            float s = Smooth(wl + 1.6f, wl - 0.25f, h);
            // (the band of earth fades out with the banks' wetness, its outer edge as ragged as theirs; under the water and
            // just above it the pebbles hold whatever the wetness says)
            return Math.Max(bank, (0.6f + 0.4f * s) * Math.Max(Smooth(0.5f, 0.85f, hi.Wet), Smooth(0.3f, 0.9f, s)));
        }

        private static float Smooth(float a, float b, float v)
        {
            float t = Math.Clamp((v - a) / (b - a), 0f, 1f);
            return t * t * (3f - 2f * t);
        }

        // ------------------------------------------------------------------ water depth map

        /// <summary>
        /// Terrain heights (meters, clamped to +2 m) on a res x res grid of <paramref name="cell"/> meters
        /// starting at (minX, minZ) in world Unity coordinates; row index follows +Z (Unity).
        /// </summary>
        public static float[] BuildHeightMap(double minX, double minZ, int res, double cell)
        {
            var heights = new float[res * res];
            var field = TerrainSampler.GetField(minX, minZ, minX + res * cell, minZ + res * cell);
            float floor = TerrainSampler.FloorDepth;
            // Parallel rows: the water depth map must follow a fast-flying camera.
            var po = new System.Threading.Tasks.ParallelOptions { MaxDegreeOfParallelism = Math.Clamp(Environment.ProcessorCount / 2, 1, 3) };
            System.Threading.Tasks.Parallel.For(0, res, po, j =>
            {
                double z = minZ + (j + 0.5) * cell;
                for (int i = 0; i < res; i++)
                {
                    double x = minX + (i + 0.5) * cell;
                    float h = field.IsEmpty ? floor : TerrainSampler.Sample(field, x, z, false, out _);
                    if (PlaceGrounds.Any) h = PlaceGrounds.Adjust(x, z, h);
                    heights[j * res + i] = Math.Min(h, 2f);
                }
            });
            return heights;
        }

    }
}
