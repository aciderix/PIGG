using System.Collections.Generic;
using Godot;

namespace TreasureDigger.World
{
    /// <summary>
    /// The town kit (assets/town_kit/town_kit.glb, built in Blender by tools/kit/town_kit.py; contract in
    /// docs/KIT_VILLE.md): its pieces by name and level of detail, and the materials they share.
    /// In Godot's axes a wall piece spans x 0..2 (its width, stretched along a facade), y 0..3 (a storey), its outer
    /// face on z = 0 facing +z, its thickness toward -z.
    /// </summary>
    public static class TownKit
    {
        public const float Module = 2f;
        public const float Storey = 3f;
        public const float WoodStorey = 2.6f;
        public const int Lods = 2;

        /// <summary>A piece's geometry at one level of detail, for merging on worker threads (read only).</summary>
        public sealed class Piece
        {
            public Vector3[] V;
            public Vector3[] N;
            public float[] T;      // tangents, 4 floats per vertex
            public Vector2[] Uv;
            public Vector2[] Uv2;
            public int[] I;
            public Aabb Box;
        }

        private static Dictionary<string, Mesh[]> _pieces;
        private static Dictionary<string, int> _index;
        private static List<Piece[]> _data;
        private static ShaderMaterial _material, _merged, _glass;

        /// <summary>The kit's material for single pieces: per instance `tint`, `paint`, `base_height`, `v_offset`.</summary>
        public static ShaderMaterial Material
        {
            get
            {
                if (_material != null) return _material;
                _material = NewMaterial();
                return _material;
            }
        }

        /// <summary>
        /// The material of merged pieces (the towns' chunks): the walls' tint in the vertex colour, the paint and the
        /// building's centre in CUSTOM0; per instance `cut_lo` / `cut_hi`, the distances between which its buildings show.
        /// </summary>
        public static ShaderMaterial MergedMaterial
        {
            get
            {
                if (_merged != null) return _merged;
                _merged = NewMaterial();
                _merged.SetShaderParameter("merged", true);
                Moods();
                return _merged;
            }
        }

        /// <summary>The window panes of merged pieces (KitMesher's second surface, v98): see-through from both sides,
        /// their texture's streaks kept on them (town_kit_glass.gdshader).</summary>
        public static ShaderMaterial GlassMaterial
        {
            get
            {
                if (_glass != null) return _glass;
                _glass = NewGlass();
                // (a room painted behind the panes of the houses whose inside is not laid; TD_FAKEROOMS=0: the dark glass)
                _glass.SetShaderParameter("fake_rooms", System.Environment.GetEnvironmentVariable("TD_FAKEROOMS") != "0");
                return _glass;
            }
        }

        /// <summary>The glass of a laid inside (lanterns, jars, its windows seen from in it): no room painted behind.</summary>
        public static ShaderMaterial InsideGlassMaterial
        {
            get
            {
                if (_insideGlass != null) return _insideGlass;
                _insideGlass = NewGlass();
                _insideGlass.SetShaderParameter("fake_rooms", false);
                return _insideGlass;
            }
        }
        private static ShaderMaterial _insideGlass;

        private static ShaderMaterial NewGlass()
        {
            var g = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/town_kit_glass.gdshader") };
            g.SetShaderParameter("kit_albedo", GD.Load<TextureLayered>("res://addons/terraforge/game/assets/town_kit/textures/kit_albedo.webp"));
            return g;
        }

        /// <summary>A merged mesh of the kit: its pieces, and its window panes in a surface of their own (a laid
        /// inside's: `inside`).</summary>
        public static ArrayMesh MergedMesh(MeshArrays m, bool inside = false) => m.ToArrayMesh(MergedMaterial, inside ? InsideGlassMaterial : GlassMaterial, m.ThirdCount > 0 ? MegaPack.FloraMerged : null);

        /// <summary>A square of the mega pack in the wild (WorldManager.RichNature): the same shaders, its stones and its logs
        /// as dark as the island's ground, each thing's own tone.</summary>
        public static ArrayMesh WildMesh(MeshArrays m) => m.ToArrayMesh(WildMaterial, GlassMaterial, MegaPack.FloraWild);
        public static ShaderMaterial WildMaterial
        {
            get
            {
                if (_wild != null) return _wild;
                _wild = NewMaterial();
                _wild.SetShaderParameter("merged", true);
                _wild.SetShaderParameter("wild", 0.52f);
                return _wild;
            }
        }
        private static ShaderMaterial _wild;

        /// <summary>The roofs each their own (town_kit.gdshader, roof_moods) with the « décor riche ».</summary>
        public static void Moods() => _merged?.SetShaderParameter("roof_moods", Logic.Settlements.RichDecor.On ? 1f : 0f);

        private static ShaderMaterial NewMaterial()
        {
            var m = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/town_kit.gdshader") };
            m.SetShaderParameter("kit_albedo", GD.Load<TextureLayered>("res://addons/terraforge/game/assets/town_kit/textures/kit_albedo.webp"));
            m.SetShaderParameter("kit_normal", GD.Load<TextureLayered>("res://addons/terraforge/game/assets/town_kit/textures/kit_normal.webp"));
            MegaPack.Textures(m);
            return m;
        }

        public static IEnumerable<string> Names { get { Load(); return _pieces.Keys; } }

        /// <summary>A piece's mesh at a level of detail (0 near, 1 middle distance); null if the kit has no such piece.</summary>
        public static Mesh Get(string piece, int lod = 0)
        {
            Load();
            return _pieces.TryGetValue(piece, out var m) ? m[Mathf.Clamp(lod, 0, Lods - 1)] : null;
        }

        /// <summary>
        /// Reads every piece's arrays once (main thread), so that workers can merge pieces without touching Godot
        /// resources. True when the kit is there.
        /// </summary>
        public static bool Prepare()
        {
            Load();
            if (_data != null) return _data.Count > 0;
            _data = new List<Piece[]>();
            _index = new Dictionary<string, int>();
            foreach (var kv in _pieces)
            {
                var arr = new Piece[Lods];
                bool ok = true;
                for (int lod = 0; lod < Lods; lod++)
                {
                    var mesh = kv.Value[lod];
                    if (mesh == null || mesh.GetSurfaceCount() == 0) { ok = false; break; }
                    var a = mesh.SurfaceGetArrays(0);
                    var p = new Piece
                    {
                        V = a[(int)Mesh.ArrayType.Vertex].AsVector3Array(),
                        N = a[(int)Mesh.ArrayType.Normal].AsVector3Array(),
                        Uv = a[(int)Mesh.ArrayType.TexUV].AsVector2Array(),
                        Uv2 = a[(int)Mesh.ArrayType.TexUV2].AsVector2Array(),
                        I = a[(int)Mesh.ArrayType.Index].AsInt32Array(),
                        Box = mesh.GetAabb(),
                    };
                    var t = a[(int)Mesh.ArrayType.Tangent];
                    p.T = t.VariantType == Variant.Type.Nil ? null : t.AsFloat32Array();
                    if (p.T != null && p.T.Length != p.V.Length * 4) p.T = null;
                    if (p.Uv2.Length != p.V.Length) p.Uv2 = new Vector2[p.V.Length];
                    if (p.Uv.Length != p.V.Length) p.Uv = new Vector2[p.V.Length];
                    arr[lod] = p;
                }
                if (!ok) continue;
                _index[kv.Key] = _data.Count;
                _data.Add(arr);
            }
            // (to the Rust engine first: it puts the mega pack's after them itself)
            Logic.Native.TownKit_Take(_index, _data);
            Take(_index, _data);
            return _data.Count > 0;
        }

        /// <summary>The kit's pieces by name and number (their arrays by level of detail), the mega pack's put after them.</summary>
        public static void Take(Dictionary<string, int> index, List<Piece[]> data)
        {
            _index = index; _data = data;
            _kitCount = _data.Count;
            // (the mega pack's after them, by their own names; its middle versions its own levels, MegaPack.Item.Mid)
            _mid = new List<int>(new int[_kitCount]);
            for (int i = 0; i < _kitCount; i++) _mid[i] = 1;
            foreach (var it in MegaPack.Items)
            {
                if (_index.ContainsKey(it.Name)) { GD.PrintErr($"[pack] {it.Name}: a piece of the kit has that name"); continue; }
                _index[it.Name] = _data.Count;
                _data.Add(null);
                _mid.Add(it.Mid);
                _pack.Add(it);
                _opening.Add(it.Has("hut") && it.Has("window") ? -1f : it.Has("module") && it.Has("shop") ? -2f : 0f);
            }
            GD.Print($"[kit] {_kitCount} pieces ready for merging, {_data.Count - _kitCount} of the mega pack");
        }

        /// <summary>A piece's number (after Prepare), -1 if the kit has none of that name.</summary>
        public static int Index(string piece) => _index != null && _index.TryGetValue(piece, out int i) ? i : -1;

        /// <summary>A piece's name by number (dev logs).</summary>
        public static string NameOf(int piece)
        {
            if (_index != null) foreach (var (name, i) in _index) if (i == piece) return name;
            return piece.ToString();
        }

        /// <summary>A piece's arrays by number and level of detail (after Prepare; thread safe, read only).</summary>
        public static Piece Data(int piece, int lod) => piece >= _kitCount ? _pack[piece - _kitCount].Lod(lod) : _data[piece][Mathf.Clamp(lod, 0, Lods - 1)];

        /// <summary>The level of detail a piece takes in the squares' middle versions (40 to 160 m): 1 the kit's, the mega
        /// pack's its own (MegaPack.Item.Mid); -1: left out of them.</summary>
        public static int MidLod(int piece) => _mid[piece];

        /// <summary>The level a piece takes within 40 m, its base `up` metres over the ground: the kit's nearest; the mega
        /// pack's too at eye level, its second one higher up (cornices, eaves, the upper floors' shutters: a few metres off
        /// at the least, their finest edges under a pixel; half the near triangles of a street were there). The walls' own
        /// modules always the nearest: their windows are seen through, from the inside too.</summary>
        /// <param name="light">the quarters past 14 m (WorldManager.Kit, KitFull): one level further, the pack's pieces</param>
        public static int NearLod(int piece, float up, bool light = false)
        {
            if (piece < _kitCount) return 0;
            var it = _pack[piece - _kitCount];
            if (it.Has("module") || it.Has("window")) return 0;
            int l = (up > 2.4f ? 1 : 0) + (light ? 1 : 0);
            while (l > 0 && it.Triangles(l) == 0) l--;   // (never a level that draws nothing)
            return l;
        }
        private static List<int> _mid;
        private static readonly List<MegaPack.Item> _pack = new();
        private static int _kitCount;

        /// <summary>A piece of the mega pack (after Prepare).</summary>
        public static bool OfPack(int piece) => piece >= _kitCount;

        /// <summary>What a piece's panes are (CUSTOM0.w in the merged meshes): -1 a hut's window, -2 a shop's front, 0 others.</summary>
        public static float Opening(int piece)
        {
            if (piece >= _kitCount) return _opening[piece - _kitCount];
            if (_huts == -2) { _huts = Index("w_window"); _shops = Index("m_shop"); }
            return piece == _huts ? -1f : piece == _shops ? -2f : 0f;
        }
        private static int _huts = -2, _shops = -2;
        private static readonly List<float> _opening = new();

        /// <summary>A piece of the mega pack's own card (its tags, its bounds), null for the kit's.</summary>
        public static MegaPack.Item PackItem(int piece) => piece >= _kitCount ? _pack[piece - _kitCount] : null;

        private static void Load()
        {
            if (_pieces != null) return;
            _pieces = new Dictionary<string, Mesh[]>();
            var scene = GD.Load<PackedScene>("res://addons/terraforge/game/assets/town_kit/town_kit.glb");
            if (scene == null) { GD.PrintErr("[kit] town_kit.glb missing"); return; }
            var root = scene.Instantiate();
            Collect(root);
            root.Free();
            GD.Print($"[kit] {_pieces.Count} pieces");
        }

        private static void Collect(Node n)
        {
            if (n is MeshInstance3D mi && mi.Mesh != null)
            {
                string name = mi.Name.ToString();
                int k = name.LastIndexOf("_LOD");
                if (k > 0 && int.TryParse(name.Substring(k + 4), out int lod) && lod >= 0 && lod < Lods)
                {
                    string piece = name.Substring(0, k);
                    if (!_pieces.TryGetValue(piece, out var arr)) _pieces[piece] = arr = new Mesh[Lods];
                    arr[lod] = mi.Mesh;
                }
            }
            foreach (var c in n.GetChildren()) Collect(c);
        }
    }
}
