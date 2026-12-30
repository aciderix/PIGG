//! World/TerrainNodeMesh.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// TerrainNodeMesh.cs:8
pub struct MeshArrays {
pub Vertices: F<Arr<Vector3>>,
pub Normals: F<Arr<Vector3>>,
pub Tangents: F<Arr<f32>>,
pub Colors: F<Arr<Color>>,
pub Uv: F<Arr<Vector2>>,
pub Uv2: F<Arr<Vector2>>,
pub Custom0: F<Arr<f32>>,
pub Custom1: F<Arr<u8>>,
pub Custom2: F<Arr<f32>>,
pub Indices: F<Arr<i32>>,
pub Compressed: F<bool>,
pub Second: F<Ref<MeshArrays>>,
pub Third: F<Ref<MeshArrays>>,
pub MadeVertices: F<i32>,
pub MadeIndices: F<i32>,
pub MadeSecond: F<i32>,
pub MadeThird: F<i32>,
pub MadeBytes: F<i64>,
}
impl Body for MeshArrays {
fn mark(&self, r: &mut Region) { self.Vertices.mark(r); self.Normals.mark(r); self.Tangents.mark(r); self.Colors.mark(r); self.Uv.mark(r); self.Uv2.mark(r); self.Custom0.mark(r); self.Custom1.mark(r); self.Custom2.mark(r); self.Indices.mark(r); self.Second.mark(r); self.Third.mark(r); }
}
impl MeshArrays {
pub unsafe fn make() -> Ref<MeshArrays> {
let __o: Ref<MeshArrays> = Ref::new(zero());
__o
}
}

impl MeshArrays {
/// TerrainNodeMesh.cs:42
#[inline]
pub unsafe fn Weigh(this: &MeshArrays) -> i64 {
let mut n: i64 = (({ let __c1 = { let __q2 = (*this.Vertices.p()).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { 0i32 } }) as i64);
let mut v: i64 = ((((((if (*this.Compressed.p()) { ((12i32 + (if !((*this.Uv.p()).is_null()) { 4i32 } else { 0i32 })) + (if !((*this.Uv2.p()).is_null()) { 4i32 } else { 0i32 })) } else { ((((if !((*this.Normals.p()).is_null()) { 16i32 } else { 12i32 }) + (if !((*this.Tangents.p()).is_null()) { 4i32 } else { 0i32 })) + (if !((*this.Uv.p()).is_null()) { 8i32 } else { 0i32 })) + (if !((*this.Uv2.p()).is_null()) { 8i32 } else { 0i32 })) }) + (if !((*this.Colors.p()).is_null()) { 4i32 } else { 0i32 })) + (if !((*this.Custom0.p()).is_null()) { 16i32 } else { 0i32 })) + (if !((*this.Custom1.p()).is_null()) { 4i32 } else { 0i32 })) + (if !((*this.Custom2.p()).is_null()) { 16i32 } else { 0i32 })) as i64);
return ((((n * v) + ((({ let __c3 = { let __q4 = (*this.Indices.p()).clone(); if !__q4.is_null() { Nullable::some(__q4.Length()) } else { zero::<Nullable<i32>>() } }; if __c3.has { __c3.v } else { 0i32 } }) as i64) * (if n > 65536i64 { 4i64 } else { 2i64 }))) + { let __c5 = { let __q6 = (*this.Second.p()).clone(); if !__q6.is_null() { Nullable::some(MeshArrays::Weigh(&*__q6)) } else { zero::<Nullable<i64>>() } }; if __c5.has { __c5.v } else { 0i64 } }) + { let __c7 = { let __q8 = (*this.Third.p()).clone(); if !__q8.is_null() { Nullable::some(MeshArrays::Weigh(&*__q8)) } else { zero::<Nullable<i64>>() } }; if __c7.has { __c7.v } else { 0i64 } });

unreachable!()
}
/// TerrainNodeMesh.cs:82
#[inline]
pub unsafe fn Across(n: &Arr<Vector3>) -> Arr<f32> {
let mut t: Arr<f32> = Arr::<f32>::new(((*n).Length() * 4i32));
{
let mut i: i32 = 0i32;
'l1: while i < (*n).Length() {
{
let mut a: Vector3 = ((if m::absf(((*(*n).at(i)).Y)) < 0.95f32 { Vector3::Up } else { Vector3::Right }).Cross((*(*n).at(i)))).Normalized();
(*t.at((i * 4i32))) = a.X;
(*t.at(((i * 4i32) + 1i32))) = a.Y;
(*t.at(((i * 4i32) + 2i32))) = a.Z;
(*t.at(((i * 4i32) + 3i32))) = 1f32;
}
i += 1;
}
}
return t;

unreachable!()
}
}
/// TerrainNodeMesh.cs:130
pub struct TerrainNodeMesh {}

impl TerrainNodeMesh {
/// TerrainNodeMesh.cs:139
pub unsafe fn Occluder(a: &Ref<MeshArrays>, n: i32, step: i32) -> (Arr<Vector3>, Arr<i32>) {
let mut w: i32 = (n + 1i32);
let mut m_: i32 = ((n / step) + 1i32);
if ((({ let __q1 = (*a).clone(); if !__q1.is_null() { (*__q1.Vertices.p()).clone() } else { zero::<Arr<Vector3>>() } }).is_null())) || ((*(*a).Vertices.p()).Length() < (w * w)) {
return (zero::<Arr<Vector3>>(), zero::<Arr<i32>>());
}
let mut v: Arr<Vector3> = Arr::<Vector3>::new((m_ * m_));
{
let mut j: i32 = 0i32;
'l2: while j < m_ {
{
{
let mut i: i32 = 0i32;
'l3: while i < m_ {
{
let mut cx: i32 = (i * step);
let mut cy: i32 = (j * step);
let mut lo: f32 = f32::MAX;
{
let mut y: i32 = m::maxi(0i32, (cy - step));
'l4: while y <= m::mini(n, (cy + step)) {
{
{
let mut x: i32 = m::maxi(0i32, (cx - step));
'l5: while x <= m::mini(n, (cx + step)) {
lo = m::minf(lo, ((*(*(*a).Vertices.p()).at(((y * w) + x))).Y));
x += 1;
}
}
}
y += 1;
}
}
let mut p: Vector3 = (*(*(*a).Vertices.p()).at(((cy * w) + cx)));
(*v.at(((j * m_) + i))) = Vector3::new((p.X), (lo - 0.5f32), (p.Z));
}
i += 1;
}
}
}
j += 1;
}
}
let mut idx: Arr<i32> = Arr::<i32>::new((((m_ - 1i32) * (m_ - 1i32)) * 6i32));
let mut k: i32 = 0i32;
{
let mut j: i32 = 0i32;
'l6: while j < (m_ - 1i32) {
{
{
let mut i: i32 = 0i32;
'l7: while i < (m_ - 1i32) {
{
let mut q: i32 = ((j * m_) + i);
{ let __a8 = &idx; let __a8i = { let __i9 = k; k = __i9 + 1; __i9 }; let __a8v = q; *__a8.at(__a8i) = __a8v; }
{ let __a10 = &idx; let __a10i = { let __i11 = k; k = __i11 + 1; __i11 }; let __a10v = (q + m_); *__a10.at(__a10i) = __a10v; }
{ let __a12 = &idx; let __a12i = { let __i13 = k; k = __i13 + 1; __i13 }; let __a12v = (q + 1i32); *__a12.at(__a12i) = __a12v; }
{ let __a14 = &idx; let __a14i = { let __i15 = k; k = __i15 + 1; __i15 }; let __a14v = (q + 1i32); *__a14.at(__a14i) = __a14v; }
{ let __a16 = &idx; let __a16i = { let __i17 = k; k = __i17 + 1; __i17 }; let __a16v = (q + m_); *__a16.at(__a16i) = __a16v; }
{ let __a18 = &idx; let __a18i = { let __i19 = k; k = __i19 + 1; __i19 }; let __a18v = ((q + m_) + 1i32); *__a18.at(__a18i) = __a18v; }
}
i += 1;
}
}
}
j += 1;
}
}
return (v.clone(), idx.clone());

unreachable!()
}
/// TerrainNodeMesh.cs:192
pub unsafe fn Build(d: &Ref<TerrainNodeData>) -> Ref<MeshArrays> {
let mut n: i32 = (*(*d).N.p());
let mut w: i32 = (n + 1i32);
let mut spacing: f32 = (TerrainNodeData::get_Spacing(&*(*d)) as f32);
let mut inv2d: f32 = (1f32 / (2f32 * spacing));
let mut half: f32 = (((*(*d).Size.p()) / 2f64) as f32);
let mut gridVerts: i32 = (w * w);
let mut total: i32 = (gridVerts + ((4i32 * w) * 2i32));
let mut skirt: f32 = m::maxf(4f32, (spacing * 1.5f32));
let mut verts: Arr<Vector3> = Arr::<Vector3>::new(total);
let mut normals: Arr<Vector3> = Arr::<Vector3>::new(total);
let mut colors: Arr<Color> = Arr::<Color>::new(total);
let mut uv: Arr<Vector2> = Arr::<Vector2>::new(total);
let mut uv2: Arr<Vector2> = Arr::<Vector2>::new(total);
let mut place: Arr<u8> = Arr::<u8>::new((total * 4i32));
let mut steps: Arr<i32> = Arr::<i32>::of([1i32, 2i32, 4i32, 8i32]);
let mut dirX: Arr<i32> = Arr::<i32>::of([1i32, 1i32, 0i32, (-1i32), (-1i32), (-1i32), 0i32, 1i32]);
let mut dirY: Arr<i32> = Arr::<i32>::of([0i32, 1i32, 1i32, 1i32, 0i32, (-1i32), (-1i32), (-1i32)]);
let mut snow: f32 = HydrologySystem::SnowLine((*(*d).CenterX.p()), (*(*d).CenterZ.p()));
{
let mut y: i32 = 0i32;
'l1: while y <= n {
{
let mut pz: f32 = ((-half) + ((y as f32) * spacing));
{
let mut x: i32 = 0i32;
'l2: while x <= n {
{
let mut px: f32 = ((-half) + ((x as f32) * spacing));
let mut h: f32 = TerrainNodeData::HeightAt(&*(*d), x, y);
let mut v: i32 = ((y * w) + x);
(*verts.at(v)) = Vector3::new(px, h, (-pz));
let mut H0: f32 = h;
let mut fx: f32 = (TerrainNodeData::HeightAt(&*(*d), (x + 1i32), y) - H0);
let mut bx: f32 = (H0 - TerrainNodeData::HeightAt(&*(*d), (x - 1i32), y));
let mut fz: f32 = (TerrainNodeData::HeightAt(&*(*d), x, (y + 1i32)) - H0);
let mut bz: f32 = (H0 - TerrainNodeData::HeightAt(&*(*d), x, (y - 1i32)));
let mut dhdx: f32 = ((if (fx * bx) < 0f32 { (if m::absf(fx) > m::absf(bx) { fx } else { bx }) } else { ((fx + bx) * 0.5f32) }) / spacing);
let mut dhdz: f32 = ((if (fz * bz) < 0f32 { (if m::absf(fz) > m::absf(bz) { fz } else { bz }) } else { ((fz + bz) * 0.5f32) }) / spacing);
(*normals.at(v)) = Vector3::new((-dhdx), 1f32, dhdz).Normalized();
let mut visibility: f32 = 0f32;
let mut used: i32 = 0i32;
{
let mut k: i32 = 0i32;
'l3: while k < 8i32 {
{
let mut maxSin: f32 = 0f32;
let mut diag: f32 = (if ((*dirX.at(k)) != 0i32) && ((*dirY.at(k)) != 0i32) { 1.41421f32 } else { 1f32 });
{
let __a4 = &steps;
let __n4 = __a4.Length();
let mut __i4 = 0i32;
'l4: while __i4 < __n4 {
let __x4 = __a4.ptr().add(__i4 as usize);
__i4 += 1;
let mut s_: i32 = (*__x4);
let mut dist: f32 = (((s_ as f32) * spacing) * diag);
if dist > 64f32 {
break 'l4;
}
let mut dh: f32 = (TerrainNodeData::HeightAt(&*(*d), (x + ((*dirX.at(k)) * s_)), (y + ((*dirY.at(k)) * s_))) - h);
if dh <= 0f32 {
continue 'l4;
}
let mut sin: f32 = (dh / ((dh * dh) + (dist * dist)).sqrt());
if sin > maxSin {
maxSin = sin;
}
}
}
visibility += 1f32 - maxSin;
used += 1;
}
k += 1;
}
}
let mut occ: f32 = (if used > 0i32 { m::clampf((m::powf((visibility / (used as f32)), 2f32) * 1.1f32), 0.4f32, 1f32) } else { 1f32 });
(*colors.at(v)) = Color::new(occ, TerrainNodeData::IceAt(&*(*d), x, y), TerrainNodeData::WetAt(&*(*d), x, y), TerrainNodeData::BarAt(&*(*d), x, y));
if !(place.is_null()) {
{
let mut k: i32 = 0i32;
'l5: while k < 4i32 {
(*place.at(((v * 4i32) + k))) = TerrainNodeData::PlaceAt(&*(*d), x, y, k);
k += 1;
}
}
}
let mut surf: IslandSurface = TerrainNodeData::SurfaceAt(&*(*d), x, y);
(*uv.at(v)) = Vector2::new((surf.stepHeight), (surf.beachScale));
(*uv2.at(v)) = Vector2::new((surf.vegetationHeight), (if surf.sandbank { (-1f32) } else { (snow * 0.0001f32) }));
}
x += 1;
}
}
}
y += 1;
}
}
let mut custom: Arr<f32> = Arr::<f32>::new((total * 4i32));
let mut inv4d: f32 = (1f32 / (4f32 * spacing));
#[inline]
unsafe fn CoarseN(d: &Ref<TerrainNodeData>, inv4d: f32, x: i32, y: i32) -> Vector3 {
let mut cdx: f32 = ((TerrainNodeData::HeightAt(&*(*d), (x + 2i32), y) - TerrainNodeData::HeightAt(&*(*d), (x - 2i32), y)) * inv4d);
let mut cdz: f32 = ((TerrainNodeData::HeightAt(&*(*d), x, (y + 2i32)) - TerrainNodeData::HeightAt(&*(*d), x, (y - 2i32))) * inv4d);
return Vector3::new((-cdx), 1f32, cdz).Normalized();

unreachable!()
}
{
let mut y: i32 = 0i32;
'l6: while y <= n {
{
{
let mut x: i32 = 0i32;
'l7: while x <= n {
{
let mut ox: bool = ((x & 1i32) != 0i32);
let mut oy: bool = ((y & 1i32) != 0i32);
let mut hc: f32 = zero::<f32>();
let mut nc: Vector3 = zero::<Vector3>();
if (!ox) && (!oy) {
hc = TerrainNodeData::HeightAt(&*(*d), x, y);
nc = CoarseN(d, inv4d, x, y);
} else if ox && (!oy) {
hc = (0.5f32 * (TerrainNodeData::HeightAt(&*(*d), (x - 1i32), y) + TerrainNodeData::HeightAt(&*(*d), (x + 1i32), y)));
nc = (CoarseN(d, inv4d, (x - 1i32), y) + CoarseN(d, inv4d, (x + 1i32), y)).Normalized();
} else if !ox {
hc = (0.5f32 * (TerrainNodeData::HeightAt(&*(*d), x, (y - 1i32)) + TerrainNodeData::HeightAt(&*(*d), x, (y + 1i32))));
nc = (CoarseN(d, inv4d, x, (y - 1i32)) + CoarseN(d, inv4d, x, (y + 1i32))).Normalized();
} else {
hc = (0.5f32 * (TerrainNodeData::HeightAt(&*(*d), (x + 1i32), (y - 1i32)) + TerrainNodeData::HeightAt(&*(*d), (x - 1i32), (y + 1i32))));
nc = (CoarseN(d, inv4d, (x + 1i32), (y - 1i32)) + CoarseN(d, inv4d, (x - 1i32), (y + 1i32))).Normalized();
}
let mut v: i32 = ((y * w) + x);
(*custom.at((v * 4i32))) = (hc - TerrainNodeData::HeightAt(&*(*d), x, y));
(*custom.at(((v * 4i32) + 1i32))) = nc.X;
(*custom.at(((v * 4i32) + 2i32))) = nc.Z;
(*custom.at(((v * 4i32) + 3i32))) = TerrainNodeData::TopAt(&*(*d), x, y);
}
x += 1;
}
}
}
y += 1;
}
}
let mut indices: Arr<i32> = Arr::<i32>::new((((n * n) * 6i32) + ((4i32 * n) * 6i32)));
let mut ki: i32 = 0i32;
{
let mut j: i32 = 0i32;
'l8: while j < n {
{
{
let mut i: i32 = 0i32;
'l9: while i < n {
{
let mut a: i32 = ((j * w) + i);
let mut b: i32 = (a + 1i32);
let mut c: i32 = (a + w);
let mut dd: i32 = (c + 1i32);
{ let __a10 = &indices; let __a10i = { let __i11 = ki; ki = __i11 + 1; __i11 }; let __a10v = a; *__a10.at(__a10i) = __a10v; }
{ let __a12 = &indices; let __a12i = { let __i13 = ki; ki = __i13 + 1; __i13 }; let __a12v = c; *__a12.at(__a12i) = __a12v; }
{ let __a14 = &indices; let __a14i = { let __i15 = ki; ki = __i15 + 1; __i15 }; let __a14v = b; *__a14.at(__a14i) = __a14v; }
{ let __a16 = &indices; let __a16i = { let __i17 = ki; ki = __i17 + 1; __i17 }; let __a16v = b; *__a16.at(__a16i) = __a16v; }
{ let __a18 = &indices; let __a18i = { let __i19 = ki; ki = __i19 + 1; __i19 }; let __a18v = c; *__a18.at(__a18i) = __a18v; }
{ let __a20 = &indices; let __a20i = { let __i21 = ki; ki = __i21 + 1; __i21 }; let __a20v = dd; *__a20.at(__a20i) = __a20v; }
}
i += 1;
}
}
}
j += 1;
}
}
let mut sv: i32 = gridVerts;
{
let mut edge: i32 = 0i32;
'l22: while edge < 4i32 {
{
let mut start: i32 = sv;
let mut outward: Vector3 = { let __w23 = edge; if (__w23 == 0i32) { Vector3::new(0f32, 0f32, 1f32) } else if (__w23 == 1i32) { Vector3::new(0f32, 0f32, (-1f32)) } else if (__w23 == 2i32) { Vector3::new((-1f32), 0f32, 0f32) } else { Vector3::new(1f32, 0f32, 0f32) } };
{
let mut t: i32 = 0i32;
'l24: while t <= n {
{
let mut src: i32 = { let __w25 = edge; if (__w25 == 0i32) { t } else if (__w25 == 1i32) { ((n * w) + t) } else if (__w25 == 2i32) { (t * w) } else { ((t * w) + n) } };
(*verts.at(sv)) = (*verts.at(src));
let mut sk: f32 = skirt;
let mut y0: f32 = (*verts.at(src)).Y;
let mut si0: i32 = (src % w);
let mut sj0: i32 = (src / w);
{
let mut dj: i32 = (-1i32);
'l26: while dj <= 1i32 {
{
{
let mut di: i32 = (-1i32);
'l27: while di <= 1i32 {
'c27: {
let mut ii: i32 = (si0 + di);
let mut jj: i32 = (sj0 + dj);
if (((ii < 0i32) || (jj < 0i32)) || (ii > n)) || (jj > n) {
break 'c27;
}
sk = m::maxf(sk, ((m::absf(((*verts.at(((jj * w) + ii))).Y - y0)) * 1.2f32) + 2f32));
}
di += 1;
}
}
}
dj += 1;
}
}
(*verts.at((sv + w))) = ((*verts.at(src)) + Vector3::new(0f32, (-sk), 0f32));
{ let __a28 = &normals; let __a28i = sv; let __a28v = { let __v29 = outward; (*normals.at((sv + w))) = __v29; __v29 }; *__a28.at(__a28i) = __a28v; }
{ let __a30 = &colors; let __a30i = sv; let __a30v = { let __v31 = (*colors.at(src)); (*colors.at((sv + w))) = __v31; __v31 }; *__a30.at(__a30i) = __a30v; }
{ let __a32 = &uv; let __a32i = sv; let __a32v = { let __v33 = (*uv.at(src)); (*uv.at((sv + w))) = __v33; __v33 }; *__a32.at(__a32i) = __a32v; }
{ let __a34 = &uv2; let __a34i = sv; let __a34v = { let __v35 = (*uv2.at(src)); (*uv2.at((sv + w))) = __v35; __v35 }; *__a34.at(__a34i) = __a34v; }
{
let mut c: i32 = 0i32;
'l36: while c < 4i32 {
{
{ let __a37 = &custom; let __a37i = ((sv * 4i32) + c); let __a37v = { let __v38 = (*custom.at(((src * 4i32) + c))); (*custom.at((((sv + w) * 4i32) + c))) = __v38; __v38 }; *__a37.at(__a37i) = __a37v; }
}
c += 1;
}
}
{
let mut c: i32 = 0i32;
'l39: while c < 4i32 {
{
{ let __a40 = &place; let __a40i = ((sv * 4i32) + c); let __a40v = { let __v41 = (*place.at(((src * 4i32) + c))); (*place.at((((sv + w) * 4i32) + c))) = __v41; __v41 }; *__a40.at(__a40i) = __a40v; }
}
c += 1;
}
}
{ let __a42 = &custom; let __a42i = ((sv * 4i32) + 1i32); let __a42v = { let __v43 = outward.X; (*custom.at((((sv + w) * 4i32) + 1i32))) = __v43; __v43 }; *__a42.at(__a42i) = __a42v; }
{ let __a44 = &custom; let __a44i = ((sv * 4i32) + 2i32); let __a44v = { let __v45 = outward.Z; (*custom.at((((sv + w) * 4i32) + 2i32))) = __v45; __v45 }; *__a44.at(__a44i) = __a44v; }
sv += 1;
}
t += 1;
}
}
{
let mut t: i32 = 0i32;
'l46: while t < n {
{
let mut top0: i32 = (start + t);
let mut top1: i32 = ((start + t) + 1i32);
let mut bot0: i32 = ((start + w) + t);
let mut bot1: i32 = (((start + w) + t) + 1i32);
let mut flip: bool = ((edge == 1i32) || (edge == 2i32));
if !flip {
{ let __a47 = &indices; let __a47i = { let __i48 = ki; ki = __i48 + 1; __i48 }; let __a47v = top0; *__a47.at(__a47i) = __a47v; }
{ let __a49 = &indices; let __a49i = { let __i50 = ki; ki = __i50 + 1; __i50 }; let __a49v = top1; *__a49.at(__a49i) = __a49v; }
{ let __a51 = &indices; let __a51i = { let __i52 = ki; ki = __i52 + 1; __i52 }; let __a51v = bot0; *__a51.at(__a51i) = __a51v; }
{ let __a53 = &indices; let __a53i = { let __i54 = ki; ki = __i54 + 1; __i54 }; let __a53v = top1; *__a53.at(__a53i) = __a53v; }
{ let __a55 = &indices; let __a55i = { let __i56 = ki; ki = __i56 + 1; __i56 }; let __a55v = bot1; *__a55.at(__a55i) = __a55v; }
{ let __a57 = &indices; let __a57i = { let __i58 = ki; ki = __i58 + 1; __i58 }; let __a57v = bot0; *__a57.at(__a57i) = __a57v; }
} else {
{ let __a59 = &indices; let __a59i = { let __i60 = ki; ki = __i60 + 1; __i60 }; let __a59v = top0; *__a59.at(__a59i) = __a59v; }
{ let __a61 = &indices; let __a61i = { let __i62 = ki; ki = __i62 + 1; __i62 }; let __a61v = bot0; *__a61.at(__a61i) = __a61v; }
{ let __a63 = &indices; let __a63i = { let __i64 = ki; ki = __i64 + 1; __i64 }; let __a63v = top1; *__a63.at(__a63i) = __a63v; }
{ let __a65 = &indices; let __a65i = { let __i66 = ki; ki = __i66 + 1; __i66 }; let __a65v = top1; *__a65.at(__a65i) = __a65v; }
{ let __a67 = &indices; let __a67i = { let __i68 = ki; ki = __i68 + 1; __i68 }; let __a67v = bot0; *__a67.at(__a67i) = __a67v; }
{ let __a69 = &indices; let __a69i = { let __i70 = ki; ki = __i70 + 1; __i70 }; let __a69v = bot1; *__a69.at(__a69i) = __a69v; }
}
}
t += 1;
}
}
sv += w;
}
edge += 1;
}
}
return { let mut __o71 = MeshArrays::make(); (*__o71.Vertices.p()) = verts.clone();(*__o71.Normals.p()) = normals.clone();(*__o71.Colors.p()) = colors.clone();(*__o71.Uv.p()) = uv.clone();(*__o71.Uv2.p()) = uv2.clone();(*__o71.Custom0.p()) = custom.clone();(*__o71.Custom1.p()) = place.clone();(*__o71.Indices.p()) = indices.clone();__o71 };

unreachable!()
}
}
