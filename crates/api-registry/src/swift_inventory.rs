//! Swift guest inventory parsing for the registry re-audit.
//!
//! Rows are TSV: `framework \t kind \t name [\t verdict
//! [\t evidence]]`, where kind is `type` or `function` and
//! name is the registry name (`Text`, `Button.init`).
//!
//! Verdict rule (docs/reference/coverage-counting.md): a row
//! credits registry surface only when its verdict is `real`.
//! A missing verdict column is the legacy export inventory
//! (libswiftFoundation, guest Combine): every exported symbol
//! of a real implementation, counted real as before. Any
//! other verdict (`stub`, `unproven`, or anything unknown)
//! is tallied and never credited, so a curated inventory can
//! label present-but-unproven surface without inflating the
//! percentage. Unknown verdicts fail closed.

use std::collections::{HashMap, HashSet};

use crate::{SWIFT_FUNCTIONS, SWIFT_TYPES};

/// A parsed Swift inventory: the credited (real) sets plus
/// tallies of rows that were labeled but not credited.
#[derive(Debug, Default)]
pub struct SwiftInventory {
    pub real_types: HashSet<(String, String)>,
    pub real_members: HashSet<(String, String)>,
    /// Rows with a known non-real verdict (`stub`/`unproven`).
    pub uncredited_rows: usize,
    /// Rows whose verdict is not recognized; never credited.
    pub unknown_verdict_rows: usize,
}

impl SwiftInventory {
    pub fn parse(text: &str) -> Self {
        let mut inv = SwiftInventory::default();
        for line in text.lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 3 || f[0].is_empty() {
                continue;
            }
            match f.get(3).copied() {
                None | Some("") | Some("real") => match f[1] {
                    "type" => {
                        inv.real_types.insert((f[0].to_string(), f[2].to_string()));
                    }
                    "function" => {
                        inv.real_members
                            .insert((f[0].to_string(), f[2].to_string()));
                    }
                    _ => inv.unknown_verdict_rows += 1,
                },
                Some("stub") | Some("unproven") => inv.uncredited_rows += 1,
                Some(_) => inv.unknown_verdict_rows += 1,
            }
        }
        inv
    }

    /// Registry entries this inventory credits, per framework:
    /// (swift types, swift functions). A function entry
    /// matches on its base name before `(`, the same rule the
    /// export inventories have always used; curated
    /// inventories therefore carry type rows only until
    /// matching is signature-exact, because one base name
    /// would credit every overload.
    pub fn credited_by_framework(&self) -> HashMap<&'static str, (usize, usize)> {
        let mut out: HashMap<&'static str, (usize, usize)> = HashMap::new();
        for (framework, name, _) in SWIFT_TYPES {
            if self
                .real_types
                .contains(&((*framework).to_string(), (*name).to_string()))
            {
                out.entry(framework).or_default().0 += 1;
            }
        }
        for (framework, name) in SWIFT_FUNCTIONS {
            let base = name.split('(').next().unwrap_or(name);
            if self
                .real_members
                .contains(&((*framework).to_string(), base.to_string()))
            {
                out.entry(framework).or_default().1 += 1;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_rows_without_verdict_count_real() {
        let inv = SwiftInventory::parse(
            "framework\tkind\tname\nCombine\ttype\tJust\nCombine\tfunction\tJust.append\n",
        );
        assert_eq!(inv.uncredited_rows, 0);
        assert_eq!(inv.unknown_verdict_rows, 0);
        let credited = inv.credited_by_framework();
        assert_eq!(credited.get("Combine").map(|c| c.0), Some(1));
        assert!(credited.get("Combine").map(|c| c.1).unwrap_or(0) >= 1);
    }

    #[test]
    fn stub_and_unproven_rows_never_credit() {
        let inv = SwiftInventory::parse(
            "framework\tkind\tname\tverdict\tevidence\n\
             SwiftUI\ttype\tText\treal\tfixture renders\n\
             SwiftUI\ttype\tHStack\tunproven\tpresent, no frame proof\n\
             SwiftUI\ttype\tList\tstub\tempty body\n",
        );
        assert_eq!(inv.uncredited_rows, 2);
        let credited = inv.credited_by_framework();
        assert_eq!(credited.get("SwiftUI"), Some(&(1, 0)));
    }

    #[test]
    fn unknown_verdict_fails_closed() {
        let inv = SwiftInventory::parse(
            "framework\tkind\tname\tverdict\nSwiftUI\ttype\tText\tprobably\n",
        );
        assert_eq!(inv.unknown_verdict_rows, 1);
        assert!(inv.credited_by_framework().is_empty());
    }

    #[test]
    fn proven_swiftui_types_credit_exactly_seven() {
        // The checked-in curated inventory: only the types the
        // guest fixture renders/taps (Count 0->1) are real.
        let text = include_str!("../../../tools/ipa-audit/swiftui-proven.tsv");
        let inv = SwiftInventory::parse(text);
        assert_eq!(inv.unknown_verdict_rows, 0);
        assert!(inv.uncredited_rows >= 1);
        let credited = inv.credited_by_framework();
        assert_eq!(credited.get("SwiftUI"), Some(&(7, 0)));
        assert_eq!(credited.len(), 1);
        // SwiftUI denominator and printed percentage: 7 real
        // of 7,207 registry entries reads 0.1%.
        let total = crate::CLASSES.iter().filter(|c| c.0 == "SwiftUI").count()
            + crate::SELECTORS.iter().filter(|c| c.0 == "SwiftUI").count()
            + crate::FUNCTIONS.iter().filter(|c| c.0 == "SwiftUI").count()
            + crate::CONSTANTS.iter().filter(|c| c.0 == "SwiftUI").count()
            + SWIFT_TYPES.iter().filter(|c| c.0 == "SwiftUI").count()
            + SWIFT_FUNCTIONS.iter().filter(|c| c.0 == "SwiftUI").count();
        assert_eq!(total, 7_207);
        assert_eq!(format!("{:.1}%", 7.0 * 100.0 / total as f64), "0.1%");
    }
}
