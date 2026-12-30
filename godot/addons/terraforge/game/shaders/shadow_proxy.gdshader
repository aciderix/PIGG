// The town kit's buildings as shadow casters (phase 2, v132): their simple volumes (the far version's, SettlementMeshes),
// drawn into the sun's shadow map only (ShadowsOnly instances, WorldManager.ShadowProxies), never on screen: the map
// took the detailed kit's 280 000 vertices for shadows whose edges show none of its details at Medium quality.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
#include "res://addons/terraforge/game/shaders/sea_swell.gdshaderinc"

// (UV.x: a boat's share of the swell, KitAssembler.CastersOf; the other casters have no UVs: 0)
void vertex() {
	if (UV.x > 0.001) VERTEX.y += UV.x * sea_rise((MODEL_MATRIX * vec4(VERTEX, 1.0)).xz, MAIN_CAM_INV_VIEW_MATRIX[3].xz);
}

void fragment() {
	ALBEDO = vec3(0.0);
}
