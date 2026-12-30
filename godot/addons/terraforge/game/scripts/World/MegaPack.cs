using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using Godot;
using NV = System.Numerics.Vector2;

namespace TreasureDigger.World
{
    /// <summary>
    /// The mega pack (tools/megapack, docs/MEGAPACK.md): building elements, props, boats, ruins, plants and rocks, each at
    /// three levels of detail, drawn with the town kit's material and textures of their own. Read from the families' own
    /// files (assets/megapack/FAMILY.bin: no import, nothing left in video memory) and added to the town kit's pieces, by
    /// name, so that the towns' assembler lays them and merges them as its own (TownKit.Index, KitMesher).
    /// </summary>
    public static class MegaPack
    {
        /// <summary>The families, a file each (tools/megapack/build.py).</summary>
        public static readonly string[] Families = { "arch", "trim", "climb", "street", "market", "port", "boats", "camp", "ruins", "nature" };

        public const int Lods = 3;
        /// <summary>The faces drawn by the leaf shader (UV2.x of the leaf atlas and over).</summary>
        public const float FloraLayer = 79.5f;

        public sealed class Item
        {
            public string Name, Family, Tags;
            public bool Solid;
            /// <summary>Which level the towns' middle versions take (40 to 160 m): 1 the trees and what is over 7 m (a crane, a
            /// barge), 2 the rest, -1 none (tag "near": too small to be missed).</summary>
            public int Mid;
            /// <summary>Its bounds at its nearest level.</summary>
            public Aabb Box => _levels[0].Box;
            public bool Has(string tag) => (" " + Tags + " ").Contains(" " + tag + " ");
            public int Triangles(int lod) => _levels[lod].Indices / 3;
            /// <summary>What stops a walker in it, between his knees and his head (tools/megapack/feet.py): convex shapes in
            /// its own frame (x, z), each with the height of its top. Null: not measured (a piece that is not solid).</summary>
            public (NV[] Poly, float Top)[] Feet;

            /// <summary>Those shapes, laid in a walk map: the piece's origin at `at`, its x along ex (stretched by sx), its
            /// front along ez, at `y`, `s` times its size.</summary>
            public void Stop(WalkMap walk, NV at, NV ex, NV ez, float sx, float s, float y)
            {
                if (walk == null || Feet == null) return;
                foreach (var (poly, top) in Feet)
                {
                    var q = new NV[poly.Length];
                    for (int i = 0; i < q.Length; i++) q[i] = at + ex * (poly[i].X * sx) + ez * (poly[i].Y * s);
                    walk.Block(q, y - 0.4f, y + top * s);
                }
            }

            /// <summary>A level's arrays, unpacked the first time they are asked for (any thread).</summary>
            public TownKit.Piece Lod(int lod)
            {
                lod = Math.Clamp(lod, 0, Lods - 1);
                return _pieces[lod] ??= Unpack(_data, _levels[lod]);
            }

            internal byte[] _data;
            internal Level[] _levels;
            private readonly TownKit.Piece[] _pieces = new TownKit.Piece[Lods];
        }

        internal struct Level { public int Verts, Indices, At; public Aabb Box; public Vector2 UvLo, UvHi; public float HLo, HHi; }

        private static List<Item> _items;
        private static Dictionary<string, Item> _byName;
        private static ShaderMaterial _flora, _floraMerged, _floraWild;
        private static readonly Dictionary<(string, int), ArrayMesh> _meshes = new();

        public static IReadOnlyList<Item> Items { get { Load(); return _items; } }

        public static Item Of(string name) { Load(); return _byName.TryGetValue(name, out var it) ? it : null; }

        /// <summary>The names that start so (the variants of a kind: "a_window_"), in their files' order.</summary>
        public static string[] Variants(string prefix)
        {
            Load();
            var r = new List<string>();
            foreach (var it in _items) if (it.Name.StartsWith(prefix, StringComparison.Ordinal)) r.Add(it.Name);
            return r.ToArray();
        }

        public static ShaderMaterial FloraMaterial => _flora ??= NewFlora(false);
        public static ShaderMaterial FloraMerged => _floraMerged ??= NewFlora(true);
        /// <summary>The wild's (WorldManager.RichNature): in the island's own light under its trees, each plant's own tone.</summary>
        public static ShaderMaterial FloraWild { get { if (_floraWild == null) { _floraWild = NewFlora(true); _floraWild.SetShaderParameter("wild", 0.90f); } return _floraWild; } }

        private static ShaderMaterial NewFlora(bool merged)
        {
            var m = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/pack_flora.gdshader") };
            m.SetShaderParameter("flora", GD.Load<Texture2D>("res://addons/terraforge/game/assets/megapack/textures/pack_flora.webp"));
            m.SetShaderParameter("merged", merged);
            return m;
        }

        /// <summary>The pack's texture arrays, given to a material of the town kit's shader.</summary>
        public static void Textures(ShaderMaterial m)
        {
            m.SetShaderParameter("pack_albedo", GD.Load<TextureLayered>("res://addons/terraforge/game/assets/megapack/textures/pack_albedo.webp"));
            m.SetShaderParameter("pack_normal", GD.Load<TextureLayered>("res://addons/terraforge/game/assets/megapack/textures/pack_normal.webp"));
        }

        /// <summary>Reads the families' files once (any thread: files only).</summary>
        public static void Load()
        {
            if (_items != null) return;
            var items = new List<Item>();
            var byName = new Dictionary<string, Item>();
            ulong t0 = Time.GetTicksUsec();
            int tris = 0;
            foreach (var fam in Families)
            {
                string path = $"res://addons/terraforge/game/assets/megapack/{fam}.bin";
                if (!FileAccess.FileExists(path)) continue;
                var data = FileAccess.GetFileAsBytes(path);
                try { Read(fam, data, items, byName, ref tris); }
                catch (Exception e) { GD.PrintErr($"[pack] {path}: {e.Message}"); }
            }
            ReadFeet(byName);
            _byName = byName;
            _items = items;
            GD.Print($"[pack] {items.Count} pieces, {tris / 1000} k triangles (their nearest level), read in {(Time.GetTicksUsec() - t0) / 1000} ms");
        }

        /// <summary>What stops a walker in each solid piece (feet.bin, tools/megapack/feet.py).</summary>
        private static void ReadFeet(Dictionary<string, Item> byName)
        {
            const string path = "res://addons/terraforge/game/assets/megapack/feet.bin";
            if (!FileAccess.FileExists(path)) return;
            var d = FileAccess.GetFileAsBytes(path);
            try
            {
                if (d.Length < 12 || Encoding.ASCII.GetString(d, 0, 4) != "TDFT" || BitConverter.ToInt32(d, 4) != 1) throw new FormatException("not the pieces' feet");
                int n = BitConverter.ToInt32(d, 8), o = 12;
                for (int i = 0; i < n; i++)
                {
                    int l = BitConverter.ToUInt16(d, o); o += 2;
                    string name = Encoding.UTF8.GetString(d, o, l); o += l;
                    var shapes = new (NV[], float)[d[o++]];
                    for (int k = 0; k < shapes.Length; k++)
                    {
                        var poly = new NV[d[o++]];
                        float top = BitConverter.ToSingle(d, o); o += 4;
                        for (int c = 0; c < poly.Length; c++) { poly[c] = new NV(BitConverter.ToSingle(d, o), BitConverter.ToSingle(d, o + 4)); o += 8; }
                        shapes[k] = (poly, top);
                    }
                    if (byName.TryGetValue(name, out var it)) it.Feet = shapes;
                }
            }
            catch (Exception e) { GD.PrintErr($"[pack] {path}: {e.Message}"); }
        }

        private static void Read(string fam, byte[] data, List<Item> items, Dictionary<string, Item> byName, ref int tris)
        {
            if (data.Length < 16 || Encoding.ASCII.GetString(data, 0, 4) != "TDMP") throw new FormatException("not a pack");
            int o = 4;
            int I32() { int v = BitConverter.ToInt32(data, o); o += 4; return v; }
            float F32() { float v = BitConverter.ToSingle(data, o); o += 4; return v; }
            string Str() { int n = BitConverter.ToUInt16(data, o); o += 2; string r = Encoding.UTF8.GetString(data, o, n); o += n; return r; }
            int ver = I32();
            if (ver != 2) throw new FormatException("version " + ver);
            int count = I32(), body = I32();
            for (int i = 0; i < count; i++)
            {
                var it = new Item { Family = fam, Name = Str(), Tags = Str(), Solid = data[o++] != 0, _data = data, _levels = new Level[Lods] };
                for (int l = 0; l < Lods; l++)
                {
                    var v = new Level { Verts = I32(), Indices = I32() };
                    var lo = new Vector3(F32(), F32(), F32());
                    var hi = new Vector3(F32(), F32(), F32());
                    v.Box = new Aabb(lo, hi - lo);
                    v.UvLo = new Vector2(F32(), F32());
                    v.UvHi = new Vector2(F32(), F32());
                    v.HLo = F32(); v.HHi = F32();
                    v.At = body + I32();
                    it._levels[l] = v;
                }
                // (a small thing over 80 cm stays, at its farthest level: gone at 40 m it would be missed)
                float size = Math.Max(it.Box.Size.X, Math.Max(it.Box.Size.Y, it.Box.Size.Z));
                it.Mid = it.Has("near") ? (it.Has("course") || it.Has("ridge") || it.Has("eave") || size < 0.8f ? -1 : 2) : it.Has("big") && (it.Has("tree") || size > 7f) ? 1 : 2;
                tris += it.Triangles(0);
                items.Add(it);
                byName[it.Name] = it;
            }
        }

        /// <summary>A level's vertices (20 bytes each, tools/megapack/mp_core.py: pack_lod) and triangles back into arrays.</summary>
        private static TownKit.Piece Unpack(byte[] data, in Level lv)
        {
            int n = lv.Verts, o = lv.At;
            var p = new TownKit.Piece { V = new Vector3[n], N = new Vector3[n], T = new float[n * 4], Uv = new Vector2[n], Uv2 = new Vector2[n], I = new int[lv.Indices], Box = lv.Box };
            if (n == 0) return p;
            var s = new ReadOnlySpan<byte>(data);
            var pos = MemoryMarshal.Cast<byte, ushort>(s.Slice(o, n * 6)); o += n * 6;
            var nrm = MemoryMarshal.Cast<byte, short>(s.Slice(o, n * 4)); o += n * 4;
            var tan = MemoryMarshal.Cast<byte, ushort>(s.Slice(o, n * 2)); o += n * 2;
            var uv = MemoryMarshal.Cast<byte, ushort>(s.Slice(o, n * 4)); o += n * 4;
            var lay = s.Slice(o, n); o += n;
            var shade = s.Slice(o, n); o += n;
            var h = MemoryMarshal.Cast<byte, ushort>(s.Slice(o, n * 2)); o += n * 2;
            var k = lv.Box.Size / 65535f;
            var ku = (lv.UvHi - lv.UvLo) / 65535f;
            float kh = (lv.HHi - lv.HLo) / 65535f;
            for (int i = 0; i < n; i++)
            {
                p.V[i] = lv.Box.Position + new Vector3(pos[i * 3] * k.X, pos[i * 3 + 1] * k.Y, pos[i * 3 + 2] * k.Z);
                // the normal unfolded from its square
                float ex = nrm[i * 2] / 32767f, ey = nrm[i * 2 + 1] / 32767f, z = 1f - MathF.Abs(ex) - MathF.Abs(ey);
                if (z < 0f)
                {
                    float x0 = ex;
                    ex = (1f - MathF.Abs(ey)) * (x0 >= 0f ? 1f : -1f);
                    ey = (1f - MathF.Abs(x0)) * (ey >= 0f ? 1f : -1f);
                }
                var nn = new Vector3(ex, ey, z).Normalized();
                p.N[i] = nn;
                // the tangent: its angle about the normal, from the same first axis as the writer's (around)
                float sg = nn.Z >= 0f ? 1f : -1f, a = -1f / (sg + nn.Z), b = nn.X * nn.Y * a;
                var ax = new Vector3(1f + sg * nn.X * nn.X * a, sg * b, -sg * nn.X);
                var ay = new Vector3(b, sg + nn.Y * nn.Y * a, -nn.Y);
                var (sin, cos) = MathF.SinCos((tan[i] & 0x7FFF) / 32767f * MathF.Tau);
                var t = ax * cos + ay * sin;
                p.T[i * 4] = t.X; p.T[i * 4 + 1] = t.Y; p.T[i * 4 + 2] = t.Z; p.T[i * 4 + 3] = (tan[i] & 0x8000) != 0 ? -1f : 1f;
                p.Uv[i] = lv.UvLo + new Vector2(uv[i * 2] * ku.X, uv[i * 2 + 1] * ku.Y);
                p.Uv2[i] = new Vector2(lay[i] + (shade[i] / 255f - 1f) * 0.4f, lv.HLo + h[i] * kh);
            }
            if (n <= 65535)
            {
                var ix = MemoryMarshal.Cast<byte, ushort>(s.Slice(o, lv.Indices * 2));
                for (int i = 0; i < ix.Length; i++) p.I[i] = ix[i];
            }
            else MemoryMarshal.Cast<byte, int>(s.Slice(o, lv.Indices * 4)).CopyTo(p.I);
            return p;
        }

        /// <summary>A piece on its own (a boat, a plant, a rock of its own node or of a MultiMesh): its mesh at a level of
        /// detail, its solid faces and its leaves two surfaces with their materials. From any thread.</summary>
        public static ArrayMesh Mesh(string name, int lod)
        {
            lod = Math.Clamp(lod, 0, Lods - 1);
            lock (_meshes) if (_meshes.TryGetValue((name, lod), out var known)) return known;
            var a = Faces(name, lod);
            if (a == null) return null;
            var m = a.VertexCount > 0 || a.ThirdCount > 0 ? a.ToArrayMesh(TownKit.Material, null, FloraMaterial) : new ArrayMesh();
            // (made twice at once by two threads: the first one kept)
            lock (_meshes) { if (_meshes.TryGetValue((name, lod), out var first)) return first; _meshes[(name, lod)] = m; }
            return m;
        }

        /// <summary>Such a piece's faces: the solid ones, its leaves as the third surface (MeshArrays); null if the pack has none of that
        /// name.</summary>
        public static MeshArrays Faces(string name, int lod)
        {
            var it = Of(name);
            if (it == null) return null;
            var p = it.Lod(lod);
            var m = Part(p, false);
            var leaves = Part(p, true);
            if (leaves.Indices.Length > 0) m.Third = leaves;
            return m;
        }

        private static MeshArrays Part(TownKit.Piece p, bool leaves)
        {
            var map = new Dictionary<int, int>();
            var idx = new List<int>();
            for (int t = 0; t + 2 < p.I.Length; t += 3)
            {
                if (p.Uv2[p.I[t]].X > FloraLayer != leaves) continue;
                for (int e = 0; e < 3; e++)
                {
                    int v = p.I[t + e];
                    if (!map.TryGetValue(v, out int j)) map[v] = j = map.Count;
                    idx.Add(j);
                }
            }
            int n = map.Count;
            Vector3[] V = new Vector3[n], N = new Vector3[n];
            Vector2[] U = new Vector2[n], U2 = new Vector2[n];
            var T = new float[n * 4];
            foreach (var (v, j) in map)
            {
                V[j] = p.V[v]; N[j] = p.N[v]; U[j] = p.Uv[v]; U2[j] = p.Uv2[v];
                Array.Copy(p.T, v * 4, T, j * 4, 4);
            }
            return new MeshArrays { Vertices = V, Normals = N, Tangents = T, Uv = U, Uv2 = U2, Indices = idx.ToArray() };
        }
    }
}
