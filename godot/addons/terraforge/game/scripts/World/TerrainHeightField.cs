using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// Terrain height texture around the camera, read by the water shader (water depth: lagoon
    /// colors, transparency, wave damping, shore foam). Computed on a worker thread straight from the
    /// terrain function and recentred when the camera moves away. Reading this small texture replaces
    /// a GPU depth-buffer read, which is expensive on mobile.
    /// Format: half-float heights in meters (filterable on GLES3/Vulkan): ~1 mm precision near the
    /// surface, which the thin shore foam needs (an 8-bit encoding gave 23 cm steps).
    /// </summary>
    public sealed class TerrainHeightField
    {
        public const int Resolution = 512;

        public ImageTexture Texture { get; }
        public float HeightMin { get; }
        public float HeightRange { get; }
        public double CellSize { get; }
        /// <summary>World (Unity) coordinates of the texture's minimum corner.</summary>
        public double MinX { get; private set; }
        public double MinZ { get; private set; }
        public bool HasData { get; private set; }
        public double Extent => Resolution * CellSize;

        public TerrainHeightField(float floorDepth, double cellSize)
        {
            CellSize = cellSize;
            HeightMin = 0f;   // shader decoding: h = r * range + min (identity for float data)
            HeightRange = 1f;
            var empty = new float[Resolution * Resolution];
            System.Array.Fill(empty, floorDepth);
            Texture = ImageTexture.CreateFromImage(Image.CreateFromData(Resolution, Resolution, false, Image.Format.Rh, ToHalfBytes(empty, false)));
            MinX = double.MaxValue;
            MinZ = double.MaxValue;
        }

        /// <summary>Snapped minimum corner for a texture centred on the given world point.</summary>
        public (double minX, double minZ) CornerFor(double worldX, double worldZ)
        {
            double snap = CellSize * 16;
            double cx = System.Math.Round(worldX / snap) * snap, cz = System.Math.Round(worldZ / snap) * snap;
            return (cx - Extent / 2, cz - Extent / 2);
        }

        public bool NeedsRecenter(double worldX, double worldZ) =>
            !HasData || System.Math.Abs(worldX - (MinX + Extent / 2)) > Extent * 0.25 || System.Math.Abs(worldZ - (MinZ + Extent / 2)) > Extent * 0.25;

        public void Apply(double minX, double minZ, float[] heights)
        {
            MinX = minX;
            MinZ = minZ;
            HasData = true;
            Texture.Update(Image.CreateFromData(Resolution, Resolution, false, Image.Format.Rh, ToHalfBytes(heights, true)));
        }

        /// <summary>Half-float bytes; optionally flips rows (texture rows follow Godot +Z = Unity -Z).</summary>
        private static byte[] ToHalfBytes(float[] values, bool flipRows)
        {
            var bytes = new byte[values.Length * 2];
            for (int j = 0; j < Resolution; j++)
            {
                int srcRow = flipRows ? Resolution - 1 - j : j;
                for (int i = 0; i < Resolution; i++)
                {
                    ushort hbits = System.BitConverter.HalfToUInt16Bits((System.Half)values[srcRow * Resolution + i]);
                    int o = (j * Resolution + i) * 2;
                    bytes[o] = (byte)(hbits & 0xFF);
                    bytes[o + 1] = (byte)(hbits >> 8);
                }
            }
            return bytes;
        }

        /// <summary>(min x, min z, size x, size z) in Godot coordinates relative to the floating origin.</summary>
        public Vector4 RectRelative(double originX, double originZ)
        {
            // Godot x = unity x - originX ; Godot z = -(unity z - originZ). The texture's first row is
            // at the Godot min z, i.e. the Unity max z.
            float gx = (float)(MinX - originX);
            float gz = (float)(-(MinZ + Extent - originZ));
            return new Vector4(gx, gz, (float)Extent, (float)Extent);
        }
    }
}
