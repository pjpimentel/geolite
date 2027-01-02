use super::course::heading;
use crate::presets::street_suffixes_preset;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct street_side {
  pub street_id: i64,
  pub heading: Option<heading>,
  pub part: Option<u16>,
}

impl street_side {
  fn suffix(&self, words: &street_suffixes_preset) -> Option<String> {
    self.heading.map(|heading| {
      let way = match heading {
        heading::north => words.northbound,
        heading::east => words.eastbound,
        heading::south => words.southbound,
        heading::west => words.westbound,
      };
      format!("({way})")
    })
  }

  pub fn named(&self, name: &str, words: &street_suffixes_preset) -> String {
    match self.suffix(words) {
      Some(suffix) => format!("{name} {suffix}"),
      None => name.to_string(),
    }
  }
}

pub fn without_suffixes(text: &str) -> String {
  let mut kept = String::with_capacity(text.len());
  let mut rest = text;
  while let Some((before, opened)) = rest.split_once('(') {
    let Some((inside, after)) = opened.split_once(')') else {
      break;
    };
    kept.push_str(before);
    if !is_a_suffix(inside) {
      kept.push_str(&format!("({inside})"));
    }
    rest = after;
  }
  kept.push_str(rest);
  kept
}

fn is_a_suffix(inside: &str) -> bool {
  let inside = inside.trim().to_lowercase();
  crate::presets::street_suffixes().any(|words| {
    let ways = [words.northbound, words.eastbound, words.southbound, words.westbound];
    let after_the_way = ways
      .iter()
      .find_map(|way| inside.strip_prefix(way))
      .map(|after| after.trim_start_matches([',', ' ']));
    let part = after_the_way.unwrap_or(&inside);
    let is_a_part = part
      .strip_prefix(words.part)
      .is_some_and(|number| number.trim().parse::<u16>().is_ok());
    is_a_part || (after_the_way.is_some() && part.is_empty())
  })
}
