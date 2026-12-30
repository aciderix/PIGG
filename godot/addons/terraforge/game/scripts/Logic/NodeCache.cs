using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Threading;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Disk cache of terrain node data (heights, surfaces, glaciers / river banks / bars): sampling the
    /// relief is most of the loading time, and a revisited place (the start area on every launch) is read
    /// back in a fraction of it. Same keying as <see cref="HydroCache"/> (seed, scale, build) plus the
    /// node's centre, size and resolution; nodes built before their island's rivers are not stored.
    /// </summary>
    public static class NodeCache
    {
        public static string Dir;
        private const int Magic = 0x4E4F4443; // "NODC"
        private const int MaxFiles = 4000;
        private static readonly string Build = BuildId();
        /// <summary>This build of the game: another one works its nodes out again.</summary>
        internal static string BuildId() => typeof(NodeCache).Assembly.ManifestModule.ModuleVersionId.ToString("N").Substring(0, 12);
        private static int _writes;

        /// <summary>The node's cache file, named from the current world. Named once, before the node is built (see
        /// WorldManager.NodeJob): named when saved, a node built for the world before the « Relief » button was pressed
        /// was kept under the new world's name and came back there as a rectangle of the other relief (v136).</summary>
        public static string PathFor(double cx, double cz, double size, int n)
        {
            if (Dir == null) return null;
            var s = IslandSystem.GetCurrentSeed();
            string key = $"{BitConverter.SingleToInt32Bits(s.x):x8}{BitConverter.SingleToInt32Bits(s.y):x8}_{BitConverter.SingleToInt32Bits(TerrainSampler.HScale):x8}" +
                         $"_{(long)Math.Round(cx)}_{(long)Math.Round(cz)}_{(long)Math.Round(size)}_{n}_{IslandSystem.ParamsHash}_{Build}{GenExperiments.CacheKey}";
            return Path.Combine(Dir, key + ".bin");
        }

        public static TerrainNodeData TryLoad(string p)
        {
            if (Dir == null || p == null) return null;
            if (!File.Exists(p)) return null;
            try
            {
                using var fs = File.OpenRead(p);
                using var gz = new GZipStream(fs, CompressionMode.Decompress);
                using var r = new BinaryReader(new BufferedStream(gz, 1 << 15));
                if (r.ReadInt32() != Magic) return null;
                var d = new TerrainNodeData
                {
                    CenterX = r.ReadDouble(), CenterZ = r.ReadDouble(), Size = r.ReadDouble(), N = r.ReadInt32(), Ring = r.ReadInt32(),
                    IsEmpty = r.ReadBoolean(), MinHeight = r.ReadSingle(), MaxHeight = r.ReadSingle(),
                };
                int nh = r.ReadInt32();
                if (nh >= 0) { var b = r.ReadBytes(nh * 4); d.Heights = new float[nh]; Buffer.BlockCopy(b, 0, d.Heights, 0, b.Length); }
                d.Dominant = Bytes(r);
                int ns = r.ReadInt32();
                if (ns >= 0) { d.Surfaces = new IslandSurface[ns]; for (int i = 0; i < ns; i++) d.Surfaces[i] = Surface(r); }
                d.Default = Surface(r);
                d.Ice = Bytes(r); d.Wet = Bytes(r); d.Bar = Bytes(r); d.Top = Floats(r);
                if (r.ReadInt32() != Magic) return null;
                return d;
            }
            catch { return null; }
        }

        public static void Save(TerrainNodeData d, string p)
        {
            if (Dir == null || p == null || d == null || d.MissingHydro) return;
            string tmp = p + "." + Environment.CurrentManagedThreadId + ".tmp";
            try
            {
                Directory.CreateDirectory(Dir);
                using (var fs = File.Create(tmp))
                using (var gz = new GZipStream(fs, CompressionLevel.Fastest))
                using (var w = new BinaryWriter(new BufferedStream(gz, 1 << 15)))
                {
                    w.Write(Magic);
                    w.Write(d.CenterX); w.Write(d.CenterZ); w.Write(d.Size); w.Write(d.N); w.Write(d.Ring);
                    w.Write(d.IsEmpty); w.Write(d.MinHeight); w.Write(d.MaxHeight);
                    w.Write(d.Heights?.Length ?? -1);
                    if (d.Heights != null) { var b = new byte[d.Heights.Length * 4]; Buffer.BlockCopy(d.Heights, 0, b, 0, b.Length); w.Write(b); }
                    Bytes(w, d.Dominant);
                    w.Write(d.Surfaces?.Length ?? -1);
                    if (d.Surfaces != null) foreach (var s in d.Surfaces) Surface(w, s);
                    Surface(w, d.Default);
                    Bytes(w, d.Ice); Bytes(w, d.Wet); Bytes(w, d.Bar); Floats(w, d.Top);
                    w.Write(Magic);
                }
                File.Move(tmp, p, true);
                if (Interlocked.Increment(ref _writes) % 500 == 0) Prune();
            }
            catch { try { if (File.Exists(tmp)) File.Delete(tmp); } catch { } }
        }

        private static void Prune()
        {
            try
            {
                var files = new DirectoryInfo(Dir).GetFiles("*.bin").OrderByDescending(f => f.LastWriteTimeUtc).ToArray();
                for (int i = MaxFiles; i < files.Length; i++) { try { files[i].Delete(); } catch { } }
            }
            catch { }
        }

        private static byte[] Bytes(BinaryReader r) { int n = r.ReadInt32(); return n < 0 ? null : r.ReadBytes(n); }
        private static void Bytes(BinaryWriter w, byte[] a) { w.Write(a?.Length ?? -1); if (a != null) w.Write(a); }
        private static float[] Floats(BinaryReader r)
        {
            int n = r.ReadInt32();
            if (n < 0) return null;
            var b = r.ReadBytes(n * 4); var a = new float[n]; Buffer.BlockCopy(b, 0, a, 0, b.Length); return a;
        }
        private static void Floats(BinaryWriter w, float[] a)
        {
            w.Write(a?.Length ?? -1);
            if (a != null) { var b = new byte[a.Length * 4]; Buffer.BlockCopy(a, 0, b, 0, b.Length); w.Write(b); }
        }

        private static IslandSurface Surface(BinaryReader r) => new IslandSurface
        {
            stepHeight = r.ReadSingle(), beachScale = r.ReadSingle(), vegetationHeight = r.ReadSingle(), maxHexHeight = r.ReadSingle(),
            grassThresh = r.ReadSingle(), maxSlope = r.ReadSingle(), sandbank = r.ReadBoolean(),
        };

        private static void Surface(BinaryWriter w, IslandSurface s)
        {
            w.Write(s.stepHeight); w.Write(s.beachScale); w.Write(s.vegetationHeight); w.Write(s.maxHexHeight);
            w.Write(s.grassThresh); w.Write(s.maxSlope); w.Write(s.sandbank);
        }
    }
}
