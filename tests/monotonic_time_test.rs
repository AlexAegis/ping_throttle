#![cfg(debug_assertions)]

use std::time::{Duration, Instant};

use ping_throttle::{Cadence, Notifier, Throttle};

const CADENCE: Cadence = Cadence {
	quiet_time: Duration::from_secs(30),
	batch_size: 4,
	longest_wait: Duration::from_secs(120),
};

fn seconds(count: u64) -> Duration {
	Duration::from_secs(count)
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_arrive_precedes_the_latest_waiting_event() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start + seconds(10));
	throttle.arrive("b", start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_duplicate_arrive_precedes_the_latest_waiting_event() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start + seconds(10));
	throttle.arrive("a", start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the last ping")]
fn should_panic_in_debug_when_arrive_precedes_the_last_ping() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start + seconds(10));
	assert!(throttle.take_ping(start + seconds(10)).is_some());
	throttle.arrive("b", start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_take_ping_precedes_the_latest_waiting_event() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start + seconds(10));
	let _ = throttle.take_ping(start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_take_ping_precedes_a_newer_waiting_event_while_due() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start);
	assert!(throttle.take_ping(start).is_some());
	throttle.arrive("b", start + seconds(10));
	throttle.arrive("c", start + seconds(140));
	let _ = throttle.take_ping(start + seconds(130));
}

#[test]
#[should_panic(expected = "call time must not precede the last ping")]
fn should_panic_in_debug_when_take_ping_precedes_the_last_ping() {
	let start = Instant::now();
	let mut throttle = Throttle::new(CADENCE);
	throttle.arrive("a", start + seconds(10));
	assert!(throttle.take_ping(start + seconds(10)).is_some());
	let _ = throttle.take_ping(start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_notifier_arrive_precedes_the_latest_waiting_event() {
	let start = Instant::now();
	let mut notifier = Notifier::new(CADENCE);
	notifier.arrive("a", start + seconds(10));
	notifier.arrive("b", start + seconds(5));
}

#[test]
#[should_panic(expected = "call time must not precede the latest waiting event")]
fn should_panic_in_debug_when_notifier_poll_precedes_the_latest_waiting_event() {
	let start = Instant::now();
	let mut notifier = Notifier::new(CADENCE);
	notifier.arrive("a", start + seconds(10));
	let _ = notifier.poll(start + seconds(5));
}
