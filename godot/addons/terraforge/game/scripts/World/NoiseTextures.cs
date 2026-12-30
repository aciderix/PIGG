using System;
using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// Small procedural textures generated at startup (no asset files to import, nothing to download).
    /// </summary>
    public static class NoiseTextures
    {
        public const int LatticeSize = 512;

        private static uint Hash(uint x, uint y, uint seed)
        {
            unchecked
            {
                uint h = x * 0x8DA6B343u ^ y * 0xD8163841u ^ seed * 0xCB1AB31Fu;
                h ^= h >> 13;
                h *= 0x5BD1E995u;
                h ^= h >> 15;
                return h;
            }
        }

        private static float Hash01(int x, int y, uint seed) => Hash((uint)x, (uint)y, seed) / (float)uint.MaxValue;
        /// <summary>The hash's top byte (0..255), as the lattice texture holds it (VegetationPlacement.ForestReal's noise, v151).</summary>
        public static uint Hash8(uint x, uint y, uint seed) => Hash(x, y, seed) >> 24;

        /// <summary>
        /// Value-noise lattice, 4 independent channels (RGBA). Sampled with the
        /// "smoothstep-shifted UV + hardware bilinear" trick it gives smooth value noise for 4 fields
        /// in a single fetch (the Unity shader needed 4 sin() hashes per field).
        /// </summary>
        /// <summary>
        /// CPU copy of the GPU lookup "vnoise4" (terrain shader): smoothstepped bilinear interpolation of
        /// the lattice texture channel. CPU placement (forests) and GPU shading then agree exactly.
        /// </summary>
        public static float LatticeNoise(double x, double y, int channel, uint seed = 1337)
        {
            double fx0 = Math.Floor(x), fy0 = Math.Floor(y);
            int x0 = (int)((long)fx0 & (LatticeSize - 1)), y0 = (int)((long)fy0 & (LatticeSize - 1));
            int x1 = (x0 + 1) & (LatticeSize - 1), y1 = (y0 + 1) & (LatticeSize - 1);
            float fx = (float)(x - fx0), fy = (float)(y - fy0);
            fx = fx * fx * (3 - 2 * fx);
            fy = fy * fy * (3 - 2 * fy);
            uint s = seed + (uint)channel * 7919u;
            float v00 = (Hash((uint)x0, (uint)y0, s) >> 24) / 255f, v10 = (Hash((uint)x1, (uint)y0, s) >> 24) / 255f;
            float v01 = (Hash((uint)x0, (uint)y1, s) >> 24) / 255f, v11 = (Hash((uint)x1, (uint)y1, s) >> 24) / 255f;
            float a = v00 + (v10 - v00) * fx, b = v01 + (v11 - v01) * fx;
            return a + (b - a) * fy;
        }

        public static ImageTexture CreateLatticeNoise(uint seed = 1337)
        {
            var data = new byte[LatticeSize * LatticeSize * 4];
            for (int y = 0; y < LatticeSize; y++)
            {
                for (int x = 0; x < LatticeSize; x++)
                {
                    int i = (y * LatticeSize + x) * 4;
                    for (int c = 0; c < 4; c++)
                        data[i + c] = (byte)(Hash((uint)x, (uint)y, seed + (uint)c * 7919u) >> 24);
                }
            }
            var img = Image.CreateFromData(LatticeSize, LatticeSize, false, Image.Format.Rgba8, data);
            return ImageTexture.CreateFromImage(img);
        }

        private static float PeriodicValueNoise(float x, float y, int period, uint s)
        {
            int x0 = (int)Math.Floor(x), y0 = (int)Math.Floor(y);
            float fx = x - x0, fy = y - y0;
            fx = fx * fx * (3 - 2 * fx);
            fy = fy * fy * (3 - 2 * fy);
            int xa = ((x0 % period) + period) % period, xb = (xa + 1) % period;
            int ya = ((y0 % period) + period) % period, yb = (ya + 1) % period;
            float v00 = Hash01(xa, ya, s), v10 = Hash01(xb, ya, s);
            float v01 = Hash01(xa, yb, s), v11 = Hash01(xb, yb, s);
            float a = v00 + (v10 - v00) * fx;
            float b = v01 + (v11 - v01) * fx;
            return a + (b - a) * fy;
        }

        private static float[] PeriodicFbm(int size, int basePeriod, int octaves, uint seed, float persistence = 0.5f)
        {
            var h = new float[size * size];
            for (int y = 0; y < size; y++)
            {
                for (int x = 0; x < size; x++)
                {
                    float v = 0, amp = 0.5f, norm = 0;
                    int period = basePeriod;
                    for (int o = 0; o < octaves; o++)
                    {
                        float scale = (float)period / size;
                        v += amp * PeriodicValueNoise(x * scale, y * scale, period, seed + (uint)o * 17u);
                        norm += amp;
                        amp *= persistence;
                        period *= 2;
                    }
                    h[y * size + x] = v / norm;
                }
            }
            return h;
        }

        /// <summary>Tileable cellular (Worley) noise: distance to the nearest feature point, 0..1.</summary>
        private static float[] PeriodicWorley(int size, int cells, uint seed)
        {
            var result = new float[size * size];
            float cellSize = (float)size / cells;
            for (int y = 0; y < size; y++)
            {
                for (int x = 0; x < size; x++)
                {
                    float fx = x / cellSize, fy = y / cellSize;
                    int cx = (int)Math.Floor(fx), cy = (int)Math.Floor(fy);
                    float best = 10f;
                    for (int oy = -1; oy <= 1; oy++)
                    {
                        for (int ox = -1; ox <= 1; ox++)
                        {
                            int nx = cx + ox, ny = cy + oy;
                            int wx = ((nx % cells) + cells) % cells, wy = ((ny % cells) + cells) % cells;
                            float px = nx + Hash01(wx, wy, seed);
                            float py = ny + Hash01(wx, wy, seed + 101u);
                            float d = (px - fx) * (px - fx) + (py - fy) * (py - fy);
                            if (d < best) best = d;
                        }
                    }
                    result[y * size + x] = Math.Clamp((float)Math.Sqrt(best), 0f, 1f);
                }
            }
            return result;
        }

        private static void Slopes(float[] h, int size, int x, int y, float strength, out float sx, out float sy)
        {
            int xl = (x - 1 + size) % size, xr = (x + 1) % size;
            int yd = (y - 1 + size) % size, yu = (y + 1) % size;
            sx = (h[y * size + xr] - h[y * size + xl]) * size * strength;
            sy = (h[yu * size + x] - h[yd * size + x]) * size * strength;
        }

        private static byte ToByte(float v) => (byte)Math.Clamp((int)(v * 255f + 0.5f), 0, 255);

        /// <summary>
        /// Tileable wave detail texture for the water: RG = surface slope (encoded 0..1),
        /// B = soft noise used to break up the foam. Mipmapped (no shimmering at distance).
        /// </summary>
        public static ImageTexture CreateWaveTexture(int size = 256, uint seed = 4242)
        {
            var height = PeriodicFbm(size, 8, 5, seed);
            var soft = PeriodicFbm(size, 4, 4, seed + 991u);
            var bytes = new byte[size * size * 3];
            for (int y = 0; y < size; y++)
            {
                for (int x = 0; x < size; x++)
                {
                    Slopes(height, size, x, y, 0.06f, out float sx, out float sy);
                    int i = (y * size + x) * 3;
                    bytes[i] = ToByte(sx * 0.5f + 0.5f);
                    bytes[i + 1] = ToByte(sy * 0.5f + 0.5f);
                    bytes[i + 2] = ToByte(soft[y * size + x]);
                }
            }
            var img = Image.CreateFromData(size, size, false, Image.Format.Rgb8, bytes);
            img.GenerateMipmaps();
            return ImageTexture.CreateFromImage(img);
        }

        /// <summary>
        /// Bubbly foam pattern (inverted Worley + fbm), tileable, mipmapped. R = foam density.
        /// </summary>
        /// <summary>
        /// The waterfalls' curtains (v147, after CaptainProton42's GodotWaterfallShader, MIT): R = Worley cells (distance to
        /// the nearest point, 8 cells across), G = a finer layer (17 cells); tileable, mipmapped. Drawn out down the fall by
        /// freshwater.gdshader, the cells become ropes of falling water.
        /// </summary>
        public static ImageTexture CreateWorleyTexture(int size = 256, uint seed = 4242)
        {
            var w1 = PeriodicWorley(size, 8, seed);
            var w2 = PeriodicWorley(size, 17, seed + 77u);
            var bytes = new byte[size * size * 2];
            for (int i = 0; i < size * size; i++)
            {
                bytes[i * 2] = ToByte(w1[i]);
                bytes[i * 2 + 1] = ToByte(w2[i]);
            }
            var img = Image.CreateFromData(size, size, false, Image.Format.Rg8, bytes);
            img.GenerateMipmaps();
            return ImageTexture.CreateFromImage(img);
        }

        public static ImageTexture CreateFoamTexture(int size = 256, uint seed = 777)
        {
            var w1 = PeriodicWorley(size, 10, seed);
            var w2 = PeriodicWorley(size, 23, seed + 55u);
            var f = PeriodicFbm(size, 6, 4, seed + 9u);
            var bytes = new byte[size * size];
            for (int i = 0; i < bytes.Length; i++)
            {
                float cells = (1f - w1[i]) * 0.6f + (1f - w2[i]) * 0.4f;
                float v = Math.Clamp((cells - 0.35f) * 1.8f, 0f, 1f) * (0.55f + 0.9f * f[i]);
                bytes[i] = ToByte(Math.Clamp(v, 0f, 1f));
            }
            var img = Image.CreateFromData(size, size, false, Image.Format.R8, bytes);
            img.GenerateMipmaps();
            return ImageTexture.CreateFromImage(img);
        }

        /// <summary>
        /// Terrain micro-relief: RG = slopes of a bumpy tileable height field (grass clumps, pebbles),
        /// B = the height itself (cavity tint). Mipmapped.
        /// </summary>
        public static ImageTexture CreateDetailTexture(int size = 256, uint seed = 2024)
        {
            var bumps = PeriodicFbm(size, 16, 4, seed, 0.55f);
            var cells = PeriodicWorley(size, 24, seed + 3u);
            var h = new float[size * size];
            for (int i = 0; i < h.Length; i++) h[i] = bumps[i] * 0.7f + (1f - cells[i]) * 0.3f;
            var bytes = new byte[size * size * 3];
            for (int y = 0; y < size; y++)
            {
                for (int x = 0; x < size; x++)
                {
                    Slopes(h, size, x, y, 0.05f, out float sx, out float sy);
                    int i = (y * size + x) * 3;
                    bytes[i] = ToByte(sx * 0.5f + 0.5f);
                    bytes[i + 1] = ToByte(sy * 0.5f + 0.5f);
                    bytes[i + 2] = ToByte(h[y * size + x]);
                }
            }
            var img = Image.CreateFromData(size, size, false, Image.Format.Rgb8, bytes);
            img.GenerateMipmaps();
            return ImageTexture.CreateFromImage(img);
        }
    }
}
