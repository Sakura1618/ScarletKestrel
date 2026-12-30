#![cfg_attr(target_arch = "wasm32", no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod assault;
pub mod concentration;
pub mod economy;
pub mod faction;
pub mod finish;
pub mod fire_control;
pub mod formation;
pub mod ore;
pub mod regroup;
pub mod response;
pub mod route;
pub mod seaborne;
pub mod skirmish;
pub mod strategy;
pub mod tuning;
pub mod volley;

#[cfg(target_arch = "wasm32")]
mod seat;
