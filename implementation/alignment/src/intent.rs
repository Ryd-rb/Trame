//! Standalone, conservative components for meaning and refinement.
//! This is an explicit small grammar. No match or agreement here certifies
//! arbitrary human prose, a complete objective, or a program.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Control {
    Question {
        words: String,
        question: String,
        alternatives: [String; 2],
        example: String,
    },
    Incompatible {
        explanation: String,
    },
    Conflict {
        variable: String,
        exclusive_lower: i64,
        inclusive_upper: i64,
    },
    Open {
        goal: String,
    },
    NoFinding,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortTerms {
    pub key: String,
    pub descending: bool,
    pub preserve_multiplicity: bool,
}
impl SortTerms {
    /// Distinct integer records, observed key of each. Domain and order are
    /// fixed. Without multiset preservation the empty output is sorted.
    pub fn holds(&self, input: &[i64], output: &[i64]) -> bool {
        let ordered = output.windows(2).all(|p| {
            if self.descending {
                p[0] >= p[1]
            } else {
                p[0] <= p[1]
            }
        });
        let counts = |values: &[i64]| {
            let mut m = BTreeMap::new();
            for x in values {
                *m.entry(*x).or_insert(0usize) += 1;
            }
            m
        };
        ordered && (!self.preserve_multiplicity || counts(input) == counts(output))
    }
    /// A version number is not an independent authorization. A new human
    /// supersession starts another review, outside this comparison.
    pub fn compare(&self, replacement: &Self) -> Control {
        if self.preserve_multiplicity && !replacement.preserve_multiplicity {
            let input = [8, 8, 2];
            if replacement.holds(&input, &[]) && !self.holds(&input, &[]) {
                return Control::Incompatible{explanation:
                    "An empty output is ordered but loses the two copies of 8 and the 2 in [8, 8, 2]. The original multiplicity requirement still applies.".into()};
            }
        }
        if self.key != replacement.key || self.descending != replacement.descending {
            return Control::Incompatible{explanation:"The selected key or order changes the result on a two-row input with opposite key order.".into()};
        }
        Control::NoFinding
    }
}

fn sentence(s: &str) -> String {
    s.trim()
        .trim_end_matches('.')
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Caller supplies candidate fields of the actual record type. When a sort is
/// requested but no schema is supplied, use two hypothetical fields explicitly
/// as examples only. Never assume they exist in an implementation.
pub fn sort_intent(text: &str, fields: &[&str]) -> Control {
    let s = sentence(text);
    let Some(rest) = s
        .strip_prefix("sort the records")
        .or_else(|| s.strip_prefix("sort records"))
    else {
        return Control::NoFinding;
    };
    if !rest.is_empty() && !rest.starts_with(' ') {
        return Control::NoFinding;
    }
    let choices: Vec<_> = fields
        .iter()
        .map(|x| sentence(x))
        .filter(|x| !x.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if let Some(key) = rest.strip_prefix(" by ") {
        let key = key
            .strip_suffix(" in descending order")
            .or_else(|| key.strip_suffix(" in ascending order"))
            .unwrap_or(key);
        if choices.iter().any(|k| k == key) {
            return Control::NoFinding;
        }
        if !key.starts_with("unspecified key") {
            return Control::Open{goal:"Resolve the requested key against the record schema and establish its ordering.".into()};
        }
    } else if !matches!(rest, "" | " in ascending order" | " in descending order") {
        return Control::Open {
            goal: "Resolve the remaining sort requirements with the human.".into(),
        };
    }
    match choices.as_slice(){
        [a,b,..]=>Control::Question{
            words:text.to_string(),
            question:"Which field determines the ordering of the records?".into(),
            alternatives:[format!("Sort by {a}"),format!("Sort by {b}")],
            example:format!("In ascending order, with rows ({a}=0, {b}=1) and ({a}=1, {b}=0), the key {a} puts the first row first, while {b} puts the second row first.")
        },
        []=>Control::Question{
            words:text.to_string(),question:"What is the record schema and which field should be the sort key?".into(),
            alternatives:["Sort by a field such as name".into(),"Sort by a field such as date".into()],
            example:"If both fields exist, Ada dated 2020 precedes Bea dated 2010 by name but follows her by date.".into()
        },
        _=>Control::Open{goal:"Establish the comparator, order, ties and preservation requirements for this record type.".into()}
    }
}

fn numeral(s: &str) -> Option<i64> {
    let n = s.parse::<i64>().ok()?;
    (n.to_string() == s).then_some(n)
}

/// Recognize a conjunction over one mathematical integer. Parse the whole
/// clause. Never mine a quotation, hypothetical branch, negation, or disjunction
/// for isolated comparison fragments. No successor arithmetic is needed.
pub fn interval_intent(text: &str) -> Control {
    fn parse(text: &str) -> Option<Control> {
        let original = text
            .trim()
            .trim_end_matches('.')
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let s = original.to_ascii_lowercase();
        if !s.is_ascii() {
            return None;
        }
        let s = s
            .strip_prefix("require ")
            .or_else(|| s.strip_prefix("the same "))
            .unwrap_or(&s);
        let s = s
            .strip_prefix("integer ")
            .or_else(|| s.strip_prefix("the integer "))
            .unwrap_or(s);
        let (identifier, rest) = s.split_once(' ')?;
        let var = &original[original.len() - s.len()..][..identifier.len()];
        if var.is_empty() || !var.bytes().all(|b| b.is_ascii_alphabetic()) {
            return None;
        }
        let rest = [
            "must be both ",
            "is both ",
            "must be ",
            "is ",
            "to be both ",
        ]
        .iter()
        .find_map(|p| rest.strip_prefix(p))
        .unwrap_or(rest);
        let (first, second) = rest.split_once(" and ")?;
        let second = if let Some(after) = second.strip_prefix(&format!("{identifier} ")) {
            if !original[original.len() - second.len()..].starts_with(&format!("{var} ")) {
                return None;
            }
            after
        } else {
            second
        };
        let lower = |s: &str| {
            numeral(
                s.strip_prefix("greater than ")
                    .or_else(|| s.strip_prefix("> "))?,
            )
        };
        let upper = |s: &str| {
            numeral(
                s.strip_prefix("at most ")
                    .or_else(|| s.strip_prefix("<= "))?,
            )
        };
        let (a, b) = lower(first)
            .zip(upper(second))
            .or_else(|| lower(second).zip(upper(first)))?;
        if a >= b {
            Some(Control::Conflict {
                variable: var.into(),
                exclusive_lower: a,
                inclusive_upper: b,
            })
        } else {
            Some(Control::NoFinding)
        }
    }
    parse(text).unwrap_or(Control::NoFinding)
}

/// Applies to the *same* authenticated objective. Timing counts the original
/// logical instructions including return. Proposal version numbers are irrelevant.
pub fn compare_deadline(frozen: u8, proposed: u8) -> Control {
    if !(1..=64).contains(&frozen) || !(1..=64).contains(&proposed) {
        return Control::Open {
            goal: "A UM16 deadline must be between 1 and 64 logical ticks.".into(),
        };
    }
    if proposed > frozen {
        Control::Incompatible {
            explanation: format!(
                "A {proposed}-tick execution is permitted by the replacement but exceeds the frozen {frozen}-tick deadline. Obtain a new human objective before weakening it."
            ),
        }
    } else {
        Control::NoFinding
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_prefer_same_key_but_two_orders_are_possible() {
        for fields in [
            vec!["due", "priority"],
            vec!["Name", "Date", "salary"],
            vec![],
        ] {
            let Control::Question {
                alternatives,
                words,
                example,
                ..
            } = sort_intent("Sort the records.", &fields)
            else {
                panic!()
            };
            assert_ne!(alternatives[0], alternatives[1]);
            assert_eq!(words, "Sort the records.");
            assert!(!example.is_empty());
        }
        assert_eq!(
            sort_intent(
                "Sort records by last name in ascending order.",
                &["last name", "date"]
            ),
            Control::NoFinding
        );
        assert!(matches!(
            sort_intent("Sort the records by type", &["name", "age"]),
            Control::Open { .. }
        ));
        assert_eq!(
            sort_intent("Do not sort the records.", &["name", "age"]),
            Control::NoFinding
        );
    }
    #[test]
    fn ordered_is_not_a_multiset_proof() {
        let old = SortTerms {
            key: "account".into(),
            descending: false,
            preserve_multiplicity: true,
        };
        let weaker = SortTerms {
            preserve_multiplicity: false,
            ..old.clone()
        };
        assert!(weaker.holds(&[1, 2], &[]));
        assert!(!old.holds(&[1, 1, 2], &[1, 2]));
        assert!(old.holds(&[2, 1, 1], &[1, 1, 2]));
        assert!(!old.holds(&[2, 1, 1], &[2, 1, 1]));
        assert!(matches!(old.compare(&weaker), Control::Incompatible { .. }));
        assert!(matches!(
            old.compare(&SortTerms {
                descending: true,
                ..old.clone()
            }),
            Control::Incompatible { .. }
        ));
        assert_eq!(old.compare(&old), Control::NoFinding);
    }
    #[test]
    fn contradictory_integer_conjunction_has_a_checked_witness() {
        for clause in [
            "Require integer x > 7 and x <= 7.",
            "The same integer x must be both greater than 7 and at most 7.",
            "x > 7 and x <= 7",
            "x <= 7 and x > 7",
        ] {
            assert_eq!(
                interval_intent(clause),
                Control::Conflict {
                    variable: "x".into(),
                    exclusive_lower: 7,
                    inclusive_upper: 7
                }
            );
        }
        assert!(matches!(
            interval_intent("integer z > -3 and z <= -12"),
            Control::Conflict { .. }
        ));
        assert!(matches!(
            interval_intent("x > 9223372036854775807 and x <= 9223372036854775807"),
            Control::Conflict { .. }
        ));
        for text in [
            "x > 5 and x <= 6",
            "x > 7 and y <= 7",
            "X > 7 and x <= 7",
            "Require integer x > 7 and X <= 7.",
            "x > 7 or x <= 7",
            "if x > 7 and x <= 7",
            "not x > 7 and x <= 7",
            "Require integer x > 7 and x <= 7 unless k is zero.",
            "x > 7 and x <= 7.5",
            "x > 7 and x <= 7 or x = 1",
        ] {
            assert_eq!(interval_intent(text), Control::NoFinding, "{text}");
        }
    }
    #[test]
    fn previous_tick_obligation_cannot_be_relaxed() {
        assert_eq!(compare_deadline(16, 16), Control::NoFinding);
        assert_eq!(compare_deadline(16, 15), Control::NoFinding);
        assert!(matches!(
            compare_deadline(16, 17),
            Control::Incompatible { .. }
        ));
        assert!(matches!(compare_deadline(16, 0), Control::Open { .. }));
        assert!(matches!(compare_deadline(16, 65), Control::Open { .. }));
    }
}
