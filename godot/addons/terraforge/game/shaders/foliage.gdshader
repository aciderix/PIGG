// Leaves, grass clumps and far-LOD crossed planes (MultiMesh instances).
//  * alpha scissor (opaque pipeline, writes depth: no sorting, no blending);
//  * gentle wind sway growing with the height above the plant's base;
//  * grass shrinks into the ground with distance (no popping, no alpha fade);
//  * Earth curvature like the terrain; grass normals point up (lit like the ground under it).
shader_type spatial;
render_mode cull_disabled, diffuse_lambert, specular_disabled, world_vertex_coords;
#include "res://addons/terraforge/game/shaders/foliage_body.gdshaderinc"
