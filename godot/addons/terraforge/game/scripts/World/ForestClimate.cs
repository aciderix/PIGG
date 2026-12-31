using System;
using System.Threading.Tasks;
using Godot;
using TerraForge.Logic;

namespace TerraForge.World
{
    /// <summary>
    /// (v152, the forest trial's modes; docs/essais/forets.md section 9) The forests' climate on the start island: the rain the
    /// trade wind brings (OrographicRain, the trial « pluie »'s model, its constants fitted on 65 real high islands of the
    /// trades: the windward side 1.3 to 3 times as wet as the leeward one, most of it between 500 and 1 000 m) as the forest's
    /// wetness, 0 (dry) to 1 (wet). On the 64 real high islands of WorldCover, the windward side has only 3 more points of
    /// forest than the leeward one (median; 14 or more on a quarter of them): the wetness changes the forest's density a
    /// little (x 0.85 to x 1.15) and its shade (drier: lighter and yellower; wetter: darker and bluer), not where it grows.
    /// Worked out once the island's hydrology is ready (its final heights), on a grid of 4 of its cells (240 m), bytes; the
    /// planting reads it as the shaders do (the global uniforms climate_tex and climate_rect, bilinear between texel centres);
    /// out of it, 0.5.
    /// </summary>
    public static class ForestClimate
    {
        public static bool On;
        public static int N;
        public static double X0, Z0, Cell;     // texel (i, j) centre = (X0 + (i + 0.5) Cell, Z0 + (j + 0.5) Cell), world (Unity) metres
        public static byte[] Wet;              // null until worked out
        private static Task<byte[]> _job;
        private static IslandHydrology _for;

        internal static void WaitForShutdown()
        {
            try { _job?.Wait(); }
            catch (AggregateException e) { GD.PrintErr(e.GetBaseException().Message); }
            _job = null;
            _for = null;
        }

        /// <summary>The wetness at a world point (0..1), as the shaders read the texture.</summary>
        public static float At(double x, double z)
        {
            var w = Wet;
            if (!On || w == null) return 0.5f;
            double fx = (x - X0) / Cell - 0.5, fz = (z - Z0) / Cell - 0.5;
            if (fx < -0.5 || fz < -0.5 || fx > N - 0.5 || fz > N - 0.5) return 0.5f;
            fx = Math.Clamp(fx, 0, N - 1.0001); fz = Math.Clamp(fz, 0, N - 1.0001);
            int i = (int)fx, j = (int)fz;
            float tx = (float)(fx - i), tz = (float)(fz - j);
            float V(int a, int b) => w[b * N + a] / 255f;
            float u = V(i, j) + (V(i + 1, j) - V(i, j)) * tx, v = V(i, j + 1) + (V(i + 1, j + 1) - V(i, j + 1)) * tx;
            return u + (v - u) * tz;
        }

        /// <summary>True while the start island's climate is being worked out: its trees wait for it (planted once, not twice).</summary>
        public static bool Pending => On && Wet == null && (_job != null || (IslandSystem.StartCell is { } sc
            && TerrainSampler.GetCellIsland(sc.gx, sc.gz)?.Hydro?.Height != null));

        /// <summary>The trees' density by the wetness (VegetationPlacement and tree_weights alike).</summary>
        public static float Density(float wet) => 0.85f + 0.3f * wet;

        /// <summary>Called on the vegetation's tick: starts the work when the start island's hydrology is ready, and once done
        /// sends the texture to the shaders; true when the wetness has just arrived (the trees to be planted again).</summary>
        public static bool Update(double shaderBaseX, double shaderBaseZ, ref Vector4 sentRect)
        {
            if (!On) return false;
            if (Wet == null && _job == null && IslandSystem.StartCell is { } sc)
            {
                var isl = TerrainSampler.GetCellIsland(sc.gx, sc.gz);
                var hy = isl?.Hydro;
                if (hy?.Height != null && hy.N > 8)
                {
                    _for = hy;
                    _job = Task.Run(() => WorldEngine.Climate(hy));
                }
            }
            bool arrived = false;
            if (_job != null && _job.IsCompleted)
            {
                if (_job.Status == TaskStatus.RanToCompletion && _job.Result != null)
                {
                    int k = 4;
                    Take(_for.X0, _for.Z0, _for.Cell * k, _for.N / k, _job.Result);
                    var img = Image.CreateFromData(N, N, false, Image.Format.L8, Wet);
                    RenderingServer.GlobalShaderParameterSet("climate_tex", ImageTexture.CreateFromImage(img));
                    arrived = true;
                }
                _job = null;
            }
            if (Wet != null)
            {
                // the shaders' frame: the world less ShaderBase (as place_rect)
                var rect = new Vector4((float)(X0 - shaderBaseX), (float)(Z0 - shaderBaseZ), (float)(1.0 / (N * Cell)), (float)(1.0 / (N * Cell)));
                if (rect != sentRect) { sentRect = rect; RenderingServer.GlobalShaderParameterSet("climate_rect", rect); }
            }
            return arrived;
        }

        /// <summary>The climate known from now on (null: the world made again), for the trees of both engines.</summary>
        public static void Take(double x0, double z0, double cell, int n, byte[] wet)
        {
            N = n; Cell = cell; X0 = x0; Z0 = z0;
            Wet = wet;
            Native.ForestClimate_Take(x0, z0, cell, n, wet);
        }

        internal static byte[] Work(IslandHydrology hy)
        {
            int n = hy.N;
            var own = new bool[n * n];
            for (int c = 0; c < own.Length; c++) own[c] = hy.Height[c] > 0.5f;
            var rain = OrographicRain.Compute(hy.Height, own, n, hy.Cell, Math.Max(1, System.Environment.ProcessorCount - 1));
            // 4 x 4 cells a texel (240 m: the rain is smooth over kilometres), the land's mean; the wetness from the rain
            // factor (the island's mean 1): 0.6 or less dry, 1.4 or more wet, the island's mean in the middle (on the Île
            // Mère the rain spans x 0.74 to x 1.35 between its 10th and 90th percentiles)
            int k = 4, m = n / k;
            var wet = new byte[m * m];
            for (int j = 0; j < m; j++)
                for (int i = 0; i < m; i++)
                {
                    double sum = 0; int cnt = 0;
                    for (int b = 0; b < k; b++)
                        for (int a = 0; a < k; a++)
                        {
                            int c = (j * k + b) * n + i * k + a;
                            if (own[c]) { sum += rain[c]; cnt++; }
                        }
                    double r = cnt > 0 ? sum / cnt : 1.0;
                    wet[j * m + i] = (byte)Math.Clamp(Math.Round((r - 0.6) / 0.8 * 255.0), 0, 255);
                }
            // (land only: a texel of sea next to the coast takes its land neighbours' value, so the coast reads no false dry band)
            for (int pass = 0; pass < 2; pass++)
                for (int j = 0; j < m; j++)
                    for (int i = 0; i < m; i++)
                    {
                        bool land = false;
                        for (int b = 0; b < k && !land; b++)
                            for (int a = 0; a < k && !land; a++) land = own[(j * k + b) * n + i * k + a];
                        if (land) continue;
                        int s = 0, c2 = 0;
                        for (int dj = -1; dj <= 1; dj++)
                            for (int di = -1; di <= 1; di++)
                            {
                                int ii = i + di, jj = j + dj;
                                if (ii < 0 || jj < 0 || ii >= m || jj >= m || (di == 0 && dj == 0)) continue;
                                s += wet[jj * m + ii]; c2++;
                            }
                        if (c2 > 0) wet[j * m + i] = (byte)(s / c2);
                    }
            var landWet = new System.Collections.Generic.List<byte>();
            for (int j = 0; j < m; j++)
                for (int i = 0; i < m; i++)
                    if (own[(j * k + k / 2) * n + i * k + k / 2]) landWet.Add(wet[j * m + i]);
            var lw = landWet.ToArray();
            GD.Print($"[climat] pluie de l'Île Mère ({m}x{m} à {hy.Cell * k:0} m) : humidité des terres p10/50/90 {Pct(lw, 0.1)}/{Pct(lw, 0.5)}/{Pct(lw, 0.9)} sur 255 "
                + $"(pluie x {0.6 + 0.8 * Pct(lw, 0.1) / 255.0:0.00} / {0.6 + 0.8 * Pct(lw, 0.5) / 255.0:0.00} / {0.6 + 0.8 * Pct(lw, 0.9) / 255.0:0.00} la moyenne de l'île)");
            return wet;
        }

        private static int Pct(byte[] a, double q)
        {
            if (a.Length == 0) return 0;
            var c = (byte[])a.Clone();
            Array.Sort(c);
            return c[(int)(q * (c.Length - 1))];
        }
    }
}
