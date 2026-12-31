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

    internal static string Localize(string fr, string en)
    {
        var language = Engine.IsEditorHint() ? TranslationServer.GetToolLocale() : TranslationServer.GetLocale();
        return language.StartsWith("fr", StringComparison.OrdinalIgnoreCase) ? fr : en;
    }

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
            if (root.GetProperty("version").GetDouble() != 162) return Localize("Profil v162 attendu.", "Expected a v162 profile.");
            double scale = root.GetProperty("scale").GetDouble();
            if (scale != (int)scale || scale is < 0 or > 2) return Localize("Échelle inconnue.", "Unknown scale.");
            double requested = root.GetProperty("relief").GetDouble();
            int relief = (int)requested;
            if (requested != relief) return Localize("Relief inconnu.", "Unknown landform.");
            if (relief < 0 || relief > 5) return Localize("Relief inconnu.", "Unknown landform.");
            var seed = root.GetProperty("seed");
            if (seed.GetArrayLength() != 2) return Localize("Graine invalide.", "Invalid seed.");
            var point = new Vector2(seed[0].GetSingle(), seed[1].GetSingle());
            if (!point.IsFinite() || Godot.Mathf.Max(Godot.Mathf.Abs(point.X), Godot.Mathf.Abs(point.Y)) > 16777216) return Localize("Graine hors limites.", "Seed out of range.");
            var parameters = new WorldParams();
            var values = root.GetProperty("params");
            foreach (var f in Fields())
            {
                var value = values.GetProperty(f.Name);
                if (f.FieldType == typeof(bool)) f.SetValue(parameters, value.GetBoolean());
                else
                {
                    float v = value.GetSingle();
                    if (!float.IsFinite(v) || v < 0 || v > 10000) return Localize("Valeur invalide · ", "Invalid value · ") + f.Name;
                    if (f.Name.EndsWith("Min") && v > values.GetProperty(f.Name[..^3]+"Max").GetSingle()) return Localize("Valeur invalide · ", "Invalid value · ") + f.Name;
                    if (f.Name.EndsWith("Ratio") && v > 1) return Localize("Valeur invalide · ", "Invalid value · ") + f.Name;
                    if ((f.Name.Contains("radius") || f.Name.Contains("Sigma") || f.Name.Contains("Scale") || f.Name.Contains("stepHeight")) && v <= 0) return Localize("Valeur invalide · ", "Invalid value · ") + f.Name;
                    if (f.FieldType == typeof(int)) { if (v != (int)v) return Localize("Valeur invalide · ", "Invalid value · ") + f.Name; f.SetValue(parameters, (int)v); }
                    else f.SetValue(parameters, v);
                }
            }
            if (parameters.gridSize is < 2 or > 1000 || parameters.islandSeparation is < 1 or > 10 ||
                parameters.islandDensity is < 0.05f or > 1 || parameters.fractalNoiseOctaves is < 1 or > 16 ||
                parameters.ridgedOctaves is < 1 or > 16) return Localize("Paramètres de génération hors limites.", "Generation parameters out of range.");
            Settings = parameters;
            Scale = (int)scale;
            Relief = relief;
            Seed = point;
            return "";
        }
        catch (Exception e) when (e is JsonException or InvalidOperationException or KeyNotFoundException or FormatException or IndexOutOfRangeException)
        {
            return Localize("Profil v162 incomplet ou invalide.", "Invalid or incomplete v162 profile.");
        }
    }
}
