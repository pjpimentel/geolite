use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use ureq::tls::{TlsConfig, TlsProvider};
use ureq::{Agent, Error};

const USER_AGENT: &str = concat!("geolite/", env!("CARGO_PKG_VERSION"));
const MAX_ATTEMPTS: u32 = 3;
const FIRST_WAIT: Duration = Duration::from_secs(2);

static AGENT: OnceLock<Agent> = OnceLock::new();

pub fn agent() -> &'static Agent {
  AGENT.get_or_init(|| {
    let tls = TlsConfig::builder()
      .provider(TlsProvider::NativeTls)
      .build();
    let config = Agent::config_builder()
      .tls_config(tls)
      .user_agent(USER_AGENT)
      .build();
    Agent::new_with_config(config)
  })
}

pub fn with_retry<T>(mut attempt: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
  let mut wait = FIRST_WAIT;
  for _ in 1..MAX_ATTEMPTS {
    match attempt() {
      Err(error) if is_transient(&error) => thread::sleep(wait),
      settled => return settled,
    }
    wait *= 2;
  }
  attempt()
}

fn is_transient(error: &Error) -> bool {
  matches!(
    error,
    Error::Io(_)
      | Error::Protocol(_)
      | Error::Timeout(_)
      | Error::HostNotFound
      | Error::ConnectionFailed
      | Error::StatusCode(408 | 429 | 500..=599)
  )
}
