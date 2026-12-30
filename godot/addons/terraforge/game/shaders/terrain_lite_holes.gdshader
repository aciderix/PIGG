// terrain_lite.gdshader for the tiles holding a dug hole (v129): the same, with the cut (discard) where the ground is
// dug.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

#define TERRAIN_LITE
#define DIG_HOLES
#include "res://addons/terraforge/game/shaders/terrain_body.gdshaderinc"
