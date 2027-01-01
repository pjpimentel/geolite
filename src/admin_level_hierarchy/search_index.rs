use rusqlite::Connection;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use tantivy::{
  DocId, Index, IndexReader, IndexWriter, Score, Searcher, SegmentReader, TantivyDocument, Term,
  collector::TopDocs,
  query::{
    BooleanQuery, BoostQuery, FuzzyTermQuery, Occur, PhraseQuery, Query, TermQuery,
    doc_predicate_query::{DocPredicateQuery, FunctionPredicate},
  },
  schema::{
    FAST, Field, IndexRecordOption, NumericOptions, Schema, TextFieldIndexing, TextOptions,
  },
  tokenizer::{AsciiFoldingFilter, LowerCaser, SimpleTokenizer, TextAnalyzer},
};

use super::{paths, repository};
use crate::admin_level::level;
use crate::house_number::token::without_compound_numbers;
use crate::presets::{index_addresses_preset, text_transformation};
use crate::progress_report;

const EVERY_TRANSFORMATION: &[text_transformation] =
  &[text_transformation::lowercase, text_transformation::fold_accents];

// exact and fuzzy matches carry separate boosts per field because tantivy scores a fuzzy match
// with the idf of the indexed term it landed on, not the query's: a common query token that
// fuzzy-matches a rare indexed term would inherit the rare term's idf and outrank real matches.
// an exact TermQuery in parallel with the larger boost keeps exact matches on top and lets the
// fuzzy ones compete only when nothing exact matched. the phrase boost fires only when the query
// tokens appear contiguous and in order, and is large enough to dominate the base bm25. the
// transformed fields hold the text under the `text_transformations` of the preset alone; their
// boosts break ties when the document was indexed in the form the question takes under them.
#[derive(Clone, Copy)]
pub struct tantivy_boosts {
  pub name_exact: f32,
  pub name_fuzzy: f32,
  pub name_phrase: f32,
  pub name_transformed: f32,
  pub hier_exact: f32,
  pub hier_fuzzy: f32,
  pub hier_phrase: f32,
  pub hier_transformed: f32,
}

// short tokens (post codes, abbreviations) collide easily, so they get one edit of tolerance;
// longer ones tolerate two without losing precision
fn fuzzy_distance_for(token: &str) -> u8 {
  if token.chars().count() < 4 { 1 } else { 2 }
}

const WRITER_MEMORY_BUDGET: usize = 50_000_000;

#[derive(Clone, Copy)]
struct text_fields {
  name: Field,
  hier: Field,
}

struct index_fields {
  admin_level_id: Field,
  ordinal: Field,
  admin_level: Field,
  folded: text_fields,
  transformed: Option<text_fields>,
}

fn text_options(
  transformations: &[text_transformation],
  recorded: IndexRecordOption,
) -> TextOptions {
  let indexing = TextFieldIndexing::default()
    .set_tokenizer(tokenizer_name(transformations))
    .set_index_option(recorded);
  TextOptions::default().set_indexing_options(indexing)
}

fn schema(transformations: &[text_transformation]) -> (Schema, index_fields) {
  let mut builder = Schema::builder();
  let admin_level_id = builder.add_u64_field("admin_level_id", FAST);
  let ordinal = builder.add_u64_field("ordinal", FAST);
  let admin_level = builder.add_u64_field("admin_level", NumericOptions::default().set_indexed());
  let mut add = |name: &str, hier: &str, options: TextOptions| text_fields {
    name: builder.add_text_field(name, options.clone()),
    hier: builder.add_text_field(hier, options),
  };
  let folded = add(
    "name",
    "hier",
    text_options(EVERY_TRANSFORMATION, IndexRecordOption::WithFreqsAndPositions),
  );
  let is_folded = tokenizer_name(transformations) == tokenizer_name(EVERY_TRANSFORMATION);
  let transformed = (!is_folded).then(|| {
    add(
      "name_transformed",
      "hier_transformed",
      text_options(transformations, IndexRecordOption::WithFreqs),
    )
  });
  let fields = index_fields {
    admin_level_id,
    ordinal,
    admin_level,
    folded,
    transformed,
  };
  (builder.build(), fields)
}

fn text_fields_of(schema: &Schema, name: &str, hier: &str) -> Option<text_fields> {
  Some(text_fields {
    name: schema.get_field(name).ok()?,
    hier: schema.get_field(hier).ok()?,
  })
}

fn build_entity_text(name: &str, post_code: Option<&str>) -> String {
  match post_code.map(str::trim).filter(|s| !s.is_empty()) {
    Some(pc) => {
      let digits: String = pc.chars().filter(char::is_ascii_digit).collect();
      if digits.is_empty() || digits == pc {
        format!("{name} {pc}")
      } else {
        format!("{name} {pc} {digits}")
      }
    }
    None => name.to_string(),
  }
}

fn tokenizer_name(transformations: &[text_transformation]) -> &'static str {
  match (
    transformations.contains(&text_transformation::lowercase),
    transformations.contains(&text_transformation::fold_accents),
  ) {
    (true, true) => "geolite_ascii",
    (true, false) => "geolite_lower",
    (false, true) => "geolite_unaccented",
    (false, false) => "geolite_strict",
  }
}

fn analyzer_of(transformations: &[text_transformation]) -> TextAnalyzer {
  let mut builder = TextAnalyzer::builder(SimpleTokenizer::default()).dynamic();
  if transformations.contains(&text_transformation::lowercase) {
    builder = builder.filter_dynamic(LowerCaser);
  }
  if transformations.contains(&text_transformation::fold_accents) {
    builder = builder.filter_dynamic(AsciiFoldingFilter);
  }
  builder.build()
}

fn register_tokenizers(index: &Index) {
  for transformations in [
    EVERY_TRANSFORMATION,
    &[text_transformation::lowercase],
    &[text_transformation::fold_accents],
    &[],
  ] {
    index
      .tokenizers()
      .register(tokenizer_name(transformations), analyzer_of(transformations));
  }
}

pub struct search_hit {
  pub admin_level_id: i64,
  pub ordinal: u8,
  pub score: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum search_tier {
  every_token,
  without_optional,
  loose,
}

impl search_tier {
  pub const WALK: [search_tier; 3] = [
    search_tier::every_token,
    search_tier::without_optional,
    search_tier::loose,
  ];
}

struct transformed_fields {
  fields: text_fields,
  analyzer: TextAnalyzer,
}

impl transformed_fields {
  fn of(index: &Index, fields: text_fields) -> Option<Self> {
    let analyzer = index.tokenizer_for_field(fields.name).ok()?;
    Some(transformed_fields { fields, analyzer })
  }
}

pub struct tantivy_index {
  reader: IndexReader,
  admin_level_field: Field,
  folded: text_fields,
  transformed: Option<transformed_fields>,
  boosts: tantivy_boosts,
  spellings: query_spellings,
  search_compound_numbers: bool,
}

pub fn destroy(index_path: &Path) {
  let _ = std::fs::remove_dir_all(index_path);
}

pub fn run(
  conn: &Connection,
  index_path: &Path,
  progress: impl Fn(progress_report),
) -> tantivy_index {
  let total = repository::count(conn) as u64;
  progress(progress_report {
    total: Some(total),
    processed: 0,
  });
  let index = build(conn, index_path);
  progress(progress_report {
    total: Some(total),
    processed: total,
  });
  index
}

fn index_preset_of(iso: Option<&str>) -> index_addresses_preset {
  crate::presets::for_country(iso).index_addresses
}

fn with_level_alias(name: &str, admin_level: level, preset: &index_addresses_preset) -> String {
  preset
    .level_aliases
    .iter()
    .find(|(at, aliased, _)| *at == admin_level && aliased.eq_ignore_ascii_case(name))
    .map_or_else(|| name.to_string(), |(_, _, alias)| format!("{name} {alias}"))
}

fn with_road_ref(name: &str, road_ref: Option<&str>) -> String {
  let mut text = name.to_string();
  for each_ref in road_ref.into_iter().flat_map(|refs| refs.split(';')).map(str::trim) {
    if each_ref.is_empty() {
      continue;
    }
    text.push(' ');
    text.push_str(each_ref);
    let compact: String = each_ref.chars().filter(char::is_ascii_alphanumeric).collect();
    if compact != each_ref {
      text.push(' ');
      text.push_str(&compact);
    }
  }
  text
}

// whole words only, unlike the abbreviations: a substring `1` would rewrite `1025` and `um` would
// rewrite `cumbuco`. the table runs ascending and is read reversed, so a compound (`vinte e cinco`)
// is replaced before its parts (`vinte`, `cinco`)
fn expand_spelled_numbers(text: &str, spelled_numbers: &[(&str, &str)]) -> String {
  let padded = format!(" {} ", text.to_lowercase());
  let mut as_digits = padded.clone();
  let mut as_words = padded.clone();
  for (digits, words) in spelled_numbers.iter().rev() {
    as_digits = as_digits.replace(&format!(" {words} "), &format!(" {digits} "));
    as_words = as_words.replace(&format!(" {digits} "), &format!(" {words} "));
  }
  let mut joined = text.to_string();
  for variant in [as_digits, as_words] {
    if variant != padded {
      joined.push(' ');
      joined.push_str(variant.trim());
    }
  }
  joined
}

fn folded_text(text: &str, preset: &index_addresses_preset) -> String {
  expand_spelled_numbers(text, preset.spelled_numbers)
}

// the token typed is always asked as well, never replaced: `al` is alameda and also alagoas
#[derive(Default)]
struct query_spellings {
  also: HashMap<String, Vec<String>>,
  in_phrase: HashMap<String, String>,
}

impl query_spellings {
  fn of(preset: &crate::presets::preset) -> Self {
    let mut spellings = Self::default();
    let single = |word: &str| -> Option<String> {
      let mut tokens = tokenize(word);
      (tokens.len() == 1).then(|| tokens.remove(0))
    };
    for (word, abbreviations) in preset.street_kinds {
      let Some(full) = single(word) else { continue };
      for short in abbreviations.iter().filter_map(|a| single(a)) {
        spellings.in_phrase.insert(short.clone(), full.clone());
        spellings.also.entry(short).or_default().push(full.clone());
      }
    }
    for (abbreviation, word) in preset.index_addresses.abbreviations {
      let (Some(short), Some(full)) = (single(abbreviation), single(word)) else { continue };
      spellings.also.entry(short.clone()).or_default().push(full.clone());
      spellings.also.entry(full).or_default().push(short);
    }
    spellings
  }

  fn of_token<'a>(&'a self, token: &'a str) -> impl Iterator<Item = &'a str> {
    std::iter::once(token).chain(self.also.get(token).into_iter().flatten().map(String::as_str))
  }

  fn in_phrase<'a>(&'a self, token: &'a str) -> &'a str {
    self.in_phrase.get(token).map_or(token, String::as_str)
  }
}

impl tantivy_index {
  pub fn coverage_tokens(&self, text: &str) -> Vec<String> {
    tokenize(text)
      .into_iter()
      .map(|token| self.spellings.in_phrase(&token).to_string())
      .collect()
  }
}

// tantivy sums the clauses of a query in an order it picks per segment, so two documents of the
// same text score an ulp apart when they fall in different ones; within one segment they tie
fn merge_into_one_segment(index: &Index) {
  let segments = index
    .searchable_segment_ids()
    .expect("failed to list the tantivy segments");
  if segments.len() < 2 {
    return;
  }
  let mut merger: IndexWriter = index
    .writer_with_num_threads(1, WRITER_MEMORY_BUDGET)
    .expect("failed to create the tantivy merger");
  merger
    .merge(&segments)
    .wait()
    .expect("failed to merge the tantivy segments");
  merger
    .garbage_collect_files()
    .wait()
    .expect("failed to delete the merged tantivy segments");
  merger
    .wait_merging_threads()
    .expect("failed to finish the tantivy merge");
}

pub fn build(conn: &Connection, index_path: &Path) -> tantivy_index {
  let boosts = crate::presets::DEFAULT.index_addresses.boosts;
  destroy(index_path);
  std::fs::create_dir_all(index_path).expect("failed to create tantivy index dir");

  let rows = crate::admin_level::repository::load_all_names(conn);
  let country = rows.iter().find_map(|row| row.country_iso_code.as_deref());
  let (schema, fields) = schema(index_preset_of(country).text_transformations);
  let index = Index::create_in_dir(index_path, schema)
    .expect("failed to create tantivy index");
  register_tokenizers(&index);

  // the entity text carries the post code in its original form and digits-only, so that
  // "01310-100" and "01310100" both find the document: the simple tokenizer splits on the hyphen,
  // giving ["01310", "100"], while the digits-only form stays one token
  let mut names_map: HashMap<i64, String> = HashMap::new();
  let mut levels_map: HashMap<i64, u64> = HashMap::new();
  // the index preset of a row is its country's; a row written before the country reached every
  // row borrows the one of the country on its path
  let mut presets_map: HashMap<i64, index_addresses_preset> = HashMap::new();
  let mut country_rows: HashMap<i64, index_addresses_preset> = HashMap::new();
  for row in &rows {
    let preset = index_preset_of(row.country_iso_code.as_deref());
    let name = with_road_ref(
      &with_level_alias(&row.name, row.admin_level, &preset),
      row.road_ref.as_deref(),
    );
    names_map.insert(row.id, build_entity_text(&name, row.post_code.as_deref()));
    levels_map.insert(row.id, row.admin_level.value() as u64);
    if row.country_iso_code.is_some() {
      presets_map.insert(row.id, preset);
      if row.admin_level == level::country {
        country_rows.insert(row.id, preset);
      }
    }
  }

  let mut writer = index
    .writer(WRITER_MEMORY_BUDGET)
    .expect("failed to create tantivy writer");

  // one document per path of every area the hierarchy knows, in id order
  let edges = repository::load_all_edges(conn);
  let mut ids: Vec<i64> = edges.keys().copied().collect();
  ids.sort_unstable();
  for id in ids {
    let own_name = names_map.get(&id).cloned().unwrap_or_default();
    let admin_level = levels_map.get(&id).copied().unwrap_or(0);
    for (ordinal, path) in paths::paths_of(id, &edges).iter().enumerate() {
      let preset = presets_map
        .get(&id)
        .or_else(|| path.iter().find_map(|aid| country_rows.get(aid)))
        .copied()
        .unwrap_or_else(|| index_preset_of(None));
      let own_name_folded = folded_text(&own_name, &preset);
      let hier_text: String = path
        .iter()
        .filter_map(|aid| names_map.get(aid).cloned())
        .collect::<Vec<_>>()
        .join(" ");
      let hier_text_folded = folded_text(&hier_text, &preset);
      let mut doc = TantivyDocument::default();
      doc.add_u64(fields.admin_level_id, id as u64);
      doc.add_u64(fields.ordinal, ordinal as u64);
      doc.add_u64(fields.admin_level, admin_level);
      doc.add_text(fields.folded.name, &own_name_folded);
      doc.add_text(fields.folded.hier, &hier_text_folded);
      if let Some(transformed) = fields.transformed {
        doc.add_text(transformed.name, &own_name);
        doc.add_text(transformed.hier, &hier_text);
      }
      writer
        .add_document(doc)
        .expect("failed to add tantivy document");
    }
  }
  writer.commit().expect("failed to commit tantivy writer");
  writer
    .wait_merging_threads()
    .expect("failed to finish the merges of the tantivy writer");
  merge_into_one_segment(&index);

  let reader = index
    .reader()
    .expect("failed to open tantivy reader");
  tantivy_index {
    reader,
    admin_level_field: fields.admin_level,
    folded: fields.folded,
    transformed: fields.transformed.and_then(|fields| transformed_fields::of(&index, fields)),
    boosts,
    spellings: query_spellings::default(),
    search_compound_numbers: true,
  }
}

pub fn load(
  index_path: &Path,
  boosts: tantivy_boosts,
  preset: &crate::presets::preset,
) -> Option<tantivy_index> {
  let index = open_index(index_path)?;
  register_tokenizers(&index);
  let reader = index.reader().ok()?;
  let schema = index.schema();
  let id_field = schema.get_field("admin_level_id").ok()?;
  // an index written before the id became a fast field cannot break ties: refused, so the caller
  // asks for a rebuild instead of answering an empty result set
  if !schema.get_field_entry(id_field).is_fast() {
    return None;
  }
  // an index written before the path ordinal cannot tell two paths of one area apart
  let ordinal = schema.get_field("ordinal").ok()?;
  if !schema.get_field_entry(ordinal).is_fast() {
    return None;
  }
  let admin_level_field = schema.get_field("admin_level").ok()?;
  Some(tantivy_index {
    reader,
    admin_level_field,
    folded: text_fields_of(&schema, "name", "hier")?,
    transformed: text_fields_of(&schema, "name_transformed", "hier_transformed")
      .and_then(|fields| transformed_fields::of(&index, fields)),
    boosts,
    spellings: query_spellings::of(preset),
    search_compound_numbers: preset.index_addresses.search_compound_numbers,
  })
}

fn open_index(path: &Path) -> Option<Index> {
  if path.is_dir() {
    return Index::open_in_dir(path).ok();
  }
  let packed = crate::database::pack::packed_base::open(path)?;
  Index::open(crate::database::packed_directory::packed_directory::new(packed)).ok()
}

pub fn coverage<'a>(
  query_tokens: &[String],
  own: (&'a str, Option<&'a str>),
  ancestors: impl Iterator<Item = (&'a str, Option<&'a str>)>,
) -> f32 {
  if query_tokens.is_empty() {
    return 0.0;
  }
  // one text, tokenized once: every call to `tokenize` builds an analyzer
  let mut text = build_entity_text(own.0, own.1);
  for (name, post_code) in ancestors {
    text.push(' ');
    text.push_str(&build_entity_text(name, post_code));
  }
  let doc_tokens: HashSet<String> = tokenize(&text).into_iter().collect();
  let hits = query_tokens
    .iter()
    .filter(|t| doc_tokens.contains(t.as_str()))
    .count();
  hits as f32 / query_tokens.len() as f32
}

// the same pipeline the build runs (lower case, ascii folding), so query and document tokens
// agree; a one-shot analyzer, because reusing the index's would mean loading it from the registry
pub(crate) fn tokenize(text: &str) -> Vec<String> {
  tokens_of(&mut analyzer_of(EVERY_TRANSFORMATION), text)
}

fn tokens_of(analyzer: &mut TextAnalyzer, text: &str) -> Vec<String> {
  let mut tokens = Vec::new();
  let mut stream = analyzer.token_stream(text);
  while let Some(t) = stream.next() {
    tokens.push(t.text.clone());
  }
  tokens
}

type clause = (Occur, Box<dyn Query>);

// the loose query tests every document of the index against the region: the bits discard almost all
// of them, because hashing every id of a large base (8.5 million documents) costs 60 ms more
struct id_filter {
  bits: Vec<u64>,
  mask: u64,
  ids: HashSet<u64>,
}

impl id_filter {
  fn of(ids: &[i64]) -> Self {
    let size = (ids.len() as u64 * 32).next_power_of_two().max(1 << 16);
    let mut filter = id_filter {
      bits: vec![0; (size / 64) as usize],
      mask: size - 1,
      ids: ids.iter().map(|&id| id as u64).collect(),
    };
    for &id in ids {
      let at = id as u64 & filter.mask;
      filter.bits[(at / 64) as usize] |= 1 << (at % 64);
    }
    filter
  }

  fn holds(&self, id: u64) -> bool {
    let at = id & self.mask;
    self.bits[(at / 64) as usize] >> (at % 64) & 1 == 1
      && self.ids.contains(&id)
  }
}

fn id_among(ids: &[i64]) -> DocPredicateQuery {
  let allowed = Arc::new(id_filter::of(ids));
  FunctionPredicate::from(move |segment_reader: &SegmentReader| {
    let ids = segment_reader.fast_fields().u64("admin_level_id")?;
    let allowed = Arc::clone(&allowed);
    Ok(move |doc: DocId| ids.first(doc).is_some_and(|id| allowed.holds(id)))
  })
  .into()
}

fn boosted(query: impl Query + 'static, boost: f32) -> Box<dyn Query> {
  Box::new(BoostQuery::new(Box::new(query), boost))
}

// a Should clause per token against each field: it fires only when the document was indexed in
// the identical form, which breaks ties between "Praça" and "Praca"
fn bonus_clauses(tokens: &[String], fields: [(Field, f32); 2]) -> Vec<clause> {
  let mut clauses: Vec<clause> = Vec::with_capacity(tokens.len() * 2);
  for token in tokens {
    for (field, boost) in fields {
      let term = TermQuery::new(Term::from_field_text(field, token), IndexRecordOption::WithFreqs);
      clauses.push((Occur::Should, boosted(term, boost)));
    }
  }
  clauses
}

// comparing the score at the precision the api answers leaves a tie to the id and the ordinal
fn rounded_score(score: Score) -> Score {
  (score * 1_000.0).round() / 1_000.0
}

fn run_query(searcher: &Searcher, query: BooleanQuery, limit: usize) -> Vec<search_hit> {
  // the tie-break has to be the collector's own key: `order_by_score` prunes with block-wand and
  // drops a document that merely ties the current threshold, so a sort afterwards would still see
  // a different set of hits per segment layout
  let by_score_then_id_then_ordinal =
    TopDocs::with_limit(limit).tweak_score(|segment_reader: &SegmentReader| {
      let ids = segment_reader
        .fast_fields()
        .u64("admin_level_id")
        .expect("admin_level_id is a fast field");
      let ordinals = segment_reader
        .fast_fields()
        .u64("ordinal")
        .expect("ordinal is a fast field");
      move |doc: DocId, score: Score| {
        (
          rounded_score(score),
          std::cmp::Reverse(ids.first(doc).unwrap_or(u64::MAX)),
          std::cmp::Reverse(ordinals.first(doc).unwrap_or(u64::MAX)),
        )
      }
    });
  searcher
    .search(&query, &by_score_then_id_then_ordinal)
    .unwrap_or_default()
    .into_iter()
    .map(
      |((score, std::cmp::Reverse(id), std::cmp::Reverse(ordinal)), _)| search_hit {
        admin_level_id: id as i64,
        ordinal: ordinal.min(u8::MAX as u64) as u8,
        score,
      },
    )
    .collect()
}

impl tantivy_index {
  // one of the three queries, walked by the caller in the order of `search_tier::WALK`, the next
  // one only when the one before answered nothing. a house number is a word no document holds:
  // without the middle one the whole query would go to the loose one, where a document repeating
  // half of the query outranks the one covering everything but the number
  pub fn search(
    &self,
    tier: search_tier,
    query: &str,
    optional_words: &[&str],
    limit: usize,
    last_admin_levels: Option<&[level]>,
    allowed_ids: Option<&[i64]>,
  ) -> Vec<search_hit> {
    let query = self.searched_text(query);
    let query = query.as_ref();
    let tokens = tokenize(query);
    if tokens.is_empty() {
      return vec![];
    }
    let mut clauses = match tier {
      search_tier::every_token => self.strict_clauses(query, &tokens, &HashSet::new()),
      search_tier::without_optional => {
        let optional: HashSet<String> = optional_words
          .iter()
          .flat_map(|word| tokenize(word))
          .collect();
        // with no token left to demand, the filters would be the only Must clauses and every
        // document they let through would come back, scored or not
        let demands_a_token = tokens.iter().any(|token| !optional.contains(token));
        if optional.is_empty() || !demands_a_token {
          return vec![];
        }
        self.strict_clauses(query, &tokens, &optional)
      }
      search_tier::loose => self.loose_clauses(&tokens),
    };
    clauses.extend(self.filter_clauses(last_admin_levels, allowed_ids));
    run_query(&self.reader.searcher(), BooleanQuery::new(clauses), limit)
  }

  fn searched_text<'a>(&self, query: &'a str) -> Cow<'a, str> {
    if self.search_compound_numbers {
      return Cow::Borrowed(query);
    }
    let stripped = without_compound_numbers(query);
    if stripped.is_empty() { Cow::Borrowed(query) } else { Cow::Owned(stripped) }
  }

  fn strict_clauses(
    &self,
    query: &str,
    tokens: &[String],
    optional: &HashSet<String>,
  ) -> Vec<clause> {
    let mut clauses: Vec<clause> = tokens
      .iter()
      .map(|token| {
        let mut spelled: Vec<clause> = Vec::new();
        for spelling in self.spellings.of_token(token) {
          for (field, boost) in [
            (self.folded.name, self.boosts.name_exact),
            (self.folded.hier, self.boosts.hier_exact),
          ] {
            let term = TermQuery::new(
              Term::from_field_text(field, spelling),
              IndexRecordOption::WithFreqs,
            );
            spelled.push((Occur::Should, boosted(term, boost)));
          }
        }
        let token_query = BooleanQuery::new(spelled);
        let occur = if optional.contains(token) {
          Occur::Should
        } else {
          Occur::Must
        };
        (occur, Box::new(token_query) as Box<dyn Query>)
      })
      .collect();

    // a phrase bonus when the demanded tokens appear contiguous and in order, which tells apart
    // documents sharing the same terms in a different order; meaningless for a single token
    let demanded: Vec<&String> = tokens
      .iter()
      .filter(|token| !optional.contains(*token))
      .collect();
    if demanded.len() >= 2 {
      for (field, boost) in [
        (self.folded.name, self.boosts.name_phrase),
        (self.folded.hier, self.boosts.hier_phrase),
      ] {
        let terms: Vec<Term> = demanded
          .iter()
          .map(|t| Term::from_field_text(field, self.spellings.in_phrase(t)))
          .collect();
        clauses.push((Occur::Should, boosted(PhraseQuery::new(terms), boost)));
      }
    }

    if let Some(transformed) = &self.transformed {
      clauses.extend(bonus_clauses(
        &tokens_of(&mut transformed.analyzer.clone(), query),
        [
          (transformed.fields.name, self.boosts.name_transformed),
          (transformed.fields.hier, self.boosts.hier_transformed),
        ],
      ));
    }
    clauses
  }

  fn loose_clauses(&self, tokens: &[String]) -> Vec<clause> {
    let mut clauses: Vec<clause> = Vec::with_capacity(tokens.len() * 4);
    for token in tokens {
      let distance = fuzzy_distance_for(token);
      for (field, exact_boost, fuzzy_boost) in [
        (self.folded.name, self.boosts.name_exact, self.boosts.name_fuzzy),
        (self.folded.hier, self.boosts.hier_exact, self.boosts.hier_fuzzy),
      ] {
        let term = Term::from_field_text(field, token);
        clauses.push((
          Occur::Should,
          boosted(TermQuery::new(term.clone(), IndexRecordOption::WithFreqs), exact_boost),
        ));
        clauses.push((
          Occur::Should,
          boosted(FuzzyTermQuery::new(term, distance, true), fuzzy_boost),
        ));
        for spelling in self.spellings.of_token(token).skip(1) {
          let term = TermQuery::new(
            Term::from_field_text(field, spelling),
            IndexRecordOption::WithFreqs,
          );
          clauses.push((Occur::Should, boosted(term, exact_boost)));
        }
      }
    }
    clauses
  }

  // both filters are Must clauses with boost 0.0: they restrict the document set without touching
  // the score, so the bm25 ranking stays purely textual
  fn filter_clauses(
    &self,
    last_admin_levels: Option<&[level]>,
    allowed_ids: Option<&[i64]>,
  ) -> Vec<clause> {
    let mut clauses: Vec<clause> = Vec::new();
    if let Some(levels) = last_admin_levels {
      let shoulds: Vec<clause> = levels
        .iter()
        .map(|level| {
          let term = Term::from_field_u64(self.admin_level_field, level.value() as u64);
          (
            Occur::Should,
            Box::new(TermQuery::new(term, IndexRecordOption::Basic)) as Box<dyn Query>,
          )
        })
        .collect();
      clauses.push((Occur::Must, boosted(BooleanQuery::new(shoulds), 0.0)));
    }
    if let Some(ids) = allowed_ids {
      clauses.push((Occur::Must, boosted(id_among(ids), 0.0)));
    }
    clauses
  }
}
