#[derive(prost::Message)]
pub struct header_msg {
  #[prost(uint32, tag = "1")]
  pub version: u32,
  #[prost(uint32, tag = "2")]
  pub coordinate_precision: u32,
}

#[derive(prost::Message)]
pub struct record_msg {
  #[prost(oneof = "record_kind", tags = "1, 2, 3")]
  pub kind: Option<record_kind>,
}

#[derive(prost::Oneof)]
pub enum record_kind {
  #[prost(message, tag = "1")]
  numbers(numbers_block_msg),
  #[prost(message, tag = "2")]
  moved(admin_levels_moved_msg),
  #[prost(message, tag = "3")]
  removed(admin_levels_removed_msg),
}

#[derive(prost::Message)]
pub struct numbers_block_msg {
  #[prost(uint64, repeated, tag = "1")]
  pub admin_level_id: Vec<u64>,
  #[prost(uint32, repeated, tag = "2")]
  pub number_count: Vec<u32>,
  #[prost(sint64, repeated, tag = "3")]
  pub node_id: Vec<i64>,
  #[prost(sint64, repeated, tag = "4")]
  pub number: Vec<i64>,
  #[prost(uint32, repeated, tag = "5")]
  pub text_at: Vec<u32>,
  #[prost(string, repeated, tag = "6")]
  pub text: Vec<String>,
  #[prost(sint64, repeated, tag = "7")]
  pub lon: Vec<i64>,
  #[prost(sint64, repeated, tag = "8")]
  pub lat: Vec<i64>,
}

#[derive(prost::Message)]
pub struct admin_levels_moved_msg {
  #[prost(uint64, repeated, tag = "1")]
  pub from: Vec<u64>,
  #[prost(uint64, repeated, tag = "2")]
  pub to: Vec<u64>,
}

#[derive(prost::Message)]
pub struct admin_levels_removed_msg {
  #[prost(uint64, repeated, tag = "1")]
  pub admin_level_id: Vec<u64>,
}

#[derive(prost::Message)]
pub struct index_msg {
  #[prost(uint64, repeated, tag = "1")]
  pub first_admin_level_id: Vec<u64>,
  #[prost(uint32, repeated, tag = "2")]
  pub length: Vec<u32>,
}
