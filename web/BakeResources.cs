// Editor-only helper compiled in the staging project and excluded from the addon.
using Godot;
using System.IO;
using System.Reflection;
using System.Linq;
using System.Collections.Generic;
using System.Text.Json;
using TreasureDigger.Logic;
using TreasureDigger.Logic.Settlements;

namespace TreasureDigger.World;

public partial class WorldManager
{
    // Sample the original C# lighting curve every quarter second of daytime.
    // The browser interpolates these frames and the same 32³ colour tables.
    private void BakeDay(string path)
    {
        using var output = new BinaryWriter(File.Create(Path.Combine(path, "day.bin")));
        var grades = DayKeys.Select(k => FindLook(k.Look)).Distinct().ToList();
        output.Write(grades.Count);
        foreach (var grade in grades)
        {
            output.Write(grade.Graded);
            output.Write(GradeBytes(grade));
        }
        void V(Vector3 v) { output.Write(v.X); output.Write(v.Y); output.Write(v.Z); }
        void C(Color c) => V(new Vector3(c.R, c.G, c.B));
        const int steps = 240;
        output.Write(steps);
        for (int i = 0; i < steps * 24; i++)
        {
            var l = DayLook((double)i / steps);
            V(l.LightDir); C(l.SunColor); output.Write(l.SunEnergy);
            output.Write(l.Exposure); output.Write(l.White);
            output.Write(l.Saturation); output.Write(l.Contrast); output.Write(l.Brightness);
            output.Write(l.AmbientEnergy); output.Write(l.GlowIntensity); output.Write(l.GlowBloom);
            C(l.FogColor);
            output.Write(Godot.Mathf.Max(300f, VisibleDistance * 0.05f) * l.FogBegin);
            output.Write(VisibleDistance * 1.25f * l.FogEnd);
            output.Write(l.FogDensity); output.Write(l.FogAerial); output.Write(l.FogSunScatter);
            V(l.SkySun); C(l.Zenith); C(l.Horizon); C(l.Ground);
            C(l.SunGlowColor); output.Write(l.SunGlow); output.Write(l.CloudCoverage);
            C(l.CloudLight); C(l.CloudShade); output.Write(l.Stars);
            output.Write(l.Sunset); C(l.SunsetColor);
            output.Write(l.SunDiscStrength); C(l.SunDiscColor); V(l.MoonDiscDir);
            output.Write(l.MoonDiscStrength);
            output.Write((float)grades.IndexOf(_gradeA));
            output.Write((float)grades.IndexOf(_gradeB));
            output.Write(_gradeT);
        }
        DayLook(9.5);
    }

    public void BakeWebResources()
    {
        const string output = "res://v162/";
        string path = ProjectSettings.GlobalizePath(output);
        BakeDay(path);
        var species = new Native.Out(4096);
        Native.P_List_Ref_VegSpecies(ref species, VegSpeciesList);
        File.WriteAllBytes(Path.Combine(path,"species.bin"), species.B[..species.N]);
        var opts = new Native.Out(64);
        opts.Bool(IslandHydrology.TrialRivers);
        opts.Bool(RealProportions.On);
        opts.Bool(RichDecor.On);
        opts.Bool(ForestClimate.On);
        opts.Bool(VegetationPlacement.RealForests);
        opts.Bool(VegetationPlacement.Stands);
        opts.F32(VegetationPlacement.TreeDensity);
        opts.Bool(BlendworksTrial);
        File.WriteAllBytes(Path.Combine(path,"options.bin"), opts.B[..opts.N]);

        // NaturePlacement shares the game's mesh library with the settlements.
        // Export the same wire message as TownKit.Prepare, before MegaPack is appended.
        if (!TownKit.Prepare()) throw new IOException("Missing nature kit");
        T Kit<T>(string field) => (T)typeof(TownKit).GetField(field, BindingFlags.NonPublic | BindingFlags.Static).GetValue(null);
        int count = Kit<int>("_kitCount");
        var index = Kit<Dictionary<string,int>>("_index").Where(p => p.Value < count).ToDictionary();
        var pieces = Kit<List<TownKit.Piece[]>>("_data").GetRange(0, count);
        var kit = new Native.Out(4096);
        Native.P_Dict_Str_i32(ref kit, index);
        Native.P_List_Arr_Ref_TownKit_Piece(ref kit, pieces);
        File.WriteAllBytes(Path.Combine(path,"kit.bin"), kit.B[..kit.N]);
        void SaveMaterial(string key, Material material)
        {
            if (ResourceSaver.Save(material, output+key+".res", ResourceSaver.SaverFlags.Compress) != Error.Ok)
                throw new IOException(key);
        }
        SaveMaterial("wild", TownKit.WildMaterial);
        SaveMaterial("glass", TownKit.GlassMaterial);
        SaveMaterial("flora", MegaPack.FloraWild);
        var layers = new List<object>();
        foreach (var layer in _vegLayers)
        {
            if (layer.Index >= VegetationPlacement.PropLayer && NoProps && !BlendworksTrial) continue;
            layers.Add(new {id = layer.Index, size = layer.PatchSize, spacing = layer.Spacing,
                range = layer.Range * RangeScale(layer)});
        }
        var variants = new Dictionary<string,object>();
        for (int s = 0; s < _vegMeshes.Length; s++)
        {
            var sp = VegSpeciesList[s];
            if (sp.Layer >= VegetationPlacement.PropLayer && NoProps && !BlendworksTrial) continue;
            for (int v = 0; v < _vegMeshes[s].Length; v++)
            {
                var files = new List<object>();
                var meshes = _vegMeshes[s][v];
                for (int l = 0; l < meshes.Length; l++)
                {
                    if (meshes[l] == null) continue;
                    string file = $"{output}veg_{s}_{v}_{l}.res";
                    var (a,b,c,d) = LodBand(_vegLayers[sp.Layer], l, meshes.Length);
                    var mesh = (Mesh)meshes[l].Duplicate(true);
                    for (int i = 0; i < mesh.GetSurfaceCount(); i++)
                    {
                        if (mesh.SurfaceGetMaterial(i) is not ShaderMaterial m) continue;
                        var copy = (ShaderMaterial)m.Duplicate();
                        copy.SetShaderParameter("lod_fade",new Vector4(a,b,c,d));
                        mesh.SurfaceSetMaterial(i, copy);
                    }
                    if (ResourceSaver.Save(mesh,file,ResourceSaver.SaverFlags.Compress) != Error.Ok)
                        throw new IOException(file);
                    files.Add(new {file, tilt = sp.Tilt, stretch = sp.Stretch, roll = sp.Roll, spin = sp.Spin, fade = new[] {a,b,c,d}, shadow = l == 0 &&
                        (sp.Layer == 1 || sp.Layer == 2 || sp.Layer == 7 && PropShadows)});
                }
                variants[$"{s}_{v}"] = files;
            }
        }
        File.WriteAllText(Path.Combine(path,"plants.json"),JsonSerializer.Serialize(new {layers,variants,rangeScale = _vegRangeScale, wild = NatureWanted}));
    }
}
