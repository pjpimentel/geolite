use super::message::numbers_block_msg;

const MAX_DIGITS_OF_A_VALUE: usize = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum written_number {
  value(u32),
  text(Box<str>),
}

impl written_number {
  pub fn of(text: &str) -> Self {
    let is_value = !text.is_empty()
      && text.len() <= MAX_DIGITS_OF_A_VALUE
      && text.bytes().all(|byte| byte.is_ascii_digit())
      && (text.len() == 1 || !text.starts_with('0'));
    match text.parse() {
      Ok(value) if is_value => written_number::value(value),
      _ => written_number::text(text.into()),
    }
  }

  pub fn into_text(self) -> String {
    match self {
      written_number::value(value) => value.to_string(),
      written_number::text(text) => text.into(),
    }
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct block_row {
  pub admin_level_id: u64,
  pub node_id: u64,
  pub number: written_number,
  pub lon: i32,
  pub lat: i32,
}

#[derive(Default)]
struct delta(i64);

impl delta {
  fn to(&mut self, value: i64) -> i64 {
    let difference = value - self.0;
    self.0 = value;
    difference
  }

  fn plus(&mut self, difference: i64) -> Option<i64> {
    self.0 = self.0.checked_add(difference)?;
    Some(self.0)
  }
}

pub fn encode(rows: &[block_row]) -> numbers_block_msg {
  let mut block = numbers_block_msg::default();
  let (mut admin_level_id, mut node_id, mut value) = <(delta, delta, delta)>::default();
  let (mut text_at, mut lon, mut lat) = <(delta, delta, delta)>::default();
  for group in rows.chunk_by(|a, b| a.admin_level_id == b.admin_level_id) {
    block
      .admin_level_id
      .push(admin_level_id.to(group[0].admin_level_id as i64) as u64);
    block.number_count.push(group.len() as u32);
  }
  for (at, row) in rows.iter().enumerate() {
    block.node_id.push(node_id.to(row.node_id as i64));
    block.lon.push(lon.to(row.lon.into()));
    block.lat.push(lat.to(row.lat.into()));
    match &row.number {
      written_number::value(number) => block.number.push(value.to(i64::from(*number))),
      written_number::text(text) => {
        block.number.push(0);
        block.text_at.push(text_at.to(at as i64) as u32);
        block.text.push(text.to_string());
      }
    }
  }
  block
}

pub fn decode(block: numbers_block_msg) -> Option<Vec<block_row>> {
  let total = block.node_id.len();
  if [block.number.len(), block.lon.len(), block.lat.len()] != [total; 3]
    || block.admin_level_id.len() != block.number_count.len()
    || block.text_at.len() != block.text.len()
  {
    return None;
  }
  let mut admin_level_id = delta::default();
  let mut owners: Vec<u64> = Vec::with_capacity(total);
  for (&difference, &count) in block.admin_level_id.iter().zip(&block.number_count) {
    let id = admin_level_id.plus(difference as i64)? as u64;
    if count as usize > total - owners.len() {
      return None;
    }
    owners.resize(owners.len() + count as usize, id);
  }
  if owners.len() != total {
    return None;
  }

  let (mut node_id, mut value) = <(delta, delta)>::default();
  let (mut text_at, mut lon, mut lat) = <(delta, delta, delta)>::default();
  let mut texts = block.text_at.iter().zip(block.text);
  let mut next_text = match texts.next() {
    Some((&difference, text)) => Some((text_at.plus(difference.into())?, text)),
    None => None,
  };
  let mut rows: Vec<block_row> = Vec::with_capacity(total);
  for (at, owner) in owners.into_iter().enumerate() {
    let number = match next_text.take_if(|(position, _)| *position == at as i64) {
      Some((_, text)) => {
        if let Some((&difference, text)) = texts.next() {
          next_text = Some((text_at.plus(difference.into())?, text));
        }
        written_number::text(text.into())
      }
      None => written_number::value(u32::try_from(value.plus(block.number[at])?).ok()?),
    };
    rows.push(block_row {
      admin_level_id: owner,
      node_id: node_id.plus(block.node_id[at])? as u64,
      number,
      lon: i32::try_from(lon.plus(block.lon[at])?).ok()?,
      lat: i32::try_from(lat.plus(block.lat[at])?).ok()?,
    });
  }
  next_text.is_none().then_some(rows)
}
