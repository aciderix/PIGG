//! World/WorldManager.Vegetation.cs, written by tools/cs2rs (`td2 rust gen`): not to be edited here.
use super::prelude::*;

impl WorldManager {
/// WorldManager.Vegetation.cs:178
#[inline]
pub unsafe fn get_NoProps() -> bool {
(td2_rt::par::GetEnvironmentVariable(&s!("TD_PROPS")) != s!("1"))
}
}
/// WorldManager.Vegetation.cs:185
pub static WorldManager_BlendworksTrial: Lazy<bool> = Lazy::new(|| unsafe { (td2_rt::par::GetEnvironmentVariable(&s!("TD_BW")) != s!("0")) });
