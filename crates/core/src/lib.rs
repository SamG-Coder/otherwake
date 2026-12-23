//! Otherwake's rules and content: everything except talking to the GPU.

// Left and right, corners and rows are counted in modelling code, and shapes take many measures.
#![allow(clippy::needless_range_loop, clippy::too_many_arguments, clippy::type_complexity, clippy::large_enum_variant, clippy::collapsible_match)]

pub mod anim;
pub mod beast;
pub mod body;
pub mod built;
pub mod cast;
pub mod city;
pub mod doll;
pub mod foliage;
pub mod fx;
pub mod game;
pub mod gesture;
pub mod halls;
pub mod head;
pub mod kit;
pub mod market;
pub mod math;
pub mod mesh;
pub mod pack;
pub mod reborn;
pub mod rig;
pub mod scene;
pub mod sdf;
pub mod strangers;
pub mod tailor;
pub mod terrain;
pub mod town;
pub mod villains;
pub mod wild;
pub mod wilds;
pub mod world;
