use crate::common::ask::ask;
use crate::common::query::{first, name_at};
use crate::quality::country_of;
use serde_json::json;

const STREET: &str = "paseo colon, san jose, costa rica";
const STREET_POINT: &str = "9.9352501,-84.0939134";

#[test]
#[ignore]
fn _00_00_equal_names_of_neighbouring_admin_levels_are_written_once() {
  let w = country_of("cr").world();
  let s = w.start_server();

  for (input, position, label) in [
    (
      STREET,
      0,
      "Paseo Colón, Hospital, San José, Costa Rica, 10103",
    ),
    (
      STREET_POINT,
      1,
      "Paseo Colón, 42, Hospital, San José, Costa Rica, 10103",
    ),
  ] {
    let answer = w.assert_both(&s, &ask(input), &json!({}));
    let street = &answer["matches"][position];
    assert_eq!(street["friendly_name"], label, "{input}");
    assert_eq!(name_at(street, 4).as_deref(), Some("San José"), "{input}");
    assert_eq!(name_at(street, 6).as_deref(), Some("San José"), "{input}");
  }
}

#[test]
#[ignore]
fn _00_01_the_name_of_the_answer_itself_is_kept_before_an_equal_one() {
  let w = country_of("cr").world();
  let s = w.start_server();

  w.assert_both(
    &s,
    &ask("palmares, alajuela"),
    &json!({ "matches": [
      { "friendly_name": "Palmares, Palmares, Alajuela, Costa Rica, 20701" },
      { "friendly_name": "Palmares, Alajuela, Costa Rica" },
    ] }),
  );
}

#[test]
#[ignore]
fn _00_02_a_friendly_name_format_writes_every_level_it_names() {
  let w = country_of("cr").world();
  let s = w.start_server();
  let format = "{admin_level_12_name}, {admin_level_6_name}, {admin_level_4_name}";

  let answer = w.assert_both(&s, &ask(STREET).friendly_name_format(format), &json!({}));

  assert_eq!(
    first(&answer)["friendly_name"],
    "Paseo Colón, San José, San José"
  );
}
