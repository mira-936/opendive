use opendive_native::desktop::{NO_REASON, message_of};

#[test]
fn is_the_sentence_the_failure_came_with() {
    assert_eq!(message_of("No display was found."), "No display was found.");
}

#[test]
fn is_a_plain_sentence_for_a_failure_with_none() {
    for odd in ["", "  ", "\n"] {
        assert_eq!(message_of(odd), NO_REASON, "{odd:?}");
    }
}
