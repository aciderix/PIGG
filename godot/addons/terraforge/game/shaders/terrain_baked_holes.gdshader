// Terrain drawn from its baked colour map (one read) instead of evaluating the whole material per
// pixel (~30-40 reads): the colour, beaches, rock, rivers, glaciers... come from the bake. Per pixel:
//  * photo detail of the ground class (grass / sand / rock) at real scale, as a ratio to the photo's
//    mean colour (adds texture without changing the baked colour);
//  * forest floor near / painted canopy far (distance dependent, so not baked);
//  * lighting, normal map up close, cloud shadows (per vertex).
// terrain_baked.gdshader for the tiles holding a dug hole (v129): the same, with the cut (discard) where the ground is
// dug.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_lambert, specular_disabled;

#define TERRAIN_BAKED
#define DIG_HOLES
#include "res://addons/terraforge/game/shaders/terrain_baked_body.gdshaderinc"
