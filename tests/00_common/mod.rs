#[path = "harness.test.rs"]
pub mod harness;

#[path = "expected.test.rs"]
pub mod expected;

#[path = "query.test.rs"]
pub mod query;

#[path = "ask.test.rs"]
pub mod ask;

#[path = "stub.test.rs"]
pub mod stub;

#[path = "leaf.test.rs"]
pub mod leaf;

#[path = "../../src/admin_level/twkb.rs"]
#[allow(dead_code)]
pub mod twkb;

#[path = "house_numbers.test.rs"]
#[allow(dead_code)]
pub mod house_numbers;

#[path = "admin_levels_by_location.test.rs"]
#[allow(dead_code)]
pub mod admin_levels_by_location;

#[path = "../../src/admin_level/location_message.rs"]
#[allow(dead_code)]
pub mod location_message;

#[path = "../../src/house_number/block.rs"]
#[allow(dead_code)]
pub mod block;

#[path = "../../src/house_number/message.rs"]
#[allow(dead_code)]
pub mod message;
