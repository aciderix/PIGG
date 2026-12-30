using System;
using System.Collections.Generic;
using Godot;
using TreasureDigger.Logic;

namespace TreasureDigger.World
{
    /// <summary>
    /// Vegetation (grass, bushes, trees) around the camera, in square patches per layer:
    /// placement on worker threads (VegetationPlacement), one MultiMesh per species variant and LOD per
    /// patch, LOD switch by visibility ranges (no alpha fades), grass shrinking into the ground with
    /// distance. Patches wait for their island's rivers (no plants in river beds).
    /// </summary>
    public partial class WorldManager
    {
        private sealed class VegLayer
        {
            public int Index;
            public double PatchSize, Spacing;
            public float[] LodEnds;     // per-plant distance limits (LOD1, LOD2, far planes) or a single one (grass)
            public float Range => LodEnds[^1];
        }

        /// <summary>One species variant in a patch: its plants and one MultiMesh per LOD.</summary>
        private const int Stride = 7;   // floats per plant in VegSet.Inst

        private sealed class VegSet
        {
            public float Tilt;                   // props: how much each leans with the ground (0 upright)
            public float Stretch, Roll, Spin;    // props: each its own shape (VegSpecies)
            public float[] Basis9;               // props: each one's basis, worked out at its first binning (9 floats a prop)
            public float[] Inst;                 // x, y, z, rot, scale, ground nx, nz (patch-relative, Godot axes)
            public MultiMesh[] Lods;
            public MultiMeshInstance3D[] Nodes;  // (one a LOD: the benchmark's parts of the vegetation)
            public int S, V;                     // its species and variant (the impostor trial swaps their meshes)
            public float[][] Bufs;
        }

        private sealed class VegPatch
        {
            public double X0, Z0;
            public bool Ready;
            public Node3D Root;
            public VegLayer Layer;
            public readonly List<VegSet> Sets = new();
            public double BinX = double.MaxValue, BinZ = double.MaxValue;
        }

        private sealed class VegJob : Job
        {
            public (int, long, long) Key;
            public VegLayer Layer;
            public double X0, Z0;
            public int Epoch;   // _vegEpoch when requested (settlement ground may have arrived since)
            public VegPatch Patch;   // the patch it fills (the key may have been asked for again since: then not this one)
            public VegetationPlacement.Result Result;
            public override void Run() => Result = WorldEngine.Plants(VegSpeciesList, Layer.Index, X0, Z0, Layer.PatchSize, Layer.Spacing);
            public override void Complete(WorldManager w) => w._vegApply.Enqueue(this);   // applied under a time budget
            public override void OnFailed(WorldManager w) => w._vegPatches.Remove(Key);   // requested again
        }

        public static readonly List<VegSpecies> VegSpeciesList = new()
        {
            new VegSpecies { Name = "grass", Layer = 0, HasLods = false, Variants = new[] { "Grass_medium_1", "Grass_large_1", "Grass_large_2" },
                LeafTexture = "grass_atlas", Density = 1.4f, ScaleMin = 1.15f, ScaleMax = 1.9f, MaxSlope = 0.75f, MinHeight = 1.7f,
                MinAltFrac = -1f, MaxAltFrac = 0.75f, Forest = -0.6f },
            // Far grass: sparse crossed cards (4 triangles), from where the detailed grass shrinks away
            // out to ~140 m, so meadows do not end at the feet.
            new VegSpecies { Name = "grass_far", Layer = 3, HasLods = false, Variants = new[] { "@grass_cards" },
                LeafTexture = "grass_atlas", Density = 0.18f, ScaleMin = 1.0f, ScaleMax = 1.8f, MaxSlope = 0.7f, MinHeight = 1.7f,
                MinAltFrac = -1f, MaxAltFrac = 0.72f, Forest = -0.6f },
            new VegSpecies { Name = "bush", Layer = 1, Variants = new[] { "Bush_small_002", "Bush_medium_003", "Bush_big_001" },
                LeafTexture = "bush_leaves", BarkTexture = "bush_bark", Density = 0.028f, ScaleMin = 0.8f, ScaleMax = 1.7f, MaxSlope = 0.9f,
                MinHeight = 2.5f, MinAltFrac = -1f, MaxAltFrac = 0.8f, Forest = 0f, SinkDepth = 0.05f },
            new VegSpecies { Name = "pine", Layer = 2, Variants = new[] { "Pine_big_1", "Pine_medium_2", "Pine_medium_3" }, BillboardSuffix = "_Billboard_LOD3",
                LeafTexture = "pine_leaves", BarkTexture = "pine_bark", Density = 0.0075f, ScaleMin = 0.7f, ScaleMax = 1.15f, MaxSlope = 1.0f,
                MinHeight = 30f, MinAltFrac = 0.33f, MaxAltFrac = 0.88f, Forest = 0.6f, SinkDepth = 0.5f },
            new VegSpecies { Name = "acer", Layer = 2, Variants = new[] { "Acer_medium_1", "Acer_small_1", "Acer_small_2" }, BillboardSuffix = "_Billboard_LOD3",
                LeafTexture = "acer_leaves", BarkTexture = "acer_bark", Density = 0.0055f, ScaleMin = 0.8f, ScaleMax = 1.25f, MaxSlope = 0.95f,
                MinHeight = 2.5f, MinAltFrac = -1f, MaxAltFrac = 0.48f, Forest = 0.6f, SinkDepth = 0.3f },
            // Coconut palms (assets_src/palms, MIT): coasts and low ground, anywhere in or out of forests.
            new VegSpecies { Name = "palm", Layer = 2, Variants = new[] { "Palm_A", "Palm_C", "Palm_E" }, BillboardSuffix = "_Billboard",
                LeafTexture = "palm_leaves", BarkTexture = "palm_bark", Density = 0.012f, ScaleMin = 0.75f, ScaleMax = 1.1f, MaxSlope = 0.45f,
                MinHeight = 1.6f, MinAltFrac = -1f, MaxAltFrac = 0.007f, Forest = 0f, SinkDepth = 0.4f, AtlasCells = 4f },
            // Riverside plants / rocks: placement rules ready (VegSpecies.Habitat: calm shores, still water, torrent beds,
            // see VegetationPlacement.Riparian); species to add with real models (procedural cards did not look organic).
            // Natural props (v113, PropPlacement; Poly Haven models reduced by tools/props: props.glb, props.json): boulders
            // of open slopes and talus, mossy boulders of the forests, logs, stumps, driftwood (layer 7, out to 230 m);
            // cobbles and branches (layer 6, 38 m). In the river beds the same boulders and cobbles (PropPlacement.River).
            new VegSpecies { Name = "rock", Layer = 7, Prop = true, Habitat = PropPlacement.RRock, Density = 0.02f, Tilt = 0.35f, Stretch = 0.22f, Roll = 0.2f, Moss = 0.3f,
                Variants = new[] { "boulder_lichen", "boulder_round", "boulder_block" } },
            new VegSpecies { Name = "rock_moss", Layer = 7, Prop = true, Habitat = PropPlacement.RMoss, Density = 0.007f, Tilt = 0.3f, Stretch = 0.18f, Roll = 0.1f, Moss = 0.15f,
                Variants = new[] { "rock_moss_0", "rock_moss_1", "rock_moss_3", "rock_moss_4", "rock_moss2_0", "rock_moss2_2", "rock_moss2_3", "rock_moss2_5" } },   // (8 of the 11 pieces)
            new VegSpecies { Name = "log", Layer = 7, Prop = true, Habitat = PropPlacement.RLog, Density = 0.003f, Tilt = 1f, Stretch = 0.12f, Spin = 0.6f, Moss = 0.35f,
                ScaleMin = 0.8f, ScaleMax = 1.3f, Variants = new[] { "log_a", "log_b" } },
            new VegSpecies { Name = "stump", Layer = 7, Prop = true, Habitat = PropPlacement.RStump, Density = 0.0008f, Tilt = 0.6f, Stretch = 0.15f, Roll = 0.06f, Moss = 0.3f,
                ScaleMin = 0.7f, ScaleMax = 1.1f, Variants = new[] { "stump_a", "stump_b" } },
            new VegSpecies { Name = "driftwood", Layer = 7, Prop = true, Habitat = PropPlacement.RDrift, Density = 0.02f, Tilt = 1f, Stretch = 0.15f, Spin = 0.8f,
                Variants = new[] { "driftwood_a", "driftwood_b", "log_a", "log_b" } },   // (branches on the high-tide line, trunks on the storm line)
            new VegSpecies { Name = "cobble", Layer = 6, Prop = true, Habitat = PropPlacement.RCobble, Density = 0.06f, Tilt = 0.5f, Stretch = 0.3f, Roll = 1.0f, Moss = 0.15f,
                Variants = new[] { "rock_eroded_a", "rock_eroded_b", "stones_1", "stones_2", "stones_3" } },
            new VegSpecies { Name = "branch", Layer = 6, Prop = true, Habitat = PropPlacement.RBranch, Density = 0.04f, Tilt = 1f, Stretch = 0.2f, Spin = 1.0f,
                ScaleMin = 0.8f, ScaleMax = 1.5f, Variants = new[] { "branches_0", "branches_1", "branches_2" } },
            // The Blendworks trial (v123, PropPlacement.Blendworks): its stones by history (talus, shore, river: two of each)
            // and its shells (tools/props/props_bw.json, res://addons/terraforge/game/assets/props_bw); lying as its shore_stones lays them (on the
            // ground's lean to 70 %, up to 12 degrees more), a little stretched each (two pieces a history).
            new VegSpecies { Name = "bw_big", Layer = 7, Prop = true, PropSet = "props_bw", Habitat = PropPlacement.RBwBig, Tilt = 0.7f, Stretch = 0.12f, Roll = 0.21f,
                Variants = new[] { "bw_talus_a", "bw_talus_b", "bw_shore_a", "bw_shore_b", "bw_river_a", "bw_river_b" } },
            new VegSpecies { Name = "bw_small", Layer = 6, Prop = true, PropSet = "props_bw", Habitat = PropPlacement.RBwSmall, Tilt = 0.7f, Stretch = 0.15f, Roll = 0.21f,
                Variants = new[] { "bw_talus_b", "bw_shore_a", "bw_river_a", "bw_river_b" } },
            new VegSpecies { Name = "bw_shell", Layer = 6, Prop = true, PropSet = "props_bw", Habitat = PropPlacement.RBwShell, Tilt = 1f, Roll = 0.3f,
                Variants = new[] { "bw_conch", "bw_fan" } },
            // Far silhouettes (beyond the impostor range, to ~3.5 km): two crossed cards with the side
            // view of the real trees, placed by the same rules, so distant forests are where the trees
            // will be. Sparse but scaled up (one card stands for a few crowns).
            new VegSpecies { Name = "far_pine", Layer = 4, HasLods = false, Variants = new[] { "@far_pine" }, LeafTexture = "bb_clump_pine", AtlasCells = 0f,
                Density = 0.0011f, ScaleMin = 0.85f, ScaleMax = 1.15f, MaxSlope = 1.0f, MinHeight = 30f, MinAltFrac = 0.33f, MaxAltFrac = 0.88f,
                Forest = 0.6f, SinkDepth = 1.0f },
            new VegSpecies { Name = "far_acer", Layer = 4, HasLods = false, Variants = new[] { "@far_acer" }, LeafTexture = "bb_clump_acer", AtlasCells = 0f,
                Density = 0.0009f, ScaleMin = 0.85f, ScaleMax = 1.15f, MaxSlope = 0.95f, MinHeight = 6f, MinAltFrac = -1f, MaxAltFrac = 0.48f,
                Forest = 0.6f, SinkDepth = 1.0f },
            // Very far (3.5-12 km, distant mountains): one big card per ~110 m stands for a stand of trees.
            new VegSpecies { Name = "far2_pine", Layer = 5, HasLods = false, Variants = new[] { "@far_pine" }, LeafTexture = "bb_clump_pine", AtlasCells = 0f,
                Density = 0.0001f, ScaleMin = 1.5f, ScaleMax = 2.0f, MaxSlope = 1.0f, MinHeight = 30f, MinAltFrac = 0.33f, MaxAltFrac = 0.88f,
                Forest = 0.6f, SinkDepth = 3.0f },
            new VegSpecies { Name = "far2_acer", Layer = 5, HasLods = false, Variants = new[] { "@far_acer" }, LeafTexture = "bb_clump_acer", AtlasCells = 0f,
                Density = 0.00008f, ScaleMin = 1.5f, ScaleMax = 2.0f, MaxSlope = 0.95f, MinHeight = 6f, MinAltFrac = -1f, MaxAltFrac = 0.48f,
                Forest = 0.6f, SinkDepth = 3.0f },
        };

        private VegLayer[] _vegLayers;
        private readonly Dictionary<(int, long, long), VegPatch> _vegPatches = new();
        private Node3D _vegRoot;
        private double _vegTimer;
        private bool _vegEnabled;
        private float _vegRangeScale = 1f;
        private bool _vegGrass = true;
        // [species][variant][lod] -> mesh (materials assigned)
        private Mesh[][][] _vegMeshes;

        /// <summary>Phase 2 (v130, adopted in v131): the far trees and far stands as impostors (foliage_impostor.gdshader,
        /// td2 impostors); TD_IMPOSTORS=0 for the crossed planes of v129.</summary>
        public static bool ImpostorsOn = System.Environment.GetEnvironmentVariable("TD_IMPOSTORS") != "0";
        public static int VegInstances, VegPatchesShown;
        /// <summary>The probes' close-ups of the ground (PROBE_NOTREES=1): the bushes and trees hidden (layers 1, 2, 4, 5),
        /// the grass, stones, rocks and wood kept; patches placed later follow.</summary>
        public static bool DevHideTrees;

        /// <summary>The rocks and wood's shadows (GraphicsQuality: High only; on the phone's Medium, the v114 report's slow
        /// frames were in the wooded valleys, the props' near pieces casting shadows).</summary>
        public bool PropShadows = true;

        public void SetPropShadows(bool on)
        {
            PropShadows = on;
            var mode = on ? GeometryInstance3D.ShadowCastingSetting.On : GeometryInstance3D.ShadowCastingSetting.Off;
            foreach (var kv in _vegPatches)
                if (kv.Key.Item1 == 7 && kv.Value.Root != null)
                    foreach (var ch in kv.Value.Root.GetChildren())
                        if (ch is MultiMeshInstance3D mmi && mmi.GetInstanceShaderParameter("lod_fade").AsVector4().X < 0f) mmi.CastShadow = mode;   // (LOD 0: fades in from -2)
        }

        /// <summary>The benchmark's « sans rochers ni bois »: the natural props hidden, those placed later too.</summary>
        public bool PropsHidden;

        public void SetPropsVisible(bool on)
        {
            PropsHidden = !on;
            foreach (var kv in _vegPatches)
                if (kv.Key.Item1 >= VegetationPlacement.PropLayer && kv.Value.Root != null) kv.Value.Root.Visible = on;
        }

        /// <summary>The natural props (v113 to v116: rocks, stones, logs, stumps, branches, driftwood) are off in the game since
        /// v117 (the player: « au pied des cascades et dans les rivières c'est pas crédible, c'est en cercle au pied des
        /// cascades [...] tout fait artificiel » and their cost, a third of the triangles in a rich view): neither placed nor
        /// loaded. TD_PROPS=1 puts them back (development; PropPlacement, docs/recherches/decors_naturels.md and
        /// placement_procedural.md for the next try).</summary>
        public static bool NoProps => System.Environment.GetEnvironmentVariable("TD_PROPS") != "1";

        /// <summary>The Blendworks trial (v123, the player: « comparatif et test in game version actuelle vs améliorée par ses
        /// techniques et outils »): its stones and shells laid by its laws (PropPlacement.Blendworks), the grass in clumps
        /// (VegetationPlacement, Thomas process); v124: its river banks (Hydrology) and stones in the water. Off by default;
        /// the « Essai Blendworks » button or TD_BW=1 (probes).</summary>
        // (on since v127: no longer a trial; TD_BW=0 without it, for the probes)
        public static bool BlendworksTrial { get; internal set; } = System.Environment.GetEnvironmentVariable("TD_BW") != "0";

        /// <summary>The prop layers as the trial wants them: its small stones and shells in 128 m patches (half the draws of 64 m
        /// ones for the same 38 m), its big stones out to 110 m (beyond, a stone of 50 cm is a few pixels): v113's otherwise.</summary>
        private void TrialLayers()
        {
            _vegLayers[6] = new VegLayer { Index = 6, PatchSize = BlendworksTrial ? 128 : 64, Spacing = 1.6, LodEnds = new[] { 14f, 38f } };
            _vegLayers[7] = new VegLayer { Index = 7, PatchSize = 256, Spacing = 5.0, LodEnds = BlendworksTrial ? new[] { 25f, 110f } : new[] { 30f, 170f } };
        }

        /// <summary>The trial on or off. Its river banks (IslandHydrology.TrialRivers, v124) change the ground itself: the
        /// world is built again round the camera (same seed: the digs, the hunt and the map as they were, the loading screen
        /// while it comes back); the plants and props placed again with it (results worked out before are dropped).</summary>
        public void SetBlendworksTrial(bool on)
        {
            if (on == BlendworksTrial) return;
            TerrainSampler.Invalidate();   // (before the rivers' setting changes: see RegenerateWorld)
            BlendworksTrial = on;
            IslandHydrology.TrialRivers = on;
            WorldEngine.Settings();
            FreshwaterMaterial?.SetShaderParameter("trial_clear", on ? 1f : 0f);   // (its clear water: freshwater.gdshader)
            if (_vegEnabled)
            {
                TrialLayers();
                _vegEpoch++;
                _vegRefreshed.Add((double.MinValue, double.MinValue, double.MaxValue, double.MaxValue, _vegEpoch));
            }
            RegenerateWorld();
        }

        public void DevApplyHideTrees()
        {
            foreach (var kv in _vegPatches)
                if (kv.Value.Root != null && kv.Key.Item1 is 1 or 2 or 4 or 5) kv.Value.Root.Visible = !DevHideTrees;
        }

        /// <summary>Plant and prop patches requested and not placed yet (the probes wait for them).</summary>
        public int VegPending { get { int n = 0; foreach (var p in _vegPatches.Values) if (!p.Ready) n++; return n; } }
        /// <summary>What the natural props draw now: instances, triangles and draws (MultiMeshes with something to
        /// draw), by layer (6 stones and branches, 7 rocks and wood); for the probes and the performance report.</summary>
        /// <summary>The vegetation layers that exist (dev probes, phase 2: each layer's share of an image).</summary>
        public int[] VegLayerIndices()
        {
            var l = new List<int>();
            if (_vegLayers != null) for (int i = 0; i < _vegLayers.Length; i++) if (_vegLayers[i] != null) l.Add(i);
            return l.ToArray();
        }

        /// <summary>One layer's plants by species and level of detail: instances, triangles each, in all (dev probes).</summary>
        public string VegDetail(int layer)
        {
            var rows = new SortedDictionary<string, (long inst, long tri)>();
            foreach (var kv in _vegPatches)
            {
                if (kv.Key.Item1 != layer || kv.Value.Root == null || !kv.Value.Root.Visible) continue;
                foreach (var set in kv.Value.Sets)
                    for (int l = 0; l < set.Lods.Length; l++)
                    {
                        var mm = set.Lods[l];
                        int n = mm.VisibleInstanceCount;
                        if (n <= 0 || mm.Mesh == null) continue;
                        long t = 0;
                        for (int si = 0; si < mm.Mesh.GetSurfaceCount(); si++)
                            t += mm.Mesh.SurfaceGetArrays(si)[(int)Mesh.ArrayType.Index].Obj is int[] ix ? ix.Length / 3 : 0;
                        string k = $"{mm.Mesh.ResourceName}{(string.IsNullOrEmpty(mm.Mesh.ResourceName) ? "lod" : "")}{l}·{t}";
                        rows.TryGetValue(k, out var r);
                        rows[k] = (r.inst + n, r.tri + t * n);
                    }
            }
            var sb = new System.Text.StringBuilder();
            foreach (var kv in rows) sb.Append($"{kv.Key} tri ×{kv.Value.inst} = {kv.Value.tri / 1000} k ; ");
            return sb.ToString();
        }

        /// <summary>Shows or hides every patch of one vegetation layer (dev probes: what it adds to an image).</summary>
        public void SetVegLayerShown(int layer, bool on)
        {
            foreach (var kv in _vegPatches)
                if (kv.Key.Item1 == layer && kv.Value.Root != null) kv.Value.Root.Visible = on;
        }

        public string PropStats()
        {
            var sb = new System.Text.StringBuilder();
            foreach (int li in new[] { 6, 7 })
            {
                long inst = 0, tris = 0; int draws = 0;
                foreach (var kv in _vegPatches)
                {
                    if (kv.Key.Item1 != li || kv.Value.Root == null) continue;
                    foreach (var set in kv.Value.Sets)
                        foreach (var mm in set.Lods)
                        {
                            int n = mm.VisibleInstanceCount;
                            if (n <= 0 || mm.Mesh == null) continue;
                            draws++;
                            inst += n;
                            long t = 0;
                            for (int si = 0; si < mm.Mesh.GetSurfaceCount(); si++)
                            {
                                var arr = mm.Mesh.SurfaceGetArrays(si);
                                t += arr[(int)Mesh.ArrayType.Index].Obj is int[] ix ? ix.Length / 3 : 0;
                            }
                            tris += t * n;
                        }
                }
                sb.Append($"{(li == 6 ? "pierres et branches" : "rochers et bois")} : {inst} visibles, {tris / 1000} k triangles, {draws} appels ; ");
            }
            return sb.ToString();
        }

        /// <summary>Natural prop patches requested and not placed yet within r metres of (wx, wz) (the probes).</summary>
        public int PropsPending(double wx, double wz, double r)
        {
            int n = 0;
            foreach (var kv in _vegPatches)
            {
                var p = kv.Value;
                if (p.Ready || kv.Key.Item1 < VegetationPlacement.PropLayer) continue;
                double s = p.Layer.PatchSize, dx = p.X0 + s / 2 - wx, dz = p.Z0 + s / 2 - wz;
                if (Math.Sqrt(dx * dx + dz * dz) < r + s * 0.71) n++;
            }
            return n;
        }

        private void SetupVegetation()
        {
            _vegEnabled = WorldScale == ScalePreset.Tahiti && System.Environment.GetEnvironmentVariable("TD_NO_VEG") != "1"
                          && ResourceLoader.Exists("res://addons/terraforge/game/vegetation/meshes/Grass_small_2.res");
            if (!_vegEnabled) return;
            _vegRoot = new Node3D { Name = "Vegetation" };
            AddChild(_vegRoot);
            _vegLayers = new[]
            {
                // Large patches: one draw per variant and LOD per patch, so fewer, bigger patches (mobile
                // draw-call budget); plants are binned per LOD individually, so the size costs no triangles.
                new VegLayer { Index = 0, PatchSize = 64, Spacing = 0.85, LodEnds = new[] { 60f } },
                new VegLayer { Index = 1, PatchSize = 128, Spacing = 3.0, LodEnds = new[] { 22f, 78f, 280f } },
                new VegLayer { Index = 2, PatchSize = 256, Spacing = 6.0, LodEnds = new[] { 42f * ImpostorStart / 88f, ImpostorStart, ImpostorEnd } },   // (v150: on the trees' own grid, VegetationPlacement.TreeCell)
                new VegLayer { Index = 3, PatchSize = 128, Spacing = 2.2, LodEnds = new[] { 140f } },
                new VegLayer { Index = 4, PatchSize = 1024, Spacing = 20.0, LodEnds = new[] { 3500f } },
                new VegLayer { Index = 5, PatchSize = 4096, Spacing = 60.0, LodEnds = new[] { 12000f } },
                // natural props (v113): stones and branches; rocks, logs and driftwood
                new VegLayer { Index = 6, PatchSize = 64, Spacing = 1.6, LodEnds = new[] { 14f, 38f } },
                new VegLayer { Index = 7, PatchSize = 256, Spacing = 5.0, LodEnds = new[] { 30f, 170f } },   // (230 m: up to 700 props in view, 150 k triangles)
            };
            TrialLayers();
            var foliage = GD.Load<Shader>("res://addons/terraforge/game/shaders/foliage.gdshader");
            var impostor = GD.Load<Shader>("res://addons/terraforge/game/shaders/foliage_impostor.gdshader");
            LoadImpostors();
            Texture2D Tex(string n) => GD.Load<Texture2D>($"res://addons/terraforge/game/vegetation/textures/{n}.png");
            _vegMeshes = new Mesh[VegSpeciesList.Count][][];
            var props = NoProps ? new Dictionary<string, (Mesh[] lods, int layer, float size, float height)>() : LoadProps("props");
            // (the Blendworks trial's pieces always: 8 pieces, 1.7 MB, for its button)
            var propsBw = LoadProps("props_bw");
            for (int s = 0; s < VegSpeciesList.Count; s++)
            {
                var sp = VegSpeciesList[s];
                if (sp.Prop)
                {
                    _vegMeshes[s] = PropMeshes(sp, sp.PropSet == "props_bw" ? propsBw : props);
                    continue;
                }
                var leaf = new ShaderMaterial { Shader = foliage };
                leaf.SetShaderParameter("albedo_tex", Tex(sp.LeafTexture));
                if (sp.Layer == 3)
                {
                    leaf.SetShaderParameter("normals_up", true);
                    leaf.SetShaderParameter("base_darkening", 0.35f);
                    leaf.SetShaderParameter("plant_height", 0.6f);
                    leaf.SetShaderParameter("wind_strength", 0.15f);
                    leaf.SetShaderParameter("tint", new Color(0.56f, 0.52f, 0.3f));
                    leaf.SetShaderParameter("canopy_occlusion", 0f);
                }
                else if (sp.Layer == 0)
                {
                    leaf.SetShaderParameter("normals_up", true);
                    leaf.SetShaderParameter("base_darkening", 0.45f);
                    leaf.SetShaderParameter("plant_height", 0.45f);
                    leaf.SetShaderParameter("wind_strength", 0.25f);
                    leaf.SetShaderParameter("shrink_start", 40f);
                    leaf.SetShaderParameter("shrink_end", 62f);
                    leaf.SetShaderParameter("tint", new Color(0.56f, 0.52f, 0.3f));   // toward the ground photos (olive / straw)
                    leaf.SetShaderParameter("canopy_occlusion", 0f);
                }
                else
                {
                    if (sp.Layer == 1) leaf.SetShaderParameter("tint", new Color(0.74f, 0.76f, 0.6f));
                    // (v152: the bushes too: their leaf cards shadowed themselves as the trees' did, black blots on the grass)
                    if (sp.Layer == 2 || sp.Layer == 1)
                    {
                        // (v151, the forest trial's modes: without the sun's shadow, as their impostors)
                        TreeLeafMode(leaf, CanopyMode, sp.Name);
                        _treeLeaves.Add((leaf, sp.Name));
                    }
                    leaf.SetShaderParameter("plant_height", sp.Layer == 1 ? 1.2f : 12f);
                    leaf.SetShaderParameter("wind_strength", sp.Layer == 1 ? 0.05f : 0.012f);
                }
                Material bark = null;
                if (sp.BarkTexture != null)
                {
                    // Bark shares the foliage shader (same wind, same LOD cross-fade), opaque texture.
                    var bm = new ShaderMaterial { Shader = foliage };
                    bm.SetShaderParameter("albedo_tex", Tex(sp.BarkTexture));
                    if (sp.Name == "palm") bm.SetShaderParameter("tint", new Color(0.6f, 0.57f, 0.52f));   // pale bark photo
                    bm.SetShaderParameter("translucency", 0f);
                    bm.SetShaderParameter("normal_up", 0f);
                    bm.SetShaderParameter("canopy_occlusion", 0f);
                    bm.SetShaderParameter("alpha_cut", 0.01f);
                    bm.SetShaderParameter("plant_height", sp.Layer == 1 ? 1.2f : 12f);
                    bm.SetShaderParameter("wind_strength", sp.Layer == 1 ? 0.05f : 0.012f);
                    bark = bm;
                }
                _vegMeshes[s] = new Mesh[sp.Variants.Length][];
                for (int v = 0; v < sp.Variants.Length; v++)
                {
                    string b = sp.Variants[v];
                    var names = sp.HasLods ? new[] { b + "_LOD1", b + "_LOD2", b + sp.BillboardSuffix } : new[] { b };
                    _vegMeshes[s][v] = new Mesh[names.Length];
                    for (int l = 0; l < names.Length; l++)
                    {
                        // (v131: the far trees and stands as impostors, adopted, the crossed planes of v129 no longer loaded;
                        // TD_IMPOSTORS=0 for them)
                        var imp = ImpostorsOn ? ImpostorMesh(sp, b, names[l], l == names.Length - 1, impostor, Tex) : null;
                        if (imp != null)
                        {
                            if (imp.SurfaceGetMaterial(0) is ShaderMaterial im) RegisterFarTree(im, sp.Name, CanopyMode);   // (v151)
                            _vegMeshes[s][v][l] = imp;
                            continue;
                        }
                        var mesh = names[l] == "@grass_cards" ? BuildGrassCards() : names[l] == "@far_pine" ? BuildFarCards(true)
                            : names[l] == "@far_acer" ? BuildFarCards(false) : GD.Load<ArrayMesh>($"res://addons/terraforge/game/vegetation/meshes/{names[l]}.res");
                        for (int si = 0; si < mesh.GetSurfaceCount(); si++)
                        {
                            string kind = mesh.SurfaceGetName(si);
                            Material m = kind == "bark" ? bark : leaf;
                            if (kind == "billboard")
                            {
                                var bbm = new ShaderMaterial { Shader = foliage };
                                bbm.SetShaderParameter("albedo_tex", Tex(sp.Layer >= 4 ? sp.LeafTexture : "bb_" + b.ToLowerInvariant()));
                                bbm.SetShaderParameter("wind_strength", 0f);
                                // Palm impostors are baked from the real albedo (unlit): no extra darkening.
                                bbm.SetShaderParameter("tint", sp.Name == "palm" ? new Color(0.92f, 0.95f, 0.85f) : new Color(0.8f, 0.82f, 0.72f));
                                bbm.SetShaderParameter("canopy_occlusion", 0.25f);
                                bbm.SetShaderParameter("billboard_mode", true);
                                bbm.SetShaderParameter("has_top_view", sp.Layer < 4);
                                bbm.SetShaderParameter("translucency", 0.07f);
                                // Tree impostor atlases are 3 columns wide (side views + top view).
                                bbm.SetShaderParameter("atlas_cells_x", sp.Layer == 2 || sp.Layer >= 4 ? sp.AtlasCells : 0f);
                                bbm.SetShaderParameter("plant_height", sp.Layer == 1 ? 1.2f : 12f);
                                m = bbm;
                            }
                            mesh.SurfaceSetMaterial(si, m ?? leaf);
                        }
                        _vegMeshes[s][v][l] = mesh;
                    }
                }
            }
        }

        /// <summary>The natural props' pieces (res://addons/terraforge/game/assets/props: props.json, props.glb, the two texture arrays): name ->
        /// (its two meshes, its texture layer, its longest horizontal side, its height). Empty when missing.</summary>
        private static Dictionary<string, (Mesh[] lods, int layer, float size, float height)> LoadProps(string set)
        {
            var res = new Dictionary<string, (Mesh[], int, float, float)>();
            try
            {
                string text = Godot.FileAccess.GetFileAsString($"res://addons/terraforge/game/assets/{set}/props.json");
                if (string.IsNullOrEmpty(text) || !ResourceLoader.Exists($"res://addons/terraforge/game/assets/{set}/props.glb")) { GD.PrintErr($"[props] {set}/props.json or props.glb missing"); return res; }
                var meshes = new Dictionary<string, Mesh>();
                var scene = GD.Load<PackedScene>($"res://addons/terraforge/game/assets/{set}/props.glb").Instantiate();
                void Walk(Node n)
                {
                    if (n is MeshInstance3D mi && mi.Mesh != null) meshes[n.Name] = mi.Mesh;
                    foreach (var ch in n.GetChildren()) Walk(ch);
                }
                Walk(scene);
                scene.Free();
                using var doc = System.Text.Json.JsonDocument.Parse(text);
                foreach (var p in doc.RootElement.GetProperty("pieces").EnumerateArray())
                {
                    string name = p.GetProperty("name").GetString();
                    var sz = p.GetProperty("size");
                    float x = sz[0].GetSingle(), h = sz[1].GetSingle(), z = sz[2].GetSingle();
                    if (!meshes.TryGetValue(name + "_L0", out var m0) || !meshes.TryGetValue(name + "_L1", out var m1)) continue;
                    res[name] = (new[] { m0, m1 }, p.GetProperty("layer").GetInt32(), Math.Max(x, z), h);
                }
                GD.Print($"[props] {set}: {res.Count} pieces of {doc.RootElement.GetProperty("pieces").GetArrayLength()} loaded ({meshes.Count} meshes in props.glb: {string.Join(", ", System.Linq.Enumerable.Take(meshes.Keys, 4))}...)");
            }
            catch (Exception e)
            {
                GD.PrintErr($"[props] {e.Message}");
            }
            return res;
        }

        /// <summary>A prop species' meshes (two LODs a variant), each variant its material (props.gdshader, its texture
        /// layer); its variants' sizes for the placement. A variant missing from props.glb: an empty mesh, never placed.</summary>
        private static Mesh[][] PropMeshes(VegSpecies sp, Dictionary<string, (Mesh[] lods, int layer, float size, float height)> props)
        {
            // (none loaded when the props are off: neither their shader nor their two texture arrays, 14 MB)
            var shader = props.Count > 0 ? GD.Load<Shader>("res://addons/terraforge/game/shaders/props.gdshader") : null;
            string dir = $"res://addons/terraforge/game/assets/{sp.PropSet}";
            var alb = props.Count > 0 && ResourceLoader.Exists($"{dir}/props_albedo.webp") ? GD.Load<TextureLayered>($"{dir}/props_albedo.webp") : null;
            var nor = props.Count > 0 && ResourceLoader.Exists($"{dir}/props_normal.png") ? GD.Load<TextureLayered>($"{dir}/props_normal.png") : null;
            var res = new Mesh[sp.Variants.Length][];
            sp.VSize = new float[sp.Variants.Length];
            sp.VHeight = new float[sp.Variants.Length];
            for (int v = 0; v < sp.Variants.Length; v++)
            {
                if (!props.TryGetValue(sp.Variants[v], out var pc) || alb == null || nor == null)
                {
                    res[v] = new Mesh[] { new ArrayMesh(), new ArrayMesh() };
                    sp.VSize[v] = 1e6f; sp.VHeight[v] = 0f;   // (scaled to nothing)
                    continue;
                }
                var mat = new ShaderMaterial { Shader = shader };
                mat.SetShaderParameter("albedo_arr", alb);
                mat.SetShaderParameter("normal_arr", nor);
                mat.SetShaderParameter("layer", (float)pc.layer);
                mat.SetShaderParameter("moss", sp.Moss);
                // (wood a little darker and more matte under the trees; rocks as they are)
                if (sp.Habitat is PropPlacement.RLog or PropPlacement.RStump or PropPlacement.RBranch) mat.SetShaderParameter("tint", new Color(0.86f, 0.84f, 0.8f));
                // bleached by sun and salt: toward a silver grey, the trunks (dark bark) more than the branches (already pale)
                if (sp.Habitat == PropPlacement.RDrift) { mat.SetShaderParameter("tint", new Color(1.04f, 1.02f, 1.0f)); mat.SetShaderParameter("bleach", sp.Variants[v].StartsWith("log") ? 0.5f : 0.2f); }
                // Blendworks' pieces: darker where they meet the ground over a height to their size (its contact darkening, 36 %
                // at most), not over 30 cm (a pebble would be dark all over)
                if (sp.Habitat == PropPlacement.RBwBig) { mat.SetShaderParameter("contact", 0.33f); mat.SetShaderParameter("contact_height", 0.18f); }
                if (sp.Habitat == PropPlacement.RBwSmall) { mat.SetShaderParameter("contact", 0.3f); mat.SetShaderParameter("contact_height", 0.06f); }
                if (sp.Habitat == PropPlacement.RBwShell) { mat.SetShaderParameter("contact", 0.15f); mat.SetShaderParameter("contact_height", 0.02f); mat.SetShaderParameter("variation", 0.2f); }
                res[v] = new Mesh[2];
                for (int l = 0; l < 2; l++)
                {
                    var m = (Mesh)pc.lods[l].Duplicate();
                    for (int si = 0; si < m.GetSurfaceCount(); si++) m.SurfaceSetMaterial(si, mat);
                    res[v][l] = m;
                }
                sp.VSize[v] = pc.size; sp.VHeight[v] = pc.height;
            }
            return res;
        }

        /// <summary>Two crossed side views of a tree impostor atlas (far silhouettes), base at the origin.</summary>
        private static ArrayMesh BuildFarCards(bool pine)
        {
            // Stand of trees (tools/make_far_clumps.py: 768 x 384 texture, trees standing on its bottom edge).
            float h = pine ? 16.7f : 12.4f, w = h * 2f;
            Vector2 a0 = new(0f, 0f), a1 = new(1f, 1f), b0 = new(0f, 0f), b1 = new(1f, 1f);
            var v = new List<Vector3>(); var uv = new List<Vector2>(); var nrm = new List<Vector3>(); var idx = new List<int>();
            void Card(Vector3 axis, Vector3 n, Vector2 t0, Vector2 t1)
            {
                int b = v.Count;
                v.Add(-axis * w * 0.5f); v.Add(axis * w * 0.5f); v.Add(axis * w * 0.5f + Vector3.Up * h); v.Add(-axis * w * 0.5f + Vector3.Up * h);
                uv.Add(new Vector2(t0.X, t1.Y)); uv.Add(new Vector2(t1.X, t1.Y)); uv.Add(new Vector2(t1.X, t0.Y)); uv.Add(new Vector2(t0.X, t0.Y));
                for (int i = 0; i < 4; i++) nrm.Add(n);
                idx.AddRange(new[] { b, b + 1, b + 2, b, b + 2, b + 3 });
            }
            Card(Vector3.Back, Vector3.Right, a0, a1);
            Card(Vector3.Right, Vector3.Back, b0, b1);
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = v.ToArray();
            arrays[(int)Mesh.ArrayType.Normal] = nrm.ToArray();
            arrays[(int)Mesh.ArrayType.TexUV] = uv.ToArray();
            arrays[(int)Mesh.ArrayType.Index] = idx.ToArray();
            var m = new ArrayMesh();
            m.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
            m.SurfaceSetName(0, "billboard");
            return m;
        }

        /// <summary>Two crossed vertical cards with the big grass clumps of the atlas (far grass).</summary>
        private static ArrayMesh BuildGrassCards()
        {
            var v = new List<Vector3>(); var uv = new List<Vector2>(); var nrm = new List<Vector3>(); var idx = new List<int>();
            void Card(Vector3 axis, Vector2 uv0, Vector2 uv1, float w, float h)
            {
                int b = v.Count;
                v.Add(-axis * w * 0.5f); v.Add(axis * w * 0.5f); v.Add(axis * w * 0.5f + Vector3.Up * h); v.Add(-axis * w * 0.5f + Vector3.Up * h);
                uv.Add(new Vector2(uv0.X, uv1.Y)); uv.Add(new Vector2(uv1.X, uv1.Y)); uv.Add(new Vector2(uv1.X, uv0.Y)); uv.Add(new Vector2(uv0.X, uv0.Y));
                for (int i = 0; i < 4; i++) nrm.Add(Vector3.Up);
                idx.AddRange(new[] { b, b + 1, b + 2, b, b + 2, b + 3 });
            }
            Card(Vector3.Right, new Vector2(0.03f, 0.02f), new Vector2(0.62f, 0.29f), 1.1f, 0.48f);
            Card(Vector3.Back, new Vector2(0.0f, 0.70f), new Vector2(0.70f, 0.99f), 1.15f, 0.48f);
            var arrays = new Godot.Collections.Array();
            arrays.Resize((int)Mesh.ArrayType.Max);
            arrays[(int)Mesh.ArrayType.Vertex] = v.ToArray();
            arrays[(int)Mesh.ArrayType.Normal] = nrm.ToArray();
            arrays[(int)Mesh.ArrayType.TexUV] = uv.ToArray();
            arrays[(int)Mesh.ArrayType.Index] = idx.ToArray();
            var m = new ArrayMesh();
            m.AddSurfaceFromArrays(Mesh.PrimitiveType.Triangles, arrays);
            m.SurfaceSetName(0, "leaves");
            return m;
        }

        private Vector3 VegPosition(VegPatch p) => new((float)(p.X0 - OriginX), 0f, (float)(-(p.Z0 - OriginZ)));

        private void UpdateVegetation(double delta, double wx, double wz)
        {
            if (!_vegEnabled) return;
            _vegTimer += delta;
            if (_vegTimer < 0.3) return;
            _vegTimer = 0;
            // (v152) the forests' climate (the trial's modes): once worked out, the trees planted again with it
            // (the trees wait for it, ForestClimate.Pending; any planted before the island's hydrology was there, again)
            if (ForestClimate.Update(ShaderBaseX, ShaderBaseZ, ref _climateRectSent))
                RefreshVegetationArea(double.MinValue, double.MinValue, double.MaxValue, double.MaxValue, treesOnly: true);
            // (v152) the trees' distances after the 3D resolution: re-binned at once, the ground's crowns from the new end
            float trs = TreeResScale();
            if (Math.Abs(trs - _treeResScale) > 0.01f)
            {
                _treeResScale = trs;
                foreach (var p in _vegPatches.Values) if (p.Layer.Index is 2 or 4 or 5) p.BinX = double.NaN;
                SetTerrainParam("canopy_start", CanopyStart());
            }
            float camY = _camAboveGround;
            var needed = new HashSet<(int, long, long)>();
            foreach (var layer in _vegLayers)
            {
                if ((layer.Index == 0 || layer.Index == 3 || layer.Index == 6) && !_vegGrass) continue;   // (Low: no grass, no small stones)
                if (layer.Index is 2 or 4 or 5 && ForestClimate.Pending) continue;   // (v152: the trees wait for the climate, a second, not planted twice)
                if (layer.Index >= VegetationPlacement.PropLayer && NoProps && !BlendworksTrial) continue;   // (off since v117, TD_PROPS=1 to see them; the Blendworks trial's)
                double range = layer.Range * RangeScale(layer);
                if (camY > range) continue;
                // Requested a patch ahead of the plant range (moving camera: ready when it comes into range).
                double reach = Math.Sqrt(Math.Max(0, range * range - camY * camY)) + layer.PatchSize * (layer.Index == 0 ? 1.3 : 0.9);
                // Loaded patches are kept a little beyond the request range (no load / unload churn when
                // going back and forth over a boundary).
                double keep = reach * 1.2 + layer.PatchSize * 0.25;
                long ix0 = (long)Math.Floor((wx - keep) / layer.PatchSize), ix1 = (long)Math.Floor((wx + keep) / layer.PatchSize);
                long iz0 = (long)Math.Floor((wz - keep) / layer.PatchSize), iz1 = (long)Math.Floor((wz + keep) / layer.PatchSize);
                for (long iz = iz0; iz <= iz1; iz++)
                    for (long ix = ix0; ix <= ix1; ix++)
                    {
                        double x0 = ix * layer.PatchSize, z0 = iz * layer.PatchSize;
                        double cx = x0 + layer.PatchSize / 2 - wx, cz = z0 + layer.PatchSize / 2 - wz;
                        var key = (layer.Index, ix, iz);
                        bool loaded = _vegPatches.ContainsKey(key);
                        // Behind the camera, shrubs and trees are loaded to about half their range.
                        double vf = layer.Index == 0 ? 1.0 : ViewRangeFactor(cx, cz, layer.PatchSize * 0.75 + 40.0, loaded);
                        double d = Math.Sqrt(cx * cx + cz * cz);
                        if (d > (loaded ? keep : reach) * vf) continue;
                        needed.Add(key);
                        if (loaded) continue;
                        var patch = new VegPatch { X0 = x0, Z0 = z0, Layer = layer };
                        _vegPatches[key] = patch;
                        var lay = layer;
                        // Placement already computed earlier (area visited before): no job, instant.
                        if (_vegResultCache.TryGetValue(key, out var cached))
                        {
                            _vegApply.Enqueue(new VegJob { Key = key, Layer = lay, X0 = x0, Z0 = z0, Result = cached.Result, Epoch = _vegEpoch, Patch = patch });
                            cached.Stamp = ++_vegCacheClock;
                            continue;
                        }
                        Enqueue(new VegJob
                        {
                            Key = key, Layer = lay, X0 = x0, Z0 = z0, Epoch = _vegEpoch, Patch = patch,
                            Priority = () =>
                            {
                                var (cwx, cwz) = CameraWorld();
                                double s = lay.PatchSize;
                                double dx = patch.X0 + s / 2 - cwx, dz = patch.Z0 + s / 2 - cwz;
                                double d = Math.Sqrt(dx * dx + dz * dz);
                                // In front of the camera first: what is behind costs a few hundred metres.
                                var f = -Camera.GlobalTransform.Basis.Z;
                                double fl = Math.Sqrt(f.X * f.X + f.Z * f.Z);
                                double ahead = fl > 1e-3 && d > s ? (dx * f.X + -dz * f.Z) / (fl * d) : 1.0;   // world z = -Godot z
                                double edge = Math.Max(0, d - s * 0.71);
                                // (the natural props, layers 6 and 7, as the bushes: they came after the far
                                // silhouettes, the last of all, v113)
                                return 30000f + (float)(edge * (ahead < 0 ? 6.0 : 3.0)) + (lay.Index >= VegetationPlacement.PropLayer ? 200f : lay.Index * 200f) - (lay.Index == 0 ? 600f : 0f)
                                    + (lay.Index == 4 || lay.Index == 5 ? 9000f : 0f);   // far silhouettes after the terrain nodes
                            },
                        });
                    }
            }
            var remove = new List<(int, long, long)>();
            foreach (var kv in _vegPatches) if (!needed.Contains(kv.Key)) remove.Add(kv.Key);
            foreach (var k in remove) { _vegPatches[k].Root?.QueueFree(); _vegPatches.Remove(k); }
            int shown = 0; foreach (var p in _vegPatches.Values) if (p.Root != null) shown++;
            VegPatchesShown = shown;
        }

        private readonly Queue<VegJob> _vegApply = new();

        private void UpdateVegetationLods(double wx, double wz)
        {
            if (!_vegEnabled) return;
            // Finished patches are turned into MultiMeshes a few per frame (several big patches arriving
            // together made a visible freeze); nearest first is already the job order.
            ulong t0 = Time.GetTicksUsec();
            ulong budget = InitialLoadDone ? 3000UL : 12000UL;
            while (_vegApply.Count > 0 && Time.GetTicksUsec() - t0 < budget) OnVegPatch(_vegApply.Dequeue());
            RebinVegetation(wx, wz);
        }

        /// <summary>
        /// Draws every vegetation mesh / material once behind the loading screen, so their shaders and
        /// pipelines are compiled before the first plants appear (first-use compilation froze the game).
        /// </summary>
        public Node3D CreateVegetationWarmup(Camera3D cam)
        {
            if (!_vegEnabled || _vegMeshes == null) return null;
            var root = new Node3D { Name = "VegWarmup" };
            int i = 0;
            var xf = cam.GlobalTransform;
            for (int s = 0; s < _vegMeshes.Length; s++)
                for (int v = 0; v < _vegMeshes[s].Length; v++)
                    for (int l = 0; l < _vegMeshes[s][v].Length; l++)
                    {
                        var mesh = _vegMeshes[s][v][l];
                        if (mesh == null) continue;
                        // Same draw path as the patches (instanced MultiMesh), one tiny instance each; casting shadows only
                        // where the patches do (OnVegPatch: the first LOD of the bushes, trees and big props): the shadow
                        // pipelines of the others (impostors, far LODs) were compiled for nothing (phase 2, v130)
                        int li = VegSpeciesList[s].Layer;
                        bool casts = l == 0 && (li == 1 || li == 2 || li == 7 && PropShadows);
                        float ox = (i % 8 - 3.5f) * 1.5f, oy = (i / 8 % 4 - 1.5f) * 1.2f;
                        var mm = new MultiMesh { TransformFormat = MultiMesh.TransformFormatEnum.Transform3D, UseCustomData = true, Mesh = mesh, InstanceCount = 1 };
                        mm.SetInstanceTransform(0, new Transform3D(Basis.Identity.Scaled(Vector3.One * 0.15f), xf.Origin - xf.Basis.Z * 6f + xf.Basis.X * ox + xf.Basis.Y * oy));
                        root.AddChild(new MultiMeshInstance3D { Multimesh = mm, CastShadow = casts ? GeometryInstance3D.ShadowCastingSetting.On : GeometryInstance3D.ShadowCastingSetting.Off });
                        i++;
                    }
            AddChild(root);
            return root;
        }

        private bool VegJobBlocked(VegJob vj) =>
            HydrologySystem.AnyPendingInRect(vj.X0, vj.Z0, vj.X0 + vj.Layer.PatchSize, vj.Z0 + vj.Layer.PatchSize);

        // ---- Settlement ground arriving (WorldManager.Places): the plants of the patches it covers are placed again ----
        private int _vegEpoch;
        private readonly List<(double x0, double z0, double x1, double z1, int epoch)> _vegRefreshed = new();

        private void RefreshVegetationArea(double minX, double minZ, double maxX, double maxZ, bool treesOnly = false)
        {
            if (!_vegEnabled || _vegLayers == null) return;
            _vegEpoch++;
            _vegRefreshed.Add((minX, minZ, maxX, maxZ, _vegEpoch));
            bool Over((int, long, long) key)
            {
                if (treesOnly && key.Item1 is not (2 or 4 or 5)) return false;
                double size = _vegLayers[key.Item1].PatchSize, x0 = key.Item2 * size, z0 = key.Item3 * size;
                return x0 < maxX && x0 + size > minX && z0 < maxZ && z0 + size > minZ;
            }
            var remove = new List<(int, long, long)>();
            foreach (var kv in _vegPatches) if (Over(kv.Key)) remove.Add(kv.Key);
            foreach (var k in remove) { _vegPatches[k].Root?.QueueFree(); _vegPatches.Remove(k); }
            var drop = new List<(int, long, long)>();
            foreach (var kv in _vegResultCache) if (Over(kv.Key)) drop.Add(kv.Key);
            foreach (var k in drop) { _vegCacheFloats -= _vegResultCache[k].Floats; _vegResultCache.Remove(k); }
            if (!treesOnly) RefreshNatureArea(minX, minZ, maxX, maxZ);
        }

        /// <summary>A result worked out before settlement ground arrived over its patch.</summary>
        private bool StaleVeg(VegJob job)
        {
            double size = job.Layer.PatchSize;
            foreach (var r in _vegRefreshed)
                if (r.epoch > job.Epoch && job.X0 < r.x1 && job.X0 + size > r.x0 && job.Z0 < r.z1 && job.Z0 + size > r.z0) return true;
            return false;
        }

        // ---- Memory cache of placement results (revisited areas reload without recomputation) ----
        private sealed class CachedVeg { public VegetationPlacement.Result Result; public long Stamp; public long Floats; }
        private readonly Dictionary<(int, long, long), CachedVeg> _vegResultCache = new();
        private long _vegCacheClock, _vegCacheFloats;
        private const long VegCacheMaxFloats = 6_000_000;   // ~24 MB

        private void CacheVegResult(VegJob job)
        {
            if (_vegResultCache.ContainsKey(job.Key) || job.Result == null) return;
            long floats = 0;
            foreach (var sp in job.Result.Instances) foreach (var l in sp) floats += l.Count;
            _vegResultCache[job.Key] = new CachedVeg { Result = job.Result, Stamp = ++_vegCacheClock, Floats = floats };
            _vegCacheFloats += floats;
            if (_vegCacheFloats <= VegCacheMaxFloats) return;
            // Evict the least recently used results not currently displayed.
            var order = new List<KeyValuePair<(int, long, long), CachedVeg>>(_vegResultCache);
            order.Sort((a, b) => a.Value.Stamp.CompareTo(b.Value.Stamp));
            foreach (var kv in order)
            {
                if (_vegCacheFloats <= VegCacheMaxFloats * 0.85) break;
                if (_vegPatches.ContainsKey(kv.Key)) continue;
                _vegCacheFloats -= kv.Value.Floats;
                _vegResultCache.Remove(kv.Key);
            }
        }

        private void OnVegPatch(VegJob job)
        {
            // (a patch asked for again since: its own job fills it)
            if (job.Patch != null && (!_vegPatches.TryGetValue(job.Key, out var mine) || mine != job.Patch)) return;
            if (job.Epoch < _vegEpoch && StaleVeg(job)) { _vegPatches.Remove(job.Key); return; }   // placed again
            CacheVegResult(job);
            if (!_vegPatches.TryGetValue(job.Key, out var patch)) return;
            patch.Ready = true;
            patch.Layer = job.Layer;
            // TD_PROPLOG=1: what each patch of natural props holds (the probes)
            if (job.Layer.Index >= VegetationPlacement.PropLayer && System.Environment.GetEnvironmentVariable("TD_PROPLOG") == "1")
            {
                var sb = new System.Text.StringBuilder();
                for (int s = 0; s < VegSpeciesList.Count; s++)
                {
                    int cnt = 0;
                    foreach (var l in job.Result.Instances[s]) cnt += l.Count / Stride;
                    if (cnt > 0) sb.Append($" {VegSpeciesList[s].Name} {cnt}");
                    // (the first of each, world x, z, y and scale: something to aim a probe at)
                    foreach (var l in job.Result.Instances[s])
                        if (l.Count >= Stride) { sb.Append($" [{job.X0 + l[0]:0.0},{job.Z0 - l[2]:0.0} y {l[1]:0.0} x{l[4]:0.00}]"); break; }
                }
                GD.Print($"[props] patch {job.Layer.Index} at {job.X0:0},{job.Z0:0}:{sb}");
            }
            if (job.Result.Count == 0) return;
            patch.Root = new Node3D { Position = VegPosition(patch) };
            _vegRoot.AddChild(patch.Root);
            var layer = job.Layer;
            for (int s = 0; s < VegSpeciesList.Count; s++)
                for (int v = 0; v < job.Result.Instances[s].Length; v++)
                {
                    var list = job.Result.Instances[s][v];
                    int count = list.Count / Stride;
                    if (count == 0) continue;
                    VegInstances += count;
                    var sps = VegSpeciesList[s];
                    var set = new VegSet { Inst = list.ToArray(), Lods = new MultiMesh[_vegMeshes[s][v].Length], Tilt = sps.Tilt, Stretch = sps.Stretch, Roll = sps.Roll, Spin = sps.Spin, S = s, V = v };
                    set.Nodes = new MultiMeshInstance3D[set.Lods.Length];
                    for (int l = 0; l < set.Lods.Length; l++)
                    {
                        var mm = new MultiMesh { TransformFormat = MultiMesh.TransformFormatEnum.Transform3D, UseCustomData = true, Mesh = _vegMeshes[s][v][l], InstanceCount = count, VisibleInstanceCount = 0 };
                        set.Lods[l] = mm;
                        var mmi = new MultiMeshInstance3D
                        {
                            Multimesh = mm,
                            CastShadow = l == 0 && (layer.Index == 1 || layer.Index == 2 || layer.Index == 7 && PropShadows) ? GeometryInstance3D.ShadowCastingSetting.On : GeometryInstance3D.ShadowCastingSetting.Off,
                        };
                        var (fi0, fi1, fo0, fo1) = LodBand(layer, l, set.Lods.Length);
                        mmi.SetInstanceShaderParameter("lod_fade", new Vector4(fi0, fi1, fo0, fo1));
                        if (_vegPartsHidden[VegPart(layer.Index, l, set.Lods.Length)]) mmi.Visible = false;
                        set.Nodes[l] = mmi;
                        patch.Root.AddChild(mmi);
                    }
                    patch.Sets.Add(set);
                }
            if (DevHideTrees && layer.Index is 1 or 2 or 4 or 5) patch.Root.Visible = false;
            if (PropsHidden && layer.Index >= VegetationPlacement.PropLayer) patch.Root.Visible = false;
            var (wx, wz) = CameraWorld();
            BinPatch(patch, wx, wz, Camera.GlobalPosition.Y);
        }

        private float[] _binBuf = new float[0];

        /// <summary>
        /// Per-plant LOD: each plant goes to the MultiMesh of its LOD band by its own distance to the camera
        /// (patch-wide switches put hundreds of full trees on screen). Re-binned when the camera has moved.
        /// </summary>
        private void BinPatch(VegPatch p, double wx, double wz, float camY)
        {
            p.BinX = wx; p.BinZ = wz;
            var layer = p.Layer;
            // Camera in patch-local Godot coordinates.
            float cx = (float)(wx - p.X0), cz = (float)-(wz - p.Z0);
            foreach (var set in p.Sets)
            {
                int count = set.Inst.Length / Stride;
                int lods = set.Lods.Length;
                if (_binBuf.Length < count * 16) _binBuf = new float[count * 16];
                for (int l = 0; l < lods; l++)
                {
                    var (lo, _, _, hi) = LodBand(layer, l, lods);
                    // Overlap bands: plants drawn by both LODs while cross-fading; widened by the re-bin step so a plant
                    // never leaves both bins between two re-bins (the shader fades by the true distance).
                    lo -= RebinStep; hi += lods > 1 ? RebinStep : 0f;
                    float lo2 = lo < 0 ? -1f : lo * lo, hi2 = hi * hi;
                    int n = 0;
                    for (int i = 0; i < count; i++)
                    {
                        int k = i * Stride;
                        float dx = set.Inst[k] - cx, dy = set.Inst[k + 1] - camY, dz = set.Inst[k + 2] - cz;
                        float d2 = dx * dx + dy * dy + dz * dz;
                        if (d2 < lo2 || d2 >= hi2) continue;
                        float rot = set.Inst[k + 3], sc = set.Inst[k + 4];
                        float c = MathF.Cos(rot) * sc, sn = MathF.Sin(rot) * sc;
                        int b = n * 16;
                        bool leans = set.Tilt > 0f && (set.Inst[k + 5] != 0f || set.Inst[k + 6] != 0f);
                        if ((leans || set.Stretch > 0f || set.Roll > 0f || set.Spin > 0f) && set.Basis9 != null && !float.IsNaN(set.Basis9[i * 9]))
                        {
                            // (worked out before: the v114 report, the vegetation's main-thread share 1.6 -> 2.5 ms when
                            // every prop's shape was worked out again at each re-binning)
                            int q9 = i * 9;
                            _binBuf[b + 0] = set.Basis9[q9]; _binBuf[b + 1] = set.Basis9[q9 + 1]; _binBuf[b + 2] = set.Basis9[q9 + 2]; _binBuf[b + 3] = set.Inst[k];
                            _binBuf[b + 4] = set.Basis9[q9 + 3]; _binBuf[b + 5] = set.Basis9[q9 + 4]; _binBuf[b + 6] = set.Basis9[q9 + 5]; _binBuf[b + 7] = set.Inst[k + 1];
                            _binBuf[b + 8] = set.Basis9[q9 + 6]; _binBuf[b + 9] = set.Basis9[q9 + 7]; _binBuf[b + 10] = set.Basis9[q9 + 8]; _binBuf[b + 11] = set.Inst[k + 2];
                        }
                        else if (leans || set.Stretch > 0f || set.Roll > 0f || set.Spin > 0f)
                        {
                            // (a prop leaning with the ground: its own shape (stretched, turned about its long axis), turned
                            // about its up, tipped a little at random, then that up tipped toward the slope's normal)
                            Basis bs = Basis.Identity;
                            if (leans)
                            {
                                var up = new Vector3(set.Inst[k + 5] * set.Tilt, 1f, set.Inst[k + 6] * set.Tilt).Normalized();
                                var axis = new Vector3(up.Z, 0f, -up.X);
                                float al = axis.Length();
                                if (al > 1e-5f) bs = new Basis(axis / al, MathF.Acos(Math.Clamp(up.Y, -1f, 1f)));
                            }
                            uint ih = InstHash(set.Inst[k], set.Inst[k + 2]);
                            if (set.Roll > 0f)
                            {
                                float ra = Rand01(ih, 4) * MathF.Tau;
                                bs *= new Basis(new Vector3(MathF.Cos(ra), 0f, MathF.Sin(ra)), set.Roll * (2f * Rand01(ih, 5) - 1f));
                            }
                            bs *= new Basis(Vector3.Up, rot);
                            if (set.Spin > 0f) bs *= new Basis(Vector3.Right, set.Spin * (2f * Rand01(ih, 6) - 1f));
                            var sv = new Vector3(sc, sc, sc);
                            if (set.Stretch > 0f)
                                sv = new Vector3(sc * (1f + set.Stretch * (2f * Rand01(ih, 1) - 1f)), sc * (1f + 0.8f * set.Stretch * (2f * Rand01(ih, 2) - 1f)), sc * (1f + set.Stretch * (2f * Rand01(ih, 3) - 1f)));
                            bs *= Basis.FromScale(sv);
                            if (set.Basis9 == null) { set.Basis9 = new float[count * 9]; Array.Fill(set.Basis9, float.NaN); }
                            int q9 = i * 9;
                            set.Basis9[q9] = bs.X.X; set.Basis9[q9 + 1] = bs.Y.X; set.Basis9[q9 + 2] = bs.Z.X;
                            set.Basis9[q9 + 3] = bs.X.Y; set.Basis9[q9 + 4] = bs.Y.Y; set.Basis9[q9 + 5] = bs.Z.Y;
                            set.Basis9[q9 + 6] = bs.X.Z; set.Basis9[q9 + 7] = bs.Y.Z; set.Basis9[q9 + 8] = bs.Z.Z;
                            _binBuf[b + 0] = bs.X.X; _binBuf[b + 1] = bs.Y.X; _binBuf[b + 2] = bs.Z.X; _binBuf[b + 3] = set.Inst[k];
                            _binBuf[b + 4] = bs.X.Y; _binBuf[b + 5] = bs.Y.Y; _binBuf[b + 6] = bs.Z.Y; _binBuf[b + 7] = set.Inst[k + 1];
                            _binBuf[b + 8] = bs.X.Z; _binBuf[b + 9] = bs.Y.Z; _binBuf[b + 10] = bs.Z.Z; _binBuf[b + 11] = set.Inst[k + 2];
                        }
                        else
                        {
                        _binBuf[b + 0] = c; _binBuf[b + 1] = 0; _binBuf[b + 2] = sn; _binBuf[b + 3] = set.Inst[k];
                        _binBuf[b + 4] = 0; _binBuf[b + 5] = sc; _binBuf[b + 6] = 0; _binBuf[b + 7] = set.Inst[k + 1];
                        _binBuf[b + 8] = -sn; _binBuf[b + 9] = 0; _binBuf[b + 10] = c; _binBuf[b + 11] = set.Inst[k + 2];
                        }
                        _binBuf[b + 12] = set.Inst[k + 5]; _binBuf[b + 13] = set.Inst[k + 6]; _binBuf[b + 14] = 0; _binBuf[b + 15] = 0;   // custom: ground normal
                        n++;
                    }
                    var mm = set.Lods[l];
                    if (n > 0)
                    {
                        // One reusable buffer per MultiMesh (re-binning allocated a new array each time).
                        set.Bufs ??= new float[set.Lods.Length][];
                        var data = set.Bufs[l] ??= new float[count * 16];
                        Array.Copy(_binBuf, data, n * 16);
                        mm.Buffer = data;
                    }
                    mm.VisibleInstanceCount = n;
                }
            }
        }

        /// <summary>A prop's own random numbers, from its place (the same at every re-bin).</summary>
        private static uint InstHash(float x, float z)
        {
            unchecked
            {
                uint h = (uint)BitConverter.SingleToInt32Bits(x) * 0x9E3779B1u ^ (uint)BitConverter.SingleToInt32Bits(z) * 0x85EBCA77u;
                h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15;
                return h;
            }
        }

        private static float Rand01(uint h, uint k)
        {
            unchecked
            {
                uint v = h ^ (k * 0x9E3779B9u);
                v ^= v >> 16; v *= 0x7feb352du; v ^= v >> 15; v *= 0x846ca68bu; v ^= v >> 16;
                return (v & 0xFFFFFF) / 16777216f;
            }
        }

        /// <summary>LOD l of a layer: fades in over [a, b], out over [c, d] (12 % overlap with the next LOD).</summary>
        private (float, float, float, float) LodBand(VegLayer layer, int l, int lods)
        {
            float s = RangeScale(layer);
            if (layer.Index == 3) { float e = layer.LodEnds[0] * s; return (45f * s, 58f * s, e * 0.85f, e); }   // far grass: dithered in / out
            if (layer.Index == 4) { float e = layer.LodEnds[0] * s, t = _vegLayers[2].LodEnds[2] * s; return (t * 0.78f, t, e * 0.88f, e); }   // same band as the impostor fade-out (22 %)   // far silhouettes: after the impostors
            if (layer.Index == 5) { float e = layer.LodEnds[0] * s, t = _vegLayers[4].LodEnds[0] * s; return (t * 0.88f, t, e * 0.85f, e); }
            if (lods == 1) { float g = layer.LodEnds[0] * s; return (-2f, -1f, g, g + 0.01f); }   // grass: shrinks in the shader instead
            float end = layer.LodEnds[Math.Min(l, layer.LodEnds.Length - 1)] * s;
            float prev = l == 0 ? -1f : layer.LodEnds[l - 1] * s;
            float fwPrev = prev * 0.22f, fw = end * 0.22f;   // wide dithered cross-fade: no visible switch line
            return l == 0 ? (-2f, -1f, end - fw, end) : (prev - fwPrev, prev, end - fw, end);
        }

        private const float RebinStep = 4f;

        private readonly List<(double, VegPatch)> _rebinList = new();

        private void RebinVegetation(double wx, double wz)
        {
            float camY = Camera.GlobalPosition.Y;
            // Nearest stale patches first (a fixed iteration order starved the later patches while moving:
            // they kept far LODs next to the camera). Their LOD bands are where the camera is.
            _rebinList.Clear();
            foreach (var p in _vegPatches.Values)
            {
                if (p.Root == null) continue;
                double dx = wx - p.BinX, dz = wz - p.BinZ;
                if (dx * dx + dz * dz < RebinStep * RebinStep) continue;
                double s = p.Layer.PatchSize;
                double ex = Math.Max(Math.Max(p.X0 - wx, wx - (p.X0 + s)), 0), ez = Math.Max(Math.Max(p.Z0 - wz, wz - (p.Z0 + s)), 0);
                _rebinList.Add((ex * ex + ez * ez, p));
            }
            if (_rebinList.Count == 0) return;
            _rebinList.Sort((a, b) => a.Item1.CompareTo(b.Item1));
            int budget = Math.Min(_rebinList.Count, 8);
            for (int i = 0; i < budget; i++) BinPatch(_rebinList[i].Item2, wx, wz, camY);
        }

        /// <summary>Debug: drawn instances and triangles per layer / LOD (before frustum culling).</summary>
        public string VegStats()
        {
            var sb = new System.Text.StringBuilder();
            var tris = new Dictionary<Mesh, long>();
            long Tris(Mesh m)
            {
                if (m == null) return 0;
                if (tris.TryGetValue(m, out var t)) return t;
                t = 0;
                for (int i = 0; i < m.GetSurfaceCount(); i++)
                {
                    var am = m as ArrayMesh;
                    int idx = am != null ? am.SurfaceGetArrayIndexLen(i) : 0;
                    t += (idx > 0 ? idx : (am?.SurfaceGetArrayLen(i) ?? 0)) / 3;
                }
                return tris[m] = t;
            }
            foreach (var layer in _vegLayers)
            {
                var inst = new long[4]; var tr = new long[4];
                foreach (var p in _vegPatches.Values)
                {
                    if (p.Layer != layer || p.Sets == null) continue;
                    foreach (var set in p.Sets)
                        for (int l = 0; l < set.Lods.Length; l++)
                        {
                            int n = set.Lods[l].VisibleInstanceCount;
                            inst[l] += n; tr[l] += n * Tris(set.Lods[l].Mesh);
                        }
                }
                sb.Append($" L{layer.Index}:");
                for (int l = 0; l < 4; l++) if (inst[l] > 0) sb.Append($" lod{l} {inst[l]} inst/{tr[l] / 1000}k");
            }
            return sb.ToString();
        }

        /// <summary>Vegetation patches near a point not generated yet (the loading screen waits for them).</summary>
        public int VegPendingNear(double x, double z, double radius)
        {
            if (!_vegEnabled) return 0;
            int n = 0;
            foreach (var p in _vegPatches.Values)
            {
                if (p.Ready) continue;
                if (p.Layer != null && p.Layer.Index > 2) continue;   // far grass / silhouettes: not worth waiting for
                double s = p.Layer?.PatchSize ?? 64;
                double dx = Math.Max(Math.Max(p.X0 - x, x - (p.X0 + s)), 0), dz = Math.Max(Math.Max(p.Z0 - z, z - (p.Z0 + s)), 0);
                if (dx * dx + dz * dz < radius * radius) n++;
            }
            return n;
        }

        private void RepositionVegetation()
        {
            foreach (var p in _vegPatches.Values) if (p.Root != null) p.Root.Position = VegPosition(p);
        }

        /// <summary>Rebuilds the vegetation around the camera (after settlement ground changed).</summary>
        public void RefreshVegetation() => ClearVegetation();

        private void ClearVegetation()
        {
            foreach (var p in _vegPatches.Values) p.Root?.QueueFree();
            _vegPatches.Clear();
            _vegResultCache.Clear();
            _vegCacheFloats = 0;
            ClearNature();   // (the mega pack's, WorldManager.RichNature)
        }

        private void SetVegetationQuality(float detail)
        {
            _vegGrass = detail > 0f;
            _vegRangeScale = detail <= 0f ? 0.6f : detail < 1f ? 1f : 1.3f;
            ClearVegetation();
            SetTerrainParam("canopy_start", CanopyStart());
        }

        /// <summary>Where the trees' impostors end (m, 900; TD_IMPOSTOR_END to move it, to set the ground's crowns against the
        /// impostors on the same view): the ground draws the trees from there on (trial « canopée », canopy_start), over the
        /// impostors' fade (their last 22 %). Without plants, from 200 m.</summary>
        private static readonly float ImpostorEnd = float.TryParse(System.Environment.GetEnvironmentVariable("TD_IMPOSTOR_END"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float ie) ? ie : 900f;
        /// <summary>The trees' leaf materials (v151): their shader follows the forest trial's mode (SetCanopy).</summary>
        private readonly List<(ShaderMaterial m, string species)> _treeLeaves = new();
        /// <summary>A tree leaf material in a forest mode (v151): in the trial's modes, without the sun's shadow as their
        /// impostors (foliage_trees.gdshader: the leaf cards shadowed one another and themselves, the mobile renderer then not
        /// running their light() for the sun, so the near trees lit by the blue sky alone, dark teal or black where their
        /// impostors are light green; TD_TREE_SHADOWS=1 keeps the shadow).</summary>
        private void TreeLeafMode(ShaderMaterial m, int mode, string species)
        {
            _foliageShader ??= GD.Load<Shader>("res://addons/terraforge/game/shaders/foliage.gdshader");
            _foliageTreesShader ??= GD.Load<Shader>("res://addons/terraforge/game/shaders/foliage_trees.gdshader");
            var want = mode > 0 && System.Environment.GetEnvironmentVariable("TD_TREE_SHADOWS") != "1" ? _foliageTreesShader : _foliageShader;
            if (m.Shader == want) return;
            // (the same uniforms in both: their values carried over)
            var keep = new Dictionary<string, Variant>();
            foreach (var name in new[] { "albedo_tex", "plant_height", "wind_strength", "tint" }) keep[name] = m.GetShaderParameter(name);
            m.Shader = want;
            foreach (var kv in keep) if (kv.Value.VariantType != Variant.Type.Nil) m.SetShaderParameter(kv.Key, kv.Value);
            if (want == _foliageTreesShader)
            {
                // (v152) the leaves' real hue, and the crown the impostors draw: its centre's height (TREE_MID over the
                // leaves' plant_height of 12 m) and its radius (TREE_AREA as a disc), terrain_common.gdshaderinc
                m.SetShaderParameter("leaf_hue", LeafHue(species));
                m.SetShaderParameter("hue_mix", LeafHueMix(species));
                m.SetShaderParameter("crown_centre", species == "pine" ? 0.625f : species == "palm" ? 0.95f : species == "bush" ? 0.5f : 0.39f);
                m.SetShaderParameter("crown_radius", species == "pine" ? 2.57f : species == "palm" ? 3.05f : species == "bush" ? 0.9f : 3.3f);
            }
        }
        /// <summary>(v152, the forest trial's modes) The leaves' hue, measured on real tropical canopies seen from above (Sentinel-2,
        /// 18 windows of interior forest on 9 islands: red / green 0.50, blue / green 0.55; the coconut palms' fronds yellower), as
        /// a factor of luminance 1 (tree_look.gdshaderinc, LEAF_HUE and PALM_HUE), and how far each species' leaves take it: the
        /// maples' photo was almost without blue (red / green 0.96, blue / green 0.08), the pines' close to it already.</summary>
        public static Vector3 LeafHue(string species) => species.Contains("palm") ? new Vector3(0.705f, 1.137f, 0.512f) : new Vector3(0.583f, 1.166f, 0.583f);
        public static float LeafHueMix(string species) => species.Contains("pine") ? 0.5f : species.Contains("acer") ? 0.9f : species.Contains("palm") ? 0.75f
            : species.Contains("bush") ? 0.7f : 0f;
        /// <summary>The impostors' and far silhouettes' materials of the pines and maples (v151), their tint by the forest mode.</summary>
        private static readonly List<(ShaderMaterial m, string species)> _farTreeMats = new();
        /// <summary>Their tint (v148: 0.8, 0.82, 0.72 for both; sRGB, the shader's source_color). In the trial's modes, set against
        /// the near trees drawn without the sun's shadow, the same trees seen either way (TD_IMPOSTOR_START=12, noon, three views,
        /// 41 trees): in linear light the pines' impostors were redder (x1.28) and bluer by half (x0.55), the maples' darker by
        /// half (x0.48, 0.57, 0.35); these the old tints over those ratios, back in sRGB.</summary>
        public static Color FarTreeTint(bool pine, int mode) => mode == 0 ? new Color(0.8f, 0.82f, 0.72f)
            : pine ? new Color(0.716f, 0.78f, 0.939f) : new Color(1.106f, 1.051f, 1.145f);
        private static void RegisterFarTree(ShaderMaterial m, string species, int mode)
        {
            bool pine = species.Contains("pine"), acer = species.Contains("acer"), palm = species.Contains("palm");
            if (!pine && !acer && !palm) return;
            _farTreeMats.Add((m, species));
            FarTreeMode(m, species, mode);
        }
        /// <summary>An impostor's or far silhouette's material in a forest mode: its tint (pines and maples, v151) and (v152) the
        /// trees' look in the trial's modes (tree_look: the leaves' real hue, each tree's and each stand's shade, the hill's shade).</summary>
        private static void FarTreeMode(ShaderMaterial m, string species, int mode)
        {
            bool pine = species.Contains("pine"), acer = species.Contains("acer");
            if (pine || acer) m.SetShaderParameter("tint", FarTreeTint(pine, mode));
            m.SetShaderParameter("tree_look", mode > 0);
            m.SetShaderParameter("leaf_hue", LeafHue(species));
            m.SetShaderParameter("hue_mix", mode > 0 ? LeafHueMix(species) : 0f);
            // (the near trees darker inside since v152: the impostors 1.38 times as light on the same trees, noon, 3 views,
            // 300 trees; the ground's crowns as these)
            m.SetShaderParameter("look_gain", mode > 0 ? 0.72f : 1f);
        }
        private Shader _foliageShader, _foliageTreesShader;
        /// <summary>Where the trees' impostors take over from their 3D levels (m, 88; TD_IMPOSTOR_START to move it, the 3D levels'
        /// ends with it: the same trees drawn either way on one view, to set the impostors' colour against the trees', v151).</summary>
        private static readonly float ImpostorStart = float.TryParse(System.Environment.GetEnvironmentVariable("TD_IMPOSTOR_START"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float ist) ? ist : 88f;
        private float CanopyStart() => _vegEnabled && _vegLayers != null ? _vegLayers[2].LodEnds[^1] * RangeScale(_vegLayers[2]) : 200f;

        /// <summary>(v152, the forest trial's modes; docs/essais/forets.md section 9) The trees' levels of detail by their size on
        /// the screen, not in metres (as Bruneton and Neyret 2012, and the planet engine of the video the player sent): when the
        /// phone lowers the 3D resolution (GraphicsQuality's dynamic resolution, 50 % to the preset's scale), the trees' distances
        /// shrink as much, a tree then the same number of pixels at each switch (88 m and 900 m at the preset's scale: a crown of
        /// 6 m is 2.75 pixels across at 900 m in Medium, 75 %); fewer trees drawn when the phone is short of time, the ground's
        /// crowns from nearer. Steps of 5 %. TD_TREE_RES=0.67 to try it in the probes (75 % to 50 %).</summary>
        private float _treeResScale = 1f;
        private Vector4 _climateRectSent;
        private static readonly float TreeResOverride = float.TryParse(System.Environment.GetEnvironmentVariable("TD_TREE_RES"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float trv) ? trv : -1f;
        private float TreeResScale()
        {
            if (CanopyMode == 0) return 1f;
            if (TreeResOverride > 0f) return TreeResOverride;
            var q = GraphicsQuality.Instance;
            var vp = GetViewport();
            if (q == null || vp == null || q.MaxScale <= 0f) return 1f;
            float f = Math.Clamp(vp.Scaling3DScale / q.MaxScale, 0.5f, 1f);
            return MathF.Round(f * 20f) / 20f;
        }
        private float RangeScale(VegLayer layer) => layer.Index is 2 or 4 or 5 ? _vegRangeScale * _treeResScale : _vegRangeScale;
    }
}
