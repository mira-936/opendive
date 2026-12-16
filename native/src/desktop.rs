//! What the panel asks of the computer, and how it words what went wrong.

/// Said when something failed and gave no reason.
pub const NO_REASON: &str = "It failed without saying why. The log in the settings may tell.";

/// The sentence to show for a failure: its own, or a plain one when it brought none.
pub fn message_of(error: &str) -> String {
    let error = error.trim();
    if error.is_empty() { NO_REASON.to_owned() } else { error.to_owned() }
}
