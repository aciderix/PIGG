using System;
using System.IO;
using System.IO.Compression;
using System.Linq;

namespace TreasureDigger.Logic
{
    /// <summary>
    /// Disk cache of the island hydrology (erosion, rivers, lakes, glaciers: seconds of computation per
    /// island on a phone). Key: world seed, island cell, world scale, island parameters, <see cref="GenVersion"/> and
    /// a fingerprint of the relief (not the build: a new build that leaves the generation alone keeps the files).
    /// Gzip files in user://hydro_cache, the oldest removed beyond <see cref="MaxFiles"/>. Any read error ->
    /// recomputed.
    /// </summary>
    public static class HydroCache
    {
        public static string Dir;            // set on the main thread (user:// globalised)
        private const int Magic = 0x48594443; // "HYDC"
        private const int MaxFiles = 40;
        /// <summary>
        /// Generation version of the rivers, lakes and erosion: bump it whenever Hydrology.cs changes what it computes
        /// (or the file layout). Unlike a build id, a new build that leaves the generation alone keeps every island's
        /// hydrology (seconds to a minute each on a phone). Changes to the relief the rivers are traced on are caught
        /// on their own by <see cref="ReliefPrint"/>.
        /// </summary>
        // (19: every file written before is dropped: a relief changed in game could keep the rivers worked out for the
        // world before under the new world's name; HydrologySystem.RunJob, v137)
        public const string GenVersion = "hydro-23";   // 20: the waterfalls placed by the geology (v145); 21: the levels fitted to the other rivers' valleys, falls only where their pools are held (v148); 22: rivers no higher than the streams that join them, on their lakes' water (v161); 23: old arms drawn as the bends they were (v162)

        /// <summary>The island's cache file, named from the current world: named once, when its rivers are asked for (see
        /// HydrologySystem.RunJob), not when they are saved, by which time the world may have been made again.</summary>
        public static string PathFor(TerrainSampler.CellIsland isl)
        {
            if (Dir == null) return null;
            var s = IslandSystem.GetCurrentSeed();
            string key = $"{BitConverter.SingleToInt32Bits(s.x):x8}{BitConverter.SingleToInt32Bits(s.y):x8}_{isl.Gx}_{isl.Gz}_" +
                         $"{BitConverter.SingleToInt32Bits(TerrainSampler.HScale):x8}{BitConverter.SingleToInt32Bits(TerrainSampler.VScale):x8}_{IslandSystem.ParamsHash}_{GenVersion}_{ReliefPrint(isl)}" +
                         GenExperiments.HydroKey;   // (trials "pluie", "vallees"...: other rivers, never read as the normal ones)
            return System.IO.Path.Combine(Dir, key + ".bin");
        }

        /// <summary>Fingerprint of the island's relief as the hydrology sees it (9 samples, cm precision).</summary>
        private static string ReliefPrint(TerrainSampler.CellIsland isl)
        {
            double r = isl.RadiusWorld * 0.5;
            var f = TerrainSampler.GetField(isl.CenterX - r, isl.CenterZ - r, isl.CenterX + r, isl.CenterZ + r);
            ulong hsh = 1469598103934665603UL;
            for (int j = -1; j <= 1; j++)
                for (int i = -1; i <= 1; i++)
                {
                    float v = TerrainSampler.SampleHydroBase(f, isl.CenterX + i * r * 0.9, isl.CenterZ + j * r * 0.7, out _);
                    long q = (long)Math.Round(v * 100.0);
                    unchecked { hsh = (hsh ^ (ulong)q) * 1099511628211UL; }
                }
            // (an island with the trial relief: its whole content too, a small change of it moves no sample above)
            if (isl.Relief != null) unchecked { hsh = (hsh ^ isl.Relief.ContentHash) * 1099511628211UL; }
            return (hsh & 0xFFFFFFFFUL).ToString("x8");
        }

        /// <summary>Dev: TD_HYDRO_NOCACHE=1 recomputes every island (timings).</summary>
        private static readonly bool NoLoad = Environment.GetEnvironmentVariable("TD_HYDRO_NOCACHE") == "1";

        public static IslandHydrology TryLoad(TerrainSampler.CellIsland isl, string p)
        {
            if (Dir == null || NoLoad || p == null) return null;
            if (!File.Exists(p)) return null;
            try
            {
                using var fs = File.OpenRead(p);
                using var gz = new GZipStream(fs, CompressionMode.Decompress);
                using var r = new BinaryReader(new BufferedStream(gz, 1 << 16));
                if (r.ReadInt32() != Magic) return null;
                var hy = new IslandHydrology { Gx = r.ReadInt32(), Gz = r.ReadInt32() };
                if (hy.Gx != isl.Gx || hy.Gz != isl.Gz) return null;
                hy.HasFeatures = r.ReadBoolean();
                hy.N = r.ReadInt32();
                hy.X0 = r.ReadDouble(); hy.Z0 = r.ReadDouble(); hy.Cell = r.ReadDouble();
                hy.SnowLine = r.ReadSingle(); hy.MaxHeight = r.ReadSingle();
                hy.Stats = "cache: " + r.ReadString();
                hy.Delta = ReadFloats(r); hy.Height = ReadFloats(r); hy.LakeLevels = ReadFloats(r);
                hy.Ice = ReadBytes(r); hy.LakeNear = ReadBytes(r);
                int nl = r.ReadInt32();
                if (nl >= 0) { hy.Lake = new ushort[nl]; for (int i = 0; i < nl; i++) hy.Lake[i] = r.ReadUInt16(); }
                int nr = r.ReadInt32();
                for (int i = 0; i < nr; i++)
                {
                    var l = new RiverLine
                    {
                        X = ReadDoubles(r), Z = ReadDoubles(r), W = ReadFloats(r), Width = ReadFloats(r), Slope = ReadFloats(r),
                        Foam = ReadFloats(r), Along = ReadFloats(r), Braid = ReadFloats(r), Curv = ReadFloats(r),
                        Still = r.ReadBoolean(), JoinWidth = r.ReadSingle(), SeaFade = r.ReadSingle(), ToSea = r.ReadBoolean(),
                    };
                    l.Bed = ReadFloats(r); l.Orig = ReadFloats(r); l.FallId = ReadShorts(r);
                    hy.Rivers.Add(l);
                }
                int nm = r.ReadInt32();
                for (int i = 0; i < nm; i++) hy.Mists.Add(new MistPoint { X = r.ReadDouble(), Z = r.ReadDouble(), Y = r.ReadSingle(), Size = r.ReadSingle() });
                int nf = r.ReadInt32();
                for (int i = 0; i < nf; i++)
                    hy.Falls.Add(new Waterfall
                    {
                        LipX = r.ReadDouble(), LipZ = r.ReadDouble(), Tx = r.ReadDouble(), Tz = r.ReadDouble(),
                        FootX = r.ReadDouble(), FootZ = r.ReadDouble(), PoolX = r.ReadDouble(), PoolZ = r.ReadDouble(),
                        Top = r.ReadSingle(), Bottom = r.ReadSingle(), Width = r.ReadSingle(), PoolR = r.ReadSingle(), Reach = r.ReadSingle(),
                        Kind = r.ReadByte(),
                    });
                int nb = r.ReadInt32();
                for (int i = 0; i < nb; i++)
                    hy.Lobes.Add(new DeltaLobe { Cx = r.ReadDouble(), Cz = r.ReadDouble(), Tx = r.ReadDouble(), Tz = r.ReadDouble(), Ra = r.ReadSingle(), Rc = r.ReadSingle() });
                if (r.ReadInt32() != Magic) return null;
                if (hy.HasFeatures) hy.BuildSegments();
                File.SetLastWriteTimeUtc(p, DateTime.UtcNow);   // recently used: kept by the clean-up
                return hy;
            }
            catch (Exception e)
            {
                Godot.GD.Print($"[hydro] cache unreadable ({e.Message}), recomputing");
                return null;
            }
        }

        public static void Save(TerrainSampler.CellIsland isl, IslandHydrology hy, string p)
        {
            if (Dir == null || p == null) return;
            string tmp = p + ".tmp";
            try
            {
                Directory.CreateDirectory(Dir);
                using (var fs = File.Create(tmp))
                using (var gz = new GZipStream(fs, CompressionLevel.Fastest))
                using (var w = new BinaryWriter(new BufferedStream(gz, 1 << 16)))
                {
                    w.Write(Magic); w.Write(hy.Gx); w.Write(hy.Gz); w.Write(hy.HasFeatures); w.Write(hy.N);
                    w.Write(hy.X0); w.Write(hy.Z0); w.Write(hy.Cell); w.Write(hy.SnowLine); w.Write(hy.MaxHeight);
                    w.Write(hy.Stats ?? "");
                    WriteFloats(w, hy.Delta); WriteFloats(w, hy.Height); WriteFloats(w, hy.LakeLevels);
                    WriteBytes(w, hy.Ice); WriteBytes(w, hy.LakeNear);
                    w.Write(hy.Lake?.Length ?? -1);
                    if (hy.Lake != null) foreach (var v in hy.Lake) w.Write(v);
                    w.Write(hy.Rivers.Count);
                    foreach (var l in hy.Rivers)
                    {
                        WriteDoubles(w, l.X); WriteDoubles(w, l.Z); WriteFloats(w, l.W); WriteFloats(w, l.Width); WriteFloats(w, l.Slope);
                        WriteFloats(w, l.Foam); WriteFloats(w, l.Along); WriteFloats(w, l.Braid); WriteFloats(w, l.Curv);
                        w.Write(l.Still); w.Write(l.JoinWidth); w.Write(l.SeaFade); w.Write(l.ToSea);
                        WriteFloats(w, l.Bed); WriteFloats(w, l.Orig); WriteShorts(w, l.FallId);
                    }
                    w.Write(hy.Mists.Count);
                    foreach (var m in hy.Mists) { w.Write(m.X); w.Write(m.Z); w.Write(m.Y); w.Write(m.Size); }
                    w.Write(hy.Falls.Count);
                    foreach (var f in hy.Falls)
                    {
                        w.Write(f.LipX); w.Write(f.LipZ); w.Write(f.Tx); w.Write(f.Tz);
                        w.Write(f.FootX); w.Write(f.FootZ); w.Write(f.PoolX); w.Write(f.PoolZ);
                        w.Write(f.Top); w.Write(f.Bottom); w.Write(f.Width); w.Write(f.PoolR); w.Write(f.Reach);
                        w.Write(f.Kind);
                    }
                    w.Write(hy.Lobes.Count);
                    foreach (var b in hy.Lobes) { w.Write(b.Cx); w.Write(b.Cz); w.Write(b.Tx); w.Write(b.Tz); w.Write(b.Ra); w.Write(b.Rc); }
                    w.Write(Magic);
                }
                File.Move(tmp, p, true);
                Prune();
            }
            catch (Exception e)
            {
                Godot.GD.Print($"[hydro] cache not written: {e.Message}");
                try { if (File.Exists(tmp)) File.Delete(tmp); } catch { }
            }
        }

        private static void Prune()
        {
            var files = new DirectoryInfo(Dir).GetFiles("*.bin").OrderByDescending(f => f.LastWriteTimeUtc).ToArray();
            for (int i = MaxFiles; i < files.Length; i++) { try { files[i].Delete(); } catch { } }
        }

        private static void WriteShorts(BinaryWriter w, short[] a)
        {
            w.Write(a?.Length ?? -1);
            if (a == null) return;
            foreach (var v in a) w.Write(v);
        }

        private static short[] ReadShorts(BinaryReader r)
        {
            int n = r.ReadInt32();
            if (n < 0) return null;
            var a = new short[n];
            for (int i = 0; i < n; i++) a[i] = r.ReadInt16();
            return a;
        }

        private static void WriteFloats(BinaryWriter w, float[] a)
        {
            w.Write(a?.Length ?? -1);
            if (a == null) return;
            var b = new byte[a.Length * 4];
            Buffer.BlockCopy(a, 0, b, 0, b.Length);
            w.Write(b);
        }

        private static float[] ReadFloats(BinaryReader r)
        {
            int n = r.ReadInt32();
            if (n < 0) return null;
            var b = r.ReadBytes(n * 4);
            var a = new float[n];
            Buffer.BlockCopy(b, 0, a, 0, b.Length);
            return a;
        }

        private static void WriteDoubles(BinaryWriter w, double[] a)
        {
            w.Write(a?.Length ?? -1);
            if (a == null) return;
            var b = new byte[a.Length * 8];
            Buffer.BlockCopy(a, 0, b, 0, b.Length);
            w.Write(b);
        }

        private static double[] ReadDoubles(BinaryReader r)
        {
            int n = r.ReadInt32();
            if (n < 0) return null;
            var b = r.ReadBytes(n * 8);
            var a = new double[n];
            Buffer.BlockCopy(b, 0, a, 0, b.Length);
            return a;
        }

        private static void WriteBytes(BinaryWriter w, byte[] a)
        {
            w.Write(a?.Length ?? -1);
            if (a != null) w.Write(a);
        }

        private static byte[] ReadBytes(BinaryReader r)
        {
            int n = r.ReadInt32();
            return n < 0 ? null : r.ReadBytes(n);
        }
    }
}
