using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Threading;
using System.Threading.Tasks;
using Godot;
using TreasureDigger.Logic;
using TreasureDigger.Logic.Settlements;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>
    /// The mega pack in the wild, round the camera (docs/MEGAPACK.md): NaturePlacement lays each square of 64 m on a worker
    /// thread, KitMesher merges it as the towns' squares, a mesh a ring: every piece at its nearest level by quarters of
    /// 32 m close by, then the whole square at the second and at the third level; the great trees and the landmarks in three
    /// rings of their own, out to 450 m. Each thing hands itself over from one ring to the next by its own distance and its
    /// own size in the shaders (cut_lo, cut_hi, near_ready: town_kit.gdshader, pack_flora.gdshader), so none is ever
    /// missing nor drawn twice, and a square costs one or two draws whatever the number of kinds in it; a ring none of
    /// whose things can be in reach is not drawn at all.
    /// Not at the Low quality, as the grass. TD_NATURE=0: the towns alone.
    /// </summary>
    public partial class WorldManager
    {
        // a thing a metre wide: its nearest level within, its second, its third; a bigger one that much further
        // (KitChunk.Extra, up to 10 m)
        private const float NatNear = 13f, NatMid = 38f, NatEnd = 92f;
        // the great trees and the landmarks
        private const float TallNear = 34f, TallMid = 105f, TallEnd = 450f;
        private const float NatHalf = 46f, NatQuarterHalf = 23f, NatAhead = 12f;

        public static bool NatureOn = System.Environment.GetEnvironmentVariable("TD_NATURE") != "0";

        /// <summary>The rings: 0 near (a quarter each), 1 and 2 the square's second and third levels; 3 to 5 its tall things.</summary>
        private const int Rings = 6;

        private sealed class NatSquare
        {
            public (long x, long z) Key;
            public double X0, Z0;
            public int Epoch;
            public bool Placing, Placed;
            public NaturePlacement.Square Data;
            public Node3D Root;
            public readonly MeshInstance3D[] Near = new MeshInstance3D[4], Ring = new MeshInstance3D[Rings];
            public readonly bool[] NearPending = new bool[4], Pending = new bool[Rings];
            public MeshInstance3D Shadow;
            public int Tris;
        }

        private readonly Dictionary<(long, long), NatSquare> _nat = new();
        private readonly ConcurrentQueue<(NatSquare s, int ring, int q, NaturePlacement.Square data, MeshArrays m, int gen, int epoch)> _natDone = new();
        private Node3D _natRoot;
        private int _natJobs;
        private long _natPlaceUs, _natMergeUs, _natPlaced, _natMerged;   // (the workers' time, NatureStats)
        private double _natTimer;

        /// <summary>What the wild holds round the camera (the probes, the performance report).</summary>
        public string NatureStats
        {
            get
            {
                int placed = 0, things = 0, meshes = 0, shown = 0, tris = 0;
                // (by ring: how many, their triangles, their megabytes)
                var by = new (int n, long t, long b)[Rings];
                foreach (var s in _nat.Values)
                {
                    if (!s.Placed) continue;
                    placed++;
                    things += s.Data?.Things ?? 0;
                    foreach (var set in new[] { s.Near, s.Ring })
                        for (int i = 0; i < set.Length; i++)
                            if (set[i] is { Mesh: not null } n)
                            {
                                meshes++;
                                if (n.Visible) { shown++; tris += Tris(n); }
                                ref var r = ref by[set == s.Near ? 0 : i];
                                r.n++; r.t += Tris(n); r.b += n.HasMeta("bytes") ? (long)n.GetMeta("bytes") : 0;
                            }
                }
                string rings = "";
                for (int i = 0; i < Rings; i++) rings += $" {i}:{by[i].n}/{by[i].t / 1000}k/{by[i].b / 1048576}MB";
                return $"nature: {placed} squares, {things} things, {meshes} meshes, {shown} in reach ({tris / 1000} k tris), rings{rings}, a square laid in {_natPlaceUs / 1000.0 / Math.Max(1, _natPlaced):0.0} ms, a mesh merged in {_natMergeUs / 1000.0 / Math.Max(1, _natMerged):0.0} ms, jobs {_natJobs}";
            }
        }

        /// <summary>The same for the player's report, with the towns' squares (PerfLog).</summary>
        public string DecorStats => NatureStats;

        public void SetNatureShown(bool on) { if (_natRoot != null) _natRoot.Visible = on; }

        public bool NatureBusy => Volatile.Read(ref _natJobs) > 0 || !_natDone.IsEmpty;

        private bool NatureWanted => NatureOn && RichDecor.On && _vegEnabled && _vegGrass && MegaPack.Items.Count > 0;

        private void UpdateNature(double delta, double wx, double wz)
        {
            // (one merged mesh a frame: each is made on this thread)
            if (_natDone.TryDequeue(out var r)) ApplyNature(r);
            _natTimer += delta;
            if (_natTimer < 0.2) return;
            _natTimer = 0;
            if (!NatureWanted) { if (_nat.Count > 0) ClearNature(); return; }
            if (!TownKit.Prepare()) return;   // (the pieces read once, on this thread, before any worker asks for one)
            if (_natRoot == null) { _natRoot = new Node3D { Name = "Nature" }; AddChild(_natRoot); }
            float camY = Math.Max(0f, _camAboveGround), k = _vegRangeScale;
            double sz = NaturePlacement.Size;
            // the squares about the camera: those near enough for their small things, and further those that may hold a
            // great tree or a landmark
            double reach = camY > 120f ? 0 : NatEnd * k + 10f + NatHalf + NatAhead, far = camY > TallEnd ? 0 : TallEnd + NatHalf;
            long n = (long)Math.Ceiling(far / sz) + 1, cx = (long)Math.Floor(wx / sz), cz = (long)Math.Floor(wz / sz);
            var wanted = new List<(NatSquare s, int ring, int q, float d)>();
            for (long j = -n; j <= n; j++)
                for (long i = -n; i <= n; i++)
                {
                    long ix = cx + i, iz = cz + j;
                    double dx = (ix + 0.5) * sz - wx, dz = (iz + 0.5) * sz - wz;
                    float d = (float)Math.Sqrt(dx * dx + dz * dz);
                    if (d > far || d > reach && !NaturePlacement.MayBeFar(ix, iz)) continue;
                    if (!_nat.TryGetValue((ix, iz), out var s)) _nat[(ix, iz)] = s = new NatSquare { Key = (ix, iz), X0 = ix * sz, Z0 = iz * sz };
                    if (!s.Placed)
                    {
                        if (!s.Placing && !HydrologySystem.AnyPendingInRect(s.X0 - 30, s.Z0 - 30, s.X0 + sz + 30, s.Z0 + sz + 30)) wanted.Add((s, -1, 0, d));
                        continue;
                    }
                    if (s.Data == null || s.Data.Things == 0) continue;
                    // (its shadows, only as near as the sun's shadow map reaches)
                    if (SunReach > 0f && d < SunReach + NatHalf + 24f) { if (s.Shadow == null) AddNatureShadow(s); }
                    else if (s.Shadow != null && d > SunReach + NatHalf + 64f) { s.Shadow.QueueFree(); s.Shadow = null; }
                    // a ring wanted, kept, drawn: between its nearest thing's reach and its farthest's
                    void Want(int ring, float lo, float hi)
                    {
                        var mi = s.Ring[ring];
                        if (d < hi + NatHalf + NatAhead && d > lo - NatHalf - NatAhead) { if (mi == null && !s.Pending[ring]) wanted.Add((s, ring, 0, ring >= 3 ? d + 30f : d)); }
                        else if (mi != null && (d > hi + NatHalf + 45f || d < lo - NatHalf - 45f)) { FreeRing(s, ring); mi = null; }
                        if (mi != null) mi.Visible = d < hi + NatHalf && d > lo - NatHalf;
                    }
                    float ex = s.Data.Chunk.SquareExtra;
                    if (s.Data.Low > 0)
                    {
                        Want(1, 0f, NatMid * k + ex);
                        Want(2, 0f, NatEnd * k + ex);
                        for (int q = 0; q < 4; q++)
                        {
                            double qx = s.X0 + (q % 2 == 0 ? 0.25 : 0.75) * sz - wx, qz = s.Z0 + (q / 2 == 0 ? 0.75 : 0.25) * sz - wz;
                            float dq = (float)Math.Sqrt(qx * qx + qz * qz), hi = NatNear * k + s.Data.Chunk.QuarterExtra[q];
                            if (dq < hi + NatQuarterHalf + NatAhead) { if (s.Near[q] == null && !s.NearPending[q]) wanted.Add((s, 0, q, dq + 10f)); }
                            else if (dq > hi + NatQuarterHalf + 40f && s.Near[q] != null) { s.Tris -= Tris(s.Near[q]); s.Near[q].QueueFree(); s.Near[q] = null; NatCuts(s); }
                            if (s.Near[q] != null) s.Near[q].Visible = dq < hi + NatQuarterHalf;
                        }
                    }
                    if (s.Data.Tall > 0)
                    {
                        Want(3, 0f, TallNear);
                        Want(4, 0f, TallMid);
                        Want(5, TallMid, TallEnd);
                    }
                }
            // what is far behind let go
            List<(long, long)> drop = null;
            foreach (var kv in _nat)
            {
                double dx = kv.Value.X0 + sz / 2 - wx, dz = kv.Value.Z0 + sz / 2 - wz, d = Math.Sqrt(dx * dx + dz * dz);
                if (d > far + 80 || d > reach + 80 && !NaturePlacement.MayBeFar(kv.Key.Item1, kv.Key.Item2)) (drop ??= new()).Add(kv.Key);
            }
            if (drop != null) foreach (var key in drop) { _nat[key].Root?.QueueFree(); _nat.Remove(key); }
            // the nearest first; the towns' own squares before them
            int maxJobs = !InitialLoadDone ? 1 : 2;
            if (wanted.Count == 0 || Volatile.Read(ref _natJobs) >= maxJobs) return;
            wanted.Sort((a, b) => a.d.CompareTo(b.d));
            foreach (var w in wanted)
            {
                if (Volatile.Read(ref _natJobs) >= maxJobs) break;
                var s = w.s;
                int ring = w.ring, q = w.q, gen = _generation, epoch = s.Epoch;
                if (ring < 0) s.Placing = true;
                if (ring >= 0) { MakeRing(s, ring, q); continue; }
                Interlocked.Increment(ref _natJobs);
                Task.Run(() =>
                {
                    NaturePlacement.Square data = null;
                    long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
                    try { data = WorldEngine.Wild(s.Key.x, s.Key.z); }
                    catch (Exception e) { GD.PrintErr($"[nature] {s.Key}: {e.Message} {e.StackTrace}"); }
                    finally
                    {
                        Interlocked.Add(ref _natPlaceUs, (long)System.Diagnostics.Stopwatch.GetElapsedTime(t0).TotalMicroseconds);
                        Interlocked.Increment(ref _natPlaced);
                        _natDone.Enqueue((s, ring, q, data, null, gen, epoch));
                        Interlocked.Decrement(ref _natJobs);
                    }
                });
            }
        }

        private static int Tris(MeshInstance3D mi) => mi != null && mi.HasMeta("tris") ? (int)mi.GetMeta("tris") : 0;

        private void FreeRing(NatSquare s, int ring)
        {
            s.Tris -= Tris(s.Ring[ring]);
            s.Ring[ring].QueueFree();
            s.Ring[ring] = null;
            NatCuts(s);
        }

        private void ApplyNature((NatSquare s, int ring, int q, NaturePlacement.Square data, MeshArrays m, int gen, int epoch) r)
        {
            var s = r.s;
            if (r.ring < 0) s.Placing = false;
            else if (r.ring == 0) s.NearPending[r.q] = false;
            else s.Pending[r.ring] = false;
            // (another world meanwhile, or the square laid again: a town's ground come under it, a hole dug)
            if (r.gen != _generation || !_nat.TryGetValue(s.Key, out var now) || now != s || r.epoch != s.Epoch) return;
            if (r.ring < 0)
            {
                s.Placed = true;
                s.Data = r.data;
                if (r.data == null || r.data.Things == 0) return;
                s.Root = new Node3D { Name = $"nature {s.Key.x},{s.Key.z}", Position = NatPosition(s) };
                _natRoot.AddChild(s.Root);
                return;
            }
            if (s.Root == null || r.m == null) return;
            var mi = new MeshInstance3D
            {
                Name = $"ring {r.ring}{(r.ring == 0 ? $" q{r.q}" : "")}",
                CastShadow = GeometryInstance3D.ShadowCastingSetting.Off,
            };
            // (a ring can hold nothing: an empty node keeps it counted as built)
            if (r.m.VertexCount > 0 || r.m.ThirdCount > 0) mi.Mesh = TownKit.WildMesh(r.m);
            int tris = (r.m.IndexCount + r.m.ThirdCount) / 3;
            mi.SetMeta("tris", tris);
            mi.SetMeta("bytes", r.m.Bytes);
            s.Tris += tris;
            s.Root.AddChild(mi);
            // (laid again: the old one kept until now, no gap)
            ref var slot = ref (r.ring == 0 ? ref s.Near[r.q] : ref s.Ring[r.ring]);
            if (slot != null) { s.Tris -= Tris(slot); slot.QueueFree(); }
            slot = mi;
            NatCuts(s);
        }

        /// <summary>The distances between which a square's rings draw their things (each by its own, less its size's extra): a
        /// ring not built yet is stood in for by the next one out.</summary>
        private void NatCuts(NatSquare s)
        {
            float k = _vegRangeScale;
            void Cut(MeshInstance3D mi, float lo, float hi) { mi.SetInstanceShaderParameter("cut_lo", lo); mi.SetInstanceShaderParameter("cut_hi", hi); }
            var ready = new Vector4(s.Near[0] != null ? 1 : 0, s.Near[1] != null ? 1 : 0, s.Near[2] != null ? 1 : 0, s.Near[3] != null ? 1 : 0);
            foreach (var near in s.Near) if (near != null) Cut(near, 0f, NatNear * k);
            if (s.Ring[1] != null)
            {
                Cut(s.Ring[1], 0f, NatMid * k);
                s.Ring[1].SetInstanceShaderParameter("quarter_cut", NatNear * k);
                s.Ring[1].SetInstanceShaderParameter("near_ready", ready);
            }
            if (s.Ring[2] != null)
            {
                Cut(s.Ring[2], s.Ring[1] != null ? NatMid * k : 0f, NatEnd * k);
                s.Ring[2].SetInstanceShaderParameter("quarter_cut", s.Ring[1] != null ? 0f : NatNear * k);
                s.Ring[2].SetInstanceShaderParameter("near_ready", ready);
            }
            if (s.Ring[3] != null) Cut(s.Ring[3], 0f, TallNear);
            if (s.Ring[4] != null) Cut(s.Ring[4], s.Ring[3] != null ? TallNear : 0f, TallMid);
            if (s.Ring[5] != null) Cut(s.Ring[5], s.Ring[4] != null ? TallMid : s.Ring[3] != null ? TallNear : 0f, TallEnd);
        }

        /// <summary>The shadows of its hard and tall things, from their simple stand-ins (as the towns', ShadowProxies).</summary>
        private void AddNatureShadow(NatSquare s)
        {
            s.Shadow?.QueueFree();
            s.Shadow = null;
            var cast = s.Data.Casters;
            if (!ShadowProxiesOn || cast.Count == 0) return;
            _proxyMaterial ??= new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/shadow_proxy.gdshader") };
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = cast.ToArray();
            var mesh = new ArrayMesh();
            mesh.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
            s.Shadow = new MeshInstance3D { Name = "shadow", Mesh = mesh, MaterialOverride = _proxyMaterial, CastShadow = GeometryInstance3D.ShadowCastingSetting.ShadowsOnly, VisibilityRangeEnd = 150f };
            s.Root.AddChild(s.Shadow);
        }

        // (the square's frame: its north-west corner, z to the south, KitChunk's 0..64)
        private Vector3 NatPosition(NatSquare s) => new((float)(s.X0 - OriginX), 0f, (float)(-(s.Z0 + NaturePlacement.Size - OriginZ)));

        private void RepositionNature()
        {
            foreach (var s in _nat.Values) if (s.Root != null) s.Root.Position = NatPosition(s);
        }

        private void ClearNature()
        {
            foreach (var s in _nat.Values) s.Root?.QueueFree();
            _nat.Clear();
            while (_natDone.TryDequeue(out _)) { }
        }

        /// <summary>The squares over a rectangle laid again (a town's ground come under them).</summary>
        private void RefreshNatureArea(double minX, double minZ, double maxX, double maxZ)
        {
            List<(long, long)> drop = null;
            foreach (var kv in _nat)
            {
                var s = kv.Value;
                if (s.X0 < maxX + 30 && s.X0 + NaturePlacement.Size > minX - 30 && s.Z0 < maxZ + 30 && s.Z0 + NaturePlacement.Size > minZ - 30) (drop ??= new()).Add(kv.Key);
            }
            if (drop == null) return;
            foreach (var k in drop) { _nat[k].Root?.QueueFree(); _nat.Remove(k); }
        }


        /// <summary>A cell dug (DigCell): what grew or lay on it gone (the great trees stay), its square's meshes made again
        /// behind the ones shown.</summary>
        private void ClearNatureAt(double x, double z, double r)
        {
            double sz = NaturePlacement.Size;
            foreach (var kv in _nat)
            {
                var s = kv.Value;
                if (s.Data == null || s.Data.Things == 0 || x + r < s.X0 - 6 || x - r > s.X0 + sz + 6 || z + r < s.Z0 - 6 || z - r > s.Z0 + sz + 6) continue;
                var at = new NV((float)(x - s.X0), (float)(z - s.Z0 - sz));
                bool Gone(KitInst it) => NV.Distance(it.Centre, at) < r && !NaturePlacement.IsFar(TownKit.PackItem(it.Piece), it.Xf.Basis.Y.Length());
                if (!s.Data.Chunk.Insts.Exists(Gone)) continue;
                // (the workers read the old list: another one)
                var old = s.Data;
                var ch = new KitChunk { Ix = old.Chunk.Ix, Iz = old.Chunk.Iz, Centre = old.Chunk.Centre, Extra = old.Chunk.Extra, SquareExtra = old.Chunk.SquareExtra };
                Array.Copy(old.Chunk.QuarterExtra, ch.QuarterExtra, 4);
                var casters = new List<Vector3>();
                foreach (var it in old.Chunk.Insts)
                    if (!Gone(it))
                    {
                        ch.Insts.Add(it);
                        if (KitAssembler.CasterFor(it.Piece) is { } cast && NaturePlacement.Casts(it)) foreach (var v in cast) casters.Add(it.Xf * v);
                    }
                s.Data = new NaturePlacement.Square { Ix = old.Ix, Iz = old.Iz, Chunk = ch, Walk = old.Walk, Casters = casters, Things = ch.Insts.Count, Tall = old.Tall, Low = old.Low, Groups = old.Groups, Seen = old.Seen };
                s.Epoch++;
                AddNatureShadow(s);
                // (each ring asked for again as if it were not there; the one shown is let go when the new one comes)
                for (int q = 0; q < 4; q++) { s.NearPending[q] = false; if (s.Near[q] != null) MakeRing(s, 0, q); }
                for (int ring = 1; ring < 3; ring++) { s.Pending[ring] = false; if (s.Ring[ring] != null) MakeRing(s, ring, 0); }
            }
        }

        /// <summary>A ring's mesh made on a worker thread (ApplyNature puts it in place of the one shown).</summary>
        private void MakeRing(NatSquare s, int ring, int q)
        {
            int gen = _generation, epoch = s.Epoch;
            var data = s.Data;
            if (ring == 0) s.NearPending[q] = true; else s.Pending[ring] = true;
            Interlocked.Increment(ref _natJobs);
            Task.Run(() =>
            {
                MeshArrays m = null;
                long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
                try { m = WorldEngine.WildMesh(data.Chunk, ring, q); }
                catch (Exception e) { GD.PrintErr($"[nature] {s.Key}: {e.Message}"); }
                finally
                {
                    Interlocked.Add(ref _natMergeUs, (long)System.Diagnostics.Stopwatch.GetElapsedTime(t0).TotalMicroseconds);
                    Interlocked.Increment(ref _natMerged);
                    _natDone.Enqueue((s, ring, q, data, m, gen, epoch));
                    Interlocked.Decrement(ref _natJobs);
                }
            });
        }

        /// <summary>The plants and rocks round the camera laid again (the « Décor » button, SetRichDecor).</summary>
        private void RefreshRichNature() => ClearNature();

        /// <summary>The walk maps of the squares about a point, with that point in their frames (WalkMove).</summary>
        private IEnumerable<(WalkMap walk, NV p, double ax, double az)> NatureWalks(double wx, double wz)
        {
            if (_nat.Count == 0) yield break;
            double sz = NaturePlacement.Size;
            long cx = (long)Math.Floor(wx / sz), cz = (long)Math.Floor(wz / sz);
            for (long j = -1; j <= 1; j++)
                for (long i = -1; i <= 1; i++)
                    if (_nat.TryGetValue((cx + i, cz + j), out var s) && s.Data?.Walk != null)
                    {
                        double ax = s.X0, az = s.Z0 + sz;
                        yield return (s.Data.Walk, new NV((float)(wx - ax), (float)(wz - az)), ax, az);
                    }
        }
    }
}
