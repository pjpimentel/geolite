#[derive(Clone, Copy)]
pub enum way_filter {
  include_place_neighbourhood,
  include_place_suburb,
  include_highway_or_place_square,
  exclude_place_neighbourhood,
  exclude_place_suburb,
  exclude_highway_not_a_road,
  exclude_building,
}
