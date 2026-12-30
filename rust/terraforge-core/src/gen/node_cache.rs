//! Logic/NodeCache.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// NodeCache.cs:15
pub struct NodeCache {}

/// NodeCache.cs:17
pub static NodeCache_Dir: F<Str> = F::new(Str::NULL);
/// NodeCache.cs:20
pub static NodeCache_Build: Lazy<Str> = Lazy::new(|| unsafe { crate::hand::NodeCache_BuildId() });
/// NodeCache.cs:23
pub static NodeCache__writes: F<i32> = F::new(0);
impl NodeCache {
/// NodeCache.cs:28
#[inline]
pub unsafe fn PathFor(cx: f64, cz: f64, size: f64, n: i32) -> Str {
if ((*NodeCache_Dir.p()).is_null()) {
return zero::<Str>();
}
let mut s_: WorldSeed = IslandSystem::GetCurrentSeed();
let mut key: Str = { let mut __s = String::new(); Fmt::fmt_(&({ let mut __s = String::new(); Fmt::fmt_(&((s_.x).to_bits() as i32), "x8", &mut __s); Fmt::fmt_(&((s_.y).to_bits() as i32), "x8", &mut __s); __s.push_str("_"); Fmt::fmt_(&((*TerrainSampler_HScale.p()).to_bits() as i32), "x8", &mut __s);  Str::new(&__s) }), "", &mut __s); Fmt::fmt_(&({ let mut __s = String::new(); __s.push_str("_"); Fmt::fmt_(&m::f64_i64((cx.round_ties_even())), "", &mut __s); __s.push_str("_"); Fmt::fmt_(&m::f64_i64((cz.round_ties_even())), "", &mut __s); __s.push_str("_"); Fmt::fmt_(&m::f64_i64((size.round_ties_even())), "", &mut __s); __s.push_str("_"); Fmt::fmt_(&n, "", &mut __s); __s.push_str("_"); Fmt::fmt_(&(*IslandSystem_ParamsHash.p()), "", &mut __s); __s.push_str("_"); Fmt::fmt_(&(*NodeCache_Build.p()), "", &mut __s); Fmt::fmt_(&GenExperiments::get_CacheKey(), "", &mut __s);  Str::new(&__s) }), "", &mut __s); Str::new(&__s) };
return terraforge_rt::io::file::Combine(&((*NodeCache_Dir.p()).clone()), &({ let mut __s = String::new(); Fmt::fmt_(&key, "", &mut __s); __s.push_str(".bin"); Str::new(&__s) }));

unreachable!()
}
/// NodeCache.cs:37
pub unsafe fn TryLoad(p: &Str) -> Ref<TerrainNodeData> {
if (((*NodeCache_Dir.p()).is_null())) || (((*p).is_null())) {
return zero::<Ref<TerrainNodeData>>();
}
if !terraforge_rt::io::file::Exists(p) {
return zero::<Ref<TerrainNodeData>>();
}
{
let mut __ret1: Ref<TerrainNodeData> = zero();
match terraforge_rt::par::try_(|| -> i32 {
let mut fs: Stream = StreamV::OpenRead(p);
let __u2 = Using(fs.clone());
let mut gz: Stream = StreamV::gz_in(&fs);
let __u3 = Using(gz.clone());
let mut r: BinaryReader = BinaryReaderV::new(&StreamV::over(&gz));
let __u4 = Using(r.clone());
if r.ReadInt32() != 1313817667i32 {
{ __ret1 = zero::<Ref<TerrainNodeData>>(); return 1i32; };
}
let mut d: Ref<TerrainNodeData> = { let mut __o5 = TerrainNodeData::make(); (*__o5.CenterX.p()) = r.ReadDouble();(*__o5.CenterZ.p()) = r.ReadDouble();(*__o5.Size.p()) = r.ReadDouble();(*__o5.N.p()) = r.ReadInt32();(*__o5.Ring.p()) = r.ReadInt32();(*__o5.IsEmpty.p()) = r.ReadBoolean();(*__o5.MinHeight.p()) = r.ReadSingle();(*__o5.MaxHeight.p()) = r.ReadSingle();__o5 };
let mut nh: i32 = r.ReadInt32();
if nh >= 0i32 {
let mut b: Arr<u8> = r.ReadBytes((nh * 4i32));
put_in(&raw mut (*d.Heights.p()), d.is_shared(), Arr::<f32>::new(nh));
block_copy(&b, 0i32, &((*d.Heights.p()).clone()), 0i32, (b.Length()));
}
put_in(&raw mut (*d.Dominant.p()), d.is_shared(), NodeCache::Bytes(&r));
let mut ns: i32 = r.ReadInt32();
if ns >= 0i32 {
put_in(&raw mut (*d.Surfaces.p()), d.is_shared(), Arr::<IslandSurface>::new(ns));
{
let mut i: i32 = 0i32;
'l6: while i < ns {
{
{ let __a7 = (*d.Surfaces.p()).clone(); let __a7i = i; let __a7v = NodeCache::Surface(&r); *__a7.at(__a7i) = __a7v; }
}
i += 1;
}
}
}
(*d.Default.p()) = NodeCache::Surface(&r);
put_in(&raw mut (*d.Ice.p()), d.is_shared(), NodeCache::Bytes(&r));
put_in(&raw mut (*d.Wet.p()), d.is_shared(), NodeCache::Bytes(&r));
put_in(&raw mut (*d.Bar.p()), d.is_shared(), NodeCache::Bytes(&r));
put_in(&raw mut (*d.Top.p()), d.is_shared(), NodeCache::Floats(&r));
if r.ReadInt32() != 1313817667i32 {
{ __ret1 = zero::<Ref<TerrainNodeData>>(); return 1i32; };
}
{ __ret1 = d.clone(); return 1i32; };

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return __ret1; }
Ok(_) => unreachable!(),
Err(__e) => {
{
return zero::<Ref<TerrainNodeData>>();
}
}
}
}

unreachable!()
}
/// NodeCache.cs:65
pub unsafe fn Save(d: &Ref<TerrainNodeData>, p: &Str) {
if (((((*NodeCache_Dir.p()).is_null())) || (((*p).is_null()))) || (((*d).is_null()))) || (*(*d).MissingHydro.p()) {
return;
}
let mut tmp: Str = { let mut __s = String::new(); Fmt::fmt_(&(*p), "", &mut __s); __s.push_str("."); Fmt::fmt_(&(thread_id() as i32), "", &mut __s); __s.push_str(".tmp"); Str::new(&__s) };
{
match terraforge_rt::par::try_(|| -> i32 {
terraforge_rt::io::file::CreateDirectory(&((*NodeCache_Dir.p()).clone()));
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
w.Write(1313817667i32);
w.Write((*(*d).CenterX.p()));
w.Write((*(*d).CenterZ.p()));
w.Write((*(*d).Size.p()));
w.Write((*(*d).N.p()));
w.Write((*(*d).Ring.p()));
w.Write((*(*d).IsEmpty.p()));
w.Write((*(*d).MinHeight.p()));
w.Write((*(*d).MaxHeight.p()));
w.Write(({ let __c5 = { let __q6 = (*(*d).Heights.p()).clone(); if !__q6.is_null() { Nullable::some(__q6.Length()) } else { zero::<Nullable<i32>>() } }; if __c5.has { __c5.v } else { (-1i32) } }));
if !((*(*d).Heights.p()).is_null()) {
let mut b: Arr<u8> = Arr::<u8>::new(((*(*d).Heights.p()).Length() * 4i32));
block_copy(&((*(*d).Heights.p()).clone()), 0i32, &b, 0i32, (b.Length()));
w.Write_bytes(&b);
}
NodeCache::Bytes_2(&w, &((*(*d).Dominant.p()).clone()));
w.Write(({ let __c7 = { let __q8 = (*(*d).Surfaces.p()).clone(); if !__q8.is_null() { Nullable::some(__q8.Length()) } else { zero::<Nullable<i32>>() } }; if __c7.has { __c7.v } else { (-1i32) } }));
if !((*(*d).Surfaces.p()).is_null()) {
{
let __a9 = &((*(*d).Surfaces.p()).clone());
let __n9 = __a9.Length();
let mut __i9 = 0i32;
'l9: while __i9 < __n9 {
let __x9 = __a9.ptr().add(__i9 as usize);
__i9 += 1;
let mut s_: IslandSurface = (*__x9);
NodeCache::Surface_2(&w, s_);
}
}
}
NodeCache::Surface_2(&w, (*(*d).Default.p()));
NodeCache::Bytes_2(&w, &((*(*d).Ice.p()).clone()));
NodeCache::Bytes_2(&w, &((*(*d).Wet.p()).clone()));
NodeCache::Bytes_2(&w, &((*(*d).Bar.p()).clone()));
NodeCache::Floats_2(&w, &((*(*d).Top.p()).clone()));
w.Write(1313817667i32);
}
}
}
}
terraforge_rt::io::file::Move(&tmp, p, true);
if (interlocked_i32(NodeCache__writes.p()).fetch_add(1, SeqCst).wrapping_add(1) % 500i32) == 0i32 {
crate::hand::NodeCache_Prune();
}

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => {
{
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
/// NodeCache.cs:104
#[inline]
pub unsafe fn Bytes(r: &BinaryReader) -> Arr<u8> {
let mut n: i32 = (*r).ReadInt32();
return (if n < 0i32 { zero::<Arr<u8>>() } else { (*r).ReadBytes(n) });

unreachable!()
}
/// NodeCache.cs:105
#[inline]
pub unsafe fn Bytes_2(w: &BinaryWriter, a: &Arr<u8>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if !((*a).is_null()) {
(*w).Write_bytes(a);
}
}
/// NodeCache.cs:106
#[inline]
pub unsafe fn Floats(r: &BinaryReader) -> Arr<f32> {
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
/// NodeCache.cs:112
#[inline]
pub unsafe fn Floats_2(w: &BinaryWriter, a: &Arr<f32>) {
(*w).Write(({ let __c1 = { let __q2 = (*a).clone(); if !__q2.is_null() { Nullable::some(__q2.Length()) } else { zero::<Nullable<i32>>() } }; if __c1.has { __c1.v } else { (-1i32) } }));
if !((*a).is_null()) {
let mut b: Arr<u8> = Arr::<u8>::new(((*a).Length() * 4i32));
block_copy(&(*a), 0i32, &b, 0i32, (b.Length()));
(*w).Write_bytes(&b);
}
}
/// NodeCache.cs:118
#[inline]
pub unsafe fn Surface(r: &BinaryReader) -> IslandSurface {
{ let mut __o1 = zero::<IslandSurface>(); __o1.stepHeight = (*r).ReadSingle();__o1.beachScale = (*r).ReadSingle();__o1.vegetationHeight = (*r).ReadSingle();__o1.maxHexHeight = (*r).ReadSingle();__o1.grassThresh = (*r).ReadSingle();__o1.maxSlope = (*r).ReadSingle();__o1.sandbank = (*r).ReadBoolean();__o1 }
}
/// NodeCache.cs:124
#[inline]
pub unsafe fn Surface_2(w: &BinaryWriter, s_: IslandSurface) {
(*w).Write((s_.stepHeight));
(*w).Write((s_.beachScale));
(*w).Write((s_.vegetationHeight));
(*w).Write((s_.maxHexHeight));
(*w).Write((s_.grassThresh));
(*w).Write((s_.maxSlope));
(*w).Write((s_.sandbank));
}
}
