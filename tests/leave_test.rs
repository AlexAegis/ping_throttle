use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use ping_throttle::{Cadence, Ping, Throttle};

const CADENCE: Cadence = Cadence {
	quiet_time: Duration::from_secs(30),
	batch_size: 4,
	longest_wait: Duration::from_secs(120),
};

fn seconds(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn pinged_throttle(start: Instant) -> Throttle<&'static str> {
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("first", start);
	assert!(throttle.take_ping(start).is_some());
	throttle
}

#[test]
fn should_ignore_an_absent_key_when_leaving() {
	let start = Instant::now();
	let mut throttle = pinged_throttle(start);
	throttle.leave(&"missing");
	throttle.arrive("b", start + seconds(5));
	throttle.arrive("c", start + seconds(6));
	throttle.leave(&"first");
	throttle.leave(&"missing");
	assert_eq!(throttle.due(), Some(start + seconds(125)));
	assert_eq!(
		throttle.take_ping(start + seconds(125)),
		Some(Ping {
			keys: vec!["b", "c"],
			at: start + seconds(125)
		})
	);
}

#[test]
fn should_shift_the_batch_due_time_when_an_event_leaves_and_a_batch_still_waits() {
	let start = Instant::now();
	let mut throttle = pinged_throttle(start);
	for (key, second) in [("b", 10), ("c", 40), ("d", 50), ("e", 60), ("f", 70)] {
		throttle.arrive(key, start + seconds(second));
	}
	assert_eq!(throttle.due(), Some(start + seconds(60)));
	throttle.leave(&"c");
	assert_eq!(throttle.due(), Some(start + seconds(70)));
	assert_eq!(
		throttle.take_ping(start + seconds(70)),
		Some(Ping {
			keys: vec!["b", "d", "e", "f"],
			at: start + seconds(70)
		})
	);
}

#[test]
fn should_stop_comparing_keys_after_finding_the_leaving_event() {
	struct CountingKey {
		id: u64,
		comparisons: Rc<Cell<usize>>,
	}

	impl PartialEq for CountingKey {
		fn eq(&self, other: &Self) -> bool {
			self.comparisons.set(self.comparisons.get() + 1);
			self.id == other.id
		}
	}

	let start = Instant::now();
	let comparisons = Rc::new(Cell::new(0));
	let mut throttle = Throttle::new(CADENCE);
	for id in 0..4 {
		throttle.arrive(
			CountingKey {
				id,
				comparisons: Rc::clone(&comparisons),
			},
			start + seconds(id),
		);
	}
	comparisons.set(0);
	throttle.leave(&CountingKey {
		id: 0,
		comparisons: Rc::clone(&comparisons),
	});
	assert_eq!(comparisons.get(), 1);
	let ids: Vec<u64> = throttle
		.take_ping(start + seconds(3))
		.unwrap()
		.keys
		.into_iter()
		.map(|key| key.id)
		.collect();
	assert_eq!(ids, vec![1, 2, 3]);
}
