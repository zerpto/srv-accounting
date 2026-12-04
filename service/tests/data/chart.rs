use std::collections::{HashMap, HashSet};

use zerpto_accounting::data::CHART;

/// The chart is well formed: unique codes, each parent is an earlier header
/// of the same type, and only accounts under a header accept postings.
#[test]
fn the_standard_chart_is_consistent() {
    let mut seen: HashMap<&str, &zerpto_accounting::data::ChartEntry> = HashMap::new();
    for entry in CHART {
        assert!(!entry.name.is_empty() && !entry.description.is_empty());
        match entry.parent {
            Some(code) => {
                let parent = seen.get(code).expect("a header precedes its children");
                assert!(!parent.postable, "{code} is a header");
                assert_eq!(parent.account_type, entry.account_type);
                assert!(entry.postable);
            }
            None => assert!(
                !entry.postable,
                "{} has no parent so it is a header",
                entry.code
            ),
        }
        assert!(
            seen.insert(entry.code, entry).is_none(),
            "{} twice",
            entry.code
        );
    }
    let codes: HashSet<_> = CHART.iter().map(|e| e.code).collect();
    assert_eq!(codes.len(), CHART.len());
}
