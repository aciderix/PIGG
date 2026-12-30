// Colour-map bake of a terrain node (rendered once, from above, into a 128x128 image): the full
// terrain shader (every layer, anti-tiling, all noises) at the node's viewing distance, unlit.
// Pass 1 writes the colour, pass 2 (bake_aux) the ground class used for the near detail textures.
shader_type spatial;
render_mode unshaded, cull_back, depth_draw_opaque, blend_mix;

#define TERRAIN_BAKE
#include "res://addons/terraforge/game/shaders/terrain_body.gdshaderinc"
