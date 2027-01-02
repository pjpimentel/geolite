use geo::{Geometry, Haversine, Length, LineString, MultiLineString};
use rusqlite::Connection;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;

use super::entity::hierarchy_edges;
use super::paths::paths_of;
use super::repository;
use super::street_rows::{is_one_course, rows_of, sides_of, way};
use crate::admin_level::geometry::{fold_lines, lines_of, merged_way_ids, nearby_pairs};
use crate::admin_level::repository::{self as admin_level_repository, street_name_row};
use crate::admin_level::{admin_level, admin_level_id, level, street_kind, street_side};
use crate::house_number::repository as house_number_repository;
use crate::presets::segments_merge;
use crate::progress_report;

pub(super) const IDS_PER_READ: usize = 30_000;
const REACH_IN_METERS: f64 = 20.0;

pub struct piece {
  street_kind: Option<u8>,
  name: String,
  post_code: Option<String>,
  road_ref: Option<String>,
  two_way: bool,
  members: Vec<i64>,
  parents: Vec<i64>,
  parents_changed: bool,
}

impl piece {
  fn survivor(&self) -> i64 {
    self.members[0]
  }

  fn absorbed(&self) -> &[i64] {
    &self.members[1..]
  }
}

#[derive(Default)]
pub struct found_streets {
  pieces: Vec<piece>,
  sides: Vec<(i64, Option<street_side>)>,
}

impl found_streets {
  pub fn is_empty(&self) -> bool {
    self.pieces.is_empty() && self.sides.is_empty()
  }
}

#[derive(Default)]
pub struct fold_report {
  pub pieces: u64,
  pub absorbed: u64,
  pub numbers_moved: u64,
}

fn post_code_of(street: &street_name_row) -> Option<&str> {
  street
    .post_code
    .as_deref()
    .map(str::trim)
    .filter(|code| !code.is_empty())
}

fn shares_a_parent(a: &[i64], b: &[i64]) -> bool {
  let (mut at_a, mut at_b) = (0, 0);
  while at_a < a.len() && at_b < b.len() {
    match a[at_a].cmp(&b[at_b]) {
      Ordering::Less => at_a += 1,
      Ordering::Greater => at_b += 1,
      Ordering::Equal => return true,
    }
  }
  false
}

fn post_codes_agree(a: Option<&str>, b: Option<&str>) -> bool {
  a.is_none() || b.is_none() || a == b
}

fn union_of_parents<'a>(
  edges: &HashMap<i64, Vec<i64>>,
  members: impl Iterator<Item = &'a [i64]>,
) -> Vec<i64> {
  let union: BTreeSet<i64> = members.flat_map(|parents| parents.iter().copied()).collect();
  if union.len() < 2 {
    return union.into_iter().collect();
  }
  let above: HashSet<i64> = union
    .iter()
    .flat_map(|&parent| paths_of(parent, edges).into_iter().flatten())
    .collect();
  union
    .into_iter()
    .filter(|parent| !above.contains(parent))
    .collect()
}

fn candidate_groups<'a>(
  streets: &'a [street_name_row],
  edges: &HashMap<i64, Vec<i64>>,
  merge: segments_merge,
) -> Vec<Vec<&'a street_name_row>> {
  let mut by_name: HashMap<(Option<u8>, &str), Vec<&street_name_row>> = HashMap::new();
  for street in streets {
    if edges
      .get(&street.id)
      .is_some_and(|parents| !parents.is_empty())
    {
      let kind = match merge {
        segments_merge::kind_and_name => street.street_kind,
        segments_merge::name_only | segments_merge::no_merge => None,
      };
      by_name.entry((kind, street.name.as_str())).or_default().push(street);
    }
  }
  let mut groups: Vec<Vec<&street_name_row>> = by_name
    .into_values()
    .filter(|group| group.len() > 1 || group[0].side.is_some())
    .collect();
  for group in &mut groups {
    group.sort_by_key(|street| street.id);
  }
  groups.sort_by_key(|group| group[0].id);
  groups
}

struct grown_street {
  members: Vec<usize>,
  nearby: Vec<(usize, usize)>,
}

fn root_of(root: &mut [usize], mut member: usize) -> usize {
  while root[member] != member {
    root[member] = root[root[member]];
    member = root[member];
  }
  member
}

fn known_pairs(street_ids: &[Option<i64>]) -> Vec<(usize, usize)> {
  let mut first_of: HashMap<i64, usize> = HashMap::new();
  let mut pairs = Vec::new();
  for (member, street_id) in street_ids.iter().enumerate() {
    let Some(street_id) = *street_id else {
      continue;
    };
    let first = *first_of.entry(street_id).or_insert(member);
    if first != member {
      pairs.push((first, member));
    }
  }
  pairs
}

fn streets_of(
  lines: &[Vec<LineString<f64>>],
  kinds: &[Option<u8>],
  street_ids: &[Option<i64>],
  parents: &[&[i64]],
  codes: &[Option<&str>],
  edges: &HashMap<i64, Vec<i64>>,
) -> Vec<grown_street> {
  let mut pairs = nearby_pairs(lines, REACH_IN_METERS);
  pairs.retain(|&(a, b)| {
    kinds[a] == kinds[b] || is_one_course(&lines[a], &lines[b], REACH_IN_METERS)
  });
  let known = known_pairs(street_ids);
  let mut root: Vec<usize> = (0..lines.len()).collect();
  let mut root_parents: Vec<Vec<i64>> = parents.iter().map(|parents| parents.to_vec()).collect();
  let mut root_code: Vec<Option<&str>> = codes.to_vec();
  loop {
    let mut grew = false;
    for (&(a, b), already_known) in known
      .iter()
      .zip(std::iter::repeat(true))
      .chain(pairs.iter().zip(std::iter::repeat(false)))
    {
      let (root_a, root_b) = (root_of(&mut root, a), root_of(&mut root, b));
      let is_one_street = already_known
        || (shares_a_parent(&root_parents[root_a], &root_parents[root_b])
          && post_codes_agree(root_code[root_a], root_code[root_b]));
      if root_a == root_b || !is_one_street {
        continue;
      }
      let (kept, gone) = (root_a.min(root_b), root_a.max(root_b));
      let merged = if root_parents[root_a] == root_parents[root_b] {
        root_parents[root_a].clone()
      } else {
        union_of_parents(
          edges,
          [root_parents[root_a].as_slice(), root_parents[root_b].as_slice()].into_iter(),
        )
      };
      root_parents[kept] = merged;
      root_code[kept] = root_code[root_a].or(root_code[root_b]);
      root[gone] = kept;
      grew = true;
    }
    if !grew {
      break;
    }
  }

  let mut street_of_root: HashMap<usize, usize> = HashMap::new();
  let mut streets: Vec<grown_street> = Vec::new();
  let mut place_of: Vec<(usize, usize)> = Vec::with_capacity(lines.len());
  for member in 0..lines.len() {
    let street = *street_of_root
      .entry(root_of(&mut root, member))
      .or_insert_with(|| {
        streets.push(grown_street {
          members: Vec::new(),
          nearby: Vec::new(),
        });
        streets.len() - 1
      });
    place_of.push((street, streets[street].members.len()));
    streets[street].members.push(member);
  }
  for (a, b) in pairs {
    let ((street_a, at_a), (street_b, at_b)) = (place_of[a], place_of[b]);
    if street_a == street_b {
      streets[street_a].nearby.push((at_a, at_b));
    }
  }
  streets
}

fn longest_kind(
  members: &[usize],
  lines: &[Vec<LineString<f64>>],
  kinds: &[Option<u8>],
) -> Option<u8> {
  let mut meters_of: BTreeMap<Option<u8>, f64> = BTreeMap::new();
  for &member in members {
    *meters_of.entry(kinds[member]).or_default() +=
      lines[member].iter().map(|line| Haversine.length(line)).sum::<f64>();
  }
  meters_of
    .into_iter()
    .max_by(|a, b| a.1.total_cmp(&b.1))
    .and_then(|(kind, _)| kind)
}

// what every row of a street carries, whichever way its traffic goes: the index holds the street
// once, by its first row, and the others answer for the same words
struct whole_street {
  street_kind: Option<u8>,
  post_code: Option<String>,
  road_ref: Option<String>,
  parents: Vec<i64>,
}

impl whole_street {
  fn of(
    members: &[usize],
    group: &[&street_name_row],
    street_kind: Option<u8>,
    parents: &[&[i64]],
    codes: &[Option<&str>],
    edges: &HashMap<i64, Vec<i64>>,
  ) -> Self {
    let first = parents[members[0]];
    whole_street {
      street_kind,
      post_code: members.iter().find_map(|&member| codes[member]).map(str::to_owned),
      road_ref: members.iter().find_map(|&member| group[member].road_ref.clone()),
      parents: if members.iter().all(|&member| parents[member] == first) {
        first.to_vec()
      } else {
        union_of_parents(edges, members.iter().map(|&member| parents[member]))
      },
    }
  }

  fn is_told_by(&self, row: &street_name_row, parents: &[i64]) -> bool {
    self.street_kind == row.street_kind
      && self.post_code.as_deref() == post_code_of(row)
      && self.road_ref == row.road_ref
      && self.parents == parents
  }
}

fn batches<T>(items: &[T], weight: impl Fn(&T) -> usize) -> Vec<Range<usize>> {
  let mut ranges = Vec::new();
  let mut start = 0;
  let mut load = 0;
  for (at, item) in items.iter().enumerate() {
    let next = weight(item);
    if at > start && load + next > IDS_PER_READ {
      ranges.push(start..at);
      start = at;
      load = 0;
    }
    load += next;
  }
  if start < items.len() {
    ranges.push(start..items.len());
  }
  ranges
}

fn load_lines(conn: &Connection, ids: &[i64]) -> HashMap<i64, Vec<LineString<f64>>> {
  ids
    .chunks(IDS_PER_READ)
    .flat_map(|chunk| admin_level_repository::geometry_by_ids(conn, chunk))
    .map(|(id, geometry)| (id, lines_of(geometry.into_geometry())))
    .collect()
}

fn load_traced_lines(
  conn: &Connection,
  ids: &[i64],
) -> HashMap<i64, Vec<(u64, LineString<f64>)>> {
  let mut folded: HashMap<i64, merged_way_ids> = ids
    .chunks(IDS_PER_READ)
    .flat_map(|chunk| admin_level_repository::merged_way_ids_by_ids(conn, chunk))
    .collect();
  load_lines(conn, ids)
    .into_iter()
    .map(|(id, lines)| {
      let way_ids = folded
        .remove(&id)
        .map(|stored| stored.0)
        .filter(|way_ids| way_ids.len() == lines.len())
        .unwrap_or_else(|| vec![admin_level_id::from_raw(id as u64).osm_id(); lines.len()]);
      (id, way_ids.into_iter().zip(lines).collect())
    })
    .collect()
}

// resolving the hierarchy asks each row on its own, and the rows of a street carry the areas of all
pub(super) fn share_parents(conn: &Connection) {
  let mut rows_of_street: HashMap<i64, Vec<i64>> = HashMap::new();
  for street in admin_level_repository::load_street_names(conn) {
    if let Some(side) = street.side {
      rows_of_street.entry(side.street_id).or_default().push(street.id);
    }
  }
  if rows_of_street.is_empty() {
    return;
  }
  let edges = repository::load_all_edges(conn);
  let parents_of = |id: &i64| edges.get(id).map_or(&[][..], Vec::as_slice);
  let mut shared: Vec<hierarchy_edges> = Vec::new();
  for rows in rows_of_street.into_values() {
    let parents = union_of_parents(&edges, rows.iter().map(parents_of));
    shared.extend(rows.iter().filter(|id| parents_of(id) != parents).map(|&id| hierarchy_edges {
      admin_level_id: id,
      parents: parents.clone(),
    }));
  }
  repository::replace_parents(conn, &shared);
}

pub fn find(conn: &Connection, progress: impl Fn(progress_report)) -> found_streets {
  let country = crate::database::store::country_of_base(conn);
  let merge = crate::presets::for_country(country).merge_admin_levels_segments;
  if merge == segments_merge::no_merge {
    return found_streets::default();
  }
  let streets = admin_level_repository::load_street_names(conn);
  let edges = repository::load_all_edges(conn);
  let groups = candidate_groups(&streets, &edges, merge);

  let total = groups.len() as u64;
  progress(progress_report {
    total: Some(total),
    processed: 0,
  });
  let mut found = found_streets::default();
  let mut processed: u64 = 0;
  for range in batches(&groups, |group| group.len()) {
    let batch = &groups[range];
    let ids: Vec<i64> = batch.iter().flatten().map(|street| street.id).collect();
    let mut lines = load_lines(conn, &ids);
    for group in batch {
      let member_lines: Vec<Vec<LineString<f64>>> = group
        .iter()
        .map(|street| lines.remove(&street.id).unwrap_or_default())
        .collect();
      let parents: Vec<&[i64]> = group
        .iter()
        .map(|street| edges[&street.id].as_slice())
        .collect();
      let codes: Vec<Option<&str>> = group.iter().map(|&street| post_code_of(street)).collect();
      let kinds: Vec<Option<u8>> = group.iter().map(|street| street.street_kind).collect();
      let street_ids: Vec<Option<i64>> = group
        .iter()
        .map(|street| street.side.map(|side| side.street_id))
        .collect();
      for grown in streets_of(&member_lines, &kinds, &street_ids, &parents, &codes, &edges)
      {
        let ways: Vec<way> = grown
          .members
          .iter()
          .map(|&member| way {
            id: group[member].id,
            lines: &member_lines[member],
            two_way: group[member].two_way,
            street_id: street_ids[member],
          })
          .collect();
        let rows = rows_of(&ways, grown.nearby.iter().copied(), REACH_IN_METERS);
        let sides = sides_of(&ways, &rows);
        let kind = longest_kind(&grown.members, &member_lines, &kinds);
        let whole = whole_street::of(&grown.members, group, kind, &parents, &codes, &edges);
        for (row, side) in rows.iter().zip(sides) {
          let members: Vec<usize> = row.members.iter().map(|&at| grown.members[at]).collect();
          let first = members[0];
          if side != group[first].side {
            found.sides.push((group[first].id, side));
          }
          if members.len() < 2 && whole.is_told_by(group[first], parents[first]) {
            continue;
          }
          found.pieces.push(piece {
            street_kind: whole.street_kind,
            name: group[first].name.clone(),
            post_code: whole.post_code.clone(),
            road_ref: whole.road_ref.clone(),
            two_way: row.two_way,
            parents_changed: whole.parents != parents[first],
            members: members.iter().map(|&member| group[member].id).collect(),
            parents: whole.parents.clone(),
          });
        }
      }
    }
    processed += batch.len() as u64;
    progress(progress_report {
      total: Some(total),
      processed,
    });
  }
  found
}

pub fn fold(
  conn: &Connection,
  found: &found_streets,
  progress: impl Fn(progress_report),
) -> fold_report {
  let pieces = found.pieces.as_slice();
  let total = pieces.len() as u64;
  progress(progress_report {
    total: Some(total),
    processed: 0,
  });
  let country = crate::database::store::country_of_base(conn);
  let house_numbers = house_number_repository::count_of_base(conn);
  let mut report = fold_report::default();
  let mut processed: u64 = 0;
  for range in batches(pieces, |piece| piece.members.len()) {
    let batch = &pieces[range];
    let ids: Vec<i64> = batch
      .iter()
      .flat_map(|piece| piece.members.iter().copied())
      .collect();
    let mut lines = load_traced_lines(conn, &ids);
    let mut survivors: Vec<(admin_level, Option<merged_way_ids>)> = Vec::with_capacity(batch.len());
    let mut rewired: Vec<hierarchy_edges> = Vec::new();
    let mut moves: Vec<(i64, i64)> = Vec::new();
    for piece in batch {
      let members = piece
        .members
        .iter()
        .map(|id| lines.remove(id).unwrap_or_default());
      let Some((geometry, way_ids)) = fold_lines(members) else {
        continue;
      };
      let (geometry, way_ids) = match geometry {
        Geometry::MultiLineString(MultiLineString(mut lines)) if lines.len() == 1 => {
          (Geometry::LineString(lines.remove(0)), None)
        }
        folded => (folded, Some(way_ids)),
      };
      survivors.push((
        admin_level {
          id: admin_level_id::from_raw(piece.survivor() as u64),
          level: level::street,
          wkb: geometry.into(),
          name: street_kind::read(piece.name.clone(), piece.street_kind, country),
          country_iso_code: country.map(str::to_owned),
          post_code: piece.post_code.clone(),
          road_ref: piece.road_ref.clone(),
          two_way: piece.two_way,
        },
        way_ids,
      ));
      if piece.parents_changed {
        rewired.push(hierarchy_edges {
          admin_level_id: piece.survivor(),
          parents: piece.parents.clone(),
        });
      }
      if !piece.absorbed().is_empty() {
        report.pieces += 1;
      }
      moves.extend(piece.absorbed().iter().map(|&id| (id, piece.survivor())));
    }

    admin_level_repository::batch_upsert_folded(conn, &survivors);
    repository::replace_parents(conn, &rewired);
    // the numbers move before the rows go: a merge cut short between the two is one a second run
    // completes
    report.numbers_moved +=
      house_number_repository::repoint_admin_levels(conn, &house_numbers, &moves);
    let absorbed: Vec<i64> = moves.iter().map(|&(id, _)| id).collect();
    report.absorbed += admin_level_repository::delete_by_ids(conn, &absorbed) as u64;

    processed += batch.len() as u64;
    progress(progress_report {
      total: Some(total),
      processed,
    });
  }
  admin_level_repository::set_street_sides(conn, &found.sides);
  report
}
