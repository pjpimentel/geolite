#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum traffic {
  both_ways,
  along_the_points,
  against_the_points,
}

impl traffic {
  pub fn of(oneway: Option<&str>, junction: Option<&str>) -> Self {
    match (oneway, junction) {
      (Some("YES" | "TRUE" | "1"), _) => traffic::along_the_points,
      (Some("-1" | "REVERSE"), _) => traffic::against_the_points,
      (None, Some("ROUNDABOUT" | "CIRCULAR")) => traffic::along_the_points,
      _ => traffic::both_ways,
    }
  }
}
