use super::scale::level;

pub type street_kinds = [(&'static str, &'static [&'static str])];

pub fn split<'a>(name: &'a str, kinds: &street_kinds) -> (Option<u8>, &'a str) {
  let Some((first, rest)) = name.split_once(' ') else {
    return (None, name);
  };
  let rest = rest.trim_start();
  if rest.is_empty() {
    return (None, name);
  }
  let first = first.to_lowercase();
  kinds
    .iter()
    .position(|(word, abbreviations)| *word == first || abbreviations.contains(&first.as_str()))
    .and_then(|at| u8::try_from(at).ok())
    .map_or((None, name), |id| (Some(id), rest))
}

pub fn compose(kind: Option<u8>, name: &str, kinds: &street_kinds) -> String {
  match kind.and_then(|id| kinds.get(usize::from(id))) {
    Some((word, _)) => format!("{} {name}", capitalized(word)),
    None => name.to_string(),
  }
}

fn capitalized(word: &str) -> String {
  let mut chars = word.chars();
  chars
    .next()
    .map(|first| first.to_uppercase().chain(chars).collect())
    .unwrap_or_default()
}

pub fn stored<'a>(
  name: &'a str,
  of: level,
  country_iso_code: Option<&str>,
) -> (Option<u8>, &'a str) {
  if of != level::street {
    return (None, name);
  }
  split(name, crate::presets::for_country(country_iso_code).street_kinds)
}

pub fn read(name: String, kind: Option<u8>, country_iso_code: Option<&str>) -> String {
  if kind.is_none() {
    return name;
  }
  compose(kind, &name, crate::presets::for_country(country_iso_code).street_kinds)
}
