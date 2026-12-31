using Godot;

namespace TerraForge.Logic
{
    /// <summary>
    /// World generation parameters (port of the Unity WorldParams).
    /// Defaults are the values serialized in the Unity SampleScene, so a fresh Godot project
    /// generates the same world as the Unity one.
    /// The generator only reads plain C# fields, so this resource is safe to read from worker threads.
    /// </summary>
    [Tool, GlobalClass]
    public partial class WorldParams : Resource
    {
        [ExportGroup("General Config")]
        [Export] public int gridSize = 300;
        [Export(PropertyHint.Range, "0,1,0.01")] public float oceanRatio = 0f;
        [Export(PropertyHint.Range, "0,1,0.01")] public float sandbankRatio = 0f;
        [Export(PropertyHint.Range, "1,10,0.1")] public float islandSeparation = 1f;
        [Export(PropertyHint.Range, "0.05,1,0.01")] public float islandDensity = 0.3f;

        [ExportGroup("Island Distribution")]
        [Export(PropertyHint.Range, "0,1,0.01")] public float smallIslandRatio = 0f;
        [Export(PropertyHint.Range, "0,1,0.01")] public float mediumIslandRatio = 0f;
        [Export(PropertyHint.Range, "0,1,0.01")] public float largeIslandRatio = 0f;
        [Export(PropertyHint.Range, "0,1,0.01")] public float megaIslandRatio = 1f;

        [ExportGroup("Small Islands")]
        [Export] public float small_radiusMin = 10.0f;
        [Export] public float small_radiusMax = 18.0f;
        [Export] public float small_stepHeightMin = 0.10f;
        [Export] public float small_stepHeightMax = 0.30f;
        [Export] public float small_beachScaleMin = 1.05f;
        [Export] public float small_beachScaleMax = 1.30f;
        [Export] public float small_heightGainMin = 1.05f;
        [Export] public float small_heightGainMax = 1.30f;
        [Export] public float small_bandContrastMin = 0.20f;
        [Export] public float small_bandContrastMax = 0.60f;
        [Export] public float small_shoreBlendMin = 0.60f;
        [Export] public float small_shoreBlendMax = 1.40f;
        [Export] public float small_noiseAmpMin = 0.8f;
        [Export] public float small_noiseAmpMax = 1.2f;
        [Export] public float small_mountainAmpMin = 0.30f;
        [Export] public float small_mountainAmpMax = 0.70f;
        [Export] public float small_mountainCountMin = 0;
        [Export] public float small_mountainCountMax = 3;
        [Export] public float small_mountainSigmaMin = 2.50f;
        [Export] public float small_mountainSigmaMax = 4.50f;
        [Export] public float small_mountainDeformMin = 0.15f;
        [Export] public float small_mountainDeformMax = 0.45f;
        [Export] public float small_vegetationHeightMin = 3.0f;
        [Export] public float small_vegetationHeightMax = 4.0f;

        [ExportGroup("Medium Islands")]
        [Export] public float medium_radiusMin = 18.0f;
        [Export] public float medium_radiusMax = 28.0f;
        [Export] public float medium_stepHeightMin = 0.15f;
        [Export] public float medium_stepHeightMax = 0.40f;
        [Export] public float medium_beachScaleMin = 1.10f;
        [Export] public float medium_beachScaleMax = 1.40f;
        [Export] public float medium_heightGainMin = 1.10f;
        [Export] public float medium_heightGainMax = 1.50f;
        [Export] public float medium_bandContrastMin = 0.30f;
        [Export] public float medium_bandContrastMax = 0.80f;
        [Export] public float medium_shoreBlendMin = 0.80f;
        [Export] public float medium_shoreBlendMax = 1.80f;
        [Export] public float medium_noiseAmpMin = 1.0f;
        [Export] public float medium_noiseAmpMax = 1.5f;
        [Export] public float medium_mountainAmpMin = 0.60f;
        [Export] public float medium_mountainAmpMax = 1.20f;
        [Export] public float medium_mountainCountMin = 2;
        [Export] public float medium_mountainCountMax = 5;
        [Export] public float medium_mountainSigmaMin = 3.50f;
        [Export] public float medium_mountainSigmaMax = 6.00f;
        [Export] public float medium_mountainDeformMin = 0.20f;
        [Export] public float medium_mountainDeformMax = 0.60f;
        [Export] public float medium_vegetationHeightMin = 4.0f;
        [Export] public float medium_vegetationHeightMax = 6.0f;

        [ExportGroup("Large Islands")]
        [Export] public float large_radiusMin = 25.0f;
        [Export] public float large_radiusMax = 35.0f;
        [Export] public float large_stepHeightMin = 0.20f;
        [Export] public float large_stepHeightMax = 0.50f;
        [Export] public float large_beachScaleMin = 1.15f;
        [Export] public float large_beachScaleMax = 1.50f;
        [Export] public float large_heightGainMin = 1.15f;
        [Export] public float large_heightGainMax = 1.60f;
        [Export] public float large_bandContrastMin = 0.40f;
        [Export] public float large_bandContrastMax = 1.00f;
        [Export] public float large_shoreBlendMin = 1.00f;
        [Export] public float large_shoreBlendMax = 2.00f;
        [Export] public float large_noiseAmpMin = 1.2f;
        [Export] public float large_noiseAmpMax = 1.8f;
        [Export] public float large_mountainAmpMin = 0.80f;
        [Export] public float large_mountainAmpMax = 1.40f;
        [Export] public float large_mountainCountMin = 4;
        [Export] public float large_mountainCountMax = 7;
        [Export] public float large_mountainSigmaMin = 4.50f;
        [Export] public float large_mountainSigmaMax = 7.50f;
        [Export] public float large_mountainDeformMin = 0.25f;
        [Export] public float large_mountainDeformMax = 0.70f;
        [Export] public float large_vegetationHeightMin = 6.0f;
        [Export] public float large_vegetationHeightMax = 9.0f;

        [ExportGroup("Mega Islands")]
        [Export] public float mega_radiusMin = 30.0f;
        [Export] public float mega_radiusMax = 45.0f;
        [Export] public float mega_stepHeightMin = 0.25f;
        [Export] public float mega_stepHeightMax = 0.60f;
        [Export] public float mega_beachScaleMin = 1.20f;
        [Export] public float mega_beachScaleMax = 1.60f;
        [Export] public float mega_heightGainMin = 1.20f;
        [Export] public float mega_heightGainMax = 1.80f;
        [Export] public float mega_bandContrastMin = 0.50f;
        [Export] public float mega_bandContrastMax = 1.20f;
        [Export] public float mega_shoreBlendMin = 1.20f;
        [Export] public float mega_shoreBlendMax = 2.20f;
        [Export] public float mega_noiseAmpMin = 1.5f;
        [Export] public float mega_noiseAmpMax = 2.0f;
        [Export] public float mega_mountainAmpMin = 1.00f;
        [Export] public float mega_mountainAmpMax = 2f;
        [Export] public float mega_mountainCountMin = 5;
        [Export] public float mega_mountainCountMax = 10;
        [Export] public float mega_mountainSigmaMin = 5.50f;
        [Export] public float mega_mountainSigmaMax = 9.00f;
        [Export] public float mega_mountainDeformMin = 0.30f;
        [Export] public float mega_mountainDeformMax = 0.80f;
        [Export] public float mega_vegetationHeightMin = 10.0f;
        [Export] public float mega_vegetationHeightMax = 30.0f;

        [ExportGroup("Visual")]
        [Export] public bool edges = false;
        public float hexR = 1f;
        public float hexGap = 0.08f;
        [Export] public float maxSlope = 0.45f;
        [Export] public float grassThresh = 0.65f;
        [Export] public float beachGrassBlend = 0.90f;

        [ExportGroup("Fractal Noise (Organic)")]
        [Export] public bool fractalNoiseEnabled = true;
        [Export] public int fractalNoiseOctaves = 4;
        [Export] public float fractalNoiseScale = 0.4f;
        [Export] public float fractalNoiseLacunarity = 2.0f;
        [Export] public float fractalNoisePersistence = 0.5f;
        [Export] public float fractalNoiseAmplitude = 0.15f;
        [Export] public float fractalNoiseUnderwaterSmoothness = 0.8f;

        [ExportGroup("Ridged Noise (Mountains)")]
        [Export] public bool ridgedEnabled = true;
        [Export] public float ridgedScale = 0.08f;
        [Export] public float ridgedH = 0.9f;
        [Export] public int ridgedOctaves = 5;
        [Export] public float ridgedOffset = 1.0f;
        [Export] public float ridgedGain = 0.9f;
        [Export] public float ridgedIntensity = 1.8f;

        [ExportGroup("Render")]
        [Export] public float chunkRenderDistance = 250f;
    }
}
