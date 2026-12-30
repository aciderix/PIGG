//! World/MegaPack.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// MegaPack.cs:16
pub struct MegaPack {}

/// MegaPack.cs:19
pub static MegaPack_Families: Lazy<Arr<Str>> = Lazy::new(|| unsafe { Arr::<Str>::of([s!("arch"), s!("trim"), s!("climb"), s!("street"), s!("market"), s!("port"), s!("boats"), s!("camp"), s!("ruins"), s!("nature")]) });
/// MegaPack.cs:25
pub struct MegaPack_Item {
pub Name: F<Str>,
pub Family: F<Str>,
pub Tags: F<Str>,
pub Solid: F<bool>,
pub Mid: F<i32>,
pub Feet: F<Arr<(Arr<NVector2>, f32)>>,
pub _data: F<Arr<u8>>,
pub _levels: F<Arr<MegaPack_Level>>,
pub _pieces: F<Arr<Ref<TownKit_Piece>>>,
}
impl Body for MegaPack_Item {
fn mark(&self, r: &mut Region) { self.Name.mark(r); self.Family.mark(r); self.Tags.mark(r); self.Feet.mark(r); self._data.mark(r); self._levels.mark(r); self._pieces.mark(r); }
}
impl MegaPack_Item {
pub unsafe fn make() -> Ref<MegaPack_Item> {
let __o: Ref<MegaPack_Item> = Ref::new(zero());
*__o._pieces.p() = Arr::<Ref<TownKit_Piece>>::new(3i32);
__o
}
}

impl MegaPack_Item {
/// MegaPack.cs:33
#[inline]
pub unsafe fn get_Box(this: &MegaPack_Item) -> Aabb {
(*(*this._levels.p()).at(0i32)).Box
}
/// MegaPack.cs:34
#[inline]
pub unsafe fn Has(this: &MegaPack_Item, tag: &Str) -> bool {
({ let mut __s = String::new(); __s.push_str(" "); Fmt::fmt_(&(*this.Tags.p()), "", &mut __s); __s.push_str(" "); Str::new(&__s) }).Contains(&({ let mut __s = String::new(); __s.push_str(" "); Fmt::fmt_(&(*tag), "", &mut __s); __s.push_str(" "); Str::new(&__s) }))
}
/// MegaPack.cs:35
#[inline]
pub unsafe fn Triangles(this: &MegaPack_Item, lod: i32) -> i32 {
((*(*this._levels.p()).at(lod)).Indices / 3i32)
}
/// MegaPack.cs:42
#[inline]
pub unsafe fn Stop(this: &MegaPack_Item, walk: &Ref<WalkMap>, at: NVector2, ex: NVector2, ez: NVector2, sx: f32, s_: f32, y: f32) {
if (((*walk).is_null())) || (((*this.Feet.p()).is_null())) {
return;
}
{
let __a1 = &((*this.Feet.p()).clone());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut poly: Arr<NVector2> = (*__x1).0.clone();
let mut top: f32 = (*__x1).1;

let mut q: Arr<NVector2> = Arr::<NVector2>::new(poly.Length());
{
let mut i: i32 = 0i32;
'l2: while i < q.Length() {
(*q.at(i)) = ((at + (ex * ((*poly.at(i)).X * sx))) + (ez * ((*poly.at(i)).Y * s_)));
i += 1;
}
}
WalkMap::Block(&*(*walk), &q, (y - 0.4f32), (y + (top * s_)));
}
}
}
}
/// MegaPack.cs:65
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MegaPack_Level {
pub Verts: i32,
pub Indices: i32,
pub At: i32,
pub Box: Aabb,
pub UvLo: Vector2,
pub UvHi: Vector2,
pub HLo: f32,
pub HHi: f32,
}
impl Val for MegaPack_Level {
const PLAIN: bool = true;
}
impl MegaPack_Level {
pub unsafe fn make() -> MegaPack_Level {
let mut __o: MegaPack_Level = zero();
__o
}
}

/// MegaPack.cs:67
pub static MegaPack__items: F<List<Ref<MegaPack_Item>>> = F::new(unsafe { std::mem::zeroed() });
/// MegaPack.cs:68
pub static MegaPack__byName: F<Dict<Str, Ref<MegaPack_Item>>> = F::new(unsafe { std::mem::zeroed() });
impl MegaPack {
/// MegaPack.cs:72
#[inline]
pub unsafe fn get_Items() -> Seq<Ref<MegaPack_Item>> {
MegaPack::Load();
return Seq::of_list(&((*MegaPack__items.p()).clone()));

unreachable!()
}
/// MegaPack.cs:106
pub unsafe fn Load() {
if !((*MegaPack__items.p()).is_null()) {
return;
}
let mut items: List<Ref<MegaPack_Item>> = ListV::<Ref<MegaPack_Item>>::new();
let mut byName: Dict<Str, Ref<MegaPack_Item>> = DictV::<Str, Ref<MegaPack_Item>>::new();
let mut t0: u64 = ((terraforge_rt::par::GetTimestamp() / 1000) as u64);
let mut tris: i32 = 0i32;
{
let __a1 = &(*MegaPack_Families.p());
let __n1 = __a1.Length();
let mut __i1 = 0i32;
'l1: while __i1 < __n1 {
let __x1 = __a1.ptr().add(__i1 as usize);
__i1 += 1;
let mut fam: Str = (*__x1).clone();
let mut path: Str = { let mut __s = String::new(); __s.push_str("res://assets/megapack/"); Fmt::fmt_(&fam, "", &mut __s); __s.push_str(".bin");  Str::new(&__s) };
if !terraforge_rt::par::res_exists(&path) {
continue 'l1;
}
let mut data: Arr<u8> = terraforge_rt::par::res_bytes(&path);
{
match terraforge_rt::par::try_(|| -> i32 {
MegaPack::Read(&fam, &data, &items, &byName, (&raw const tris).cast_mut());

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => {
{
let mut e: Exception = __e.clone();
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[pack] "); Fmt::fmt_(&path, "", &mut __s); __s.push_str(": "); Fmt::fmt_(&Str::new(&e.message), "", &mut __s);  Str::new(&__s) }).or_empty(), true);
}
}
}
}
}
}
MegaPack::ReadFeet(&byName);
MegaPack__byName.put_good(byName.clone());
MegaPack__items.put_good(items.clone());
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[pack] "); Fmt::fmt_(&(items.Count()), "", &mut __s); __s.push_str(" pieces, "); Fmt::fmt_(&(tris / 1000i32), "", &mut __s); __s.push_str(" k triangles (their nearest level), read in "); Fmt::fmt_(&((((terraforge_rt::par::GetTimestamp() / 1000) as u64) - t0) / 1000u64), "", &mut __s); __s.push_str(" ms");  Str::new(&__s) }).or_empty(), false);
}
/// MegaPack.cs:128
pub unsafe fn ReadFeet(byName: &Dict<Str, Ref<MegaPack_Item>>) {
let mut path: Str = s!("res://assets/megapack/feet.bin");
if !terraforge_rt::par::res_exists(&s!("res://assets/megapack/feet.bin")) {
return;
}
let mut d: Arr<u8> = terraforge_rt::par::res_bytes(&s!("res://assets/megapack/feet.bin"));
{
match terraforge_rt::par::try_(|| -> i32 {
if ((d.Length() < 12i32) || (bytes_str(&d, 0i32, 4i32) != s!("TDFT"))) || (bytes_i32(&d, 4i32) != 1i32) {
terraforge_rt::par::rethrow(Exception { kind: "FormatException", message: s!("not the pieces' feet").or_empty().to_string() });
}
let mut n: i32 = bytes_i32(&d, 8i32);
let mut o: i32 = 12i32;
{
let mut i: i32 = 0i32;
'l2: while i < n {
{
let mut l: i32 = (bytes_u16(&d, o) as i32);
o += 2i32;
let mut name: Str = bytes_str(&d, o, l);
o += l;
let mut shapes: Arr<(Arr<NVector2>, f32)> = Arr::<(Arr<NVector2>, f32)>::new(((*d.at({ let __i3 = o; o = __i3 + 1; __i3 })) as i32));
{
let mut k: i32 = 0i32;
'l4: while k < shapes.Length() {
{
let mut poly: Arr<NVector2> = Arr::<NVector2>::new(((*d.at({ let __i5 = o; o = __i5 + 1; __i5 })) as i32));
let mut top: f32 = bytes_f32(&d, o);
o += 4i32;
{
let mut c: i32 = 0i32;
'l6: while c < poly.Length() {
(*poly.at(c)) = NVector2::new(bytes_f32(&d, o), bytes_f32(&d, (o + 4i32)));
o += 8i32;
c += 1;
}
}
put_in(&raw mut (*shapes.at(k)), shapes.is_shared(), (poly.clone(), top));
}
k += 1;
}
}
let mut it: Ref<MegaPack_Item> = zero::<Ref<MegaPack_Item>>();
if (*byName).TryGetValue(&name, (&raw const it).cast_mut()) {
put_in(&raw mut (*it.Feet.p()), it.is_shared(), shapes.clone());
}
}
i += 1;
}
}

0i32
}) {
Ok(0i32) => {}
Ok(1i32) => { return; }
Ok(_) => unreachable!(),
Err(__e) => {
{
let mut e: Exception = __e.clone();
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[pack] "); __s.push_str("res://assets/megapack/feet.bin"); __s.push_str(": "); Fmt::fmt_(&Str::new(&e.message), "", &mut __s);  Str::new(&__s) }).or_empty(), true);
}
}
}
}
}
/// MegaPack.cs:155
pub unsafe fn Read(fam: &Str, data: &Arr<u8>, items: &List<Ref<MegaPack_Item>>, byName: &Dict<Str, Ref<MegaPack_Item>>, tris: *mut i32) {
if ((*data).Length() < 16i32) || (bytes_str(data, 0i32, 4i32) != s!("TDMP")) {
terraforge_rt::par::rethrow(Exception { kind: "FormatException", message: s!("not a pack").or_empty().to_string() });
}
let o: Var<i32> = Var::new(4i32);
#[inline]
unsafe fn I32(data: &Arr<u8>, o: &Var<i32>) -> i32 {
let mut v: i32 = bytes_i32(data, (*o.p()));
(*o.p()) += 4i32;
return v;

unreachable!()
}
#[inline]
unsafe fn F32(data: &Arr<u8>, o: &Var<i32>) -> f32 {
let mut v: f32 = bytes_f32(data, (*o.p()));
(*o.p()) += 4i32;
return v;

unreachable!()
}
#[inline]
unsafe fn Str(data: &Arr<u8>, o: &Var<i32>) -> Str {
let mut n: i32 = (bytes_u16(data, (*o.p())) as i32);
(*o.p()) += 2i32;
let mut r: Str = bytes_str(data, (*o.p()), n);
(*o.p()) += n;
return r;

unreachable!()
}
let mut ver: i32 = I32(data, &o);
if ver != 2i32 {
terraforge_rt::par::rethrow(Exception { kind: "FormatException", message: { let mut __s = String::new(); __s.push_str("version "); Fmt::fmt_(&ver, "", &mut __s); Str::new(&__s) }.or_empty().to_string() });
}
let mut count: i32 = I32(data, &o);
let mut body: i32 = I32(data, &o);
{
let mut i: i32 = 0i32;
'l1: while i < count {
{
let mut it: Ref<MegaPack_Item> = { let mut __o2 = MegaPack_Item::make(); (*__o2.Family.p()) = (*fam).clone();(*__o2.Name.p()) = Str(data, &o);(*__o2.Tags.p()) = Str(data, &o);(*__o2.Solid.p()) = (((*(*data).at({ let __i3 = (*o.p()); (*o.p()) = __i3 + 1; __i3 })) as i32) != 0i32);(*__o2._data.p()) = (*data).clone();(*__o2._levels.p()) = Arr::<MegaPack_Level>::new(3i32);__o2 };
{
let mut l: i32 = 0i32;
'l4: while l < 3i32 {
{
let mut v: MegaPack_Level = { let mut __o5 = zero::<MegaPack_Level>(); __o5.Verts = I32(data, &o);__o5.Indices = I32(data, &o);__o5 };
let mut lo: Vector3 = Vector3::new(F32(data, &o), F32(data, &o), F32(data, &o));
let mut hi: Vector3 = Vector3::new(F32(data, &o), F32(data, &o), F32(data, &o));
v.Box = Aabb::new(lo, (hi - lo));
v.UvLo = Vector2::new(F32(data, &o), F32(data, &o));
v.UvHi = Vector2::new(F32(data, &o), F32(data, &o));
v.HLo = F32(data, &o);
v.HHi = F32(data, &o);
v.At = (body + I32(data, &o));
(*(*it._levels.p()).at(l)) = v;
}
l += 1;
}
}
let mut size: f32 = m::maxf((MegaPack_Item::get_Box(&*it).Size.X), m::maxf((MegaPack_Item::get_Box(&*it).Size.Y), (MegaPack_Item::get_Box(&*it).Size.Z)));
(*it.Mid.p()) = (if MegaPack_Item::Has(&*it, &s!("near")) { (if ((MegaPack_Item::Has(&*it, &s!("course")) || MegaPack_Item::Has(&*it, &s!("ridge"))) || MegaPack_Item::Has(&*it, &s!("eave"))) || (size < 0.8f32) { (-1i32) } else { 2i32 }) } else { (if MegaPack_Item::Has(&*it, &s!("big")) && (MegaPack_Item::Has(&*it, &s!("tree")) || (size > 7f32)) { 1i32 } else { 2i32 }) });
(*tris) += MegaPack_Item::Triangles(&*it, 0i32);
(*items).Add((it.clone()));
(*byName).set(((*it.Name.p()).clone()), it.clone());
}
i += 1;
}
}
}
/// MegaPack.cs:190
pub unsafe fn Unpack(data: &Arr<u8>, lv: *mut MegaPack_Level) -> Ref<TownKit_Piece> {
let mut n: i32 = (*lv).Verts;
let mut o: i32 = (*lv).At;
let mut p: Ref<TownKit_Piece> = { let mut __o1 = TownKit_Piece::make(); (*__o1.V.p()) = Arr::<Vector3>::new(n);(*__o1.N.p()) = Arr::<Vector3>::new(n);(*__o1.T.p()) = Arr::<f32>::new((n * 4i32));(*__o1.Uv.p()) = Arr::<Vector2>::new(n);(*__o1.Uv2.p()) = Arr::<Vector2>::new(n);(*__o1.I.p()) = Arr::<i32>::new((*lv).Indices);(*__o1.Box.p()) = (*lv).Box;__o1 };
if n == 0i32 {
return p;
}
let mut s_: Span<u8> = Span::of(data);
let mut pos: Span<u16> = (s_.Slice(o, (n * 6i32))).cast::<u16>();
o += n * 6i32;
let mut nrm: Span<i16> = (s_.Slice(o, (n * 4i32))).cast::<i16>();
o += n * 4i32;
let mut tan: Span<u16> = (s_.Slice(o, (n * 2i32))).cast::<u16>();
o += n * 2i32;
let mut uv: Span<u16> = (s_.Slice(o, (n * 4i32))).cast::<u16>();
o += n * 4i32;
let mut lay: Span<u8> = s_.Slice(o, n);
o += n;
let mut shade: Span<u8> = s_.Slice(o, n);
o += n;
let mut h: Span<u16> = (s_.Slice(o, (n * 2i32))).cast::<u16>();
o += n * 2i32;
let mut k: Vector3 = ((*lv).Box.Size / 65535f32);
let mut ku: Vector2 = (((*lv).UvHi - (*lv).UvLo) / 65535f32);
let mut kh: f32 = (((*lv).HHi - (*lv).HLo) / 65535f32);
{
let mut i: i32 = 0i32;
'l2: while i < n {
{
(*(*p.V.p()).at(i)) = ((*lv).Box.Position + Vector3::new((((*pos.at((i * 3i32))) as f32) * k.X), (((*pos.at(((i * 3i32) + 1i32))) as f32) * k.Y), (((*pos.at(((i * 3i32) + 2i32))) as f32) * k.Z)));
let mut ex: f32 = (((*nrm.at((i * 2i32))) as f32) / 32767f32);
let mut ey: f32 = (((*nrm.at(((i * 2i32) + 1i32))) as f32) / 32767f32);
let mut z: f32 = ((1f32 - m::absf(ex)) - m::absf(ey));
if z < 0f32 {
let mut x0: f32 = ex;
ex = ((1f32 - m::absf(ey)) * (if x0 >= 0f32 { 1f32 } else { (-1f32) }));
ey = ((1f32 - m::absf(x0)) * (if ey >= 0f32 { 1f32 } else { (-1f32) }));
}
let mut nn: Vector3 = Vector3::new(ex, ey, z).Normalized();
(*(*p.N.p()).at(i)) = nn;
let mut sg: f32 = (if nn.Z >= 0f32 { 1f32 } else { (-1f32) });
let mut a: f32 = ((-1f32) / (sg + nn.Z));
let mut b: f32 = ((nn.X * nn.Y) * a);
let mut ax: Vector3 = Vector3::new((1f32 + (((sg * nn.X) * nn.X) * a)), (sg * b), ((-sg) * nn.X));
let mut ay: Vector3 = Vector3::new(b, (sg + ((nn.Y * nn.Y) * a)), (-(nn.Y)));
let __t3 = m::sincosf(((((((*tan.at(i)) as i32) & 32767i32) as f32) / 32767f32) * 6.2831855f32)); let mut sin: f32 = __t3.0;
let mut cos: f32 = __t3.1;

let mut t: Vector3 = ((ax * cos) + (ay * sin));
(*(*p.T.p()).at((i * 4i32))) = t.X;
(*(*p.T.p()).at(((i * 4i32) + 1i32))) = t.Y;
(*(*p.T.p()).at(((i * 4i32) + 2i32))) = t.Z;
(*(*p.T.p()).at(((i * 4i32) + 3i32))) = (if (((*tan.at(i)) as i32) & 32768i32) != 0i32 { (-1f32) } else { 1f32 });
(*(*p.Uv.p()).at(i)) = ((*lv).UvLo + Vector2::new((((*uv.at((i * 2i32))) as f32) * ku.X), (((*uv.at(((i * 2i32) + 1i32))) as f32) * ku.Y)));
(*(*p.Uv2.p()).at(i)) = Vector2::new((((*lay.at(i)) as f32) + (((((*shade.at(i)) as f32) / 255f32) - 1f32) * 0.4f32)), ((*lv).HLo + (((*h.at(i)) as f32) * kh)));
}
i += 1;
}
}
if n <= 65535i32 {
let mut ix: Span<u16> = (s_.Slice(o, ((*lv).Indices * 2i32))).cast::<u16>();
{
let mut i: i32 = 0i32;
'l4: while i < ix.Length() {
(*(*p.I.p()).at(i)) = ((*ix.at(i)) as i32);
i += 1;
}
}
} else {
((s_.Slice(o, ((*lv).Indices * 4i32))).cast::<i32>()).CopyTo(Span::of(&((*p.I.p()).clone())));
}
return p;

unreachable!()
}
}
