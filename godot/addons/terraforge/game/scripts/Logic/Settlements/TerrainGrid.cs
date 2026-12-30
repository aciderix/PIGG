using System;
using System.Numerics;

namespace TreasureDigger.Logic.Settlements
{
    /// <summary>
    /// The terrain of a settlement area sampled on a regular grid, in the plan's frame (metres, x east, y north,
    /// centred on a world point): heights, sea and fresh water. Missing is set when an island's hydrology was not
    /// ready (sample again later).
    /// </summary>
    public sealed class TerrainGrid
    {
        public readonly double OX, OZ;
        public readonly float Half, Cell;
        public readonly int N;
        public readonly float[] H;
        public readonly byte[] Water;   // 0 land, 1 sea, 2 river or lake
        public readonly bool Missing;

        public TerrainGrid(ITerrainSource src, double ox, double oz, float half, float cell)
        {
            OX = ox; OZ = oz; Half = half; Cell = cell;
            N = (int)MathF.Ceiling(2f * half / cell) + 1;
            H = new float[N * N];
            Water = new byte[N * N];
            src.Prepare(ox - half, oz - half, ox + half, oz + half);
            for (int j = 0; j < N; j++)
                for (int i = 0; i < N; i++)
                {
                    float h = src.Sample(ox - half + i * cell, oz - half + j * cell, out byte w, out bool miss);
                    if (miss) Missing = true;
                    H[j * N + i] = h;
                    Water[j * N + i] = w;
                }
        }

        public bool Inside(Vector2 p) => p.X > -Half && p.Y > -Half && p.X < Half && p.Y < Half;

        public float Height(Vector2 p)
        {
            float fx = Math.Clamp((p.X + Half) / Cell, 0f, N - 1.001f), fy = Math.Clamp((p.Y + Half) / Cell, 0f, N - 1.001f);
            int i = (int)fx, j = (int)fy;
            float tx = fx - i, ty = fy - j;
            int k = j * N + i;
            float a = H[k] + (H[k + 1] - H[k]) * tx, b = H[k + N] + (H[k + N + 1] - H[k + N]) * tx;
            return a + (b - a) * ty;
        }

        public byte WaterAt(Vector2 p)
        {
            int i = Math.Clamp((int)MathF.Round((p.X + Half) / Cell), 0, N - 1), j = Math.Clamp((int)MathF.Round((p.Y + Half) / Cell), 0, N - 1);
            return Water[j * N + i];
        }

        public bool Land(Vector2 p) => Inside(p) && WaterAt(p) == 0;

        /// <summary>How much of a disc is not dry land: its cells under water, or outside.</summary>
        public int Wet(Vector2 p, float r)
        {
            int n = 0, i0 = (int)MathF.Floor((p.X - r + Half) / Cell), i1 = (int)MathF.Ceiling((p.X + r + Half) / Cell);
            int j0 = (int)MathF.Floor((p.Y - r + Half) / Cell), j1 = (int)MathF.Ceiling((p.Y + r + Half) / Cell);
            for (int j = j0; j <= j1; j++)
                for (int i = i0; i <= i1; i++)
                {
                    float dx = i * Cell - Half - p.X, dy = j * Cell - Half - p.Y;
                    if (dx * dx + dy * dy > r * r) continue;
                    if (i < 0 || j < 0 || i >= N || j >= N || Water[j * N + i] != 0) n++;
                }
            return n;
        }

        /// <summary>Height gradient (rise per metre, x and y).</summary>
        public Vector2 Gradient(Vector2 p)
        {
            float e = Cell * 1.5f;
            return new Vector2(Height(p + new Vector2(e, 0)) - Height(p - new Vector2(e, 0)), Height(p + new Vector2(0, e)) - Height(p - new Vector2(0, e))) / (2f * e);
        }

        public float Slope(Vector2 p) => Gradient(p).Length();
    }
}
