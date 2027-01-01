using Godot;
using System;
using TerraForge.World;
using TerraForge.Logic;
using TerraForge.Player;

public partial class TerraWorld3D : Node3D
{
    [Signal] public delegate void GenerationStartedEventHandler();
    [Signal] public delegate void LandscapeReadyEventHandler();
    [Signal] public delegate void ProgressChangedEventHandler(float progress);

    [ExportGroup("Lighting / Lumière")]
    [Export] public bool OverrideTime { get; set; }
    [Export(PropertyHint.Range, "0,24,0.01")] public float Hour { get; set; } = 9.5f;
    [Export] public bool FreezeTime { get; set; }

    public WorldManager World => GetNode<WorldManager>("WorldManager");
    private bool ready;
    private float lastProgress = -1;

    public override void _Ready()
    {
        var world = World;
        if (OverrideTime) world.SetHour(Hour, FreezeTime, false);
        if (world.ForestMode != world.CanopyMode) world.SetCanopy(world.ForestMode);
        if (world.GroundStrength != 1) world.SetTerrainParam("texture_strength", world.GroundStrength);
        GD.Print($"PIGG | seed {world.SeedLabel} | {world.Relief} | Rust {Native.On} {Native.Why} | albedo {world.GroundLayers("ground_albedo")} | normal {world.GroundLayers("ground_normal")}");
        EmitSignal(SignalName.GenerationStarted);
    }

    public override void _Process(double delta)
    {
        var world = World;
        if (ready && !world.InitialLoadDone)
        {
            ready = false;
            lastProgress = -1;
            EmitSignal(SignalName.GenerationStarted);
        }
        if (lastProgress != world.InitialLoadProgress)
        {
            lastProgress = world.InitialLoadProgress;
            EmitSignal(SignalName.ProgressChanged, lastProgress);
        }
        if (ready || !world.InitialLoadDone) return;
        ready = true;
        GD.Print($"PIGG | chunks {world.ChunksLoaded} | Rust {Native.On} | stops {Native.Stops} | landscape only {world.LandscapeOnly()}");
        EmitSignal(SignalName.LandscapeReady);
    }

    public void Generate(Vector2 seed, WorldParams parameters)
    {
        var world = World;
        world.Preset = WorldManager.WorldPreset.Custom;
        world.Seed = seed;
        world.Params = (WorldParams)parameters.Duplicate();
        world.RebuildLandscape();
    }

    public bool IsLoaded() => World.InitialLoadDone;
    public bool IsNative() => Native.On;
    public long EngineStops() => Native.Stops;

    // World positions follow the game's X/Z convention, independent of the floating origin.
    public Vector3 ToGodotPosition(double x, double y, double z) => LocalPoint(World, x, y, z);

    private static Vector3 LocalPoint(WorldManager world, double x, double y, double z) =>
        new((float)(x - world.OriginX), (float)y, (float)(world.OriginZ - z));

    public double[] ToWorldPosition(Vector3 position)
    {
        var world = World;
        return new[] { world.OriginX + position.X, (double)position.Y, world.OriginZ - position.Z };
    }

    public float HeightAt(double x, double z)
    {
        var world = World;
        var pos = LocalPoint(world, x, 0, z);
        return world.TryGetTerrainHeight(pos, out float h) ? h : float.NaN;
    }

    public void SetView(double x, double y, double z, float yaw, float pitch)
    {
        var world = World;
        ((CameraController)world.Camera).SetView(
            LocalPoint(world, x, y, z), yaw, pitch);
    }

    public string ExportProfile()
    {
        using var profile = new TerraProfile();
        return profile.Encode(World.Params, World.Seed, (int)World.WorldScale, (int)World.Relief);
    }

    public string ImportProfile(string json)
    {
        using var profile = new TerraProfile();
        string error = profile.Decode(json);
        if (error.Length != 0) return error;
        // The v162 quadtree is constructed once, at scene startup.
        if (profile.Scale != (int)World.WorldScale)
            return TerraProfile.Localize("Choisissez l’échelle du profil dans WorldManager avant de lancer la scène.",
                "Select the profile scale in WorldManager before running the scene.");
        World.Relief = (WorldManager.ReliefMode)profile.Relief;
        Generate(profile.Seed, profile.Settings);
        return "";
    }

    public float[] SampleGrid(double x, double z, int width, int depth, double spacing)
    {
        if (!IsLoaded() || width is < 1 or > 2048 || depth is < 1 or > 2048 ||
            !double.IsFinite(spacing) || spacing <= 0 || !double.IsFinite(x) || !double.IsFinite(z))
            return Array.Empty<float>();
        var output = new float[width * depth];
        for (int j = 0; j < depth; j++)
            for (int i = 0; i < width; i++)
                output[j * width + i] = HeightAt(x + i * spacing, z + j * spacing);
        return output;
    }
}
