using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Threading;
using Godot;
using TerraForge.Logic;
using TerraForge.Player;
using Mathf = Godot.Mathf;

namespace TerraForge.World
{
    /// <summary>
    /// World orchestration: generation jobs on low-priority worker threads, quadtree terrain,
    /// hexagon patches around the camera, water depth map, floating origin and world presets.
    ///
    /// Scale presets (the Unity generator is evaluated in its original units and scaled):
    ///  - Tahiti (default): x90 horizontally, x28 vertically (altitude curve) -> mega islands ~40 km wide, ~1-3 km peaks,
    ///    small islands 2-3 km: the proportions of the Society Islands.
    ///  - X3: islands up to ~1.4 km.  - Unity: original size.
    /// Generation happens in the Unity orientation; conversion to Godot is (x, y, z) -> (x, y, -z),
    /// relative to a floating origin that keeps the camera near (0, 0) for float precision.
    /// </summary>
    public partial class WorldManager : Node3D
    {
        public enum WorldPreset { UnityScene, Archipelago, Custom }
        public enum ScalePreset { Unity, X3, Tahiti }

        public static WorldManager Instance { get; private set; }

        [ExportGroup("World")]
        [Export] public WorldPreset Preset = WorldPreset.Archipelago;
        [Export] public ScalePreset WorldScale = ScalePreset.Tahiti;
        [Export] public WorldParams Params;
        [Export] public Vector2 Seed = new(12345, 67890);
        [Export] public bool StartNearIsland = true;

        [ExportGroup("References")]
        [Export] public Camera3D Camera;
        [Export] public DirectionalLight3D Sun;
        [Export] public MeshInstance3D WaterGrid;
        [Export] public MeshInstance3D WaterRing;
        [Export] public MeshInstance3D OceanFloor;
        [Export] public WorldEnvironment Environment;

        [ExportGroup("Performance")]
        [Export] public int WorkerThreads = 0; // 0 = auto
        [Export] public int MeshBuildsPerFrame = 8;
        [Export] public float SplitFactor = 1.6f;
        [Export] public float VisibleDistance = 35000f;
        public float HexNearDistance = 55f;
        public float HexDrawDistance = 130f;
        [Export] public float WaterGridSpacing = 2.0f;
        [Export] public int WaterGridCells = 192;

        public Mesh HexPrismMesh { get; private set; }
        public Mesh HexTopMesh { get; private set; }
        public ShaderMaterial TerrainMaterial { get; private set; }
        /// <summary>The live terrain material's variant with the cut where the ground is dug (v129), for the tiles holding a
        /// hole only (TerrainQuadtree.HasHole).</summary>
        public ShaderMaterial TerrainHolesMaterial { get; private set; }
        public TerrainBaker Baker { get; private set; }

        /// <summary>Turns the baked colour maps on / off (benchmark comparison).</summary>
        public void SetBaking(bool on)
        {
            if (Baker == null) return;
            Baker.SetEnabled(on);
            if (on) _quadtree?.RequestBakes();
        }

        /// <summary>Trial « canopée » (docs/essais/forets.md): beyond where the trees' impostors end, the ground's shader draws
        /// those same trees crown by crown, lit by the sun (1; v150: the planted trees one for one, VegetationPlacement.
        /// TreeHash), in place of the painted canopy of v148 (0); the same with the forest trees twice as many (2, « forêt
        /// dense »: planted and painted alike). TD_GEN=canopee (canopee,dense), or the HUD's « Forêt » button.
        /// (v149's third mode, the ground raised under the stands, dropped: the player does not want the relief changed.)
        /// (v151) 3, « forêts réelles »: the dense forest laid out as on the real islands (VegetationPlacement.ForestReal:
        /// one great forest round the middle slopes, clearings, the coast more open, the high mountain bare), TD_GEN=canopee,reelle.</summary>
        public int CanopyMode { get; private set; } = !GenExperiments.Flags.Contains("canopee") ? 0
            : GenExperiments.Flags.Contains("reelle") ? 3 : GenExperiments.Flags.Contains("dense") ? 2 : 1;
        /// <summary>(calibration of the trial, terraforge probe) TD_CANOPY_CAL=2: the crowns' average at any distance; 3: the crowns
        /// one by one at any distance; to compare the two on the same view.</summary>
        private static readonly float CanopyCal = float.TryParse(System.Environment.GetEnvironmentVariable("TD_CANOPY_CAL"),
            System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out float cc) ? cc : 0f;
        private float CanopyShaderMode(int mode) => mode > 0 && CanopyCal > 0f ? CanopyCal : mode > 0 ? 1f : 0f;
        private static float TreeDensityFor(int mode) => mode > 1 ? 2f : 1f;
        /// <summary>The mode's name (the HUD's « Forêt » button, the perf report).</summary>
        public static string ForestLabel(int m) => m == 0 ? "peinte (v148)" : m == 1 ? "houppiers" : m == 2 ? "houppiers, dense" : "forêts réelles";
        public void SetCanopy(int mode)
        {
            float dens = TreeDensityFor(mode);
            bool real = mode == 3;
            CanopyMode = mode;
            // (drawn live, also over the baked tiles: nothing to re-bake)
            SetTerrainParam("canopy_mode", CanopyShaderMode(mode));
            SetTerrainParam("tree_density", dens);
            SetTerrainParam("forest_real", real ? 1f : 0f);
            foreach (var (m, sp) in _treeLeaves) TreeLeafMode(m, mode, sp);
            foreach (var (m, sp) in _farTreeMats) FarTreeMode(m, sp, mode);
            _canopySunShown = Vector3.Zero;
            // the trees planted again at the new density or layout (all the plants round the camera: a second or two)
            if (dens != VegetationPlacement.TreeDensity || real != VegetationPlacement.RealForests || (mode > 0) != VegetationPlacement.Stands)
            {
                VegetationPlacement.TreeDensity = dens;
                VegetationPlacement.RealForests = real;
                VegetationPlacement.Stands = mode > 0;
                ForestClimate.On = mode > 0;
                WorldEngine.Settings();
                RefreshVegetationArea(double.MinValue, double.MinValue, double.MaxValue, double.MaxValue);
            }
        }

        /// <summary>(trial « canopée ») The sun's direction for the ground's crowns (canopy_sun: a slope turned from it keeps
        /// its trees in its shade), when it has moved; on the live and baked ground materials only (not the bakes').</summary>
        private Vector3 _canopySunShown;
        private void SetCanopySun(Vector3 toward)
        {
            if (CanopyMode == 0 || toward.DistanceSquaredTo(_canopySunShown) < 1e-6f) return;
            _canopySunShown = toward;
            TerrainMaterial?.SetShaderParameter("canopy_sun", toward);
            TerrainHolesMaterial?.SetShaderParameter("canopy_sun", toward);
            Baker?.BakedMaterial?.SetShaderParameter("canopy_sun", toward);
            Baker?.BakedHolesMaterial?.SetShaderParameter("canopy_sun", toward);
        }

        /// <summary>Sets a terrain material parameter on the live and the baked materials.</summary>
        public void SetTerrainParam(string name, Variant value)
        {
            TerrainMaterial?.SetShaderParameter(name, value);
            TerrainHolesMaterial?.SetShaderParameter(name, value);
            Baker?.SetParam(name, value);
        }
        public ShaderMaterial HexGrassMaterial { get; private set; }
        public ShaderMaterial HexSandMaterial { get; private set; }
        public ImageTexture LatticeNoise { get; private set; }
        public ShaderMaterial FreshwaterMaterial { get; private set; }
        public ShaderMaterial MistMaterial { get; private set; }
        private Texture2D _waveTexture, _foamTexture;

        public bool InitialLoadDone { get; private set; }
        private ulong _loadedAt;   // when (ms)

        // What goes to the graphics card in one frame, at most (Native.Meshes): it fits in one of the carriers below.
        private const int UploadShare = 3 << 20;

        /// <summary>
        /// Godot sends meshes and textures to the graphics card by carriers (RenderingDevice._acquire_transfer_worker): a buffer as large
        /// as the largest thing it has taken, sent off with the frame. It makes another carrier only when two threads send at once; the main
        /// thread, alone, waits for the one it has to be back, the card having finished what it is drawing (180 ms seen here for a texture
        /// of a few pixels, a place being installed). Four of them made while the game loads, by four threads sending 4 MB together: there is
        /// always one at hand, with room for a frame's share (TD_UPLOAD_MB=0: as before).
        /// </summary>
        private static void RoomForUploads()
        {
            const int carriers = 4;
            int mb = int.TryParse(System.Environment.GetEnvironmentVariable("TD_UPLOAD_MB"), out int v) ? v : 4;
            var rd = RenderingServer.GetRenderingDevice();
            if (mb <= 0 || rd == null) return;
            var data = new byte[mb << 20];
            var rids = new Rid[carriers];
            using var together = new Barrier(carriers);
            var threads = new Thread[carriers];
            for (int k = 0; k < carriers; k++)
            {
                int n = k;
                threads[k] = new Thread(() => { together.SignalAndWait(); rids[n] = rd.VertexBufferCreate((uint)data.Length, data); });
                threads[k].Start();
            }
            foreach (var t in threads) t.Join();
            foreach (var r in rids) if (r.IsValid) rd.FreeRid(r);
        }
        public string DebugLoad { get; private set; } = "";
        public bool ShowLoadingScreen = true;
        public static long StatSampleTicks, StatMeshTicks, StatNodes, StatRefreshed, StatMissing, StatCacheHits;
        public static string Stats => $"nodes {StatNodes} (refreshed {StatRefreshed}, built without hydro {StatMissing}), sampling {StatSampleTicks * 1000.0 / System.Diagnostics.Stopwatch.Frequency / 1000:0.0}s cpu, mesh {StatMeshTicks * 1000.0 / System.Diagnostics.Stopwatch.Frequency / 1000:0.0}s cpu";
        public float InitialLoadProgress { get; private set; }
        public int ChunksLoaded => _quadtree?.NodesShown ?? 0;
        public int ChunksPending => _pending.Count + _running;
        /// <summary>Workers busy on a job right now (the performance report's freezes, v147).</summary>
        public static int BusyWorkers => _busyWorkers;
        private static int _busyWorkers;
        /// <summary>In game on a phone, the background jobs at once (0: no limit). The v146 report: 2 fast cores and 6
        /// slow ones, 6 workers busy while flying, and the frames stretched to 75-125 ms outside our measures (the main and
        /// render threads short of a fast core), none once the terrain was done; the loading keeps all the workers.</summary>
        private int _phoneJobs;
        public string SeedLabel => $"{(int)Seed.X}-{(int)Seed.Y}";
        public string ScaleLabel => WorldScale switch { ScalePreset.Tahiti => "Tahiti", ScalePreset.X3 => "x3", _ => "Unity" };

        /// <summary>Floating origin (world Unity coordinates of the Godot origin).</summary>
        public double OriginX { get; private set; }
        public double OriginZ { get; private set; }

        // The camera kept within 3 km of Godot's origin: floats keep a quarter of a millimetre there. At up to 49 km (a
        // step of 65536 m) they kept 2 to 4 mm, and 30 km out (the start island's port) the whole view shook by half a
        // pixel as the camera moved, the shadows' edges crawling over the ground, the player's v95 remark (measured
        // with PROBE_SWEEP). The shaders' patterns (periods dividing 65536 m) carry on across a shift of any size: the
        // origin modulo 65536 m goes to them (the global uniform origin_offset, ShaderBase).
        private const double OriginStep = 4096.0;
        // (three quarters of a step: after a shift the camera is well inside the new threshold. At half a step it sat
        // right on it, and flying along that line shifted the origin back and forth, v76.)
        private const double OriginThreshold = 3072.0;
        private const double PatternPeriod = 65536.0;

        /// <summary>The world (Unity) position of the shaders' frame origin: their positions are origin-relative plus
        /// origin_offset, the floating origin modulo 65536 m (within +-32768 m), so world = shader position + this (a
        /// multiple of 65536 m: exact in a float).</summary>
        public double ShaderBaseX { get; private set; }
        public double ShaderBaseZ { get; private set; }

        private float _hScale, _vScale, _leaf, _nodeScale = 1f;
        private TerrainQuadtree _quadtree;
        internal TerrainQuadtree Quadtree => _quadtree;   // dev probes
        private Node3D _terrainRoot;
        private TerrainHeightField _heightField;
        private ShaderMaterial _waterMaterial;
        private bool _heightFieldJobRunning;
        private int _generation;
        private double _hexTimer;

        // ------------------------------------------------------------------ jobs
        private abstract class Job
        {
            public int Generation;
            public bool Failed;             // Run threw: the result must not be applied
            public Func<float> Priority;   // lower = sooner, evaluated at dispatch time
            public abstract void Run();     // worker thread
            public abstract void Complete(WorldManager w); // main thread
            public virtual void OnFailed(WorldManager w) { }
        }

        /// <summary>Dev: TD_SLOW_NODES=ms waits that long before keeping each terrain node built (a slow phone: the « Relief »
        /// button pressed meanwhile, see dev/HydroProbe PROBE_TOGGLES).</summary>
        private static readonly int SlowNodesMs = int.TryParse(System.Environment.GetEnvironmentVariable("TD_SLOW_NODES"), out int sn) ? sn : 0;

        /// <summary>Dev (the probe « mesh »): the nodes keep their samples once their mesh is made.</summary>
        public static bool WholeNodes;

        /// <summary>Terrain nodes built for a world made again meanwhile: not kept on the disk.</summary>
        public static long StatStaleNodes;

        private sealed class NodeJob : Job
        {
            public TerrainQuadtree.QNode Node;
            public int N;
            public TerrainNodeData Data;
            public MeshArrays Arrays;
            public Vector3[] OccVertices;
            public int[] OccIndices;
            public override void Run()
            {
                int occluder = !TerrainQuadtree.ReliefOccluders ? 0 : Node.Size > 256.0 ? 4 : 2;
                var r = WorldEngine.Node(Node.Cx, Node.Cz, Node.Size, N, occluder, SlowNodesMs, WholeNodes);
                Data = r.Data;
                Arrays = r.Arrays;
                OccVertices = r.OccVertices; OccIndices = r.OccIndices;
                if (r.Cached) Interlocked.Increment(ref StatCacheHits);
                if (r.Stale)
                {
                    Interlocked.Increment(ref StatStaleNodes);
                    if (HydrologySystem.Diag) GD.Print($"[diag] node {Node.Cx:0},{Node.Cz:0} size {Node.Size:0} built for a world made again meanwhile, not kept: the world is now {TerrainSampler.Epoch}");
                }
                Interlocked.Add(ref StatSampleTicks, (long)(r.SampleMs / 1000.0 * System.Diagnostics.Stopwatch.Frequency));
                Interlocked.Add(ref StatMeshTicks, (long)(r.MeshMs / 1000.0 * System.Diagnostics.Stopwatch.Frequency));
                Interlocked.Increment(ref StatNodes);
                if (Node.Refreshing) Interlocked.Increment(ref StatRefreshed);
                if (Data.MissingHydro) Interlocked.Increment(ref StatMissing);
            }
            public override void Complete(WorldManager w) => w._quadtree.OnGenerated(Node, Data, Arrays, OccVertices, OccIndices, Generation);
            public override void OnFailed(WorldManager w) { Node.Requested = false; Node.Refreshing = false; }   // requested again by the next update
        }

        private sealed class HeightFieldJob : Job
        {
            public double MinX, MinZ, Cell;
            public float[] Heights;
            public override void Run() => Heights = WorldEngine.Depths(MinX, MinZ, TerrainHeightField.Resolution, Cell);
            public override void OnFailed(WorldManager w) => w._heightFieldJobRunning = false;
            public override void Complete(WorldManager w)
            {
                w._heightFieldJobRunning = false;
                if (Generation == w._generation) w._heightField.Apply(MinX, MinZ, Heights);
            }
        }

        /// <summary>River / lake / waterfall meshes of one island (worker thread).</summary>
        private sealed class HydroMeshJob : Job
        {
            public IslandHydrology Hydro;
            public double Ax, Az;
            public HydroMesh.Result Result;
            public override void Run() => Result = WorldEngine.Water(Hydro, Ax, Az);
            public override void Complete(WorldManager w) => w.OnHydroMeshes(this);
        }

        private sealed class HydroVisual
        {
            public double Ax, Az;
            public double MinX, MinZ, MaxX, MaxZ;
            public long Key;
            public Node3D Root;
            public readonly List<(HydroMesh.Tile t, Node3D node)> Tiles = new();
        }
        private double _hydroVisTimer;
        private const float RiverNearRange = 5500f;
        private readonly Dictionary<(int, int), HydroVisual> _hydroVisuals = new();
        private Node3D _hydroRoot;
        private bool _heightFieldDirty;
        private double _lastCamX, _lastCamZ, _camVelX, _camVelZ;
        private bool _groundTextures;
        private double _loadTime;

        private BlockingCollection<Job> _jobs;
        private readonly ConcurrentQueue<Job> _done = new();
        private readonly List<Job> _pending = new();
        private Thread[] _workers;
        private int _running;

        // ================================================================== lifecycle

        public override void _Ready()
        {
            Instance = this;
            Params ??= new WorldParams();
            if (System.Environment.GetEnvironmentVariable("TD_NO_HYDRO_CACHE") != "1")
            {
                HydroCache.Dir = ProjectSettings.GlobalizePath("user://hydro_cache");
                NodeCache.Dir = ProjectSettings.GlobalizePath("user://node_cache");
                SkeletonRelief.CacheDir = ProjectSettings.GlobalizePath("user://relief_cache");
            }
            // Trial "squelette" (the « Relief » button): the Île Mère's relief made like the real islands'; the worlds made
            // ahead ship with the game (res://addons/terraforge/game/data/relief, terraforge relief), the others are made at their first visit.
            // (the rugged coast is no longer one of the reliefs offered, v137: a phone left on it comes back to the plain one;
            // nor the trial "spectaculaire", v140, the player's « nimp »; since v142 the relief picker offers the game's
            // relief, its three « pistes », « jeu + réel » and the real islands', phase3.md 2.26: the one chosen last)
            SelectRelief();
            SkeletonRelief.ReadBundled = name =>
            {
                string path = "res://addons/terraforge/game/data/relief/" + name;
                return FileAccess.FileExists(path) ? FileAccess.GetFileAsBytes(path) : null;
            };
            (_hScale, _vScale, _leaf) = WorldScale switch
            {
                ScalePreset.Tahiti => (90f, 28f, 64f),
                ScalePreset.X3 => (3f, 3f, 64f),
                _ => (1f, 1f, 32f),
            };
            VisibleDistance *= VisibleFactor;
            ApplyPreset();
            Native.Wanted = UseRust;
            Native.Load();   // (the Rust engine, if it is there: before the world is set, which it is told of)
            // Godot's dummy renderer cannot create RIDs concurrently. In headless mode
            // Rust returns the same arrays and the main thread builds the ArrayMesh.
            Native.Meshes(DisplayServer.GetName() != "headless");
            RoomForUploads();
            IslandSystem.UpdateSystemParams(Params, new WorldSeed(Seed.X, Seed.Y));
            TerrainSampler.Configure(_hScale, _vScale);

            LatticeNoise = NoiseTextures.CreateLatticeNoise();
            CreateMaterials();

            _terrainRoot = new Node3D { Name = "Terrain" };
            _hydroRoot = new Node3D { Name = "FreshWater" };
            AddChild(_terrainRoot);
            AddChild(_hydroRoot);

            double rootSize = _leaf;
            while (rootSize < VisibleDistance * 0.9) rootSize *= 2;
            // (Tested: 64 x 64 nodes with a smaller split distance cut terrain draw calls 124 -> 51 but
            // raised triangles 285k -> 443k for the same detail; 32 x 32 kept, triangles cost more on mobile.)
            _nodeScale = 1f;
            _quadtree = new TerrainQuadtree(_terrainRoot, TerrainMaterial, _leaf, rootSize, RequestNode)
            {
                GridN = 32,
                SplitFactor = SplitFactor * _nodeScale,
                VisibleDistance = VisibleDistance,
                HolesMaterial = TerrainHolesMaterial,
            };
            // Baked colour maps (Low / Medium, Vulkan renderers): see TerrainBaker.
            if (TerrainBaker.Supported)
            {
                Baker = new TerrainBaker { Name = "TerrainBaker", CameraWorld = CameraWorld };
                AddChild(Baker);
                Baker.Init(TerrainMaterial, TerrainMaterial, TerrainHolesMaterial);
                _quadtree.Baker = Baker;
            }

            _heightField = new TerrainHeightField(TerrainSampler.FloorDepth, Mathf.Clamp(_hScale * 0.06f, 1f, 6f));
            if (Environment?.Environment?.Sky?.SkyMaterial is ShaderMaterial skyMat)
                skyMat.SetShaderParameter("cloud_noise", LatticeNoise);
            SetupSun();
            SetupWater();
            SetupVegetation();
            WorldEngine.Settings();
            WorldEngine.Species(VegSpeciesList);
            SetupOcclusion();
            ConfigureEnvironment();
            StartWorkers();
            if (StartNearIsland) PlaceCameraNearIsland();
        }

        public override void _ExitTree()
        {
            // No Godot object may be created by a v162 worker after teardown.
            Native.Meshes(false);
            _jobs?.CompleteAdding();
            if (_workers != null)
                foreach (var worker in _workers) worker.Join();
            SpinWait.SpinUntil(() => Volatile.Read(ref _natJobs) == 0);
            HydrologySystem.Shutdown();
            ForestClimate.WaitForShutdown();
            SkeletonRelief.WaitForShutdown();
            Native.Stop();
            if (Instance == this) Instance = null;
        }

        private void ApplyPreset()
        {
            switch (Preset)
            {
                case WorldPreset.UnityScene:
                    Params.oceanRatio = 0f; Params.sandbankRatio = 0f; Params.islandDensity = 0.3f;
                    Params.smallIslandRatio = 0f; Params.mediumIslandRatio = 0f;
                    Params.largeIslandRatio = 0f; Params.megaIslandRatio = 1f;
                    break;
                case WorldPreset.Archipelago:
                    Params.oceanRatio = 0.55f; Params.sandbankRatio = 0.22f; Params.islandDensity = 0.45f;
                    Params.smallIslandRatio = 0.10f; Params.mediumIslandRatio = 0.20f;
                    Params.largeIslandRatio = 0.30f; Params.megaIslandRatio = 0.40f;
                    break;
            }
        }

        private void CreateMaterials()
        {
            TerrainMaterial = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/terrain.gdshader") };
            TerrainMaterial.SetShaderParameter("lattice_noise", LatticeNoise);
            TerrainMaterial.SetShaderParameter("detail_texture", NoiseTextures.CreateDetailTexture());
            TerrainMaterial.SetShaderParameter("lattice_size", (float)NoiseTextures.LatticeSize);
            TerrainMaterial.SetShaderParameter("h_scale", _hScale);
            TerrainMaterial.SetShaderParameter("v_scale", _vScale);
            TerrainMaterial.SetShaderParameter("coast_scale", TerrainSampler.CoastScale);
            TerrainMaterial.SetShaderParameter("ocean_depth", -TerrainSampler.FloorDepth);
            TerrainMaterial.SetShaderParameter("beach_grass_blend", Params.beachGrassBlend);
            TerrainMaterial.SetShaderParameter("canopy_mode", CanopyShaderMode(CanopyMode));   // (trial « canopée »)
            VegetationPlacement.TreeDensity = TreeDensityFor(CanopyMode);
            TerrainMaterial.SetShaderParameter("tree_density", VegetationPlacement.TreeDensity);
            VegetationPlacement.RealForests = CanopyMode == 3;   // (trial « forêts réelles », v151)
            VegetationPlacement.Stands = CanopyMode > 0;          // (the trial's modes: stands of one species, v152)
            ForestClimate.On = CanopyMode > 0;                     // (and the climate, v152)
            TerrainMaterial.SetShaderParameter("forest_real", VegetationPlacement.RealForests ? 1f : 0f);
            TerrainMaterial.SetShaderParameter("canopy_start", CanopyStart());
            _waveTexture = NoiseTextures.CreateWaveTexture();
            _foamTexture = NoiseTextures.CreateFoamTexture();
            // Rivers / lakes are drawn after the sea (transparent sorting along the view axis made the sea
            // cover nearby rivers depending on where the camera looked).
            FreshwaterMaterial = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/freshwater.gdshader"), RenderPriority = 1 };
            FreshwaterMaterial.SetShaderParameter("wave_texture", _waveTexture);
            FreshwaterMaterial.SetShaderParameter("foam_texture", _foamTexture);
            FreshwaterMaterial.SetShaderParameter("worley_texture", NoiseTextures.CreateWorleyTexture());
            // (the curtains of v147, after the waterfall shader the player chose: TD_GEN=rideauancien draws them as before)
            if (GenExperiments.Flags.Contains("rideauancien")) FreshwaterMaterial.SetShaderParameter("fall_style", 0f);
            FreshwaterMaterial.SetShaderParameter("lattice_noise", LatticeNoise);
            FreshwaterMaterial.SetShaderParameter("trial_clear", IslandHydrology.TrialRivers ? 1f : 0f);   // (the river trial: clear water)
            // (the rivers' current of v146, HydroMesh.Currents: TD_GEN=sanscourant draws them as before, for before / after)
            if (GenExperiments.Flags.Contains("sanscourant")) FreshwaterMaterial.SetShaderParameter("current_on", 0f);
            // (the probes: TD_TINT_FRESH=1 the rivers' and lakes' water red, to tell it from the sea's)
            if (System.Environment.GetEnvironmentVariable("TD_TINT_FRESH") == "1")
                foreach (var cn in new[] { "shallow_color", "deep_color", "lake_shallow_color", "lake_deep_color", "clear_shallow", "clear_deep" })
                    FreshwaterMaterial.SetShaderParameter(cn, new Color(1f, 0f, 0f));
            MistMaterial = new ShaderMaterial { Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/mist.gdshader"), RenderPriority = 2 };
            MistMaterial.SetShaderParameter("lattice_noise", LatticeNoise);

            // Photo ground textures (Texture2DArray, see tools/make_terrain_textures.py).
            if (ResourceLoader.Exists("res://addons/terraforge/game/textures/terrain/terrain_albedo_h.webp"))
            {
                TerrainMaterial.SetShaderParameter("ground_albedo", GD.Load<TextureLayered>("res://addons/terraforge/game/textures/terrain/terrain_albedo_h.webp"));
                TerrainMaterial.SetShaderParameter("ground_normal", GD.Load<TextureLayered>("res://addons/terraforge/game/textures/terrain/terrain_normal.png"));
                _groundTextures = true;
                float ts = float.TryParse(System.Environment.GetEnvironmentVariable("TD_TEX"), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out var tv) ? tv : 1f;
                TerrainMaterial.SetShaderParameter("texture_strength", ts);
                if (float.TryParse(System.Environment.GetEnvironmentVariable("TD_LOCK"), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out var lk))
                    TerrainMaterial.SetShaderParameter("palette_lock", lk);
            }
            else TerrainMaterial.SetShaderParameter("texture_strength", 0f);
            // (its variant with the cut for the tiles holding a dug hole, v129: the same parameters from here on, SetTerrainParam)
            TerrainHolesMaterial = (ShaderMaterial)TerrainMaterial.Duplicate();
            TerrainHolesMaterial.Shader = GD.Load<Shader>("res://addons/terraforge/game/shaders/terrain_holes.gdshader");
        }

        private void SetupSun()
        {
            if (Sun == null) return;
            var dir = new Vector3(-0.55f, -0.62f, -0.56f).Normalized();
            Sun.Basis = Basis.LookingAt(dir, Vector3.Up);
        }

        private float WaterRadius => Mathf.Max(GameConstants.WATER_DISC_RADIUS, VisibleDistance * 1.6f);

        private void SetupWater()
        {
            if (WaterGrid != null)
            {
                WaterGrid.Mesh = MeshFactory.CreateWaterGrid(WaterGridCells, WaterGridSpacing);
                WaterGrid.CastShadow = GeometryInstance3D.ShadowCastingSetting.Off;
                _waterMaterial = WaterGrid.MaterialOverride as ShaderMaterial;
            }
            if (WaterRing != null)
            {
                WaterRing.Mesh = MeshFactory.CreateWaterRing(WaterGridCells * WaterGridSpacing * 0.5f, WaterRadius, 128, 24);
                WaterRing.CastShadow = GeometryInstance3D.ShadowCastingSetting.Off;
                if (_waterMaterial != null) WaterRing.MaterialOverride = _waterMaterial;
            }
            // (the probes: TD_HIDE_SEA=1 the sea hidden, to tell its water from the rivers')
            if (System.Environment.GetEnvironmentVariable("TD_HIDE_SEA") == "1")
            {
                if (WaterGrid != null) WaterGrid.Visible = false;
                if (WaterRing != null) WaterRing.Visible = false;
            }
            if (_waterMaterial != null)
            {
                for (int i = 0; i < 4; i++) _waterMaterial.SetShaderParameter(WaveNames[i], Waves[i]);
                _waterMaterial.SetShaderParameter("wave_texture", _waveTexture);
                _waterMaterial.SetShaderParameter("foam_texture", _foamTexture);
                _waterMaterial.SetShaderParameter("lattice_noise", LatticeNoise);
                _waterMaterial.SetShaderParameter("heightfield", _heightField.Texture);
                _waterMaterial.SetShaderParameter("heightfield_min", _heightField.HeightMin);
                _waterMaterial.SetShaderParameter("heightfield_range", _heightField.HeightRange);
                _waterMaterial.SetShaderParameter("ocean_depth", -TerrainSampler.FloorDepth);
                _waterMaterial.SetShaderParameter("wave_fade_end", WaterGridCells * WaterGridSpacing * 0.5f - 6f);
                _waterMaterial.SetShaderParameter("wave_fade_start", WaterGridCells * WaterGridSpacing * 0.25f);
                SendSea();
            }
            if (OceanFloor != null)
            {
                OceanFloor.Mesh = MeshFactory.CreateDisc();
                OceanFloor.Scale = new Vector3(WaterRadius, 1, WaterRadius);
                OceanFloor.CastShadow = GeometryInstance3D.ShadowCastingSetting.Off;
            }
            if (Camera != null) Camera.Far = WaterRadius + 1000f;
        }

        /// <summary>Distance haze scaled to the world size.</summary>
        private void ConfigureEnvironment()
        {
            var env = Environment?.Environment;
            if (env == null) return;
            if (!_airFogKnown) { _airFogColor = env.FogLightColor; _airFogSky = env.FogSkyAffect; _airFogKnown = true; }
            _airFogBegin = Mathf.Max(300f, VisibleDistance * 0.05f);
            _airFogEnd = VisibleDistance * 1.25f;
            if (!_underwater)   // (else set back when the camera leaves the water)
            {
                env.FogDepthBegin = _airFogBegin;
                env.FogDepthEnd = _airFogEnd;
                env.FogDensity = AirFogDensity;
            }
            ApplyLook();   // (TD_LOOK: an ambiance over these, WorldManager.Looks)
        }

        private const float AirFogDensity = 0.75f;
        private bool _airFogKnown, _underwater;
        private Color _airFogColor;
        private float _airFogBegin, _airFogEnd, _airFogSky;
        private int _underwaterCheck;

        /// <summary>
        /// Under the surface of a lake or a river, the haze turns into green-blue water a few tens of metres deep.
        /// Without it, a camera under a lake saw its bed and its flooded shores as dry land (grass under a lake,
        /// v66). The sea needs none: its floor is tinted with the depth by the terrain shader.
        /// </summary>
        private void UpdateUnderwater()
        {
            var env = Environment?.Environment;
            if (env == null || !_airFogKnown) return;
            // Well above any water, nothing to sample (checked every 4th frame there).
            var p = Camera.GlobalPosition;
            bool under = false;
            if (_underwater || (_underwaterCheck++ & 3) == 0)
            {
                double x = p.X + OriginX, z = -p.Z + OriginZ;
                if (_queryField == null || Math.Abs(x - _queryX) > 400 || Math.Abs(z - _queryZ) > 400)
                {
                    _queryField = TerrainSampler.GetField(x - 800, z - 800, x + 800, z + 800);
                    _queryX = x; _queryZ = z;
                }
                float g = TerrainSampler.Sample(_queryField, x, z, true, out int dom, out var info);
                if (p.Y > g - 3f && p.Y < g + 400f)
                {
                    float level = info.WaterLevel;
                    // (the ground under the camera under that water: on a bar or a bank above it, within the river's
                    // nominal width, the camera is out of the water whatever the level, v124)
                    under = level > 0.5f && p.Y < level - 0.1f && g < level - 0.05f;
                }
            }
            else return;
            if (under == _underwater) return;
            _underwater = under;
            if (under)
            {
                env.FogLightColor = new Color(0.13f, 0.29f, 0.27f);
                env.FogDepthBegin = 0f;
                env.FogDepthEnd = 45f;
                env.FogDensity = 1f;
                env.FogSkyAffect = 1f;
                env.FogAerialPerspective = 0f;
                env.FogSunScatter = 0f;
            }
            else
            {
                env.FogLightColor = _airFogColor;
                env.FogDepthBegin = _airFogBegin;
                env.FogDepthEnd = _airFogEnd;
                env.FogDensity = _look?.FogDensity ?? AirFogDensity;
                env.FogSkyAffect = _airFogSky;
                env.FogAerialPerspective = _look?.FogAerial ?? 0f;
                env.FogSunScatter = _look?.FogSunScatter ?? 0f;
            }
        }

        /// <summary>Starts the camera offshore, facing the nearest island.</summary>
        private void PlaceCameraNearIsland()
        {
            if (Camera is not CameraController cam) return;
            // (trial "squelette": the Île Mère's relief is still being made; nothing samples the world until it is there,
            // the loading screen says how far it is, and _Process places the camera then)
            // (the game's relief waits for nothing: the relief of the button's previous press may still be read or made)
            if (TerrainSampler.ReliefTrialOn && SkeletonRelief.Pending) { _reliefWait = true; return; }
            var v = FindStartView();
            if (v == null) return;
            var (gx, gz, camX, camZ, height) = v.Value;
            SetOrigin(Math.Round(camX / OriginStep) * OriginStep, Math.Round(camZ / OriginStep) * OriginStep);
            var local = new Vector3((float)(camX - OriginX), (float)height, (float)(-(camZ - OriginZ)));
            cam.SetView(local, 18f, 1.5f);
            // The start island's rivers first (they hold the loading screen): requested
            // before any terrain tile asks for its neighbours', it is computed alone on every core.
            HydrologySystem.CamX = camX;
            HydrologySystem.CamZ = camZ;
            HydrologySystem.Boost = !InitialLoadDone;
            if (TerrainSampler.GetCellIsland(gx, gz) is { } startIsland) HydrologySystem.TryGet(startIsland);
        }

        /// <summary>
        /// The start island (the Île Mère, see <see cref="IslandSystem.StartCell"/>) and the start view:
        /// offshore to the south-east, 1.5 km beyond the coast found along that direction.
        /// </summary>
        private (int gx, int gz, double camX, double camZ, double height)? FindStartView()
        {
            HydrologySystem.Boost = !InitialLoadDone;
            return StartView(Params, _hScale);
        }

        /// <summary>The start island and start view of the current world (static: also used by dev tools).</summary>
        public static (int gx, int gz, double camX, double camZ, double height)? StartView(WorldParams p, float hScale)
        {
            if (IslandSystem.StartCell is not { } sc) return null;
            int half = p.gridSize / 2;
            double wx = (sc.gx - half) * TerrainSampler.CellSize, wz = (sc.gz - half) * TerrainSampler.CellSize;
            var isl = TerrainSampler.GetCellIsland(sc.gx, sc.gz);
            // The samples below request the island's rivers: they are picked as the camera's island (see
            // PlaceCameraNearIsland), not after a neighbour.
            HydrologySystem.CamX = wx;
            HydrologySystem.CamZ = wz;
            double radius = isl?.RadiusWorld ?? 15.0 * hScale;
            double dx = 0.35, dz = -1.0, dl = Math.Sqrt(dx * dx + dz * dz);
            dx /= dl; dz /= dl;
            var field = TerrainSampler.GetField(wx - radius * 2, wz - radius * 2, wx + radius * 2, wz + radius * 2);
            double coast = radius * 0.75, lastLand = -1;
            int sea = 0;
            for (double t = radius * 0.15; t < radius * 2.0; t += 120)
            {
                float h = TerrainSampler.Sample(field, wx + dx * t, wz + dz * t, false, out _);
                if (h > 0f) { lastLand = t; sea = 0; }
                else if (lastLand > 0 && ++sea >= 5) { coast = lastLand; break; }
            }
            double dist = coast + 1500.0;
            double height = Math.Clamp(radius * 0.012, 15.0, 260.0);
            return (sc.gx, sc.gz, wx + dx * dist, wz + dz * dist, height);
        }

        // ================================================================== workers

        private void StartWorkers()
        {
            int count = WorkerThreads > 0 ? WorkerThreads : Math.Clamp(System.Environment.ProcessorCount - 2, 1, 6);   // phones: 8 cores (6 workers + main + render)
            // (TD_PHONEJOBS=n: the probes try a limit on the desktop; 0 none)
            _phoneJobs = int.TryParse(System.Environment.GetEnvironmentVariable("TD_PHONEJOBS"), out int pj) ? pj
                       : OS.GetName() == "Android" ? Math.Min(3, count) : 0;
            _jobs = new BlockingCollection<Job>();
            _workers = new Thread[count];
            for (int i = 0; i < count; i++)
            {
                _workers[i] = new Thread(() =>
                {
                    foreach (var job in _jobs.GetConsumingEnumerable())
                    {
                        Interlocked.Increment(ref _busyWorkers);
                        try { job.Run(); }
                        catch (Exception e) { job.Failed = true; GD.PrintErr($"Generation job failed: {e}"); }
                        finally { Interlocked.Decrement(ref _busyWorkers); }
                        _done.Enqueue(job);
                    }
                }) { IsBackground = true, Priority = ThreadPriority.BelowNormal, Name = $"WorldWorker{i}" };
                _workers[i].Start();
            }
        }

        private void Enqueue(Job job)
        {
            job.Generation = _generation;
            _pending.Add(job);
        }

        private readonly List<(float p, int i)> _scored = new();
        private readonly List<int> _take = new();
        private readonly List<(double, double, double, double)> _hydroPendingRects = new();

        private void DispatchJobs()
        {
            // A few jobs queued ahead per worker: dispatch happens once per frame, workers must never
            // wait for the next frame (at low frame rates that throttled the whole loading).
            int depth = _workers.Length * (InitialLoadDone ? 2 : 4);
            if (InitialLoadDone && _phoneJobs > 0) depth = Math.Min(depth, _phoneJobs);
            int want = depth - _running;
            PurgeStaleJobs();
            if (want <= 0 || _pending.Count == 0) return;
            // One pass over the queue, priorities worked out once, the best taken (v64). The queue was scanned again
            // for each job dispatched, a lock taken for each terrain node in it: flying fast, with 800 jobs waiting,
            // that was most of the main thread's "rest" (3 ms a frame on the phone).
            HydrologySystem.PendingRects(_hydroPendingRects);
            _scored.Clear();
            for (int i = 0; i < _pending.Count; i++)
            {
                var j = _pending[i];
                // Fine terrain nodes wait for the rivers of their island (being computed): built now,
                // they would have to be rebuilt a few seconds later. Coarse nodes go ahead (no holes).
                if (j is NodeJob hn && hn.Node.Size <= 512.0 && !hn.Node.Refreshing && _hydroPendingRects.Count > 0
                    && HydrologySystem.AnyIn(_hydroPendingRects, hn.Node.Cx - hn.Node.Size / 2, hn.Node.Cz - hn.Node.Size / 2, hn.Node.Cx + hn.Node.Size / 2, hn.Node.Cz + hn.Node.Size / 2))
                    continue;
                if (j is VegJob vj && (vj.Generation != _generation
                    || (_hydroPendingRects.Count > 0 && HydrologySystem.AnyIn(_hydroPendingRects, vj.X0, vj.Z0, vj.X0 + vj.Layer.PatchSize, vj.Z0 + vj.Layer.PatchSize)))) continue;
                _scored.Add((j.Priority(), i));
            }
            if (_scored.Count == 0) return;
            _scored.Sort((a, b) => a.p.CompareTo(b.p));
            _take.Clear();
            for (int k = 0; k < Math.Min(want, _scored.Count); k++) _take.Add(_scored[k].i);
            _take.Sort();
            for (int k = _take.Count - 1; k >= 0; k--)
            {
                var job = _pending[_take[k]];
                _pending.RemoveAt(_take[k]);
                if (job.Generation != _generation) continue;
                if (job is NodeJob nj && !_quadtree.IsCurrent(nj.Node)) continue;
                _running++;
                _jobs.Add(job);
            }
        }

        /// <summary>
        /// Takes out of the queue the requests that lost their purpose while waiting: the terrain node merged away
        /// behind the camera, the plants' or dig cells' patch dropped, the world changed. They used to stay until they
        /// reached the head of the queue, which far behind the camera they seldom did: flying fast, thousands piled up
        /// (the player's v82 report, "chunks 240 (+thousands)"), each scored again every frame.
        /// </summary>
        private static readonly bool NoPurge = System.Environment.GetEnvironmentVariable("TD_NO_PURGE") == "1";

        private void PurgeStaleJobs()
        {
            if (_pending.Count == 0 || NoPurge) return;
            int w = 0;
            for (int i = 0; i < _pending.Count; i++)
            {
                var j = _pending[i];
                // A plant patch's job not started yet when a place's ground arrived elsewhere (the epoch moved on): kept, and
                // of the new epoch, since it will run with that ground. (v124: it was dropped while its patch stayed asked
                // for, never asked again: building the world again round the camera, for the Blendworks trial's river banks,
                // left the plants and stones out for good wherever a place's ground came after them.)
                if (j is VegJob vq && vq.Epoch != _vegEpoch && _vegPatches.TryGetValue(vq.Key, out var vp) && vp == vq.Patch) vq.Epoch = _vegEpoch;
                bool stale = j.Generation != _generation
                    || (j is NodeJob nj && !_quadtree.IsCurrent(nj.Node))
                    || (j is VegJob vj && (!_vegPatches.TryGetValue(vj.Key, out var vp2) || vp2 != vj.Patch));
                if (stale) { StatPurged++; continue; }
                _pending[w++] = j;
            }
            if (w < _pending.Count) _pending.RemoveRange(w, _pending.Count - w);
        }

        /// <summary>Requests dropped from the queue since the start (stats).</summary>
        public static long StatPurged;

        private void RequestNode(TerrainQuadtree.QNode node)
        {
            Enqueue(new NodeJob
            {
                Node = node,
                N = _quadtree.GridN,
                // Coarse levels first (they guarantee there is never a hole), then nearest.
                Priority = () => node.Level * 4000f + (float)NodeDistance(node) / (float)node.Size * 100f,
            });
        }

        private double NodeDistance(TerrainQuadtree.QNode n)
        {
            var (cx, cz) = CameraWorld();
            double dx = Math.Max(Math.Abs(cx - n.Cx) - n.Size / 2, 0), dz = Math.Max(Math.Abs(cz - n.Cz) - n.Size / 2, 0);
            return Math.Sqrt(dx * dx + dz * dz);
        }

        // ================================================================== frame

        /// <summary>Dev: carries the camera to (x, y, z), world metres, looking at (tx, ty, tz), in free flight (the
        /// floating origin follows on the next frame).</summary>
        public void LookFrom(double x, double y, double z, double tx, double ty, double tz)
        {
            if (Camera is not CameraController cam) return;
            cam.IsWalkMode = false;
            cam.IsBoatMode = false;
            var p = new Vector3((float)(x - OriginX), (float)y, (float)(-(z - OriginZ)));
            var t = new Vector3((float)(tx - OriginX), (float)ty, (float)(-(tz - OriginZ)));
            var d = t - p;
            float yaw = Mathf.RadToDeg(Mathf.Atan2(-d.X, -d.Z));
            float pitch = Mathf.RadToDeg(Mathf.Atan2(d.Y, new Vector2(d.X, d.Z).Length()));
            cam.SetView(p, yaw, pitch);
        }

        /// <summary>Camera position in world Unity coordinates.</summary>
        public (double x, double z) CameraWorld()
        {
            var p = Camera.GlobalPosition;
            return (p.X + OriginX, -p.Z + OriginZ);
        }

        public override void _Process(double delta)
        {
            if (Camera == null) return;
            if (_reliefWait && !ReliefWaitOver()) return;
            FollowPlayer();
            PerfLog.BeginFrame(this);
            Native.Poll();
            // (a minute after the loading: the engine has made the places round about too)
            if (InitialLoadDone && Time.GetTicksMsec() - _loadedAt > 60000) Native.SeenThrough();
            long pt = System.Diagnostics.Stopwatch.GetTimestamp();

            // Floating origin: keep the camera near (0,0) (shifts are multiples of 65536 m).
            var cam = Camera.GlobalPosition;
            if (Math.Abs(cam.X) > OriginThreshold || Math.Abs(cam.Z) > OriginThreshold)
            {
                double sx = Math.Round(cam.X / OriginStep) * OriginStep;
                double sz = Math.Round(cam.Z / OriginStep) * OriginStep;
                Camera.GlobalPosition = new Vector3((float)(cam.X - sx), cam.Y, (float)(cam.Z - sz));
                SetOrigin(OriginX + sx, OriginZ - sz);
                cam = Camera.GlobalPosition;
            }

            pt = PerfLog.Lap(PerfLog.Sec.Origin, pt);
            // Finished jobs, under a time budget once loaded (several arriving together made a freeze); at least one.
            int processed = 0;
            long jobsEnd = pt + (long)(System.Diagnostics.Stopwatch.Frequency * (InitialLoadDone ? 0.006 : 0.05));
            while (processed < 64 && (processed == 0 || System.Diagnostics.Stopwatch.GetTimestamp() < jobsEnd) && _done.TryDequeue(out var job))
            {
                _running--;
                processed++;
                if (job.Failed) job.OnFailed(this);   // never apply a missing result (retried where it matters)
                else if (job.Generation == _generation) { job.Complete(this); if (job is NodeJob) PerfLog.NodeApplied(); }
                else if (job is HeightFieldJob) _heightFieldJobRunning = false;
            }
            pt = PerfLog.Lap(PerfLog.Sec.Jobs, pt);

            var (wx, wz) = CameraWorld();
            HydrologySystem.Boost = !InitialLoadDone;
            HydrologySystem.CamX = wx;
            HydrologySystem.CamZ = wz;
            ProcessHydrology();
            UpdateHydroVisibility(delta);
            UpdateUnderwater();
            UpdateDay(delta);   // (the hour, the light: WorldManager.DayCycle)
            pt = PerfLog.Lap(PerfLog.Sec.Water, pt);
            ApplyHydroTiles();
            pt = PerfLog.Lap(PerfLog.Sec.Rivers, pt);
            int budget = InitialLoadDone ? MeshBuildsPerFrame : MeshBuildsPerFrame * 4;
            _quadtree.Update(wx, cam.Y, wz, budget, 600.0);
            UpdateTerrainCollisions(wx, wz);
            pt = PerfLog.Lap(PerfLog.Sec.Terrain, pt);

            UpdateVegetation(delta, wx, wz);
            UpdateVegetationLods(wx, wz);
            UpdateNature(delta, wx, wz);
            pt = PerfLog.Lap(PerfLog.Sec.Vegetation, pt);
            // The vegetation and nature rings also use the camera height.
            _hexTimer += delta;
            if (_hexTimer > 0.2) { _hexTimer = 0; CameraAboveGround(); }

            // Camera velocity (world, smoothed): the water depth map is centred ahead of the camera.
            if (delta > 0)
            {
                double vx = (wx - _lastCamX) / delta, vz = (wz - _lastCamZ) / delta;
                if (Math.Abs(vx) > 5000 || Math.Abs(vz) > 5000) { vx = 0; vz = 0; } // teleport / origin shift
                double k = Math.Min(1.0, delta * 3.0);
                _camVelX += (vx - _camVelX) * k; _camVelZ += (vz - _camVelZ) * k;
            }
            _lastCamX = wx; _lastCamZ = wz;
            double lead = Math.Min(1.5, _heightField.Extent * 0.3 / Math.Max(1.0, Math.Sqrt(_camVelX * _camVelX + _camVelZ * _camVelZ)));
            double aheadX = wx + _camVelX * lead, aheadZ = wz + _camVelZ * lead;
            if (!_heightFieldJobRunning && (_heightFieldDirty || _heightField.NeedsRecenter(wx, wz) || _heightField.NeedsRecenter(aheadX, aheadZ)))
            {
                _heightFieldDirty = false;
                var (minX, minZ) = _heightField.CornerFor(aheadX, aheadZ);
                _heightFieldJobRunning = true;
                Enqueue(new HeightFieldJob { MinX = minX, MinZ = minZ, Cell = _heightField.CellSize, Priority = () => -1f });
            }

            pt = PerfLog.Lap(PerfLog.Sec.Other, pt);
            DispatchJobs();
            pt = PerfLog.Lap(PerfLog.Sec.Dispatch, pt);
            UpdateInitialLoad();

            if (_waterMaterial != null)
            {
                var rect = _heightField.RectRelative(OriginX, OriginZ);
                var phases = WavePhases();
                _waterMaterial.SetShaderParameter("heightfield_rect", rect);
                _waterMaterial.SetShaderParameter("wave_phase", phases);
                if (rect != _seaRect) RenderingServer.GlobalShaderParameterSet("sea_bed_rect", _seaRect = rect);
                if (phases != _seaPhases) RenderingServer.GlobalShaderParameterSet("sea_phase", _seaPhases = phases);
            }

            float snap = WaterGridSpacing;
            var waterPos = new Vector3(Mathf.Round(cam.X / snap) * snap, GameConstants.SEA_LEVEL, Mathf.Round(cam.Z / snap) * snap);
            if (WaterGrid != null) WaterGrid.GlobalPosition = waterPos;
            if (WaterRing != null) WaterRing.GlobalPosition = waterPos;
            if (OceanFloor != null) OceanFloor.GlobalPosition = new Vector3(cam.X, TerrainSampler.FloorDepth - 6f, cam.Z);
            PerfLog.Lap(PerfLog.Sec.Other, pt);
        }

        private Vector4 _seaRect, _seaPhases;

        /// <summary>The sea's values for what floats on it (sea_swell.gdshaderinc: the boats of the merged squares, their
        /// shadows), the water's own: its trains of waves, their height, its depth map, where its waves fade out.</summary>
        private void SendSea()
        {
            float Water(string name, float usual) => _waterMaterial.GetShaderParameter(name) is { VariantType: Variant.Type.Float } v ? v.AsSingle() : usual;
            for (int i = 0; i < SeaNames.Length; i++)
            {
                var w = Waves[i];
                float len = MathF.Sqrt(w.X * w.X + w.Y * w.Y), k = MathF.Tau / w.W;
                RenderingServer.GlobalShaderParameterSet(SeaNames[i], new Vector4(w.X / len * k, w.Y / len * k, k * MathF.Sqrt(9.8f / k), w.Z / k));
            }
            RenderingServer.GlobalShaderParameterSet("sea_bed", _heightField.Texture);
            RenderingServer.GlobalShaderParameterSet("sea_swell", new Vector4(Water("wave_height", 0.6f), Water("ocean_depth", 60f), Water("wave_fade_start", 45f), Water("wave_fade_end", 88f)));
        }
        private static readonly string[] SeaNames = { "sea_wave_a", "sea_wave_b", "sea_wave_c" };

        /// <summary>
        /// Gerstner phase offsets for the floating origin: the shader works in origin-relative
        /// coordinates, the true world offset is folded into each wave's phase (computed in double).
        /// </summary>
        /// <summary>Gerstner wave trains: direction (x, y), steepness, wavelength (m). Sent to the shader.</summary>
        private static readonly Vector4[] Waves =
        {
            new(1.0f, 0.35f, 0.10f, 46.0f),   // ocean swell
            new(0.6f, 1.0f, 0.09f, 26.0f),
            new(-0.4f, 0.9f, 0.08f, 12.0f),
            new(0.9f, -0.5f, 0.06f, 5.5f),
        };
        private static readonly string[] WaveNames = { "wave_a", "wave_b", "wave_c", "wave_d" };

        private Vector4 WavePhases()
        {
            double gx = OriginX, gz = -OriginZ; // Godot world offset of the origin
            var phases = new float[4];
            for (int i = 0; i < 4; i++)
            {
                var w = Waves[i];
                double k = Math.Tau / w.W;
                double len = Math.Sqrt(w.X * w.X + w.Y * w.Y);
                double dot = (w.X * gx + w.Y * gz) / len;
                phases[i] = (float)((k * dot) % Math.Tau);
            }
            return new Vector4(phases[0], phases[1], phases[2], phases[3]);
        }

        private void SetOrigin(double ox, double oz)
        {
            long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
            double dx = ox - OriginX, dz = oz - OriginZ;
            OriginX = ox;
            OriginZ = oz;
            // the origin modulo the patterns' period, within +-32768 m (no larger than the positions were before)
            ShaderBaseX = Math.Round(ox / PatternPeriod) * PatternPeriod;
            ShaderBaseZ = Math.Round(oz / PatternPeriod) * PatternPeriod;
            RenderingServer.GlobalShaderParameterSet("origin_offset", new Vector2((float)(ox - ShaderBaseX), (float)-(oz - ShaderBaseZ)));
            _quadtree?.SetOrigin(ox, oz);
            foreach (var v in _hydroVisuals.Values)
                if (v.Root != null) v.Root.Position = HydroPosition(v);
            RepositionVegetation();
            RepositionNature();
            ShiftGameplay(new Vector3((float)-dx, 0, (float)dz));
            double ms = (System.Diagnostics.Stopwatch.GetTimestamp() - t0) * 1000.0 / System.Diagnostics.Stopwatch.Frequency;
            if (ms > 5.0) GD.Print($"[origin] shift to {ox:0},{oz:0} took {ms:0.0} ms");
        }

        /// <summary>Dev probe: the floating origin put at (ox, oz) (world metres, any value: the shaders' noise may jump
        /// there), the camera kept where it is in the world.</summary>
        public void DevSetOrigin(double ox, double oz)
        {
            var cam = Camera.GlobalPosition;
            double wx = OriginX + cam.X, wz = OriginZ - cam.Z;
            SetOrigin(ox, oz);
            Camera.GlobalPosition = new Vector3((float)(wx - OriginX), cam.Y, (float)(-(wz - OriginZ)));
        }

        /// <summary>Dev probe: moves the floating origin by whole steps (as a camera crossing the threshold would).</summary>
        public double DevShiftOrigin(int stepsX, int stepsZ)
        {
            long t0 = System.Diagnostics.Stopwatch.GetTimestamp();
            var cam = Camera.GlobalPosition;
            Camera.GlobalPosition = new Vector3((float)(cam.X - stepsX * OriginStep), cam.Y, (float)(cam.Z - stepsZ * OriginStep));
            SetOrigin(OriginX + stepsX * OriginStep, OriginZ - stepsZ * OriginStep);
            return (System.Diagnostics.Stopwatch.GetTimestamp() - t0) * 1000.0 / System.Diagnostics.Stopwatch.Frequency;
        }

        // ================================================================== rivers, lakes, glaciers

        private Vector3 HydroPosition(HydroVisual v) => new((float)(v.Ax - OriginX), 0f, (float)(-(v.Az - OriginZ)));

        /// <summary>
        /// An island's hydrology just finished (background thread): rebuild what was generated without it
        /// (terrain nodes, hexagons, water depth map) and create its river / lake meshes.
        /// </summary>
        private void ProcessHydrology()
        {
            int guard = 0;
            while (guard++ < 4 && HydrologySystem.Completed.TryDequeue(out var hy))
            {
                if (hy.HasFeatures && hy.Stats.Length > 0) GD.Print($"[hydro] island ({hy.Gx},{hy.Gz}): {hy.Stats}");
                double pad = hy.N * hy.Cell * 0.3 + 64.0;
                bool grid = hy.N > 0;
                double minX = grid ? hy.MinX - pad : double.MinValue, maxX = grid ? hy.MaxX + pad : double.MaxValue;
                double minZ = grid ? hy.MinZ - pad : double.MinValue, maxZ = grid ? hy.MaxZ + pad : double.MaxValue;
                _quadtree.RefreshArea(minX, minZ, maxX, maxZ);
                _heightFieldDirty = true;
                if (!hy.HasFeatures) continue;
                double ax = (hy.MinX + hy.MaxX) / 2, az = (hy.MinZ + hy.MaxZ) / 2;
                Enqueue(new HydroMeshJob { Hydro = hy, Ax = ax, Az = az, Priority = () => -0.5f });
            }
        }

        private void OnHydroMeshes(HydroMeshJob job)
        {
            var key = (job.Hydro.Gx, job.Hydro.Gz);
            if (_hydroVisuals.TryGetValue(key, out var old)) { foreach (var (_, otn) in old.Tiles) _hydroHidden.Remove(otn); old.Root?.QueueFree(); _hydroVisuals.Remove(key); }
            var r = job.Result;
            if (r.Tiles.Count == 0) return;
            var v = new HydroVisual
            {
                Ax = job.Ax, Az = job.Az,
                MinX = job.Hydro.MinX, MinZ = job.Hydro.MinZ, MaxX = job.Hydro.MaxX, MaxZ = job.Hydro.MaxZ,
                Key = TerrainSampler.IslandKey(job.Hydro.Gx, job.Hydro.Gz),
                Root = new Node3D { Name = $"Island{key.Item1}_{key.Item2}" },
            };
            v.Root.Position = HydroPosition(v);
            _hydroRoot.AddChild(v.Root);
            _hydroVisuals[key] = v;
            // Its tiles are made a few per frame, nearest first (v64): an island's rivers, lakes and mist all made in
            // one frame froze the phone for up to 0.7 s on reaching a new island.
            var (cx, cz) = CameraWorld();
            var tiles = new List<HydroMesh.Tile>(r.Tiles);
            tiles.Sort((a, b) => TileDist(a, cx, cz).CompareTo(TileDist(b, cx, cz)));
            foreach (var t in tiles) _hydroTileApply.Enqueue((v, t));
        }

        private static double TileDist(HydroMesh.Tile t, double x, double z)
        {
            double dx = Math.Max(0, Math.Max(t.MinX - x, x - t.MaxX)), dz = Math.Max(0, Math.Max(t.MinZ - z, z - t.MaxZ));
            return dx * dx + dz * dz;
        }

        private readonly Queue<(HydroVisual v, HydroMesh.Tile t)> _hydroTileApply = new();
        /// <summary>River / lake tiles waiting to be made (probes).</summary>
        public int HydroTilesPending => _hydroTileApply.Count;

        private void ApplyHydroTiles()
        {
            ulong t0 = Time.GetTicksUsec(), budget = InitialLoadDone ? 3000UL : 20000UL;
            while (_hydroTileApply.Count > 0 && Time.GetTicksUsec() - t0 < budget)
            {
                var (v, t) = _hydroTileApply.Dequeue();
                // (skipped once its island's visual was replaced or the world changed)
                if (v.Root == null || !IsInstanceValid(v.Root) || !_hydroVisuals.TryGetValue(((int)(v.Key >> 32), (int)v.Key), out var cur) || cur != v) continue;
                var tn = new Node3D();
                v.Root.AddChild(tn);
                void Add(MeshArrays a, Material m, float range, float margin, float begin = 0f)
                {
                    if (a == null || a.IndexCount == 0) return;
                    tn.AddChild(new MeshInstance3D
                    {
                        Mesh = a.ToArrayMesh(), MaterialOverride = m,
                        CastShadow = GeometryInstance3D.ShadowCastingSetting.Off,
                        VisibilityRangeBegin = begin, VisibilityRangeEnd = range, ExtraCullMargin = margin,
                    });
                }
                // Lakes + rivers merged per 4 km tile: full detail near (small rivers fade out before the
                // switch anyway), beyond it the lakes and only the wide rivers, decimated. Ranges are
                // measured to the tile centre, hence the margin of a tile's half diagonal.
                Add(t.Rivers, FreshwaterMaterial, RiverNearRange, 30f);
                Add(t.RiversFar, FreshwaterMaterial, VisibleDistance * 1.2f, 30f, RiverNearRange);
                Add(t.Mist, MistMaterial, 12000f, 200f);
                // Each tile appears once the terrain under it has been rebuilt with the rivers / lakes
                // (otherwise it would float over the old, uncarved relief).
                tn.Visible = !_quadtree.HasStaleIn(t.MinX, t.MinZ, t.MaxX, t.MaxZ, v.Key);
                v.Tiles.Add((t, tn));
            }
        }

        public string DebugHydroVisuals()
        {
            var sb = new System.Text.StringBuilder();
            foreach (var kv in _hydroVisuals)
            {
                int vis = 0; foreach (var (t, tn) in kv.Value.Tiles) if (tn.Visible) vis++;
                sb.Append($"({kv.Key.Item1},{kv.Key.Item2}) tiles {vis}/{kv.Value.Tiles.Count}; ");
            }
            return sb.ToString();
        }

        // (since when each water tile has waited for the terrain under it, and whether that terrain was asked again: v127)
        private readonly Dictionary<Node3D, (double since, bool asked)> _hydroHidden = new();

        /// <summary>
        /// A water tile (4 km) waits, hidden, until the terrain under it has been rebuilt with its rivers (else the water
        /// floats over the uncarved relief), but not for ever: a coarse terrain node reaching over a neighbouring island
        /// whose waters are not worked out yet was not rebuilt until they were, and one such node kept a whole tile's
        /// rivers hidden, until the camera went away and came back (the player's « l'eau d'une rivière qui a disparu »,
        /// v126). After 1.5 s the nodes still without this island's waters are rebuilt whatever else they wait for, and
        /// after 6 s the tile is shown all the same.
        /// </summary>
        private void UpdateHydroVisibility(double delta)
        {
            _hydroVisTimer += delta;
            if (_hydroVisTimer < 0.3) return;
            _hydroVisTimer = 0;
            double now = Time.GetTicksMsec() / 1000.0;
            foreach (var v in _hydroVisuals.Values)
                foreach (var (t, tn) in v.Tiles)
                {
                    if (!GodotObject.IsInstanceValid(tn)) continue;
                    if (!_quadtree.HasStaleIn(t.MinX, t.MinZ, t.MaxX, t.MaxZ, v.Key)) { _hydroHidden.Remove(tn); tn.Visible = true; continue; }
                    if (!_hydroHidden.TryGetValue(tn, out var hs)) { hs = (now, false); _hydroHidden[tn] = hs; }
                    if (!hs.asked && now - hs.since > 1.5)
                    {
                        _quadtree.RefreshStale(t.MinX, t.MinZ, t.MaxX, t.MaxZ, v.Key);
                        _hydroHidden[tn] = (hs.since, true);
                    }
                    tn.Visible = now - hs.since > 6.0;
                }
        }

        private Node3D _warmup;

        /// <summary>
        /// Every material the game draws later, shown once (tiny, in front of the camera, casting shadows)
        /// behind the loading screen: vegetation, hexagons, live and baked terrain, fresh water, mist.
        /// Spawning over the sea, these were first used when reaching an island: a freeze on first sight.
        /// </summary>
        private Node3D CreateWarmup()
        {
            var root = CreateVegetationWarmup(Camera) ?? new Node3D { Name = "Warmup" };
            if (root.GetParent() == null) AddChild(root);
            var xf = Camera.GlobalTransform;
            int i = 0;
            Vector3 Spot() { float ox = (i % 6 - 2.5f) * 1.2f; i++; return xf.Origin - xf.Basis.Z * 5f + xf.Basis.X * ox - xf.Basis.Y * 1.5f; }
            void Add(GeometryInstance3D g, Vector3 at) { root.AddChild(g); g.GlobalPosition = at; }
            var plane = new PlaneMesh { Size = new Vector2(0.6f, 0.6f) };
            // (the terrain's materials on a patch with the terrain's own vertex format: on the plane, the pipeline built
            // was not the one the terrain draws with)
            var patch = TerrainNodeMesh.WarmupPatch().ToArrayMesh();
            // (the terrain's variants with the cut too, v129: compiled here rather than at the first hole dug)
            foreach (var mat in new Material[] { TerrainMaterial, TerrainHolesMaterial, Baker?.BakedMaterial, Baker?.BakedHolesMaterial, FreshwaterMaterial, MistMaterial })
            {
                if (mat == null) continue;
                bool baked = mat == Baker?.BakedMaterial || mat == Baker?.BakedHolesMaterial;
                bool terrain = baked || mat == TerrainMaterial || mat == TerrainHolesMaterial;
                var mi = new MeshInstance3D { Mesh = terrain ? patch : plane, MaterialOverride = mat, CastShadow = GeometryInstance3D.ShadowCastingSetting.On };
                Add(mi, Spot());
                if (baked) mi.SetInstanceShaderParameter("bake_info", new Vector4(64f, 0f, 0f, 0f));
            }
            return root;
        }
        private int _warmupFrames;

        private void UpdateInitialLoad()
        {
            if (InitialLoadDone) return;
            // Behind the opaque loading screen the 3D view is not drawn (the main thread is free for
            // building meshes; matters most with slow GPUs).
            if (ShowLoadingScreen && _warmupFrames == 0) GetViewport().Disable3D = true;
            _loadTime += GetProcessDeltaTime();
            var (cwx, cwz) = CameraWorld();
            // Wait (a bounded time) for the rivers of the islands around the start point.
            int hydroPending = _loadTime < 40.0 ? HydrologySystem.PendingNear(cwx, cwz, 6000) : 0;
            int vegPending = VegPendingNear(cwx, cwz, 160.0);
            int missing = _quadtree.MissingNear + (_heightField.HasData ? 0 : 1) + hydroPending * 10 + vegPending
                + Math.Min(Baker?.Pending ?? 0, 40);
            DebugLoad = $"nearNodes {_quadtree.MissingNear} hf {_heightField.HasData} hydroNear {hydroPending} veg {vegPending} bake {Baker?.Pending ?? 0} warm {_warmupFrames}";
            InitialLoadProgress = Mathf.Clamp(1f - missing / 40f, 0f, 0.99f);
            if (missing == 0 && _quadtree.NodesShown > 0)
            {
                // Last step behind the loading screen: the 3D view is drawn for a few frames with every
                // vegetation mesh in front of the camera, compiling their shaders before play.
                GetViewport().Disable3D = false;
                if (_warmup == null && _warmupFrames == 0) { _warmup = CreateWarmup(); _warmupFrames = 1; }
                if (_warmup != null && _warmupFrames++ < 8) { InitialLoadProgress = 0.99f; return; }
                _warmup?.QueueFree();
                _warmup = null;
                InitialLoadDone = true;
                InitialLoadProgress = 1f;
                _loadedAt = Time.GetTicksMsec();
                // (the player is there: the rest comes by small amounts)
                Native.Meshes(DisplayServer.GetName() != "headless", UploadShare);
            }
        }

        // Camera height and vegetation visibility
        private float _camAboveGround;

        /// <summary>
        /// Loading range factor for a patch by direction: full in the field of view (+30 degrees on each
        /// side), about half behind the camera, full anyway within <paramref name="nearKeep"/> metres.
        /// Already-loaded patches keep a wider range (no load / unload churn while looking around).
        /// </summary>
        private double ViewRangeFactor(double dx, double dz, double nearKeep, bool loaded)
        {
            double d = Math.Sqrt(dx * dx + dz * dz);
            if (d <= nearKeep || Camera == null) return 1.0;
            var f = -Camera.GlobalTransform.Basis.Z;
            double fx = f.X, fz = -f.Z, fl = Math.Sqrt(fx * fx + fz * fz);   // world z = -Godot z
            if (fl < 0.2) return 1.0;   // looking straight down: all around is in view
            double cos = (dx * fx + dz * fz) / (d * fl);
            float aspect = (float)GetViewport().GetVisibleRect().Size.X / Math.Max(1f, GetViewport().GetVisibleRect().Size.Y);
            double halfH = Math.Atan(Math.Tan(Mathf.DegToRad(Camera.Fov) * 0.5) * aspect) + Mathf.DegToRad(30f);
            if (cos >= Math.Cos(Math.Min(halfH, Math.PI))) return 1.0;
            return loaded ? 0.7 : 0.5;
        }

        /// <summary>Camera height above the terrain (hexagons depend on it, not on the altitude).</summary>
        private float CameraAboveGround()
        {
            var p = Camera.GlobalPosition;
            _camAboveGround = TryGetTerrainHeight(p, out float g) ? Mathf.Max(0f, p.Y - Mathf.Max(g, 0f)) : p.Y;
            return _camAboveGround;
        }

        // ================================================================== quality / queries / control

        /// <summary>Draw distances are given for the Tahiti scale and reduced for smaller worlds.</summary>
        private float VisibleFactor => WorldScale switch { ScalePreset.Tahiti => 1f, ScalePreset.X3 => 0.06f, _ => 0.03f };

        public void SetQuality(float splitFactor, float visibleDistance, float hexNear, float hexDraw, float detail, float waterDetail)
        {
            visibleDistance *= VisibleFactor;
            SplitFactor = splitFactor;
            HexNearDistance = hexNear;
            HexDrawDistance = hexDraw;
            foreach (var hm in new[] { HexGrassMaterial, HexSandMaterial })
            {
                hm?.SetShaderParameter("hex_fade_start", hexDraw * 0.65f);
                hm?.SetShaderParameter("hex_fade_end", hexDraw * 0.97f);
            }
            if (_quadtree != null)
            {
                _quadtree.SplitFactor = splitFactor * _nodeScale;
                _quadtree.VisibleDistance = Mathf.Min(visibleDistance, (float)_quadtree.RootSize * 1.5f);
            }
            VisibleDistance = visibleDistance;
            SetTerrainParam("detail_strength", detail);
            // Low / Medium: lite terrain shader (about half the reads per pixel); High: full shader.
            if (TerrainMaterial != null)
            {
                var want = GD.Load<Shader>(detail < 1f ? "res://addons/terraforge/game/shaders/terrain_lite.gdshader" : "res://addons/terraforge/game/shaders/terrain.gdshader");
                if (TerrainMaterial.Shader != want) TerrainMaterial.Shader = want;
                var wantHoles = GD.Load<Shader>(detail < 1f ? "res://addons/terraforge/game/shaders/terrain_lite_holes.gdshader" : "res://addons/terraforge/game/shaders/terrain_holes.gdshader");
                if (TerrainHolesMaterial != null && TerrainHolesMaterial.Shader != wantHoles) TerrainHolesMaterial.Shader = wantHoles;
            }
            if (Baker != null)
            {
                // Re-bake with the new settings (texture strength changes the colours).
                Baker.SplitFactor = splitFactor;
                Baker.SetEnabled(false);
                Baker.SetEnabled(detail < 1f && System.Environment.GetEnvironmentVariable("TD_NO_BAKE") != "1");
                if (Baker.Enabled) _quadtree?.RequestBakes();
            }
            if (_vegLayers != null) SetVegetationQuality(detail);
            // Photo ground textures in Medium / High; Low keeps the cheaper procedural colours.
            if (TerrainMaterial != null && _groundTextures)
            {
                SetTerrainParam("texture_strength", detail > 0f ? 1f : 0f);
                HexGrassMaterial?.SetShaderParameter("texture_strength", detail > 0f ? 1f : 0f);
                HexSandMaterial?.SetShaderParameter("texture_strength", detail > 0f ? 1f : 0f);
            }
            _waterMaterial?.SetShaderParameter("detail_strength", waterDetail);
            ConfigureEnvironment();
        }

        private TerrainSampler.Field _queryField;
        private double _queryX = double.MaxValue, _queryZ = double.MaxValue;

        /// <summary>Terrain height under a Godot position (evaluated directly from the terrain function).</summary>
        public bool TryGetTerrainHeight(Vector3 godotPos, out float height)
        {
            if (_reliefWait) { height = 0f; return false; }   // (the Île Mère's relief still being made)
            double x = godotPos.X + OriginX, z = -godotPos.Z + OriginZ;
            if (_queryField == null || Math.Abs(x - _queryX) > 400 || Math.Abs(z - _queryZ) > 400)
            {
                _queryField = TerrainSampler.GetField(x - 800, z - 800, x + 800, z + 800);
                _queryX = x; _queryZ = z;
            }
            height = TerrainSampler.Sample(_queryField, x, z, true, out _);
            return true;
        }

        // ================================================================== trial "squelette"

        private bool _reliefWait;

        /// <summary>What the loading screen says instead of its usual line (null: the usual one).</summary>
        public string LoadingText { get; private set; }

        /// <summary>While the Île Mère's relief is made: the loading screen's bar and line; true once it is there (the
        /// camera then placed as for a new world).</summary>
        private bool ReliefWaitOver()
        {
            if (TerrainSampler.ReliefTrialOn && SkeletonRelief.Pending)
            {
                float p = SkeletonRelief.Progress;
                InitialLoadProgress = 0.02f + 0.3f * p;
                // (the real island this world takes as its model, docs/essais/phase3.md section 2.19; the trial "jeu + réel"
                // wears the game's own island, 2.23)
                var m = SkeletonRelief.ModelFor(Seed.X, Seed.Y);
                LoadingText = GenExperiments.Piste >= 2 ? $"Relief de l'Île Mère (piste {GenExperiments.Piste}) : premier calcul, {p * 100f:0} %"
                            : GenExperiments.JeuReel ? $"Relief de l'Île Mère (jeu + réel) : premier calcul, {p * 100f:0} %"
                            : $"Relief de l'Île Mère{(m != null ? $" (modèle : {m.Name})" : "")} : premier calcul, {p * 100f:0} %";
                return false;
            }
            _reliefWait = false;
            LoadingText = null;
            _queryField = null;
            GD.Print(SkeletonRelief.LastError != null ? $"[relief] en échec : {SkeletonRelief.LastError}" : $"[relief] {SkeletonRelief.LastStats}");
            if (StartNearIsland) PlaceCameraNearIsland();
            return true;
        }

        /// <summary>The « Relief » button: the Île Mère's relief made like the real islands' (trial "squelette"), with
        /// its coast rugged or not (trial "découpe"), with the game's islands' charm or not (trial "spectaculaire"), the
        /// game's own worn as the real islands are (trial "jeu + réel"), or the game's own; kept for the next sessions;
        /// the world made again (a world of its own: its hunt, digs and map).</summary>
        public void SetReliefTrial(bool on, bool rugged = false, bool spectacle = false, bool jeuReel = false, int piste = 0)
        {
            TerrainSampler.Invalidate();   // (before the flags change: what is being made now is for the world before)
            GameSettings.ReliefTrial = on;
            GameSettings.ReliefRugged = on && rugged;
            GameSettings.ReliefSpectacle = on && spectacle;
            GameSettings.ReliefJeuReel = on && jeuReel;
            GameSettings.ReliefPiste = piste;
            GenExperiments.SetSquelette(on, rugged, spectacle, jeuReel, piste);
            RegenerateWorld();
            if (StartNearIsland) PlaceCameraNearIsland();
        }

        /// <summary>
        /// The relief picker's « Vider les caches » (v142; the player: « des conflits de cache ou je sais pas quoi en
        /// changeant de piste »): the terrain pieces, the rivers and the reliefs kept on the disk, for every world and every
        /// relief, deleted, and this world made again from nothing (its rivers worked out again: a minute or so).
        /// </summary>
        public void ClearWorldCaches()
        {
            TerrainSampler.Invalidate();   // (what is being made now is neither kept nor saved)
            int n = 0;
            foreach (var dir in new[] { NodeCache.Dir, HydroCache.Dir, SkeletonRelief.CacheDir })
            {
                if (string.IsNullOrEmpty(dir) || !System.IO.Directory.Exists(dir)) continue;
                foreach (var f in System.IO.Directory.EnumerateFiles(dir))
                {
                    try { System.IO.File.Delete(f); n++; }
                    catch (Exception) { /* in use: left */ }
                }
            }
            GD.Print($"[caches] {n} fichiers effacés (terrain, rivières, relief)");
            SkeletonRelief.Forget();
            RegenerateWorld();
            if (StartNearIsland) PlaceCameraNearIsland();
        }

        /// <summary>Probes: a given world, the camera brought near its start island as for a new world.</summary>
        public void NewWorld(int sx, int sz)
        {
            Seed = new Vector2(sx, sz);
            RegenerateWorld();
            if (StartNearIsland) PlaceCameraNearIsland();
        }

        public void NewRandomWorld()
        {
            var rng = new Random();
            Seed = new Vector2(rng.Next(1000, 99999), rng.Next(1000, 99999));
            RegenerateWorld();
            if (StartNearIsland) PlaceCameraNearIsland();
        }

        public void RegenerateWorld()
        {
            TerrainSampler.Invalidate();   // (the work still running for the world before is neither kept nor used)
            _generation++;
            _pending.Clear();
            ClearTerrainCollisions();
            _quadtree.Clear();
            _heightFieldJobRunning = false;
            _queryField = null;
            foreach (var v in _hydroVisuals.Values) v.Root?.QueueFree();
            _hydroVisuals.Clear();
            _hydroHidden.Clear();
            _hydroTileApply.Clear();
            ClearVegetation();
            ClearNature();
            _loadTime = 0;
            ApplyPreset();
            SetTerrainParam("beach_grass_blend", Params.beachGrassBlend);
            IslandSystem.UpdateSystemParams(Params, new WorldSeed(Seed.X, Seed.Y));
            TerrainSampler.Configure(_hScale, _vScale);
            InitialLoadDone = false;
            Native.Meshes(DisplayServer.GetName() != "headless");
            InitialLoadProgress = 0f;
            _reliefWait = false;
            LoadingText = null;
            // Force a new water depth map.
            _heightField = new TerrainHeightField(TerrainSampler.FloorDepth, _heightField.CellSize);
            _waterMaterial?.SetShaderParameter("heightfield", _heightField.Texture);
        }
    }
}
