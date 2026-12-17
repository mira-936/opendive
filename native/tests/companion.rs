use std::time::{Duration, Instant};

use opendive_native::companion::{Companion, DRY_RUN, Side};
use opendive_native::fakes::step;

#[test]
fn is_out_of_sight_until_there_is_a_step() {
    let companion = Companion::default();

    assert!(!companion.awake(Instant::now()));
    assert_eq!(companion.caption(), None);
}

#[test]
fn goes_to_where_a_step_acts_and_says_what_the_step_is() {
    let mut companion = Companion::default();
    let now = Instant::now();

    // The middle of a 1280×720 frame.
    companion.step(step("click 639 359", false), now);

    assert!(companion.awake(now));
    let place = companion.place();
    assert!((place.x - 0.499_609_375).abs() < 1e-9, "{place:?}");
    assert!((place.y - 0.499_305_555_555_555_6).abs() < 1e-9, "{place:?}");
    assert_eq!(companion.caption(), Some(("Click".to_owned(), Some(DRY_RUN))));
}

#[test]
fn stays_where_it_was_for_a_step_with_no_place() {
    let mut companion = Companion::default();
    let now = Instant::now();
    companion.step(step("click 639 359", false), now);
    let before = companion.place();

    companion.step(step("type \"hello\"", true), now);

    assert_eq!(companion.place(), before);
    assert_eq!(companion.caption(), Some(("Type “hello”".to_owned(), None)));
}

#[test]
fn rings_for_a_click_that_was_performed_and_not_for_one_only_shown() {
    let mut companion = Companion::default();
    let now = Instant::now();

    companion.step(step("click 10 10", false), now);
    assert_eq!(companion.rings(), 0);

    companion.step(step("click 10 10", true), now);
    assert_eq!(companion.rings(), 1);
}

#[test]
fn does_not_ring_for_a_move() {
    let mut companion = Companion::default();

    companion.step(step("move 10 10", true), Instant::now());

    assert_eq!(companion.rings(), 0);
}

#[test]
fn keeps_its_caption_on_the_screen_near_the_right_and_bottom_edges() {
    let mut companion = Companion::default();
    let now = Instant::now();

    companion.step(step("click 100 100", false), now);
    assert_eq!(companion.side(), Side::Right);
    assert!(!companion.rises());

    companion.step(step("click 1270 710", false), now);
    assert_eq!(companion.side(), Side::Left);
    assert!(companion.rises());
}

#[test]
fn fades_a_while_after_the_last_step_and_each_step_starts_the_wait_again() {
    let mut companion = Companion::new(Duration::from_secs(4));
    let start = Instant::now();

    companion.step(step("click 10 10", false), start);
    companion.step(step("click 20 20", false), start + Duration::from_secs(3));
    assert!(companion.awake(start + Duration::from_secs(6)));

    assert!(!companion.awake(start + Duration::from_secs(7)));
    assert_eq!(companion.rests_at(), Some(start + Duration::from_secs(7)));
}
