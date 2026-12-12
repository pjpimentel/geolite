#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum place_value {
  neighbourhood,
  suburb,
  square,
}

impl place_value {
  pub fn value(self) -> &'static str {
    match self {
      place_value::neighbourhood => "neighbourhood",
      place_value::suburb => "suburb",
      place_value::square => "square",
    }
  }
}

pub const NOT_A_ROAD: &[&str] = &[
  "bus_stop",
  "corridor",
  "planned",
  "platform",
  "proposed",
  "rest_area",
  "services",
];
