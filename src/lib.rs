#[path = "cow_api.rs"]
pub mod cow_api;

#[path = "string_api.rs"]
pub mod string_api;

#[path = "normalize.rs"]
pub mod normalize;

pub use crate::cow_api::strip_prefix_or_add;


