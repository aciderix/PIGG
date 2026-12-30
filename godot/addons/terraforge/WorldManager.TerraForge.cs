using Godot;
using TreasureDigger.Logic;

namespace TreasureDigger.World;

public partial class WorldManager
{
    public enum ReliefMode { Jeu, Piste1, Piste2, Piste3, JeuReel, Reel }
    [ExportGroup("TerraForge")]
    [Export] public ReliefMode Relief = ReliefMode.Piste2;
    [Export] public GraphicsQuality.Level StartQuality = GraphicsQuality.Level.High;
    [Export] public bool UseRust = true;
    [Export(PropertyHint.Range, "0,3,1")] public int ForestMode;
    [Export(PropertyHint.Range, "0,1,0.01")] public float GroundStrength = 1;

    private void SelectRelief() => GenExperiments.SetSquelette(
        Relief is ReliefMode.JeuReel or ReliefMode.Reel,
        jeuReel: Relief == ReliefMode.JeuReel, piste: (int)Relief <= 3 ? (int)Relief : 0);

    public void RebuildLandscape()
    {
        SelectRelief();
        RegenerateWorld();
        if (StartNearIsland) PlaceCameraNearIsland();
    }

    public bool LandscapeOnly() => !HasNode("Places") &&
        !HasNode("Hexagons") && HexPrismMesh == null;

    public int GroundLayers(string key) =>
        (TerrainMaterial.GetShaderParameter(key).AsGodotObject() as TextureLayered)?.GetLayers() ?? 0;
}
