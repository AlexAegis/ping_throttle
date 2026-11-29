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
fn should_apply_a_new_cadence_set_before_the_first_ping() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start);
	throttle.set_cadence(Cadence {
		quiet_time: seconds(120),
		batch_size: 8,
		longest_wait: seconds(600),
	});
	assert_eq!(throttle.due(), Some(start));
	assert_eq!(
		throttle.take_ping(start),
		Some(Ping {
			keys: vec!["a"],
			at: start
		})
	);
	throttle.arrive("b", start + seconds(10));
	assert_eq!(throttle.due(), Some(start + seconds(610)));
}

#[test]
fn should_keep_the_last_ping_when_changing_cadence_while_empty() {
	let start = Instant::now();
	let mut fresh = Throttle::<&str>::new(CADENCE);
	fresh.set_cadence(Cadence {
		quiet_time: seconds(60),
		batch_size: 2,
		longest_wait: seconds(90),
	});
	assert_eq!(fresh.due(), None);

	let mut throttle = pinged_throttle(start);
	throttle.set_cadence(Cadence {
		quiet_time: seconds(60),
		batch_size: 2,
		longest_wait: seconds(90),
	});
	assert_eq!(throttle.due(), None);
	throttle.arrive("b", start + seconds(40));
	assert_eq!(throttle.due(), Some(start + seconds(130)));
}

#[test]
fn should_defer_a_waiting_event_when_a_new_cadence_extends_the_quiet_time_past_it() {
	let start = Instant::now();
	let mut throttle = pinged_throttle(start);
	throttle.arrive("b", start + seconds(40));
	assert_eq!(throttle.due(), Some(start + seconds(40)));
	throttle.set_cadence(Cadence {
		quiet_time: seconds(60),
		batch_size: 4,
		longest_wait: seconds(120),
	});
	assert_eq!(throttle.due(), Some(start + seconds(160)));
	assert_eq!(throttle.take_ping(start + seconds(50)), None);
	assert_eq!(
		throttle.take_ping(start + seconds(160)),
		Some(Ping {
			keys: vec!["b"],
			at: start + seconds(160)
		})
	);
}
