#![allow(nonstandard_style)]

#[path = "../00_common/mod.rs"]
mod common;

#[path = "quality.test.rs"]
mod quality;

mod br {
  #[path = "base.test.rs"]
  mod base;

  #[path = "geocode.test.rs"]
  mod geocode;

  #[path = "hierarchy.test.rs"]
  mod hierarchy;

  #[path = "house_number.test.rs"]
  mod house_number;
}

mod cr {
  #[path = "label.test.rs"]
  mod label;
}
