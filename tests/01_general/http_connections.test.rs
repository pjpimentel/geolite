use std::sync::Barrier;
use std::time::{Duration, Instant};

use crate::common::harness::connection;
use crate::general::world;

const ANSWER_WITHIN: Duration = Duration::from_secs(3);

// 00.00. http connections: an answer larger than one write is not held back by the delayed ack of
// the client, 40 ms on linux; macos never waits on loopback, so there this passes either way
#[test]
#[ignore]
fn _00_00_consecutive_answers_on_one_connection_do_not_wait_for_an_ack() {
  let s = world().start_server();
  let mut client = connection::open(s.port, ANSWER_WITHIN).expect("failed to connect");
  let mut took: Vec<Duration> = (0..21)
    .map(|_| {
      let start = Instant::now();
      let answer = client.get("/openapi.json").expect("no answer");
      assert_eq!(answer.status, 200);
      assert!(answer.body.len() > 3 * 1024);
      start.elapsed()
    })
    .collect();
  took.sort();
  assert!(
    took[took.len() / 2] < Duration::from_millis(30),
    "half of the answers took {:?} or more",
    took[took.len() / 2]
  );
}

// 00.01. http connections: every connection opened at the same instant is answered while all of
// them stay open
#[test]
#[ignore]
fn _00_01_connections_opened_at_once_are_all_answered_while_they_stay_open() {
  let s = world().start_server();
  for connections in [8, 16, 32] {
    for attempt in 0..100 {
      let together = Barrier::new(connections);
      let unanswered = std::thread::scope(|scope| {
        let clients: Vec<_> = (0..connections)
          .map(|_| {
            scope.spawn(|| {
              together.wait();
              let mut client = connection::open(s.port, ANSWER_WITHIN);
              let answered = client
                .as_mut()
                .is_ok_and(|client| client.get("/nope").is_ok_and(|r| r.status == 404));
              together.wait();
              answered
            })
          })
          .collect();
        clients
          .into_iter()
          .map(|client| client.join().expect("a client panicked"))
          .filter(|answered| !answered)
          .count()
      });
      assert_eq!(
        unanswered, 0,
        "{connections} connections, attempt {attempt}: some were not answered"
      );
    }
  }
}
