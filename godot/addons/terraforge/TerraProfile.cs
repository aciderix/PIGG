using Godot;
using System;
using System.Reflection;
using System.Text.Json;
using System.Collections.Generic;
using TerraForge.Logic;

// Shared by the editor inspector and the runtime API. Only the data resource
// runs in the editor, never the scene's generation or rendering scripts.
[Tool]
public partial class TerraProfile : RefCounted
{
    public WorldParams Settings { get; private set; }
    public Vector2 Seed { get; private set; }
    public int Scale { get; private set; }
    public int Relief { get; private set; }

    private static IEnumerable<FieldInfo> Fields()
    {
        foreach (var f in typeof(WorldParams).GetFields(BindingFlags.Instance | BindingFlags.Public))
            if (f.GetCustomAttribute<ExportAttribute>() != null) yield return f;
    }

    public string Encode(WorldParams settings, Vector2 seed, int scale, int relief)
    {
        var values = new Dictionary<string, object>();
        foreach (var f in Fields()) values[f.Name] = f.GetValue(settings);
        return JsonSerializer.Serialize(new {
            version = 162, seed = new [] { seed.X, seed.Y },
            scale, relief, @params = values
        });
    }

    // Reject invalid or incomplete profiles before touching the active world.
    public string Decode(string json)
    {
        try
        {
            using var doc = JsonDocument.Parse(json);
            var root = doc.RootElement;
            if (root.GetProperty("version").GetDouble() != 162) return "Profil v162 attendu.";
            double scale = root.GetProperty("scale").GetDouble();
            if (scale != (int)scale || scale is < 0 or > 2) return "Échelle inconnue.";
            double requested = root.GetProperty("relief").GetDouble();
            int relief = (int)requested;
            if (requested != relief) return "Relief inconnu.";
            if (relief < 0 || relief > 5) return "Relief inconnu.";
            var seed = root.GetProperty("seed");
            if (seed.GetArrayLength() != 2) return "Graine invalide.";
            var point = new Vector2(seed[0].GetSingle(), seed[1].GetSingle());
            if (!point.IsFinite() || Godot.Mathf.Max(Godot.Mathf.Abs(point.X), Godot.Mathf.Abs(point.Y)) > 16777216) return "Graine hors limites.";
            var parameters = new WorldParams();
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
            Settings = parameters;
            Scale = (int)scale;
            Relief = relief;
            Seed = point;
            return "";
        }
        catch (Exception e) when (e is JsonException or InvalidOperationException or KeyNotFoundException or FormatException or IndexOutOfRangeException)
        {
            return "Profil v162 incomplet ou invalide. " + e.Message;
        }
    }
}
