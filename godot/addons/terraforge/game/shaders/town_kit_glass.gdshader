// The town kit's window panes (layer 9 of the kit's textures), apart from the rest of its merged meshes (KitMesher puts
// them in a surface of their own): see-through from outside and from inside (v98, the player: « rendre les fenêtres
// transparentes quand on regarde depuis l'intérieur ou l'extérieur en gardant leur texture »). The texture's dark glass
// lets the view through, its streaks and smudges stay on the pane, lighter and less clear; more reflecting at a slant.
// Only the windows of the houses whose inside is laid (WorldManager.Interiors: open_houses, their centres; through the
// others one would see an empty shell), clearing as one comes near (below): the others' as before, the texture's dark
// glass, all but opaque.
// Blended: it casts no shadow (the sun comes in by the windows). The same hand-over between versions as
// town_kit.gdshader (CUSTOM0.yz: the building's centre; per instance cut_lo, cut_hi).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, diffuse_lambert, specular_schlick_ggx;

uniform sampler2DArray kit_albedo : source_color, filter_linear_mipmap, repeat_enable;
uniform float clear_alpha = 0.16;   // the clean glass, looked at square
uniform float smudge_alpha = 0.5;   // more where the texture's streaks are
uniform float slant_alpha = 0.45;   // more at a slant (Fresnel)
uniform float clear_near = 4.0;     // from the street: clear within (m)
uniform float clear_far = 7.5;      // still dark from (m)
// From the street an open house's room is veiled by its pane (dark glass) or, without one, by its shade: by day a room
// looks dark from outside, and the laid insides, lit as the street is and by their lamps, came out three to four times
// as bright through their clear panes as the rooms painted behind the closed ones a few metres back (luminance 0.36 to
// 0.41 against 0.09 to 0.16; the player, v103: « les vitres paraissent plus claires que leur vue plus éloignée (avec la
// fausse pièce intérieure) »). From inside: clear.
uniform float outside_veil = 0.62;
// A room painted behind the panes of the houses whose inside is not laid, instead of dark glass (on trial after v100,
// the player: « les vitres visibles à une certaine distance, pourquoi pas, mais fais-moi d'abord un exemple voir si
// c'est crédible plutôt que d'avoir une vitre noire »): the view ray cast into a box behind the window (« interior
// mapping »), its walls and ceiling whitewashed as the laid insides', its floor tiled on a stone house's ground floor,
// boarded above and in the huts; each window its own room (size, light, sometimes curtains); fading back to the dark
// glass from 15 to 36 m: a far window's look, as the panes past 40 m (the middle version's, town_kit.gdshader). Windows
// and shop fronts only: vertical panes, the lanterns' (u near 0) left out; a laid inside's glass has its own material
// (TownKit.InsideGlassMaterial).
uniform bool fake_rooms = true;
uniform float room_light = 0.4;
uniform float room_near = 15.0;     // the room painted in full within (m)
uniform float room_far = 36.0;      // faded to a far window's look from (m)
// a far window (also town_kit.gdshader's panes past 40 m, the middle version's): its glass lifted toward grey and a dim
// inside behind it, lighter than the texture's dark glass (the player: « la fenêtre opaque, voir si on la rend moins
// foncée pour une différence moindre »)
uniform vec3 far_glass = vec3(0.12, 0.125, 0.13);
uniform float far_lift = 0.5;
uniform vec3 far_emit = vec3(0.07, 0.065, 0.06);
// Openings without a pane (v104, the player: « pour les différents types de cahutes enlève les vitres, ainsi que chez le
// marchand pour les fenêtres avec auvent », the shutters propped open on their sticks): a hut's window (kind -1) and a
// shop front (-2) show the room behind them as it is, painted or laid (then nothing between), no reflection, no
// streaks; far off a dim inside (the middle version's the same, town_kit.gdshader; the far one's print, far_atlas.py)
uniform vec3 open_albedo = vec3(0.02, 0.018, 0.015);
uniform vec3 open_emit = vec3(0.055, 0.045, 0.035);

// (at the indices town_kit.gdshader gives them: one mesh instance holds both materials, its instance uniforms one set;
// at 0 and 1 these read the slots of the instance's tint and paint, and hid every pane: none was drawn. The player's
// v99 captures: « pas de texture de vitre depuis l'intérieur »; through a shop's arch, the empty shell of a house not
// laid open, « pièces non chargées à distance trop proche »)
instance uniform float cut_lo : instance_index(4) = 0.0;
instance uniform float cut_hi : instance_index(5) = 1.0e9;

global uniform vec4 open_houses;
global uniform vec2 open_fade;      // each open house's panes clearing, 0 to 1 in 0.8 s once its inside is laid
// the night (v119, WorldManager.DayCycle): the windows of one house in two lit from inside, the same houses as
// town_kit.gdshader's (by the building's seed, as it makes it)
global uniform float night_lights;
global uniform vec2 origin_offset;
// the light inside the houses (v120, WorldManager.Looks), the same as lights a laid inside: the sky's (its colour and
// strength at this hour, 1 for the morning: bluish by day, all but none at night) and the lamps' (warm; the lamps of a
// house dark at night out). The room painted, the far window's look and the laid inside lit alike: no change of
// brightness from one to the other (the player on the v119 nights: « la vitre lumineuse n'a pas la bonne luminosité,
// la fausse pièce a une luminosité différente de la vraie »).
global uniform vec3 room_sky;
global uniform vec3 room_lamp;
// a far window's light at night: a room's average, its glass no longer lit by the day to make up for it
const float ROOM_AVERAGE = 0.45;

varying float v_open;
varying float v_cdist;   // from its building's centre (the hand-over to the middle version's at 40 m is by it)
varying vec3 v_local;    // its place's frame (a window's room, the same at every visit)
varying float v_kind;    // CUSTOM0.w: -1 a hut's window, -2 a shop front
// the room behind the window as the house's inside lays it (v111, CUSTOM1, WindowRooms.Pack): x its depth, y its width
// (5 cm), z its middle along the wall from the window's (5 cm, 128 the window's), w 1 known, 2 tiled, 4 dark boards,
// 8 * the tiles' colour, 64 * its light; 0: unknown (a room of the window's own)
varying flat vec4 v_room;
varying flat float v_bld;   // the building's seed, as town_kit.gdshader's
// more of the room (v120, CUSTOM2, WindowRooms.PackMore): its back wall's window, its three biggest pieces of furniture
varying flat vec4 v_more;

// the furniture painted (WindowRooms.FurnitureKind): its width, its depth, from and up to what height (a table, a
// bench: their top alone), as the kit's pieces (tools/kit/town_kit.py); and its stuff (the kit's layers: 3 planks,
// 4 dark wood, 10 cloth, 1 stone)
const vec4 FURN[13] = { vec4(0.0), vec4(1.6, 0.8, 0.70, 0.76), vec4(1.0, 2.0, 0.0, 0.5), vec4(0.94, 0.54, 0.0, 0.55),
	vec4(1.3, 0.6, 0.0, 2.0), vec4(1.14, 0.35, 0.0, 1.8), vec4(2.1, 0.65, 0.0, 1.0), vec4(1.4, 0.36, 0.40, 0.45),
	vec4(1.7, 0.65, 0.0, 1.0), vec4(2.0, 0.5, 0.42, 0.47), vec4(1.6, 0.8, 0.0, 1.0), vec4(1.0, 0.6, 0.0, 0.6),
	vec4(0.45, 0.4, 0.0, 0.58) };
const float FURN_LAYER[13] = { 0.0, 3.0, 10.0, 4.0, 4.0, 4.0, 3.0, 3.0, 1.0, 4.0, 1.0, 10.0, 4.0 };

// the laid insides' tiles' colours (InteriorBuilder.TileTints)
const vec3 TILE_TINTS[6] = { vec3(0.74, 0.55, 0.45), vec3(0.86, 0.80, 0.68), vec3(0.90, 0.87, 0.80),
	vec3(0.76, 0.75, 0.72), vec3(0.66, 0.65, 0.62), vec3(0.82, 0.72, 0.58) };

float hash12(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float hash13(vec3 p) {
	p = fract(p * 0.1031);
	p += dot(p, p.zyx + 31.32);
	return fract((p.x + p.y) * p.z);
}

// The room behind a window: p the point on the pane (x along the wall as the piece's u, its height over the storey's
// floor), r the view ray in the pane's frame (x along, y up, z into the house), on storey st, h its seed.
vec3 room(vec2 p, vec3 r, float st, float h, bool hut, vec4 info, vec4 more, out float outside) {
	outside = 0.0;
	float W = 3.4 + 1.2 * fract(h * 7.3), D = 3.0 + 2.0 * fract(h * 3.1), Hc = hut ? 2.4 : 2.8;
	float xc = 1.0 + (fract(h * 5.7) - 0.5) * 0.6;
	// the house's own room (v111, the player: « les fausses pièces ne correspondent pas à l'intérieur réel »): its width,
	// its depth and where the window stands along it, its floor, its tiles' colour, its light, as one finds it inside
	vec4 rb = floor(info * 255.0 + 0.5);
	bool known = mod(rb.w, 2.0) > 0.5;
	bool tiled = st < 0.5 && !hut, dark = false;
	vec3 tile_tint = vec3(0.0);
	if (known) {
		D = max(rb.x * 0.05, 1.2);
		W = max(rb.y * 0.05, 1.2);
		xc = 1.0 + (rb.z - 128.0) * 0.05;
		tiled = mod(floor(rb.w / 2.0), 2.0) > 0.5;
		dark = mod(floor(rb.w / 4.0), 2.0) > 0.5;
		tile_tint = TILE_TINTS[int(mod(floor(rb.w / 8.0), 8.0)) % 6];
	}
	float tx = r.x > 0.0 ? (xc + 0.5 * W - p.x) / max(r.x, 1e-4) : (xc - 0.5 * W - p.x) / min(r.x, -1e-4);
	float ty = r.y > 0.0 ? (Hc - p.y) / max(r.y, 1e-4) : -p.y / min(r.y, -1e-4);
	float tz = D / max(r.z, 1e-4);
	float th = min(min(tx, ty), tz);
	vec3 q = vec3(p.x + r.x * th, p.y + r.y * th, r.z * th);
	vec3 col;
	float shade;
	if (th == ty && r.y < 0.0) {
		if (tiled) {
			// tiles in an earth colour of the house's (the laid insides': InteriorBuilder.TileTints; known, its own)
			vec4 a = texture(kit_albedo, vec3(q.x * 0.5, q.z * 0.5, 13.0));
			float k = fract(h * 13.7);
			vec3 tint = known ? tile_tint : k < 0.34 ? vec3(0.50, 0.27, 0.18) : k < 0.67 ? vec3(0.70, 0.60, 0.42) : vec3(0.55, 0.52, 0.47);
			col = mix(a.rgb, a.rgb * tint * (known ? 1.0 : 1.4), a.a);
		} else {
			col = texture(kit_albedo, vec3(q.z * 0.5, q.x * 0.5, dark ? 4.0 : 3.0)).rgb;
		}
		shade = 0.72;
	} else {
		vec2 uv = th == tz ? vec2(q.x * 0.5, -q.y * 0.5) : th == tx ? vec2(q.z * 0.5, -q.y * 0.5) : vec2(q.x * 0.5, q.z * 0.5);
		if (hut) {
			col = texture(kit_albedo, vec3(uv, 3.0)).rgb;
		} else {
			vec4 a = texture(kit_albedo, vec3(uv, 0.0));
			col = mix(a.rgb, a.rgb * vec3(0.97, 0.93, 0.84), a.a);
		}
		shade = th == tz ? 1.0 : th == tx ? 0.8 : 0.55;
		// a doorway in its back wall now and then, onto a darker room or shut by its leaf
		float dx = xc + (fract(h * 29.7) - 0.5) * W * 0.5;
		// (a room of the window's own only: the house's has its doors where they are)
		if (!known && th == tz && fract(h * 23.1) < 0.6 && abs(q.x - dx) < 0.45 && q.y < 2.1) {
			col = fract(h * 31.3) < 0.5 ? vec3(0.05, 0.045, 0.04) : texture(kit_albedo, vec3((q.x - dx) * 0.5, -q.y * 0.5, 4.0)).rgb;
			shade = 0.8;
		}
	}
	// dimmer deeper in; a room more or less lit
	// (v120) its furniture as the house's inside lays it, the nearest piece the ray meets before the walls: boxes of the
	// pieces' size and stuff, lit from above and from the window's side
	bool back = th == tz;
	if (known) {
		for (int i = 0; i < 3; i++) {
			float m = i == 0 ? more.y : i == 1 ? more.z : more.w;
			if (m < 0.5) continue;
			float kind = mod(floor(m / 65536.0), 64.0);
			if (kind < 0.5 || kind > 12.5) continue;
			vec4 f = FURN[int(kind)];
			bool turned = floor(m / 4194304.0) > 0.5;
			float fw = turned ? f.y : f.x, fd = turned ? f.x : f.y;
			vec3 bc = vec3(1.0 + (mod(m, 256.0) - 128.0) * 0.05, 0.0, mod(floor(m / 256.0), 256.0) * 0.05);
			vec3 bmin = vec3(bc.x - fw * 0.5, f.z, max(bc.z - fd * 0.5, 0.05));
			vec3 bmax = vec3(bc.x + fw * 0.5, f.w, min(bc.z + fd * 0.5, D));
			vec3 o = vec3(p, 0.0);
			vec3 inv = 1.0 / vec3(abs(r.x) > 1e-4 ? r.x : 1e-4, abs(r.y) > 1e-4 ? r.y : 1e-4, max(r.z, 1e-4));
			vec3 ta = (bmin - o) * inv, tb = (bmax - o) * inv;
			vec3 tn3 = min(ta, tb), tf3 = max(ta, tb);
			float tn = max(max(tn3.x, tn3.y), tn3.z), tf = min(min(tf3.x, tf3.y), tf3.z);
			if (tn < tf && tn > 0.0 && tn < th) {
				th = tn;
				q = o + r * tn;
				back = false;
				float lay = FURN_LAYER[int(kind)];
				vec2 fuv = tn == tn3.y ? q.xz : tn == tn3.z ? vec2(q.x, -q.y) : vec2(q.z, -q.y);
				col = texture(kit_albedo, vec3(fuv * 0.5, lay)).rgb * (lay > 9.5 ? vec3(0.85, 0.80, 0.70) : vec3(1.0));
				shade = tn == tn3.y ? 0.85 : tn == tn3.z ? 0.7 : 0.55;
			}
		}
	}
	// (v120) its back wall's window, where the house has one: the day outside (dark at night), in its frame of dark wood
	if (known && back && more.x > 0.5) {
		float bx = 1.0 + (mod(more.x, 256.0) - 128.0) * 0.05, bw = mod(floor(more.x / 256.0), 256.0) * 0.05;
		float sill = mod(floor(more.x / 65536.0), 16.0) * 0.1, head = 1.5 + floor(more.x / 1048576.0) * 0.1;
		float edge = max(abs(q.x - bx) - bw * 0.5, max(sill - q.y, q.y - head));
		// (its glazing bars, as the kit's windows: one up the middle, two across)
		float bars = min(abs(q.x - bx), min(abs(q.y - mix(sill, head, 0.34)), abs(q.y - mix(sill, head, 0.67))));
		if (edge < 0.0) {
			if (edge > -0.07 || bars < 0.025) {
				col = texture(kit_albedo, vec3(q.x * 0.5, -q.y * 0.5, 4.0)).rgb;
				shade = 0.6;
			} else {
				outside = 1.0;
			}
		}
	}
	shade *= mix(1.0, 0.55, clamp(q.z / D, 0.0, 1.0)) * (known ? 1.0 : 0.6 + 0.8 * fract(h * 11.1));
	if (outside > 0.5) return vec3(0.0);
	return col * shade;
}

void vertex() {
	vec3 c = (MODEL_MATRIX * vec4(CUSTOM0.y, 0.0, CUSTOM0.z, 1.0)).xyz;
	float d = length(c.xz - MAIN_CAM_INV_VIEW_MATRIX[3].xz);
	// (handed over as its building's other pieces: less how much further than a house it does, town_kit.gdshader)
	float dh = max(d - (1.0 - COLOR.a) * 64.0, 0.0);
	if (dh < cut_lo || dh >= cut_hi) VERTEX = vec3(0.0);
	v_cdist = d;
	v_bld = hash12(mod(floor(c.xz + origin_offset + 0.5), 4096.0) + vec2(3.0, 7.0));
	v_open = (distance(CUSTOM0.yz, open_houses.xy) < 0.05 ? open_fade.x : 0.0) + (distance(CUSTOM0.yz, open_houses.zw) < 0.05 ? open_fade.y : 0.0);
	v_local = VERTEX;
	v_kind = CUSTOM0.w;
	v_room = CUSTOM1;
	v_more = CUSTOM2;
}

void fragment() {
	// a house not laid open: its panes' backs never show from the street (the panes are one surface, unsorted: through a
	// shop's painted room its far wall's panes drew over it)
	if (fake_rooms && !FRONT_FACING && v_open < 0.01) discard;
	bool opening = v_kind < -0.5 && v_kind > -2.5;
	// the light inside: the sky's, and the lamps' (all on by day, at night those of one house in two); the glass's veil
	// lighter at night (no daylight to reflect)
	float lamp_on = mix(1.0, step(fract(v_bld * 53.17), 0.55), night_lights);
	vec3 in_light = room_sky + room_lamp * lamp_on;
	float veil = outside_veil * mix(1.0, 0.55, night_lights);
	vec3 far_light = mix(far_emit, vec3(ROOM_AVERAGE * room_light), night_lights) * in_light;
	vec3 open_light = mix(open_emit, vec3(ROOM_AVERAGE * room_light * 0.8), night_lights) * in_light;
	vec3 t = texture(kit_albedo, vec3(UV, 9.0)).rgb;
	// (linear: the texture's dark glass about 0.02, its streaks up to 0.2)
	float smudge = opening ? 0.0 : smoothstep(0.02, 0.22, dot(t, vec3(0.299, 0.587, 0.114)));
	// seen from inside: its back face, lit as its front
	if (!FRONT_FACING) NORMAL = -NORMAL;
	float slant = pow(1.0 - clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 3.0);
	float inside = FRONT_FACING ? 0.0 : 1.0;
	// An open house's panes: from the street dark and reflecting from afar, clearing as one comes near (7.5 to 4 m), as
	// real panes look by day; from inside, clear. (v99, the player: « ça fait bizarre quand les fenêtres passent de
	// vitre opaque sombre à vitre transparente »: they turned see-through at once when its inside was laid, 10 m off.)
	float near = mix(1.0 - smoothstep(clear_near, clear_far, length(VERTEX)), 1.0, inside);
	float k = clamp(v_open, 0.0, 1.0) * near;
	// clear: seen from inside the pane a little more there, its streaks lit by the daylight coming through it (v99, the
	// player: « pas de texture de vitre depuis l'intérieur »: lit by the room alone, it was all but invisible)
	vec3 clear_albedo = mix(vec3(0.40, 0.50, 0.55), vec3(0.86, 0.88, 0.86), smudge);
	float clear_a = clamp(clear_alpha + 0.06 * inside + (smudge_alpha + 0.2 * inside) * smudge + slant_alpha * slant, 0.0, 0.9);
	if (FRONT_FACING) {
		// (clean glass all but black, its look its reflection; its streaks lighter)
		clear_albedo = opening ? open_albedo : mix(vec3(0.02, 0.024, 0.028), vec3(0.45, 0.46, 0.45), smudge);
		clear_a = opening ? veil : max(clear_a, veil);
	} else if (opening) {
		clear_a = 0.0;
	}
	// closed: a far window's look, nearer the room painted behind the pane, fading in from 36 to 15 m and as the view
	// grazes the pane less (the texture's dark glass for what is no window: lanterns); the clear pane of a house laid
	// open after it, 7.5 to 4 m (k): each change a fade (the player: « que la transition soit douce à chaque
	// changement »)
	vec3 closed_albedo = opening ? open_albedo : t;
	float closed_a = opening ? 1.0 : 0.97;
	vec3 closed_light = opening ? open_emit : vec3(0.0);
	if (opening) closed_light = open_light;
	bool windowpane = !fake_rooms;   // (a laid inside's glass: no lantern glow added to its panes)
	if (fake_rooms && FRONT_FACING) {
		vec3 up = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz);
		if (abs(dot(NORMAL, up)) < 0.3 && UV.x > 0.08 && UV.x < 0.92) {
			windowpane = true;
			closed_albedo = opening ? open_albedo : mix(t, far_glass, far_lift);
			closed_light = opening ? open_light : far_light;
			closed_a = 1.0;
			// (by the farther of the pane and its building's centre: a big building's near panes were half faded in when
			// the near version took over at 40 m from its centre, a change without a fade, the player's v101 capture of
			// the fort)
			float vis = 1.0 - smoothstep(room_near, room_far, max(length(VERTEX), v_cdist));
			vec3 tg = normalize(cross(up, NORMAL));
			vec3 dir = normalize(VERTEX);
			vec3 r = vec3(dot(dir, tg), dot(dir, up), -dot(dir, NORMAL));
			if (vis > 0.0 && r.z > 0.02) {
				// (the pane's place in its piece: u in metres / 2; v down from 1 (the glTF export's turn), a storey 1.5
				// lower each storey up)
				float zz = 2.0 * (1.0 - UV.y);
				float st = floor(zz / 3.0 + 0.001);
				vec2 p = vec2(2.0 * UV.x, zz - 3.0 * st);
				// (one room to a window: its seed from where its piece stands, the pane's u taken back along the wall)
				vec3 tw = (INV_VIEW_MATRIX * vec4(tg, 0.0)).xyz;
				vec2 at = floor((v_local.xz - tw.xz * p.x) * 2.0 + 0.5);
				float h = hash13(vec3(at, st * 7.0 + 0.5));
				float outside;
				vec3 rc = room(p, r, st, h, v_kind < -0.5 && v_kind > -1.5, v_room, v_more, outside);
				// (no curtains painted any more, v111: the insides laid have none, « je vois des rideaux qui ne sont pas là »)
				float w = vis * smoothstep(0.02, 0.12, r.z);
				// (room_light: its share seen through the glass, (1 - veil) of it, as the clear pane of a laid inside)
				// (the back window: the street and the gardens beyond it, as bright as the sky's light, in earth colours)
				vec3 beyond = vec3(dot(room_sky, vec3(0.2126, 0.7152, 0.0722))) * vec3(0.78, 0.80, 0.72) * 1.1;
				closed_light = mix(closed_light, (rc * in_light + outside * beyond) * room_light * (1.0 - veil) / (1.0 - outside_veil) * (1.0 - 0.6 * smudge), w);
				closed_albedo = mix(closed_albedo, opening ? vec3(0.0) : t * 0.5, w);
			}
		}
	}
	// (glass that is no window: a lantern's, lit at night with its house's lamps)
	if (!opening && !windowpane) closed_light = room_lamp * vec3(1.0, 0.8, 0.55) * lamp_on * 1.3 * night_lights;
	ALBEDO = mix(closed_albedo, clear_albedo, k);
	ALPHA = mix(closed_a, clear_a, k);
	EMISSION = closed_light * (1.0 - k);
	BACKLIGHT = vec3(0.6) * smudge * inside * k;
	ROUGHNESS = opening ? 1.0 : mix(0.12, mix(0.05, 0.55, smudge), k);
	SPECULAR = opening ? 0.0 : 0.6;
	METALLIC = 0.0;
}
