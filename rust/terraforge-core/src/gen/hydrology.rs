//! Logic/Hydrology.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// Hydrology.cs:9
pub struct RiverLine {
pub X: F<Arr<f64>>,
pub Z: F<Arr<f64>>,
pub W: F<Arr<f32>>,
pub Width: F<Arr<f32>>,
pub Slope: F<Arr<f32>>,
pub Foam: F<Arr<f32>>,
pub Along: F<Arr<f32>>,
pub Braid: F<Arr<f32>>,
pub Curv: F<Arr<f32>>,
pub Still: F<bool>,
pub JoinWidth: F<f32>,
pub JoinTo: F<Ref<RiverLine>>,
pub JoinK: F<i32>,
pub JoinCell: F<i32>,
pub Form: F<Ref<RiverForm_Form>>,
pub SeaFade: F<f32>,
pub ToSea: F<bool>,
pub Bed: F<Arr<f32>>,
pub Orig: F<Arr<f32>>,
pub FallId: F<Arr<i16>>,
}
impl Body for RiverLine {
fn mark(&self, r: &mut Region) { self.X.mark(r); self.Z.mark(r); self.W.mark(r); self.Width.mark(r); self.Slope.mark(r); self.Foam.mark(r); self.Along.mark(r); self.Braid.mark(r); self.Curv.mark(r); self.JoinTo.mark(r); self.Form.mark(r); self.Bed.mark(r); self.Orig.mark(r); self.FallId.mark(r); }
}
impl RiverLine {
pub unsafe fn make() -> Ref<RiverLine> {
let __o: Ref<RiverLine> = Ref::new(zero());
*__o.JoinCell.p() = (-1i32);
__o
}
}

impl RiverLine {
/// Hydrology.cs:32
#[inline]
pub unsafe fn get_Count(this: &RiverLine) -> i32 {
(*this.X.p()).Length()
}
}
/// Hydrology.cs:36
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DeltaLobe {
pub Cx: f64,
pub Cz: f64,
pub Tx: f64,
pub Tz: f64,
pub Ra: f32,
pub Rc: f32,
}
impl Val for DeltaLobe {
const PLAIN: bool = true;
}
impl DeltaLobe {
pub unsafe fn make() -> DeltaLobe {
let mut __o: DeltaLobe = zero();
__o
}
}

/// Hydrology.cs:42
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MistPoint {
pub X: f64,
pub Z: f64,
pub Y: f32,
pub Size: f32,
}
impl Val for MistPoint {
const PLAIN: bool = true;
}
impl MistPoint {
pub unsafe fn make() -> MistPoint {
let mut __o: MistPoint = zero();
__o
}
}

/// Hydrology.cs:52
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Waterfall {
pub LipX: f64,
pub LipZ: f64,
pub Tx: f64,
pub Tz: f64,
pub FootX: f64,
pub FootZ: f64,
pub PoolX: f64,
pub PoolZ: f64,
pub Top: f32,
pub Bottom: f32,
pub Width: f32,
pub PoolR: f32,
pub Reach: f32,
pub Kind: u8,
}
impl Val for Waterfall {
const PLAIN: bool = true;
}
impl Waterfall {
pub unsafe fn make() -> Waterfall {
let mut __o: Waterfall = zero();
__o
}
}

impl Waterfall {
/// Hydrology.cs:63
#[inline]
pub unsafe fn get_Height(this: *mut Waterfall) -> f32 {
((*this).Top - (*this).Bottom)
}
}
/// Hydrology.cs:68
pub struct FallKind {}

/// Hydrology.cs:85
pub struct IslandHydrology {
pub ConfluenceFalls: F<i32>,
pub Cascades: F<i32>,
pub Gx: F<i32>,
pub Gz: F<i32>,
pub Epoch: F<i32>,
pub HasFeatures: F<bool>,
pub N: F<i32>,
pub X0: F<f64>,
pub Z0: F<f64>,
pub Cell: F<f64>,
pub Delta: F<Arr<f32>>,
pub Ice: F<Arr<u8>>,
pub Lake: F<Arr<u16>>,
pub LakeLevels: F<Arr<f32>>,
pub Height: F<Arr<f32>>,
pub Rain: F<Arr<f32>>,
pub LakeNear: F<Arr<u8>>,
pub Rivers: F<List<Ref<RiverLine>>>,
pub Mists: F<List<MistPoint>>,
pub Falls: F<List<Waterfall>>,
pub SeaMouths: F<Arr<(f64, f64)>>,
pub Lobes: F<List<DeltaLobe>>,
pub SnowLine: F<f32>,
pub MaxHeight: F<f32>,
pub Stats: F<Str>,
pub FitStats: F<Str>,
pub _segs: F<Arr<IslandHydrology_Seg>>,
pub _rivAlong: F<Arr<Arr<f32>>>,
pub _rivLevel: F<Arr<Arr<f32>>>,
pub _falls: F<Arr<Waterfall>>,
pub _bStart: F<Arr<i32>>,
pub _bItems: F<Arr<i32>>,
pub _bn: F<i32>,
pub _bSize: F<f64>,
}
impl Body for IslandHydrology {
fn mark(&self, r: &mut Region) { self.Delta.mark(r); self.Ice.mark(r); self.Lake.mark(r); self.LakeLevels.mark(r); self.Height.mark(r); self.Rain.mark(r); self.LakeNear.mark(r); self.Rivers.mark(r); self.Mists.mark(r); self.Falls.mark(r); self.SeaMouths.mark(r); self.Lobes.mark(r); self.Stats.mark(r); self.FitStats.mark(r); self._segs.mark(r); self._rivAlong.mark(r); self._rivLevel.mark(r); self._falls.mark(r); self._bStart.mark(r); self._bItems.mark(r); }
}
impl IslandHydrology {
pub unsafe fn make() -> Ref<IslandHydrology> {
let __o: Ref<IslandHydrology> = Ref::new(zero());
*__o.Rivers.p() = ListV::<Ref<RiverLine>>::new();
*__o.Mists.p() = ListV::<MistPoint>::new();
*__o.Falls.p() = ListV::<Waterfall>::new();
*__o.Lobes.p() = ListV::<DeltaLobe>::new();
*__o.Stats.p() = s!("");
*__o.FitStats.p() = s!("");
*__o._segs.p() = Arr::<IslandHydrology_Seg>::new(0);
*__o._rivAlong.p() = Arr::<Arr<f32>>::new(0);
*__o._rivLevel.p() = Arr::<Arr<f32>>::new(0);
*__o._falls.p() = Arr::<Waterfall>::new(0);
__o
}
}

impl IslandHydrology {
/// Hydrology.cs:111
#[inline]
pub unsafe fn get_MinX(this: &IslandHydrology) -> f64 {
(*this.X0.p())
}
/// Hydrology.cs:112
#[inline]
pub unsafe fn get_MinZ(this: &IslandHydrology) -> f64 {
(*this.Z0.p())
}
/// Hydrology.cs:113
#[inline]
pub unsafe fn get_MaxX(this: &IslandHydrology) -> f64 {
((*this.X0.p()) + (((*this.N.p()) as f64) * (*this.Cell.p())))
}
/// Hydrology.cs:114
#[inline]
pub unsafe fn get_MaxZ(this: &IslandHydrology) -> f64 {
((*this.Z0.p()) + (((*this.N.p()) as f64) * (*this.Cell.p())))
}
}
/// Hydrology.cs:117
#[derive(Clone, Copy)]
#[repr(C)]
pub struct IslandHydrology_Seg {
pub Ax: f64,
pub Az: f64,
pub Bx: f64,
pub Bz: f64,
pub Wa: f32,
pub Wb: f32,
pub Ha: f32,
pub Hb: f32,
pub Oa: f32,
pub Ob: f32,
pub F: i16,
pub Sl: f32,
pub Ka: f32,
pub Kb: f32,
pub Ba: f32,
pub Bb: f32,
pub Aa: f32,
pub Ab: f32,
pub R: i32,
pub K: i32,
pub Mx: f64,
pub Mz: f64,
pub Keep: f32,
pub Self_: f32,
pub O: f32,
pub Top: f32,
pub A: f32,
pub C: f32,
pub Lo: f32,
pub Hi: f32,
pub LoT: f32,
pub HiT: f32,
}
impl Val for IslandHydrology_Seg {
const PLAIN: bool = true;
}
impl IslandHydrology_Seg {
pub unsafe fn make() -> IslandHydrology_Seg {
let mut __o: IslandHydrology_Seg = zero();
__o
}
}

impl IslandHydrology_Seg {
/// Hydrology.cs:138
#[inline]
pub unsafe fn Reach(this: *mut IslandHydrology_Seg) {
(*this).Mx = (((*this).Ax + (*this).Bx) * 0.5f64);
(*this).Mz = (((*this).Az + (*this).Bz) * 0.5f64);
let mut half: f32 = (((((((*this).Bx - (*this).Ax) * ((*this).Bx - (*this).Ax)) + (((*this).Bz - (*this).Az) * ((*this).Bz - (*this).Az))).sqrt() * 0.5f64) as f32) + 0.05f32);
let mut h: f32 = m::maxf(((*this).Ha), ((*this).Hb));
(*this).Keep = (m::maxf(((h * 4f32) + 30f32), ((h * 2.5f32) + 80f32)) + half);
(*this).Self_ = (h + half);
let mut hr: f32 = (m::maxf(h, 1.6f32) * 1.4f32);
let mut a: f32 = (hr * 1.3f32);
let mut flood: f32 = (hr * 3f32);
let mut floodT: f32 = ((flood * (1f32 - IslandHydrology::SmoothStep(0.015f32, 0.1f32, (*this).Sl))) + 0.05f32);
(*this).O = m::minf(((*this).Wa), ((*this).Wb));
(*this).Top = m::maxf(((*this).Wa), ((*this).Wb));
(*this).A = ((a + 1f32) + half);
(*this).C = (((hr * 3.1f32) + 5f32) + half);
(*this).Lo = ((a + 4f32) + flood);
(*this).Hi = ((a + 220f32) + flood);
(*this).LoT = ((a + 4f32) + floodT);
(*this).HiT = ((a + 220f32) + floodT);
}
/// Hydrology.cs:156
#[inline]
pub unsafe fn Reaches(this: *mut IslandHydrology_Seg, x: f64, z: f64, h0: f32) -> bool {
let mut fx: f64 = (x - (*this).Mx);
let mut fz: f64 = (z - (*this).Mz);
let mut far2: f64 = ((fx * fx) + (fz * fz));
let mut span: f32 = (if h0 > (*this).O { m::minf(m::maxf(((h0 - (*this).O) * 1.8f32), ((*this).Lo)), ((*this).Hi)) } else { (*this).Hi });
let mut r: f64 = ((m::maxf(((*this).A + span), ((*this).C)) + 0.05f32) as f64);
if far2 > (r * r) {
return false;
}
if (((x - (*this).Ax) * ((*this).Bx - (*this).Ax)) + ((z - (*this).Az) * ((*this).Bz - (*this).Az))) < 0f64 {
return true;
}
let mut dh: f32 = m::maxf(((h0 - (*this).O) + 1.7f32), ((*this).Top - h0));
r = ((m::maxf(((*this).A + m::minf(m::maxf((dh * 1.8f32), ((*this).LoT)), ((*this).HiT))), ((*this).C)) + 0.05f32) as f64);
return (far2 <= (r * r));

unreachable!()
}
}
/// Hydrology.cs:187
pub static IslandHydrology_TrialRivers: Lazy<bool> = Lazy::new(|| unsafe { (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_BW")) != s!("0")) });
/// Hydrology.cs:190
pub static IslandHydrology_DbgX: F<f64> = F::new(m::NAND);
/// Hydrology.cs:190
pub static IslandHydrology_DbgZ: F<f64> = F::new(m::NAND);
/// Hydrology.cs:191
pub static IslandHydrology_DbgOut: F<StringBuilder> = F::new(unsafe { std::mem::zeroed() });
impl IslandHydrology {
/// Hydrology.cs:195
#[inline]
pub unsafe fn BendIntensity(kap: f32, half: f32) -> f32 {
m::clampf(((10f32 - (1f32 / m::maxf(((m::absf(kap) * 2f32) * half), 0.0001f32))) / 8f32), 0f32, 1f32)
}
/// Hydrology.cs:208
pub unsafe fn GridHeight(this: &IslandHydrology, x: f64, z: f64, g: *mut f32) -> bool {
(*g) = 0f32;
if (!(*this.HasFeatures.p())) || (((*this.Height.p()).is_null())) {
return false;
}
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
if (((fx < 0f64) || (fz < 0f64)) || (fx >= (((*this.N.p()) - 1i32) as f64))) || (fz >= (((*this.N.p()) - 1i32) as f64)) {
return false;
}
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
#[inline]
unsafe fn Row(this: &IslandHydrology, i: i32, tx: f32, jj: i32) -> f32 {
let mut r: i32 = (m::clampi(jj, 0i32, ((*this.N.p()) - 1i32)) * (*this.N.p()));
let mut p0: f32 = (*(*this.Height.p()).at((r + m::maxi((i - 1i32), 0i32))));
let mut p1: f32 = (*(*this.Height.p()).at((r + i)));
let mut p2: f32 = (*(*this.Height.p()).at(((r + i) + 1i32)));
let mut p3: f32 = (*(*this.Height.p()).at((r + m::mini((i + 2i32), ((*this.N.p()) - 1i32)))));
return IslandHydrology::CatmullRom(p0, p1, p2, p3, tx);

unreachable!()
}
(*g) = IslandHydrology::CatmullRom(Row(this, i, tx, (j - 1i32)), Row(this, i, tx, j), Row(this, i, tx, (j + 1i32)), Row(this, i, tx, (j + 2i32)), tz);
return true;

unreachable!()
}
/// Hydrology.cs:226
#[inline]
pub unsafe fn CatmullRom(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
(p1 + ((0.5f32 * t) * ((p2 - p0) + (t * (((((2f32 * p0) - (5f32 * p1)) + (4f32 * p2)) - p3) + (t * (((3f32 * (p1 - p2)) + p3) - p0)))))))
}
/// Hydrology.cs:234
pub unsafe fn GridGradient(this: &IslandHydrology, x: f64, z: f64, gx: *mut f32, gz: *mut f32) -> bool {
(*gx) = { let __v1 = 0f32; (*gz) = __v1; __v1 };
if (!(*this.HasFeatures.p())) || (((*this.Height.p()).is_null())) {
return false;
}
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
if (((fx < 1f64) || (fz < 1f64)) || (fx >= (((*this.N.p()) - 2i32) as f64))) || (fz >= (((*this.N.p()) - 2i32) as f64)) {
return false;
}
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut __room2: [f32; 4] = [zero::<f32>(); 4];
let mut rv: Span<f32> = Span::new(__room2.as_mut_ptr(), 4i32);
let mut __room3: [f32; 4] = [zero::<f32>(); 4];
let mut rd: Span<f32> = Span::new(__room3.as_mut_ptr(), 4i32);
{
let mut q: i32 = 0i32;
'l4: while q < 4i32 {
{
let mut r: i32 = (((j - 1i32) + q) * (*this.N.p()));
let mut p0: f32 = (*(*this.Height.p()).at(((r + i) - 1i32)));
let mut p1: f32 = (*(*this.Height.p()).at((r + i)));
let mut p2: f32 = (*(*this.Height.p()).at(((r + i) + 1i32)));
let mut p3: f32 = (*(*this.Height.p()).at(((r + i) + 2i32)));
(*rv.at(q)) = IslandHydrology::CatmullRom(p0, p1, p2, p3, tx);
(*rd.at(q)) = IslandHydrology::CatmullRomD(p0, p1, p2, p3, tx);
}
q += 1;
}
}
(*gx) = (IslandHydrology::CatmullRom((*rd.at(0i32)), (*rd.at(1i32)), (*rd.at(2i32)), (*rd.at(3i32)), tz) / ((*this.Cell.p()) as f32));
(*gz) = (IslandHydrology::CatmullRomD((*rv.at(0i32)), (*rv.at(1i32)), (*rv.at(2i32)), (*rv.at(3i32)), tz) / ((*this.Cell.p()) as f32));
return true;

unreachable!()
}
/// Hydrology.cs:257
#[inline]
pub unsafe fn SmoothMin(a: f32, b: f32, k: f32) -> f32 {
let mut hh: f32 = (m::maxf((k - m::absf((a - b))), 0f32) / k);
return (m::minf(a, b) - (((hh * hh) * k) * 0.25f32));

unreachable!()
}
/// Hydrology.cs:264
#[inline]
pub unsafe fn GridEdgeFade(this: &IslandHydrology, x: f64, z: f64) -> f32 {
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
let mut e: f64 = m::mind(m::mind(fx, fz), m::mind(((((*this.N.p()) - 2i32) as f64) - fx), ((((*this.N.p()) - 2i32) as f64) - fz)));
return IslandHydrology::SmoothStep(2f32, 8f32, (e as f32));

unreachable!()
}
/// Hydrology.cs:272
#[inline]
pub unsafe fn MonoCubic(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
let mut d0: f32 = (p1 - p0);
let mut d1: f32 = (p2 - p1);
let mut d2: f32 = (p3 - p2);
let mut m1: f32 = (if (d0 * d1) <= 0f32 { 0f32 } else { (((2f32 * d0) * d1) / (d0 + d1)) });
let mut m2: f32 = (if (d1 * d2) <= 0f32 { 0f32 } else { (((2f32 * d1) * d2) / (d1 + d2)) });
let mut t2: f32 = (t * t);
let mut t3: f32 = (t2 * t);
return (((((((2f32 * t3) - (3f32 * t2)) + 1f32) * p1) + (((t3 - (2f32 * t2)) + t) * m1)) + (((3f32 * t2) - (2f32 * t3)) * p2)) + ((t3 - t2) * m2));

unreachable!()
}
/// Hydrology.cs:282
#[inline]
pub unsafe fn MonoGrid(this: &IslandHydrology, a: &Arr<f32>, i: i32, j: i32, tx: f32, tz: f32) -> f32 {
let mut i0: i32 = m::maxi((i - 1i32), 0i32);
let mut i2: i32 = m::mini((i + 1i32), ((*this.N.p()) - 1i32));
let mut i3: i32 = m::mini((i + 2i32), ((*this.N.p()) - 1i32));
#[inline]
unsafe fn Row(this: &IslandHydrology, a: &Arr<f32>, i0: i32, i: i32, i2: i32, i3: i32, tx: f32, jj: i32) -> f32 {
let mut r: i32 = (m::clampi(jj, 0i32, ((*this.N.p()) - 1i32)) * (*this.N.p()));
return IslandHydrology::MonoCubic((*(*a).at((r + i0))), (*(*a).at((r + i))), (*(*a).at((r + i2))), (*(*a).at((r + i3))), tx);

unreachable!()
}
return IslandHydrology::MonoCubic(Row(this, a, i0, i, i2, i3, tx, (j - 1i32)), Row(this, a, i0, i, i2, i3, tx, j), Row(this, a, i0, i, i2, i3, tx, (j + 1i32)), Row(this, a, i0, i, i2, i3, tx, (j + 2i32)), tz);

unreachable!()
}
/// Hydrology.cs:293
#[inline]
pub unsafe fn CatmullRomD(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
(((0.5f32 * (p2 - p0)) + (t * ((((2f32 * p0) - (5f32 * p1)) + (4f32 * p2)) - p3))) + (((1.5f32 * t) * t) * (((3f32 * (p1 - p2)) + p3) - p0)))
}
/// Hydrology.cs:297
#[inline]
pub unsafe fn GridSlope(this: &IslandHydrology, x: f64, z: f64, gx: *mut f32, gz: *mut f32) -> bool {
(*gx) = { let __v1 = 0f32; (*gz) = __v1; __v1 };
if (!(*this.HasFeatures.p())) || (((*this.Height.p()).is_null())) {
return false;
}
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
if (((fx < 1f64) || (fz < 1f64)) || (fx >= (((*this.N.p()) - 2i32) as f64))) || (fz >= (((*this.N.p()) - 2i32) as f64)) {
return false;
}
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut c: i32 = ((j * (*this.N.p())) + i);
let mut h00: f32 = (*(*this.Height.p()).at(c));
let mut h10: f32 = (*(*this.Height.p()).at((c + 1i32)));
let mut h01: f32 = (*(*this.Height.p()).at((c + (*this.N.p()))));
let mut h11: f32 = (*(*this.Height.p()).at(((c + (*this.N.p())) + 1i32)));
(*gx) = ((((h10 - h00) * (1f32 - tz)) + ((h11 - h01) * tz)) / ((*this.Cell.p()) as f32));
(*gz) = ((((h01 - h00) * (1f32 - tx)) + ((h11 - h10) * tx)) / ((*this.Cell.p()) as f32));
return true;

unreachable!()
}
/// Hydrology.cs:313
#[inline]
pub unsafe fn SampleGrid(this: &IslandHydrology, x: f64, z: f64, delta: *mut f32, ice: *mut f32, lakeMask: *mut f32, lakeLevel: *mut f32) -> bool {
IslandHydrology::SampleGrid_2(this, x, z, delta, ice, lakeMask, lakeLevel, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _))
}
/// Hydrology.cs:317
pub unsafe fn SampleGrid_2(this: &IslandHydrology, x: f64, z: f64, delta: *mut f32, ice: *mut f32, lakeMask: *mut f32, lakeLevel: *mut f32, lakeNear: *mut f32, gridH: *mut f32) -> bool {
(*delta) = 0f32;
(*ice) = 0f32;
(*lakeMask) = 0f32;
(*lakeLevel) = f32::NEG_INFINITY;
(*lakeNear) = 0f32;
(*gridH) = 0f32;
if !(*this.HasFeatures.p()) {
return false;
}
let mut fx: f64 = (((x - (*this.X0.p())) / (*this.Cell.p())) - 0.5f64);
let mut fz: f64 = (((z - (*this.Z0.p())) / (*this.Cell.p())) - 0.5f64);
if (((fx < 0f64) || (fz < 0f64)) || (fx >= (((*this.N.p()) - 1i32) as f64))) || (fz >= (((*this.N.p()) - 1i32) as f64)) {
return false;
}
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut c: i32 = ((j * (*this.N.p())) + i);
let mut w00: f32 = ((1f32 - tx) * (1f32 - tz));
let mut w10: f32 = (tx * (1f32 - tz));
let mut w01: f32 = ((1f32 - tx) * tz);
let mut w11: f32 = (tx * tz);
(*delta) = IslandHydrology::MonoGrid(this, &((*this.Delta.p()).clone()), i, j, tx, tz);
let mut edge: i32 = m::mini(m::mini(i, j), m::mini((((*this.N.p()) - 2i32) - i), (((*this.N.p()) - 2i32) - j)));
if edge < 6i32 {
(*delta) *= (edge as f32) / 6f32;
}
(*ice) = (((((((*(*this.Ice.p()).at(c)) as f32) * w00) + (((*(*this.Ice.p()).at((c + 1i32))) as f32) * w10)) + (((*(*this.Ice.p()).at((c + (*this.N.p())))) as f32) * w01)) + (((*(*this.Ice.p()).at(((c + (*this.N.p())) + 1i32))) as f32) * w11)) / 255f32);
if !((*this.LakeNear.p()).is_null()) {
(*lakeNear) = (((((((*(*this.LakeNear.p()).at(c)) as f32) * w00) + (((*(*this.LakeNear.p()).at((c + 1i32))) as f32) * w10)) + (((*(*this.LakeNear.p()).at((c + (*this.N.p())))) as f32) * w01)) + (((*(*this.LakeNear.p()).at(((c + (*this.N.p())) + 1i32))) as f32) * w11)) / 255f32);
if (*lakeNear) > 0f32 {
(*gridH) = IslandHydrology::MonoGrid(this, &((*this.Height.p()).clone()), i, j, tx, tz);
}
}
if ((*(*this.Lake.p()).at(c)) as i32) != 0i32 {
(*lakeMask) += w00;
(*lakeLevel) = (*(*this.LakeLevels.p()).at((((*(*this.Lake.p()).at(c)) as i32) - 1i32)));
}
if ((*(*this.Lake.p()).at((c + 1i32))) as i32) != 0i32 {
(*lakeMask) += w10;
(*lakeLevel) = (*(*this.LakeLevels.p()).at((((*(*this.Lake.p()).at((c + 1i32))) as i32) - 1i32)));
}
if ((*(*this.Lake.p()).at((c + (*this.N.p())))) as i32) != 0i32 {
(*lakeMask) += w01;
(*lakeLevel) = (*(*this.LakeLevels.p()).at((((*(*this.Lake.p()).at((c + (*this.N.p())))) as i32) - 1i32)));
}
if ((*(*this.Lake.p()).at(((c + (*this.N.p())) + 1i32))) as i32) != 0i32 {
(*lakeMask) += w11;
(*lakeLevel) = (*(*this.LakeLevels.p()).at((((*(*this.Lake.p()).at(((c + (*this.N.p())) + 1i32))) as i32) - 1i32)));
}
return true;

unreachable!()
}
/// Hydrology.cs:352
#[inline]
pub unsafe fn SampleRivers(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32) {
IslandHydrology::SampleRivers_2(this, x, z, h, wet, waterLevel, (&mut zero::<f32>() as *mut _));
}
/// Hydrology.cs:360
#[inline]
pub unsafe fn SampleRivers_2(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32, bar: *mut f32) {
IslandHydrology::SampleRivers_3(this, x, z, h, wet, waterLevel, bar, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _));
}
/// Hydrology.cs:364
#[inline]
pub unsafe fn SampleRivers_3(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32, bar: *mut f32, riverDist: *mut f32, riverHalf: *mut f32) {
IslandHydrology::SampleRivers_5(this, x, z, h, wet, waterLevel, bar, riverDist, riverHalf, (&mut zero::<i32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (-1i32));
}
/// Hydrology.cs:369
#[inline]
pub unsafe fn SampleRivers_4(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32, bar: *mut f32, waterSlope: *mut f32) {
IslandHydrology::SampleRivers_5(this, x, z, h, wet, waterLevel, bar, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<i32>() as *mut _), waterSlope, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (-1i32));
}
/// Hydrology.cs:382
#[inline]
pub unsafe fn SampleRiversAndRock_2(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32, bar: *mut f32, waterSlope: *mut f32, rockLevel: *mut f32, bankLevel: *mut f32) {
IslandHydrology::SampleRivers_5(this, x, z, h, wet, waterLevel, bar, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<i32>() as *mut _), waterSlope, rockLevel, bankLevel, (-1i32));
}
/// Hydrology.cs:404
#[inline]
pub unsafe fn GroundWithout(this: &IslandHydrology, x: f64, z: f64, h0: f32, skipR: i32, otherWater: *mut f32) -> f32 {
let mut h: f32 = h0;
IslandHydrology::SampleRivers_5(this, x, z, (&raw const h).cast_mut(), (&mut zero::<f32>() as *mut _), otherWater, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<i32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), skipR);
return h;

unreachable!()
}
/// Hydrology.cs:413
pub unsafe fn RiverAbove(this: &IslandHydrology, x: f64, z: f64, skipR: i32, level: f32, half: f32) -> bool {
if ((*this._bStart.p()).is_null()) {
return false;
}
let mut bx: i32 = m::f64_i32(((x - (*this.X0.p())) / (*this._bSize.p())));
let mut bz: i32 = m::f64_i32(((z - (*this.Z0.p())) / (*this._bSize.p())));
if (((bx < 0i32) || (bz < 0i32)) || (bx >= (*this._bn.p()))) || (bz >= (*this._bn.p())) {
return false;
}
let mut b: i32 = ((bz * (*this._bn.p())) + bx);
{
let mut k: i32 = (*(*this._bStart.p()).at(b));
'l1: while k < (*(*this._bStart.p()).at((b + 1i32))) {
'c1: {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at((*(*this._bItems.p()).at(k)));
let mut up: f32 = (((*s_).Top - level) - 2f32);
if ((*s_).R == skipR) || (up <= 0f32) {
break 'c1;
}
let mut fx: f64 = (x - (*s_).Mx);
let mut fz: f64 = (z - (*s_).Mz);
let mut far: f64 = ((((((*s_).Self_ * 1.35f32) + half) + 3f32) + (up / 0.9f32)) as f64);
if ((fx * fx) + (fz * fz)) > (far * far) {
break 'c1;
}
let mut vx: f64 = ((*s_).Bx - (*s_).Ax);
let mut vz: f64 = ((*s_).Bz - (*s_).Az);
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut t: f64 = (if len2 > 1E-09f64 { m::clampd(((((x - (*s_).Ax) * vx) + ((z - (*s_).Az) * vz)) / len2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = (x - ((*s_).Ax + (vx * t)));
let mut dz: f64 = (z - ((*s_).Az + (vz * t)));
let mut d: f32 = ((((dx * dx) + (dz * dz)).sqrt()) as f32);
let mut hs: f32 = ((*s_).Ha + (((*s_).Hb - (*s_).Ha) * (t as f32)));
let mut W: f32 = ((*s_).Wa + (((*s_).Wb - (*s_).Wa) * (t as f32)));
if ((W - level) - 2f32) > (0.9f32 * m::maxf(0f32, (((d - half) - hs) - 3f32))) {
return true;
}
}
k += 1;
}
}
return false;

unreachable!()
}
/// Hydrology.cs:436
pub unsafe fn SampleRivers_5(this: &IslandHydrology, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32, bar: *mut f32, riverDist: *mut f32, riverHalf: *mut f32, bestSeg: *mut i32, waterSlope: *mut f32, rockLevel: *mut f32, bankLevel: *mut f32, skipR: i32) {
(*rockLevel) = 0f32;
(*bankLevel) = f32::NEG_INFINITY;
(*bestSeg) = (-1i32);
(*waterSlope) = 0f32;
(*riverDist) = f32::INFINITY;
(*riverHalf) = 0f32;
(*wet) = 0f32;
(*bar) = 0f32;
let mut barBest: f32 = 0f32;
(*waterLevel) = f32::NEG_INFINITY;
if ((*this._bStart.p()).is_null()) {
return;
}
let mut bx: i32 = m::f64_i32(((x - (*this.X0.p())) / (*this._bSize.p())));
let mut bz: i32 = m::f64_i32(((z - (*this.Z0.p())) / (*this._bSize.p())));
if (((bx < 0i32) || (bz < 0i32)) || (bx >= (*this._bn.p()))) || (bz >= (*this._bn.p())) {
return;
}
let mut b: i32 = ((bz * (*this._bn.p())) + bx);
let mut s0: i32 = (*(*this._bStart.p()).at(b));
let mut s1: i32 = (*(*this._bStart.p()).at((b + 1i32)));
if s0 == s1 {
return;
}
let mut h0: f32 = (*h);
let mut best: f32 = f32::INFINITY;
let mut bestDist: f32 = f32::INFINITY;
let mut uBest: f32 = f32::INFINITY;
let mut gorgeNear: bool = false;
let mut nearD: f32 = f32::INFINITY;
let mut nT: f32 = 0f32;
let mut nTRaw: f32 = 0f32;
let mut nHalf: f32 = 0f32;
let mut nHalfRaw: f32 = 0f32;
let mut nW: f32 = 0f32;
let mut nSide: f32 = 0f32;
let mut nDepth: f32 = 0f32;
let mut nReach: f32 = 0f32;
let mut nPb: f32 = 0f32;
let mut nB: f32 = 0f32;
let mut nWB: f32 = 0f32;
let mut nGorge: bool = false;
let mut holdMax: f32 = f32::NEG_INFINITY;
let mut holdR: i32 = (-1i32);
let mut nI: i32 = (-1i32);
let mut nInner: bool = false;
let mut __room1: [i32; 10] = [zero::<i32>(); 10];
let mut met: Span<i32> = Span::new(__room1.as_mut_ptr(), 10i32);
let mut nMet: i32 = 0i32;
let mut waterR: i32 = (-1i32);
let mut wob: f32 = (-1f32);
{
let mut k: i32 = s0;
'l2: while k < s1 {
'c2: {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at((*(*this._bItems.p()).at(k)));
if (*s_).R == skipR {
break 'c2;
}
let mut gorge: bool = ((((*s_).F) as i32) >= 0i32);
if gorge && (nMet < met.Length()) {
let mut known: bool = false;
{
let mut q: i32 = 0i32;
'l3: while q < nMet {
if (*met.at(q)) == (((*s_).F) as i32) {
known = true;
break 'l3;
}
q += 1;
}
}
if !known {
(*met.at(({ let __i4 = nMet; nMet = __i4 + 1; __i4 }))) = (((*s_).F) as i32);
}
}
if (!gorge) && (!IslandHydrology_Seg::Reaches(s_, x, z, h0)) {
break 'c2;
}
let mut vx: f64 = ((*s_).Bx - (*s_).Ax);
let mut vz: f64 = ((*s_).Bz - (*s_).Az);
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut tRaw: f64 = (if len2 > 1E-09f64 { ((((x - (*s_).Ax) * vx) + ((z - (*s_).Az) * vz)) / len2) } else { 0f64 });
let mut t: f64 = m::clampd(tRaw, 0f64, 1f64);
let mut dx: f64 = (x - ((*s_).Ax + (vx * t)));
let mut dz: f64 = (z - ((*s_).Az + (vz * t)));
let mut d: f32 = ((((dx * dx) + (dz * dz)).sqrt()) as f32);
{
let mut hrM: f32 = (m::maxf(m::maxf(((*s_).Ha), ((*s_).Hb)), 1.6f32) * (if (*IslandHydrology_TrialRivers.p()) { 1.4f32 } else { 1f32 }));
let mut fl: f32 = (if gorge { 0f32 } else { (hrM * 3f32) });
let mut wMin: f32 = m::minf(((*s_).Wa), ((*s_).Wb));
let mut oMin: f32 = (if gorge { m::minf(((*s_).Oa), ((*s_).Ob)) } else { wMin });
let mut spanB: f32 = (if h0 > oMin { m::minf(m::maxf(((h0 - oMin) * 1.8f32), (((hrM * 1.3f32) + 4f32) + fl)), (((hrM * 1.3f32) + 220f32) + fl)) } else { (((hrM * 1.3f32) + 220f32) + fl) });
let mut bound: f32 = (m::maxf(((hrM * 1.3f32) + spanB), ((hrM * (if (*IslandHydrology_TrialRivers.p()) { 3.1f32 } else { 2.1f32 })) + 4f32)) + 1f32);
if gorge {
let mut cutB: f32 = (m::maxf(((*s_).Oa), ((*s_).Ob)) - wMin);
let mut wfB: f32 = ((((m::maxf(((hrM * 1.25f32) + 1.5f32), (hrM + (cutB * 0.12f32))) * 1.15f32) + 2f32) + (0.1f32 * cutB)) + (if (*GenExperiments_Gorges.p()) { (6f32 + (0.16f32 * cutB)) } else { 0f32 }));
bound = m::maxf(bound, ((wfB + (m::maxf(0f32, ((h0 - wMin) + 2f32)) / 1.5040001f32)) + 12f32));
}
if d > bound {
break 'c2;
}
}
gorgeNear = gorgeNear | gorge;
let mut hw: f32 = 1f32;
if gorge {
hw = IslandHydrology::HeadWallWeight((*this._falls.p()).at((((*s_).F) as i32)), x, z);
if ((hw < 1f32) && (tRaw > 0.05f64)) && (d < ((m::maxf(((*s_).Ha), ((*s_).Hb)) * 1.3f32) + 2f32)) {
hw = 1f32;
}
}
let mut half: f32 = ((*s_).Ha + (((*s_).Hb - (*s_).Ha) * (t as f32)));
if (!gorge) && ((tRaw < 0f64) || (tRaw > 1f64)) {
let mut rl: Ref<RiverLine> = (*(*this.Rivers.p()).at(((*s_).R))).clone();
let mut kb: i32 = (if tRaw < 0f64 { ((*s_).K - 1i32) } else { ((*s_).K + 2i32) });
if (kb >= 0i32) && (kb < RiverLine::get_Count(&*rl)) {
let mut hb: f32 = (0.5f32 * (*(*rl.Width.p()).at(kb)));
let mut past: f64 = (if tRaw < 0f64 { (-tRaw) } else { (tRaw - 1f64) });
if hb < half {
half = (hb + ((half - hb) * (m::clampd((1f64 - (past * 4f64)), 0f64, 1f64) as f32)));
}
}
}
let mut W: f32 = ((*s_).Wa + (((*s_).Wb - (*s_).Wa) * (t as f32)));
let mut O: f32 = (if gorge { ((*s_).Oa + (((*s_).Ob - (*s_).Oa) * (t as f32))) } else { W });
if tRaw < 0f64 {
let mut up: f32 = IslandHydrology::LevelAt(this, (*s_).R, (*s_).K, ((*s_).Aa - (((-tRaw) * len2.sqrt()) as f32)));
if up > W {
W = up;
}
if W > O {
O = W;
}
}
if !gorge {
O = W;
}
let mut formD: f32 = 1f32;
let mut formAlt: f32 = 0f32;
if (*IslandHydrology_TrialRivers.p()) && (!gorge) {
let mut formW: f32 = zero::<f32>();
let mut formOff: f32 = zero::<f32>();
RiverForm::At(&((*(*this.Rivers.p()).at(((*s_).R))).clone()), (*s_).K, (t as f32), (&raw const formW).cast_mut(), (&raw const formD).cast_mut(), (&raw const formOff).cast_mut(), (&mut zero::<f32>() as *mut _));
W += formOff;
O = W;
half *= formW;
formAlt = RiverForm::Alternate(&((*(*this.Rivers.p()).at(((*s_).R))).clone()), (*s_).K, (t as f32));
}
let mut side: f32 = (((vx * (z - (*s_).Az)) - (vz * (x - (*s_).Ax))) as f32);
let mut kap: f32 = ((*s_).Ka + (((*s_).Kb - (*s_).Ka) * (t as f32)));
let mut B: f32 = ((*s_).Ba + (((*s_).Bb - (*s_).Ba) * (t as f32)));
let mut wB: f32 = (if (*IslandHydrology_TrialRivers.p()) { (1f32 - IslandHydrology::SmoothStep(12f32, 20f32, half)) } else { 0f32 });
let mut pb: f32 = (((m::clampf(((m::absf(kap) * half) * 7f32), 0f32, 1f32) * (1f32 - wB)) + (if wB > 0f32 { (IslandHydrology::BendIntensity(kap, half) * wB) } else { 0f32 })) * (1f32 - B));
let mut inner: bool = ((side * kap) > 0f32);
let mut pbValley: f32 = pb;
let mut innerValley: bool = inner;
if (formAlt != 0f32) && (wB > 0f32) {
kap += ((formAlt * wB) * (1f32 - IslandHydrology::SmoothStep(0.1f32, 0.4f32, pb))) / (13.6f32 * half);
pb = (((m::clampf(((m::absf(kap) * half) * 7f32), 0f32, 1f32) * (1f32 - wB)) + (IslandHydrology::BendIntensity(kap, half) * wB)) * (1f32 - B));
inner = ((side * kap) > 0f32);
}
let mut halfRaw: f32 = half;
let mut halfWet: f32 = half;
if d > (half * 0.4f32) {
if wob < 0f32 {
wob = IslandHydrology::BankWobble(x, z);
}
halfWet = (half * (0.75f32 + (0.6f32 * wob)));
half = IslandHydrology::WobbledHalf(half, wob, x, z);
}
half = m::maxf(half, 1.6f32);
halfRaw = m::maxf(halfRaw, 1.6f32);
halfWet = m::maxf(halfWet, 1.6f32);
let mut flood: f32 = (if gorge { 0f32 } else { (((halfRaw * 3f32) * (1f32 - IslandHydrology::SmoothStep(0.015f32, 0.1f32, (*s_).Sl))) * IslandHydrology::SmoothStep(1f32, 6f32, W)) });
let mut span: f32 = m::clampf((m::absf((h0 - O)) * 1.8f32), (((halfRaw * 1.3f32) + 4f32) + flood), (((halfRaw * 1.3f32) + 220f32) + flood));
if !innerValley {
span *= 1f32 - (0.55f32 * pbValley);
}
let mut barK: f32 = (1.1f32 + (0.9f32 * wB));
let mut reach: f32 = (if inner { (half * (1f32 + (barK * pb))) } else { half });
let mut reachRaw: f32 = (if inner { (halfRaw * (1f32 + (barK * pb))) } else { halfRaw });
let mut maxD: f32 = m::maxf(((halfRaw * 1.3f32) + span), (reachRaw + 4f32));
let mut cut: f32 = (O - W);
let mut wf: f32 = 0f32;
let mut wallK: f32 = 3.2f32;
if cut > 0.05f32 {
wf = ((m::maxf(((halfRaw * 1.25f32) + 1.5f32), (halfRaw + (cut * 0.12f32))) * (0.85f32 + (0.3f32 * TerrainSampler::ValueNoiseD((x / 18f64), (z / 18f64), 961u32)))) + ((2f32 + (0.1f32 * cut)) * (TerrainSampler::ValueNoiseD((x / 7f64), (z / 7f64), 965u32) - 0.5f32)));
if (*GenExperiments_Gorges.p()) {
let mut along: f64 = ((((*s_).Aa) as f64) + ((((*s_).Ab - (*s_).Aa) as f64) * t));
let mut across: f32 = (side / ((m::maxd(len2, (1E-09f64)).sqrt()) as f32));
let mut wRight: f32 = IslandHydrology::SmoothStep((-halfRaw), halfRaw, (-across));
#[inline]
unsafe fn Relief(along: f64, cut: f32, row: f64) -> f32 {
let mut aw: f64 = (along + (((TerrainSampler::ValueNoiseD((along / 29f64), row, 971u32) as f64) - 0.5f64) * 18f64));
let mut gl: f32 = m::absf((TerrainSampler::ValueNoiseD((aw / 17f64), row, 975u32) - 0.5f32));
let mut gully: f32 = (1f32 - IslandHydrology::SmoothStep(0.015f32, 0.06f32, gl));
let mut rib: f32 = (m::absf((TerrainSampler::ValueNoiseD((aw / 9f64), (row + 20f64), 981u32) - 0.5f32)) * 2f32);
return ((((gully * (3f32 + (0.1f32 * cut))) * (0.5f32 + TerrainSampler::ValueNoiseD((along / 53f64), row, 977u32))) - (rib * (1.5f32 + (0.04f32 * cut)))) + ((TerrainSampler::ValueNoiseD((along / 31f64), row, 979u32) - 0.5f32) * (3f32 + (0.06f32 * cut))));

unreachable!()
}
let mut relief: f32 = (if wRight <= 0f32 { Relief(along, cut, 3f64) } else { (if wRight >= 1f32 { Relief(along, cut, 9f64) } else { (Relief(along, cut, 3f64) + ((Relief(along, cut, 9f64) - Relief(along, cut, 3f64)) * wRight)) }) });
let mut hf: *mut Waterfall = (*this._falls.p()).at((((*s_).F) as i32));
let mut ahead: f64 = (((x - (*hf).LipX) * (*hf).Tx) + ((z - (*hf).LipZ) * (*hf).Tz));
wf += relief * IslandHydrology::SmoothStep(((*hf).PoolR + 6f32), (((*hf).PoolR * 2f32) + 24f32), (ahead as f32));
}
wf = m::maxf(wf, ((halfRaw * 1.1f32) + 0.5f32));
wallK = (3.2f32 * (0.47f32 + (0.35f32 * TerrainSampler::ValueNoiseD((x / 37f64), (z / 37f64), 963u32))));
maxD = m::maxf(maxD, ((wf + (m::maxf(0f32, (h0 - W)) / wallK)) + 10f32));
}
if d > maxD {
break 'c2;
}
let mut depth: f32 = zero::<f32>();
let mut target: f32 = zero::<f32>();
let mut bankH: f32 = 0.8f32;
if wB > 0f32 {
let mut here: f32 = ((0.5f32 + (half * 0.09f32)) * formD);
let mut sOut: f32 = (if inner { (-d) } else { d });
let mut shift: f32 = ((0.3f32 * pb) * half);
let mut deep: f32 = (here * (1f32 + ((0.5f32 * pb) * IslandHydrology::SmoothStep(((-0.25f32) * half), (0.25f32 * half), sOut))));
let mut across: f32 = (if sOut >= shift { ((sOut - shift) / m::maxf((half - shift), 0.05f32)) } else { ((shift - sOut) / (half + shift)) });
across = m::minf(across, 1f32);
bankH = (1.22f32 * here);
let mut face: f32 = (if inner { 0.5f32 } else { (0.5f32 + (10.93f32 * pb)) });
face = m::minf(face, m::maxf(0.5f32, (bankH / 1.6f32)));
depth = deep;
target = (if d < half { (O - (deep * (1f32 - (across * across)))) } else { (O + m::minf(bankH, ((d - half) * face))) });
if wB < 1f32 {
let mut d0: f32 = (((0.5f32 + (half * 0.09f32)) * formD) * (if inner { 1f32 } else { (1f32 + (0.6f32 * pb)) }));
let mut t0: f32 = (if d < half { (O - (d0 * (1f32 - ((d / half) * (d / half))))) } else { (O + (0.8f32 * m::minf(1f32, ((d - half) / ((0.25f32 * half) + 0.4f32))))) });
target = (t0 + ((target - t0) * wB));
depth = (d0 + ((depth - d0) * wB));
bankH = (0.8f32 + ((bankH - 0.8f32) * wB));
}
} else {
depth = (((0.5f32 + (half * 0.09f32)) * formD) * (if inner { 1f32 } else { (1f32 + (0.6f32 * pb)) }));
target = (if d < half { (O - (depth * (1f32 - ((d / half) * (d / half))))) } else { (O + (0.8f32 * m::minf(1f32, ((d - half) / ((0.25f32 * half) + 0.4f32))))) });
}
if d < nearD {
nearD = d;
nI = (*(*this._bItems.p()).at(k));
nT = (t as f32);
nTRaw = (tRaw as f32);
nHalfRaw = halfRaw;
nHalf = half;
nW = W;
nSide = side;
nDepth = depth;
nReach = reach;
nInner = inner;
nPb = pb;
nB = B;
nWB = wB;
nGorge = gorge;
}
let mut tt: f32 = IslandHydrology::SmoothStep(m::maxf((halfRaw * 1.3f32), reachRaw), m::maxf(((halfRaw * 1.3f32) + span), (reachRaw + 4f32)), d);
let mut v: f32 = (target + ((m::maxf(h0, (O + bankH)) - target) * tt));
if v > h0 {
v = h0;
}
if v < uBest {
uBest = v;
}
if cut > 0.05f32 {
let mut u: f32 = (d - wf);
let mut apron: f32 = 6f32;
let mut g: f32 = (if d < half { (W - (depth * (1f32 - ((d / half) * (d / half))))) } else { (if d < wf { (W + ((0.3f32 * (d - half)) / m::maxf((wf - half), 0.5f32))) } else { ((W + 0.3f32) + (wallK * (u - (6f32 * (1f32 - m::expf(((-u) / 6f32))))))) }) });
if d >= wf {
let mut gr: f32 = (g - W);
g += (0.9f32 * m::sinf(((gr * 0.6f32) + (5f32 * TerrainSampler::ValueNoiseD((x / 23f64), (z / 23f64), 969u32))))) * IslandHydrology::SmoothStep(0.5f32, 3f32, gr);
}
let mut vg: f32 = IslandHydrology::SmoothMin(v, g, (if (*GenExperiments_Gorges.p()) { 11f32 } else { 7f32 }));
v = (if hw < 1f32 { (v + ((m::minf(vg, v) - v) * hw)) } else { vg });
}
if h0 > 0f32 {
v = m::maxf(v, m::minf(h0, 0.05f32));
} else {
v = (h0 + ((m::minf(v, h0) - h0) * (1f32 - IslandHydrology::SmoothStep(1f32, 6f32, (-h0)))));
}
if (((((!gorge) && (W > 0.5f32)) && (tRaw > (-0.05f64))) && (tRaw < 1.05f64)) && (d > half)) && ((d - half) <= 3f32) {
let mut hs: f32 = ((W + 0.05f32) + (0.35f32 * IslandHydrology::SmoothStep(0f32, 1.5f32, (d - half))));
if hs > holdMax {
holdMax = hs;
holdR = (*s_).R;
}
}
if ((!((*IslandHydrology_DbgOut.p()).is_null())) && (m::absd((x - (*IslandHydrology_DbgX.p()))) < 0.01f64)) && (m::absd((z - (*IslandHydrology_DbgZ.p()))) < 0.01f64) {
{ let __b5 = (*IslandHydrology_DbgOut.p()).clone(); __b5.s().push_str("  seg "); Fmt::fmt_(&(*(*this._bItems.p()).at(k)), "", __b5.s()); __b5.s().push_str(" river "); Fmt::fmt_(&((*s_).R), "", __b5.s()); __b5.s().push_str(" point "); Fmt::fmt_(&((*s_).K), "", __b5.s()); Fmt::fmt_(&(if gorge { s!(" gorge") } else { s!("") }), "", __b5.s()); __b5.s().push_str(": t "); Fmt::fmt_(&tRaw, "0.00", __b5.s()); __b5.s().push_str(" d "); Fmt::fmt_(&d, "0.0", __b5.s()); __b5.s().push_str(" W "); Fmt::fmt_(&W, "0.00", __b5.s()); __b5.s().push_str(" O "); Fmt::fmt_(&O, "0.00", __b5.s()); __b5.s().push_str(" half "); Fmt::fmt_(&half, "0.0", __b5.s()); __b5.s().push_str(" target "); Fmt::fmt_(&target, "0.00", __b5.s()); __b5.s().push_str(" tt "); Fmt::fmt_(&tt, "0.00", __b5.s()); __b5.s().push_str(" h0 "); Fmt::fmt_(&h0, "0.00", __b5.s()); __b5.s().push_str(" -> "); Fmt::fmt_(&v, "0.00", __b5.s());  __b5.s().push('\n'); __b5 };
}
if v < best {
best = v;
(*bestSeg) = (*(*this._bItems.p()).at(k));
}
let mut wv: f32 = (1f32 - IslandHydrology::SmoothStep((halfWet * 0.9f32), ((halfWet * 2.4f32) + 2f32), d));
if wv > (*wet) {
(*wet) = wv;
}
if (d < (half * 1.05f32)) && (d < bestDist) {
bestDist = d;
(*waterLevel) = W;
(*waterSlope) = (*s_).Sl;
waterR = (*s_).R;
}
}
k += 1;
}
}
if (((((((best < f32::INFINITY) && (nI >= 0i32)) && ((waterR < 0i32) || (waterR == (*(*this._segs.p()).at(nI)).R))) && (!nGorge)) && (!gorgeNear)) && (nW > 0.5f32)) && (nTRaw > (-0.05f32))) && (nTRaw < 1.05f32) {
let mut over: f32 = (nearD - nHalf);
let mut u: f32 = (nearD / m::maxf(nHalf, 0.1f32));
if (u > 0.8f32) && (over < 6f32) {
let mut hold: f32 = (if over <= 0f32 { (nW - (nDepth * (1f32 - (u * u)))) } else { ((nW + 0.05f32) + (0.35f32 * IslandHydrology::SmoothStep(0f32, 1.5f32, over))) });
hold = m::minf(h0, hold);
let mut fade: f32 = (if over <= 0f32 { IslandHydrology::SmoothStep(0.8f32, 0.9f32, u) } else { (1f32 - IslandHydrology::SmoothStep(3f32, 6f32, over)) });
if best < hold {
best += (hold - best) * fade;
}
}
if ((over >= 0f32) && (holdR == (*(*this._segs.p()).at(nI)).R)) && (holdMax > best) {
best = m::maxf(best, m::minf(h0, holdMax));
}
}
if (best < f32::INFINITY) && (nI >= 0i32) {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at(nI);
let mut d: f32 = nearD;
let mut half: f32 = nHalf;
let mut W: f32 = nW;
if (((nWB > 0f32) && nInner) && (nPb > 0.05f32)) && ((waterR < 0i32) || (waterR == (*s_).R)) {
let mut shift: f32 = ((0.3f32 * nPb) * half);
let mut b0: f32 = (half * (1f32 - (0.6f32 * nPb)));
let mut past: f32 = (d - b0);
let mut barSlope: f32 = (0.14f32 + ((-0.088f32) * nPb));
let mut innerT: f32 = (if past <= 0f32 { ((W - nDepth) + (((d + shift) * nDepth) / m::maxf((b0 + shift), 0.05f32))) } else { (((W + 0.06f32) + (m::minf(past, (2f32 * half)) * barSlope)) + (m::maxf((past - (2f32 * half)), 0f32) * 0.3f32)) });
let mut wgt: f32 = ((nPb * nWB) * (1f32 - IslandHydrology::SmoothStep(nReach, (nReach + 4f32), d)));
let mut blended: f32 = (best + ((innerT - best) * wgt));
best = m::minf((if d <= half { blended } else { m::minf(best, blended) }), h0);
let mut rise: f32 = (best - W);
if d > (0.4f32 * half) {
barBest = m::maxf(barBest, ((((nWB * IslandHydrology::SmoothStep(0.2f32, 0.35f32, nPb)) * IslandHydrology::SmoothStep((-0.1f32), (-0.02f32), rise)) * (1f32 - IslandHydrology::SmoothStep(0.3f32, 0.45f32, rise))) * (1f32 - IslandHydrology::SmoothStep(nReach, (nReach + 2.5f32), d))));
}
}
if (((nWB < 1f32) && nInner) && (nPb > 0.05f32)) && ((waterR < 0i32) || (waterR == (*s_).R)) {
let mut b0: f32 = (half * (1f32 - (0.6f32 * nPb)));
if (d > b0) && (d < nReach) {
let mut u: f32 = ((d - b0) / m::maxf((nReach - b0), 0.5f32));
let mut beach: f32 = (((W + 0.25f32) + (0.6f32 * u)) + (0.15f32 * TerrainSampler::ValueNoiseD((x / 6f64), (z / 6f64), 941u32)));
let mut wgt: f32 = ((IslandHydrology::SmoothStep(0f32, 0.25f32, u) * nPb) * (1f32 - nWB));
if beach > best {
best += (beach - best) * wgt;
}
barBest = m::maxf(barBest, (wgt * (1f32 - IslandHydrology::SmoothStep(0.75f32, 1f32, u))));
}
}
if (nB > 0.02f32) && (d < nHalfRaw) {
let mut along: f32 = ((*s_).Aa + (((*s_).Ab - (*s_).Aa) * nT));
let mut vs: f32 = (((if nSide > 0f32 { 1f32 } else { (-1f32) }) * d) / nHalfRaw);
let mut uu: f64 = ((along as f64) / m::maxd(((nHalfRaw as f64) * 4.5f64), 8f64));
let mut th: f32 = 0f32;
{
let mut i: i32 = 0i32;
'l6: while i < 3i32 {
{
let mut c: f32 = m::clampf(((TerrainSampler::ValueNoiseD(uu, ((i as f64) * 13.7f64), (931u32 + (i as u32))) - 0.5f32) * 4f32), (-0.85f32), 0.85f32);
let mut tw: f32 = (0.09f32 + (0.05f32 * (i as f32)));
th = m::maxf(th, (1f32 - IslandHydrology::SmoothStep((tw * 0.5f32), tw, m::absf((vs - c)))));
}
i += 1;
}
}
let mut gravel: f32 = ((W + 0.35f32) + (0.45f32 * TerrainSampler::ValueNoiseD((x / 9f64), (z / 9f64), 947u32)));
let mut bt: f32 = (gravel + (((W - (nDepth * 0.8f32)) - gravel) * th));
best += (bt - best) * IslandHydrology::SmoothStep(0.03f32, 0.35f32, nB);
barBest = m::maxf(barBest, (nB * (1f32 - th)));
}
if h0 > 0f32 {
best = m::maxf(best, m::minf(h0, 0.05f32));
}
}
if ((skipR < 0i32) && ((*bestSeg) >= 0i32)) && (best < (h0 - 1f32)) {
let mut side: f32 = 0.9f32;
let mut lift: f32 = best;
{
let mut k: i32 = s0;
'l7: while k < s1 {
let mut r: i32 = (*(*this._segs.p()).at((*(*this._bItems.p()).at(k)))).R;
let mut e: i32 = k;
let mut over1: bool = false;
{
'l8: while (e < s1) && ((*(*this._segs.p()).at((*(*this._bItems.p()).at(e)))).R == r) {
over1 = over1 | ((*(*this._segs.p()).at((*(*this._bItems.p()).at(e)))).Top > (best + 1f32));
e += 1;
}
}
if over1 {
let mut near: f32 = f32::INFINITY;
let mut half: f32 = 0f32;
let mut W: f32 = 0f32;
{
let mut q: i32 = k;
'l9: while q < e {
'c9: {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at((*(*this._bItems.p()).at(q)));
let mut fx: f64 = (x - (*s_).Mx);
let mut fz: f64 = (z - (*s_).Mz);
let mut far: f64 = ((near + (*s_).Self_) as f64);
if ((fx * fx) + (fz * fz)) > (far * far) {
break 'c9;
}
let mut vx: f64 = ((*s_).Bx - (*s_).Ax);
let mut vz: f64 = ((*s_).Bz - (*s_).Az);
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut t: f64 = (if len2 > 1E-09f64 { m::clampd(((((x - (*s_).Ax) * vx) + ((z - (*s_).Az) * vz)) / len2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = (x - ((*s_).Ax + (vx * t)));
let mut dz: f64 = (z - ((*s_).Az + (vz * t)));
let mut d: f32 = ((((dx * dx) + (dz * dz)).sqrt()) as f32);
if d >= near {
break 'c9;
}
near = d;
half = ((*s_).Ha + (((*s_).Hb - (*s_).Ha) * (t as f32)));
W = ((*s_).Wa + (((*s_).Wb - (*s_).Wa) * (t as f32)));
}
q += 1;
}
}
if (((W + 0.4f32) - (0.9f32 * m::maxf(0f32, ((near - (half * 1.35f32)) - 11f32)))) > best) && (!(((waterR >= 0i32) && (waterR != r)) && ((*waterLevel) > (W - 1f32)))) {
if near > (half * 0.4f32) {
if wob < 0f32 {
wob = IslandHydrology::BankWobble(x, z);
}
half = IslandHydrology::WobbledHalf(half, wob, x, z);
}
half = m::maxf(half, 1.6f32);
let mut depth: f32 = (0.5f32 + (half * 0.09f32));
let mut over: f32 = (near - half);
let mut u: f32 = (near / half);
let mut down: f32 = (if (waterR >= 0i32) && (waterR != r) { (4f32 * m::maxf(0f32, (over - 1f32))) } else { (0.9f32 * m::maxf(0f32, (over - 3f32))) });
let mut hold: f32 = (if over <= 0f32 { (W - (depth * (1f32 - (u * u)))) } else { (((W + 0.05f32) + (0.35f32 * IslandHydrology::SmoothStep(0f32, 1.5f32, over))) - down) });
let mut under: f32 = ((if over <= 0f32 { ((W - (2.2f32 * depth)) - 0.6f32) } else { hold }) - best);
if under > 0f32 {
lift = m::maxf(lift, (best + ((hold - best) * IslandHydrology::SmoothStep(0f32, 1.5f32, under))));
}
}
}
k = e;
}
}
if lift > best {
best = m::minf(h0, lift);
}
}
if nMet > 0i32 {
let mut hb: f32 = (if best < f32::INFINITY { best } else { h0 });
let mut pool: bool = false;
{
let mut q: i32 = 0i32;
'l10: while q < nMet {
{
{ let __o12 = pool; let __r13 = IslandHydrology::Basin((*this._falls.p()).at((*met.at(q))), x, z, (&raw const hb).cast_mut(), wet, waterLevel); pool = __o12 | __r13; }
}
q += 1;
}
}
if pool {
best = (if h0 > 0f32 { m::maxf(hb, m::minf(h0, 0.05f32)) } else { hb });
}
}
if best < f32::INFINITY {
(*h) = best;
}
if gorgeNear {
(*rockLevel) = (m::minf(uBest, h0) - 1.5f32);
}
(*bar) = barBest;
if nI >= 0i32 {
(*riverDist) = nearD;
(*riverHalf) = nHalfRaw;
}
if (nI >= 0i32) && (nearD < ((nHalfRaw * 1.5f32) + 10f32)) {
(*bankLevel) = nW;
}
}
/// Hydrology.cs:890
#[inline]
pub unsafe fn BankWobble(x: f64, z: f64) -> f32 {
((NoiseTextures::LatticeNoise((x / 8f64), (z / 8f64), 3i32, 1337u32) * 0.65f32) + (NoiseTextures::LatticeNoise(((x / 4f64) + 37f64), ((z / 4f64) + 11f64), 3i32, 1337u32) * 0.35f32))
}
/// Hydrology.cs:904
#[inline]
pub unsafe fn WobbledHalf(half: f32, wob: f32, x: f64, z: f64) -> f32 {
let mut h: f32 = (half + (((0.6f32 * wob) - 0.25f32) * m::minf(half, 6f32)));
if half > 6f32 {
let mut n32: f32 = NoiseTextures::LatticeNoise(((x / 32f64) + 71f64), ((z / 32f64) + 23f64), 3i32, 1337u32);
let mut n16: f32 = NoiseTextures::LatticeNoise(((x / 16f64) + 13f64), ((z / 16f64) + 57f64), 3i32, 1337u32);
h += ((((n32 - 0.5f32) * 2f32) * m::minf((0.12f32 * half), 8f32)) + (((n16 - 0.5f32) * 2f32) * m::minf((0.06f32 * half), 4f32))) * IslandHydrology::SmoothStep(6f32, 20f32, half);
}
return h;

unreachable!()
}
/// Hydrology.cs:918
#[inline]
pub unsafe fn LevelAt(this: &IslandHydrology, r: i32, k: i32, a: f32) -> f32 {
let mut al: Arr<f32> = (*(*this._rivAlong.p()).at(r)).clone();
let mut lv: Arr<f32> = (*(*this._rivLevel.p()).at(r)).clone();
if a <= 0f32 {
return (*lv.at(0i32));
}
let mut ds: f32 = ((*al.last(1i32)) / (m::maxi(1i32, (al.Length() - 1i32)) as f32));
let mut j: i32 = m::clampi((k - m::f32_i32((((*al.at(k)) - a) / m::maxf(ds, 0.5f32)))), 0i32, k);
'l1: while (j > 0i32) && ((*al.at(j)) > a) {
j -= 1;
}
'l2: while (j < k) && ((*al.at((j + 1i32))) <= a) {
j += 1;
}
if j >= (al.Length() - 1i32) {
return (*lv.last(1i32));
}
let mut f: f32 = m::clampf(((a - (*al.at(j))) / m::maxf(0.001f32, ((*al.at((j + 1i32))) - (*al.at(j))))), 0f32, 1f32);
return ((*lv.at(j)) + (((*lv.at((j + 1i32))) - (*lv.at(j))) * f));

unreachable!()
}
/// Hydrology.cs:940
pub unsafe fn RiverKeep(this: &IslandHydrology, x: f64, z: f64, fineKeep: *mut f32, ravineKeep: *mut f32) {
(*fineKeep) = 1f32;
(*ravineKeep) = 1f32;
if ((*this._bStart.p()).is_null()) {
return;
}
let mut bx: i32 = m::f64_i32(((x - (*this.X0.p())) / (*this._bSize.p())));
let mut bz: i32 = m::f64_i32(((z - (*this.Z0.p())) / (*this._bSize.p())));
if (((bx < 0i32) || (bz < 0i32)) || (bx >= (*this._bn.p()))) || (bz >= (*this._bn.p())) {
return;
}
let mut b: i32 = ((bz * (*this._bn.p())) + bx);
{
let mut k: i32 = (*(*this._bStart.p()).at(b));
'l1: while k < (*(*this._bStart.p()).at((b + 1i32))) {
'c1: {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at((*(*this._bItems.p()).at(k)));
let mut fx: f64 = (x - (*s_).Mx);
let mut fz: f64 = (z - (*s_).Mz);
if ((fx * fx) + (fz * fz)) > ((((*s_).Keep) as f64) * (((*s_).Keep) as f64)) {
break 'c1;
}
let mut vx: f64 = ((*s_).Bx - (*s_).Ax);
let mut vz: f64 = ((*s_).Bz - (*s_).Az);
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut t: f64 = (if len2 > 1E-09f64 { m::clampd(((((x - (*s_).Ax) * vx) + ((z - (*s_).Az) * vz)) / len2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = (x - ((*s_).Ax + (vx * t)));
let mut dz: f64 = (z - ((*s_).Az + (vz * t)));
let mut d: f32 = ((((dx * dx) + (dz * dz)).sqrt()) as f32);
let mut half: f32 = ((*s_).Ha + (((*s_).Hb - (*s_).Ha) * (t as f32)));
if d < ((half * 4f32) + 30f32) {
(*fineKeep) = m::minf((*fineKeep), IslandHydrology::SmoothStep((half + 4f32), ((half * 4f32) + 30f32), d));
}
if d < ((half * 2.5f32) + 80f32) {
(*ravineKeep) = m::minf((*ravineKeep), IslandHydrology::SmoothStep(((half * 2.5f32) + 12f32), ((half * 2.5f32) + 80f32), d));
}
}
k += 1;
}
}
}
/// Hydrology.cs:969
pub unsafe fn RiverDip(this: &IslandHydrology, x: f64, z: f64, radius: f32, level: *mut f32) -> bool {
(*level) = f32::INFINITY;
let mut bestD2: f64 = f64::MAX;
if ((*this._bStart.p()).is_null()) {
return false;
}
let mut bx: i32 = m::f64_i32(((x - (*this.X0.p())) / (*this._bSize.p())));
let mut bz: i32 = m::f64_i32(((z - (*this.Z0.p())) / (*this._bSize.p())));
if (((bx < 0i32) || (bz < 0i32)) || (bx >= (*this._bn.p()))) || (bz >= (*this._bn.p())) {
return false;
}
let mut b: i32 = ((bz * (*this._bn.p())) + bx);
{
let mut k: i32 = (*(*this._bStart.p()).at(b));
'l1: while k < (*(*this._bStart.p()).at((b + 1i32))) {
'c1: {
let mut s_: *mut IslandHydrology_Seg = (*this._segs.p()).at((*(*this._bItems.p()).at(k)));
if (((*s_).F) as i32) >= 0i32 {
break 'c1;
}
let mut fx: f64 = (x - (*s_).Mx);
let mut fz: f64 = (z - (*s_).Mz);
let mut far: f64 = ((radius + (*s_).Self_) as f64);
if ((fx * fx) + (fz * fz)) > (far * far) {
break 'c1;
}
let mut vx: f64 = ((*s_).Bx - (*s_).Ax);
let mut vz: f64 = ((*s_).Bz - (*s_).Az);
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut t: f64 = (if len2 > 1E-09f64 { m::clampd(((((x - (*s_).Ax) * vx) + ((z - (*s_).Az) * vz)) / len2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = (x - ((*s_).Ax + (vx * t)));
let mut dz: f64 = (z - ((*s_).Az + (vz * t)));
let mut half: f32 = ((*s_).Ha + (((*s_).Hb - (*s_).Ha) * (t as f32)));
let mut d2: f64 = ((dx * dx) + (dz * dz));
if (d2 > (((radius + half) * (radius + half)) as f64)) || (d2 >= bestD2) {
break 'c1;
}
bestD2 = d2;
(*level) = ((*s_).Wa + (((*s_).Wb - (*s_).Wa) * (t as f32)));
}
k += 1;
}
}
return ((*level) < f32::INFINITY);

unreachable!()
}
/// Hydrology.cs:1026
pub unsafe fn BehindHeadWall(f: *mut Waterfall, x: f64, z: f64) -> bool {
let mut rx: f64 = (x - (*f).LipX);
let mut rz: f64 = (z - (*f).LipZ);
let mut a: f64 = ((rx * (*f).Tx) + (rz * (*f).Tz));
let mut lat: f64 = (((-rx) * (*f).Tz) + (rz * (*f).Tx));
let mut l: f64 = m::absd(lat);
let mut R: f64 = (m::maxf(((*f).PoolR), 4f32) as f64);
if (a < (-((((*f).PoolR) as f64) + 70f64))) || (l > IslandHydrology::HeadReach(f)) {
return false;
}
let mut wall: f64 = (if l <= R { (((0.6f64 * l) * l) / R) } else { ((0.6f64 * R) + (1.2f64 * (l - R))) });
if a > (wall + 2f64) {
return false;
}
let mut row: f64 = (((*f).LipX * 0.0013f64) + ((*f).LipZ * 0.0017f64));
if a < (wall - 1f64) {
return true;
}
if a > (wall + 1f64) {
return false;
}
return (a < (wall + (1.6f64 * ((TerrainSampler::ValueNoiseD((lat / 4f64), (row + 7f64), 971u32) as f64) - 0.5f64))));

unreachable!()
}
/// Hydrology.cs:1047
#[inline]
pub unsafe fn HeadReach(f: *mut Waterfall) -> f64 {
let mut H: f32 = m::maxf(0f32, Waterfall::get_Height(f));
let mut hr: f32 = m::maxf(((*f).Width * 0.5f32), 1.6f32);
let mut wf: f32 = ((((m::maxf(((hr * 1.25f32) + 1.5f32), (hr + (H * 0.12f32))) * 1.15f32) + 2f32) + (0.1f32 * H)) + (if (*GenExperiments_Gorges.p()) { (6f32 + (0.16f32 * H)) } else { 0f32 }));
return (((wf + (H / 1.5040001f32)) + 12f32) as f64);

unreachable!()
}
/// Hydrology.cs:1059
#[inline]
pub unsafe fn HeadWallWeight(f: *mut Waterfall, x: f64, z: f64) -> f32 {
let mut rx: f64 = (x - (*f).LipX);
let mut rz: f64 = (z - (*f).LipZ);
let mut a: f64 = ((rx * (*f).Tx) + (rz * (*f).Tz));
if a < (-((((*f).PoolR) as f64) + 40f64)) {
return 1f32;
}
let mut lat: f32 = (m::absd((((-rx) * (*f).Tz) + (rz * (*f).Tx))) as f32);
let mut latLim: f32 = (IslandHydrology::HeadReach(f) as f32);
if lat > latLim {
return 1f32;
}
if !IslandHydrology::BehindHeadWall(f, x, z) {
return 1f32;
}
return IslandHydrology::SmoothStep((latLim - 8f32), latLim, lat);

unreachable!()
}
/// Hydrology.cs:1072
#[inline]
pub unsafe fn PoolRadiusAt(f: *mut Waterfall, x: f64, z: f64) -> f32 {
((*f).PoolR * (0.85f32 + (0.3f32 * TerrainSampler::ValueNoiseD((x / 7f64), (z / 7f64), 967u32))))
}
/// Hydrology.cs:1076
pub unsafe fn Basin(f: *mut Waterfall, x: f64, z: f64, h: *mut f32, wet: *mut f32, waterLevel: *mut f32) -> bool {
let mut dx: f64 = (x - (*f).PoolX);
let mut dz: f64 = (z - (*f).PoolZ);
let mut dc: f32 = ((((dx * dx) + (dz * dz)).sqrt()) as f32);
if dc > ((((*f).PoolR * 1.15f32) + (m::maxf(0f32, ((*h) - (*f).Bottom)) / 5f32)) + 1f32) {
return false;
}
let mut r: f32 = IslandHydrology::PoolRadiusAt(f, x, z);
if dc > ((r + (m::maxf(0f32, ((*h) - (*f).Bottom)) / 5f32)) + 1f32) {
return false;
}
if IslandHydrology::BehindHeadWall(f, x, z) {
return false;
}
let mut depth: f32 = (1.5f32 + ((*f).PoolR * 0.06f32));
let mut g: f32 = (if dc < r { ((*f).Bottom - (depth * (1f32 - ((dc / r) * (dc / r))))) } else { (((*f).Bottom + 0.3f32) + ((dc - r) * 5f32)) });
if dc < r {
(*wet) = 1f32;
if (*f).Bottom > (*waterLevel) {
(*waterLevel) = (*f).Bottom;
}
}
if g >= (*h) {
return false;
}
(*h) = g;
return true;

unreachable!()
}
/// Hydrology.cs:1097
pub unsafe fn SampleDeltas(this: &IslandHydrology, x: f64, z: f64, h: *mut f32) {
if ((*this.Lobes.p()).Count() == 0i32) || ((*h) > 1.5f32) {
return;
}
{
let __a1 = &(*this.Lobes.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut l: DeltaLobe = (*__x1);
let mut dx: f64 = (x - l.Cx);
let mut dz: f64 = (z - l.Cz);
let mut a: f64 = ((dx * l.Tx) + (dz * l.Tz));
let mut c: f64 = (((-dx) * l.Tz) + (dz * l.Tx));
let mut e: f32 = (((((a / ((l.Ra) as f64)) * (a / ((l.Ra) as f64))) + ((c / ((l.Rc) as f64)) * (c / ((l.Rc) as f64)))).sqrt()) as f32);
if e > 1.4f32 {
continue 'l1;
}
let mut n: f32 = ((TerrainSampler::ValueNoiseD((x / 45f64), (z / 45f64), 953u32) * 0.7f32) + (TerrainSampler::ValueNoiseD((x / 13f64), (z / 13f64), 957u32) * 0.3f32));
let mut en: f32 = (e + (0.35f32 * (n - 0.5f32)));
let mut land: f32 = (1f32 - IslandHydrology::SmoothStep(0.7f32, 1.05f32, en));
if land <= 0f32 {
continue 'l1;
}
let mut surf: f32 = ((0.15f32 + (0.9f32 * (1f32 - m::minf(en, 1f32)))) + (0.2f32 * n));
let mut v: f32 = ((*h) + ((surf - (*h)) * land));
if v > (*h) {
(*h) = v;
}
}
}
}
/// Hydrology.cs:1116
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
}
/// Hydrology.cs:1124
pub static IslandHydrology_DX: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([1i32, (-1i32), 0i32, 0i32, 1i32, 1i32, (-1i32), (-1i32)]) });
/// Hydrology.cs:1125
pub static IslandHydrology_DZ: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([0i32, 0i32, 1i32, (-1i32), 1i32, (-1i32), 1i32, (-1i32)]) });
impl IslandHydrology {
/// Hydrology.cs:1131
pub unsafe fn Compute(isl: &Ref<TerrainSampler_CellIsland>, parallelism: i32) -> Ref<IslandHydrology> {
let mut sw: Stopwatch = StopwatchV::StartNew();
let mut hy: Ref<IslandHydrology> = { let mut __o1 = IslandHydrology::make(); (*__o1.Gx.p()) = (*(*isl).Gx.p());(*__o1.Gz.p()) = (*(*isl).Gz.p());__o1 };
let mut R: f64 = (*(*isl).RadiusWorld.p());
let mut extent: f64 = (2f64 * m::mind(((R * 1.3f64) * ((*(*isl).Stretch.p()) as f64)), (((*(*isl).Bound.p()) * (*TerrainSampler_HScale.p())) as f64)));
let mut cell: f64 = m::maxd((extent / 768f64), 20f64);
let mut n: i32 = m::maxi(16i32, m::f64_i32(((extent / cell).ceil())));
if !((*(*isl).Relief.p()).is_null()) {
cell = 60f64;
n = m::mini(((*(*(*isl).Relief.p()).N.p()) - 4i32), (((m::f64_i32(((extent / cell).ceil())) / 2i32) * 2i32) + 2i32));
}
extent = ((n as f64) * cell);
(*hy.N.p()) = n;
(*hy.Cell.p()) = cell;
(*hy.X0.p()) = ((*(*isl).CenterX.p()) - (extent / 2f64));
(*hy.Z0.p()) = ((*(*isl).CenterZ.p()) - (extent / 2f64));
(*hy.SnowLine.p()) = HydrologySystem::SnowLine((*(*isl).CenterX.p()), (*(*isl).CenterZ.p()));
HydrologySystem::ThrowIfStale(isl);
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField((*hy.X0.p()), (*hy.Z0.p()), ((*hy.X0.p()) + extent), ((*hy.Z0.p()) + extent));
{
let __a2 = &(*field.Islands.p());
let __n2 = __a2.Length();
let mut __i2 = 0i32;
'l2: while __i2 < __n2 {
let __x2 = __a2.ptr().add(__i2 as usize);
__i2 += 1;
let mut fi: Ref<TerrainSampler_CellIsland> = (*__x2).clone();
if (*fi.Epoch.p()) != (*(*isl).Epoch.p()) {
terraforge_rt::par::rethrow(Exception { kind: "StaleWorldException", message: String::new() });
}
}
}
let mut self_: i32 = array_index_of(&(*field.Islands.p()), isl);
if self_ < 0i32 {
{
let mut k: i32 = 0i32;
'l3: while k < (*field.Islands.p()).Length() {
if ((*(*(*field.Islands.p()).at(k)).Gx.p()) == (*(*isl).Gx.p())) && ((*(*(*field.Islands.p()).at(k)).Gz.p()) == (*(*isl).Gz.p())) {
self_ = k;
break 'l3;
}
k += 1;
}
}
}
let mut h: Arr<f32> = Arr::<f32>::new((n * n));
let mut own: Arr<bool> = Arr::<bool>::new((n * n));
let mut po: i32 = m::maxi(1i32, parallelism);
parallel_for(0i32, n, (po.clone()), |j: i32| { {
let mut i: i32 = 0i32;
'l4: while i < n {
{
let mut dom: i32 = zero::<i32>();
{ let __a5 = &h; let __a5i = ((j * n) + i); let __a5v = TerrainSampler::SampleHydroBase(&field, ((*hy.X0.p()) + (((i as f64) + 0.5f64) * cell)), ((*hy.Z0.p()) + (((j as f64) + 0.5f64) * cell)), (&raw const dom).cast_mut()); *__a5.at(__a5i) = __a5v; }
(*own.at(((j * n) + i))) = (dom == self_);
}
i += 1;
}
}
 });
HydrologySystem::ThrowIfStale(isl);
let mut maxH: f32 = 0f32;
{
let mut c: i32 = 0i32;
'l6: while c < h.Length() {
if (*own.at(c)) && ((*h.at(c)) > maxH) {
maxH = (*h.at(c));
}
c += 1;
}
}
(*hy.MaxHeight.p()) = maxH;
if maxH < 60f32 {
put_in(&raw mut (*hy.Stats.p()), hy.is_shared(), { let mut __s = String::new(); __s.push_str("flat island ("); Fmt::fmt_(&maxH, "0", &mut __s); __s.push_str(" m), no hydrology");  Str::new(&__s) });
return hy;
}
let mut baseH: Arr<f32> = h.Clone_();
let mut rain: Arr<f32> = (if (*OrographicRain_On.p()) { OrographicRain::Compute(&baseH, &own, n, cell, parallelism) } else { zero::<Arr<f32>>() });
put_in(&raw mut (*hy.Rain.p()), hy.is_shared(), rain.clone());
let mut tBase: i64 = sw.ElapsedMilliseconds();
let mut bend: Arr<f32> = Arr::<f32>::new((n * n));
parallel_for(0i32, n, (po.clone()), |j: i32| { {
let mut i: i32 = 0i32;
'l7: while i < n {
{
let mut x: f64 = ((*hy.X0.p()) + (((i as f64) + 0.5f64) * cell));
let mut z: f64 = ((*hy.Z0.p()) + (((j as f64) + 0.5f64) * cell));
(*bend.at(((j * n) + i))) = (((*IslandHydrology_BendAmount.p()) * ((2f32 * TerrainSampler::ValueNoiseD((x / 650f64), (z / 650f64), 1201u32)) - 1f32)) + (((*IslandHydrology_BendAmount.p()) * 0.45f32) * ((2f32 * TerrainSampler::ValueNoiseD((x / 260f64), (z / 260f64), 1203u32)) - 1f32)));
}
i += 1;
}
}
 });
(*IslandHydrology_CellSize.p()) = (cell as f32);
let __t8 = IslandHydrology::PriorityFlood(&h, n, &bend); let mut filled: Arr<f32> = __t8.0.clone();
let mut receiver: Arr<i32> = __t8.1.clone();
let mut order: Arr<i32> = __t8.2.clone();

let mut maxLakes: i32 = m::f64_i32(m::clampd((2f64 + (R / 1800f64)), 2f64, 14f64));
let mut minArea: f32 = (m::clampd(((R * R) * 2E-09f64), 0.08f64, 0.5f64) as f32);
let mut lakeLevels: Arr<f32> = zero::<Arr<f32>>();
let mut lakeId: Arr<u16> = zero::<Arr<u16>>();
let mut lakes: Arr<bool> = IslandHydrology::SelectLakes(&h, &filled, &own, n, cell, 9f32, minArea, maxLakes, (&raw const lakeLevels).cast_mut(), (&raw const lakeId).cast_mut());
{
let mut c: i32 = 0i32;
'l9: while c < h.Length() {
if (((*lakeId.at(c)) as i32) == 0i32) && ((*filled.at(c)) > (*h.at(c))) {
(*h.at(c)) = (*filled.at(c));
}
c += 1;
}
}
let mut tLakes: i64 = sw.ElapsedMilliseconds();
let mut iterations: i32 = (if !((*(*isl).Relief.p()).is_null()) { 0i32 } else { (if (*GenExperiments_Valleys.p()) { 16i32 } else { 8i32 }) });
let mut mExp: f32 = (if (*GenExperiments_Valleys.p()) { 0.65f32 } else { 0.5f32 });
let mut kEro: f32 = (if (*GenExperiments_Valleys.p()) { (0.004f32 * m::powf(1000000f32, (-0.14999998f32))) } else { 0.004f32 });
let mut area: Arr<f32> = zero::<Arr<f32>>();
{
let mut it: i32 = 0i32;
'l10: while it < iterations {
{
HydrologySystem::ThrowIfStale(isl);
if (it % 3i32) == 0i32 {
let __t11 = IslandHydrology::PriorityFlood(&h, n, &bend); filled = __t11.0.clone(); receiver = __t11.1.clone(); order = __t11.2.clone(); 
}
area = IslandHydrology::FlowAccumulation(&receiver, &order, cell, &rain);
{
let __a12 = &(order.clone());
let __n12 = __a12.Length();
let mut __i12 = 0i32;
'l12: while __i12 < __n12 {
let __x12 = __a12.ptr().add(__i12 as usize);
__i12 += 1;
let mut c: i32 = (*__x12);
let mut r: i32 = (*receiver.at(c));
if ((r < 0i32) || ((*h.at(c)) <= 0f32)) || (((*lakeId.at(c)) as i32) != 0i32) {
continue 'l12;
}
let mut dist: f32 = ((if IslandHydrology::Diagonal(c, r, n) { (cell * 1.41421f64) } else { cell }) as f32);
let mut f: f32 = ((kEro * m::powf((*area.at(c)), mExp)) / dist);
let mut hr: f32 = m::maxf((if ((*lakeId.at(r)) as i32) != 0i32 { (*lakeLevels.at((((*lakeId.at(r)) as i32) - 1i32))) } else { (*h.at(r)) }), 0f32);
let mut nh: f32 = (((*h.at(c)) + (f * hr)) / (1f32 + f));
(*h.at(c)) = m::maxf(nh, (hr + 0.01f32));
}
}
}
it += 1;
}
}
let __t13 = IslandHydrology::PriorityFlood(&h, n, &bend); filled = __t13.0.clone(); receiver = __t13.1.clone(); order = __t13.2.clone(); 
area = IslandHydrology::FlowAccumulation(&receiver, &order, cell, &rain);
let mut tEro: i64 = sw.ElapsedMilliseconds();
let mut ice: Arr<u8> = Arr::<u8>::new((n * n));
let mut iceKm2: f32 = 0f32;
if maxH > ((*hy.SnowLine.p()) + 100f32) {
let mut flux: Arr<f32> = IslandHydrology::GlacierFlux(&h, &receiver, &order, (*hy.SnowLine.p()));
let mut thick: Arr<f32> = IslandHydrology::Blur(&IslandHydrology::Blur(&flux, n, 2i32), n, 2i32);
let mut iceAmt: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut c: i32 = n;
'l14: while c < (h.Length() - n) {
'c14: {
if ((((*thick.at(c)) < 6f32) || (!(*own.at(c)))) || ((c % n) == 0i32)) || ((c % n) == (n - 1i32)) {
break 'c14;
}
let mut sx: f32 = (((*h.at((c + 1i32))) - (*h.at((c - 1i32)))) / ((2f64 * cell) as f32));
let mut sz: f32 = (((*h.at((c + n))) - (*h.at((c - n)))) / ((2f64 * cell) as f32));
if ((sx * sx) + (sz * sz)).sqrt() > 1f32 {
break 'c14;
}
(*iceAmt.at(c)) = (*thick.at(c));
(*ice.at(c)) = (m::f32_i32(m::clampf((40f32 + ((*thick.at(c)).sqrt() * 14f32)), 0f32, 255f32)) as u8);
iceKm2 += ((cell * cell) / 1000000f64) as f32;
}
c += 1;
}
}
IslandHydrology::CarveGlacialValleys(&h, &iceAmt, n);
}
put_in(&raw mut (*hy.Delta.p()), hy.is_shared(), Arr::<f32>::new((n * n)));
{
let mut c: i32 = 0i32;
'l15: while c < h.Length() {
(*(*hy.Delta.p()).at(c)) = (if ((*baseH.at(c)) > 0f32) || ((*h.at(c)) > 0f32) { ((*h.at(c)) - (*baseH.at(c))) } else { 0f32 });
c += 1;
}
}
put_in(&raw mut (*hy.Ice.p()), hy.is_shared(), ice.clone());
put_in(&raw mut (*hy.Lake.p()), hy.is_shared(), lakeId.clone());
put_in(&raw mut (*hy.LakeLevels.p()), hy.is_shared(), lakeLevels.clone());
put_in(&raw mut (*hy.Height.p()), hy.is_shared(), h.clone());
(*hy.HasFeatures.p()) = true;
if lakeLevels.Length() > 0i32 {
let mut near: Arr<u8> = Arr::<u8>::new((n * n));
{
let mut c: i32 = 0i32;
'l16: while c < near.Length() {
'c16: {
if ((*lakeId.at(c)) as i32) == 0i32 {
break 'c16;
}
let mut x: i32 = (c % n);
let mut z: i32 = (c / n);
{
let mut dz: i32 = (-5i32);
'l17: while dz <= 5i32 {
{
{
let mut dx: i32 = (-5i32);
'l18: while dx <= 5i32 {
'c18: {
let mut nx: i32 = (x + dx);
let mut nz: i32 = (z + dz);
if (((nx < 0i32) || (nz < 0i32)) || (nx >= n)) || (nz >= n) {
break 'c18;
}
let mut d: f32 = (((dx * dx) + (dz * dz)) as f32).sqrt();
let mut v: u8 = (m::f64_i32((((255f32 * (1f32 - IslandHydrology::SmoothStep(1f32, 4.8f32, d))) as f64).round_ties_even())) as u8);
let mut k: i32 = ((nz * n) + nx);
if (v as i32) > ((*near.at(k)) as i32) {
(*near.at(k)) = v;
}
}
dx += 1;
}
}
}
dz += 1;
}
}
}
c += 1;
}
}
put_in(&raw mut (*hy.LakeNear.p()), hy.is_shared(), near.clone());
}
HydrologySystem::ThrowIfStale(isl);
IslandHydrology::BuildRivers(&hy, &h, &own, &receiver, &order, &area, &lakeId, &lakeLevels, &field, parallelism);
IslandHydrology::BuildSegments(&*hy);
let mut km: f64 = 0f64;
let mut oxbows: i32 = 0i32;
let mut braidKm: f64 = 0f64;
{
let __a19 = &(*hy.Rivers.p());
let mut __i19 = 0i32;
'l19: while __i19 < __a19.Count() {
let __x19 = __a19.at(__i19);
__i19 += 1;
let mut r: Ref<RiverLine> = (*__x19).clone();
km += ((*(*r.Along.p()).last(1i32)) as f64) / 1000f64;
if (*r.Still.p()) {
oxbows += 1;
}
{
let mut k: i32 = 1i32;
'l20: while k < RiverLine::get_Count(&*r) {
if (*(*r.Braid.p()).at(k)) > 0.5f32 {
braidKm += (((*(*r.Along.p()).at(k)) - (*(*r.Along.p()).at((k - 1i32)))) as f64) / 1000f64;
}
k += 1;
}
}
}
}
put_in(&raw mut (*hy.Stats.p()), hy.is_shared(), { let mut __s = String::new(); __s.push_str("grid "); Fmt::fmt_(&n, "", &mut __s); __s.push_str("^2 @ "); Fmt::fmt_(&cell, "0", &mut __s); __s.push_str(" m, "); Fmt::fmt_(&(lakeLevels.Length()), "", &mut __s); __s.push_str(" lakes, "); Fmt::fmt_(&km, "0", &mut __s); __s.push_str(" km rivers, "); Fmt::fmt_(&oxbows, "", &mut __s); __s.push_str(" old arms, "); Fmt::fmt_(&((*hy.Lobes.p()).Count()), "", &mut __s); __s.push_str(" deltas, "); Fmt::fmt_(&braidKm, "0.0", &mut __s); __s.push_str(" km braided, "); Fmt::fmt_(&((*hy.Falls.p()).Count()), "", &mut __s); __s.push_str(" falls ("); Fmt::fmt_(&(*hy.ConfluenceFalls.p()), "", &mut __s); __s.push_str(" at confluences, "); Fmt::fmt_(&(*hy.Cascades.p()), "", &mut __s); __s.push_str(" small in runs), ice "); Fmt::fmt_(&iceKm2, "0.0", &mut __s); __s.push_str(" km2, snowline "); Fmt::fmt_(&(*hy.SnowLine.p()), "0", &mut __s); __s.push_str(" m, "); Fmt::fmt_(&(sw.ElapsedMilliseconds()), "", &mut __s); __s.push_str(" ms (base "); Fmt::fmt_(&tBase, "", &mut __s); __s.push_str(", lakes "); Fmt::fmt_(&(tLakes - tBase), "", &mut __s); __s.push_str(", erosion "); Fmt::fmt_(&(tEro - tLakes), "", &mut __s); __s.push_str(", rest "); Fmt::fmt_(&(sw.ElapsedMilliseconds() - tEro), "", &mut __s); __s.push_str("); "); Fmt::fmt_(&(*hy.FitStats.p()), "", &mut __s);  Str::new(&__s) });
return hy;

unreachable!()
}
}
/// Hydrology.cs:1316
pub static IslandHydrology_BendAmount: F<f32> = F::new(0.6f32);
impl IslandHydrology {
/// Hydrology.cs:1318
#[inline]
pub unsafe fn Diagonal(a: i32, b: i32, n: i32) -> bool {
(((a % n) != (b % n)) && ((a / n) != (b / n)))
}
/// Hydrology.cs:1320
pub unsafe fn PriorityFlood(h: &Arr<f32>, n: i32, bend: &Arr<f32>) -> (Arr<f32>, Arr<i32>, Arr<i32>) {
let mut filled: Arr<f32> = Arr::<f32>::new((*h).Length());
let mut receiver: Arr<i32> = Arr::<i32>::new((*h).Length());
let mut done: Arr<bool> = Arr::<bool>::new((*h).Length());
let mut order: Arr<i32> = Arr::<i32>::new((*h).Length());
let mut cnt: i32 = 0i32;
let mut pq: PriorityQueue<i32, f32> = PriorityQueueV::<i32, f32>::new(((*h).Length() / 4i32));
{
let mut i: i32 = 0i32;
'l1: while i < (*h).Length() {
{
let mut x: i32 = (i % n);
let mut z: i32 = (i / n);
if (((((*(*h).at(i)) <= 0f32) || (x == 0i32)) || (z == 0i32)) || (x == (n - 1i32))) || (z == (n - 1i32)) {
(*filled.at(i)) = (*(*h).at(i));
(*receiver.at(i)) = (-1i32);
(*done.at(i)) = true;
pq.Enqueue(i, (*(*h).at(i)));
}
}
i += 1;
}
}
let mut eps: f32 = 0.001f32;
'l2: loop {
let mut c: i32 = zero::<i32>();
if !(pq.TryDequeue((&raw const c).cast_mut(), (&mut zero::<f32>() as *mut _))) { break; }
{
{ let __a3 = &order; let __a3i = { let __i4 = cnt; cnt = __i4 + 1; __i4 }; let __a3v = c; *__a3.at(__a3i) = __a3v; }
let mut cx: i32 = (c % n);
let mut cz: i32 = (c / n);
{
let mut k: i32 = 0i32;
'l5: while k < 8i32 {
'c5: {
let mut nx: i32 = (cx + (*(*IslandHydrology_DX.p()).at(k)));
let mut nz: i32 = (cz + (*(*IslandHydrology_DZ.p()).at(k)));
if (((nx < 0i32) || (nz < 0i32)) || (nx >= n)) || (nz >= n) {
break 'c5;
}
let mut nb: i32 = ((nz * n) + nx);
if (*done.at(nb)) {
break 'c5;
}
(*done.at(nb)) = true;
(*receiver.at(nb)) = c;
(*filled.at(nb)) = m::maxf((*(*h).at(nb)), ((*filled.at(c)) + 0.001f32));
pq.Enqueue(nb, (*filled.at(nb)));
}
k += 1;
}
}
}
}
{
let mut k: i32 = 0i32;
'l6: while k < cnt {
'c6: {
let mut c: i32 = (*order.at(k));
if (*receiver.at(c)) < 0i32 {
break 'c6;
}
let mut pick: i32 = IslandHydrology::DinfReceiver(&filled, n, c, (if ((*bend).is_null()) { 0f32 } else { (*(*bend).at(c)) }));
if pick >= 0i32 {
(*receiver.at(c)) = pick;
}
}
k += 1;
}
}
return (filled.clone(), receiver.clone(), order.clone());

unreachable!()
}
}
/// Hydrology.cs:1373
pub static IslandHydrology_F1X: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([1i32, 0i32, 0i32, (-1i32), (-1i32), 0i32, 0i32, 1i32]) });
/// Hydrology.cs:1373
pub static IslandHydrology_F1Z: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([0i32, 1i32, 1i32, 0i32, 0i32, (-1i32), (-1i32), 0i32]) });
/// Hydrology.cs:1374
pub static IslandHydrology_F2X: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([1i32, 1i32, (-1i32), (-1i32), (-1i32), (-1i32), 1i32, 1i32]) });
/// Hydrology.cs:1374
pub static IslandHydrology_F2Z: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([1i32, 1i32, 1i32, 1i32, (-1i32), (-1i32), (-1i32), (-1i32)]) });
/// Hydrology.cs:1377
pub static IslandHydrology_AX: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([1i32, 1i32, 0i32, (-1i32), (-1i32), (-1i32), 0i32, 1i32]) });
/// Hydrology.cs:1377
pub static IslandHydrology_AZ: Lazy<Arr<i32>> = Lazy::new(|| unsafe { Arr::<i32>::of([0i32, 1i32, 1i32, 1i32, 0i32, (-1i32), (-1i32), (-1i32)]) });
/// Hydrology.cs:1386 [ThreadStatic]
pub static IslandHydrology_CellSize: PerThread<f32> = PerThread::new(|| { thread_local!(static X: F<f32> = const { F::new(0.0) }); X.with(|x| x.p()) });
impl IslandHydrology {
/// Hydrology.cs:1388
pub unsafe fn DinfReceiver(filled: &Arr<f32>, n: i32, c: i32, mut bend: f32) -> i32 {
let mut cx: i32 = (c % n);
let mut cz: i32 = (c / n);
let mut e0: f32 = (*(*filled).at(c));
let mut bestS: f32 = 0f32;
let mut bestR: f32 = 0f32;
let mut bestF: i32 = (-1i32);
{
let mut f: i32 = 0i32;
'l1: while f < 8i32 {
'c1: {
let mut x1: i32 = (cx + (*(*IslandHydrology_F1X.p()).at(f)));
let mut z1: i32 = (cz + (*(*IslandHydrology_F1Z.p()).at(f)));
let mut x2: i32 = (cx + (*(*IslandHydrology_F2X.p()).at(f)));
let mut z2: i32 = (cz + (*(*IslandHydrology_F2Z.p()).at(f)));
if (((((((x1 < 0i32) || (z1 < 0i32)) || (x1 >= n)) || (z1 >= n)) || (x2 < 0i32)) || (z2 < 0i32)) || (x2 >= n)) || (z2 >= n) {
break 'c1;
}
let mut e1: f32 = (*(*filled).at(((z1 * n) + x1)));
let mut e2: f32 = (*(*filled).at(((z2 * n) + x2)));
let mut s1: f32 = (e0 - e1);
let mut s2: f32 = (e1 - e2);
let mut s_: f32 = zero::<f32>();
let mut r: f32 = zero::<f32>();
if s2 <= 0f32 {
s_ = s1;
r = 0f32;
} else if s2 >= s1 {
s_ = ((e0 - e2) / 1.41421f32);
r = 1f32;
} else {
s_ = ((s1 * s1) + (s2 * s2)).sqrt();
r = (-1f32);
}
if s_ > bestS {
bestS = s_;
bestR = (if r < 0f32 { (m::atanf((s2 / s1)) / 0.7853982f32) } else { r });
bestF = f;
}
}
f += 1;
}
}
if bestF < 0i32 {
return (-1i32);
}
let mut hsh: u32 = (((c as u32) * 2654435761u32) + 1663821227u32);
hsh ^= hsh >> 16i32;
hsh *= 2146121005u32;
hsh ^= hsh >> 15i32;
hsh *= 2221713035u32;
hsh ^= hsh >> 16i32;
let mut u: f32 = (((hsh & 16777215u32) as f32) / 16777216f32);
if bend != 0f32 {
bend *= m::clampf((1f32 - ((bestS / (*IslandHydrology_CellSize.p())) / 0.14f32)), 0.12f32, 1f32);
}
if bend != 0f32 {
let mut e1Dir: i32 = { let __w2 = bestF; if (__w2 == 0i32) { 0i32 } else if (__w2 == 1i32) { 2i32 } else if (__w2 == 2i32) { 2i32 } else if (__w2 == 3i32) { 4i32 } else if (__w2 == 4i32) { 4i32 } else if (__w2 == 5i32) { 6i32 } else if (__w2 == 6i32) { 6i32 } else { 8i32 } };
let mut ang: f32 = (((e1Dir as f32) + (if (bestF & 1i32) == 0i32 { bestR } else { (-bestR) })) + (bend / 0.7853982f32));
let mut fl: f32 = ang.floor();
let mut k0: i32 = (((m::f32_i32(fl) % 8i32) + 8i32) % 8i32);
let mut k1: i32 = ((k0 + 1i32) % 8i32);
let mut kk: i32 = (if u < (ang - fl) { k1 } else { k0 });
let mut tx: i32 = (cx + (*(*IslandHydrology_AX.p()).at(kk)));
let mut tz: i32 = (cz + (*(*IslandHydrology_AZ.p()).at(kk)));
if ((((tx >= 0i32) && (tz >= 0i32)) && (tx < n)) && (tz < n)) && ((*(*filled).at(((tz * n) + tx))) < e0) {
return ((tz * n) + tx);
}
}
let mut a: i32 = ((((cz + (*(*IslandHydrology_F1Z.p()).at(bestF))) * n) + cx) + (*(*IslandHydrology_F1X.p()).at(bestF)));
let mut b: i32 = ((((cz + (*(*IslandHydrology_F2Z.p()).at(bestF))) * n) + cx) + (*(*IslandHydrology_F2X.p()).at(bestF)));
let mut first: i32 = (if u < bestR { b } else { a });
let mut other: i32 = (if first == a { b } else { a });
if (*(*filled).at(first)) < e0 {
return first;
}
if (*(*filled).at(other)) < e0 {
return other;
}
return (-1i32);

unreachable!()
}
/// Hydrology.cs:1432
#[inline]
pub unsafe fn FlowAccumulation(receiver: &Arr<i32>, order: &Arr<i32>, cell: f64, rain: &Arr<f32>) -> Arr<f32> {
let mut area: Arr<f32> = Arr::<f32>::new((*receiver).Length());
let mut a0: f32 = ((cell * cell) as f32);
if ((*rain).is_null()) {
(area.clone()).Fill(a0);
} else {
{
let mut c: i32 = 0i32;
'l1: while c < area.Length() {
(*area.at(c)) = (a0 * (*(*rain).at(c)));
c += 1;
}
}
}
{
let mut k: i32 = ((*order).Length() - 1i32);
'l2: while k >= 0i32 {
{
let mut c: i32 = (*(*order).at(k));
let mut r: i32 = (*(*receiver).at(c));
if r >= 0i32 {
(*area.at(r)) += (*area.at(c));
}
}
k -= 1;
}
}
return area;

unreachable!()
}
/// Hydrology.cs:1447
pub unsafe fn SelectLakes(h: &Arr<f32>, filled: &Arr<f32>, own: &Arr<bool>, n: i32, cell: f64, minDepth: f32, minAreaKm2: f32, maxLakes: i32, levels: *mut Arr<f32>, lakeId: *mut Arr<u16>) -> Arr<bool> {
let mut candidates: List<(List<i32>, f32)> = ListV::<(List<i32>, f32)>::new();
let mut seen: Arr<bool> = Arr::<bool>::new((*h).Length());
let mut stack: Stack<i32> = StackV::<i32>::new();
{
let mut i: i32 = 0i32;
'l1: while i < (*h).Length() {
'c1: {
if (*seen.at(i)) || (!(((*(*filled).at(i)) > 0f32) && (((*(*filled).at(i)) - (*(*h).at(i))) > 0.05f32))) {
break 'c1;
}
let mut region: List<i32> = ListV::<i32>::new();
let mut deepest: f32 = 0f32;
let mut owned: i32 = 0i32;
stack.Push(i);
(*seen.at(i)) = true;
'l2: while stack.Count() > 0i32 {
let mut c: i32 = stack.Pop();
region.Add(c);
if (*(*own).at(c)) {
owned += 1;
}
deepest = m::maxf(deepest, ((*(*filled).at(c)) - (*(*h).at(c))));
let mut x: i32 = (c % n);
let mut z: i32 = (c / n);
{
let mut k: i32 = 0i32;
'l3: while k < 4i32 {
'c3: {
let mut nx: i32 = (x + (*(*IslandHydrology_DX.p()).at(k)));
let mut nz: i32 = (z + (*(*IslandHydrology_DZ.p()).at(k)));
if (((nx < 0i32) || (nz < 0i32)) || (nx >= n)) || (nz >= n) {
break 'c3;
}
let mut nb: i32 = ((nz * n) + nx);
if ((!(*seen.at(nb))) && ((*(*filled).at(nb)) > 0f32)) && (((*(*filled).at(nb)) - (*(*h).at(nb))) > 0.05f32) {
(*seen.at(nb)) = true;
stack.Push(nb);
}
}
k += 1;
}
}
}
if ((deepest >= minDepth) && ((((((region.Count()) as f64) * cell) * cell) / 1000000f64) >= (minAreaKm2 as f64))) && ((owned * 2i32) > region.Count()) {
let mut level: f32 = 0f32;
{
let __a4 = &region;
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut c: i32 = (*__x4);
level = m::maxf(level, (*(*filled).at(c)));
}
}
candidates.Add((region.clone(), level));
}
}
i += 1;
}
}
candidates.Sort_by(|a: &(List<i32>, f32), b: &(List<i32>, f32)| -> i32 { ((*b).0.Count()).cmp_(&((*a).0.Count()))
 });
let mut count: i32 = m::mini(maxLakes, (candidates.Count()));
(*levels) = Arr::<f32>::new(count);
(*lakeId) = Arr::<u16>::new((*h).Length());
let mut keep: Arr<bool> = Arr::<bool>::new((*h).Length());
{
let mut k: i32 = 0i32;
'l5: while k < count {
{
(*(*levels).at(k)) = (*candidates.at(k)).1;
{
let __a6 = &((*candidates.at(k)).0.clone());
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut c: i32 = (*__x6);
(*keep.at(c)) = true;
(*(*lakeId).at(c)) = ((k + 1i32) as u16);
}
}
}
k += 1;
}
}
return keep;

unreachable!()
}
/// Hydrology.cs:1495
pub unsafe fn GlacierFlux(h: &Arr<f32>, receiver: &Arr<i32>, order: &Arr<i32>, ela: f32) -> Arr<f32> {
let mut flux: Arr<f32> = Arr::<f32>::new((*h).Length());
let mut gradient: f32 = 0.006f32;
{
let mut k: i32 = ((*order).Length() - 1i32);
'l1: while k >= 0i32 {
'c1: {
let mut c: i32 = (*(*order).at(k));
if (*(*h).at(c)) <= 0f32 {
break 'c1;
}
let mut b: f32 = (0.006f32 * ((*(*h).at(c)) - ela));
if b < 0f32 {
b *= 3f32 * (1f32 + (0.5f32 * (*flux.at(c)).sqrt()));
}
(*flux.at(c)) = m::maxf(0f32, ((*flux.at(c)) + b));
let mut r: i32 = (*(*receiver).at(c));
if (r >= 0i32) && ((*flux.at(c)) > 0f32) {
(*flux.at(r)) += (*flux.at(c));
}
}
k -= 1;
}
}
return flux;

unreachable!()
}
/// Hydrology.cs:1512
pub unsafe fn CarveGlacialValleys(h: &Arr<f32>, ice: &Arr<f32>, n: i32) {
let mut src: Arr<f32> = (*h).Clone_();
let mut rad: i32 = 3i32;
{
let mut j: i32 = 3i32;
'l1: while j < (n - 3i32) {
{
{
let mut i: i32 = 3i32;
'l2: while i < (n - 3i32) {
'c2: {
let mut c: i32 = ((j * n) + i);
if (*(*ice).at(c)) <= 0f32 {
break 'c2;
}
let mut sum: f32 = 0f32;
let mut cnt: i32 = 0i32;
{
let mut dz: i32 = (-3i32);
'l3: while dz <= 3i32 {
{
{
let mut dx: i32 = (-3i32);
'l4: while dx <= 3i32 {
sum += (*src.at(((c + (dz * n)) + dx)));
cnt += 1;
dx += 1;
}
}
}
dz += 1;
}
}
let mut depth: f32 = m::minf(60f32, ((*(*ice).at(c)).sqrt() * 0.8f32));
(*(*h).at(c)) = (((*src.at(c)) + (((sum / (cnt as f32)) - (*src.at(c))) * 0.7f32)) - depth);
}
i += 1;
}
}
}
j += 1;
}
}
}
/// Hydrology.cs:1529
pub unsafe fn Blur(src: &Arr<f32>, n: i32, rad: i32) -> Arr<f32> {
let mut tmp: Arr<f32> = Arr::<f32>::new((*src).Length());
let mut dst: Arr<f32> = Arr::<f32>::new((*src).Length());
{
let mut j: i32 = 0i32;
'l1: while j < n {
{
{
let mut i: i32 = 0i32;
'l2: while i < n {
{
let mut s_: f32 = 0f32;
let mut c: i32 = 0i32;
{
let mut d: i32 = (-rad);
'l3: while d <= rad {
'c3: {
let mut x: i32 = (i + d);
if (x < 0i32) || (x >= n) {
break 'c3;
}
s_ += (*(*src).at(((j * n) + x)));
c += 1;
}
d += 1;
}
}
(*tmp.at(((j * n) + i))) = (s_ / (c as f32));
}
i += 1;
}
}
}
j += 1;
}
}
{
let mut j: i32 = 0i32;
'l4: while j < n {
{
{
let mut i: i32 = 0i32;
'l5: while i < n {
{
let mut s_: f32 = 0f32;
let mut c: i32 = 0i32;
{
let mut d: i32 = (-rad);
'l6: while d <= rad {
'c6: {
let mut z: i32 = (j + d);
if (z < 0i32) || (z >= n) {
break 'c6;
}
s_ += (*tmp.at(((z * n) + i)));
c += 1;
}
d += 1;
}
}
(*dst.at(((j * n) + i))) = (s_ / (c as f32));
}
i += 1;
}
}
}
j += 1;
}
}
return dst;

unreachable!()
}
/// Hydrology.cs:1554
#[inline]
pub unsafe fn RiverWidth(areaM2: f32) -> f32 {
(1.2f32 + (6f32 * m::powf((areaM2 / 1000000f32), 0.45f32)))
}
/// Hydrology.cs:1556
pub unsafe fn BuildRivers(hy: &Ref<IslandHydrology>, h: &Arr<f32>, own: &Arr<bool>, receiver: &Arr<i32>, order: &Arr<i32>, area: &Arr<f32>, lakeId: &Arr<u16>, lakeLevels: &Arr<f32>, field: &Ref<TerrainSampler_Field>, parallelism: i32) {
let mut n: i32 = (*(*hy).N.p());
let mut thr: f32 = 900000f32;
let mut isRiver: Arr<bool> = Arr::<bool>::new((*h).Length());
{
let mut c: i32 = 0i32;
'l1: while c < (*h).Length() {
(*isRiver.at(c)) = ((((((*(*area).at(c)) >= thr) && ((*(*h).at(c)) > 0f32)) && (((*(*lakeId).at(c)) as i32) == 0i32)) && (*(*own).at(c))) && ((*(*receiver).at(c)) >= 0i32));
c += 1;
}
}
let mut wl: Arr<f32> = Arr::<f32>::new((*h).Length());
{
let mut c: i32 = 0i32;
'l2: while c < (*h).Length() {
(*wl.at(c)) = (if ((*(*lakeId).at(c)) as i32) != 0i32 { (*(*lakeLevels).at((((*(*lakeId).at(c)) as i32) - 1i32))) } else { m::maxf((*(*h).at(c)), 0f32) });
c += 1;
}
}
{
let __a3 = order;
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut c: i32 = (*__x3);
let mut r: i32 = (*(*receiver).at(c));
if (r >= 0i32) && ((*wl.at(c)) < (*wl.at(r))) {
(*wl.at(c)) = (*wl.at(r));
}
}
}
let mut mainDonor: Arr<i32> = Arr::<i32>::new((*h).Length());
(mainDonor.clone()).Fill((-1i32));
{
let mut c: i32 = 0i32;
'l4: while c < (*h).Length() {
'c4: {
if !(*isRiver.at(c)) {
break 'c4;
}
let mut r: i32 = (*(*receiver).at(c));
if ((r >= 0i32) && (*isRiver.at(r))) && (((*mainDonor.at(r)) < 0i32) || ((*(*area).at(c)) > (*(*area).at((*mainDonor.at(r)))))) {
(*mainDonor.at(r)) = c;
}
}
c += 1;
}
}
let mut upDonor: Arr<i32> = Arr::<i32>::new((*h).Length());
(upDonor.clone()).Fill((-1i32));
let mut extThr: f32 = (thr * 0.25f32);
{
let mut c: i32 = 0i32;
'l5: while c < (*h).Length() {
'c5: {
let mut r: i32 = (*(*receiver).at(c));
if ((((r < 0i32) || ((*(*area).at(c)) < extThr)) || ((*(*h).at(c)) <= 0f32)) || (((*(*lakeId).at(c)) as i32) != 0i32)) || (!(*(*own).at(c))) {
break 'c5;
}
if ((*upDonor.at(r)) < 0i32) || ((*(*area).at(c)) > (*(*area).at((*upDonor.at(r))))) {
(*upDonor.at(r)) = c;
}
}
c += 1;
}
}
let mut stemId: Arr<i32> = Arr::<i32>::new((*h).Length());
(stemId.clone()).Fill((-1i32));
let mut stems: i32 = 0i32;
{
let mut c: i32 = 0i32;
'l6: while c < (*h).Length() {
'c6: {
if !(*isRiver.at(c)) {
break 'c6;
}
let mut r: i32 = (*(*receiver).at(c));
if ((r >= 0i32) && (*isRiver.at(r))) && ((*mainDonor.at(r)) == c) {
break 'c6;
}
{
let mut u: i32 = c;
'l7: while u >= 0i32 {
(*stemId.at(u)) = stems;
u = (*mainDonor.at(u));
}
}
stems += 1;
}
c += 1;
}
}
let mut stemLine: Arr<Ref<RiverLine>> = Arr::<Ref<RiverLine>>::new(stems);
let mut cells: List<i32> = ListV::<i32>::new();
let mut junctionEnds: List<Ref<RiverLine>> = ListV::<Ref<RiverLine>>::new();
let mut stemNo: i32 = (-1i32);
{
let mut c: i32 = 0i32;
'l8: while c < (*h).Length() {
'c8: {
if !(*isRiver.at(c)) {
break 'c8;
}
let mut r: i32 = (*(*receiver).at(c));
let mut start: bool = ((!((r >= 0i32) && (*isRiver.at(r)))) || ((*mainDonor.at(r)) != c));
if !start {
break 'c8;
}
stemNo += 1;
cells.Clear();
let mut u: i32 = c;
'l9: while u >= 0i32 {
cells.Add(u);
u = (*mainDonor.at(u));
}
cells.Reverse();
let mut src: i32 = (*cells.at(0i32));
let mut sx: i32 = (src % n);
let mut sz: i32 = (src / n);
let mut fromLake: bool = false;
{
let mut k: i32 = 0i32;
'l10: while k < 8i32 {
'c10: {
let mut nx: i32 = (sx + (*(*IslandHydrology_DX.p()).at(k)));
let mut nz: i32 = (sz + (*(*IslandHydrology_DZ.p()).at(k)));
if (((nx < 0i32) || (nz < 0i32)) || (nx >= n)) || (nz >= n) {
break 'c10;
}
let mut nb: i32 = ((nz * n) + nx);
if (((*(*lakeId).at(nb)) as i32) != 0i32) && ((*(*receiver).at(nb)) == src) {
cells.Insert(0i32, nb);
fromLake = true;
let mut nx2: i32 = (nx + (*(*IslandHydrology_DX.p()).at(k)));
let mut nz2: i32 = (nz + (*(*IslandHydrology_DZ.p()).at(k)));
if ((((nx2 >= 0i32) && (nz2 >= 0i32)) && (nx2 < n)) && (nz2 < n)) && (((*(*lakeId).at(((nz2 * n) + nx2))) as i32) != 0i32) {
cells.Insert(0i32, ((nz2 * n) + nx2));
}
break 'l10;
}
}
k += 1;
}
}
if !fromLake {
let mut ext: List<i32> = ListV::<i32>::new();
let mut e: i32 = (*upDonor.at((*cells.at(0i32))));
'l11: while ((e >= 0i32) && (ext.Count() < 40i32)) && (!(*isRiver.at(e))) {
ext.Add(e);
e = (*upDonor.at(e));
}
if ext.Count() > 0i32 {
ext.Reverse();
cells.InsertRange(0i32, ext.slice());
}
}
if r >= 0i32 {
cells.Add(r);
if (((*(*lakeId).at(r)) as i32) != 0i32) || ((*(*h).at(r)) <= 0f32) {
let mut a1: i32 = (*cells.at((cells.Count() - 2i32)));
let mut a2: i32 = r;
let mut ddx: i32 = ((a2 % n) - (a1 % n));
let mut ddz: i32 = ((a2 / n) - (a1 / n));
let mut ex: i32 = ((a2 % n) + ddx);
let mut ez: i32 = ((a2 / n) + ddz);
if (((ex >= 0i32) && (ez >= 0i32)) && (ex < n)) && (ez < n) {
let mut e2: i32 = ((ez * n) + ex);
if ((((*(*lakeId).at(r)) as i32) != 0i32) && (((*(*lakeId).at(e2)) as i32) == ((*(*lakeId).at(r)) as i32))) || (((*(*h).at(r)) <= 0f32) && ((*(*h).at(e2)) <= 0f32)) {
cells.Add(e2);
}
}
}
}
if cells.Count() < 3i32 {
break 'c8;
}
let mut line: Ref<RiverLine> = IslandHydrology::MakeLine(hy, &cells, &wl, area, h, (!fromLake), &stemId, stemNo);
(*(*hy).Rivers.p()).Add((line.clone()));
put_in(&raw mut (*stemLine.at(stemNo)), stemLine.is_shared(), line.clone());
if (r >= 0i32) && (*isRiver.at(r)) {
(*line.JoinCell.p()) = r;
junctionEnds.Add((line.clone()));
}
}
c += 1;
}
}
IslandHydrology::SnapJunctions(hy, &junctionEnds, &stemId, &stemLine);
IslandHydrology::FitLevelsToBanks(hy, field, parallelism);
IslandHydrology::BuildSegments(&*(*hy));
IslandHydrology::FitLevelsToValleys(hy, field, parallelism);
IslandHydrology::BuildSegments(&*(*hy));
if IslandHydrology::AddOldArms(hy, field) > 0i32 {
IslandHydrology::BuildSegments(&*(*hy));
}
IslandHydrology::AddFalls(hy, &junctionEnds, field);
}
/// Hydrology.cs:1702
#[inline]
pub unsafe fn AddFalls(hy: &Ref<IslandHydrology>, tribs: &List<Ref<RiverLine>>, field: &Ref<TerrainSampler_Field>) {
if (*GenExperiments_OldFalls.p()) {
IslandHydrology::AddFallsOld(hy, tribs);
return;
}
IslandHydrology::AddGeologicalFalls(hy, tribs, field);
}
/// Hydrology.cs:1718
pub unsafe fn FitLevelsToValleys(hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>, parallelism: i32) {
let mut po: i32 = m::maxi(1i32, parallelism);
let mut nr: i32 = (*(*hy).Rivers.p()).Count();
let mut caps: Arr<Arr<f32>> = Arr::<Arr<f32>>::new(nr);
parallel_for(0i32, nr, (po.clone()), |ri: i32| { let mut r: Ref<RiverLine> = (*(*(*hy).Rivers.p()).at(ri)).clone();
let mut m_: i32 = RiverLine::get_Count(&*r);
if (*r.Still.p()) || (m_ < 3i32) {
return;
}
let mut floor: f32 = IslandHydrology::LakeEnd(hy, &r);
let mut cap: Arr<f32> = zero::<Arr<f32>>();
{
let mut k: i32 = 0i32;
'l1: while k < m_ {
'c1: {
let mut w: f32 = (*(*r.W.p()).at(k));
if w < 1f32 {
break 'c1;
}
let mut a: i32 = m::maxi(0i32, (k - 1i32));
let mut b: i32 = m::mini((m_ - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*r.X.p()).at(b)) - (*(*r.X.p()).at(a)));
let mut tz: f64 = ((*(*r.Z.p()).at(b)) - (*(*r.Z.p()).at(a)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
break 'c1;
}
let mut nx: f64 = ((-tz) / tl);
let mut nz: f64 = (tx / tl);
let mut db: f64 = (((((*(*r.Width.p()).at(k)) as f64) * 0.5f64) * 1.35f64) + 1f64);
let mut margin: f32 = (0.1f32 + ((m::clampf((0.3f32 + (0.012f32 * (*(*r.Width.p()).at(k)))), 0.3f32, 0.75f32) - 0.1f32) * IslandHydrology::SmoothStep(0.6f32, 2f32, w)));
let mut c: f32 = f32::MAX;
{
let mut sg: i32 = (-1i32);
'l2: while sg <= 1i32 {
{
let mut x: f64 = ((*(*r.X.p()).at(k)) + ((nx * (sg as f64)) * db));
let mut z: f64 = ((*(*r.Z.p()).at(k)) + ((nz * (sg as f64)) * db));
let mut hb: f32 = zero::<f32>();
let mut lake: f32 = zero::<f32>();
if (!IslandHydrology::BankGround(hy, field, x, z, (&raw const hb).cast_mut(), (&raw const lake).cast_mut())) || (hb <= 0.5f32) {
c = f32::MAX;
break 'l2;
}
let mut other: f32 = zero::<f32>();
let mut g: f32 = IslandHydrology::GroundWithout(&*(*hy), x, z, hb, ri, (&raw const other).cast_mut());
if !(other == f32::NEG_INFINITY) {
g = m::maxf(g, other);
}
c = m::minf(c, m::maxf((g - margin), lake));
}
sg += 2i32;
}
}
if c == f32::MAX {
break 'c1;
}
if c < (w - 0.5f32) {
if (cap.is_null()) {
cap = Arr::<f32>::new(m_);
(cap.clone()).Fill(f32::MAX);
}
(*cap.at(k)) = m::maxf(c, m::minf(w, floor));
}
}
k += 1;
}
}
put_in(&raw mut (*caps.at(ri)), caps.is_shared(), cap.clone());
 });
let mut lowered: i32 = 0i32;
let mut points: i32 = 0i32;
let mut worst: f32 = 0f32;
#[inline]
unsafe fn Grade(r: &Ref<RiverLine>, w0: &Arr<f32>) {
let mut m_: i32 = RiverLine::get_Count(&*(*r));
{
let mut k: i32 = 1i32;
'l3: while k < m_ {
if (*(*(*r).W.p()).at(k)) > (*(*(*r).W.p()).at((k - 1i32))) {
(*(*(*r).W.p()).at(k)) = (*(*(*r).W.p()).at((k - 1i32)));
}
k += 1;
}
}
{
let mut k: i32 = (m_ - 2i32);
'l4: while k >= 0i32 {
{
let mut a: i32 = m::maxi(0i32, (k - 2i32));
let mut b: i32 = m::mini((m_ - 1i32), (k + 2i32));
let mut s0: f32 = m::maxf(0f32, (((*(*w0).at(a)) - (*(*w0).at(b))) / m::maxf(1f32, ((*(*(*r).Along.p()).at(b)) - (*(*(*r).Along.p()).at(a))))));
let mut lim: f32 = ((*(*(*r).W.p()).at((k + 1i32))) + (m::maxf((s0 * 1.5f32), (s0 + 0.02f32)) * ((*(*(*r).Along.p()).at((k + 1i32))) - (*(*(*r).Along.p()).at(k)))));
if (*(*(*r).W.p()).at(k)) > lim {
(*(*(*r).W.p()).at(k)) = lim;
}
}
k -= 1;
}
}
}
{
let mut ri: i32 = 0i32;
'l5: while ri < nr {
'c5: {
let mut cap: Arr<f32> = (*caps.at(ri)).clone();
if (cap.is_null()) {
break 'c5;
}
let mut r: Ref<RiverLine> = (*(*(*hy).Rivers.p()).at(ri)).clone();
let mut m_: i32 = RiverLine::get_Count(&*r);
let mut w0: Arr<f32> = (*r.W.p()).Clone_();
{
let mut k: i32 = 0i32;
'l6: while k < m_ {
if (*cap.at(k)) < (*(*r.W.p()).at(k)) {
(*(*r.W.p()).at(k)) = (*cap.at(k));
}
k += 1;
}
}
Grade(&r, &w0);
{
let mut k: i32 = 0i32;
'l7: while k < m_ {
{
let mut dr: f32 = ((*w0.at(k)) - (*(*r.W.p()).at(k)));
if dr > 0.5f32 {
points += 1;
if dr > worst {
worst = dr;
}
}
}
k += 1;
}
}
lowered += 1;
}
ri += 1;
}
}
let mut cutTo: i32 = 0i32;
{
let mut pass: i32 = 0i32;
'l8: while pass < 12i32 {
{
let mut any: bool = false;
{
let __a9 = &(*(*hy).Rivers.p());
let mut __i9 = 0i32;
'l9: while __i9 < __a9.Count() {
let __x9 = __a9.at(__i9);
__i9 += 1;
let mut t: Ref<RiverLine> = (*__x9).clone();
if (((*t.JoinTo.p()).is_null())) || ((*t.JoinK.p()) >= RiverLine::get_Count(&*((*t.JoinTo.p()).clone()))) {
continue 'l9;
}
let mut into: Ref<RiverLine> = (*t.JoinTo.p()).clone();
let mut w0: Arr<f32> = zero::<Arr<f32>>();
let mut w: f32 = m::maxf((*(*t.W.p()).last(1i32)), 0.05f32);
if (*(*into.W.p()).at((*t.JoinK.p()))) > (w + 0.05f32) {
w0 = (*into.W.p()).Clone_();
(*(*into.W.p()).at((*t.JoinK.p()))) = w;
}
{
let mut q: i32 = (RiverLine::get_Count(&*t) - 2i32);
'l10: loop {
let mut k: i32 = zero::<i32>();
let mut on: f32 = zero::<f32>();
if !(((q > 0i32) && IslandHydrology::Beside(&t, q, (&raw const k).cast_mut(), (&raw const on).cast_mut()))) { break; }
'c10: {
w = m::maxf((*(*t.W.p()).at(q)), 0.05f32);
if ((*(*into.W.p()).at(k)) + (((*(*into.W.p()).at((k + 1i32))) - (*(*into.W.p()).at(k))) * on)) <= (w + 0.05f32) {
break 'c10;
}
if w0.is_null() { w0 = (*into.W.p()).Clone_(); }
(*(*into.W.p()).at(k)) = m::minf((*(*into.W.p()).at(k)), w);
(*(*into.W.p()).at((k + 1i32))) = m::minf((*(*into.W.p()).at((k + 1i32))), w);
}
q -= 1;
}
}
if (w0.is_null()) {
continue 'l9;
}
Grade(&into, &w0);
any = true;
cutTo += 1;
}
}
if !any {
break 'l8;
}
}
pass += 1;
}
}
{
let __a11 = &(*(*hy).Rivers.p());
let mut __i11 = 0i32;
'l11: while __i11 < __a11.Count() {
let __x11 = __a11.at(__i11);
__i11 += 1;
let mut t: Ref<RiverLine> = (*__x11).clone();
IslandHydrology::MeetLevel(&t);
}
}
{
let __a12 = &(*(*hy).Rivers.p());
let mut __i12 = 0i32;
'l12: while __i12 < __a12.Count() {
let __x12 = __a12.at(__i12);
__i12 += 1;
let mut r: Ref<RiverLine> = (*__x12).clone();
IslandHydrology::FinishLine(&r);
{
let mut k: i32 = 0i32;
'l13: while k < RiverLine::get_Count(&*r) {
(*(*r.Foam.p()).at(k)) = m::clampf((((*(*r.Slope.p()).at(k)) - 0.1f32) * 2f32), 0f32, 0.5f32);
k += 1;
}
}
RiverForm::Forget(&r);
}
}
{ let mut __s = String::from((*(*hy).FitStats.p()).or_empty()); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("; to the other rivers' valleys: "); Fmt::fmt_(&lowered, "", &mut __s); __s.push_str(" rivers, "); Fmt::fmt_(&points, "", &mut __s); __s.push_str(" points lowered > 0.5 m (at most "); Fmt::fmt_(&worst, "0", &mut __s); __s.push_str(" m); "); Fmt::fmt_(&cutTo, "", &mut __s); __s.push_str(" cut down to a side stream");  Str::new(&__s) }), "", &mut __s); put_in(&raw mut (*(*hy).FitStats.p()), (*hy).is_shared(), Str::new(&__s)); }
}
/// Hydrology.cs:1833
pub unsafe fn Beside(t: &Ref<RiverLine>, q: i32, k: *mut i32, on: *mut f32) -> bool {
let mut into: Ref<RiverLine> = (*(*t).JoinTo.p()).clone();
(*k) = 0i32;
(*on) = 0f32;
if ((*(*(*t).Along.p()).at((RiverLine::get_Count(&*(*t)) - 1i32))) - (*(*(*t).Along.p()).at(q))) > 200f32 {
return false;
}
let mut near: f64 = f64::MAX;
let mut half: f32 = 0f32;
{
let mut i: i32 = m::maxi(0i32, ((*(*t).JoinK.p()) - 30i32));
'l1: while ((i + 1i32) < RiverLine::get_Count(&*into)) && (i <= ((*(*t).JoinK.p()) + 30i32)) {
'c1: {
let mut vx: f64 = ((*(*into.X.p()).at((i + 1i32))) - (*(*into.X.p()).at(i)));
let mut vz: f64 = ((*(*into.Z.p()).at((i + 1i32))) - (*(*into.Z.p()).at(i)));
let mut len2: f64 = ((vx * vx) + (vz * vz));
let mut u: f64 = (if len2 > 1E-09f64 { m::clampd((((((*(*(*t).X.p()).at(q)) - (*(*into.X.p()).at(i))) * vx) + (((*(*(*t).Z.p()).at(q)) - (*(*into.Z.p()).at(i))) * vz)) / len2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = ((*(*(*t).X.p()).at(q)) - ((*(*into.X.p()).at(i)) + (vx * u)));
let mut dz: f64 = ((*(*(*t).Z.p()).at(q)) - ((*(*into.Z.p()).at(i)) + (vz * u)));
let mut d: f64 = ((dx * dx) + (dz * dz));
if d >= near {
break 'c1;
}
near = d;
(*k) = i;
(*on) = (u as f32);
half = (((*(*into.Width.p()).at(i)) + (((*(*into.Width.p()).at((i + 1i32))) - (*(*into.Width.p()).at(i))) * (u as f32))) * 0.5f32);
}
i += 1;
}
}
half = (((half * 1.2f32) + ((*(*(*t).Width.p()).at(q)) * 0.5f32)) + 1f32);
return (near < ((half * half) as f64));

unreachable!()
}
/// Hydrology.cs:1854
#[inline]
pub unsafe fn MeetLevel(t: &Ref<RiverLine>) {
let mut into: Ref<RiverLine> = (*(*t).JoinTo.p()).clone();
let mut last: i32 = (RiverLine::get_Count(&*(*t)) - 1i32);
if ((into.is_null())) || ((*(*t).JoinK.p()) >= RiverLine::get_Count(&*into)) {
return;
}
(*(*(*t).W.p()).at(last)) = m::minf((*(*(*t).W.p()).at(last)), (*(*into.W.p()).at((*(*t).JoinK.p()))));
{
let mut q: i32 = (last - 1i32);
'l1: loop {
let mut k: i32 = zero::<i32>();
let mut on: f32 = zero::<f32>();
if !(((q > 0i32) && IslandHydrology::Beside(t, q, (&raw const k).cast_mut(), (&raw const on).cast_mut()))) { break; }
{
let mut w: f32 = ((*(*into.W.p()).at(k)) + (((*(*into.W.p()).at((k + 1i32))) - (*(*into.W.p()).at(k))) * on));
if (*(*(*t).W.p()).at(q)) > w {
(*(*(*t).W.p()).at(q)) = m::maxf(w, (*(*(*t).W.p()).at((q + 1i32))));
}
}
q -= 1;
}
}
}
/// Hydrology.cs:1889
pub unsafe fn AddGeologicalFalls(hy: &Ref<IslandHydrology>, tribs: &List<Ref<RiverLine>>, field: &Ref<TerrainSampler_Field>) {
let mut index: Dict<Ref<RiverLine>, i32> = DictV::<Ref<RiverLine>, i32>::new();
{
let mut i: i32 = 0i32;
'l1: while i < (*(*hy).Rivers.p()).Count() {
index.set(((*(*(*hy).Rivers.p()).at(i)).clone()), i);
i += 1;
}
}
let refused: Var<i32> = Var::new(0i32);
#[inline]
unsafe fn Held(index: &Dict<Ref<RiverLine>, i32>, hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>, refused: &Var<i32>, l: &Ref<RiverLine>, p: i32, e: i32, cascade: bool) -> bool {
let mut ri: i32 = (*(*index).at(l));
let mut wTop: f32 = (*(*(*l).W.p()).at(p));
let mut wBot: f32 = (*(*(*l).W.p()).at(e));
let mut H: f32 = m::maxf(2f32, (wTop - wBot));
let mut width: f32 = (*(*(*l).Width.p()).at(p));
let mut v0: f32 = m::clampf((1.4f32 + (width * 0.09f32)), 1.4f32, 4f32);
let mut xLand: f32 = m::minf((v0 * ((2f32 * H) / 9.81f32).sqrt()), (((*(*(*l).Along.p()).at(e)) - (*(*(*l).Along.p()).at(p))) * 0.5f32));
let mut poolMin: f32 = ((width * 0.8f32) + 4f32);
let mut poolR: f32 = (if cascade { m::clampf((((0.2f32 * H) + (0.65f32 * width)) + 2f32), ((width * 0.6f32) + 2.5f32), m::maxf(18f32, ((width * 0.6f32) + 2.5f32))) } else { m::minf(m::maxf((((0.28f32 * H) + (0.8f32 * width)) + 3f32), poolMin), m::maxf(40f32, poolMin)) });
let mut a0: i32 = m::maxi(0i32, (p - 2i32));
let mut b0: i32 = m::mini((RiverLine::get_Count(&*(*l)) - 1i32), (p + 2i32));
let mut tx: f64 = ((*(*(*l).X.p()).at(b0)) - (*(*(*l).X.p()).at(a0)));
let mut tz: f64 = ((*(*(*l).Z.p()).at(b0)) - (*(*(*l).Z.p()).at(a0)));
let mut tl: f64 = m::maxd((1E-06f64), (((tx * tx) + (tz * tz)).sqrt()));
tx /= tl;
tz /= tl;
let mut px: f64 = ((*(*(*l).X.p()).at(p)) + (tx * ((xLand as f64) + (0.25f64 * (poolR as f64)))));
let mut pz: f64 = ((*(*(*l).Z.p()).at(p)) + (tz * ((xLand as f64) + (0.25f64 * (poolR as f64)))));
let mut q: i32 = p;
'l2: while ((q + 1i32) < RiverLine::get_Count(&*(*l))) && (((*(*(*l).Along.p()).at(q)) - (*(*(*l).Along.p()).at(p))) < (xLand + (poolR * 1.25f32))) {
q += 1;
}
let mut ox: f64 = ((*(*(*l).X.p()).at(q)) - px);
let mut oz: f64 = ((*(*(*l).Z.p()).at(q)) - pz);
let mut ol: f64 = ((ox * ox) + (oz * oz)).sqrt();
if ol < 0.001f64 {
ox = tx;
oz = tz;
} else {
ox /= ol;
oz /= ol;
}
{
let mut i: i32 = 0i32;
'l3: while i < 8i32 {
'c3: {
let mut ang: f64 = (((i as f64) * 3.141592653589793f64) / 4f64);
let mut dx: f64 = m::cos(ang);
let mut dz: f64 = m::sin(ang);
if ((dx * ox) + (dz * oz)) > 0.64f64 {
break 'c3;
}
let mut x: f64 = (px + ((dx * 0.85f64) * (poolR as f64)));
let mut z: f64 = (pz + ((dz * 0.85f64) * (poolR as f64)));
let mut hb: f32 = zero::<f32>();
let mut lake: f32 = zero::<f32>();
if (!IslandHydrology::BankGround(hy, field, x, z, (&raw const hb).cast_mut(), (&raw const lake).cast_mut())) || (hb <= 0.5f32) {
break 'c3;
}
let mut other: f32 = zero::<f32>();
let mut g: f32 = IslandHydrology::GroundWithout(&*(*hy), x, z, hb, ri, (&raw const other).cast_mut());
if !(other == f32::NEG_INFINITY) {
g = m::maxf(g, other);
}
if m::maxf(g, lake) < (wBot - 1f32) {
(*refused.p()) += 1;
return false;
}
}
i += 1;
}
}
if IslandHydrology::RiverAbove(&*(*hy), px, pz, ri, wBot, poolR) {
(*refused.p()) += 1;
return false;
}
{
let mut k: i32 = (p + 1i32);
'l4: while k <= e {
if IslandHydrology::RiverAbove(&*(*hy), (*(*(*l).X.p()).at(k)), (*(*(*l).Z.p()).at(k)), ri, m::minf((*(*(*l).W.p()).at(k)), (wBot + (0.012f32 * ((*(*(*l).Along.p()).at(e)) - (*(*(*l).Along.p()).at(k)))))), ((*(*(*l).Width.p()).at(k)) * 0.5f32)) {
(*refused.p()) += 1;
return false;
}
k += 1;
}
}
return true;

unreachable!()
}
let mut joins: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a5 = tribs;
let mut __i5 = 0i32;
'l5: while __i5 < __a5.Count() {
let __x5 = __a5.at(__i5);
__i5 += 1;
let mut t: Ref<RiverLine> = (*__x5).clone();
joins.Add(((*(*t.X.p()).at((RiverLine::get_Count(&*t) - 1i32))), (*(*t.Z.p()).at((RiverLine::get_Count(&*t) - 1i32)))));
}
}
#[inline]
unsafe fn Wet(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> bool {
let mut ice: f32 = zero::<f32>();
let mut lm: f32 = zero::<f32>();
return (IslandHydrology::SampleGrid(&*(*hy), x, z, (&mut zero::<f32>() as *mut _), (&raw const ice).cast_mut(), (&raw const lm).cast_mut(), (&mut zero::<f32>() as *mut _)) && ((lm > 0.02f32) || (ice > 0.1f32)));

unreachable!()
}
let mut lips: List<(f64, f64)> = ListV::<(f64, f64)>::new();
#[inline]
unsafe fn Crowded(lips: &List<(f64, f64)>, x: f64, z: f64, d: f64) -> bool {
{
let __a6 = lips;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut f: (f64, f64) = (*__x6);
if (((f.0 - x) * (f.0 - x)) + ((f.1 - z) * (f.1 - z))) < (d * d) {
return true;
}
}
}
return false;

unreachable!()
}
{
let __a7 = tribs;
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut t: Ref<RiverLine> = (*__x7).clone();
if ((((*(*hy).ConfluenceFalls.p()) >= 60i32) || (*t.Still.p())) || (RiverLine::get_Count(&*t) < 8i32)) || (!((*t.FallId.p()).is_null())) {
continue 'l7;
}
let mut last: i32 = (RiverLine::get_Count(&*t) - 1i32);
if (*(*t.Width.p()).at(last)) < 0.8f32 {
continue 'l7;
}
let mut p: i32 = (-1i32);
{
let mut pass: i32 = 0i32;
'l8: while (pass < 2i32) && (p < 0i32) {
'c8: {
let mut reach: f32 = (if pass == 0i32 { 60f32 } else { 200f32 });
let mut minDrop: f32 = (if pass == 0i32 { 8f32 } else { 15f32 });
let mut minSlope: f32 = (if pass == 0i32 { 0.15f32 } else { 0.12f32 });
let mut q: i32 = last;
'l9: while (q > 0i32) && (((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q))) < reach) {
q -= 1;
}
let mut run: f32 = ((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q)));
let mut dropAll: f32 = ((*(*t.W.p()).at(q)) - (*(*t.W.p()).at(last)));
if (dropAll < minDrop) || (dropAll < (minSlope * run)) {
break 'c8;
}
let mut back: f32 = (if pass == 0i32 { m::clampf((((0.35f32 * dropAll) + ((*t.JoinWidth.p()) * 0.5f32)) + 2f32), 8f32, 45f32) } else { run });
let mut pp: i32 = last;
'l10: while (pp > 2i32) && (((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(pp))) < back) {
pp -= 1;
}
if (pp >= 2i32) && (((*(*t.W.p()).at(pp)) - (*(*t.W.p()).at(last))) >= 8f32) {
p = pp;
}
}
pass += 1;
}
}
if p < 0i32 {
continue 'l7;
}
let mut lx: f64 = (*(*t.X.p()).at(p));
let mut lz: f64 = (*(*t.Z.p()).at(p));
if ((Wet(hy, lx, lz) || Wet(hy, (*(*t.X.p()).at(last)), (*(*t.Z.p()).at(last)))) || Crowded(&lips, lx, lz, 150f64)) || (!Held(&index, hy, field, &refused, &t, p, last, false)) {
continue 'l7;
}
let mut cf: Waterfall = IslandHydrology::CutFall(&t, p, last, (((*(*hy).Falls.p()).Count()) as i16), false);
cf.Kind = 1u8;
(*(*hy).Falls.p()).Add(cf);
(*(*hy).Mists.p()).Add(({ let mut __o11 = zero::<MistPoint>(); __o11.X = cf.FootX;__o11.Z = cf.FootZ;__o11.Y = cf.Bottom;__o11.Size = m::clampf(((cf.Width * 0.9f32) + (Waterfall::get_Height((&raw const cf).cast_mut()) * 0.12f32)), 6f32, 20f32);__o11 }));
lips.Add((lx, lz));
(*(*hy).ConfluenceFalls.p()) += 1;
}
}
let mut n: i32 = (*(*hy).N.p());
let mut S: Arr<f32> = Arr::<f32>::new((n * n));
{
let mut c: i32 = 0i32;
'l12: while c < S.Length() {
(*S.at(c)) = m::maxf((*(*(*hy).Height.p()).at(c)), 0f32);
c += 1;
}
}
let mut rad: i32 = m::maxi(2i32, m::f64_i32((((1500f64 / (*(*hy).Cell.p())) / 1.7f64).round_ties_even())));
{
let mut pass: i32 = 0i32;
'l13: while pass < 3i32 {
IslandHydrology::BoxBlurRows(&S, n, rad, true);
pass += 1;
}
}
{
let mut pass: i32 = 0i32;
'l14: while pass < 3i32 {
IslandHydrology::BoxBlurRows(&S, n, rad, false);
pass += 1;
}
}
#[inline]
unsafe fn SAt(hy: &Ref<IslandHydrology>, n: i32, S: &Arr<f32>, x: f64, z: f64) -> f32 {
let mut fx: f64 = m::clampd((((x - (*(*hy).X0.p())) / (*(*hy).Cell.p())) - 0.5f64), 0f64, ((n as f64) - 1.001f64));
let mut fz: f64 = m::clampd((((z - (*(*hy).Z0.p())) / (*(*hy).Cell.p())) - 0.5f64), 0f64, ((n as f64) - 1.001f64));
let mut i: i32 = m::f64_i32(fx);
let mut j: i32 = m::f64_i32(fz);
let mut tx: f32 = ((fx - (i as f64)) as f32);
let mut tz: f32 = ((fz - (j as f64)) as f32);
let mut k: i32 = ((j * n) + i);
let mut a: f32 = ((*(*S).at(k)) + (((*(*S).at((k + 1i32))) - (*(*S).at(k))) * tx));
let mut b: f32 = ((*(*S).at((k + n))) + (((*(*S).at(((k + n) + 1i32))) - (*(*S).at((k + n)))) * tx));
return (a + ((b - a) * tz));

unreachable!()
}
let mut depths: List<f32> = ListV::<f32>::new();
{
let __a15 = &(*(*hy).Rivers.p());
let mut __i15 = 0i32;
'l15: while __i15 < __a15.Count() {
let __x15 = __a15.at(__i15);
__i15 += 1;
let mut line: Ref<RiverLine> = (*__x15).clone();
if (*line.Still.p()) {
continue 'l15;
}
{
let mut k: i32 = 0i32;
'l16: while k < RiverLine::get_Count(&*line) {
{
let mut d: f32 = (SAt(hy, n, &S, (*(*line.X.p()).at(k)), (*(*line.Z.p()).at(k))) - (*(*line.W.p()).at(k)));
if (d > 5f32) && ((*(*line.W.p()).at(k)) > 10f32) {
depths.Add(d);
}
}
k += 3i32;
}
}
}
}
depths.Sort();
let mut seed: u32 = (((((*(*hy).Gx.p()) * 73856093i32) as u32) ^ (((*(*hy).Gz.p()) * 19349663i32) as u32)) ^ 1540483477u32);
#[inline]
unsafe fn U(seed: u32, salt: u32) -> f32 {
(((IslandHydrology::FallHash((seed ^ (salt * 2654435761u32))) & 16777215u32) as f32) / 16777216f32)
}
let mut nb: i32 = (2i32 + m::mini(2i32, m::f32_i32((U(seed, 1u32) * 3f32))));
let mut beds: List<(f32, f32, u32)> = ListV::<(f32, f32, u32)>::new();
if depths.Count() > 50i32 {
{
let mut b: i32 = 0i32;
'l17: while b < nb {
{
let mut q: f32 = ((0.2f32 + ((0.4f32 * (b as f32)) / ((nb - 1i32) as f32))) + ((U(seed, (10u32 + (b as u32))) - 0.5f32) * 0.08f32));
let mut depth: f32 = (*depths.at(m::f32_i32((m::clampf(q, 0.15f32, 0.7f32) * ((depths.Count() - 1i32) as f32)))));
beds.Add((depth, (15f32 + (35f32 * U(seed, (20u32 + (b as u32))))), (30u32 + (b as u32))));
}
b += 1;
}
}
}
#[inline]
unsafe fn Thick(beds: &List<(f32, f32, u32)>, seed: u32, b: i32, x: f64, z: f64) -> f32 {
((*(*beds).at(b)).1 * (0.7f32 + (0.6f32 * IslandHydrology::FallNoise((x / 2500f64), (z / 2500f64), (seed ^ (*(*beds).at(b)).2)))))
}
let mut cands: List<(Ref<RiverLine>, i32, i32, f32)> = ListV::<(Ref<RiverLine>, i32, i32, f32)>::new();
{
let __a18 = &(*(*hy).Rivers.p());
let mut __i18 = 0i32;
'l18: while __i18 < __a18.Count() {
let __x18 = __a18.at(__i18);
__i18 += 1;
let mut line: Ref<RiverLine> = (*__x18).clone();
if (*line.Still.p()) || (RiverLine::get_Count(&*line) < 12i32) {
continue 'l18;
}
let mut total: f32 = (*(*line.Along.p()).at((RiverLine::get_Count(&*line) - 1i32)));
if !(((*line.ToSea.p()) && ((*(*line.Width.p()).at((RiverLine::get_Count(&*line) - 1i32))) >= 6f32)) || (total >= 8000f32)) {
continue 'l18;
}
let mut bp: i32 = (-1i32);
let mut be: i32 = (-1i32);
let mut bd: f32 = 0f32;
{
let mut p: i32 = 2i32;
'l19: while (p < (RiverLine::get_Count(&*line) - 2i32)) && ((*(*line.Along.p()).at(p)) <= 1500f32) {
'c19: {
if (((*(*line.Along.p()).at(p)) < 40f32) || ((*(*line.W.p()).at(p)) < 20f32)) || ((*(*line.Braid.p()).at(p)) > 0.05f32) {
break 'c19;
}
let mut e: i32 = p;
'l20: while (((e + 1i32) < RiverLine::get_Count(&*line)) && (((*(*line.Along.p()).at((e + 1i32))) - (*(*line.Along.p()).at(p))) <= 260f32)) && (((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e))) < 160f32) {
e += 1;
}
let mut drop: f32 = ((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e)));
let mut run: f32 = ((*(*line.Along.p()).at(e)) - (*(*line.Along.p()).at(p)));
if (((drop > bd) && (drop >= 25f32)) && (drop >= (0.15f32 * run))) && ((total - (*(*line.Along.p()).at(e))) > 40f32) {
bd = drop;
bp = p;
be = e;
}
}
p += 1;
}
}
if bp >= 0i32 {
cands.Add((line.clone(), bp, be, (1000f32 + bd)));
}
}
}
{
let __a21 = &(*(*hy).Rivers.p());
let mut __i21 = 0i32;
'l21: while __i21 < __a21.Count() {
let __x21 = __a21.at(__i21);
__i21 += 1;
let mut line: Ref<RiverLine> = (*__x21).clone();
if ((*line.Still.p()) || (RiverLine::get_Count(&*line) < 12i32)) || (beds.Count() == 0i32) {
continue 'l21;
}
let mut total: f32 = (*(*line.Along.p()).at((RiverLine::get_Count(&*line) - 1i32)));
let mut iPrev: f32 = (SAt(hy, n, &S, (*(*line.X.p()).at(0i32)), (*(*line.Z.p()).at(0i32))) - (*(*line.W.p()).at(0i32)));
{
let mut p: i32 = 1i32;
'l22: while p < (RiverLine::get_Count(&*line) - 2i32) {
{
let mut iHere: f32 = (SAt(hy, n, &S, (*(*line.X.p()).at(p)), (*(*line.Z.p()).at(p))) - (*(*line.W.p()).at(p)));
{
let mut b: i32 = 0i32;
'l23: while b < beds.Count() {
'c23: {
let mut d: f32 = (*beds.at(b)).0;
if !((iPrev < d) && (iHere >= d)) {
break 'c23;
}
if ((((*(*line.Along.p()).at(p)) < 80f32) || ((*(*line.W.p()).at(p)) < 15f32)) || ((*(*line.Width.p()).at(p)) < 1.2f32)) || ((*(*line.Braid.p()).at(p)) > 0.05f32) {
break 'c23;
}
let mut target: f32 = Thick(&beds, seed, b, (*(*line.X.p()).at(p)), (*(*line.Z.p()).at(p)));
let mut e: i32 = p;
'l24: while (((e + 1i32) < RiverLine::get_Count(&*line)) && (((*(*line.Along.p()).at((e + 1i32))) - (*(*line.Along.p()).at(p))) <= 260f32)) && (((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e))) < target) {
e += 1;
}
let mut drop: f32 = ((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e)));
let mut run: f32 = ((*(*line.Along.p()).at(e)) - (*(*line.Along.p()).at(p)));
if ((drop < m::maxf(10f32, (0.6f32 * target))) || (drop < (0.09f32 * run))) || ((total - (*(*line.Along.p()).at(e))) < 40f32) {
break 'c23;
}
cands.Add((line.clone(), p, e, drop));
}
b += 1;
}
}
iPrev = iHere;
}
p += 1;
}
}
}
}
cands.Sort_by(|a: &(Ref<RiverLine>, i32, i32, f32), b: &(Ref<RiverLine>, i32, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
let mut chosen: Dict<Ref<RiverLine>, List<(i32, i32)>> = DictV::<Ref<RiverLine>, List<(i32, i32)>>::new();
#[inline]
unsafe fn Pick(chosen: &Dict<Ref<RiverLine>, List<(i32, i32)>>, joins: &List<(f64, f64)>, lips: &List<(f64, f64)>, hy: &Ref<IslandHydrology>, index: &Dict<Ref<RiverLine>, i32>, field: &Ref<TerrainSampler_Field>, refused: &Var<i32>, l: &Ref<RiverLine>, p: i32, e: i32, spacing: f64) -> bool {
let mut lx: f64 = (*(*(*l).X.p()).at(p));
let mut lz: f64 = (*(*(*l).Z.p()).at(p));
if Crowded(lips, lx, lz, spacing) {
return false;
}
let mut same: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if (*chosen).TryGetValue(l, (&raw const same).cast_mut()) {
{
let __a25 = &same;
let mut __i25 = 0i32;
'l25: while __i25 < __a25.Count() {
let __x25 = __a25.at(__i25);
__i25 += 1;
let mut p0: i32 = (*__x25).0;
let mut e0: i32 = (*__x25).1;

if (p <= (e0 + 2i32)) && (p0 <= (e + 2i32)) {
return false;
}
}
}
}
let mut up: i32 = p;
'l26: while (up > 0i32) && (((*(*(*l).Along.p()).at(p)) - (*(*(*l).Along.p()).at(up))) < 60f32) {
up -= 1;
}
if (Wet(hy, lx, lz) || Wet(hy, (*(*(*l).X.p()).at(up)), (*(*(*l).Z.p()).at(up)))) || Wet(hy, (*(*(*l).X.p()).at(e)), (*(*(*l).Z.p()).at(e))) {
return false;
}
{
let mut k: i32 = p;
'l27: while k <= e {
{
let mut r: f32 = ((*(*(*l).Width.p()).at(k)) + 30f32);
{
let __a28 = joins;
let mut __i28 = 0i32;
'l28: while __i28 < __a28.Count() {
let __x28 = __a28.at(__i28);
__i28 += 1;
let mut j: (f64, f64) = (*__x28);
if (((j.0 - (*(*(*l).X.p()).at(k))) * (j.0 - (*(*(*l).X.p()).at(k)))) + ((j.1 - (*(*(*l).Z.p()).at(k))) * (j.1 - (*(*(*l).Z.p()).at(k))))) < ((r * r) as f64) {
return false;
}
}
}
}
k += 1;
}
}
if !Held(index, hy, field, refused, l, p, e, false) {
return false;
}
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !((*chosen).TryGetValue(l, (&raw const lst).cast_mut())) {
(*chosen).set(((*l).clone()), { let __v29 = ListV::<(i32, i32)>::new(); lst = __v29.clone(); __v29 });
}
lst.Add((p, e));
(*lips).Add((lx, lz));
return true;

unreachable!()
}
let mut nHead: i32 = 0i32;
let mut nBed: i32 = 0i32;
{
let __a30 = &cands;
let mut __i30 = 0i32;
'l30: while __i30 < __a30.Count() {
let __x30 = __a30.at(__i30);
__i30 += 1;
let mut c: (Ref<RiverLine>, i32, i32, f32) = (*__x30).clone();
let mut head: bool = (c.3 >= 1000f32);
if (if head { (nHead >= 30i32) } else { (nBed >= 150i32) }) {
continue 'l30;
}
if Pick(&chosen, &joins, &lips, hy, &index, field, &refused, &c.0, c.1, c.2, 120f64) {
if head {
nHead += 1;
} else {
nBed += 1;
}
}
}
}
{
let __a31 = &(*(*hy).Rivers.p());
let mut __i31 = 0i32;
'l31: while __i31 < __a31.Count() {
let __x31 = __a31.at(__i31);
__i31 += 1;
let mut line: Ref<RiverLine> = (*__x31).clone();
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(chosen.TryGetValue(&line, (&raw const lst).cast_mut())) {
continue 'l31;
}
lst.Sort_by(|a_: &(i32, i32), b_: &(i32, i32)| -> i32 { let mut a: (i32, i32) = *a_;
let mut b: (i32, i32) = *b_;
b.0.cmp_(&(a.0))
 });
{
let __a32 = &lst;
let mut __i32 = 0i32;
'l32: while __i32 < __a32.Count() {
let __x32 = __a32.at(__i32);
__i32 += 1;
let mut p: i32 = (*__x32).0;
let mut e: i32 = (*__x32).1;

let mut f: Waterfall = IslandHydrology::CutFall(&line, p, e, (((*(*hy).Falls.p()).Count()) as i16), false);
(*(*hy).Falls.p()).Add(f);
let mut size: f32 = m::clampf(((f.Width * 0.9f32) + (Waterfall::get_Height((&raw const f).cast_mut()) * 0.12f32)), 8f32, 26f32);
(*(*hy).Mists.p()).Add(({ let mut __o33 = zero::<MistPoint>(); __o33.X = f.FootX;__o33.Z = f.FootZ;__o33.Y = f.Bottom;__o33.Size = size;__o33 }));
(*(*hy).Mists.p()).Add(({ let mut __o34 = zero::<MistPoint>(); __o34.X = (f.PoolX + ((f.Tx * ((f.PoolR) as f64)) * 0.45f64));__o34.Z = (f.PoolZ + ((f.Tz * ((f.PoolR) as f64)) * 0.45f64));__o34.Y = f.Bottom;__o34.Size = (size * 0.7f32);__o34 }));
}
}
}
}
let mut steps: List<(Ref<RiverLine>, i32, i32, f32)> = ListV::<(Ref<RiverLine>, i32, i32, f32)>::new();
{
let __a35 = &(*(*hy).Rivers.p());
let mut __i35 = 0i32;
'l35: while __i35 < __a35.Count() {
let __x35 = __a35.at(__i35);
__i35 += 1;
let mut line: Ref<RiverLine> = (*__x35).clone();
if (*line.Still.p()) || (RiverLine::get_Count(&*line) < 12i32) {
continue 'l35;
}
let mut total: f32 = (*(*line.Along.p()).at((RiverLine::get_Count(&*line) - 1i32)));
let mut seedL: i64 = ((m::f64_i64(((*(*line.X.p()).at(0i32)).floor())) * 83492791i64) ^ (m::f64_i64(((*(*line.Z.p()).at(0i32)).floor())) * 2654435761i64));
#[inline]
unsafe fn Rnd(seedL: i64, k: i32, salt: i32) -> f32 {
(((IslandHydrology::FallHash((((seedL ^ ((k as i64) * 2654435761i64)) ^ ((salt as i64) * 2246822519i64)) as u32)) & 16777215u32) as f32) / 16777216f32)
}
#[inline]
unsafe fn FallNear(line: &Ref<RiverLine>, a: i32, b: i32) -> bool {
if ((*(*line).FallId.p()).is_null()) {
return false;
}
{
let mut q: i32 = m::maxi(0i32, (a - 6i32));
'l36: while q <= m::mini((RiverLine::get_Count(&*(*line)) - 1i32), (b + 6i32)) {
if ((*(*(*line).FallId.p()).at(q)) as i32) >= 0i32 {
return true;
}
q += 1;
}
}
return false;

unreachable!()
}
let mut k: i32 = 0i32;
'l37: while k < (RiverLine::get_Count(&*line) - 2i32) {
let mut k30: i32 = k;
'l38: while (k30 < (RiverLine::get_Count(&*line) - 1i32)) && (((*(*line.Along.p()).at(k30)) - (*(*line.Along.p()).at(k))) < 30f32) {
k30 += 1;
}
let mut run30: f32 = ((*(*line.Along.p()).at(k30)) - (*(*line.Along.p()).at(k)));
let mut sl: f32 = (if run30 > 1f32 { (((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(k30))) / run30) } else { 0f32 });
if (((((sl < 0.6f32) || ((*(*line.Width.p()).at(k)) < 3f32)) || ((*(*line.W.p()).at(k)) < 20f32)) || ((*(*line.Along.p()).at(k)) < 60f32)) || ((total - (*(*line.Along.p()).at(k))) < 60f32)) || FallNear(&line, k, k30) {
k += 1;
continue 'l37;
}
let mut target: f32 = m::clampf((sl * (5f32 + ((8f32 * Rnd(seedL, k, 1i32)) * Rnd(seedL, k, 1i32)))), 3f32, 10f32);
let mut e: i32 = k;
'l39: while (((e + 1i32) < RiverLine::get_Count(&*line)) && (((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(e))) < target)) && (((*(*line.Along.p()).at((e + 1i32))) - (*(*line.Along.p()).at(k))) <= 40f32) {
e += 1;
}
let mut ok: bool = (((((((((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(e))) >= 2.5f32) && (e > k)) && (!FallNear(&line, k, e))) && ((total - (*(*line.Along.p()).at(e))) > 40f32)) && (!Wet(hy, (*(*line.X.p()).at(k)), (*(*line.Z.p()).at(k))))) && (!Wet(hy, (*(*line.X.p()).at(e)), (*(*line.Z.p()).at(e))))) && (!Crowded(&lips, (*(*line.X.p()).at(k)), (*(*line.Z.p()).at(k)), 60f64)));
{
let mut q: i32 = k;
'l40: while ((q <= (e + 1i32)) && (q < RiverLine::get_Count(&*line))) && ok {
{
let mut rr: f32 = (((*(*line.Width.p()).at(q)) * 0.5f32) + 12f32);
{
let __a41 = &joins;
let mut __i41 = 0i32;
'l41: while __i41 < __a41.Count() {
let __x41 = __a41.at(__i41);
__i41 += 1;
let mut j: (f64, f64) = (*__x41);
if (((j.0 - (*(*line.X.p()).at(q))) * (j.0 - (*(*line.X.p()).at(q)))) + ((j.1 - (*(*line.Z.p()).at(q))) * (j.1 - (*(*line.Z.p()).at(q))))) < ((rr * rr) as f64) {
ok = false;
break 'l41;
}
}
}
}
q += 1;
}
}
if ok {
steps.Add((line.clone(), k, e, (sl * (*(*line.Width.p()).at(k)).sqrt())));
}
let mut gap: f32 = (40f32 + ((110f32 * Rnd(seedL, k, 2i32)) * Rnd(seedL, k, 2i32)));
let mut nk: i32 = m::maxi((e + 1i32), (k + 1i32));
'l42: while (nk < (RiverLine::get_Count(&*line) - 1i32)) && (((*(*line.Along.p()).at(nk)) - (*(*line.Along.p()).at(e))) < gap) {
nk += 1;
}
k = nk;
}
}
}
steps.Sort_by(|a: &(Ref<RiverLine>, i32, i32, f32), b: &(Ref<RiverLine>, i32, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
let mut byLine: Dict<Ref<RiverLine>, List<(i32, i32)>> = DictV::<Ref<RiverLine>, List<(i32, i32)>>::new();
let mut nSteps: i32 = 0i32;
{
let __a43 = &steps;
let mut __i43 = 0i32;
'l43: while __i43 < __a43.Count() {
let __x43 = __a43.at(__i43);
__i43 += 1;
let mut c: (Ref<RiverLine>, i32, i32, f32) = (*__x43).clone();
if nSteps >= 400i32 {
break 'l43;
}
if !Held(&index, hy, field, &refused, &c.0, c.1, c.2, true) {
continue 'l43;
}
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(byLine.TryGetValue(&c.0, (&raw const lst).cast_mut())) {
byLine.set((c.0.clone()), { let __v44 = ListV::<(i32, i32)>::new(); lst = __v44.clone(); __v44 });
}
lst.Add((c.1, c.2));
nSteps += 1;
}
}
{
let __a45 = &(*(*hy).Rivers.p());
let mut __i45 = 0i32;
'l45: while __i45 < __a45.Count() {
let __x45 = __a45.at(__i45);
__i45 += 1;
let mut line: Ref<RiverLine> = (*__x45).clone();
let mut picks: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(byLine.TryGetValue(&line, (&raw const picks).cast_mut())) {
continue 'l45;
}
picks.Sort_by(|a_: &(i32, i32), b_: &(i32, i32)| -> i32 { let mut a: (i32, i32) = *a_;
let mut b: (i32, i32) = *b_;
b.0.cmp_(&(a.0))
 });
{
let __a46 = &picks;
let mut __i46 = 0i32;
'l46: while __i46 < __a46.Count() {
let __x46 = __a46.at(__i46);
__i46 += 1;
let mut p: i32 = (*__x46).0;
let mut e: i32 = (*__x46).1;

let mut f: Waterfall = IslandHydrology::CutFall(&line, p, e, (((*(*hy).Falls.p()).Count()) as i16), true);
(*(*hy).Falls.p()).Add(f);
if Waterfall::get_Height((&raw const f).cast_mut()) >= 6f32 {
(*(*hy).Mists.p()).Add(({ let mut __o47 = zero::<MistPoint>(); __o47.X = f.FootX;__o47.Z = f.FootZ;__o47.Y = f.Bottom;__o47.Size = m::clampf(((f.Width * 0.7f32) + (Waterfall::get_Height((&raw const f).cast_mut()) * 0.1f32)), 5f32, 12f32);__o47 }));
}
}
}
}
}
(*(*hy).Cascades.p()) = nSteps;
{ let mut __s = String::from((*(*hy).FitStats.p()).or_empty()); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("; fall places left out, their pool not held: "); Fmt::fmt_(&(*refused.p()), "", &mut __s);  Str::new(&__s) }), "", &mut __s); put_in(&raw mut (*(*hy).FitStats.p()), (*hy).is_shared(), Str::new(&__s)); }
}
/// Hydrology.cs:2173
pub unsafe fn BoxBlurRows(a: &Arr<f32>, n: i32, r: i32, rows: bool) {
parallel_for(0i32, n, 2i32, |line: i32| { let mut buf: Arr<f32> = Arr::<f32>::new(n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
(*buf.at(i)) = (if rows { (*(*a).at(((line * n) + i))) } else { (*(*a).at(((i * n) + line))) });
i += 1;
}
}
let mut acc: f64 = 0f64;
let mut cnt: i32 = 0i32;
{
let mut i: i32 = 0i32;
'l2: while i <= m::mini(r, (n - 1i32)) {
acc += (*buf.at(i)) as f64;
cnt += 1;
i += 1;
}
}
{
let mut i: i32 = 0i32;
'l3: while i < n {
{
let mut v: f32 = ((acc / (cnt as f64)) as f32);
if rows {
(*(*a).at(((line * n) + i))) = v;
} else {
(*(*a).at(((i * n) + line))) = v;
}
let mut add: i32 = ((i + r) + 1i32);
let mut rem: i32 = (i - r);
if add < n {
acc += (*buf.at(add)) as f64;
cnt += 1;
}
if rem >= 0i32 {
acc -= (*buf.at(rem)) as f64;
cnt -= 1;
}
}
i += 1;
}
}
 });
}
/// Hydrology.cs:2194
#[inline]
pub unsafe fn FallHash(mut h: u32) -> u32 {
h ^= h >> 16i32;
h *= 2146121005u32;
h ^= h >> 15i32;
h *= 2221713035u32;
h ^= h >> 16i32;
return h;

unreachable!()
}
/// Hydrology.cs:2201
#[inline]
pub unsafe fn FallNoise(x: f64, z: f64, seed: u32) -> f32 {
let mut ix: i32 = m::f64_i32((x.floor()));
let mut iz: i32 = m::f64_i32((z.floor()));
let mut tx: f32 = ((x - (ix as f64)) as f32);
let mut tz: f32 = ((z - (iz as f64)) as f32);
tx = ((tx * tx) * (3f32 - (2f32 * tx)));
tz = ((tz * tz) * (3f32 - (2f32 * tz)));
#[inline]
unsafe fn V(seed: u32, a: i32, b: i32) -> f32 {
(((IslandHydrology::FallHash(((seed ^ ((a * 374761393i32) as u32)) ^ ((b * 668265263i32) as u32))) & 65535u32) as f32) / 65535f32)
}
let mut v0: f32 = (V(seed, ix, iz) + ((V(seed, (ix + 1i32), iz) - V(seed, ix, iz)) * tx));
let mut v1: f32 = (V(seed, ix, (iz + 1i32)) + ((V(seed, (ix + 1i32), (iz + 1i32)) - V(seed, ix, (iz + 1i32))) * tx));
return (v0 + ((v1 - v0) * tz));

unreachable!()
}
/// Hydrology.cs:2212
pub unsafe fn AddFallsOld(hy: &Ref<IslandHydrology>, tribs: &List<Ref<RiverLine>>) {
let mut joins: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a1 = tribs;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut t: Ref<RiverLine> = (*__x1).clone();
joins.Add(((*(*t.X.p()).at((RiverLine::get_Count(&*t) - 1i32))), (*(*t.Z.p()).at((RiverLine::get_Count(&*t) - 1i32)))));
}
}
#[inline]
unsafe fn Wet(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> bool {
let mut ice: f32 = zero::<f32>();
let mut lm: f32 = zero::<f32>();
return (IslandHydrology::SampleGrid(&*(*hy), x, z, (&mut zero::<f32>() as *mut _), (&raw const ice).cast_mut(), (&raw const lm).cast_mut(), (&mut zero::<f32>() as *mut _)) && ((lm > 0.02f32) || (ice > 0.1f32)));

unreachable!()
}
let mut confLips: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a2 = tribs;
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut t: Ref<RiverLine> = (*__x2).clone();
if (((confLips.Count() >= 24i32) || (*t.Still.p())) || (RiverLine::get_Count(&*t) < 8i32)) || (!((*t.FallId.p()).is_null())) {
continue 'l2;
}
let mut last: i32 = (RiverLine::get_Count(&*t) - 1i32);
let mut q: i32 = last;
'l3: while (q > 0i32) && (((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q))) < 60f32) {
q -= 1;
}
let mut run: f32 = ((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q)));
let mut dropAll: f32 = ((*(*t.W.p()).at(q)) - (*(*t.W.p()).at(last)));
if ((dropAll < 8f32) || (dropAll < (0.15f32 * run))) || ((*(*t.Width.p()).at(last)) < 0.8f32) {
continue 'l2;
}
let mut back: f32 = m::clampf((((0.35f32 * dropAll) + ((*t.JoinWidth.p()) * 0.5f32)) + 2f32), 8f32, 45f32);
let mut p: i32 = last;
'l4: while (p > 2i32) && (((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(p))) < back) {
p -= 1;
}
if (p < 2i32) || (((*(*t.W.p()).at(p)) - (*(*t.W.p()).at(last))) < 8f32) {
continue 'l2;
}
let mut lx: f64 = (*(*t.X.p()).at(p));
let mut lz: f64 = (*(*t.Z.p()).at(p));
if Wet(hy, lx, lz) || Wet(hy, (*(*t.X.p()).at(last)), (*(*t.Z.p()).at(last))) {
continue 'l2;
}
let mut crowded: bool = false;
{
let __a5 = &confLips;
let mut __i5 = 0i32;
'l5: while __i5 < __a5.Count() {
let __x5 = __a5.at(__i5);
__i5 += 1;
let mut c: (f64, f64) = (*__x5);
if (((c.0 - lx) * (c.0 - lx)) + ((c.1 - lz) * (c.1 - lz))) < 22500f64 {
crowded = true;
break 'l5;
}
}
}
if crowded {
continue 'l2;
}
let mut cf: Waterfall = IslandHydrology::CutFall(&t, p, last, (((*(*hy).Falls.p()).Count()) as i16), false);
cf.Kind = 1u8;
(*(*hy).Falls.p()).Add(cf);
(*(*hy).Mists.p()).Add(({ let mut __o6 = zero::<MistPoint>(); __o6.X = cf.FootX;__o6.Z = cf.FootZ;__o6.Y = cf.Bottom;__o6.Size = m::clampf(((cf.Width * 0.9f32) + (Waterfall::get_Height((&raw const cf).cast_mut()) * 0.12f32)), 6f32, 20f32);__o6 }));
confLips.Add((lx, lz));
}
}
(*(*hy).ConfluenceFalls.p()) = confLips.Count();
let mut grand: List<(Ref<RiverLine>, i32, i32, f32)> = ListV::<(Ref<RiverLine>, i32, i32, f32)>::new();
let mut varied: List<(Ref<RiverLine>, i32, i32, f32)> = ListV::<(Ref<RiverLine>, i32, i32, f32)>::new();
{
let __a7 = &(*(*hy).Rivers.p());
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut line: Ref<RiverLine> = (*__x7).clone();
if (*line.Still.p()) || (RiverLine::get_Count(&*line) < 12i32) {
continue 'l7;
}
let mut total: f32 = (*(*line.Along.p()).at((RiverLine::get_Count(&*line) - 1i32)));
let mut seedL: i64 = ((m::f64_i64(((*(*line.X.p()).at(0i32)).floor())) * 73856093i64) ^ (m::f64_i64(((*(*line.Z.p()).at(0i32)).floor())) * 19349663i64));
{
let mut p: i32 = 2i32;
'l8: while p < (RiverLine::get_Count(&*line) - 2i32) {
'c8: {
if ((*(*line.Along.p()).at(p)) < 80f32) || ((total - (*(*line.Along.p()).at(p))) < 140f32) {
break 'c8;
}
if (((*(*line.W.p()).at(p)) < 20f32) || ((*(*line.Width.p()).at(p)) < 2.5f32)) || ((*(*line.Braid.p()).at(p)) > 0.05f32) {
break 'c8;
}
let mut wf: f32 = (0.4f32 + (0.6f32 * m::minf(1f32, ((*(*line.Width.p()).at(p)) / 10f32))));
let mut hsh: u32 = ((seedL ^ ((p as i64) * 83492791i64)) as u32);
hsh ^= hsh >> 16i32;
hsh *= 2146121005u32;
hsh ^= hsh >> 15i32;
hsh *= 2221713035u32;
hsh ^= hsh >> 16i32;
let mut u1: f32 = (((hsh & 65535u32) as f32) / 65536f32);
let mut u2: f32 = (((hsh >> 16i32) as f32) / 65536f32);
let mut target: f32 = (12f32 * m::powf(7.5f32, (u1 * u1)));
{
let mut tier: i32 = 0i32;
'l9: while tier < 2i32 {
'c9: {
let mut maxDrop: f32 = (if tier == 0i32 { 90f32 } else { target });
let mut e: i32 = p;
'l10: while (((e + 1i32) < RiverLine::get_Count(&*line)) && (((*(*line.Along.p()).at((e + 1i32))) - (*(*line.Along.p()).at(p))) <= 260f32)) && (((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e))) < maxDrop) {
e += 1;
}
let mut drop: f32 = ((*(*line.W.p()).at(p)) - (*(*line.W.p()).at(e)));
let mut run: f32 = ((*(*line.Along.p()).at(e)) - (*(*line.Along.p()).at(p)));
if ((drop < 12f32) || (drop < (0.09f32 * run))) || ((total - (*(*line.Along.p()).at(e))) < 40f32) {
break 'c9;
}
if tier == 0i32 {
if (*(*line.Width.p()).at(p)) >= 5f32 {
grand.Add((line.clone(), p, e, (drop * wf)));
}
} else {
varied.Add((line.clone(), p, e, (wf * (0.5f32 + u2))));
}
}
tier += 1;
}
}
}
p += 1;
}
}
}
}
grand.Sort_by(|a: &(Ref<RiverLine>, i32, i32, f32), b: &(Ref<RiverLine>, i32, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
varied.Sort_by(|a: &(Ref<RiverLine>, i32, i32, f32), b: &(Ref<RiverLine>, i32, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
let mut chosen: Dict<Ref<RiverLine>, List<(i32, i32)>> = DictV::<Ref<RiverLine>, List<(i32, i32)>>::new();
let mut lips: List<(f64, f64)> = ListV::<(f64, f64)>::new();
#[inline]
unsafe fn Pick(lips: &List<(f64, f64)>, confLips: &List<(f64, f64)>, chosen: &Dict<Ref<RiverLine>, List<(i32, i32)>>, joins: &List<(f64, f64)>, hy: &Ref<IslandHydrology>, c: &(Ref<RiverLine>, i32, i32, f32), spacing: f64) -> bool {
let mut l: Ref<RiverLine> = (*c).0.clone();
let mut lx: f64 = (*(*l.X.p()).at((*c).1));
let mut lz: f64 = (*(*l.Z.p()).at((*c).1));
{
let __a11 = lips;
let mut __i11 = 0i32;
'l11: while __i11 < __a11.Count() {
let __x11 = __a11.at(__i11);
__i11 += 1;
let mut f: (f64, f64) = (*__x11);
if (((f.0 - lx) * (f.0 - lx)) + ((f.1 - lz) * (f.1 - lz))) < (spacing * spacing) {
return false;
}
}
}
{
let __a12 = confLips;
let mut __i12 = 0i32;
'l12: while __i12 < __a12.Count() {
let __x12 = __a12.at(__i12);
__i12 += 1;
let mut f: (f64, f64) = (*__x12);
if (((f.0 - lx) * (f.0 - lx)) + ((f.1 - lz) * (f.1 - lz))) < 22500f64 {
return false;
}
}
}
let mut same: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if (*chosen).TryGetValue(&l, (&raw const same).cast_mut()) {
{
let __a13 = &same;
let mut __i13 = 0i32;
'l13: while __i13 < __a13.Count() {
let __x13 = __a13.at(__i13);
__i13 += 1;
let mut p0: i32 = (*__x13).0;
let mut e0: i32 = (*__x13).1;

if ((*c).1 <= (e0 + 2i32)) && (p0 <= ((*c).2 + 2i32)) {
return false;
}
}
}
}
let mut up: i32 = (*c).1;
'l14: while (up > 0i32) && (((*(*l.Along.p()).at((*c).1)) - (*(*l.Along.p()).at(up))) < 60f32) {
up -= 1;
}
if (Wet(hy, lx, lz) || Wet(hy, (*(*l.X.p()).at(up)), (*(*l.Z.p()).at(up)))) || Wet(hy, (*(*l.X.p()).at((*c).2)), (*(*l.Z.p()).at((*c).2))) {
return false;
}
{
let mut k: i32 = (*c).1;
'l15: while k <= (*c).2 {
{
let mut r: f32 = ((*(*l.Width.p()).at(k)) + 30f32);
{
let __a16 = joins;
let mut __i16 = 0i32;
'l16: while __i16 < __a16.Count() {
let __x16 = __a16.at(__i16);
__i16 += 1;
let mut j: (f64, f64) = (*__x16);
if (((j.0 - (*(*l.X.p()).at(k))) * (j.0 - (*(*l.X.p()).at(k)))) + ((j.1 - (*(*l.Z.p()).at(k))) * (j.1 - (*(*l.Z.p()).at(k))))) < ((r * r) as f64) {
return false;
}
}
}
}
k += 1;
}
}
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !((*chosen).TryGetValue(&l, (&raw const lst).cast_mut())) {
(*chosen).set((l.clone()), { let __v17 = ListV::<(i32, i32)>::new(); lst = __v17.clone(); __v17 });
}
lst.Add(((*c).1, (*c).2));
(*lips).Add((lx, lz));
return true;

unreachable!()
}
let mut nGrand: i32 = 0i32;
{
let __a18 = &grand;
let mut __i18 = 0i32;
'l18: while __i18 < __a18.Count() {
let __x18 = __a18.at(__i18);
__i18 += 1;
let mut c: (Ref<RiverLine>, i32, i32, f32) = (*__x18).clone();
if nGrand >= 4i32 {
break 'l18;
}
if Pick(&lips, &confLips, &chosen, &joins, hy, &c, 1500f64) {
nGrand += 1;
}
}
}
{
let __a19 = &varied;
let mut __i19 = 0i32;
'l19: while __i19 < __a19.Count() {
let __x19 = __a19.at(__i19);
__i19 += 1;
let mut c: (Ref<RiverLine>, i32, i32, f32) = (*__x19).clone();
if lips.Count() >= 32i32 {
break 'l19;
}
Pick(&lips, &confLips, &chosen, &joins, hy, &c, 450f64);
}
}
{
let __a20 = &(*(*hy).Rivers.p());
let mut __i20 = 0i32;
'l20: while __i20 < __a20.Count() {
let __x20 = __a20.at(__i20);
__i20 += 1;
let mut line: Ref<RiverLine> = (*__x20).clone();
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(chosen.TryGetValue(&line, (&raw const lst).cast_mut())) {
continue 'l20;
}
lst.Sort_by(|a_: &(i32, i32), b_: &(i32, i32)| -> i32 { let mut a: (i32, i32) = *a_;
let mut b: (i32, i32) = *b_;
b.0.cmp_(&(a.0))
 });
{
let __a21 = &lst;
let mut __i21 = 0i32;
'l21: while __i21 < __a21.Count() {
let __x21 = __a21.at(__i21);
__i21 += 1;
let mut p: i32 = (*__x21).0;
let mut e: i32 = (*__x21).1;

let mut f: Waterfall = IslandHydrology::CutFall(&line, p, e, (((*(*hy).Falls.p()).Count()) as i16), false);
(*(*hy).Falls.p()).Add(f);
let mut size: f32 = m::clampf(((f.Width * 0.9f32) + (Waterfall::get_Height((&raw const f).cast_mut()) * 0.12f32)), 8f32, 26f32);
(*(*hy).Mists.p()).Add(({ let mut __o22 = zero::<MistPoint>(); __o22.X = f.FootX;__o22.Z = f.FootZ;__o22.Y = f.Bottom;__o22.Size = size;__o22 }));
(*(*hy).Mists.p()).Add(({ let mut __o23 = zero::<MistPoint>(); __o23.X = (f.PoolX + ((f.Tx * ((f.PoolR) as f64)) * 0.45f64));__o23.Z = (f.PoolZ + ((f.Tz * ((f.PoolR) as f64)) * 0.45f64));__o23.Y = f.Bottom;__o23.Size = (size * 0.7f32);__o23 }));
}
}
}
}
let mut cands: List<(Ref<RiverLine>, i32, i32, f32)> = ListV::<(Ref<RiverLine>, i32, i32, f32)>::new();
{
let __a24 = &(*(*hy).Rivers.p());
let mut __i24 = 0i32;
'l24: while __i24 < __a24.Count() {
let __x24 = __a24.at(__i24);
__i24 += 1;
let mut line: Ref<RiverLine> = (*__x24).clone();
if (*line.Still.p()) || (RiverLine::get_Count(&*line) < 12i32) {
continue 'l24;
}
let mut total: f32 = (*(*line.Along.p()).at((RiverLine::get_Count(&*line) - 1i32)));
let mut seedL: i64 = ((m::f64_i64(((*(*line.X.p()).at(0i32)).floor())) * 83492791i64) ^ (m::f64_i64(((*(*line.Z.p()).at(0i32)).floor())) * 2654435761i64));
#[inline]
unsafe fn Rnd(seedL: i64, k: i32, salt: i32) -> f32 {
let mut hh: u32 = (((seedL ^ ((k as i64) * 2654435761i64)) ^ ((salt as i64) * 2246822519i64)) as u32);
hh ^= hh >> 16i32;
hh *= 2146121005u32;
hh ^= hh >> 15i32;
hh *= 2221713035u32;
hh ^= hh >> 16i32;
return (((hh & 16777215u32) as f32) / 16777216f32);

unreachable!()
}
#[inline]
unsafe fn FallNear(line: &Ref<RiverLine>, a: i32, b: i32) -> bool {
if ((*(*line).FallId.p()).is_null()) {
return false;
}
{
let mut q: i32 = m::maxi(0i32, (a - 3i32));
'l25: while q <= m::mini((RiverLine::get_Count(&*(*line)) - 1i32), (b + 3i32)) {
if ((*(*(*line).FallId.p()).at(q)) as i32) >= 0i32 {
return true;
}
q += 1;
}
}
return false;

unreachable!()
}
let mut k: i32 = 0i32;
'l26: while k < (RiverLine::get_Count(&*line) - 2i32) {
let mut k30: i32 = k;
'l27: while (k30 < (RiverLine::get_Count(&*line) - 1i32)) && (((*(*line.Along.p()).at(k30)) - (*(*line.Along.p()).at(k))) < 30f32) {
k30 += 1;
}
let mut run30: f32 = ((*(*line.Along.p()).at(k30)) - (*(*line.Along.p()).at(k)));
let mut sl: f32 = (if run30 > 1f32 { (((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(k30))) / run30) } else { 0f32 });
if (((((sl < 0.45f32) || ((*(*line.Width.p()).at(k)) < 3f32)) || ((*(*line.W.p()).at(k)) < 20f32)) || ((*(*line.Along.p()).at(k)) < 60f32)) || ((total - (*(*line.Along.p()).at(k))) < 60f32)) || FallNear(&line, k, k30) {
k += 1;
continue 'l26;
}
let mut u1: f32 = Rnd(seedL, k, 1i32);
let mut u2: f32 = Rnd(seedL, k, 2i32);
let mut target: f32 = m::clampf((sl * (20f32 + ((40f32 * u1) * u1))), 6f32, 45f32);
let mut e: i32 = k;
'l28: while (((e + 1i32) < RiverLine::get_Count(&*line)) && (((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(e))) < target)) && (((*(*line.Along.p()).at((e + 1i32))) - (*(*line.Along.p()).at(k))) <= 90f32) {
e += 1;
}
let mut okc: bool = ((((((((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(e))) >= 3.5f32) && (e > k)) && (!FallNear(&line, k, e))) && ((total - (*(*line.Along.p()).at(e))) > 40f32)) && (!Wet(hy, (*(*line.X.p()).at(k)), (*(*line.Z.p()).at(k))))) && (!Wet(hy, (*(*line.X.p()).at(e)), (*(*line.Z.p()).at(e)))));
if okc {
let mut k0: i32 = k;
'l29: while (k0 > 0i32) && (((*(*line.Along.p()).at(k)) - (*(*line.Along.p()).at(k0))) < 40f32) {
k0 -= 1;
}
let mut ax: f64 = ((*(*line.X.p()).at(k)) - (*(*line.X.p()).at(k0)));
let mut az: f64 = ((*(*line.Z.p()).at(k)) - (*(*line.Z.p()).at(k0)));
let mut bx: f64 = ((*(*line.X.p()).at(e)) - (*(*line.X.p()).at(k)));
let mut bz: f64 = ((*(*line.Z.p()).at(e)) - (*(*line.Z.p()).at(k)));
let mut la: f64 = ((ax * ax) + (az * az)).sqrt();
let mut lb: f64 = ((bx * bx) + (bz * bz)).sqrt();
okc = (((la > 0.001f64) && (lb > 0.001f64)) && ((((ax * bx) + (az * bz)) / (la * lb)) > 0.9f64));
}
{
let mut q: i32 = k;
'l30: while ((q <= (e + 1i32)) && (q < RiverLine::get_Count(&*line))) && okc {
{
let mut rr: f32 = (((*(*line.Width.p()).at(q)) * 0.5f32) + 12f32);
{
let __a31 = &joins;
let mut __i31 = 0i32;
'l31: while __i31 < __a31.Count() {
let __x31 = __a31.at(__i31);
__i31 += 1;
let mut j: (f64, f64) = (*__x31);
if (((j.0 - (*(*line.X.p()).at(q))) * (j.0 - (*(*line.X.p()).at(q)))) + ((j.1 - (*(*line.Z.p()).at(q))) * (j.1 - (*(*line.Z.p()).at(q))))) < ((rr * rr) as f64) {
okc = false;
break 'l31;
}
}
}
}
q += 1;
}
}
if okc {
{
let __a32 = &confLips;
let mut __i32 = 0i32;
'l32: while __i32 < __a32.Count() {
let __x32 = __a32.at(__i32);
__i32 += 1;
let mut c: (f64, f64) = (*__x32);
if (((c.0 - (*(*line.X.p()).at(k))) * (c.0 - (*(*line.X.p()).at(k)))) + ((c.1 - (*(*line.Z.p()).at(k))) * (c.1 - (*(*line.Z.p()).at(k))))) < 900f64 {
okc = false;
break 'l32;
}
}
}
}
if !okc {
k = m::maxi((k + 1i32), e);
continue 'l26;
}
let mut run: f32 = m::maxf(1f32, ((*(*line.Along.p()).at(e)) - (*(*line.Along.p()).at(k))));
let mut stepSl: f32 = m::minf((((*(*line.W.p()).at(k)) - (*(*line.W.p()).at(e))) / run), 1.5f32);
if stepSl < 0.40499997f32 {
k = m::maxi((k + 1i32), e);
continue 'l26;
}
cands.Add((line.clone(), k, e, ((stepSl * stepSl) * (*(*line.Width.p()).at(k)).sqrt())));
let mut gap: f32 = (10f32 + ((50f32 * u2) * u2));
let mut nk: i32 = (e + 1i32);
'l33: while (nk < (RiverLine::get_Count(&*line) - 1i32)) && (((*(*line.Along.p()).at(nk)) - (*(*line.Along.p()).at(e))) < gap) {
nk += 1;
}
k = nk;
}
}
}
cands.Sort_by(|a: &(Ref<RiverLine>, i32, i32, f32), b: &(Ref<RiverLine>, i32, i32, f32)| -> i32 { (*b).3.cmp_(&((*a).3))
 });
let mut byLine: Dict<Ref<RiverLine>, List<(i32, i32)>> = DictV::<Ref<RiverLine>, List<(i32, i32)>>::new();
let mut nCasc: i32 = 0i32;
{
let __a34 = &cands;
let mut __i34 = 0i32;
'l34: while __i34 < __a34.Count() {
let __x34 = __a34.at(__i34);
__i34 += 1;
let mut c: (Ref<RiverLine>, i32, i32, f32) = (*__x34).clone();
if nCasc >= 2500i32 {
break 'l34;
}
let mut lst: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(byLine.TryGetValue(&c.0, (&raw const lst).cast_mut())) {
byLine.set((c.0.clone()), { let __v35 = ListV::<(i32, i32)>::new(); lst = __v35.clone(); __v35 });
}
lst.Add((c.1, c.2));
nCasc += 1;
}
}
{
let __a36 = &(*(*hy).Rivers.p());
let mut __i36 = 0i32;
'l36: while __i36 < __a36.Count() {
let __x36 = __a36.at(__i36);
__i36 += 1;
let mut line: Ref<RiverLine> = (*__x36).clone();
let mut picks: List<(i32, i32)> = zero::<List<(i32, i32)>>();
if !(byLine.TryGetValue(&line, (&raw const picks).cast_mut())) {
continue 'l36;
}
picks.Sort_by(|a_: &(i32, i32), b_: &(i32, i32)| -> i32 { let mut a: (i32, i32) = *a_;
let mut b: (i32, i32) = *b_;
b.0.cmp_(&(a.0))
 });
{
let __a37 = &picks;
let mut __i37 = 0i32;
'l37: while __i37 < __a37.Count() {
let __x37 = __a37.at(__i37);
__i37 += 1;
let mut p: i32 = (*__x37).0;
let mut e: i32 = (*__x37).1;

let mut f: Waterfall = IslandHydrology::CutFall(&line, p, e, (((*(*hy).Falls.p()).Count()) as i16), true);
(*(*hy).Falls.p()).Add(f);
if Waterfall::get_Height((&raw const f).cast_mut()) >= 8f32 {
(*(*hy).Mists.p()).Add(({ let mut __o38 = zero::<MistPoint>(); __o38.X = f.FootX;__o38.Z = f.FootZ;__o38.Y = f.Bottom;__o38.Size = m::clampf(((f.Width * 0.7f32) + (Waterfall::get_Height((&raw const f).cast_mut()) * 0.1f32)), 5f32, 14f32);__o38 }));
}
}
}
}
}
(*(*hy).Cascades.p()) = nCasc;
}
/// Hydrology.cs:2425
pub unsafe fn CutFall(line: &Ref<RiverLine>, p: i32, e: i32, id: i16, cascade: bool) -> Waterfall {
let mut FloorSlope: f32 = 0.012f32;
let mut n: i32 = RiverLine::get_Count(&*(*line));
let mut w0: Arr<f32> = { let __c1 = (*(*line).Orig.p()).clone(); if __c1.is_null() { (*(*line).W.p()).Clone_() } else { __c1 } };
let mut bed: Arr<f32> = { let __c2 = (*(*line).Bed.p()).clone(); if __c2.is_null() { (*(*line).W.p()).Clone_() } else { __c2 } };
let mut ids: Arr<i16> = (*(*line).FallId.p()).clone();
if (ids.is_null()) {
ids = Arr::<i16>::new(n);
(ids.clone()).Fill((-1i16));
}
let mut wTop: f32 = (*(*(*line).W.p()).at(p));
let mut alongP: f32 = (*(*(*line).Along.p()).at(p));
let mut alongE: f32 = (*(*(*line).Along.p()).at(e));
let mut wE: f32 = (*(*(*line).W.p()).at(e));
#[inline]
unsafe fn Interp(p: i32, n: i32, line: &Ref<RiverLine>, a: &Arr<f32>, s_: f32) -> f32 {
let mut k: i32 = p;
'l3: while ((k + 1i32) < n) && ((*(*(*line).Along.p()).at((k + 1i32))) < s_) {
k += 1;
}
if (k + 1i32) >= n {
return (*(*a).at((n - 1i32)));
}
let mut t: f32 = m::clampf(((s_ - (*(*(*line).Along.p()).at(k))) / m::maxf(0.001f32, ((*(*(*line).Along.p()).at((k + 1i32))) - (*(*(*line).Along.p()).at(k))))), 0f32, 1f32);
return ((*(*a).at(k)) + (((*(*a).at((k + 1i32))) - (*(*a).at(k))) * t));

unreachable!()
}
#[inline]
unsafe fn Floor(line: &Ref<RiverLine>, wE: f32, FloorSlope: f32, alongE: f32, p: i32, n: i32, s_: f32) -> f32 {
m::minf(Interp(p, n, line, &((*(*line).W.p()).clone()), s_), (wE + (0.012f32 * (alongE - s_))))
}
let mut a0: i32 = m::maxi(0i32, (p - 2i32));
let mut b0: i32 = m::mini((n - 1i32), (p + 2i32));
let mut tx: f64 = ((*(*(*line).X.p()).at(b0)) - (*(*(*line).X.p()).at(a0)));
let mut tz: f64 = ((*(*(*line).Z.p()).at(b0)) - (*(*(*line).Z.p()).at(a0)));
let mut tl: f64 = m::maxd((1E-06f64), (((tx * tx) + (tz * tz)).sqrt()));
tx /= tl;
tz /= tl;
let mut width: f32 = (*(*(*line).Width.p()).at(p));
let mut v0: f32 = m::clampf((1.4f32 + (width * 0.09f32)), 1.4f32, 4f32);
let mut xLand: f32 = 4f32;
let mut wBot: f32 = wTop;
let mut H: f32 = 2f32;
{
let mut it: i32 = 0i32;
'l4: while it < 3i32 {
wBot = Floor(line, wE, FloorSlope, alongE, p, n, (alongP + xLand));
H = m::maxf(2f32, (wTop - wBot));
xLand = m::minf((v0 * ((2f32 * H) / 9.81f32).sqrt()), ((alongE - alongP) * 0.5f32));
it += 1;
}
}
let mut poolMin: f32 = ((width * 0.8f32) + 4f32);
let mut poolR: f32 = (if cascade { m::clampf((((0.2f32 * H) + (0.65f32 * width)) + 2f32), ((width * 0.6f32) + 2.5f32), m::maxf(18f32, ((width * 0.6f32) + 2.5f32))) } else { m::minf(m::maxf((((0.28f32 * H) + (0.8f32 * width)) + 3f32), poolMin), m::maxf(40f32, poolMin)) });
let mut lipX: f64 = (*(*(*line).X.p()).at(p));
let mut lipZ: f64 = (*(*(*line).Z.p()).at(p));
let mut nc: i32 = m::clampi(m::f32_i32((H / 5f32)), 5i32, 12i32);
let mut cap: i32 = (n + nc);
let mut X: List<f64> = ListV::<f64>::cap(cap);
let mut Z: List<f64> = ListV::<f64>::cap(cap);
let mut W: List<f32> = ListV::<f32>::cap(cap);
let mut Wd: List<f32> = ListV::<f32>::cap(cap);
let mut Fo: List<f32> = ListV::<f32>::cap(cap);
let mut Br: List<f32> = ListV::<f32>::cap(cap);
let mut Bd: List<f32> = ListV::<f32>::cap(cap);
let mut Og: List<f32> = ListV::<f32>::cap(cap);
let mut Id: List<i16> = ListV::<i16>::cap(cap);
#[inline]
unsafe fn Add(X: &List<f64>, Z: &List<f64>, W: &List<f32>, Wd: &List<f32>, Fo: &List<f32>, Br: &List<f32>, Bd: &List<f32>, Og: &List<f32>, Id: &List<i16>, x: f64, z: f64, w: f32, wd: f32, fo: f32, br: f32, bd: f32, og: f32, i: i16) {
(*X).Add(x);
(*Z).Add(z);
(*W).Add(w);
(*Wd).Add(wd);
(*Fo).Add(fo);
(*Br).Add(br);
(*Bd).Add(bd);
(*Og).Add(og);
(*Id).Add(i);
}
{
let mut k: i32 = 0i32;
'l5: while k < p {
{
let mut up: f32 = (alongP - (*(*(*line).Along.p()).at(k)));
let mut fo: f32 = (if up < 30f32 { m::maxf((*(*(*line).Foam.p()).at(k)), (0.45f32 * (1f32 - (up / 30f32)))) } else { (*(*(*line).Foam.p()).at(k)) });
Add(&X, &Z, &W, &Wd, &Fo, &Br, &Bd, &Og, &Id, (*(*(*line).X.p()).at(k)), (*(*(*line).Z.p()).at(k)), (*(*(*line).W.p()).at(k)), (*(*(*line).Width.p()).at(k)), fo, (*(*(*line).Braid.p()).at(k)), (*bed.at(k)), (*w0.at(k)), (*ids.at(k)));
}
k += 1;
}
}
Add(&X, &Z, &W, &Wd, &Fo, &Br, &Bd, &Og, &Id, lipX, lipZ, wTop, width, m::maxf((*(*(*line).Foam.p()).at(p)), 0.5f32), 0f32, wTop, (*w0.at(p)), id);
{
let mut i: i32 = 1i32;
'l6: while i <= nc {
{
let mut u: f32 = ((i as f32) / (nc as f32));
let mut xo: f32 = (xLand * u);
let mut yo: f32 = ((H * u) * u);
Add(&X, &Z, &W, &Wd, &Fo, &Br, &Bd, &Og, &Id, (lipX + (tx * (xo as f64))), (lipZ + (tz * (xo as f64))), (wTop - yo), (width * (1f32 + (0.3f32 * u))), 1f32, 0f32, wBot, Interp(p, n, line, &w0, (alongP + xo)), id);
}
i += 1;
}
}
let mut footS: f32 = (alongP + xLand);
let mut k1: i32 = (p + 1i32);
'l7: while (k1 < n) && ((*(*(*line).Along.p()).at(k1)) <= (footS + 1.5f32)) {
k1 += 1;
}
{
let mut k: i32 = k1;
'l8: while k < n {
{
let mut g: bool = (k <= e);
let mut lvl: f32 = (if g { Floor(line, wE, FloorSlope, alongE, p, n, (*(*(*line).Along.p()).at(k))) } else { (*(*(*line).W.p()).at(k)) });
let mut fo: f32 = m::maxf((*(*(*line).Foam.p()).at(k)), m::maxf(0f32, (1f32 - (((*(*(*line).Along.p()).at(k)) - footS) / (if cascade { (poolR + 5f32) } else { ((poolR * 2f32) + 15f32) })))));
Add(&X, &Z, &W, &Wd, &Fo, &Br, &Bd, &Og, &Id, (*(*(*line).X.p()).at(k)), (*(*(*line).Z.p()).at(k)), lvl, (*(*(*line).Width.p()).at(k)), fo, (if g { 0f32 } else { (*(*(*line).Braid.p()).at(k)) }), (if g { lvl } else { (*bed.at(k)) }), (*w0.at(k)), (if g { id } else { (*ids.at(k)) }));
}
k += 1;
}
}
let mut m_: i32 = X.Count();
put_in(&raw mut (*(*line).X.p()), (*line).is_shared(), X.ToArray());
put_in(&raw mut (*(*line).Z.p()), (*line).is_shared(), Z.ToArray());
put_in(&raw mut (*(*line).W.p()), (*line).is_shared(), W.ToArray());
put_in(&raw mut (*(*line).Width.p()), (*line).is_shared(), Wd.ToArray());
put_in(&raw mut (*(*line).Foam.p()), (*line).is_shared(), Fo.ToArray());
put_in(&raw mut (*(*line).Braid.p()), (*line).is_shared(), Br.ToArray());
put_in(&raw mut (*(*line).Bed.p()), (*line).is_shared(), Bd.ToArray());
put_in(&raw mut (*(*line).Orig.p()), (*line).is_shared(), Og.ToArray());
put_in(&raw mut (*(*line).FallId.p()), (*line).is_shared(), Id.ToArray());
put_in(&raw mut (*(*line).Slope.p()), (*line).is_shared(), Arr::<f32>::new(m_));
put_in(&raw mut (*(*line).Along.p()), (*line).is_shared(), Arr::<f32>::new(m_));
put_in(&raw mut (*(*line).Curv.p()), (*line).is_shared(), Arr::<f32>::new(m_));
IslandHydrology::FinishLine(line);
RiverForm::Forget(line);
return { let mut __o9 = zero::<Waterfall>(); __o9.LipX = lipX;__o9.LipZ = lipZ;__o9.Tx = tx;__o9.Tz = tz;__o9.FootX = (lipX + (tx * (xLand as f64)));__o9.FootZ = (lipZ + (tz * (xLand as f64)));__o9.PoolX = (lipX + (tx * ((xLand as f64) + (0.25f64 * (poolR as f64)))));__o9.PoolZ = (lipZ + (tz * ((xLand as f64) + (0.25f64 * (poolR as f64)))));__o9.Top = wTop;__o9.Bottom = wBot;__o9.Width = width;__o9.PoolR = poolR;__o9.Reach = xLand;__o9.Kind = (if cascade { 2u8 } else { 0u8 });__o9 };

unreachable!()
}
/// Hydrology.cs:2512
pub unsafe fn MakeLine(hy: &Ref<IslandHydrology>, cells: &List<i32>, wl: &Arr<f32>, area: &Arr<f32>, h: &Arr<f32>, spring: bool, stemId: &Arr<i32>, myStem: i32) -> Ref<RiverLine> {
let mut n: i32 = (*(*hy).N.p());
let mut m_: i32 = (*cells).Count();
let mut px: Arr<f64> = Arr::<f64>::new(m_);
let mut pz: Arr<f64> = Arr::<f64>::new(m_);
let mut pw: Arr<f32> = Arr::<f32>::new(m_);
let mut pa: Arr<f32> = Arr::<f32>::new(m_);
{
let mut k: i32 = 0i32;
'l1: while k < m_ {
{
let mut c: i32 = (*(*cells).at(k));
(*px.at(k)) = ((*(*hy).X0.p()) + ((((c % n) as f64) + 0.5f64) * (*(*hy).Cell.p())));
(*pz.at(k)) = ((*(*hy).Z0.p()) + ((((c / n) as f64) + 0.5f64) * (*(*hy).Cell.p())));
(*pw.at(k)) = (*(*wl).at(c));
(*pa.at(k)) = (*(*area).at(c));
}
k += 1;
}
}
{
#[inline]
unsafe fn W_(hy: &Ref<IslandHydrology>, h: &Arr<f32>, c: i32) -> bool {
((((*(*(*hy).Lake.p()).at(c)) as i32) != 0i32) || ((*(*h).at(c)) <= 0f32))
}
let mut fl: i32 = 0i32;
'l2: while (fl < (m_ - 1i32)) && W_(hy, h, (*(*cells).at(fl))) {
fl += 1;
}
let mut ll: i32 = (m_ - 1i32);
'l3: while (ll > 0i32) && W_(hy, h, (*(*cells).at(ll))) {
ll -= 1;
}
{
let mut k: i32 = 0i32;
'l4: while k < fl {
(*pa.at(k)) = (*pa.at(fl));
k += 1;
}
}
{
let mut k: i32 = (ll + 1i32);
'l5: while k < m_ {
(*pa.at(k)) = m::minf(((*pa.at(ll)) * 1.05f32), m::maxf((*pa.at(k)), (*pa.at(ll))));
k += 1;
}
}
{
let mut k: i32 = (ll + 1i32);
'l6: while k < m_ {
if (*(*h).at((*(*cells).at(k)))) <= 0f32 {
(*pw.at(k)) = 0f32;
}
k += 1;
}
}
}
{
let mut pass: i32 = 0i32;
'l7: while pass < 2i32 {
{
let mut mm: i32 = px.Length();
let mut nx: Arr<f64> = Arr::<f64>::new(((2i32 * mm) - 2i32));
let mut nz: Arr<f64> = Arr::<f64>::new(((2i32 * mm) - 2i32));
let mut nw: Arr<f32> = Arr::<f32>::new(((2i32 * mm) - 2i32));
let mut na: Arr<f32> = Arr::<f32>::new(((2i32 * mm) - 2i32));
let mut o: i32 = 0i32;
(*nx.at(o)) = (*px.at(0i32));
(*nz.at(o)) = (*pz.at(0i32));
(*nw.at(o)) = (*pw.at(0i32));
(*na.at(o)) = (*pa.at(0i32));
o += 1;
{
let mut k: i32 = 0i32;
'l8: while k < (mm - 1i32) {
if k > 0i32 {
(*nx.at(o)) = (((*px.at(k)) * 0.75f64) + ((*px.at((k + 1i32))) * 0.25f64));
(*nz.at(o)) = (((*pz.at(k)) * 0.75f64) + ((*pz.at((k + 1i32))) * 0.25f64));
(*nw.at(o)) = (((*pw.at(k)) * 0.75f32) + ((*pw.at((k + 1i32))) * 0.25f32));
(*na.at(o)) = (((*pa.at(k)) * 0.75f32) + ((*pa.at((k + 1i32))) * 0.25f32));
o += 1;
}
if k < (mm - 2i32) {
(*nx.at(o)) = (((*px.at(k)) * 0.25f64) + ((*px.at((k + 1i32))) * 0.75f64));
(*nz.at(o)) = (((*pz.at(k)) * 0.25f64) + ((*pz.at((k + 1i32))) * 0.75f64));
(*nw.at(o)) = (((*pw.at(k)) * 0.25f32) + ((*pw.at((k + 1i32))) * 0.75f32));
(*na.at(o)) = (((*pa.at(k)) * 0.25f32) + ((*pa.at((k + 1i32))) * 0.75f32));
o += 1;
}
k += 1;
}
}
(*nx.at(o)) = (*px.at((mm - 1i32)));
(*nz.at(o)) = (*pz.at((mm - 1i32)));
(*nw.at(o)) = (*pw.at((mm - 1i32)));
(*na.at(o)) = (*pa.at((mm - 1i32)));
o += 1;
array_resize((&raw const nx).cast_mut(), o);
array_resize((&raw const nz).cast_mut(), o);
array_resize((&raw const nw).cast_mut(), o);
array_resize((&raw const na).cast_mut(), o);
px = nx.clone();
pz = nz.clone();
pw = nw.clone();
pa = na.clone();
}
pass += 1;
}
}
let mut len: Arr<f64> = Arr::<f64>::new(px.Length());
{
let mut k: i32 = 1i32;
'l9: while k < px.Length() {
(*len.at(k)) = ((*len.at((k - 1i32))) + ((((*px.at(k)) - (*px.at((k - 1i32)))) * ((*px.at(k)) - (*px.at((k - 1i32))))) + (((*pz.at(k)) - (*pz.at((k - 1i32)))) * ((*pz.at(k)) - (*pz.at((k - 1i32)))))).sqrt());
k += 1;
}
}
let mut total: f64 = (*len.last(1i32));
let mut ds: f64 = m::clampd(((*(*hy).Cell.p()) * 0.25f64), 6f64, 16f64);
let mut cnt: i32 = m::maxi(2i32, (m::f64_i32(((total / ds).ceil())) + 1i32));
let mut rx: Arr<f64> = Arr::<f64>::new(cnt);
let mut rz: Arr<f64> = Arr::<f64>::new(cnt);
let mut rw: Arr<f32> = Arr::<f32>::new(cnt);
let mut ra: Arr<f32> = Arr::<f32>::new(cnt);
let mut rs: Arr<f32> = Arr::<f32>::new(cnt);
let mut seg: i32 = 0i32;
{
let mut k: i32 = 0i32;
'l10: while k < cnt {
{
let mut t: f64 = ((total * (k as f64)) / ((cnt - 1i32) as f64));
'l11: while (seg < (px.Length() - 2i32)) && ((*len.at((seg + 1i32))) < t) {
seg += 1;
}
let mut l0: f64 = (*len.at(seg));
let mut l1: f64 = (*len.at((seg + 1i32)));
let mut f: f64 = (if l1 > l0 { m::clampd(((t - l0) / (l1 - l0)), 0f64, 1f64) } else { 0f64 });
(*rx.at(k)) = ((*px.at(seg)) + (((*px.at((seg + 1i32))) - (*px.at(seg))) * f));
(*rz.at(k)) = ((*pz.at(seg)) + (((*pz.at((seg + 1i32))) - (*pz.at(seg))) * f));
(*rw.at(k)) = ((*pw.at(seg)) + (((*pw.at((seg + 1i32))) - (*pw.at(seg))) * (f as f32)));
(*ra.at(k)) = ((*pa.at(seg)) + (((*pa.at((seg + 1i32))) - (*pa.at(seg))) * (f as f32)));
(*rs.at(k)) = (t as f32);
}
k += 1;
}
}
let mut seed: u32 = (((m::f64_i64(((*rx.at(0i32)).floor())) * 73856093i64) ^ (m::f64_i64(((*rz.at(0i32)).floor())) * 19349663i64)) as u32);
#[inline]
unsafe fn Rand(seed: u32, k: u32) -> f32 {
let mut v: u32 = (seed + (k * 2654435769u32));
v ^= v >> 16i32;
v *= 2146121005u32;
v ^= v >> 15i32;
v *= 2221713035u32;
v ^= v >> 16i32;
return (((v & 16777215u32) as f32) / 16777216f32);

unreachable!()
}
let mut totalA: f32 = (total as f32);
let mut ph4: f32 = (Rand(seed, 4u32) * 6.2831855f32);
let mut toSea: bool = ((*(*h).at((*(*cells).at((m_ - 1i32))))) <= 0f32);
let mut endsInWater: bool = (toSea || (((*(*(*hy).Lake.p()).at((*(*cells).at((m_ - 1i32))))) as i32) != 0i32));
let mut slA: Arr<f32> = Arr::<f32>::new(cnt);
let mut wA: Arr<f32> = Arr::<f32>::new(cnt);
let mut brA: Arr<f32> = Arr::<f32>::new(cnt);
let mut psiA: Arr<f32> = Arr::<f32>::new(cnt);
{
let mut k: i32 = 0i32;
'l12: while k < cnt {
{
let mut a: i32 = m::maxi(0i32, (k - 4i32));
let mut b: i32 = m::mini((cnt - 1i32), (k + 4i32));
let mut sl: f32 = m::maxf(0f32, (((*rw.at(a)) - (*rw.at(b))) / m::maxf(1f32, ((*rs.at(b)) - (*rs.at(a))))));
(*slA.at(k)) = sl;
let mut slopeF: f32 = (1.4f32 - (0.85f32 * IslandHydrology::SmoothStep(0.01f32, 0.2f32, sl)));
let mut w: f32 = ((IslandHydrology::RiverWidth((*ra.at(k))) * slopeF) * ((1f32 + (0.3f32 * IslandHydrology::Vn1((((*rs.at(k)) / 85f32) + (ph4 * 10f32))))) + (0.12f32 * IslandHydrology::Vn1((((*rs.at(k)) / 23f32) + (ph4 * 31f32))))));
if toSea {
let mut f: f32 = (((1f32 - IslandHydrology::SmoothStep(0f32, (250f32 + (10f32 * w)), (totalA - (*rs.at(k))))) * (1f32 - IslandHydrology::SmoothStep(0.03f32, 0.12f32, sl))) * (1f32 - IslandHydrology::SmoothStep(2f32, 6f32, (*rw.at(k)))));
w += (m::maxf((w * 2.6f32), (w + 14f32)) - w) * f;
}
if spring {
w *= 0.12f32 + (0.88f32 * IslandHydrology::SmoothStep(0f32, (350f32 + (w * 8f32)), (*rs.at(k))));
}
(*brA.at(k)) = 0f32;
(*wA.at(k)) = m::maxf(w, 0.6f32);
let mut a3: i32 = m::maxi(0i32, (k - 3i32));
let mut b3: i32 = m::mini((cnt - 1i32), (k + 3i32));
(*psiA.at(k)) = m::atan2f((((*rz.at(b3)) - (*rz.at(a3))) as f32), (((*rx.at(b3)) - (*rx.at(a3))) as f32));
}
k += 1;
}
}
let mut roomP: Arr<f32> = Arr::<f32>::new(cnt);
let mut roomN: Arr<f32> = Arr::<f32>::new(cnt);
{
let mut k: i32 = 0i32;
'l13: while k < cnt {
{
let mut tol: f32 = (2f32 + (0.12f32 * (*wA.at(k))));
let mut tolLow: f32 = (1f32 + (0.1f32 * (*wA.at(k))));
let mut nx: f64 = (-m::sin(((*psiA.at(k)) as f64)));
let mut nz: f64 = m::cos(((*psiA.at(k)) as f64));
{
let mut side: i32 = 0i32;
'l14: while side < 2i32 {
{
let mut sg: f64 = (if side == 0i32 { 1f64 } else { (-1f64) });
let mut room: f32 = 0f32;
{
let mut d: f32 = 4f32;
'l15: while d <= 260f32 {
{
let mut x: f64 = ((*rx.at(k)) + ((nx * sg) * (d as f64)));
let mut z: f64 = ((*rz.at(k)) + ((nz * sg) * (d as f64)));
let mut ci: i32 = m::f64_i32(((x - (*(*hy).X0.p())) / (*(*hy).Cell.p())));
let mut cj: i32 = m::f64_i32(((z - (*(*hy).Z0.p())) / (*(*hy).Cell.p())));
if (((ci < 0i32) || (cj < 0i32)) || (ci >= n)) || (cj >= n) {
break 'l15;
}
let mut cc: i32 = ((cj * n) + ci);
if ((*(*stemId).at(cc)) >= 0i32) && ((*(*stemId).at(cc)) != myStem) {
room = m::minf(room, (d * 0.45f32));
break 'l15;
}
if (((*(*(*hy).Lake.p()).at(cc)) as i32) != 0i32) || ((*(*h).at(cc)) <= 0f32) {
break 'l15;
}
let mut g: f32 = zero::<f32>();
if ((!IslandHydrology::GridHeight(&*(*hy), x, z, (&raw const g).cast_mut())) || (g > ((*rw.at(k)) + tol))) || (g < ((*rw.at(k)) - tolLow)) {
break 'l15;
}
room = d;
}
d += (if d < 40f32 { 4f32 } else { 8f32 });
}
}
if side == 0i32 {
(*roomP.at(k)) = room;
} else {
(*roomN.at(k)) = room;
}
}
side += 1;
}
}
}
k += 1;
}
}
{
let mut sp: Arr<f32> = roomP.Clone_();
let mut sn: Arr<f32> = roomN.Clone_();
{
let mut k: i32 = 0i32;
'l16: while k < cnt {
{
let mut a1: f32 = 0f32;
let mut a2: f32 = 0f32;
let mut c: i32 = 0i32;
{
let mut q: i32 = m::maxi(0i32, (k - 3i32));
'l17: while q <= m::mini((cnt - 1i32), (k + 3i32)) {
a1 += (*sp.at(q));
a2 += (*sn.at(q));
c += 1;
q += 1;
}
}
(*roomP.at(k)) = m::minf((((*sp.at(k)) * 1.5f32) + 4f32), (a1 / (c as f32)));
(*roomN.at(k)) = m::minf((((*sn.at(k)) * 1.5f32) + 4f32), (a2 / (c as f32)));
}
k += 1;
}
}
}
let mut outX: List<f64> = ListV::<f64>::cap((cnt * 2i32));
let mut outZ: List<f64> = ListV::<f64>::cap((cnt * 2i32));
let mut outA: List<f32> = ListV::<f32>::cap((cnt * 2i32));
outX.Add((*rx.at(0i32)));
outZ.Add((*rz.at(0i32)));
outA.Add(0f32);
let mut cx: f64 = (*rx.at(0i32));
let mut cz: f64 = (*rz.at(0i32));
let mut ex: f64 = (*rx.at((cnt - 1i32)));
let mut ez: f64 = (*rz.at((cnt - 1i32)));
let mut ai: f32 = 0f32;
let mut sinceOut: f32 = 0f32;
let mut x1: f32 = 0f32;
let mut v1: f32 = 0f32;
let mut ms1: f32 = 0.12f32;
let mut f1: f32 = (Rand(seed, 1u32) * 50f32);
let mut x2: f32 = 0f32;
let mut v2: f32 = 0f32;
let mut ms2: f32 = 0.12f32;
let mut f2: f32 = (Rand(seed, 2u32) * 50f32);
let mut sd1: f32 = (Rand(seed, 5u32) * 100f32);
let mut sd2: f32 = (Rand(seed, 6u32) * 100f32);
let mut sd3: f32 = (Rand(seed, 7u32) * 100f32);
let mut sd4: f32 = (Rand(seed, 3u32) * 100f32);
let mut step: f32 = 2.5f32;
let mut guard: i32 = (m::f64_i32(((total * 4f64) / 2.5f64)) + 2000i32);
{
let mut it: i32 = 0i32;
'l18: while it < guard {
{
let mut ia: i32 = m::mini(m::f32_i32(ai), (cnt - 2i32));
let mut fa: f32 = m::clampf((ai - (ia as f32)), 0f32, 1f32);
let mut qx: f64 = ((*rx.at(ia)) + (((*rx.at((ia + 1i32))) - (*rx.at(ia))) * (fa as f64)));
let mut qz: f64 = ((*rz.at(ia)) + (((*rz.at((ia + 1i32))) - (*rz.at(ia))) * (fa as f64)));
let mut psi: f32 = IslandHydrology::LerpAngle((*psiA.at(ia)), (*psiA.at((ia + 1i32))), fa);
let mut cs: f32 = m::cosf(psi);
let mut sn: f32 = m::sinf(psi);
let mut y: f32 = ((((-(cx - qx)) * (sn as f64)) + ((cz - qz) * (cs as f64))) as f32);
let mut aDist: f32 = ((*rs.at(ia)) + (((*rs.at((ia + 1i32))) - (*rs.at(ia))) * fa));
let mut rem: f32 = (totalA - aDist);
let mut width: f32 = ((*wA.at(ia)) + (((*wA.at((ia + 1i32))) - (*wA.at(ia))) * fa));
let mut sl: f32 = ((*slA.at(ia)) + (((*slA.at((ia + 1i32))) - (*slA.at(ia))) * fa));
let mut br: f32 = ((*brA.at(ia)) + (((*brA.at((ia + 1i32))) - (*brA.at(ia))) * fa));
let mut rp: f32 = m::maxf(0f32, ((((*roomP.at(ia)) + (((*roomP.at((ia + 1i32))) - (*roomP.at(ia))) * fa)) - (width * 0.5f32)) - 2f32));
let mut rn: f32 = m::maxf(0f32, ((((*roomN.at(ia)) + (((*roomN.at((ia + 1i32))) - (*roomN.at(ia))) * fa)) - (width * 0.5f32)) - 2f32));
let mut H: f32 = ((rp + rn) * 0.5f32);
let mut yc: f32 = ((rp - rn) * 0.5f32);
let mut aMin: f32 = (3f32 + (0.5f32 * width));
if H < aMin {
H = aMin;
yc = 0f32;
}
let mut lam1: f32 = (m::maxf((11f32 * width), (45f32 + (160f32 * m::minf(sl, 0.25f32)))) * (1f32 + (0.2f32 * IslandHydrology::Vn1(((f1 * 0.37f32) + sd1)))));
let mut om1: f32 = ((((0.32f32 + (0.28f32 * (1f32 - IslandHydrology::SmoothStep(0.03f32, 0.2f32, sl)))) + (0.65f32 * (1f32 - IslandHydrology::SmoothStep(0.003f32, 0.035f32, sl)))) * m::clampf((0.65f32 + (0.5f32 * IslandHydrology::Vn1(((f1 * 0.29f32) + sd2)))), 0.3f32, 1.15f32)) * (1f32 - (0.85f32 * br)));
om1 *= m::clampf((H / m::maxf((((om1 * lam1) / 6.2831855f32) * 0.85f32), 0.1f32)), 0.15f32, 1f32);
let mut lam2: f32 = (m::maxf((lam1 * 4.5f32), 250f32) * (1f32 + (0.3f32 * IslandHydrology::Vn1(((f2 * 0.31f32) + sd3)))));
let mut om2: f32 = (0.2f32 * (1f32 - (0.85f32 * br)));
om2 *= m::clampf((H / m::maxf((((om2 * lam2) / 6.2831855f32) * 0.9f32), 0.1f32)), 0f32, 1f32);
{
let mut k1: f32 = (6.2831855f32 / lam1);
let mut h1: f32 = (0.36f32 + (0.26f32 * IslandHydrology::SmoothStep(0.02f32, 0.15f32, sl)));
f1 += 2.5f32 / (lam1 * 0.3f32);
let mut push: f32 = (IslandHydrology::Vn1((f1 + sd4)) + (0.5f32 * IslandHydrology::Vn1(((f1 * 2.13f32) + sd2))));
v1 += (((k1 * k1) * (push - x1)) - (((2f32 * h1) * k1) * v1)) * 2.5f32;
x1 += v1 * 2.5f32;
ms1 += ((x1 * x1) - ms1) * m::minf(1f32, (2.5f32 / (5f32 * lam1)));
let mut k2: f32 = (6.2831855f32 / lam2);
f2 += 2.5f32 / (lam2 * 0.3f32);
let mut push2: f32 = (IslandHydrology::Vn1((f2 + sd3)) + (0.5f32 * IslandHydrology::Vn1(((f2 * 2.07f32) + sd1))));
v2 += (((k2 * k2) * (push2 - x2)) - ((1.1f32 * k2) * v2)) * 2.5f32;
x2 += v2 * 2.5f32;
ms2 += ((x2 * x2) - ms2) * m::minf(1f32, (2.5f32 / (4f32 * lam2)));
}
let mut Lf: f32 = m::clampf((0.7f32 * lam1), 50f32, 250f32);
let mut fade: f32 = (IslandHydrology::SmoothStep(0f32, (if spring { Lf } else { (Lf * 0.35f32) }), aDist) * IslandHydrology::SmoothStep(0f32, Lf, rem));
let mut th: f32 = (((((om1 * 0.75f32) * x1) / (ms1 + 0.0001f32).sqrt()) + (((om2 * 0.75f32) * x2) / (ms2 + 0.0001f32).sqrt())) * fade);
let mut yt: f32 = (yc * fade);
let mut u: f32 = ((y - yt) / m::maxf(H, 1.5f32));
let mut wall: f32 = m::maxf(0f32, (m::absf(u) - 0.7f32));
th -= ((0.75f32 * (y - yt)) / lam1) + ((((m::signf(u) as f32) * wall) * wall) * 6f32);
let mut heading: f32 = (psi + m::clampf(th, (-1.45f32), 1.45f32));
if rem < Lf {
heading = IslandHydrology::LerpAngle(heading, m::atan2f(((ez - cz) as f32), ((ex - cx) as f32)), (1f32 - IslandHydrology::SmoothStep(0f32, Lf, rem)));
}
cx += (2.5f32 * m::cosf(heading)) as f64;
cz += (2.5f32 * m::sinf(heading)) as f64;
sinceOut += 2.5f32;
let mut bestD: f32 = f32::MAX;
let mut bestA: f32 = ai;
{
let mut k: i32 = m::maxi(0i32, (ia - 1i32));
'l19: while k <= m::mini((cnt - 2i32), (ia + 8i32)) {
{
let mut vx: f64 = ((*rx.at((k + 1i32))) - (*rx.at(k)));
let mut vz: f64 = ((*rz.at((k + 1i32))) - (*rz.at(k)));
let mut vl: f64 = m::maxd((1E-09f64), ((vx * vx) + (vz * vz)));
let mut t: f64 = m::clampd(((((cx - (*rx.at(k))) * vx) + ((cz - (*rz.at(k))) * vz)) / vl), 0f64, 1f64);
let mut dx: f64 = (cx - ((*rx.at(k)) + (vx * t)));
let mut dz: f64 = (cz - ((*rz.at(k)) + (vz * t)));
let mut d2: f32 = (((dx * dx) + (dz * dz)) as f32);
if d2 < bestD {
bestD = d2;
bestA = ((k as f32) + (t as f32));
}
}
k += 1;
}
}
if bestA > ai {
ai = bestA;
}
let mut de: f64 = (((ex - cx) * (ex - cx)) + ((ez - cz) * (ez - cz)));
if (ai >= ((cnt as f32) - 1.001f32)) || (de < 9.375f64) {
break 'l18;
}
let mut dsOut: f32 = m::clampf(((lam1 * 0.35f32) / (1f32 + ((6f32 * om1) * fade))), 4f32, 16f32);
if sinceOut >= dsOut {
outX.Add(cx);
outZ.Add(cz);
outA.Add(ai);
sinceOut = 0f32;
}
}
it += 1;
}
}
{
let mut lo: i32 = (outX.Count() - 1i32);
let mut dl: f64 = ((((*outX.at(lo)) - ex) * ((*outX.at(lo)) - ex)) + (((*outZ.at(lo)) - ez) * ((*outZ.at(lo)) - ez)));
if (lo > 0i32) && (dl < 4f64) {
outX.RemoveAt(lo);
outZ.RemoveAt(lo);
outA.RemoveAt(lo);
}
outX.Add(ex);
outZ.Add(ez);
outA.Add(((cnt - 1i32) as f32));
}
{
let mut i: i32 = 0i32;
'l20: while (i + 3i32) < outX.Count() {
{
{
let mut j: i32 = m::mini((outX.Count() - 2i32), (i + 80i32));
'l21: while j >= (i + 2i32) {
'c21: {
let mut ux: f64 = ((*outX.at((i + 1i32))) - (*outX.at(i)));
let mut uz: f64 = ((*outZ.at((i + 1i32))) - (*outZ.at(i)));
let mut vx: f64 = ((*outX.at((j + 1i32))) - (*outX.at(j)));
let mut vz: f64 = ((*outZ.at((j + 1i32))) - (*outZ.at(j)));
let mut den: f64 = ((ux * vz) - (uz * vx));
if m::absd(den) < 1E-09f64 {
break 'c21;
}
let mut wx: f64 = ((*outX.at(j)) - (*outX.at(i)));
let mut wz: f64 = ((*outZ.at(j)) - (*outZ.at(i)));
let mut at: f64 = (((wx * vz) - (wz * vx)) / den);
let mut on: f64 = (((wx * uz) - (wz * ux)) / den);
if (((at < 0f64) || (at > 1f64)) || (on < 0f64)) || (on > 1f64) {
break 'c21;
}
(*outX.at((i + 1i32))) = ((*outX.at(i)) + (ux * at));
(*outZ.at((i + 1i32))) = ((*outZ.at(i)) + (uz * at));
(*outA.at((i + 1i32))) = ((*outA.at(i)) + (((*outA.at((j + 1i32))) - (*outA.at(i))) * 0.5f32));
if j > (i + 1i32) {
outX.RemoveRange((i + 2i32), ((j - i) - 1i32));
outZ.RemoveRange((i + 2i32), ((j - i) - 1i32));
outA.RemoveRange((i + 2i32), ((j - i) - 1i32));
}
break 'l21;
}
j -= 1;
}
}
}
i += 1;
}
}
let mut cnt2: i32 = outX.Count();
let mut line: Ref<RiverLine> = { let mut __o22 = RiverLine::make(); (*__o22.X.p()) = outX.ToArray();(*__o22.Z.p()) = outZ.ToArray();(*__o22.W.p()) = Arr::<f32>::new(cnt2);(*__o22.Width.p()) = Arr::<f32>::new(cnt2);(*__o22.Slope.p()) = Arr::<f32>::new(cnt2);(*__o22.Foam.p()) = Arr::<f32>::new(cnt2);(*__o22.Along.p()) = Arr::<f32>::new(cnt2);(*__o22.Braid.p()) = Arr::<f32>::new(cnt2);(*__o22.Curv.p()) = Arr::<f32>::new(cnt2);(*__o22.ToSea.p()) = toSea;__o22 };
#[inline]
unsafe fn Ax(cnt: i32, arr: &Arr<f32>, a: f32) -> f32 {
let mut i: i32 = m::mini(m::f32_i32(a), (cnt - 2i32));
let mut f: f32 = m::clampf((a - (i as f32)), 0f32, 1f32);
return ((*(*arr).at(i)) + (((*(*arr).at((i + 1i32))) - (*(*arr).at(i))) * f));

unreachable!()
}
{
let mut k: i32 = 0i32;
'l23: while k < cnt2 {
{
{ let __a24 = (*line.W.p()).clone(); let __a24i = k; let __a24v = Ax(cnt, &rw, (*outA.at(k))); *__a24.at(__a24i) = __a24v; }
{ let __a25 = (*line.Width.p()).clone(); let __a25i = k; let __a25v = Ax(cnt, &wA, (*outA.at(k))); *__a25.at(__a25i) = __a25v; }
{ let __a26 = (*line.Braid.p()).clone(); let __a26i = k; let __a26v = Ax(cnt, &brA, (*outA.at(k))); *__a26.at(__a26i) = __a26v; }
if k > 0i32 {
let mut dx: f64 = ((*(*line.X.p()).at(k)) - (*(*line.X.p()).at((k - 1i32))));
let mut dz: f64 = ((*(*line.Z.p()).at(k)) - (*(*line.Z.p()).at((k - 1i32))));
(*(*line.Along.p()).at(k)) = ((*(*line.Along.p()).at((k - 1i32))) + ((((dx * dx) + (dz * dz)).sqrt()) as f32));
}
}
k += 1;
}
}
{
let mut k: i32 = 0i32;
'l27: while k < cnt2 {
{
let mut a: i32 = k;
let mut b: i32 = k;
'l28: while (a > 0i32) && (((*(*line.Along.p()).at(k)) - (*(*line.Along.p()).at(a))) < 12f32) {
a -= 1;
}
'l29: while (b < (cnt2 - 1i32)) && (((*(*line.Along.p()).at(b)) - (*(*line.Along.p()).at(k))) < 12f32) {
b += 1;
}
let mut run: f32 = m::maxf(1f32, ((*(*line.Along.p()).at(b)) - (*(*line.Along.p()).at(a))));
(*(*line.Slope.p()).at(k)) = m::maxf(0f32, (((*(*line.W.p()).at(a)) - (*(*line.W.p()).at(b))) / run));
(*(*line.Foam.p()).at(k)) = m::clampf((((*(*line.Slope.p()).at(k)) - 0.1f32) * 2f32), 0f32, 0.5f32);
}
k += 1;
}
}
return line;

unreachable!()
}
/// Hydrology.cs:2787
#[inline]
pub unsafe fn LerpAngle(a: f32, b: f32, t: f32) -> f32 {
let mut d: f32 = (b - a);
'l1: while d > 3.1415927f32 {
d -= 6.2831855f32;
}
'l2: while d < (-3.1415927f32) {
d += 6.2831855f32;
}
return (a + (d * t));

unreachable!()
}
/// Hydrology.cs:2795
pub unsafe fn ComputeCurvature(r: &Ref<RiverLine>) {
let mut cnt: i32 = RiverLine::get_Count(&*(*r));
if (*(*r).Still.p()) {
put_in(&raw mut (*(*r).Curv.p()), (*r).is_shared(), Arr::<f32>::new(cnt));
return;
}
let mut raw: Arr<f32> = Arr::<f32>::new(cnt);
{
let mut k: i32 = 2i32;
'l1: while k < (cnt - 2i32) {
{
let mut ax: f64 = ((*(*(*r).X.p()).at(k)) - (*(*(*r).X.p()).at((k - 2i32))));
let mut az: f64 = ((*(*(*r).Z.p()).at(k)) - (*(*(*r).Z.p()).at((k - 2i32))));
let mut bx: f64 = ((*(*(*r).X.p()).at((k + 2i32))) - (*(*(*r).X.p()).at(k)));
let mut bz: f64 = ((*(*(*r).Z.p()).at((k + 2i32))) - (*(*(*r).Z.p()).at(k)));
let mut cross: f64 = ((ax * bz) - (az * bx));
let mut dot: f64 = ((ax * bx) + (az * bz));
let mut ds: f32 = m::maxf(1f32, (((*(*(*r).Along.p()).at((k + 2i32))) - (*(*(*r).Along.p()).at((k - 2i32)))) * 0.5f32));
(*raw.at(k)) = ((m::atan2(cross, dot) as f32) / ds);
}
k += 1;
}
}
if (*(*r).Curv.p()).is_null() { put_in(&raw mut (*(*r).Curv.p()), (*r).is_shared(), Arr::<f32>::new(cnt)); }
{
let mut k: i32 = 0i32;
'l2: while k < cnt {
{
let mut s_: f32 = 0f32;
let mut c: i32 = 0i32;
{
let mut q: i32 = m::maxi(0i32, (k - 3i32));
'l3: while q <= m::mini((cnt - 1i32), (k + 3i32)) {
s_ += (*raw.at(q));
c += 1;
q += 1;
}
}
(*(*(*r).Curv.p()).at(k)) = ((s_ / (c as f32)) * IslandHydrology::SmoothStep(4f32, 12f32, (m::mini(k, ((cnt - 1i32) - k)) as f32)));
}
k += 1;
}
}
}
/// Hydrology.cs:2817
#[inline]
pub unsafe fn NewLine(cnt: i32) -> Ref<RiverLine> {
{ let mut __o1 = RiverLine::make(); (*__o1.X.p()) = Arr::<f64>::new(cnt);(*__o1.Z.p()) = Arr::<f64>::new(cnt);(*__o1.W.p()) = Arr::<f32>::new(cnt);(*__o1.Width.p()) = Arr::<f32>::new(cnt);(*__o1.Slope.p()) = Arr::<f32>::new(cnt);(*__o1.Foam.p()) = Arr::<f32>::new(cnt);(*__o1.Along.p()) = Arr::<f32>::new(cnt);(*__o1.Braid.p()) = Arr::<f32>::new(cnt);(*__o1.Curv.p()) = Arr::<f32>::new(cnt);__o1 }
}
/// Hydrology.cs:2823
#[inline]
pub unsafe fn FinishLine(l: &Ref<RiverLine>) {
{
let mut k: i32 = 1i32;
'l1: while k < RiverLine::get_Count(&*(*l)) {
{
let mut dx: f64 = ((*(*(*l).X.p()).at(k)) - (*(*(*l).X.p()).at((k - 1i32))));
let mut dz: f64 = ((*(*(*l).Z.p()).at(k)) - (*(*(*l).Z.p()).at((k - 1i32))));
(*(*(*l).Along.p()).at(k)) = ((*(*(*l).Along.p()).at((k - 1i32))) + ((((dx * dx) + (dz * dz)).sqrt()) as f32));
}
k += 1;
}
}
{
let mut k: i32 = 0i32;
'l2: while k < RiverLine::get_Count(&*(*l)) {
{
let mut a: i32 = m::maxi(0i32, (k - 2i32));
let mut b: i32 = m::mini((RiverLine::get_Count(&*(*l)) - 1i32), (k + 2i32));
(*(*(*l).Slope.p()).at(k)) = m::maxf(0f32, (((*(*(*l).W.p()).at(a)) - (*(*(*l).W.p()).at(b))) / m::maxf(1f32, ((*(*(*l).Along.p()).at(b)) - (*(*(*l).Along.p()).at(a))))));
}
k += 1;
}
}
}
/// Hydrology.cs:2850
pub unsafe fn AddOldArms(hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>) -> i32 {
let mut most: i32 = 3i32;
let mut apart: f64 = 2000f64;
let mut flowing: List<(Ref<RiverLine>, f64, f64, f64, f64)> = ListV::<(Ref<RiverLine>, f64, f64, f64, f64)>::new();
{
let __a1 = &(*(*hy).Rivers.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut o: Ref<RiverLine> = (*__x1).clone();
let mut a0: f64 = f64::MAX;
let mut b0: f64 = f64::MAX;
let mut a1: f64 = f64::MIN;
let mut b1: f64 = f64::MIN;
{
let mut j: i32 = 0i32;
'l2: while j < RiverLine::get_Count(&*o) {
a0 = m::mind(a0, (*(*o.X.p()).at(j)));
a1 = m::maxd(a1, (*(*o.X.p()).at(j)));
b0 = m::mind(b0, (*(*o.Z.p()).at(j)));
b1 = m::maxd(b1, (*(*o.Z.p()).at(j)));
j += 1;
}
}
flowing.Add((o.clone(), a0, b0, a1, b1));
}
}
let mut found: List<(f32, Ref<RiverLine>)> = ListV::<(f32, Ref<RiverLine>)>::new();
{
let __a3 = &(*(*hy).Rivers.p());
let mut __i3 = 0i32;
'l3: while __i3 < __a3.Count() {
let __x3 = __a3.at(__i3);
__i3 += 1;
let mut r: Ref<RiverLine> = (*__x3).clone();
{
let mut k: i32 = 6i32;
'l4: while k < (RiverLine::get_Count(&*r) - 6i32) {
'c4: {
let mut kap: f32 = m::absf((*(*r.Curv.p()).at(k)));
let mut w: f32 = (*(*r.Width.p()).at(k));
if ((((((*(*r.Slope.p()).at(k)) > 0.012f32) || ((*(*r.W.p()).at(k)) < 2f32)) || ((*(*r.W.p()).at(k)) > 200f32)) || (w < 7f32)) || (w > 45f32)) || ((*(*r.Braid.p()).at(k)) > 0.1f32) {
break 'c4;
}
if (((kap * w) < 0.03f32) || (kap < m::absf((*(*r.Curv.p()).at((k - 1i32)))))) || (kap < m::absf((*(*r.Curv.p()).at((k + 1i32))))) {
break 'c4;
}
let mut sea: f32 = IslandHydrology::SeaWithin(hy, (*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k)), 1300f64);
if sea < 500f32 {
break 'c4;
}
let mut level: f32 = zero::<f32>();
let mut arm: Ref<RiverLine> = IslandHydrology::OldArm(hy, field, &flowing, &r, k, (&raw const level).cast_mut());
if !(arm.is_null()) {
found.Add(((level * (0.3f32 + (0.7f32 * IslandHydrology::SmoothStep(500f32, 1200f32, sea)))), arm.clone()));
}
}
k += 1;
}
}
}
}
found.Sort_by(|a: &(f32, Ref<RiverLine>), b: &(f32, Ref<RiverLine>)| -> i32 { (if (*a).0 != (*b).0 { (*b).0.cmp_(&((*a).0)) } else { (*(*(*a).1.X.p()).at(0i32)).cmp_(&(*(*(*b).1.X.p()).at(0i32))) })
 });
let mut placed: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a5 = &found;
let mut __i5 = 0i32;
'l5: while __i5 < __a5.Count() {
let __x5 = __a5.at(__i5);
__i5 += 1;
let mut arm: Ref<RiverLine> = (*__x5).1.clone();

if placed.Count() >= 3i32 {
break 'l5;
}
let mut x: f64 = (*(*arm.X.p()).at((RiverLine::get_Count(&*arm) / 2i32)));
let mut z: f64 = (*(*arm.Z.p()).at((RiverLine::get_Count(&*arm) / 2i32)));
let mut close: bool = false;
{
let __a6 = &placed;
let mut __i6 = 0i32;
'l6: while __i6 < __a6.Count() {
let __x6 = __a6.at(__i6);
__i6 += 1;
let mut p: (f64, f64) = (*__x6);
if (((p.0 - x) * (p.0 - x)) + ((p.1 - z) * (p.1 - z))) < 4000000f64 {
close = true;
break 'l6;
}
}
}
if close {
continue 'l5;
}
placed.Add((x, z));
(*(*hy).Rivers.p()).Add((arm.clone()));
}
}
return placed.Count();

unreachable!()
}
/// Hydrology.cs:2889
#[inline]
pub unsafe fn SeaWithin(hy: &Ref<IslandHydrology>, x: f64, z: f64, far: f64) -> f32 {
let mut n: i32 = (*(*hy).N.p());
let mut r: i32 = m::f64_i32(((far / (*(*hy).Cell.p())).ceil()));
let mut ci: i32 = m::f64_i32(((x - (*(*hy).X0.p())) / (*(*hy).Cell.p())));
let mut cj: i32 = m::f64_i32(((z - (*(*hy).Z0.p())) / (*(*hy).Cell.p())));
let mut best: f64 = (far * far);
{
let mut j: i32 = m::maxi(0i32, (cj - r));
'l1: while j <= m::mini((n - 1i32), (cj + r)) {
{
{
let mut i: i32 = m::maxi(0i32, (ci - r));
'l2: while i <= m::mini((n - 1i32), (ci + r)) {
'c2: {
let mut c: i32 = ((j * n) + i);
if ((*(*(*hy).Height.p()).at(c)) > 0f32) || (((*(*(*hy).Lake.p()).at(c)) as i32) != 0i32) {
break 'c2;
}
let mut dx: f64 = (((*(*hy).X0.p()) + (((i as f64) + 0.5f64) * (*(*hy).Cell.p()))) - x);
let mut dz: f64 = (((*(*hy).Z0.p()) + (((j as f64) + 0.5f64) * (*(*hy).Cell.p()))) - z);
best = m::mind(best, ((dx * dx) + (dz * dz)));
}
i += 1;
}
}
}
j += 1;
}
}
return ((best.sqrt()) as f32);

unreachable!()
}
/// Hydrology.cs:2912
pub unsafe fn OldArm(hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>, flowing: &List<(Ref<RiverLine>, f64, f64, f64, f64)>, r: &Ref<RiverLine>, k: i32, level: *mut f32) -> Ref<RiverLine> {
(*level) = 0f32;
let mut tx: f64 = ((*(*(*r).X.p()).at((k + 1i32))) - (*(*(*r).X.p()).at((k - 1i32))));
let mut tz: f64 = ((*(*(*r).Z.p()).at((k + 1i32))) - (*(*(*r).Z.p()).at((k - 1i32))));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
return zero::<Ref<RiverLine>>();
}
tx /= tl;
tz /= tl;
let mut sgn: f64 = (if (*(*(*r).Curv.p()).at(k)) > 0f32 { (-1f64) } else { 1f64 });
let mut nx: f64 = ((-tz) * sgn);
let mut nz: f64 = (tx * sgn);
let mut seed: u32 = (((m::f64_i64((((*(*(*r).X.p()).at(k)) * 2f64).floor())) * 73856093i64) ^ (m::f64_i64((((*(*(*r).Z.p()).at(k)) * 2f64).floor())) * 19349663i64)) as u32);
#[inline]
unsafe fn Rand(seed: u32, q: u32) -> f32 {
let mut v: u32 = (seed + (q * 2654435769u32));
v ^= v >> 16i32;
v *= 2146121005u32;
v ^= v >> 15i32;
v *= 2221713035u32;
v ^= v >> 16i32;
return (((v & 16777215u32) as f32) / 16777216f32);

unreachable!()
}
let mut w: f32 = (*(*(*r).Width.p()).at(k));
let mut own: f32 = m::clampf((w * (0.55f32 + (0.25f32 * Rand(seed, 1u32)))), 6f32, 26f32);
let mut gap: f32 = (4f32 + (5f32 * Rand(seed, 7u32)));
let mut len: f32 = m::maxf(110f32, (w * (10f32 + (5f32 * Rand(seed, 2u32)))));
let mut om: f32 = (1.55f32 + (0.55f32 * Rand(seed, 3u32)));
let mut om3: f32 = ((om * om) * om);
let mut js: f32 = ((Rand(seed, 4u32) - 0.5f32) * 0.07f32);
let mut jf: f32 = (0.01f32 * Rand(seed, 5u32));
let mut sd: f32 = (Rand(seed, 6u32) * 100f32);
let mut sw: f32 = (Rand(seed, 8u32) * 100f32);
let mut pts: i32 = m::maxi(24i32, m::f32_i32((len / 4f32)));
let mut ds: f32 = (len / ((pts - 1i32) as f32));
let mut pa: Arr<f64> = Arr::<f64>::new(pts);
let mut pb: Arr<f64> = Arr::<f64>::new(pts);
let mut a: f64 = 0f64;
let mut b: f64 = 0f64;
{
let mut q: i32 = 0i32;
'l1: while q < pts {
{
(*pa.at(q)) = a;
(*pb.at(q)) = b;
let mut u: f32 = ((3.1415927f32 * ((q as f32) + 0.5f32)) / ((pts - 1i32) as f32));
let mut th: f32 = (((om * m::cosf(u)) + (om3 * ((js * m::sinf((3f32 * u))) + (jf * m::cosf((3f32 * u)))))) + ((0.35f32 * IslandHydrology::Vn1((sd + (u * 1.6f32)))) * m::sinf(u)));
a += (ds * m::cosf(th)) as f64;
b += (ds * m::sinf(th)) as f64;
}
q += 1;
}
}
let mut ea: f64 = (*pa.at((pts - 1i32)));
let mut eb: f64 = (*pb.at((pts - 1i32)));
let mut el: f64 = ((ea * ea) + (eb * eb)).sqrt();
if el < 1f64 {
return zero::<Ref<RiverLine>>();
}
let mut x: Arr<f64> = Arr::<f64>::new(pts);
let mut z: Arr<f64> = Arr::<f64>::new(pts);
let mut half: Arr<f32> = Arr::<f32>::new(pts);
let mut clear: Arr<f32> = Arr::<f32>::new(pts);
{
let mut q: i32 = 0i32;
'l2: while q < pts {
{
let mut along: f64 = (((((*pa.at(q)) * ea) + ((*pb.at(q)) * eb)) / el) - (el * 0.5f64));
let mut away: f64 = (((((*pb.at(q)) * ea) - ((*pa.at(q)) * eb)) / el) + ((w as f64) * 0.35f64));
(*x.at(q)) = (((*(*(*r).X.p()).at(k)) + (tx * along)) + (nx * away));
(*z.at(q)) = (((*(*(*r).Z.p()).at(k)) + (tz * along)) + (nz * away));
let mut s_: f32 = ((q as f32) / ((pts - 1i32) as f32));
(*half.at(q)) = (((0.5f32 * own) * (0.8f32 + (0.25f32 * IslandHydrology::Vn1((sw + ((s_ * len) / 26f32)))))) * (0.35f32 + (0.65f32 * m::maxf(0f32, m::sinf((3.1415927f32 * s_))).sqrt())));
}
q += 1;
}
}
let mut mx: f64 = (*x.at((pts / 2i32)));
let mut mz: f64 = (*z.at((pts / 2i32)));
let mut far: f64 = 0f64;
{
let mut q: i32 = 0i32;
'l3: while q < pts {
far = m::maxd(far, (((((*x.at(q)) - mx) * ((*x.at(q)) - mx)) + (((*z.at(q)) - mz) * ((*z.at(q)) - mz))).sqrt()));
q += 1;
}
}
far += 60f64;
let mut near: List<(Ref<RiverLine>, i32)> = ListV::<(Ref<RiverLine>, i32)>::new();
{
let __a4 = flowing;
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut o: Ref<RiverLine> = (*__x4).0.clone();
let mut x0: f64 = (*__x4).1;
let mut z0: f64 = (*__x4).2;
let mut x1: f64 = (*__x4).3;
let mut z1: f64 = (*__x4).4;

if (((mx < (x0 - far)) || (mx > (x1 + far))) || (mz < (z0 - far))) || (mz > (z1 + far)) {
continue 'l4;
}
{
let mut j: i32 = 0i32;
'l5: while j < (RiverLine::get_Count(&*o) - 1i32) {
{
let mut reach: f64 = ((far + (0.5f64 * (m::maxf((*(*o.Width.p()).at(j)), (*(*o.Width.p()).at((j + 1i32)))) as f64))) + (((*(*o.Along.p()).at((j + 1i32))) - (*(*o.Along.p()).at(j))) as f64));
if (m::absd(((*(*o.X.p()).at(j)) - mx)) < reach) && (m::absd(((*(*o.Z.p()).at(j)) - mz)) < reach) {
near.Add((o.clone(), j));
}
}
j += 1;
}
}
}
}
{
let mut q: i32 = 0i32;
'l6: while q < pts {
{
let mut best: f64 = 60f64;
{
let __a7 = &near;
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut o: Ref<RiverLine> = (*__x7).0.clone();
let mut j: i32 = (*__x7).1;

let mut vx: f64 = ((*(*o.X.p()).at((j + 1i32))) - (*(*o.X.p()).at(j)));
let mut vz: f64 = ((*(*o.Z.p()).at((j + 1i32))) - (*(*o.Z.p()).at(j)));
let mut l2: f64 = ((vx * vx) + (vz * vz));
let mut t: f64 = (if l2 > 1E-09f64 { m::clampd((((((*x.at(q)) - (*(*o.X.p()).at(j))) * vx) + (((*z.at(q)) - (*(*o.Z.p()).at(j))) * vz)) / l2), 0f64, 1f64) } else { 0f64 });
let mut dx: f64 = ((*x.at(q)) - ((*(*o.X.p()).at(j)) + (vx * t)));
let mut dz: f64 = ((*z.at(q)) - ((*(*o.Z.p()).at(j)) + (vz * t)));
best = m::mind(best, (((dx * dx) + (dz * dz)).sqrt() - (0.5f64 * (m::maxf((*(*o.Width.p()).at(j)), (*(*o.Width.p()).at((j + 1i32)))) as f64))));
}
}
(*clear.at(q)) = ((best as f32) - (*half.at(q)));
}
q += 1;
}
}
let mut q0: i32 = 0i32;
let mut q1: i32 = (pts - 1i32);
'l8: while (q0 < q1) && ((*clear.at(q0)) < gap) {
q0 += 1;
}
'l9: while (q1 > q0) && ((*clear.at(q1)) < gap) {
q1 -= 1;
}
if (((q1 - q0) as f32) * ds) < m::maxf(70f32, (0.6f32 * len)) {
return zero::<Ref<RiverLine>>();
}
{
let mut q: i32 = q0;
'l10: while q <= q1 {
if (*clear.at(q)) < gap {
return zero::<Ref<RiverLine>>();
}
q += 1;
}
}
let mut lo: f32 = f32::MAX;
let mut hi: f32 = f32::MIN;
{
let mut q: i32 = q0;
'l11: while q <= q1 {
{
let mut p0: i32 = m::maxi(q0, (q - 1i32));
let mut p1: i32 = m::mini(q1, (q + 1i32));
let mut ux: f64 = ((*x.at(p1)) - (*x.at(p0)));
let mut uz: f64 = ((*z.at(p1)) - (*z.at(p0)));
let mut ul: f64 = m::maxd((1E-06f64), (((ux * ux) + (uz * uz)).sqrt()));
let mut off: f64 = ((((*half.at(q)) as f64) * 1.35f64) + 1.5f64);
{
let mut side: i32 = (-1i32);
'l12: while side <= 1i32 {
{
let mut gx: f64 = ((*x.at(q)) - (((uz / ul) * off) * (side as f64)));
let mut gz: f64 = ((*z.at(q)) + (((ux / ul) * off) * (side as f64)));
let mut g: f32 = zero::<f32>();
let mut lake: f32 = zero::<f32>();
if (!IslandHydrology::BankGround(hy, field, gx, gz, (&raw const g).cast_mut(), (&raw const lake).cast_mut())) || (!(lake == f32::NEG_INFINITY)) {
return zero::<Ref<RiverLine>>();
}
let mut other: f32 = zero::<f32>();
g = IslandHydrology::GroundWithout(&*(*hy), gx, gz, g, (-1i32), (&raw const other).cast_mut());
if !(other == f32::NEG_INFINITY) {
return zero::<Ref<RiverLine>>();
}
if side != 0i32 {
lo = m::minf(lo, g);
}
hi = m::maxf(hi, g);
}
side += 1;
}
}
if (hi - lo) > 3f32 {
return zero::<Ref<RiverLine>>();
}
}
q += 2i32;
}
}
let mut water: f32 = m::minf((lo - 0.35f32), ((*(*(*r).W.p()).at(k)) + 0.4f32));
if (water < m::maxf(1.2f32, ((*(*(*r).W.p()).at(k)) - 1.2f32))) || ((hi - water) > 3f32) {
return zero::<Ref<RiverLine>>();
}
(*level) = (1f32 - (((hi - water) - 0.35f32) / 2.65f32));
let mut l: Ref<RiverLine> = IslandHydrology::NewLine(((q1 - q0) + 1i32));
{
let mut q: i32 = q0;
'l13: while q <= q1 {
{
let mut end: f32 = ((m::mini((q - q0), (q1 - q)) as f32) * ds);
let mut fine: f32 = IslandHydrology::SmoothStep((-6f32), 24f32, end);
(*(*l.X.p()).at((q - q0))) = (*x.at(q));
(*(*l.Z.p()).at((q - q0))) = (*z.at(q));
(*(*l.W.p()).at((q - q0))) = water;
(*(*l.Width.p()).at((q - q0))) = ((2f32 * (*half.at(q))) * fine);
}
q += 1;
}
}
(*l.Still.p()) = true;
IslandHydrology::FinishLine(&l);
return l;

unreachable!()
}
/// Hydrology.cs:3075
#[inline]
pub unsafe fn Vn1(x: f32) -> f32 {
let mut fl: f32 = x.floor();
let mut i: i32 = m::f32_i32(fl);
let mut f: f32 = (x - fl);
f = ((f * f) * (3f32 - (2f32 * f)));
#[inline]
unsafe fn H(v: i32) -> f32 {
let mut u: u32 = ((v as u32) * 2654435761u32);
u ^= u >> 15i32;
u *= 2246822519u32;
u ^= u >> 13i32;
return ((((u & 16777215u32) as f32) / 8388608f32) - 1f32);

unreachable!()
}
return (H(i) + ((H((i + 1i32)) - H(i)) * f));

unreachable!()
}
/// Hydrology.cs:3089
#[inline]
pub unsafe fn BankGround(hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>, x: f64, z: f64, ground: *mut f32, lake: *mut f32) -> bool {
(*ground) = 0f32;
(*lake) = f32::NEG_INFINITY;
let mut delta: f32 = zero::<f32>();
let mut lm: f32 = zero::<f32>();
let mut ll: f32 = zero::<f32>();
let mut ln: f32 = zero::<f32>();
let mut gh: f32 = zero::<f32>();
if !IslandHydrology::SampleGrid_2(&*(*hy), x, z, (&raw const delta).cast_mut(), (&mut zero::<f32>() as *mut _), (&raw const lm).cast_mut(), (&raw const ll).cast_mut(), (&raw const ln).cast_mut(), (&raw const gh).cast_mut()) {
return false;
}
(*ground) = (TerrainSampler::SampleHydroBase(field, x, z, (&mut zero::<i32>() as *mut _)) + delta);
if ln > 0f32 {
(*ground) = TerrainSampler::LakeShore((*ground), ln, gh, ll);
}
if (lm > 0.1f32) && (ll > (*ground)) {
(*lake) = ll;
}
return true;

unreachable!()
}
/// Hydrology.cs:3100
#[inline]
pub unsafe fn LakeEnd(hy: &Ref<IslandHydrology>, r: &Ref<RiverLine>) -> f32 {
let mut e: i32 = (RiverLine::get_Count(&*(*r)) - 1i32);
let mut lm: f32 = zero::<f32>();
let mut ll: f32 = zero::<f32>();
return (if IslandHydrology::SampleGrid(&*(*hy), (*(*(*r).X.p()).at(e)), (*(*(*r).Z.p()).at(e)), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lm).cast_mut(), (&raw const ll).cast_mut()) && (lm > 0.4f32) { m::maxf(ll, 0.3f32) } else { 0.3f32 });

unreachable!()
}
/// Hydrology.cs:3114
pub unsafe fn FitLevelsToBanks(hy: &Ref<IslandHydrology>, field: &Ref<TerrainSampler_Field>, parallelism: i32) {
let mut po: i32 = m::maxi(1i32, parallelism);
let total: Var<i32> = Var::new(0i32);
let lowered1: Var<i32> = Var::new(0i32);
let lowered5: Var<i32> = Var::new(0i32);
let lowered20: Var<i32> = Var::new(0i32);
let maxDrop: Var<f32> = Var::new(0f32);
let maxX: Var<f64> = Var::new(0f64);
let maxZ: Var<f64> = Var::new(0f64);
let mut gate: Object = ObjectV::new();
{ let __l1 = (*(*hy).Rivers.p()).slice(); parallel_for(0, __l1.len() as i32, po.clone(), |__k: i32| { (|r: &Ref<RiverLine>| { let mut m_: i32 = RiverLine::get_Count(&*(*r));
if (*(*r).Still.p()) || (m_ < 3i32) {
return;
}
let mut w0: Arr<f32> = (*(*r).W.p()).Clone_();
let mut floor: f32 = IslandHydrology::LakeEnd(hy, r);
let mut lowered: bool = false;
{
let mut k: i32 = 0i32;
'l2: while k < m_ {
'c2: {
let mut w: f32 = (*(*(*r).W.p()).at(k));
if w < 1f32 {
break 'c2;
}
let mut a: i32 = m::maxi(0i32, (k - 1i32));
let mut b: i32 = m::mini((m_ - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*(*r).X.p()).at(b)) - (*(*(*r).X.p()).at(a)));
let mut tz: f64 = ((*(*(*r).Z.p()).at(b)) - (*(*(*r).Z.p()).at(a)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
break 'c2;
}
let mut nx: f64 = ((-tz) / tl);
let mut nz: f64 = (tx / tl);
let mut db: f64 = (((((*(*(*r).Width.p()).at(k)) as f64) * 0.5f64) * 1.35f64) + 1f64);
let mut margin: f32 = (0.1f32 + ((m::clampf((0.3f32 + (0.012f32 * (*(*(*r).Width.p()).at(k)))), 0.3f32, 0.75f32) - 0.1f32) * IslandHydrology::SmoothStep(0.6f32, 2f32, w)));
let mut cap: f32 = f32::MAX;
{
let mut sg: i32 = (-1i32);
'l3: while sg <= 1i32 {
{
let mut x: f64 = ((*(*(*r).X.p()).at(k)) + ((nx * (sg as f64)) * db));
let mut z: f64 = ((*(*(*r).Z.p()).at(k)) + ((nz * (sg as f64)) * db));
let mut hb: f32 = zero::<f32>();
let mut lake: f32 = zero::<f32>();
if (!IslandHydrology::BankGround(hy, field, x, z, (&raw const hb).cast_mut(), (&raw const lake).cast_mut())) || (hb <= 0.5f32) {
cap = f32::MAX;
break 'l3;
}
cap = m::minf(cap, m::maxf((hb - margin), lake));
}
sg += 2i32;
}
}
if cap < w {
(*(*(*r).W.p()).at(k)) = m::maxf(cap, m::minf(w, floor));
lowered = true;
}
}
k += 1;
}
}
if !lowered {
{
let __g = lock_ref(&gate);
(*total.p()) += m_;
}
return;
}
{
let mut k: i32 = 1i32;
'l4: while k < m_ {
if (*(*(*r).W.p()).at(k)) > (*(*(*r).W.p()).at((k - 1i32))) {
(*(*(*r).W.p()).at(k)) = (*(*(*r).W.p()).at((k - 1i32)));
}
k += 1;
}
}
{
let mut k: i32 = (m_ - 2i32);
'l5: while k >= 0i32 {
{
let mut a: i32 = m::maxi(0i32, (k - 2i32));
let mut b: i32 = m::mini((m_ - 1i32), (k + 2i32));
let mut s0: f32 = m::maxf(0f32, (((*w0.at(a)) - (*w0.at(b))) / m::maxf(1f32, ((*(*(*r).Along.p()).at(b)) - (*(*(*r).Along.p()).at(a))))));
let mut lim: f32 = ((*(*(*r).W.p()).at((k + 1i32))) + (m::maxf((s0 * 1.5f32), (s0 + 0.02f32)) * ((*(*(*r).Along.p()).at((k + 1i32))) - (*(*(*r).Along.p()).at(k)))));
if (*(*(*r).W.p()).at(k)) > lim {
(*(*(*r).W.p()).at(k)) = lim;
}
}
k -= 1;
}
}
let mut low: i32 = 0i32;
let mut low5: i32 = 0i32;
let mut low20: i32 = 0i32;
let mut mk: i32 = 0i32;
let mut md: f32 = 0f32;
{
let mut k: i32 = 0i32;
'l6: while k < m_ {
{
let mut dr: f32 = ((*w0.at(k)) - (*(*(*r).W.p()).at(k)));
if dr > 1f32 {
low += 1;
}
if dr > 5f32 {
low5 += 1;
}
if dr > 20f32 {
low20 += 1;
}
if dr > md {
md = dr;
mk = k;
}
}
k += 1;
}
}
{
let __g = lock_ref(&gate);
(*total.p()) += m_;
(*lowered1.p()) += low;
(*lowered5.p()) += low5;
(*lowered20.p()) += low20;
if md > (*maxDrop.p()) {
(*maxDrop.p()) = md;
(*maxX.p()) = (*(*(*r).X.p()).at(mk));
(*maxZ.p()) = (*(*(*r).Z.p()).at(mk));
}
}
 })(&__l1[__k as usize]) }) };
#[inline]
unsafe fn pc(total: &Var<i32>, v: i32) -> f64 {
(if (*total.p()) > 0i32 { ((100f64 * (v as f64)) / ((*total.p()) as f64)) } else { 0f64 })
}
put_in(&raw mut (*(*hy).FitStats.p()), (*hy).is_shared(), { let mut __s = String::new(); __s.push_str("levels fitted to the banks: river points lowered > 1 m "); Fmt::fmt_(&pc(&total, (*lowered1.p())), "0.0", &mut __s); __s.push_str("%, > 5 m "); Fmt::fmt_(&pc(&total, (*lowered5.p())), "0.0", &mut __s); __s.push_str("%, > 20 m "); Fmt::fmt_(&pc(&total, (*lowered20.p())), "0.0", &mut __s); __s.push_str("% (max "); Fmt::fmt_(&(*maxDrop.p()), "0", &mut __s); __s.push_str(" m at "); Fmt::fmt_(&(*maxX.p()), "0", &mut __s); __s.push_str(","); Fmt::fmt_(&(*maxZ.p()), "0", &mut __s); __s.push_str(")");  Str::new(&__s) });
{
let __a7 = &(*(*hy).Rivers.p());
let mut __i7 = 0i32;
'l7: while __i7 < __a7.Count() {
let __x7 = __a7.at(__i7);
__i7 += 1;
let mut t: Ref<RiverLine> = (*__x7).clone();
if (!((*t.JoinTo.p()).is_null())) && ((*(*t.W.p()).last(1i32)) > (*(*(*t.JoinTo.p()).W.p()).at((*t.JoinK.p())))) {
(*(*t.W.p()).last(1i32)) = (*(*(*t.JoinTo.p()).W.p()).at((*t.JoinK.p())));
}
}
}
{
let __a8 = &(*(*hy).Rivers.p());
let mut __i8 = 0i32;
'l8: while __i8 < __a8.Count() {
let __x8 = __a8.at(__i8);
__i8 += 1;
let mut r: Ref<RiverLine> = (*__x8).clone();
IslandHydrology::FinishLine(&r);
{
let mut k: i32 = 0i32;
'l9: while k < RiverLine::get_Count(&*r) {
(*(*r.Foam.p()).at(k)) = m::clampf((((*(*r.Slope.p()).at(k)) - 0.1f32) * 2f32), 0f32, 0.5f32);
k += 1;
}
}
}
}
}
/// Hydrology.cs:3186
pub unsafe fn SnapJunctions(hy: &Ref<IslandHydrology>, tribs: &List<Ref<RiverLine>>, stemId: &Arr<i32>, stemLine: &Arr<Ref<RiverLine>>) {
let mut targetOf: Dict<Ref<RiverLine>, Ref<RiverLine>> = DictV::<Ref<RiverLine>, Ref<RiverLine>>::new();
{
let __a1 = tribs;
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut t: Ref<RiverLine> = (*__x1).clone();
let mut tg: Ref<RiverLine> = (if ((*t.JoinCell.p()) >= 0i32) && ((*(*stemId).at((*t.JoinCell.p()))) >= 0i32) { (*(*stemLine).at((*(*stemId).at((*t.JoinCell.p()))))).clone() } else { zero::<Ref<RiverLine>>() });
targetOf.set((t.clone()), (if tg == t { zero::<Ref<RiverLine>>() } else { tg.clone() }));
}
}
#[inline]
unsafe fn Depth(targetOf: &Dict<Ref<RiverLine>, Ref<RiverLine>>, t: &Ref<RiverLine>) -> i32 {
let mut d: i32 = 0i32;
{
let mut cur: Ref<RiverLine> = (*(*targetOf).at(t)).clone();
'l2: loop {
let mut nx: Ref<RiverLine> = zero::<Ref<RiverLine>>();
if !((((!(cur.is_null())) && (d < 64i32)) && (*targetOf).TryGetValue(&cur, (&raw const nx).cast_mut()))) { break; }
d += 1;
cur = nx.clone();
}
}
return d;

unreachable!()
}
let mut ordered: List<(i32, i32, Ref<RiverLine>)> = ListV::<(i32, i32, Ref<RiverLine>)>::new();
{
let mut i: i32 = 0i32;
'l3: while i < (*tribs).Count() {
ordered.Add((Depth(&targetOf, &((*(*tribs).at(i)).clone())), i, (*(*tribs).at(i)).clone()));
i += 1;
}
}
ordered.Sort_by(|a: &(i32, i32, Ref<RiverLine>), b: &(i32, i32, Ref<RiverLine>)| -> i32 { (if (*a).0 != (*b).0 { (*a).0.cmp_(&((*b).0)) } else { (*a).1.cmp_(&((*b).1)) })
 });
{
let __a4 = &ordered;
let mut __i4 = 0i32;
'l4: while __i4 < __a4.Count() {
let __x4 = __a4.at(__i4);
__i4 += 1;
let mut t: Ref<RiverLine> = (*__x4).2.clone();

let mut target: Ref<RiverLine> = (*targetOf.at(&t)).clone();
if !(target.is_null()) {
let mut lastT: i32 = (RiverLine::get_Count(&*t) - 1i32);
let mut minX: f64 = f64::MAX;
let mut maxX: f64 = f64::MIN;
let mut minZ: f64 = f64::MAX;
let mut maxZ: f64 = f64::MIN;
let mut q0: i32 = lastT;
'l5: while (q0 > 0i32) && (((*(*t.Along.p()).at(lastT)) - (*(*t.Along.p()).at(q0))) < 1000f32) {
q0 -= 1;
}
{
let mut q: i32 = q0;
'l6: while q <= lastT {
minX = m::mind(minX, (*(*t.X.p()).at(q)));
maxX = m::maxd(maxX, (*(*t.X.p()).at(q)));
minZ = m::mind(minZ, (*(*t.Z.p()).at(q)));
maxZ = m::maxd(maxZ, (*(*t.Z.p()).at(q)));
q += 1;
}
}
let mut near: List<i32> = ListV::<i32>::new();
{
let mut k: i32 = 0i32;
'l7: while k < RiverLine::get_Count(&*target) {
if ((((*(*target.X.p()).at(k)) > (minX - 60f64)) && ((*(*target.X.p()).at(k)) < (maxX + 60f64))) && ((*(*target.Z.p()).at(k)) > (minZ - 60f64))) && ((*(*target.Z.p()).at(k)) < (maxZ + 60f64)) {
near.Add(k);
}
k += 1;
}
}
let mut cut: i32 = (-1i32);
{
let mut q: i32 = q0;
'l8: while ((q < lastT) && (cut < 0i32)) && (near.Count() > 0i32) {
{
{
let __a9 = &near;
let mut __i9 = 0i32;
'l9: while __i9 < __a9.Count() {
let __x9 = __a9.at(__i9);
__i9 += 1;
let mut k: i32 = (*__x9);
let mut dx: f64 = ((*(*target.X.p()).at(k)) - (*(*t.X.p()).at(q)));
let mut dz: f64 = ((*(*target.Z.p()).at(k)) - (*(*t.Z.p()).at(q)));
let mut reach: f64 = ((((*(*target.Width.p()).at(k)) as f64) * 0.5f64) + 2f64);
if ((dx * dx) + (dz * dz)) < (reach * reach) {
cut = q;
break 'l9;
}
}
}
}
q += 1;
}
}
if (cut > 1i32) && (cut < lastT) {
IslandHydrology::Truncate(&t, (cut + 1i32));
}
}
let mut last: i32 = (RiverLine::get_Count(&*t) - 1i32);
let mut ex: f64 = (*(*t.X.p()).at(last));
let mut ez: f64 = (*(*t.Z.p()).at(last));
let mut best: f64 = f64::MAX;
let mut bx: f64 = ex;
let mut bz: f64 = ez;
let mut bw: f32 = (*(*t.W.p()).at(last));
let mut jw: f32 = 0f32;
let mut br: Ref<RiverLine> = zero::<Ref<RiverLine>>();
let mut bk: i32 = 0i32;
{
let __a10 = &(*(*hy).Rivers.p());
let mut __i10 = 0i32;
'l10: while __i10 < __a10.Count() {
let __x10 = __a10.at(__i10);
__i10 += 1;
let mut r: Ref<RiverLine> = (*__x10).clone();
if (r == t) || ((!(target.is_null())) && (r != target)) {
continue 'l10;
}
{
let mut k: i32 = 0i32;
'l11: while k < RiverLine::get_Count(&*r) {
{
let mut dx: f64 = ((*(*r.X.p()).at(k)) - ex);
let mut dz: f64 = ((*(*r.Z.p()).at(k)) - ez);
let mut d: f64 = ((dx * dx) + (dz * dz));
if d < best {
best = d;
bx = (*(*r.X.p()).at(k));
bz = (*(*r.Z.p()).at(k));
bw = (*(*r.W.p()).at(k));
jw = (*(*r.Width.p()).at(k));
br = r.clone();
bk = k;
}
}
k += 1;
}
}
}
}
if ((br.is_null())) || (best > (if !(target.is_null()) { 160000f64 } else { 6400f64 })) {
continue 'l4;
}
put_in(&raw mut (*t.JoinTo.p()), t.is_shared(), br.clone());
(*t.JoinK.p()) = bk;
let mut mx: f64 = (bx - ex);
let mut mz: f64 = (bz - ez);
let mut lb: f32 = (m::clampd(((best.sqrt() * 2.5f64) + 30f64), 40f64, 300f64) as f32);
{
let mut q: i32 = last;
'l12: while (q >= 0i32) && (((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q))) < lb) {
{
let mut f: f64 = (1f64 - (IslandHydrology::SmoothStep(0f32, lb, ((*(*t.Along.p()).at(last)) - (*(*t.Along.p()).at(q)))) as f64));
(*(*t.X.p()).at(q)) += mx * f;
(*(*t.Z.p()).at(q)) += mz * f;
}
q -= 1;
}
}
(*(*t.W.p()).at(last)) = m::minf(m::maxf((*(*t.W.p()).at(last)), bw), (*(*t.W.p()).at(m::maxi(0i32, (last - 1i32)))));
(*t.JoinWidth.p()) = jw;
IslandHydrology::FinishLine(&t);
}
}
{
let __a13 = &(*(*hy).Rivers.p());
let mut __i13 = 0i32;
'l13: while __i13 < __a13.Count() {
let __x13 = __a13.at(__i13);
__i13 += 1;
let mut r: Ref<RiverLine> = (*__x13).clone();
{
let mut k: i32 = 1i32;
'l14: while k < RiverLine::get_Count(&*r) {
if (*(*r.W.p()).at(k)) > (*(*r.W.p()).at((k - 1i32))) {
(*(*r.W.p()).at(k)) = (*(*r.W.p()).at((k - 1i32)));
}
k += 1;
}
}
}
}
}
/// Hydrology.cs:3272
#[inline]
pub unsafe fn Truncate(l: &Ref<RiverLine>, count: i32) {
array_resize((*l).X.p(), count);
array_resize((*l).Z.p(), count);
array_resize((*l).W.p(), count);
array_resize((*l).Width.p(), count);
array_resize((*l).Slope.p(), count);
array_resize((*l).Foam.p(), count);
array_resize((*l).Along.p(), count);
array_resize((*l).Braid.p(), count);
array_resize((*l).Curv.p(), count);
}
/// Hydrology.cs:3292
pub unsafe fn FitToFinalGround(this: &IslandHydrology, isl: &Ref<TerrainSampler_CellIsland>, parallelism: i32) {
if (!(*this.HasFeatures.p())) || ((*this.Rivers.p()).Count() == 0i32) {
return;
}
HydrologySystem::Stage(&Ref::of(this), isl);
{
let __f = terraforge_rt::par::try_(|| -> i32 {
let mut field: Ref<TerrainSampler_Field> = TerrainSampler::GetField(IslandHydrology::get_MinX(this), IslandHydrology::get_MinZ(this), IslandHydrology::get_MaxX(this), IslandHydrology::get_MaxZ(this));
#[inline]
unsafe fn Ground(field: &Ref<TerrainSampler_Field>, x: f64, z: f64) -> f32 {
TerrainSampler::Sample_3(field, x, z, true, (&mut zero::<i32>() as *mut _), (&mut zero::<TerrainSampler_HydroInfo>() as *mut _), false)
}
let mut changed: HashSet<Ref<RiverLine>> = HashSetV::<Ref<RiverLine>>::new();
let mut gate: Object = ObjectV::new();
let mut po: i32 = m::maxi(1i32, parallelism);
{ let __l2 = (*this.Rivers.p()).slice(); let __b = |r: &Ref<RiverLine>, __o3: &mut i32| {  let mut acc: i32 = __o3.clone(); let mut m_: i32 = RiverLine::get_Count(&*(*r));
if ((*(*r).Still.p()) || (!(*(*r).ToSea.p()))) || (m_ < 3i32) {
{ *__o3 = acc; return; };
}
let mut cap: Arr<f32> = Arr::<f32>::new(m_);
(cap.clone()).Fill(f32::MAX);
let mut kc: i32 = (-1i32);
{
let mut k: i32 = (m_ - 1i32);
'l4: while (k >= 0i32) && ((*(*(*r).W.p()).at(k)) < 30f32) {
{
let mut a2: i32 = m::maxi(0i32, (k - 1i32));
let mut b2: i32 = m::mini((m_ - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*(*r).X.p()).at(b2)) - (*(*(*r).X.p()).at(a2)));
let mut tz: f64 = ((*(*(*r).Z.p()).at(b2)) - (*(*(*r).Z.p()).at(a2)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
let mut nx: f64 = (if tl > 1E-06f64 { ((-tz) / tl) } else { 0f64 });
let mut nz: f64 = (if tl > 1E-06f64 { (tx / tl) } else { 0f64 });
let mut hw: f32 = ((*(*(*r).Width.p()).at(k)) * 0.5f32);
let mut land: bool = true;
{
let mut q: i32 = (-2i32);
'l5: while (q <= 2i32) && land {
land = (Ground(&field, ((*(*(*r).X.p()).at(k)) + (((nx * (hw as f64)) * 0.45f64) * (q as f64))), ((*(*(*r).Z.p()).at(k)) + (((nz * (hw as f64)) * 0.45f64) * (q as f64)))) > 0.04f32);
q += 1;
}
}
if land {
kc = k;
break 'l4;
}
}
k -= 1;
}
}
if kc < 0i32 {
{ *__o3 = acc; return; };
}
let mut coast: f32 = (if kc < (m_ - 1i32) { (*(*(*r).Along.p()).at((kc + 1i32))) } else { (*(*(*r).Along.p()).at(kc)) });
if kc < (m_ - 1i32) {
let mut excess: f32 = ((*(*(*r).W.p()).at((kc + 1i32))) - 0.05f32);
if (excess > 0.02f32) && (excess <= 3f32) {
let mut len: f32 = m::maxf(100f32, (excess / 0.01f32));
{
let mut k: i32 = 0i32;
'l6: while k < m_ {
'c6: {
if k > kc {
(*cap.at(k)) = 0.05f32;
break 'c6;
}
let mut dd: f32 = (coast - (*(*(*r).Along.p()).at(k)));
if dd >= len {
break 'c6;
}
(*cap.at(k)) = ((*(*(*r).W.p()).at(k)) - (excess * (1f32 - IslandHydrology::SmoothStep(0f32, len, dd))));
}
k += 1;
}
}
}
}
{
let mut k: i32 = 0i32;
'l7: while k < m_ {
'c7: {
if (!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32) {
break 'c7;
}
if (coast - (*(*(*r).Along.p()).at(k))) > 1500f32 {
break 'c7;
}
let mut w: f32 = m::minf((*(*(*r).W.p()).at(k)), (*cap.at(k)));
if (w > 8f32) || (w <= 0.1f32) {
break 'c7;
}
let mut a: i32 = m::maxi(0i32, (k - 1i32));
let mut b: i32 = m::mini((m_ - 1i32), (k + 1i32));
let mut tx: f64 = ((*(*(*r).X.p()).at(b)) - (*(*(*r).X.p()).at(a)));
let mut tz: f64 = ((*(*(*r).Z.p()).at(b)) - (*(*(*r).Z.p()).at(a)));
let mut tl: f64 = ((tx * tx) + (tz * tz)).sqrt();
if tl < 1E-06f64 {
break 'c7;
}
let mut nx: f64 = ((-tz) / tl);
let mut nz: f64 = (tx / tl);
let mut off: f32 = ((*(*(*r).Width.p()).at(k)) * 0.5f32);
let mut low: f32 = f32::MAX;
let mut lake: bool = false;
{
let mut sg: i32 = (-1i32);
'l8: while sg <= 1i32 {
'c8: {
let mut px: f64 = ((*(*(*r).X.p()).at(k)) + ((nx * (sg as f64)) * ((off as f64) + 3f64)));
let mut pz: f64 = ((*(*(*r).Z.p()).at(k)) + ((nz * (sg as f64)) * ((off as f64) + 3f64)));
let mut d: f64 = ((m::maxf(off, IslandHydrology::WobbledHalf(off, IslandHydrology::BankWobble(px, pz), px, pz)) as f64) + 2.5f64);
let mut bx: f64 = ((*(*(*r).X.p()).at(k)) + ((nx * (sg as f64)) * d));
let mut bz: f64 = ((*(*(*r).Z.p()).at(k)) + ((nz * (sg as f64)) * d));
let mut lmk: f32 = zero::<f32>();
let mut lnk: f32 = zero::<f32>();
if IslandHydrology::SampleGrid_2(this, bx, bz, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&raw const lmk).cast_mut(), (&mut zero::<f32>() as *mut _), (&raw const lnk).cast_mut(), (&mut zero::<f32>() as *mut _)) && ((lmk > 0f32) || (lnk > 0.2f32)) {
lake = true;
break 'l8;
}
let mut g: f32 = Ground(&field, bx, bz);
if g <= 0f32 {
break 'c8;
}
let mut hh: f32 = g;
let mut wl: f32 = zero::<f32>();
IslandHydrology::SampleRivers(this, bx, bz, (&raw const hh).cast_mut(), (&mut zero::<f32>() as *mut _), (&raw const wl).cast_mut());
if ((!(wl == f32::NEG_INFINITY)) && (wl > (g + 0.05f32))) && (g > 0.05f32) {
break 'c8;
}
low = m::minf(low, g);
}
sg += 2i32;
}
}
if (!lake) && (low < f32::MAX) {
(*cap.at(k)) = m::minf((*cap.at(k)), m::maxf((low + 0.08f32), 0.05f32));
}
}
k += 1;
}
}
let mut any: bool = false;
{
let mut k: i32 = 0i32;
'l9: while k < m_ {
'c9: {
if (!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at(k)) as i32) >= 0i32) {
break 'c9;
}
let mut c: f32 = (*cap.at(k));
if (k > 0i32) && (!((!((*(*r).FallId.p()).is_null())) && (((*(*(*r).FallId.p()).at((k - 1i32))) as i32) >= 0i32))) {
c = m::minf(c, (*(*(*r).W.p()).at((k - 1i32))));
}
if (*(*(*r).W.p()).at(k)) > (c + 0.005f32) {
(*(*(*r).W.p()).at(k)) = c;
any = true;
}
if (!((*(*r).Bed.p()).is_null())) && ((*(*(*r).Bed.p()).at(k)) > (*(*(*r).W.p()).at(k))) {
(*(*(*r).Bed.p()).at(k)) = (*(*(*r).W.p()).at(k));
}
}
k += 1;
}
}
if any {
{
let __g = lock_ref(&gate);
changed.Add(((*r).clone()));
}
}
{ *__o3 = acc; return; };
 }; parallel_for_local(0, __l2.len() as i32, po.clone(), || -> i32 { HydrologySystem::Stage(&Ref::of(this), isl);
return 0i32;

unreachable!()
 }, |__k: i32, __o: &mut _| __b(&__l2[__k as usize], __o), |acc: i32| { HydrologySystem::Unstage();
 }) };
HydrologySystem::Stage(&Ref::of(this), isl);
if changed.Count() == 0i32 {
return 1i32;
}
{
let __a10 = &changed;
let mut __i10 = -1i32;
'l10: loop {
__i10 = __a10.next(__i10);
if __i10 < 0 { break; }
let mut r: Ref<RiverLine> = (*__a10.key(__i10)).clone();
IslandHydrology::FinishLine(&r);
{
let mut k: i32 = 0i32;
'l11: while k < RiverLine::get_Count(&*r) {
(*(*r.Foam.p()).at(k)) = m::clampf((((*(*r.Slope.p()).at(k)) - 0.1f32) * 2f32), 0f32, 0.5f32);
k += 1;
}
}
}
}
IslandHydrology::BuildSegments(this);

0i32
});
HydrologySystem::Unstage();
match __f {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => terraforge_rt::par::rethrow(__e),
}
}
}
/// Hydrology.cs:3400
pub unsafe fn BuildSegments(this: &IslandHydrology) {
let mut segs: List<IslandHydrology_Seg> = ListV::<IslandHydrology_Seg>::new();
{
let __a1 = &(*this.Rivers.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut r: Ref<RiverLine> = (*__x1).clone();
IslandHydrology::ComputeCurvature(&r);
}
}
put_in(&raw mut (*this._rivAlong.p()), shared_in(this), Arr::<Arr<f32>>::new((*this.Rivers.p()).Count()));
put_in(&raw mut (*this._rivLevel.p()), shared_in(this), Arr::<Arr<f32>>::new((*this.Rivers.p()).Count()));
{
let mut ri: i32 = 0i32;
'l2: while ri < (*this.Rivers.p()).Count() {
{
let mut r: Ref<RiverLine> = (*(*this.Rivers.p()).at(ri)).clone();
put_in(&raw mut (*(*this._rivAlong.p()).at(ri)), (*this._rivAlong.p()).is_shared(), (*r.Along.p()).clone());
put_in(&raw mut (*(*this._rivLevel.p()).at(ri)), (*this._rivLevel.p()).is_shared(), { let __c3 = (*r.Bed.p()).clone(); if __c3.is_null() { (*r.W.p()).clone() } else { __c3 } });
{
let mut k: i32 = 0i32;
'l4: while k < (RiverLine::get_Count(&*r) - 1i32) {
{
let mut wa: f32 = { let __c5 = { let __q6 = (*r.Bed.p()).clone(); if !__q6.is_null() { Nullable::some((*__q6.at(k))) } else { zero::<Nullable<f32>>() } }; if __c5.has { __c5.v } else { (*(*r.W.p()).at(k)) } };
let mut wb: f32 = { let __c7 = { let __q8 = (*r.Bed.p()).clone(); if !__q8.is_null() { Nullable::some((*__q8.at((k + 1i32)))) } else { zero::<Nullable<f32>>() } }; if __c7.has { __c7.v } else { (*(*r.W.p()).at((k + 1i32))) } };
segs.Add(({ let mut __o9 = zero::<IslandHydrology_Seg>(); __o9.R = ri;__o9.K = k;__o9.Ax = (*(*r.X.p()).at(k));__o9.Az = (*(*r.Z.p()).at(k));__o9.Bx = (*(*r.X.p()).at((k + 1i32)));__o9.Bz = (*(*r.Z.p()).at((k + 1i32)));__o9.Wa = wa;__o9.Wb = wb;__o9.Ha = ((*(*r.Width.p()).at(k)) * 0.5f32);__o9.Hb = ((*(*r.Width.p()).at((k + 1i32))) * 0.5f32);__o9.Oa = { let __c10 = { let __q11 = (*r.Orig.p()).clone(); if !__q11.is_null() { Nullable::some((*__q11.at(k))) } else { zero::<Nullable<f32>>() } }; if __c10.has { __c10.v } else { wa } };__o9.Ob = { let __c12 = { let __q13 = (*r.Orig.p()).clone(); if !__q13.is_null() { Nullable::some((*__q13.at((k + 1i32)))) } else { zero::<Nullable<f32>>() } }; if __c12.has { __c12.v } else { wb } };__o9.F = (if !((*r.FallId.p()).is_null()) { (*(*r.FallId.p()).at(k)) } else { (-1i16) });__o9.Sl = (((*(*r.Slope.p()).at(k)) + (*(*r.Slope.p()).at((k + 1i32)))) * 0.5f32);__o9.Ka = (*(*r.Curv.p()).at(k));__o9.Kb = (*(*r.Curv.p()).at((k + 1i32)));__o9.Ba = (*(*r.Braid.p()).at(k));__o9.Bb = (*(*r.Braid.p()).at((k + 1i32)));__o9.Aa = (*(*r.Along.p()).at(k));__o9.Ab = (*(*r.Along.p()).at((k + 1i32)));__o9 }));
}
k += 1;
}
}
}
ri += 1;
}
}
put_in(&raw mut (*this._segs.p()), shared_in(this), segs.ToArray());
{
let mut i: i32 = 0i32;
'l14: while i < (*this._segs.p()).Length() {
IslandHydrology_Seg::Reach((*this._segs.p()).at(i));
i += 1;
}
}
put_in(&raw mut (*this._falls.p()), shared_in(this), (*this.Falls.p()).ToArray());
(*this._bSize.p()) = ((*this.Cell.p()) * 2f64);
(*this._bn.p()) = m::f64_i32((((((*this.N.p()) as f64) * (*this.Cell.p())) / (*this._bSize.p())).ceil()));
let mut counts: Arr<i32> = Arr::<i32>::new((((*this._bn.p()) * (*this._bn.p())) + 1i32));
#[inline]
unsafe fn Range(this: &IslandHydrology, s_: *mut IslandHydrology_Seg, x0: *mut i32, x1: *mut i32, z0: *mut i32, z1: *mut i32) {
let mut pad: f64 = (((m::maxf(((*s_).Ha), ((*s_).Hb)) as f64) * 5.6f64) + 240f64);
(*x0) = m::maxi(0i32, m::f64_i32((((m::mind(((*s_).Ax), ((*s_).Bx)) - pad) - (*this.X0.p())) / (*this._bSize.p()))));
(*x1) = m::mini(((*this._bn.p()) - 1i32), m::f64_i32((((m::maxd(((*s_).Ax), ((*s_).Bx)) + pad) - (*this.X0.p())) / (*this._bSize.p()))));
(*z0) = m::maxi(0i32, m::f64_i32((((m::mind(((*s_).Az), ((*s_).Bz)) - pad) - (*this.Z0.p())) / (*this._bSize.p()))));
(*z1) = m::mini(((*this._bn.p()) - 1i32), m::f64_i32((((m::maxd(((*s_).Az), ((*s_).Bz)) + pad) - (*this.Z0.p())) / (*this._bSize.p()))));
}
{
let mut i: i32 = 0i32;
'l15: while i < (*this._segs.p()).Length() {
{
let mut x0: i32 = zero::<i32>();
let mut x1: i32 = zero::<i32>();
let mut z0: i32 = zero::<i32>();
let mut z1: i32 = zero::<i32>();
Range(this, (*this._segs.p()).at(i), (&raw const x0).cast_mut(), (&raw const x1).cast_mut(), (&raw const z0).cast_mut(), (&raw const z1).cast_mut());
{
let mut z: i32 = z0;
'l16: while z <= z1 {
{
{
let mut x: i32 = x0;
'l17: while x <= x1 {
(*counts.at(((z * (*this._bn.p())) + x))) += 1;
x += 1;
}
}
}
z += 1;
}
}
}
i += 1;
}
}
let mut start: Arr<i32> = Arr::<i32>::new((((*this._bn.p()) * (*this._bn.p())) + 1i32));
{
let mut b: i32 = 0i32;
'l18: while b < ((*this._bn.p()) * (*this._bn.p())) {
(*start.at((b + 1i32))) = ((*start.at(b)) + (*counts.at(b)));
b += 1;
}
}
let mut fill: Arr<i32> = start.Clone_();
let mut items: Arr<i32> = Arr::<i32>::new((*start.at(((*this._bn.p()) * (*this._bn.p())))));
{
let mut i: i32 = 0i32;
'l19: while i < (*this._segs.p()).Length() {
{
let mut x0: i32 = zero::<i32>();
let mut x1: i32 = zero::<i32>();
let mut z0: i32 = zero::<i32>();
let mut z1: i32 = zero::<i32>();
Range(this, (*this._segs.p()).at(i), (&raw const x0).cast_mut(), (&raw const x1).cast_mut(), (&raw const z0).cast_mut(), (&raw const z1).cast_mut());
{
let mut z: i32 = z0;
'l20: while z <= z1 {
{
{
let mut x: i32 = x0;
'l21: while x <= x1 {
{
{ let __a22 = &items; let __a22i = { let __i23 = (*fill.at(((z * (*this._bn.p())) + x))); (*fill.at(((z * (*this._bn.p())) + x))) = __i23 + 1; __i23 }; let __a22v = i; *__a22.at(__a22i) = __a22v; }
}
x += 1;
}
}
}
z += 1;
}
}
}
i += 1;
}
}
put_in(&raw mut (*this._bItems.p()), shared_in(this), items.clone());
put_in(&raw mut (*this._bStart.p()), shared_in(this), start.clone());
}
}
/// Hydrology.cs:3474
pub struct HydrologySystem {}

/// Hydrology.cs:3476
pub static HydrologySystem_Enabled: F<bool> = F::new(false);
/// Hydrology.cs:3478
pub static HydrologySystem_Version: F<i32> = F::new(0);
/// Hydrology.cs:3481
pub static HydrologySystem_Completed: Lazy<CQueue<Ref<IslandHydrology>>> = Lazy::new(|| unsafe { CQueueV::<Ref<IslandHydrology>>::new() });
/// Hydrology.cs:3482
pub static HydrologySystem_Done: Lazy<CDict<(i32, i32), Ref<IslandHydrology>>> = Lazy::new(|| unsafe { CDictV::<(i32, i32), Ref<IslandHydrology>>::new() });
/// Hydrology.cs:3483
pub static HydrologySystem_Lock: Lazy<Object> = Lazy::new(|| unsafe { ObjectV::new() });
/// Hydrology.cs:3484
pub static HydrologySystem_Queue: Lazy<List<Ref<TerrainSampler_CellIsland>>> = Lazy::new(|| unsafe { ListV::<Ref<TerrainSampler_CellIsland>>::new() });
/// Hydrology.cs:3489
pub static HydrologySystem_Requested: Lazy<Dict<(i32, i32), i32>> = Lazy::new(|| unsafe { DictV::<(i32, i32), i32>::new() });
impl HydrologySystem {
/// Hydrology.cs:3507
#[inline]
pub unsafe fn Reset(enabled: bool) {
{
let __g = lock_ref(&(*HydrologySystem_Lock.p()));
(*HydrologySystem_Version.p()) += 1;
(*HydrologySystem_Enabled.p()) = enabled;
(*HydrologySystem_Queue.p()).Clear();
(*HydrologySystem_Requested.p()).Clear();
(*HydrologySystem_Done.p()).Clear();
'l1: while (*HydrologySystem_Completed.p()).TryDequeue((&mut zero::<Ref<IslandHydrology>>() as *mut _)) {
}
}
}
/// Hydrology.cs:3522
#[inline]
pub unsafe fn IsStale(isl: &Ref<TerrainSampler_CellIsland>) -> bool {
((*(*isl).Epoch.p()) != TerrainSampler::get_Epoch())
}
/// Hydrology.cs:3525
#[inline]
pub unsafe fn ThrowIfStale(isl: &Ref<TerrainSampler_CellIsland>) {
if HydrologySystem::IsStale(isl) {
terraforge_rt::par::rethrow(Exception { kind: "StaleWorldException", message: String::new() });
}
}
}
/// Hydrology.cs:3533 [ThreadStatic]
pub static HydrologySystem__staged: PerThread<Ref<IslandHydrology>> = PerThread::new(|| { thread_local!(static X: F<Ref<IslandHydrology>> = const { F::new(unsafe { std::mem::zeroed() }) }); X.with(|x| x.p()) });
/// Hydrology.cs:3534 [ThreadStatic]
pub static HydrologySystem__stagedGx: PerThread<i32> = PerThread::new(|| { thread_local!(static X: F<i32> = const { F::new(0) }); X.with(|x| x.p()) });
/// Hydrology.cs:3534 [ThreadStatic]
pub static HydrologySystem__stagedGz: PerThread<i32> = PerThread::new(|| { thread_local!(static X: F<i32> = const { F::new(0) }); X.with(|x| x.p()) });
impl HydrologySystem {
/// Hydrology.cs:3536
#[inline]
pub unsafe fn Stage(hy: &Ref<IslandHydrology>, isl: &Ref<TerrainSampler_CellIsland>) {
(*HydrologySystem__staged.p()) = (*hy).clone();
(*HydrologySystem__stagedGx.p()) = (*(*isl).Gx.p());
(*HydrologySystem__stagedGz.p()) = (*(*isl).Gz.p());
}
/// Hydrology.cs:3537
#[inline]
pub unsafe fn Unstage() {
(*HydrologySystem__staged.p()) = zero::<Ref<IslandHydrology>>();
}
/// Hydrology.cs:3576
#[inline]
pub unsafe fn WillHaveHydrology(isl: &Ref<TerrainSampler_CellIsland>) -> bool {
((*HydrologySystem_Enabled.p()) && ((*(*isl).RadiusWorld.p()) >= 900f64))
}
/// Hydrology.cs:3626
#[inline]
pub unsafe fn Get(gx: i32, gz: i32) -> Ref<IslandHydrology> {
let mut h: Ref<IslandHydrology> = zero::<Ref<IslandHydrology>>();
return (if (*HydrologySystem_Done.p()).TryGetValue(&(gx, gz), (&raw const h).cast_mut()) { h.clone() } else { zero::<Ref<IslandHydrology>>() });

unreachable!()
}
/// Hydrology.cs:3773
#[inline]
pub unsafe fn SnowLine(x: f64, z: f64) -> f32 {
let mut t: f32 = TerrainSampler::ValueNoiseD((x / 260000f64), (z / 260000f64), 97u32);
let mut tropical: f32 = TerrainSampler::SmoothStepF(0.35f32, 0.7f32, t);
let mut d: f64 = ((x * x) + (z * z)).sqrt();
tropical *= TerrainSampler::SmoothStepF(60000f32, 160000f32, (d as f32));
return (2300f32 + (tropical * 2600f32));

unreachable!()
}
}
