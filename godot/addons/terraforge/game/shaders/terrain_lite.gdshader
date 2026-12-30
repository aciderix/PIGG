// Mobile variant of terrain.gdshader (qualities Low / Medium): same look from a normal viewing
// distance, about half the texture and noise reads per pixel. See terrain_body.gdshaderinc.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

#define TERRAIN_LITE
#include "res://addons/terraforge/game/shaders/terrain_body.gdshaderinc"
