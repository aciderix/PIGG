// The trees' leaves in the forest trial's modes (v151): foliage.gdshader without the sun's shadow, as their impostors
// (foliage_impostor.gdshader). The leaf cards shadowed one another and themselves, their light() then not run for the sun
// (the mobile renderer skips it where the shadow is full): the near trees lit by the blue sky alone, dark teal or black at
// noon where their impostors are light green.
shader_type spatial;
render_mode cull_disabled, diffuse_lambert, specular_disabled, world_vertex_coords, shadows_disabled;
#define TREE_LOOK
#include "res://addons/terraforge/game/shaders/foliage_body.gdshaderinc"
