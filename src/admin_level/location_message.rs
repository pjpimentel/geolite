#[derive(prost::Message)]
pub struct location_header_msg {
  #[prost(uint32, tag = "1")]
  pub version: u32,
}

#[derive(prost::Message)]
pub struct cells_block_msg {
  #[prost(uint32, repeated, tag = "1")]
  pub cell: Vec<u32>,
  #[prost(uint32, repeated, tag = "2")]
  pub admin_level_count: Vec<u32>,
  #[prost(uint64, repeated, tag = "3")]
  pub admin_level_id: Vec<u64>,
}

#[derive(prost::Message)]
pub struct location_index_msg {
  #[prost(uint32, repeated, tag = "1")]
  pub block: Vec<u32>,
  #[prost(uint32, repeated, tag = "2")]
  pub length: Vec<u32>,
  #[prost(message, optional, tag = "3")]
  pub large: Option<large_admin_levels_msg>,
}

#[derive(prost::Message)]
pub struct large_admin_levels_msg {
  #[prost(uint64, repeated, tag = "1")]
  pub admin_level_id: Vec<u64>,
  #[prost(sint32, repeated, tag = "2")]
  pub min_lon: Vec<i32>,
  #[prost(sint32, repeated, tag = "3")]
  pub max_lon: Vec<i32>,
  #[prost(sint32, repeated, tag = "4")]
  pub min_lat: Vec<i32>,
  #[prost(sint32, repeated, tag = "5")]
  pub max_lat: Vec<i32>,
}
