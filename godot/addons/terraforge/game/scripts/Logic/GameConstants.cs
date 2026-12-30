namespace TreasureDigger.Logic
{
    /// <summary>Same values as the Unity GameConstants (Unity world units == Godot meters).</summary>
    public static class GameConstants
    {
        // Terrain generation
        public const float TERRAIN_SIZE = 100f;
        public const float SEA_LEVEL = 0f;
        public const int GRID_RES = 128;
        public const float OCEAN_FLOOR_DEPTH = -2.0f;

        // Smoothing (kept for parity, the original pipeline skips smoothing)
        public const float SEA_THRESHOLD = 0.15f;
        public const int SMOOTHING_ITERATIONS = 3;
        public const float SMOOTHING_FACTOR = 0.5f;

        // Hexagon tiles
        public const int MAX_HEX_PER_CHUNK = 5000;
        public const float SAND_TILE_SAFETY_MARGIN = 0.1f;
        public const float HEX_VERTICAL_OFFSET = 0.03f;
        public const float MAX_HEX_HEIGHT = 5.0f;
        public const float MAX_HEX_HEIGHT_VARIATION = 0.25f;

        // Rendering
        public const float CHUNK_CHECK_INTERVAL = 0.25f; // seconds
        public const float CAMERA_MIN_HEIGHT = 0.5f;
        public const float WATER_DISC_RADIUS = 2000f;
    }
}
