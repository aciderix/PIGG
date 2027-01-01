using Godot;
using TerraForge.Logic;

namespace TerraForge.World;

public partial class WorldManager
{
    // Distant rivers can still reshape terrain after the initial loading screen.
    public bool PreviewHydrologyReady() => HydrologySystem.PendingCount == 0 && HydrologySystem.Completed.IsEmpty;

    // Called only by the isolated preview process. The dummy rendering server
    // can't read a MultiMesh buffer back. Preserve the active bins, including
    // the per-instance ground normals, from the generator's own CPU buffers.
    public void CapturePreviewInstances()
    {
        foreach (var patch in _vegPatches.Values)
        foreach (var set in patch.Sets)
        {
            if (set.Bufs == null) continue;
            for (int i = 0; i < set.Lods.Length; ++i)
            {
                var count = set.Lods[i].VisibleInstanceCount;
                if (count < 1 || set.Bufs[i] == null) continue;
                var (a, b, c, d) = LodBand(patch.Layer, i, set.Lods.Length);
                set.Nodes[i].SetMeta("preview_buffer", set.Bufs[i][..(count * 16)]);
                set.Nodes[i].SetMeta("preview_fade", new Vector4(a, b, c, d));
            }
        }
        // Headless Godot has no GPU copy of the active colour correction LUT.
        if (_gradeTex != null && Environment.Environment.AdjustmentColorCorrection == _gradeTex)
            SetMeta("preview_grade", GradeSlices(_gradeShownA, _gradeShownB, _gradeShownT));
        if (ForestClimate.On && ForestClimate.Wet != null)
        {
            var n = ForestClimate.N;
            SetMeta("preview_climate", Image.CreateFromData(n, n, false, Image.Format.L8, ForestClimate.Wet));
            SetMeta("preview_rect", _climateRectSent);
        }
    }
}
