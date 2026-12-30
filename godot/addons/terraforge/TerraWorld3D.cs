using Godot;
using System;
using System.Reflection;
using System.Text.Json;
using System.Collections.Generic;
using TreasureDigger.World;
using TreasureDigger.Logic;
using TreasureDigger.Player;

public partial class TerraWorld3D : Node3D
{
    [Signal] public delegate void GenerationStartedEventHandler();
    [Signal] public delegate void LandscapeReadyEventHandler();
    [Signal] public delegate void ProgressChangedEventHandler(float progress);

    [ExportGroup("Lumière")]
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
        GD.Print($"TerraForge | seed {world.SeedLabel} | {world.Relief} | Rust {Native.On} {Native.Why} | albedo {world.GroundLayers("ground_albedo")} | normal {world.GroundLayers("ground_normal")}");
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
        GD.Print($"TerraForge | chunks {world.ChunksLoaded} | Rust {Native.On} | stops {Native.Stops} | landscape only {world.LandscapeOnly()}");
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
    public float HeightAt(double x, double z)
    {
        var world = World;
        var pos = new Vector3((float)(x - world.OriginX), 0, (float)(world.OriginZ - z));
        return world.TryGetTerrainHeight(pos, out float h) ? h : float.NaN;
    }

    public void SetView(double x, double y, double z, float yaw, float pitch)
    {
        var world = World;
        ((CameraController)world.Camera).SetView(
            new Vector3((float)(x - world.OriginX), (float)y, (float)(world.OriginZ - z)), yaw, pitch);
    }
    private static IEnumerable<FieldInfo> Fields()
    {
        foreach (var f in typeof(WorldParams).GetFields(BindingFlags.Instance | BindingFlags.Public))
            if (f.GetCustomAttribute<ExportAttribute>() != null) yield return f;
    }

    public string ExportProfile()
    {
        var world = World;
        var values = new Dictionary<string, object>();
        foreach (var f in Fields()) values[f.Name] = f.GetValue(world.Params);
        return JsonSerializer.Serialize(new {
            version = 162, seed = new [] { world.Seed.X, world.Seed.Y },
            scale = (int)world.WorldScale, relief = (int)world.Relief, @params = values
        });
    }

    // Reject invalid or incomplete profiles before touching the active world.
    // Scale changes require a new scene: the v162 quadtree is created once.
    public string ImportProfile(string json)
    {
        try
        {
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            if (root.GetProperty("version").GetDouble() != 162) return "Profil v162 attendu.";
            if (root.GetProperty("scale").GetDouble() != (int)World.WorldScale)
                return "Choisissez l’échelle du profil dans WorldManager avant de lancer la scène.";
            double requested = root.GetProperty("relief").GetDouble();
            int relief = (int)requested;
            if (requested != relief) return "Relief inconnu.";
            if (relief < 0 || relief > 5) return "Relief inconnu.";
            var seed = root.GetProperty("seed");
            var point = new Vector2(seed[0].GetSingle(), seed[1].GetSingle());
            if (!point.IsFinite() || Godot.Mathf.Max(Godot.Mathf.Abs(point.X), Godot.Mathf.Abs(point.Y)) > 16777216) return "Graine hors limites.";
            using var parameters = new WorldParams();
            var values = root.GetProperty("params");
            foreach (var f in Fields())
            {
                var value = values.GetProperty(f.Name);
                if (f.FieldType == typeof(bool)) f.SetValue(parameters, value.GetBoolean());
                else
                {
                    float v = value.GetSingle();
                    if (!float.IsFinite(v) || v < 0 || v > 10000) return f.Name;
                    if (f.Name.EndsWith("Min") && v > values.GetProperty(f.Name[..^3]+"Max").GetSingle()) return f.Name;
                    if (f.Name.EndsWith("Ratio") && v > 1) return f.Name;
                    if ((f.Name.Contains("radius") || f.Name.Contains("Sigma") || f.Name.Contains("Scale") || f.Name.Contains("stepHeight")) && v <= 0) return f.Name;
                    if (f.FieldType == typeof(int)) { if (v != (int)v) return f.Name; f.SetValue(parameters, (int)v); }
                    else f.SetValue(parameters, v);
                }
            }
            if (parameters.gridSize is < 2 or > 1000 || parameters.islandSeparation is < 1 or > 10 ||
                parameters.islandDensity is < 0.05f or > 1 || parameters.fractalNoiseOctaves is < 1 or > 16 ||
                parameters.ridgedOctaves is < 1 or > 16) return "Paramètres de génération hors limites.";
            World.Relief = (WorldManager.ReliefMode)relief;
            Generate(point, parameters);
            return "";
        }
        catch (Exception e) when (e is JsonException or InvalidOperationException or KeyNotFoundException or FormatException or IndexOutOfRangeException)
        {
            return "Profil v162 incomplet ou invalide. " + e.Message;
        }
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
