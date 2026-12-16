use opendive_model::Spent;
use opendive_native::spent::spent_text;

fn spent(dollars: f64, tokens: u64) -> Spent {
    Spent { dollars, tokens }
}

#[test]
fn writes_money_and_tokens() {
    let cases = [
        (spent(0.000508, 0), "$0.000508"),
        (spent(0.0213, 0), "$0.0213"),
        (spent(1234.5, 0), "$1,234.50"),
        (spent(0.0, 12340), "12,340 tokens"),
        (spent(0.5, 1200), "$0.50 and 1,200 tokens"),
        (Spent::default(), ""),
    ];
    for (spent, text) in cases {
        assert_eq!(spent_text(spent), text, "{spent:?}");
    }
}

#[test]
fn does_not_show_the_crumbs_of_adding() {
    let mut total = spent(0.1, 0);
    total += spent(0.2, 0);

    assert_eq!(spent_text(total), "$0.30");
}

#[test]
fn groups_large_amounts() {
    assert_eq!(spent_text(spent(1_234_567.0, 1_000_000)), "$1,234,567.00 and 1,000,000 tokens");
    assert_eq!(spent_text(spent(100.0, 999)), "$100.00 and 999 tokens");
}
