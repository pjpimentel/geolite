#![allow(nonstandard_style)]

#[path = "../00_common/mod.rs"]
mod common;

#[path = "general.test.rs"]
mod general;

#[path = "osm_pbf_file.test.rs"]
mod osm_pbf_file;

#[path = "extract.test.rs"]
mod extract;

#[path = "admin_level.test.rs"]
mod admin_level;

#[path = "admin_level_hierarchy.test.rs"]
mod admin_level_hierarchy;

#[path = "house_number.test.rs"]
mod house_number;

#[path = "house_numbers_file.test.rs"]
mod house_numbers_file;

#[path = "admin_levels_by_location_file.test.rs"]
mod admin_levels_by_location_file;

#[path = "isolated_admin_levels.test.rs"]
mod isolated_admin_levels;

#[path = "build.test.rs"]
mod build;

#[path = "street_merge.test.rs"]
mod street_merge;

#[path = "street_direction.test.rs"]
mod street_direction;

#[path = "geometry_precision.test.rs"]
mod geometry_precision;

#[path = "tui.test.rs"]
mod tui;

#[path = "etag.test.rs"]
mod etag;

#[path = "http_connections.test.rs"]
mod http_connections;

#[path = "unix_socket.test.rs"]
mod unix_socket;

#[path = "address.test.rs"]
mod address;

#[path = "south_america.test.rs"]
mod south_america;
