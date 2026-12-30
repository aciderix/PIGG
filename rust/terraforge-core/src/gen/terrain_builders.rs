//! Logic/TerrainBuilders.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// TerrainBuilders.cs:7
pub struct TerrainNodeData {
pub CenterX: F<f64>,
pub CenterZ: F<f64>,
pub Size: F<f64>,
pub N: F<i32>,
pub Ring: F<i32>,
pub IsEmpty: F<bool>,
pub MinHeight: F<f32>,
pub MaxHeight: F<f32>,
pub Heights: F<Arr<f32>>,
pub Dominant: F<Arr<u8>>,
pub Surfaces: F<Arr<IslandSurface>>,
pub Default: F<IslandSurface>,
pub Ice: F<Arr<u8>>,
pub Wet: F<Arr<u8>>,
pub Bar: F<Arr<u8>>,
pub Top: F<Arr<f32>>,
pub Place: F<Arr<u8>>,
pub MissingHydro: F<bool>,
pub MissingKeys: F<Arr<i64>>,
pub _steep: F<f32>,
}
impl Body for TerrainNodeData {
fn mark(&self, r: &mut Region) { self.Heights.mark(r); self.Dominant.mark(r); self.Surfaces.mark(r); self.Ice.mark(r); self.Wet.mark(r); self.Bar.mark(r); self.Top.mark(r); self.Place.mark(r); self.MissingKeys.mark(r); }
}
impl TerrainNodeData {
pub unsafe fn make() -> Ref<TerrainNodeData> {
let __o: Ref<TerrainNodeData> = Ref::new(zero());
*__o._steep.p() = (-1f32);
__o
}
}

impl TerrainNodeData {
/// TerrainBuilders.cs:27
#[inline]
pub unsafe fn get_Stride(this: &TerrainNodeData) -> i32 {
(((*this.N.p()) + 1i32) + (2i32 * (*this.Ring.p())))
}
/// TerrainBuilders.cs:28
#[inline]
pub unsafe fn get_Spacing(this: &TerrainNodeData) -> f64 {
((*this.Size.p()) / ((*this.N.p()) as f64))
}
/// TerrainBuilders.cs:29
#[inline]
pub unsafe fn HeightAt(this: &TerrainNodeData, x: i32, y: i32) -> f32 {
(*(*this.Heights.p()).at((((y + (*this.Ring.p())) * TerrainNodeData::get_Stride(this)) + (x + (*this.Ring.p())))))
}
/// TerrainBuilders.cs:30
#[inline]
pub unsafe fn IceAt(this: &TerrainNodeData, x: i32, y: i32) -> f32 {
(if ((*this.Ice.p()).is_null()) { 0f32 } else { (((*(*this.Ice.p()).at(((y * ((*this.N.p()) + 1i32)) + x))) as f32) / 255f32) })
}
/// TerrainBuilders.cs:31
#[inline]
pub unsafe fn WetAt(this: &TerrainNodeData, x: i32, y: i32) -> f32 {
(if ((*this.Wet.p()).is_null()) { 0f32 } else { (((*(*this.Wet.p()).at(((y * ((*this.N.p()) + 1i32)) + x))) as f32) / 255f32) })
}
/// TerrainBuilders.cs:32
#[inline]
pub unsafe fn BarAt(this: &TerrainNodeData, x: i32, y: i32) -> f32 {
(if ((*this.Bar.p()).is_null()) { 0f32 } else { (((*(*this.Bar.p()).at(((y * ((*this.N.p()) + 1i32)) + x))) as f32) / 255f32) })
}
/// TerrainBuilders.cs:33
#[inline]
pub unsafe fn TopAt(this: &TerrainNodeData, x: i32, y: i32) -> f32 {
(if ((*this.Top.p()).is_null()) { 0f32 } else { (*(*this.Top.p()).at(((y * ((*this.N.p()) + 1i32)) + x))) })
}
/// TerrainBuilders.cs:34
#[inline]
pub unsafe fn PlaceAt(this: &TerrainNodeData, x: i32, y: i32, k: i32) -> u8 {
(if ((*this.Place.p()).is_null()) { 0u8 } else { (*(*this.Place.p()).at(((((y * ((*this.N.p()) + 1i32)) + x) * 4i32) + k))) })
}
/// TerrainBuilders.cs:40
#[inline]
pub unsafe fn KeepBounds(this: &TerrainNodeData) {
let _ = TerrainNodeData::get_Steep(this);
put_in(&raw mut (*this.Heights.p()), shared_in(this), zero::<Arr<f32>>());
put_in(&raw mut (*this.Dominant.p()), shared_in(this), zero::<Arr<u8>>());
put_in(&raw mut (*this.Surfaces.p()), shared_in(this), zero::<Arr<IslandSurface>>());
put_in(&raw mut (*this.Ice.p()), shared_in(this), { let __v1 = { let __v2 = zero::<Arr<u8>>(); put_in(&raw mut (*this.Bar.p()), shared_in(this), __v2.clone()); __v2 }; put_in(&raw mut (*this.Wet.p()), shared_in(this), __v1.clone()); __v1 });
put_in(&raw mut (*this.Top.p()), shared_in(this), zero::<Arr<f32>>());
put_in(&raw mut (*this.Place.p()), shared_in(this), zero::<Arr<u8>>());
}
/// TerrainBuilders.cs:49
pub unsafe fn get_Steep(this: &TerrainNodeData) -> f32 {
if (*this._steep.p()) >= 0f32 {
return (*this._steep.p());
}
let mut best: f32 = 0f32;
if !((*this.Heights.p()).is_null()) {
let mut inv: f32 = ((1f64 / TerrainNodeData::get_Spacing(this)) as f32);
{
let mut y: i32 = 0i32;
'l1: while y < (*this.N.p()) {
{
{
let mut x: i32 = 0i32;
'l2: while x < (*this.N.p()) {
{
let mut h: f32 = TerrainNodeData::HeightAt(this, x, y);
best = m::maxf(best, (m::maxf(m::absf((TerrainNodeData::HeightAt(this, (x + 1i32), y) - h)), m::absf((TerrainNodeData::HeightAt(this, x, (y + 1i32)) - h))) * inv));
}
x += 1;
}
}
}
y += 1;
}
}
}
return { let __v3 = best; (*this._steep.p()) = __v3; __v3 };

unreachable!()
}
/// TerrainBuilders.cs:67
#[inline]
pub unsafe fn SurfaceAt(this: &TerrainNodeData, x: i32, y: i32) -> IslandSurface {
let mut d: u8 = (*(*this.Dominant.p()).at(((y * ((*this.N.p()) + 1i32)) + x)));
return (if (d as i32) == 255i32 { (*this.Default.p()) } else { (*(*this.Surfaces.p()).at((d as i32))) });

unreachable!()
}
}
/// TerrainBuilders.cs:74
pub struct TerrainBuilders {}

impl TerrainBuilders {
/// TerrainBuilders.cs:85
pub unsafe fn PaintPlaces(data: &Ref<TerrainNodeData>) {
if ((*data).is_null()) {
return;
}
put_in(&raw mut (*(*data).Place.p()), (*data).is_shared(), zero::<Arr<u8>>());
if !PlaceGrounds::get_Any() {
return;
}
let mut n: i32 = (*(*data).N.p());
let mut w: i32 = (n + 1i32);
let mut spacing: f64 = ((*(*data).Size.p()) / (n as f64));
let mut x0: f64 = ((*(*data).CenterX.p()) - ((*(*data).Size.p()) / 2f64));
let mut z0: f64 = ((*(*data).CenterZ.p()) - ((*(*data).Size.p()) / 2f64));
if !PlaceGrounds::Overlaps((x0 - spacing), (z0 - spacing), ((x0 + (*(*data).Size.p())) + spacing), ((z0 + (*(*data).Size.p())) + spacing)) {
return;
}
let mut place: Arr<u8> = Arr::<u8>::new(((w * w) * 4i32));
let mut __room1: [f32; 4] = [zero::<f32>(); 4];
let mut pc: Span<f32> = Span::new(__room1.as_mut_ptr(), 4i32);
let mut anyPlace: bool = false;
let mut inv2: f32 = ((0.5f64 / spacing) as f32);
{
let mut y: i32 = 0i32;
'l2: while y <= n {
{
{
let mut x: i32 = 0i32;
'l3: while x <= n {
{
PlaceGrounds::Sample((x0 + ((x as f64) * spacing)), (z0 + ((y as f64) * spacing)), (spacing as f32), pc);
let mut keepFlat: f32 = 1f32;
let mut keep: f32 = 1f32;
let mut keepWay: f32 = 1f32;
if !((*(*data).Heights.p()).is_null()) {
let mut sx: f32 = ((TerrainNodeData::HeightAt(&*(*data), (x + 1i32), y) - TerrainNodeData::HeightAt(&*(*data), (x - 1i32), y)) * inv2);
let mut sz: f32 = ((TerrainNodeData::HeightAt(&*(*data), x, (y + 1i32)) - TerrainNodeData::HeightAt(&*(*data), x, (y - 1i32))) * inv2);
let mut sl: f32 = ((sx * sx) + (sz * sz)).sqrt();
keepFlat = (1f32 - m::clampf(((sl - 0.45f32) / 0.35f32), 0f32, 1f32));
keep = (1f32 - m::clampf(((sl - 0.7f32) / 0.5f32), 0f32, 1f32));
keepWay = (1f32 - m::clampf(((sl - 1.2f32) / 0.6f32), 0f32, 1f32));
}
let mut o: i32 = (((y * w) + x) * 4i32);
{
let mut k: i32 = 0i32;
'l4: while k < 4i32 {
{
let mut kk: f32 = (if (k == 0i32) || (k == 2i32) { keepFlat } else { (if k == 1i32 { keepWay } else { keep }) });
let mut v: u8 = (m::f32_i32(m::clampf((((*pc.at(k)) * kk) * 255f32), 0f32, 255f32)) as u8);
(*place.at((o + k))) = v;
if (v as i32) > 0i32 {
anyPlace = true;
}
}
k += 1;
}
}
}
x += 1;
}
}
}
y += 1;
}
}
if anyPlace {
put_in(&raw mut (*(*data).Place.p()), (*data).is_shared(), place.clone());
}
}
/// TerrainBuilders.cs:133
pub unsafe fn CarvePlaces(data: &Ref<TerrainNodeData>) {
if ((({ let __q1 = (*data).clone(); if !__q1.is_null() { (*__q1.Heights.p()).clone() } else { zero::<Arr<f32>>() } }).is_null())) || (!PlaceGrounds::get_Any()) {
return;
}
let mut spacing: f64 = ((*(*data).Size.p()) / ((*(*data).N.p()) as f64));
let mut x0: f64 = ((*(*data).CenterX.p()) - ((*(*data).Size.p()) / 2f64));
let mut z0: f64 = ((*(*data).CenterZ.p()) - ((*(*data).Size.p()) / 2f64));
let mut pad: f64 = (((*(*data).Ring.p()) as f64) * spacing);
if !PlaceGrounds::Overlaps((x0 - pad), (z0 - pad), ((x0 + (*(*data).Size.p())) + pad), ((z0 + (*(*data).Size.p())) + pad)) {
return;
}
let mut st: i32 = TerrainNodeData::get_Stride(&*(*data));
{
let mut y: i32 = (-(*(*data).Ring.p()));
'l2: while y <= ((*(*data).N.p()) + (*(*data).Ring.p())) {
{
{
let mut x: i32 = (-(*(*data).Ring.p()));
'l3: while x <= ((*(*data).N.p()) + (*(*data).Ring.p())) {
'c3: {
let mut o: i32 = (((y + (*(*data).Ring.p())) * st) + (x + (*(*data).Ring.p())));
let mut hv: f32 = PlaceGrounds::Adjust((x0 + ((x as f64) * spacing)), (z0 + ((y as f64) * spacing)), (*(*(*data).Heights.p()).at(o)));
if hv == (*(*(*data).Heights.p()).at(o)) {
break 'c3;
}
(*(*(*data).Heights.p()).at(o)) = hv;
if (((x >= 0i32) && (y >= 0i32)) && (x <= (*(*data).N.p()))) && (y <= (*(*data).N.p())) {
(*(*data).MinHeight.p()) = m::minf((*(*data).MinHeight.p()), (*(*(*data).Heights.p()).at(o)));
(*(*data).MaxHeight.p()) = m::maxf((*(*data).MaxHeight.p()), (*(*(*data).Heights.p()).at(o)));
}
}
x += 1;
}
}
}
y += 1;
}
}
}
/// TerrainBuilders.cs:156
pub unsafe fn BuildNode(cx: f64, cz: f64, size: f64, n: i32) -> Ref<TerrainNodeData> {
let mut ring: i32 = 8i32;
let mut spacing: f64 = (size / (n as f64));
let mut minX: f64 = ((cx - (size / 2f64)) - ((ring as f64) * spacing));
let mut maxX: f64 = ((cx + (size / 2f64)) + ((ring as f64) * spacing));
let mut minZ: f64 = ((cz - (size / 2f64)) - ((ring as f64) * spacing));
let mut maxZ: f64 = ((cz + (size / 2f64)) + ((ring as f64) * spacing));
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField(minX, minZ, maxX, maxZ);
let mut data: Ref<TerrainNodeData> = { let mut __o1 = TerrainNodeData::make(); (*__o1.CenterX.p()) = cx;(*__o1.CenterZ.p()) = cz;(*__o1.Size.p()) = size;(*__o1.N.p()) = n;(*__o1.Ring.p()) = ring;(*__o1.Default.p()) = TerrainSampler::get_DefaultSurface();(*__o1.Surfaces.p()) = (*field.Surfaces.p()).clone();(*__o1.MinHeight.p()) = TerrainSampler::get_FloorDepth();(*__o1.MaxHeight.p()) = TerrainSampler::get_FloorDepth();__o1 };
if TerrainSampler_Field::get_IsEmpty(&*field) {
(*data.IsEmpty.p()) = true;
return data;
}
let mut stride: i32 = ((n + 1i32) + (2i32 * ring));
let mut w: i32 = (n + 1i32);
let mut heights: Arr<f32> = Arr::<f32>::new((stride * stride));
let mut dominant: Arr<u8> = Arr::<u8>::new((w * w));
let mut ice: Arr<u8> = Arr::<u8>::new((w * w));
let mut wet: Arr<u8> = Arr::<u8>::new((w * w));
let mut barA: Arr<u8> = Arr::<u8>::new((w * w));
let mut topA: Arr<f32> = Arr::<f32>::new((w * w));
let mut anyHydro: bool = false;
let mut missing: bool = false;
let mut missingKeys: HashSet<i64> = zero::<HashSet<i64>>();
let mut floor: f32 = TerrainSampler::get_FloorDepth();
let mut min: f32 = f32::MAX;
let mut max: f32 = f32::MIN;
let mut any: bool = false;
let mut x0: f64 = (cx - (size / 2f64));
let mut z0: f64 = (cz - (size / 2f64));
let mut dip: bool = (spacing > 3f64);
let mut dipR: f32 = ((spacing * 0.75f64) as f32);
(*TerrainSampler_LodSpacing.p()) = (spacing as f32);
{
let mut __ret2: Ref<TerrainNodeData> = zero();
let __f = terraforge_rt::par::try_(|| -> i32 {
{
let mut y: i32 = (-ring);
'l3: while y <= (n + ring) {
{
let mut z: f64 = (z0 + ((y as f64) * spacing));
{
let mut x: i32 = (-ring);
'l4: while x <= (n + ring) {
{
let mut xx: f64 = (x0 + ((x as f64) * spacing));
let mut dom: i32 = zero::<i32>();
let mut hi: TerrainSampler_HydroInfo = zero::<TerrainSampler_HydroInfo>();
let mut h: f32 = TerrainSampler::Sample_2(&field, xx, z, true, (&raw const dom).cast_mut(), (&raw const hi).cast_mut());
let mut hGround: f32 = h;
let mut hyd: Ref<IslandHydrology> = zero::<Ref<IslandHydrology>>();
let mut lvl: f32 = zero::<f32>();
if (((((dip && (dom >= 0i32)) && (h > 1f32)) && { let __m5 = (*(*field.Islands.p()).at(dom)).Hydro.get(); (!__m5.is_null() && { hyd = __m5.clone(); true }) }) && IslandHydrology::RiverDip(&*hyd, xx, z, dipR, (&raw const lvl).cast_mut())) && (lvl > 0.5f32)) && ((lvl - 0.4f32) < h) {
h = (lvl - 0.4f32);
hi.Wet = m::maxf((hi.Wet), 0.7f32);
}
(*heights.at((((y + ring) * stride) + (x + ring)))) = h;
if hi.Missing {
missing = true;
({ if missingKeys.is_null() { missingKeys = HashSetV::<i64>::new(); } missingKeys.clone() }).Add(TerrainSampler_HydroInfo::get_MissingKey((&raw const hi).cast_mut()));
}
if (((x >= 0i32) && (x <= n)) && (y >= 0i32)) && (y <= n) {
(*dominant.at(((y * w) + x))) = (if dom < 0i32 { 255u8 } else { (dom as u8) });
if (((hi.Ice > 0f32) || (hi.Wet > 0f32)) || (hi.Bar > 0f32)) || (hi.CliffTop != 0f32) {
(*ice.at(((y * w) + x))) = (m::f32_i32((m::clampf((hi.Ice), 0f32, 1f32) * 255f32)) as u8);
(*wet.at(((y * w) + x))) = (m::f32_i32((m::clampf(TerrainBuilders::ShaderWetness((&raw const hi).cast_mut(), hGround, xx, z), 0f32, 1f32) * 255f32)) as u8);
(*barA.at(((y * w) + x))) = (m::f32_i32((m::clampf((hi.Bar), 0f32, 1f32) * 255f32)) as u8);
(*topA.at(((y * w) + x))) = hi.CliffTop;
anyHydro = true;
}
if h < min {
min = h;
}
if h > max {
max = h;
}
}
if h > (floor + 0.05f32) {
any = true;
}
}
x += 1;
}
}
}
y += 1;
}
}

0i32
});
(*TerrainSampler_LodSpacing.p()) = 0f32;
match __f {
Ok(0i32) => {}
Ok(1i32) => { return __ret2; }
Ok(_) => unreachable!(),
Err(__e) => terraforge_rt::par::rethrow(__e),
}
}
(*data.IsEmpty.p()) = (!any);
put_in(&raw mut (*data.Heights.p()), data.is_shared(), heights.clone());
put_in(&raw mut (*data.Dominant.p()), data.is_shared(), dominant.clone());
if anyHydro {
put_in(&raw mut (*data.Ice.p()), data.is_shared(), ice.clone());
put_in(&raw mut (*data.Wet.p()), data.is_shared(), wet.clone());
put_in(&raw mut (*data.Bar.p()), data.is_shared(), barA.clone());
put_in(&raw mut (*data.Top.p()), data.is_shared(), topA.clone());
}
(*data.MissingHydro.p()) = missing;
if !(missingKeys.is_null()) {
put_in(&raw mut (*data.MissingKeys.p()), data.is_shared(), (ListV::<i64>::from_vec(missingKeys.to_vec().as_slice().to_vec())).ToArray());
}
(*data.MinHeight.p()) = min;
(*data.MaxHeight.p()) = max;
return data;

unreachable!()
}
/// TerrainBuilders.cs:261
pub unsafe fn ShaderWetness(hi: *mut TerrainSampler_HydroInfo, mut h: f32, x: f64, z: f64) -> f32 {
let mut bank: f32 = (0.6f32 * (*hi).Wet);
let mut wl: f32 = (if !(((*hi).WaterLevel) == f32::NEG_INFINITY) { (*hi).WaterLevel } else { (*hi).BankLevel });
if (wl == f32::NEG_INFINITY) || ((*hi).Wet < 0.5f32) {
return bank;
}
if (*IslandHydrology_TrialRivers.p()) && (h > wl) {
let mut n: f32 = ((0.6f32 * TerrainSampler::ValueNoiseD((x / 14f64), (z / 14f64), 7177u32)) + (0.4f32 * TerrainSampler::ValueNoiseD((x / 5f64), (z / 5f64), 7193u32)));
let mut top: f32 = (0.12f32 + (2.1f32 * TerrainBuilders::Smooth(0.35f32, 0.8f32, n)));
let mut pt: f32 = m::minf(0.4f32, (0.5f32 * top));
let mut e: f32 = (h - wl);
h = (wl + (if e <= pt { (e * (0.4f32 / pt)) } else { (0.4f32 + ((e - pt) * (1f32 / (top - pt)))) }));
}
let mut s_: f32 = TerrainBuilders::Smooth((wl + 1.6f32), (wl - 0.25f32), h);
return m::maxf(bank, ((0.6f32 + (0.4f32 * s_)) * m::maxf(TerrainBuilders::Smooth(0.5f32, 0.85f32, (*hi).Wet), TerrainBuilders::Smooth(0.3f32, 0.9f32, s_))));

unreachable!()
}
/// TerrainBuilders.cs:281
#[inline]
pub unsafe fn Smooth(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// TerrainBuilders.cs:293
pub unsafe fn BuildHeightMap(minX: f64, minZ: f64, res: i32, cell: f64) -> Arr<f32> {
let mut heights: Arr<f32> = Arr::<f32>::new((res * res));
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField(minX, minZ, (minX + ((res as f64) * cell)), (minZ + ((res as f64) * cell)));
let mut floor: f32 = TerrainSampler::get_FloorDepth();
let mut po: i32 = m::clampi((terraforge_rt::par::ProcessorCount() / 2i32), 1i32, 3i32);
parallel_for(0i32, res, (po.clone()), |j: i32| { let mut z: f64 = (minZ + (((j as f64) + 0.5f64) * cell));
{
let mut i: i32 = 0i32;
'l1: while i < res {
{
let mut x: f64 = (minX + (((i as f64) + 0.5f64) * cell));
let mut h: f32 = (if TerrainSampler_Field::get_IsEmpty(&*field) { floor } else { TerrainSampler::Sample(&field, x, z, false, (&mut zero::<i32>() as *mut _)) });
if PlaceGrounds::get_Any() {
h = PlaceGrounds::Adjust(x, z, h);
}
(*heights.at(((j * res) + i))) = m::minf(h, 2f32);
}
i += 1;
}
}
 });
return heights;

unreachable!()
}
}
