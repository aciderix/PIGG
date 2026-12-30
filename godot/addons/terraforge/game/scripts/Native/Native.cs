using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using Godot;
using TerraForge.World;

namespace TerraForge.Logic
{
    /// <summary>
    /// The Rust engine (rust/, docs/RUST.md): the same generation and loading as this C#, from which tools/cs2rs carries it over,
    /// several times faster on the phone. The game asks it first; where it is absent (not built, TD_RUST=0, the « Moteur » button) or
    /// stops on an error, the C# does the work, as before. The world is set on both sides at once (<see cref="World"/>).
    /// </summary>
    public static unsafe partial class Native
    {
        private static delegate* unmanaged[Cdecl]<int, byte*, long, byte**, long*, long*, int> _call;
        private static delegate* unmanaged[Cdecl]<byte*, long, long, void> _free;
        private static GodotObject _lib;
        private const int Version = 3, INFO = 1000, WORLD = 1001, EPOCH = 1002, HYDRO = 1003, RELIEF = 1004, POLL = 1005, STOP = 1006, MESHES = 1007, ARRAYS = 1008;

        /// <summary>The library is there and answers.</summary>
        public static bool Present { get; private set; }
        /// <summary>The player's choice (the « Moteur » button, kept: GameSettings.RustEngine; TD_RUST=0). Not wanted when the game starts, it
        /// is not loaded: it would follow the world for nothing.</summary>
        public static bool Wanted = System.Environment.GetEnvironmentVariable("TD_RUST") != "0";
        public static bool On => Present && Wanted;
        /// <summary>Why it is not there, for the report.</summary>
        public static string Why = "pas chargé";

        /// <summary>Calls that stopped (their work done by the C# instead), the last one's reason.</summary>
        public static long Stops;
        public static string LastStop;

        /// <summary>For the performance report: how many jobs of a kind each engine did, the time they took (all the threads together), for
        /// the Rust one the time to take its results over.</summary>
        internal sealed class Tally { public long N, Ticks, ReadTicks; }
        private static readonly System.Collections.Concurrent.ConcurrentDictionary<(string what, bool rust), Tally> Tallies = new();
        private static Tally Of(string what, bool rust) => Tallies.GetOrAdd((what, rust), _ => new Tally());
        public static void Note(string what, bool rust, long since)
        {
            var t = Of(what, rust);
            Interlocked.Increment(ref t.N); Interlocked.Add(ref t.Ticks, Stopwatch.GetTimestamp() - since);
        }

        private static readonly Dictionary<string, string> Kinds = new()
        {
            ["Node"] = "terrain", ["Cells"] = "cases à creuser", ["Depths"] = "fonds marins", ["Water"] = "eau douce", ["Plants"] = "plantes", ["Climate"] = "climat", ["Wild"] = "nature", ["WildMesh"] = "nature, maillages",
            ["Hunt"] = "piste", ["MapTile"] = "carte", ["Sites"] = "sites", ["Place"] = "lieux", ["Chunk"] = "villes, maillages", ["Casters"] = "ombres", ["Inside"] = "intérieurs", ["rivières"] = "rivières", ["relief"] = "relief",
        };

        /// <summary>The engines' lines of the report.</summary>
        public static string Report()
        {
            var sb = new StringBuilder($"Moteur : {(On ? "Rust" : "C#")} ({(Present ? Why + (Wanted ? "" : ", arrêté par le bouton") : Why)}){(Stops > 0 ? $" · {Stops} travaux arrêtés, faits par le C# ({LastStop})" : "")}");
            foreach (bool rust in new[] { true, false })
            {
                var l = new List<(double s, string t)>();
                foreach (var (k, v) in Tallies)
                {
                    string w = k.what.StartsWith("EngineWork_") ? k.what.Substring(11) : k.what;
                    if (k.rust != rust || !Kinds.TryGetValue(w, out string name)) continue;
                    double ms = v.Ticks * 1000.0 / Stopwatch.Frequency;
                    double read = v.ReadTicks * 1000.0 / Stopwatch.Frequency;
                    l.Add((ms, $"{name} {v.N} × {ms / Math.Max(1, v.N):0.0} ms{(read / Math.Max(1, v.N) >= 0.1 ? $" (+{read / v.N:0.0})" : "")}"));
                }
                if (l.Count == 0) continue;
                l.Sort((a, b) => b.s.CompareTo(a.s));
                double all = 0; foreach (var x in l) all += x.s;
                sb.Append($"\n  travaux {(rust ? "Rust" : "C#")} ({all / 1000:0} s de calcul) : {string.Join(" · ", l.ConvertAll(x => x.t))}");
            }
            return sb.ToString();
        }

        // A start it did not survive (a fault in native code ends the process, nothing to catch): a file on the phone counts the starts begun
        // with it and not seen through (Began, SeenThrough). After two in a row the C# takes over, until the « Moteur » button asks for it again.
        private const int LostStarts = 2;
        private static readonly bool Watched = OS.HasFeature("android") || System.Environment.GetEnvironmentVariable("TD_RUST_WATCH") == "1";
        private static string WatchFile => System.IO.Path.Combine(OS.GetUserDataDir(), "moteur_rust_departs.txt");
        private static bool _seenThrough;
        /// <summary>Left aside at this start, the last two having ended before their time with it.</summary>
        public static bool Blocked { get; private set; }

        private static bool Begin()
        {
            if (!Watched) return true;
            int lost = 0;
            try { if (System.IO.File.Exists(WatchFile)) int.TryParse(System.IO.File.ReadAllText(WatchFile), out lost); } catch (Exception) { }
            if (lost >= LostStarts) { Blocked = true; Why = $"écarté : {lost} lancements de suite arrêtés avec lui"; return false; }
            try { System.IO.File.WriteAllText(WatchFile, (lost + 1).ToString()); } catch (Exception) { }
            return true;
        }

        /// <summary>The game is there and well (a minute after its loading), or left by the player: this start counts for nothing.</summary>
        public static void SeenThrough()
        {
            if (_seenThrough || !Watched || !Present) return;
            _seenThrough = true;
            try { System.IO.File.Delete(WatchFile); } catch (Exception) { }
        }

        /// <summary>The player asks for it, or for the C#.</summary>
        public static void Choose(bool rust)
        {
            Wanted = rust;
            if (!rust || !Blocked) return;
            Blocked = false; Why = "choisi";
            try { System.IO.File.Delete(WatchFile); } catch (Exception) { }
        }

        /// <summary>Finds the extension (main thread, once, before the world is set).</summary>
        public static void Load()
        {
            if (Present) return;
            if (!Wanted) { Why = "choisi"; return; }
            try
            {
                if (!ClassDB.ClassExists("TerraForgeNative")) { Why = "bibliothèque absente"; return; }
                if (!Begin()) return;
                _lib = ClassDB.Instantiate("TerraForgeNative").AsGodotObject();
                long[] f = _lib.Call("api").AsInt64Array();
                _call = (delegate* unmanaged[Cdecl]<int, byte*, long, byte**, long*, long*, int>)f[0];
                _free = (delegate* unmanaged[Cdecl]<byte*, long, long, void>)f[1];
                var w = new Out(8);
                if (!Call(INFO, ref w, "info", out var r)) { Why = "ne répond pas"; return; }
                int version = r.I32();
                string arch = r.Str();
                int[] sizes = r.Bulk<int>();
                r.Free();
                if (version != Version) { Why = $"version {version} au lieu de {Version}"; return; }
                if (!sizes.AsSpan().SequenceEqual(Sizes)) { Why = "structures différentes (à recompiler : terraforge rust)"; return; }
                Why = arch;
                Present = true;
                // (the doors it numbers apart from the C#'s)
                KitDoor_Restart(8_000_000);
            }
            catch (Exception e) { Why = e.Message; }
            finally { if (!Present) GD.Print($"[rust] moteur C# : {Why}"); }
        }

        /// <summary>One call: false if it stopped (its reason logged once per name), the C# then does the work.</summary>
        private static bool Call(int id, ref Out w, string name, out In r)
        {
            // (absent, or not asked to load yet: the C# does it)
            if (_call == null) { r = default; return false; }
            long t = Stopwatch.GetTimestamp();
            byte* o; long n, cap; int code;
            fixed (byte* p = w.B) code = _call(id, p, w.N, &o, &n, &cap);
            r = new In(o, n, cap) { For = Of(name, true) };
            if (code == 0) { Note(name, true, t); r.Since = Stopwatch.GetTimestamp(); return true; }
            string why = code == 1 ? Encoding.UTF8.GetString(o, (int)n) : "inconnu du moteur";
            r.Free();
            // (a world made again under way: neither side's fault)
            if (!why.StartsWith("StaleWorldException")) Stopped(name, why);
            return false;
        }

        private static void Stopped(string name, string why)
        {
            Interlocked.Increment(ref Stops);
            LastStop = $"{name} : {why}";
            if (Stops <= 20) GD.PrintErr($"[rust] {name} : {why} (fait par le C#)");
        }

        /// <summary>The engine has answered, the C# cannot read it: not done.</summary>
        private static bool Unread(string name, Exception e)
        {
            Stopped(name, $"réponse illisible, {e.GetType().Name} : {e.Message}");
            return false;
        }

        /// <summary>The world as it has just been set here (end of TerrainSampler.Configure): the same settings there.</summary>
        public static void World(WorldParams p, WorldSeed seed, float hScale, float vScale)
        {
            if (!Present) return;
            var w = new Out(4096);
            w.Str(HydroCache.Dir); w.Str(SkeletonRelief.CacheDir); w.Str(NodeCache.Dir); w.Str(NodeCache.BuildId());
            w.Bool(GenExperiments.Squelette); w.Bool(GenExperiments.Decoupe); w.Bool(GenExperiments.Spectacle); w.Bool(GenExperiments.JeuReel); w.I32(GenExperiments.Piste);
            w.Str(IslandSystem.ParamsHash);
            string name = SkeletonRelief.KeyFor(seed.x, seed.y) + ".bin";
            byte[] bundled = null;
            if (TerrainSampler.ReliefTrialOn) try { bundled = SkeletonRelief.ReadBundled?.Invoke(name); } catch (Exception) { bundled = null; }
            w.Str(name); w.Bulk(bundled);
            P_Ref_WorldParams(ref w, p);
            w.Raw(seed);
            w.F32(IslandSystem.WorldScale); w.F32(hScale); w.F32(vScale);
            w.Bool(HydrologySystem.Enabled); w.I32(TerrainSampler.Epoch);
            // (without the world the engine cannot serve: the C# from here on)
            if (Call(WORLD, ref w, "monde", out var r)) r.Free(); else { Present = false; Why = "monde refusé"; }
        }

        /// <summary>The meshes made there, on the thread that works them out, and handed over ready to show (else their arrays, to compare the
        /// two engines): the main thread was held for them, 0.9 s on the phone for the great port's.</summary>
        /// <param name="perFrame">how much of them may go to the graphics card in one frame (bytes): what is over waits there, on its thread</param>
        public static void Meshes(bool made, long perFrame = long.MaxValue)
        {
            if (!Present) return;
            var w = new Out(16); w.Bool(made); w.I64(perFrame);
            if (Call(MESHES, ref w, "maillages", out var r)) r.Free();
        }

        /// <summary>The meshes this thread asks for handed over as arrays whatever the game wants (EngineProof, beside the game).</summary>
        public static void ArraysHere(bool on)
        {
            if (!Present) return;
            var w = new Out(8); w.Bool(on);
            if (Call(ARRAYS, ref w, "tableaux", out var r)) r.Free();
        }

        /// <summary>A mesh from the engine (rust/terraforge-core/src/hand.rs): made there, or its arrays.</summary>
        internal static MeshArrays G_Ref_MeshArrays(ref In r)
        {
            int id = r.I32(); if (id < 0) return null;
            if (id < r.Objs.Count) return (MeshArrays)r.Objs[id];
            var m = new MeshArrays();
            r.Objs.Add(m);
            if (r.Bool())
            {
                // (the engine lets go of it with the message, In.Free: from here on it is this wrapper's)
                long made = r.I64();
                m.Made = GodotObject.InstanceFromId((ulong)made) as ArrayMesh ?? throw new InvalidOperationException("maillage perdu");
                m.MadeVertices = r.I32(); m.MadeIndices = r.I32(); m.MadeSecond = r.I32(); m.MadeThird = r.I32();
                m.MadeBytes = r.I64();
                return m;
            }
            m.Vertices = r.Bulk<Vector3>(); m.Normals = r.Bulk<Vector3>(); m.Tangents = r.Bulk<float>(); m.Colors = r.Bulk<Color>();
            m.Uv = r.Bulk<Vector2>(); m.Uv2 = r.Bulk<Vector2>();
            m.Custom0 = r.Bulk<float>(); m.Custom1 = r.Bulk<byte>(); m.Custom2 = r.Bulk<float>();
            m.Indices = r.Bulk<int>(); m.Compressed = r.Bool();
            m.Second = G_Ref_MeshArrays(ref r); m.Third = G_Ref_MeshArrays(ref r);
            return m;
        }

        internal static void P_Ref_MeshArrays(ref Out w, MeshArrays m)
        {
            if (!w.Obj(m)) return;
            if (m.Made != null) throw new InvalidOperationException("maillage déjà fait");
            w.Bool(false);
            w.Bulk(m.Vertices); w.Bulk(m.Normals); w.Bulk(m.Tangents); w.Bulk(m.Colors); w.Bulk(m.Uv); w.Bulk(m.Uv2);
            w.Bulk(m.Custom0); w.Bulk(m.Custom1); w.Bulk(m.Custom2); w.Bulk(m.Indices); w.Bool(m.Compressed);
            P_Ref_MeshArrays(ref w, m.Second); P_Ref_MeshArrays(ref w, m.Third);
        }

        /// <summary>The current world is over (TerrainSampler.Invalidate): what is being made there is stale too.</summary>
        public static void Epoch(int epoch)
        {
            if (!Present) return;
            var w = new Out(8); w.I32(epoch);
            if (Call(EPOCH, ref w, "époque", out var r)) r.Free();
        }

        /// <summary>The rivers' computations dropped (HydrologySystem.Reset(false): the game leaves).</summary>
        public static void Stop()
        {
            if (!Present) return;
            var w = new Out(8);
            if (Call(STOP, ref w, "arrêt", out var r)) r.Free();
        }

        /// <summary>An island's rivers worked out (or read from the cache) and fitted to the ground there, kept there, and handed over.</summary>
        public static bool Hydro(TerrainSampler.CellIsland isl, int par, out IslandHydrology hy, out bool cached, out double readMs, out double fitMs)
        {
            hy = null; cached = false; readMs = fitMs = 0;
            if (!On) return false;
            var w = new Out(16); w.I32(isl.Gx); w.I32(isl.Gz); w.I32(isl.Epoch); w.I32(par);
            if (!Call(HYDRO, ref w, "rivières", out var r)) return false;
            try
            {
                cached = r.Bool(); readMs = r.F64(); fitMs = r.F64();
                hy = G_Ref_IslandHydrology(ref r);
            }
            catch (Exception e) { hy = null; return Unread("rivières", e); }
            finally { r.Free(); }
            return true;
        }

        /// <summary>The Île Mère's relief, waited for (its progress told on the way): null if it failed there.</summary>
        public static bool Relief(float seedX, float seedZ, Action<float, string> report, out SkeletonRelief rel)
        {
            rel = null;
            for (; ; )
            {
                if (!On) return false;
                var w = new Out(16); w.F32(seedX); w.F32(seedZ); w.Bool(true);
                if (!Call(RELIEF, ref w, "relief", out var r)) return false;
                bool done = r.Bool(); float progress = r.F32(); string stats = r.Str();
                try { if (done) rel = G_Ref_SkeletonRelief(ref r); }
                catch (Exception e) { rel = null; return Unread("relief", e); }
                finally { r.Free(); }
                report?.Invoke(progress, stats);
                if (done) return rel != null;
                Thread.Sleep(30);
            }
        }

        /// <summary>What it has to say: its log lines, the islands whose rivers it wants (asked for here as the C#'s own samples do).</summary>
        public static void Poll()
        {
            if (!Present) return;
            var w = new Out(8);
            if (!Call(POLL, ref w, "journal", out var r)) return;
            int n = r.I32();
            for (int i = 0; i < n; i++) { bool e = r.Bool(); string s = r.Str(); if (e) GD.PrintErr(s); else GD.Print(s); }
            int k = r.I32();
            Span<(int, int)> asked = k <= 32 ? stackalloc (int, int)[k] : new (int, int)[k];
            for (int i = 0; i < k; i++) asked[i] = (r.I32(), r.I32());
            r.Free();
            foreach (var (gx, gz) in asked) HydrologySystem.TryGet(TerrainSampler.GetCellIsland(gx, gz));
        }

        // ---------------------------------------------------------------- messages

        /// <summary>A message being written.</summary>
        internal ref struct Out
        {
            public byte[] B;
            public int N;
            private Dictionary<object, int> _seen;
            public Out(int cap) { B = new byte[cap]; N = 0; _seen = null; }
            private Span<byte> Room(int n)
            {
                if (N + n > B.Length) Array.Resize(ref B, Math.Max(B.Length * 2, N + n));
                var s = B.AsSpan(N, n); N += n; return s;
            }
            public void Raw<T>(T v) where T : unmanaged { MemoryMarshal.Write(Room(sizeof(T)), in v); }
            public void Bool(bool v) => Room(1)[0] = v ? (byte)1 : (byte)0;
            public void U8(byte v) => Room(1)[0] = v;
            public void I8(sbyte v) => Raw(v);
            public void U16(ushort v) => Raw(v);
            public void I16(short v) => Raw(v);
            public void U32(uint v) => Raw(v);
            public void I32(int v) => Raw(v);
            public void U64(ulong v) => Raw(v);
            public void I64(long v) => Raw(v);
            public void F32(float v) => Raw(v);
            public void F64(double v) => Raw(v);
            public void Str(string s)
            {
                if (s == null) { I32(-1); return; }
                int n = Encoding.UTF8.GetByteCount(s);
                I32(n); Encoding.UTF8.GetBytes(s, Room(n));
            }
            public void Bulk<T>(T[] a) where T : unmanaged
            {
                if (a == null) { I32(-1); return; }
                I32(a.Length); MemoryMarshal.AsBytes(a.AsSpan()).CopyTo(Room(a.Length * sizeof(T)));
            }
            public void BulkList<T>(List<T> a) where T : unmanaged
            {
                if (a == null) { I32(-1); return; }
                I32(a.Count); MemoryMarshal.AsBytes(CollectionsMarshal.AsSpan(a)).CopyTo(Room(a.Count * sizeof(T)));
            }
            /// <summary>An object's number; true if it is new (its fields follow).</summary>
            public bool Obj(object o)
            {
                if (o == null) { I32(-1); return false; }
                _seen ??= new Dictionary<object, int>(ReferenceEqualityComparer.Instance);
                if (_seen.TryGetValue(o, out int id)) { I32(id); return false; }
                _seen[o] = _seen.Count; I32(_seen.Count - 1); return true;
            }
        }

        /// <summary>A message being read: the engine's own memory, given back with <see cref="Free"/>.</summary>
        internal ref struct In
        {
            private byte* _at;
            private readonly byte* _p, _end;
            private readonly long _n, _cap;
            private List<object> _objs;
            public List<object> Objs => _objs ??= new();
            public In(byte* p, long n, long cap) { _p = _at = p; _n = n; _cap = cap; _end = p + n; _objs = null; }
            public Tally For;
            public long Since;
            public void Free()
            {
                _free(_p, _n, _cap);
                if (Since != 0) Interlocked.Add(ref For.ReadTicks, Stopwatch.GetTimestamp() - Since);
            }
            private byte* Take(long n)
            {
                if (n > _end - _at) throw new InvalidOperationException("message du moteur trop court");
                byte* p = _at; _at += n; return p;
            }
            public T Raw<T>() where T : unmanaged => Unsafe.ReadUnaligned<T>(Take(sizeof(T)));
            public bool Bool() => *Take(1) != 0;
            public byte U8() => *Take(1);
            public sbyte I8() => Raw<sbyte>();
            public ushort U16() => Raw<ushort>();
            public short I16() => Raw<short>();
            public uint U32() => Raw<uint>();
            public int I32() => Raw<int>();
            public ulong U64() => Raw<ulong>();
            public long I64() => Raw<long>();
            public float F32() => Raw<float>();
            public double F64() => Raw<double>();
            public string Str() { int n = I32(); return n < 0 ? null : Encoding.UTF8.GetString(Take(n), n); }
            public T[] Bulk<T>() where T : unmanaged
            {
                int n = I32();
                if (n < 0) return null;
                var a = GC.AllocateUninitializedArray<T>(n);
                new ReadOnlySpan<byte>(Take((long)n * sizeof(T)), n * sizeof(T)).CopyTo(MemoryMarshal.AsBytes(a.AsSpan()));
                return a;
            }
            public List<T> BulkList<T>() where T : unmanaged
            {
                int n = I32();
                if (n < 0) return null;
                var a = new List<T>(n);
                CollectionsMarshal.SetCount(a, n);
                new ReadOnlySpan<byte>(Take((long)n * sizeof(T)), n * sizeof(T)).CopyTo(MemoryMarshal.AsBytes(CollectionsMarshal.AsSpan(a)));
                return a;
            }
        }
    }
}
