using System;

namespace TreasureDigger.Logic
{
    /// <summary>Exact port of the Unity NoiseUtils (same LUT, same hash, same PRNG).</summary>
    public static class NoiseUtils
    {
        // Lookup table for Hermite interpolation (t^2 * (3 - 2t))
        private const int HERMITE_LUT_SIZE = 256;
        private static readonly float[] HERMITE_LUT;

        static NoiseUtils()
        {
            HERMITE_LUT = new float[HERMITE_LUT_SIZE + 1];
            for (int i = 0; i <= HERMITE_LUT_SIZE; i++)
            {
                float t = (float)i / HERMITE_LUT_SIZE;
                HERMITE_LUT[i] = t * t * (3 - 2 * t);
            }
        }

        private static float hermiteLUT(float t)
        {
            float index = t * HERMITE_LUT_SIZE;
            int i = Mathf.FloorToInt(index);
            if (i >= HERMITE_LUT_SIZE) return HERMITE_LUT[HERMITE_LUT_SIZE];
            float frac = index - i;
            return HERMITE_LUT[i] * (1 - frac) + HERMITE_LUT[i + 1] * frac;
        }

        public static float hash(float x, float y, WorldSeed noiseSeed)
        {
            float s = Mathf.Sin((x + noiseSeed.x) * 127.1f + (y + noiseSeed.y) * 311.7f) * 43758.5453123f;
            return s - Mathf.Floor(s);
        }

        // Godot port (speed, same values): the four lattice hashes of the last cells met, per thread. Terrain and
        // hydrology sample point after point along rows, and most noises here have lattice cells of hundreds of
        // metres to kilometres: neighbouring samples fall in the same cell and reuse its corners (each hash is a
        // sine of a large argument, ~4/5 of the island function's cost).
        private const int VnSlots = 512;
        [ThreadStatic] private static float[] _vnCache;   // per slot: xi, yi, seed x, seed y, h00, h10, h01, h11

        private static float[] NewVnCache()
        {
            var c = new float[VnSlots * 8];
            for (int i = 0; i < c.Length; i += 8) c[i] = float.NaN;   // never equal: empty slot
            return c;
        }

        public static float valueNoise(float x, float y, WorldSeed noiseSeed)
        {
            float xi = Mathf.Floor(x);
            float yi = Mathf.Floor(y);
            float xf = x - xi;
            float yf = y - yi;

            float u = hermiteLUT(xf);
            float v = hermiteLUT(yf);

            var c = _vnCache ??= NewVnCache();
            uint key = BitConverter.SingleToUInt32Bits(xi) * 0x9E3779B1u ^ BitConverter.SingleToUInt32Bits(yi) * 0x85EBCA77u
                     ^ BitConverter.SingleToUInt32Bits(noiseSeed.x) * 0xC2B2AE3Du ^ BitConverter.SingleToUInt32Bits(noiseSeed.y) * 0x27D4EB2Fu;
            int o = (int)((key ^ (key >> 15)) & (VnSlots - 1)) * 8;
            float h00, h10, h01, h11;
            if (c[o] == xi && c[o + 1] == yi && c[o + 2] == noiseSeed.x && c[o + 3] == noiseSeed.y)
            {
                h00 = c[o + 4]; h10 = c[o + 5]; h01 = c[o + 6]; h11 = c[o + 7];
            }
            else
            {
                h00 = hash(xi, yi, noiseSeed);
                h10 = hash(xi + 1, yi, noiseSeed);
                h01 = hash(xi, yi + 1, noiseSeed);
                h11 = hash(xi + 1, yi + 1, noiseSeed);
                c[o] = xi; c[o + 1] = yi; c[o + 2] = noiseSeed.x; c[o + 3] = noiseSeed.y;
                c[o + 4] = h00; c[o + 5] = h10; c[o + 6] = h01; c[o + 7] = h11;
            }

            float ab = Mathf.Lerp(h00, h10, u);
            float cd = Mathf.Lerp(h01, h11, u);

            return Mathf.Lerp(ab, cd, v);
        }

        public static float fractalNoise(
            float x, float z, WorldSeed noiseSeed,
            int octaves, float scale, float lacunarity, float persistence)
        {
            float total = 0;
            float frequency = scale;
            float amplitude = 1.0f;
            float maxValue = 0;

            for (int i = 0; i < octaves; i++)
            {
                WorldSeed octaveSeed = new WorldSeed(noiseSeed.x + i * 100.7f, noiseSeed.y + i * 73.3f);
                float noiseValue = valueNoise(x * frequency, z * frequency, octaveSeed);
                total += (noiseValue * 2.0f - 1.0f) * amplitude;
                maxValue += amplitude;
                amplitude *= persistence;
                frequency *= lacunarity;
            }

            return total / maxValue;
        }

        public static float hybridMultifractal(
            float x, float z, WorldSeed noiseSeed,
            float H, float lacunarity, int octaves, float offset, float gain)
        {
            float frequency = 1.0f;
            float signal = valueNoise(x * frequency, z * frequency, noiseSeed) + offset;
            signal *= Mathf.Pow(frequency, -H);
            float result = signal;
            float weight = signal;

            for (int i = 1; i < octaves; i++)
            {
                frequency *= lacunarity;
                signal = valueNoise(x * frequency, z * frequency, noiseSeed) + offset;
                signal *= Mathf.Pow(frequency, -H);
                signal *= weight;
                result += signal;
                weight = signal * gain;
                weight = Mathf.Clamp01(weight);
                if (weight <= 0.001f) break;
            }

            return Mathf.Clamp(result, 0.0f, 5.0f) / 5.0f;
        }

        public static float ridgedMultifractal(
            float x, float z, WorldSeed noiseSeed,
            float H, float lacunarity, int octaves, float offset = 1.0f, float gain = 0.9f)
        {
            float frequency = 1.0f;
            float result = 0.0f;
            float weight = 1.0f;

            for (int i = 0; i < octaves; i++)
            {
                WorldSeed octaveSeed = new WorldSeed(noiseSeed.x + i * 100.7f, noiseSeed.y + i * 73.3f);
                float signal = valueNoise(x * frequency, z * frequency, octaveSeed);
                signal = offset - Mathf.Abs(signal * 2.0f - 1.0f);
                signal *= signal;
                signal *= weight;
                result += signal * Mathf.Pow(frequency, -H);
                weight = Mathf.Clamp01(signal * gain);
                frequency *= lacunarity;
                if (weight <= 0.001f) break;
            }

            return Mathf.Clamp01(result);
        }

        /// <summary>
        /// Mulberry32-style PRNG, identical sequence to the Unity implementation
        /// (the state is advanced twice per call, as in the original code).
        /// </summary>
        public sealed class PRNG
        {
            private uint state;

            public PRNG(float seed)
            {
                state = FloatToUInt(seed);
            }

            /// <summary>
            /// Unity's "(uint)seed" on x64 wraps modulo 2^32 (conversion through a 64-bit register).
            /// .NET 9+ saturates instead, so the wrap is made explicit to stay runtime-independent.
            /// </summary>
            private static uint FloatToUInt(float f)
            {
                if (float.IsNaN(f) || float.IsInfinity(f)) return 0;
                double d = Math.Truncate((double)f);
                if (d >= long.MinValue && d <= long.MaxValue) return unchecked((uint)(long)d);
                return 0;
            }

            public float Next()
            {
                unchecked
                {
                    state = state + 0x6D2B79F5;
                    uint z = (state += 0x6D2B79F5);
                    z = (z ^ (z >> 15)) * (z | 1);
                    z ^= z + (z ^ (z >> 7)) * (z | 61);
                    return ((z ^ (z >> 14)) >> 0) / 4294967296f;
                }
            }
        }
    }
}
