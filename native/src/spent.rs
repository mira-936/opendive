//! What was spent, as the panel writes it.

use opendive_model::Spent;

/// The most decimals of a dollar shown: one answer can cost a small part of a cent.
const MOST_DECIMALS: usize = 6;

/// The fewest decimals of a dollar shown, as money is usually written.
const FEWEST_DECIMALS: usize = 2;

/// "$0.0213", "12,340 tokens" where the provider names no price, both for a mix, or "" for nothing.
pub fn spent_text(spent: Spent) -> String {
    let mut parts = Vec::new();
    if spent.dollars > 0.0 {
        parts.push(money(spent.dollars));
    }
    if spent.tokens > 0 {
        parts.push(format!("{} tokens", grouped(&spent.tokens.to_string())));
    }
    parts.join(" and ")
}

/// Dollars with at least two decimals and at most six, so the crumbs of adding never show.
fn money(dollars: f64) -> String {
    let written = format!("{dollars:.MOST_DECIMALS$}");
    let (whole, fraction) = written.split_once('.').unwrap_or((&written, ""));
    let mut fraction = fraction.trim_end_matches('0').to_owned();
    while fraction.len() < FEWEST_DECIMALS {
        fraction.push('0');
    }
    format!("${}.{fraction}", grouped(whole))
}

/// Digits with a comma between each three: "12,340".
fn grouped(digits: &str) -> String {
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
