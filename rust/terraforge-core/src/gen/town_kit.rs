//! World/TownKit.cs, written by tools/cs2rs (`terraforge rust gen`): not to be edited here.
use super::prelude::*;

/// TownKit.cs:12
pub struct TownKit {}

/// TownKit.cs:20
pub struct TownKit_Piece {
pub V: F<Arr<Vector3>>,
pub N: F<Arr<Vector3>>,
pub T: F<Arr<f32>>,
pub Uv: F<Arr<Vector2>>,
pub Uv2: F<Arr<Vector2>>,
pub I: F<Arr<i32>>,
pub Box: F<Aabb>,
}
impl Body for TownKit_Piece {
fn mark(&self, r: &mut Region) { self.V.mark(r); self.N.mark(r); self.T.mark(r); self.Uv.mark(r); self.Uv2.mark(r); self.I.mark(r); }
}
impl TownKit_Piece {
pub unsafe fn make() -> Ref<TownKit_Piece> {
let __o: Ref<TownKit_Piece> = Ref::new(zero());
__o
}
}

/// TownKit.cs:32
pub static TownKit__index: F<Dict<Str, i32>> = F::new(unsafe { std::mem::zeroed() });
/// TownKit.cs:33
pub static TownKit__data: F<List<Arr<Ref<TownKit_Piece>>>> = F::new(unsafe { std::mem::zeroed() });
impl TownKit {
/// TownKit.cs:184
pub unsafe fn Take(index: &Dict<Str, i32>, data: &List<Arr<Ref<TownKit_Piece>>>) {
TownKit__index.put_good((*index).clone());
TownKit__data.put_good((*data).clone());
(*TownKit__kitCount.p()) = (*TownKit__data.p()).Count();
TownKit__mid.put(ListV::<i32>::from_vec((Arr::<i32>::new((*TownKit__kitCount.p()))).slice().to_vec()));
{
let mut i: i32 = 0i32;
'l1: while i < (*TownKit__kitCount.p()) {
(*(*TownKit__mid.p()).at(i)) = 1i32;
i += 1;
}
}
{
let __a2 = &MegaPack::get_Items();
let mut __i2 = 0i32;
'l2: while __i2 < __a2.Count() {
let __x2 = __a2.at(__i2);
__i2 += 1;
let mut it: Ref<MegaPack_Item> = (*__x2).clone();
if (*TownKit__index.p()).ContainsKey(&(*it.Name.p())) {
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[pack] "); Fmt::fmt_(&(*it.Name.p()), "", &mut __s); __s.push_str(": a piece of the kit has that name");  Str::new(&__s) }).or_empty(), true);
continue 'l2;
}
(*TownKit__index.p()).set(((*it.Name.p()).clone()), (*TownKit__data.p()).Count());
(*TownKit__data.p()).Add((zero::<Arr<Ref<TownKit_Piece>>>()));
(*TownKit__mid.p()).Add((*it.Mid.p()));
(*TownKit__pack.p()).Add((it.clone()));
(*TownKit__opening.p()).Add((if MegaPack_Item::Has(&*it, &s!("hut")) && MegaPack_Item::Has(&*it, &s!("window")) { (-1f32) } else { (if MegaPack_Item::Has(&*it, &s!("module")) && MegaPack_Item::Has(&*it, &s!("shop")) { (-2f32) } else { 0f32 }) }));
}
}
terraforge_rt::par::print(({ let mut __s = String::new(); __s.push_str("[kit] "); Fmt::fmt_(&(*TownKit__kitCount.p()), "", &mut __s); __s.push_str(" pieces ready for merging, "); Fmt::fmt_(&((*TownKit__data.p()).Count() - (*TownKit__kitCount.p())), "", &mut __s); __s.push_str(" of the mega pack");  Str::new(&__s) }).or_empty(), false);
}
/// TownKit.cs:204
#[inline]
pub unsafe fn Index(piece: &Str) -> i32 {
let mut i: i32 = zero::<i32>();
return (if (!((*TownKit__index.p()).is_null())) && ((*TownKit__index.p()).clone()).TryGetValue(piece, (&raw const i).cast_mut()) { i } else { (-1i32) });

unreachable!()
}
/// TownKit.cs:214
#[inline]
pub unsafe fn Data(piece: i32, lod: i32) -> Ref<TownKit_Piece> {
(if piece >= (*TownKit__kitCount.p()) { crate::hand::MegaPack_Item_Lod(&*((*(*TownKit__pack.p()).at((piece - (*TownKit__kitCount.p())))).clone()), lod) } else { (*(*(*TownKit__data.p()).at(piece)).at(m::clampi(lod, 0i32, 1i32))).clone() })
}
/// TownKit.cs:218
#[inline]
pub unsafe fn MidLod(piece: i32) -> i32 {
(*(*TownKit__mid.p()).at(piece))
}
/// TownKit.cs:225
#[inline]
pub unsafe fn NearLod(piece: i32, up: f32, light: bool) -> i32 {
if piece < (*TownKit__kitCount.p()) {
return 0i32;
}
let mut it: Ref<MegaPack_Item> = (*(*TownKit__pack.p()).at((piece - (*TownKit__kitCount.p())))).clone();
if MegaPack_Item::Has(&*it, &s!("module")) || MegaPack_Item::Has(&*it, &s!("window")) {
return 0i32;
}
let mut l: i32 = ((if up > 2.4f32 { 1i32 } else { 0i32 }) + (if light { 1i32 } else { 0i32 }));
'l1: while (l > 0i32) && (MegaPack_Item::Triangles(&*it, l) == 0i32) {
l -= 1;
}
return l;

unreachable!()
}
}
/// TownKit.cs:234
pub static TownKit__mid: F<List<i32>> = F::new(unsafe { std::mem::zeroed() });
/// TownKit.cs:235
pub static TownKit__pack: Lazy<List<Ref<MegaPack_Item>>> = Lazy::new(|| unsafe { ListV::<Ref<MegaPack_Item>>::new() });
/// TownKit.cs:236
pub static TownKit__kitCount: F<i32> = F::new(0);
impl TownKit {
/// TownKit.cs:239
#[inline]
pub unsafe fn OfPack(piece: i32) -> bool {
(piece >= (*TownKit__kitCount.p()))
}
/// TownKit.cs:242
#[inline]
pub unsafe fn Opening(piece: i32) -> f32 {
if piece >= (*TownKit__kitCount.p()) {
return (*(*TownKit__opening.p()).at((piece - (*TownKit__kitCount.p()))));
}
if (*TownKit__huts.p()) == (-2i32) {
(*TownKit__huts.p()) = TownKit::Index(&s!("w_window"));
(*TownKit__shops.p()) = TownKit::Index(&s!("m_shop"));
}
return (if piece == (*TownKit__huts.p()) { (-1f32) } else { (if piece == (*TownKit__shops.p()) { (-2f32) } else { 0f32 }) });

unreachable!()
}
}
/// TownKit.cs:248
pub static TownKit__huts: F<i32> = F::new((-2i32));
/// TownKit.cs:248
pub static TownKit__shops: F<i32> = F::new((-2i32));
/// TownKit.cs:249
pub static TownKit__opening: Lazy<List<f32>> = Lazy::new(|| unsafe { ListV::<f32>::new() });
impl TownKit {
/// TownKit.cs:252
#[inline]
pub unsafe fn PackItem(piece: i32) -> Ref<MegaPack_Item> {
(if piece >= (*TownKit__kitCount.p()) { (*(*TownKit__pack.p()).at((piece - (*TownKit__kitCount.p())))).clone() } else { zero::<Ref<MegaPack_Item>>() })
}
}
