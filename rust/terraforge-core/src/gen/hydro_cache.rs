//! Logic/HydroCache.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// HydroCache.cs:15
pub struct HydroCache {}

/// HydroCache.cs:17
pub static HydroCache_Dir: F<Str> = F::new(Str::NULL);
impl HydroCache {
/// HydroCache.cs:32
#[inline]
pub unsafe fn PathFor(isl: &Ref<TerrainSampler_CellIsland>) -> Str {
if ((*HydroCache_Dir.p()).is_null()) {
return zero::<Str>();
}
let mut s_: WorldSeed = IslandSystem::GetCurrentSeed();
let mut key: Str = { let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); Fmt::fmt_(&((s_.x).to_bits() as i32), "x8", &mut __s); Fmt::fmt_(&((s_.y).to_bits() as i32), "x8", &mut __s); __s.push_str("_"); Fmt::fmt_(&(*(*isl).Gx.p()), "", &mut __s); __s.push_str("_"); Fmt::fmt_(&(*(*isl).Gz.p()), "", &mut __s); __s.push_str("_");  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); Fmt::fmt_(&((*TerrainSampler_HScale.p()).to_bits() as i32), "x8", &mut __s); Fmt::fmt_(&((*TerrainSampler_VScale.p()).to_bits() as i32), "x8", &mut __s); __s.push_str("_"); Fmt::fmt_(&(*IslandSystem_ParamsHash.p()), "", &mut __s); __s.push_str("_"); __s.push_str("hydro-23"); __s.push_str("_"); Fmt::fmt_(&HydroCache::ReliefPrint(isl), "", &mut __s);  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&GenExperiments::get_HydroKey(), "", &mut __s); Str::new(&__s) };
return terraforge_rt::io::file::Combine(&((*HydroCache_Dir.p()).clone()), &({ let mut __s = String::new(); Fmt::fmt_(&key, "", &mut __s); __s.push_str(".bin"); Str::new(&__s) }));

unreachable!()
}
/// HydroCache.cs:43
pub unsafe fn ReliefPrint(isl: &Ref<TerrainSampler_CellIsland>) -> Str {
let mut r: f64 = ((*(*isl).RadiusWorld.p()) * 0.5f64);
let mut f: Ref<TerrainSampler_Field> = TerrainSampler::GetField(((*(*isl).CenterX.p()) - r), ((*(*isl).CenterZ.p()) - r), ((*(*isl).CenterX.p()) + r), ((*(*isl).CenterZ.p()) + r));
let mut hsh: u64 = 1469598103934665603u64;
{
let mut j: i32 = (-1i32);
'l1: while j <= 1i32 {
{
{
let mut i: i32 = (-1i32);
'l2: while i <= 1i32 {
{
let mut v: f32 = TerrainSampler::SampleHydroBase(&f, ((*(*isl).CenterX.p()) + (((i as f64) * r) * 0.9f64)), ((*(*isl).CenterZ.p()) + (((j as f64) * r) * 0.7f64)), (&mut zero::<i32>() as *mut _));
let mut q: i64 = m::f64_i64((((v as f64) * 100f64).round_ties_even()));
{
hsh = ((hsh ^ (q as u64)) * 1099511628211u64);
}
}
i += 1;
}
}
}
j += 1;
}
}
if !((*(*isl).Relief.p()).is_null()) {
hsh = ((hsh ^ SkeletonRelief::get_ContentHash(&*((*(*isl).Relief.p()).clone()))) * 1099511628211u64);
}
return to_str(&(hsh & 4294967295u64), "x8");

unreachable!()
}
}
/// HydroCache.cs:61
pub static HydroCache_NoLoad: Lazy<bool> = Lazy::new(|| unsafe { (terraforge_rt::par::GetEnvironmentVariable(&s!("TD_HYDRO_NOCACHE")) == s!("1")) });
impl HydroCache {
/// HydroCache.cs:63
pub unsafe fn TryLoad(isl: &Ref<TerrainSampler_CellIsland>, p: &Str) -> Ref<IslandHydrology> {
if ((((*HydroCache_Dir.p()).is_null())) || (*HydroCache_NoLoad.p())) || (((*p).is_null())) {
return zero::<Ref<IslandHydrology>>();
}
if !terraforge_rt::io::file::Exists(p) {
return zero::<Ref<IslandHydrology>>();
}
{
let mut __ret1: Ref<IslandHydrology> = zero();
match terraforge_rt::par::try_(|| -> i32 {
let mut fs: Stream = StreamV::OpenRead(p);
let __u2 = Using(fs.clone());
let mut gz: Stream = StreamV::gz_in(&fs);
let __u3 = Using(gz.clone());
let mut r: BinaryReader = BinaryReaderV::new(&StreamV::over(&gz));
let __u4 = Using(r.clone());
if r.ReadInt32() != 1213809731i32 {
{ __ret1 = zero::<Ref<IslandHydrology>>(); return 1i32; };
}
let mut hy: Ref<IslandHydrology> = { let mut __o5 = IslandHydrology::make(); (*__o5.Gx.p()) = r.ReadInt32();(*__o5.Gz.p()) = r.ReadInt32();__o5 };
if ((*hy.Gx.p()) != (*(*isl).Gx.p())) || ((*hy.Gz.p()) != (*(*isl).Gz.p())) {
{ __ret1 = zero::<Ref<IslandHydrology>>(); return 1i32; };
}
(*hy.HasFeatures.p()) = r.ReadBoolean();
(*hy.N.p()) = r.ReadInt32();
(*hy.X0.p()) = r.ReadDouble();
(*hy.Z0.p()) = r.ReadDouble();
(*hy.Cell.p()) = r.ReadDouble();
(*hy.SnowLine.p()) = r.ReadSingle();
(*hy.MaxHeight.p()) = r.ReadSingle();
put_in(&raw mut (*hy.Stats.p()), hy.is_shared(), { let mut __s = String::new(); __s.push_str("cache: "); Fmt::fmt_(&(r.ReadString()), "", &mut __s); Str::new(&__s) });
put_in(&raw mut (*hy.Delta.p()), hy.is_shared(), HydroCache::ReadFloats(&r));
put_in(&raw mut (*hy.Height.p()), hy.is_shared(), HydroCache::ReadFloats(&r));
put_in(&raw mut (*hy.LakeLevels.p()), hy.is_shared(), HydroCache::ReadFloats(&r));
put_in(&raw mut (*hy.Ice.p()), hy.is_shared(), HydroCache::ReadBytes(&r));
put_in(&raw mut (*hy.LakeNear.p()), hy.is_shared(), HydroCache::ReadBytes(&r));
let mut nl: i32 = r.ReadInt32();
if nl >= 0i32 {
put_in(&raw mut (*hy.Lake.p()), hy.is_shared(), Arr::<u16>::new(nl));
{
let mut i: i32 = 0i32;
'l6: while i < nl {
{
{ let __a7 = (*hy.Lake.p()).clone(); let __a7i = i; let __a7v = r.ReadUInt16(); *__a7.at(__a7i) = __a7v; }
}
i += 1;
}
}
}
let mut nr: i32 = r.ReadInt32();
{
let mut i: i32 = 0i32;
'l8: while i < nr {
{
let mut l: Ref<RiverLine> = { let mut __o9 = RiverLine::make(); (*__o9.X.p()) = HydroCache::ReadDoubles(&r);(*__o9.Z.p()) = HydroCache::ReadDoubles(&r);(*__o9.W.p()) = HydroCache::ReadFloats(&r);(*__o9.Width.p()) = HydroCache::ReadFloats(&r);(*__o9.Slope.p()) = HydroCache::ReadFloats(&r);(*__o9.Foam.p()) = HydroCache::ReadFloats(&r);(*__o9.Along.p()) = HydroCache::ReadFloats(&r);(*__o9.Braid.p()) = HydroCache::ReadFloats(&r);(*__o9.Curv.p()) = HydroCache::ReadFloats(&r);(*__o9.Still.p()) = r.ReadBoolean();(*__o9.JoinWidth.p()) = r.ReadSingle();(*__o9.SeaFade.p()) = r.ReadSingle();(*__o9.ToSea.p()) = r.ReadBoolean();__o9 };
put_in(&raw mut (*l.Bed.p()), l.is_shared(), HydroCache::ReadFloats(&r));
put_in(&raw mut (*l.Orig.p()), l.is_shared(), HydroCache::ReadFloats(&r));
put_in(&raw mut (*l.FallId.p()), l.is_shared(), HydroCache::ReadShorts(&r));
(*hy.Rivers.p()).Add((l.clone()));
}
i += 1;
}
}
let mut nm: i32 = r.ReadInt32();
{
let mut i: i32 = 0i32;
'l10: while i < nm {
{
(*hy.Mists.p()).Add(({ let mut __o11 = zero::<MistPoint>(); __o11.X = r.ReadDouble();__o11.Z = r.ReadDouble();__o11.Y = r.ReadSingle();__o11.Size = r.ReadSingle();__o11 }));
}
i += 1;
}
}
let mut nf: i32 = r.ReadInt32();
{
let mut i: i32 = 0i32;
'l12: while i < nf {
{
(*hy.Falls.p()).Add(({ let mut __o13 = zero::<Waterfall>(); __o13.LipX = r.ReadDouble();__o13.LipZ = r.ReadDouble();__o13.Tx = r.ReadDouble();__o13.Tz = r.ReadDouble();__o13.FootX = r.ReadDouble();__o13.FootZ = r.ReadDouble();__o13.PoolX = r.ReadDouble();__o13.PoolZ = r.ReadDouble();__o13.Top = r.ReadSingle();__o13.Bottom = r.ReadSingle();__o13.Width = r.ReadSingle();__o13.PoolR = r.ReadSingle();__o13.Reach = r.ReadSingle();__o13.Kind = r.ReadByte();__o13 }));
}
i += 1;
}
}
let mut nb: i32 = r.ReadInt32();
{
let mut i: i32 = 0i32;
'l14: while i < nb {
{
(*hy.Lobes.p()).Add(({ let mut __o15 = zero::<DeltaLobe>(); __o15.Cx = r.ReadDouble();__o15.Cz = r.ReadDouble();__o15.Tx = r.ReadDouble();__o15.Tz = r.ReadDouble();__o15.Ra = r.ReadSingle();__o15.Rc = r.ReadSingle();__o15 }));
}
i += 1;
}
}
if r.ReadInt32() != 1213809731i32 {
{ __ret1 = zero::<Ref<IslandHydrology>>(); return 1i32; };
}
if (*hy.HasFeatures.p()) {
IslandHydrology::BuildSegments(&*hy);
}
terraforge_rt::io::file::Touch(p);
{ __ret1 = hy.clone(); return 1i32; };

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return __ret1; }
Ok(_) => unreachable!(),
Err(__e) => {
{
let mut e: Exception = __e.clone();
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[hydro] cache unreadable ("); Fmt::fmt_(&Str::new(&e.message), "", &mut __s); __s.push_str("), recomputing");  Str::new(&__s) }).or_empty(), false);
return zero::<Ref<IslandHydrology>>();
}
}
}
}

unreachable!()
}
/// HydroCache.cs:122
pub unsafe fn Save(isl: &Ref<TerrainSampler_CellIsland>, hy: &Ref<IslandHydrology>, p: &Str) {
if (((*HydroCache_Dir.p()).is_null())) || (((*p).is_null())) {
return;
}
let mut tmp: Str = { let mut __s = String::new(); Fmt::fmt_(&(*p), "", &mut __s); __s.push_str(".tmp"); Str::new(&__s) };
{
match terraforge_rt::par::try_(|| -> i32 {
terraforge_rt::io::file::CreateDirectory(&((*HydroCache_Dir.p()).clone()));
{
let mut fs: Stream = StreamV::Create(&tmp);
let __u2 = Using(fs.clone());
{
let mut gz: Stream = StreamV::gz_out(&fs, 1i32);
let __u3 = Using(gz.clone());
{
let mut w: BinaryWriter = BinaryWriterV::new(&StreamV::over(&gz));
let __u4 = Using(w.clone());
{
w.Write(1213809731i32);
w.Write((*(*hy).Gx.p()));
w.Write((*(*hy).Gz.p()));
w.Write((*(*hy).HasFeatures.p()));
w.Write((*(*hy).N.p()));
w.Write((*(*hy).X0.p()));
w.Write((*(*hy).Z0.p()));
w.Write((*(*hy).Cell.p()));
w.Write((*(*hy).SnowLine.p()));
w.Write((*(*hy).MaxHeight.p()));
w.Write_str(&({ let __c5 = (*(*hy).Stats.p()).clone(); if __c5.is_null() { s!("") } else { __c5 } }));
HydroCache::WriteFloats(&w, &((*(*hy).Delta.p()).clone()));
HydroCache::WriteFloats(&w, &((*(*hy).Height.p()).clone()));
HydroCache::WriteFloats(&w, &((*(*hy).LakeLevels.p()).clone()));
HydroCache::WriteBytes(&w, &((*(*hy).Ice.p()).clone()));
HydroCache::WriteBytes(&w, &((*(*hy).LakeNear.p()).clone()));
w.Write(({ let __c6 = { let __q7 = (*(*hy).Lake.p()).clone(); if !__q7.is_null() { Nullable::some(__q7.Length()) } else { zero::<Nullable<i32>>() } }; if __c6.has { __c6.v } else { (-1i32) } }));
if !((*(*hy).Lake.p()).is_null()) {
{
let __a8 = &((*(*hy).Lake.p()).clone());
let __n8 = __a8.Length();
let mut __i8 = 0i32;
'l8: while __i8 < __n8 {
let __x8 = __a8.ptr().add(__i8 as usize);
__i8 += 1;
let mut v: u16 = (*__x8);
w.Write(v);
}
}
}
w.Write(((*(*hy).Rivers.p()).Count()));
{
let __a9 = &(*(*hy).Rivers.p());
let mut __i9 = 0i32;
'l9: while __i9 < __a9.Count() {
let __x9 = __a9.at(__i9);
__i9 += 1;
let mut l: Ref<RiverLine> = (*__x9).clone();
HydroCache::WriteDoubles(&w, &((*l.X.p()).clone()));
HydroCache::WriteDoubles(&w, &((*l.Z.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.W.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Width.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Slope.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Foam.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Along.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Braid.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Curv.p()).clone()));
w.Write((*l.Still.p()));
w.Write((*l.JoinWidth.p()));
w.Write((*l.SeaFade.p()));
w.Write((*l.ToSea.p()));
HydroCache::WriteFloats(&w, &((*l.Bed.p()).clone()));
HydroCache::WriteFloats(&w, &((*l.Orig.p()).clone()));
HydroCache::WriteShorts(&w, &((*l.FallId.p()).clone()));
}
}
w.Write(((*(*hy).Mists.p()).Count()));
{
let __a10 = &(*(*hy).Mists.p());
let mut __i10 = 0i32;
'l10: while __i10 < __a10.Count() {
let __x10 = __a10.at(__i10);
__i10 += 1;
let mut m_: MistPoint = (*__x10);
w.Write((m_.X));
w.Write((m_.Z));
w.Write((m_.Y));
w.Write((m_.Size));
}
}
w.Write(((*(*hy).Falls.p()).Count()));
{
let __a11 = &(*(*hy).Falls.p());
let mut __i11 = 0i32;
'l11: while __i11 < __a11.Count() {
let __x11 = __a11.at(__i11);
__i11 += 1;
let mut f: Waterfall = (*__x11);
w.Write((f.LipX));
w.Write((f.LipZ));
w.Write((f.Tx));
w.Write((f.Tz));
w.Write((f.FootX));
w.Write((f.FootZ));
w.Write((f.PoolX));
w.Write((f.PoolZ));
w.Write((f.Top));
w.Write((f.Bottom));
w.Write((f.Width));
w.Write((f.PoolR));
w.Write((f.Reach));
w.Write((f.Kind));
}
}
w.Write(((*(*hy).Lobes.p()).Count()));
{
let __a12 = &(*(*hy).Lobes.p());
let mut __i12 = 0i32;
'l12: while __i12 < __a12.Count() {
let __x12 = __a12.at(__i12);
__i12 += 1;
let mut b: DeltaLobe = (*__x12);
w.Write((b.Cx));
w.Write((b.Cz));
w.Write((b.Tx));
w.Write((b.Tz));
w.Write((b.Ra));
w.Write((b.Rc));
}
}
w.Write(1213809731i32);
}
}
}
}
terraforge_rt::io::file::Move(&tmp, p, true);
crate::hand::HydroCache_Prune();

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => {
{
let mut e: Exception = __e.clone();
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[hydro] cache not written: "); Fmt::fmt_(&Str::new(&e.message), "", &mut __s);  Str::new(&__s) }).or_empty(), false);
{
match terraforge_rt::par::try_(|| -> i32 {
if terraforge_rt::io::file::Exists(&tmp) {
terraforge_rt::io::file::Delete(&tmp);
}

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => {
{
}
}
}
}
}
}
}
}
}
/// HydroCache.cs:178
#[inline]
pub unsafe fn WriteShorts(w: &BinaryWriter, a: &Arr<i16>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if ((*a).is_null()) {
return;
}
{
let __a3 = a;
let __n3 = __a3.Length();
let mut __i3 = 0i32;
'l3: while __i3 < __n3 {
let __x3 = __a3.ptr().add(__i3 as usize);
__i3 += 1;
let mut v: i16 = (*__x3);
(*w).Write(v);
}
}
}
/// HydroCache.cs:185
#[inline]
pub unsafe fn ReadShorts(r: &BinaryReader) -> Arr<i16> {
let mut n: i32 = (*r).ReadInt32();
if n < 0i32 {
return zero::<Arr<i16>>();
}
let mut a: Arr<i16> = Arr::<i16>::new(n);
{
let mut i: i32 = 0i32;
'l1: while i < n {
{
{ let __a2 = &a; let __a2i = i; let __a2v = (*r).ReadInt16(); *__a2.at(__a2i) = __a2v; }
}
i += 1;
}
}
return a;

unreachable!()
}
/// HydroCache.cs:194
#[inline]
pub unsafe fn WriteFloats(w: &BinaryWriter, a: &Arr<f32>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if ((*a).is_null()) {
return;
}
let mut b: Arr<u8> = Arr::<u8>::new(((*a).Length() * 4i32));
block_copy(&(*a), 0i32, &b, 0i32, (b.Length()));
(*w).Write_bytes(&b);
}
/// HydroCache.cs:203
#[inline]
pub unsafe fn ReadFloats(r: &BinaryReader) -> Arr<f32> {
let mut n: i32 = (*r).ReadInt32();
if n < 0i32 {
return zero::<Arr<f32>>();
}
let mut b: Arr<u8> = (*r).ReadBytes((n * 4i32));
let mut a: Arr<f32> = Arr::<f32>::new(n);
block_copy(&b, 0i32, &a, 0i32, (b.Length()));
return a;

unreachable!()
}
/// HydroCache.cs:213
#[inline]
pub unsafe fn WriteDoubles(w: &BinaryWriter, a: &Arr<f64>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if ((*a).is_null()) {
return;
}
let mut b: Arr<u8> = Arr::<u8>::new(((*a).Length() * 8i32));
block_copy(&(*a), 0i32, &b, 0i32, (b.Length()));
(*w).Write_bytes(&b);
}
/// HydroCache.cs:222
#[inline]
pub unsafe fn ReadDoubles(r: &BinaryReader) -> Arr<f64> {
let mut n: i32 = (*r).ReadInt32();
if n < 0i32 {
return zero::<Arr<f64>>();
}
let mut b: Arr<u8> = (*r).ReadBytes((n * 8i32));
let mut a: Arr<f64> = Arr::<f64>::new(n);
block_copy(&b, 0i32, &a, 0i32, (b.Length()));
return a;

unreachable!()
}
/// HydroCache.cs:232
#[inline]
pub unsafe fn WriteBytes(w: &BinaryWriter, a: &Arr<u8>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if !((*a).is_null()) {
(*w).Write_bytes(a);
}
}
/// HydroCache.cs:238
#[inline]
pub unsafe fn ReadBytes(r: &BinaryReader) -> Arr<u8> {
let mut n: i32 = (*r).ReadInt32();
return (if n < 0i32 { zero::<Arr<u8>>() } else { (*r).ReadBytes(n) });

unreachable!()
}
}
