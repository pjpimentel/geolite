#![allow(nonstandard_style)]

#[path = "../00_common/mod.rs"]
mod common;

#[path = "base.test.rs"]
mod base;

#[path = "quality_parameters.test.rs"]
mod quality_parameters;

#[path = "geocode.test.rs"]
mod geocode;

#[path = "hierarchy.test.rs"]
mod hierarchy;

#[path = "house_number.test.rs"]
mod house_number;
