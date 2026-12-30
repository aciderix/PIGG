using System.Collections.Generic;
using Godot;

namespace TreasureDigger.World
{
    public partial class WorldManager
    {
        public static bool OcclusionOn = System.Environment.GetEnvironmentVariable("TD_OCCLUSION") != "0";

        /// <summary>Occluder triangles in the scene (perf log, probes).</summary>
        public int OccluderTris { get; private set; }

        /// <summary>Rays a worker thread casts each frame into the occlusion buffer (Godot's 512 by default): the v131 report,
        /// the phone's render preparation 9.1 ms an image against 4.3 without the masking (v132: 256, TD_OCCLUSION_RAYS).</summary>
        public static int OcclusionRays = int.TryParse(System.Environment.GetEnvironmentVariable("TD_OCCLUSION_RAYS"), out int r) ? r : 256;

        private void SetupOcclusion()
        {
            GetViewport().UseOcclusionCulling = OcclusionOn;
            RenderingServer.ViewportSetOcclusionRaysPerThread(OcclusionRays);
        }

        /// <summary>The benchmark's switch: what the masking saves (or costs) on the phone.</summary>
        public void SetOcclusion(bool on) => GetViewport().UseOcclusionCulling = on && OcclusionOn;

        /// <summary>The benchmark's « Sans masquage par le relief »: the buildings' occluders only.</summary>
        public void SetReliefOcclusion(bool on) => _quadtree?.SetReliefOccluders(on);

        /// <summary>Probes and the perf log: the places' occluder triangles, the terrain nodes with theirs.</summary>
        public string OcclusionStats => $"masquage {(GetViewport().UseOcclusionCulling ? "oui" : "non")} : {OccluderTris / 1000} k triangles de bâtiments, {_quadtree?.ReliefOccluderNodes ?? 0} morceaux de relief";

    }
}
