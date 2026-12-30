// Terrain: same material logic as the Unity TerrainShaderURP (sand / grass / rock / underwater,
// beach line, rock line, slope rules) with a realistic palette:
//  * forest canopy, meadow patches, wet sand at the waterline, micro-relief close to the camera;
//  * baked horizon occlusion (vertex color) + sky ambient + shadows + moving cloud shadows.
// Seamless: noise is evaluated in WORLD space (Unity used chunk-local coordinates, which restarted
// the pattern at every chunk border) and the island parameters come per vertex (UV / UV2).
// h_scale / v_scale: the Unity generator is scaled up; vertical thresholds come pre-scaled per vertex,
// large-scale noise frequencies are divided by the scale, texture detail stays at real size.
// Mobile cost control:
//  * 4 noise fields per texture fetch (RGBA lattice), smoothstep-shifted bilinear trick;
//  * noise octaves smaller than a pixel are skipped (no fetch) and replaced by their mean.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

#include "res://addons/terraforge/game/shaders/terrain_body.gdshaderinc"
