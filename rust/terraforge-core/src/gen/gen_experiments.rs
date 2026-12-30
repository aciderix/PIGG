//! Logic/GenExperiments.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// GenExperiments.cs:16
pub struct GenExperiments {}

/// GenExperiments.cs:18
pub static GenExperiments_Flags: Lazy<Str> = Lazy::new(|| unsafe { { let __c1 = terraforge_rt::par::GetEnvironmentVariable(&s!("TD_GEN")); if __c1.is_null() { s!("") } else { __c1 } } });
/// GenExperiments.cs:19
pub static GenExperiments_Ravines: Lazy<bool> = Lazy::new(|| unsafe { (!((*GenExperiments_Flags.p()).Contains(&s!("noravines")))) });
/// GenExperiments.cs:20
pub static GenExperiments_Coasts: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("coasts")) });
/// GenExperiments.cs:23
pub static GenExperiments_Cliffs: Lazy<bool> = Lazy::new(|| unsafe { ((!((*GenExperiments_Flags.p()).Contains(&s!("nocliffs")))) && (!((*GenExperiments_Flags.p()).Contains(&s!("ref"))))) });
/// GenExperiments.cs:24
pub static GenExperiments_Gorges: Lazy<bool> = Lazy::new(|| unsafe { ((!((*GenExperiments_Flags.p()).Contains(&s!("nogorges")))) && (!((*GenExperiments_Flags.p()).Contains(&s!("ref"))))) });
/// GenExperiments.cs:26
pub static GenExperiments_Bowls: Lazy<bool> = Lazy::new(|| unsafe { (((*GenExperiments_Cliffs.p()) && (!((*GenExperiments_Flags.p()).Contains(&s!("nobowls"))))) && (!((*GenExperiments_Flags.p()).Contains(&s!("geo"))))) });
/// GenExperiments.cs:30
pub static GenExperiments_Geo: Lazy<bool> = Lazy::new(|| unsafe { ((*GenExperiments_Cliffs.p()) && (*GenExperiments_Flags.p()).Contains(&s!("geo"))) });
/// GenExperiments.cs:31
pub static GenExperiments_RavinesNoFade: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("ravnofade")) });
/// GenExperiments.cs:33
pub static GenExperiments_NoScree: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("noscree")) });
/// GenExperiments.cs:34
pub static GenExperiments_NoGully: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("nogully")) });
/// GenExperiments.cs:35
pub static GenExperiments_Any: Lazy<bool> = Lazy::new(|| unsafe { (((*GenExperiments_Ravines.p()) || (*GenExperiments_Coasts.p())) || (*GenExperiments_Cliffs.p())) });
/// GenExperiments.cs:40
pub static GenExperiments_Valleys: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("vallees")) });
/// GenExperiments.cs:41
pub static GenExperiments_Ridges: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("cretes")) });
/// GenExperiments.cs:42
pub static GenExperiments_Elongate: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("allonge")) });
/// GenExperiments.cs:44
pub static GenExperiments_Grain: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("grain")) });
/// GenExperiments.cs:47
pub static GenExperiments_OldFalls: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("chutesvieilles")) });
/// GenExperiments.cs:56
pub static GenExperiments_Squelette: Lazy<bool> = Lazy::new(|| unsafe { ((((((*GenExperiments_Flags.p()).Contains(&s!("squelette")) || (*GenExperiments_Flags.p()).Contains(&s!("decoupe"))) || (*GenExperiments_Flags.p()).Contains(&s!("spectacle"))) || (*GenExperiments_Flags.p()).Contains(&s!("jeureel"))) || (*GenExperiments_Flags.p()).Contains(&s!("piste2"))) || (*GenExperiments_Flags.p()).Contains(&s!("piste3"))) });
/// GenExperiments.cs:62
pub static GenExperiments_Decoupe: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("decoupe")) });
/// GenExperiments.cs:68
pub static GenExperiments_Spectacle: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("spectacle")) });
/// GenExperiments.cs:73
pub static GenExperiments_JeuReel: Lazy<bool> = Lazy::new(|| unsafe { (*GenExperiments_Flags.p()).Contains(&s!("jeureel")) });
/// GenExperiments.cs:81
pub static GenExperiments_Piste: Lazy<i32> = Lazy::new(|| unsafe { GenExperiments::FlagPiste() });
impl GenExperiments {
/// GenExperiments.cs:82
#[inline]
pub unsafe fn FlagPiste() -> i32 {
{
let mut k: i32 = 3i32;
'l1: while k >= 1i32 {
{
if (*GenExperiments_Flags.p()).Contains(&({ let mut __s = String::new(); __s.push_str("piste"); Fmt::fmt_(&k, "", &mut __s); Str::new(&__s) })) {
return k;
}
}
k -= 1;
}
}
return 0i32;

unreachable!()
}
/// GenExperiments.cs:99
#[inline]
pub unsafe fn get_HydroKey() -> Str {
{ let mut __s = String::new(); Fmt::fmt_(&(if (*OrographicRain_On.p()) { s!("_pluie") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Valleys.p()) { s!("_vallees2") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Ridges.p()) { s!("_cretes") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Elongate.p()) { s!("_allonge") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Grain.p()) { s!("_grain") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_OldFalls.p()) { s!("_chutesvieilles") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Squelette.p()) { s!("_squelette2") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Decoupe.p()) { s!("_decoupe") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Spectacle.p()) { s!("_spectacle") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_JeuReel.p()) { s!("_jeureel") } else { s!("") }), "", &mut __s); Fmt::fmt_(&(if (*GenExperiments_Piste.p()) > 0i32 { { let mut __s = String::new(); __s.push_str("_"); Fmt::fmt_(&GenExperiments::PisteTag((*GenExperiments_Piste.p())), "", &mut __s); Str::new(&__s) } } else { s!("") }), "", &mut __s); Str::new(&__s) }
}
/// GenExperiments.cs:107
#[inline]
pub unsafe fn PisteTag(piste: i32) -> Str {
(if piste == 2i32 { s!("piste2r3") } else { { let mut __s = String::new(); __s.push_str("piste"); Fmt::fmt_(&piste, "", &mut __s); Str::new(&__s) } })
}
/// GenExperiments.cs:109
#[inline]
pub unsafe fn get_CacheKey() -> Str {
{ let mut __s = String::new(); Fmt::fmt_(&(if (*GenExperiments_Flags.p()).Length() == 0i32 { s!("") } else { { let mut __s = String::new(); __s.push_str("_x"); Fmt::fmt_(&(((*GenExperiments_Flags.p()).Replace(&s!(","), &s!(""))).Replace(&s!(" "), &s!(""))), "", &mut __s); Str::new(&__s) } }), "", &mut __s); Fmt::fmt_(&(if (*IslandHydrology_TrialRivers.p()) { s!("_bwb") } else { s!("") }), "", &mut __s); Str::new(&__s) }
}
/// GenExperiments.cs:113
#[inline]
pub unsafe fn ApplyCoasts(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32) -> f32 {
let mut gx: f32 = zero::<f32>();
let mut gz: f32 = zero::<f32>();
if (!(*GenExperiments_Coasts.p())) || (!IslandHydrology::GridGradient(&*(*hy), x, z, (&raw const gx).cast_mut(), (&raw const gz).cast_mut())) {
return h;
}
return GenExperiments::Coast(hy, x, z, h, gx, gz);

unreachable!()
}
/// GenExperiments.cs:124
#[inline]
pub unsafe fn RavinesFaded(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32, riverKeep: f32) -> f32 {
let mut gx: f32 = zero::<f32>();
let mut gz: f32 = zero::<f32>();
if (!(*GenExperiments_Ravines.p())) || (!IslandHydrology::GridGradient(&*(*hy), x, z, (&raw const gx).cast_mut(), (&raw const gz).cast_mut())) {
return 0f32;
}
let mut fade: f32 = (if (*GenExperiments_RavinesNoFade.p()) { 1f32 } else { riverKeep });
if fade <= 0f32 {
return 0f32;
}
return (GenExperiments::RavineOffset(hy, x, z, h, gx, gz) * fade);

unreachable!()
}
}
/// GenExperiments.cs:135
pub static GenExperiments_Octaves: Lazy<Arr<(f32, f32)>> = Lazy::new(|| unsafe { Arr::<(f32, f32)>::of([(260f32, 16f32), (95f32, 4.5f32), (34f32, 1.3f32)]) });
impl GenExperiments {
/// GenExperiments.cs:161
pub unsafe fn RavineOffset(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32, gx: f32, gz: f32) -> f32 {
let mut hAmp: f32 = GenExperiments::SmoothStep(8f32, 80f32, h);
if hAmp <= 0f32 {
return 0f32;
}
let mut total: f32 = 0f32;
let mut bendX: f32 = 0f32;
let mut bendZ: f32 = 0f32;
let mut amp: f32 = 0f32;
let mut o: u32 = 0u32;
{
let __a1 = &(*GenExperiments_Octaves.p());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut L: f32 = (*__x1).0;
let mut A: f32 = (*__x1).1;

let mut sinPh: f32 = zero::<f32>();
let mut ax: f32 = zero::<f32>();
let mut az: f32 = zero::<f32>();
let mut sl: f32 = zero::<f32>();
let mut v: f32 = GenExperiments::Stripes_2(hy, x, z, L, bendX, bendZ, (1301u32 + o), (&raw const sinPh).cast_mut(), (&raw const ax).cast_mut(), (&raw const az).cast_mut(), (&raw const sl).cast_mut());
if ({ let __i2 = o; o = __i2 + 1; __i2 }) == 0u32 {
amp = (GenExperiments::SmoothStep(0.12f32, 0.55f32, sl) * hAmp);
if amp <= 0f32 {
return 0f32;
}
}
let mut prof: f32 = (if v > 0f32 { m::powf(v, 0.8f32) } else { (-m::powf((-v), 1.35f32)) });
total += prof * A;
bendX = ((ax * sinPh) * 0.6f32);
bendZ = ((az * sinPh) * 0.6f32);
}
}
return (total * amp);

unreachable!()
}
/// GenExperiments.cs:189
#[inline]
pub unsafe fn DownhillStripes(hy: &Ref<IslandHydrology>, x: f64, z: f64, L: f32, seed: u32) -> f32 {
GenExperiments::Stripes(hy, x, z, L, 0f32, 0f32, seed, (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _), (&mut zero::<f32>() as *mut _))
}
/// GenExperiments.cs:201
#[inline]
pub unsafe fn Stripes(hy: &Ref<IslandHydrology>, x: f64, z: f64, L: f32, bendX: f32, bendZ: f32, seed: u32, sinPh: *mut f32, ax: *mut f32, az: *mut f32) -> f32 {
GenExperiments::Stripes_2(hy, x, z, L, bendX, bendZ, seed, sinPh, ax, az, (&mut zero::<f32>() as *mut _))
}
}
/// GenExperiments.cs:207
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GenExperiments_StripeCell {
pub Cx: i64,
pub Cz: i64,
pub Seed: u32,
pub L: f32,
pub Run: i32,
pub Known: bool,
pub Ok: bool,
pub Px: f64,
pub Pz: f64,
pub Sg: f64,
pub Sgx: f32,
pub Sgz: f32,
pub Flat: f32,
pub Turn: f32,
}
impl Val for GenExperiments_StripeCell {
const PLAIN: bool = true;
}
impl GenExperiments_StripeCell {
pub unsafe fn make() -> GenExperiments_StripeCell {
let mut __o: GenExperiments_StripeCell = zero();
__o
}
}

/// GenExperiments.cs:218 [ThreadStatic]
pub static GenExperiments__stripes: PerThread<Arr<GenExperiments_StripeCell>> = PerThread::new(|| { thread_local!(static X: F<Arr<GenExperiments_StripeCell>> = const { F::new(Arr::NULL) }); X.with(|x| x.p()) });
/// GenExperiments.cs:219 [ThreadStatic]
pub static GenExperiments__stripesOf: PerThread<Arr<f32>> = PerThread::new(|| { thread_local!(static X: F<Arr<f32>> = const { F::new(Arr::NULL) }); X.with(|x| x.p()) });
/// GenExperiments.cs:220 [ThreadStatic]
pub static GenExperiments__stripesRun: PerThread<i32> = PerThread::new(|| { thread_local!(static X: F<i32> = const { F::new(0) }); X.with(|x| x.p()) });
impl GenExperiments {
/// GenExperiments.cs:223
pub unsafe fn Stripes_2(hy: &Ref<IslandHydrology>, x: f64, z: f64, L: f32, bendX: f32, bendZ: f32, seed: u32, sinPh: *mut f32, ax: *mut f32, az: *mut f32, slope: *mut f32) -> f32 {
let mut fx: f64 = (x / (L as f64));
let mut fz: f64 = (z / (L as f64));
let mut ix: i64 = m::f64_i64((fx.floor()));
let mut iz: i64 = m::f64_i64((fz.floor()));
let mut sc: f64 = 0f64;
let mut ss: f64 = 0f64;
let mut axs: f64 = 0f64;
let mut azs: f64 = 0f64;
let mut wsum: f64 = 0f64;
let mut slw: f64 = 0f64;
let mut sls: f64 = 0f64;
let mut R2: f64 = 1.3224999999999998f64;
let mut invL2: f64 = (1f64 / (((L * L) as f64) * 1.3224999999999998f64));
let mut kept: Arr<GenExperiments_StripeCell> = { if (*GenExperiments__stripes.p()).is_null() { (*GenExperiments__stripes.p()) = Arr::<GenExperiments_StripeCell>::new(512i32); } (*GenExperiments__stripes.p()).clone() };
if (*GenExperiments__stripesOf.p()) != (*(*hy).Height.p()) {
(*GenExperiments__stripesOf.p()) = (*(*hy).Height.p()).clone();
(*GenExperiments__stripesRun.p()) += 1;
}
let mut run: i32 = (*GenExperiments__stripesRun.p());
{
let mut j: i32 = (-1i32);
'l1: while j <= 1i32 {
{
{
let mut i: i32 = (-1i32);
'l2: while i <= 1i32 {
'c2: {
let mut cx: i64 = (ix + (i as i64));
let mut cz: i64 = (iz + (j as i64));
let mut c: *mut GenExperiments_StripeCell = kept.at(((((((cx as u64) * 31u64) + ((cz as u64) * 1031u64)) + ((seed as u64) * 97u64)) % 512u64) as i32));
if (((((*c).Cx != cx) || ((*c).Cz != cz)) || ((*c).Seed != seed)) || ((*c).L != L)) || ((*c).Run != run) {
let mut r1: f32 = GenExperiments::Hash(cx, cz, seed);
let mut r2: f32 = GenExperiments::Hash(cx, cz, (seed + 17u32));
(*c) = { let mut __o3 = zero::<GenExperiments_StripeCell>(); __o3.Cx = cx;__o3.Cz = cz;__o3.Seed = seed;__o3.L = L;__o3.Run = run;__o3.Px = ((((cx as f64) + 0.3f64) + (0.4f64 * (r1 as f64))) * (L as f64));__o3.Pz = ((((cz as f64) + 0.3f64) + (0.4f64 * (r2 as f64))) * (L as f64));__o3 };
}
let mut dx: f64 = (x - (*c).Px);
let mut dz: f64 = (z - (*c).Pz);
let mut q: f64 = (((dx * dx) + (dz * dz)) * invL2);
if q >= 1f64 {
break 'c2;
}
let mut w: f64 = (((1f64 - q) * (1f64 - q)) * (1f64 - q));
if !((*c).Known) {
(*c).Known = true;
(*c).Ok = IslandHydrology::GridSlope(&*(*hy), (*c).Px, (*c).Pz, (&raw const (*c).Sgx).cast_mut(), (&raw const (*c).Sgz).cast_mut());
(*c).Sg = ((((*c).Sgx * (*c).Sgx) + ((*c).Sgz * (*c).Sgz)) as f64).sqrt();
(*c).Flat = GenExperiments::SmoothStep(0f32, 0.02f32, (((*c).Sg) as f32));
(*c).Turn = GenExperiments::Hash(cx, cz, (seed + 31u32));
}
if !((*c).Ok) {
break 'c2;
}
let mut sg: f64 = (*c).Sg;
slw += w;
sls += w * sg;
let mut dlx: f64 = (((-((*c).Sgx)) as f64) + ((bendX as f64) * sg));
let mut dlz: f64 = (((-((*c).Sgz)) as f64) + ((bendZ as f64) * sg));
let mut dl: f64 = ((dlx * dlx) + (dlz * dlz)).sqrt();
if dl < 1E-06f64 {
break 'c2;
}
w *= ((*c).Flat) as f64;
dlx /= dl;
dlz /= dl;
let mut acx: f64 = (-dlz);
let mut acz: f64 = dlx;
let mut ph: f64 = (6.283185307179586f64 * ((((dx * acx) + (dz * acz)) / (L as f64)) + (((*c).Turn) as f64)));
sc += w * m::cos(ph);
ss += w * m::sin(ph);
axs += w * acx;
azs += w * acz;
wsum += w;
}
i += 1;
}
}
}
j += 1;
}
}
(*slope) = (if slw > 1E-12f64 { ((sls / slw) as f32) } else { 0f32 });
let mut mag: f64 = m::maxd((((sc * sc) + (ss * ss)).sqrt()), (0.5f64 * wsum));
if mag < 1E-09f64 {
(*sinPh) = 0f32;
(*ax) = { let __v4 = 0f32; (*az) = __v4; __v4 };
return 0f32;
}
(*sinPh) = ((ss / mag) as f32);
let mut an: f64 = m::maxd((((axs * axs) + (azs * azs)).sqrt()), (0.5f64 * wsum));
(*ax) = ((axs / an) as f32);
(*az) = ((azs / an) as f32);
return ((sc / mag) as f32);

unreachable!()
}
/// GenExperiments.cs:290
pub unsafe fn MouthShelter(hy: &Ref<IslandHydrology>, x: f64, z: f64) -> f32 {
let mut mouths: Arr<(f64, f64)> = (*(*hy).SeaMouths.p()).clone();
if (mouths.is_null()) {
let mut list: List<(f64, f64)> = ListV::<(f64, f64)>::new();
{
let __a1 = &(*(*hy).Rivers.p());
let mut __i1 = 0i32;
'l1: while __i1 < __a1.Count() {
let __x1 = __a1.at(__i1);
__i1 += 1;
let mut r: Ref<RiverLine> = (*__x1).clone();
if ((!(*r.ToSea.p())) || (*r.Still.p())) || (RiverLine::get_Count(&*r) < 2i32) {
continue 'l1;
}
let mut k: i32 = (RiverLine::get_Count(&*r) - 1i32);
'l2: while (k > 0i32) && ((*(*r.W.p()).at(k)) < 0.5f32) {
k -= 1;
}
list.Add(((*(*r.X.p()).at(k)), (*(*r.Z.p()).at(k))));
}
}
put_in(&raw mut (*(*hy).SeaMouths.p()), (*hy).is_shared(), { let __v3 = list.ToArray(); mouths = __v3.clone(); __v3 });
}
let mut best: f64 = f64::MAX;
{
let __a4 = &(mouths.clone());
let __n4 = __a4.Length();
let mut __i4 = 0i32;
'l4: while __i4 < __n4 {
let __x4 = __a4.ptr().add(__i4 as usize);
__i4 += 1;
let mut mx: f64 = (*__x4).0;
let mut mz: f64 = (*__x4).1;

let mut d: f64 = (((mx - x) * (mx - x)) + ((mz - z) * (mz - z)));
if d < best {
best = d;
}
}
}
return (1f32 - GenExperiments::SmoothStep(500f32, 900f32, ((best.sqrt()) as f32)));

unreachable!()
}
/// GenExperiments.cs:314
pub unsafe fn Coast(hy: &Ref<IslandHydrology>, x: f64, z: f64, h: f32, gx: f32, gz: f32) -> f32 {
if (h > 200f32) || (h < (-24f32)) {
return h;
}
let mut gl: f32 = ((gx * gx) + (gz * gz)).sqrt();
if gl < 0.0001f32 {
return h;
}
let mut sx: f32 = ((-gx) / gl);
let mut sz: f32 = ((-gz) / gl);
let mut defined: f32 = GenExperiments::SmoothStep(0.004f32, 0.03f32, gl);
if defined <= 0f32 {
return h;
}
let mut exposure: f32 = ((sx * 0.93f32) + (sz * 0.37f32));
let mut headland: f32 = (((TerrainSampler::ValueNoiseD((x / 1700f64), (z / 1700f64), 711u32) * 0.55f32) + (TerrainSampler::ValueNoiseD((x / 620f64), (z / 620f64), 713u32) * 0.3f32)) + (TerrainSampler::ValueNoiseD((x / 230f64), (z / 230f64), 715u32) * 0.15f32));
let mut cliff: f32 = GenExperiments::SmoothStep(0.15f32, 0.45f32, (((exposure * 0.5f32) + ((headland - 0.5f32) * 2.2f32)) + 0.1f32));
let mut cove: f32 = TerrainSampler::ValueNoiseD((x / 380f64), (z / 380f64), 719u32);
cliff *= 1f32 - GenExperiments::SmoothStep(0.6f32, 0.78f32, cove);
if cliff <= 0f32 {
return h;
}
{ let __o2 = cliff; let __r3 = ((1f32 - GenExperiments::MouthShelter(hy, x, z)) * defined); cliff = __o2 * __r3; }
if cliff <= 0f32 {
return h;
}
let mut hc: f32 = ((14f32 + (44f32 * TerrainSampler::ValueNoiseD((x / 2600f64), (z / 2600f64), 717u32))) * (0.55f32 + (0.45f32 * cliff)));
if h > 0f32 {
let mut lift: f32 = ((hc * GenExperiments::SmoothStep(0.25f32, 0.9f32, h)) * (1f32 - GenExperiments::SmoothStep(hc, (hc * 3.5f32), h)));
let mut rubble: f32 = (if h < 0.6f32 { (((TerrainSampler::ValueNoiseD((x / 3f64), (z / 3f64), 733u32) - 0.35f32) * 0.9f32) * (1f32 - (h / 0.6f32))) } else { 0f32 });
return (h + ((lift + m::maxf(rubble, 0f32)) * cliff));
}
if cliff < 0.35f32 {
return h;
}
let mut sh: f32 = zero::<f32>();
let mut st: f32 = GenExperiments::SeaStack(x, z, (&raw const sh).cast_mut());
if st > 0f32 {
return (h + (((((hc * sh) - h) * st) * GenExperiments::SmoothStep(0.35f32, 0.7f32, cliff)) * GenExperiments::SmoothStep((-24f32), (-3f32), h)));
}
return h;

unreachable!()
}
/// GenExperiments.cs:351
pub unsafe fn SeaStack(x: f64, z: f64, heightFactor: *mut f32) -> f32 {
let mut C: f64 = 130f64;
let mut ix: i64 = m::f64_i64(((x / 130f64).floor()));
let mut iz: i64 = m::f64_i64(((z / 130f64).floor()));
let mut best: f32 = 0f32;
(*heightFactor) = 0.6f32;
{
let mut j: i32 = (-1i32);
'l1: while j <= 1i32 {
{
{
let mut i: i32 = (-1i32);
'l2: while i <= 1i32 {
'c2: {
let mut cx: i64 = (ix + (i as i64));
let mut cz: i64 = (iz + (j as i64));
if GenExperiments::Hash(cx, cz, 721u32) > 0.42f32 {
break 'c2;
}
let mut px: f64 = ((((cx as f64) + 0.2f64) + (0.6f64 * (GenExperiments::Hash(cx, cz, 723u32) as f64))) * 130f64);
let mut pz: f64 = ((((cz as f64) + 0.2f64) + (0.6f64 * (GenExperiments::Hash(cx, cz, 727u32) as f64))) * 130f64);
let mut r: f32 = (6f32 + (12f32 * GenExperiments::Hash(cx, cz, 729u32)));
let mut d: f64 = (((x - px) * (x - px)) + ((z - pz) * (z - pz))).sqrt();
let mut wob: f32 = (0.8f32 + (0.4f32 * TerrainSampler::ValueNoiseD((x / 5f64), (z / 5f64), 731u32)));
let mut m_: f32 = (1f32 - GenExperiments::SmoothStep(((r * 0.6f32) * wob), (r * wob), (d as f32)));
if m_ > best {
best = m_;
(*heightFactor) = (0.45f32 + (0.45f32 * GenExperiments::Hash(cx, cz, 737u32)));
}
}
i += 1;
}
}
}
j += 1;
}
}
return best;

unreachable!()
}
/// GenExperiments.cs:374
#[inline]
pub unsafe fn SmoothStep(a: f32, b: f32, v: f32) -> f32 {
let mut t: f32 = m::clampf(((v - a) / (b - a)), 0f32, 1f32);
return ((t * t) * (3f32 - (2f32 * t)));

unreachable!()
}
/// GenExperiments.cs:380
#[inline]
pub unsafe fn Hash(x: i64, z: i64, seed: u32) -> f32 {
{
let mut h: u64 = ((((x as u64) * 11400714819323198485u64) ^ ((z as u64) * 14029467366897019727u64)) ^ ((seed as u64) * 1609587929392839161u64));
h ^= h >> 31i32;
h *= 13787848793156543929u64;
h ^= h >> 29i32;
return (((h >> 40i32) as f32) / 16777216f32);
}

unreachable!()
}
}
