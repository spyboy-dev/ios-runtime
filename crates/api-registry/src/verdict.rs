//! Coverage verdict overlay: probe evidence on top of the
//! presence classification in `docs/reference/coverage-counting.md`.
//!
//! Presence (`real` / `storage-only` / `shell` / placeholder)
//! says behavior exists. It cannot say the behavior is
//! right: a `real` IMP returning wrong values counts real
//! under presence alone. The overlay adds a per-entry
//! verdict from probe evidence, following the CrossGL/crosstl
//! coverage method (Apache-2.0; semantics only, own code):
//!
//! - `probe-verified`: a probe exercised the entry and the
//!   observed result matched the documented behavior.
//! - `refused-typed`: the entry rejects the probe with a
//!   typed diagnostic (error return, exception, named
//!   unsupported result) instead of pretending to work.
//! - `wrong`: the probe observed a wrong result, a failure
//!   with no diagnostic, or placeholder behavior standing in
//!   for the feature. Placeholder behavior is `wrong` by
//!   classification, probe or no probe: a placeholder class,
//!   zero-return selector, trap function, or zeroed data
//!   slot silently produces a plausible-looking nothing.
//! - `untested`: no probe ran yet, or the probe itself was
//!   invalid. Shown separately and excluded from the score
//!   denominator, so unprobed surface neither inflates nor
//!   deflates the score.
//!
//! Score = probe-verified / (probe-verified + refused-typed
//! + wrong), over classified entries only. Report the
//! untested count beside any score: a score over a small
//! classified subset is not registry coverage.
//!
//! The adjusted real count keeps the presence-based count
//! for untested entries (existing percentages do not move
//! until probes run) and drops entries the overlay proves
//! are not supported behavior: `wrong` and `refused-typed`
//! never count real, whatever presence said. A
//! probe-verified entry counts real even when presence
//! called it storage-only; the probe observed behavior the
//! presence pass missed.

use std::collections::BTreeMap;

/// What the presence pass found serving a registry entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Host routing or a guest IMP with behavior.
    Real,
    /// Stores/returns an ivar nothing else reads.
    StorageOnly,
    /// Class registered with no IMPs.
    Shell,
    /// Placeholder class, zero-return selector, trap
    /// function, or zeroed data slot: binds, does nothing.
    Placeholder,
}

impl Presence {
    /// Map a `guest-inventory.py` verdict string. `internal`
    /// bridge plumbing is never a registry entry: `None`.
    pub fn from_guest_verdict(verdict: &str) -> Option<Presence> {
        match verdict {
            "real" => Some(Presence::Real),
            "storage-only" => Some(Presence::StorageOnly),
            "shell" => Some(Presence::Shell),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Presence::Real => "real",
            Presence::StorageOnly => "storage-only",
            Presence::Shell => "shell",
            Presence::Placeholder => "placeholder",
        }
    }
}

/// What a probe observed when it exercised an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Observed result matched documented behavior.
    Passed,
    /// Rejected with a typed diagnostic.
    RefusedTyped,
    /// Ran and produced a wrong result.
    WrongResult,
    /// Failed with no diagnostic (silent zero, trap,
    /// placeholder output).
    SilentFailure,
    /// No probe has run against this entry.
    NotProbed,
    /// The probe itself was invalid, so its result says
    /// nothing about the entry.
    ProbeInvalid,
}

/// Per-entry coverage verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    ProbeVerified,
    RefusedTyped,
    Wrong,
    Untested,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Verdict::ProbeVerified => "probe-verified",
            Verdict::RefusedTyped => "refused-typed",
            Verdict::Wrong => "wrong",
            Verdict::Untested => "untested",
        }
    }
}

/// Presence plus probe evidence for one registry entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryEvidence {
    pub presence: Presence,
    pub probe: ProbeOutcome,
}

impl EntryEvidence {
    pub fn new(presence: Presence, probe: ProbeOutcome) -> EntryEvidence {
        EntryEvidence { presence, probe }
    }

    /// The entry's verdict. Placeholder presence is `wrong`
    /// outright: placeholder behavior in place of the
    /// feature is a wrong result, and a probe "passing"
    /// against it measured the placeholder, not the API.
    pub fn verdict(self) -> Verdict {
        if self.presence == Presence::Placeholder {
            return Verdict::Wrong;
        }
        match self.probe {
            ProbeOutcome::Passed => Verdict::ProbeVerified,
            ProbeOutcome::RefusedTyped => Verdict::RefusedTyped,
            ProbeOutcome::WrongResult | ProbeOutcome::SilentFailure => Verdict::Wrong,
            ProbeOutcome::NotProbed | ProbeOutcome::ProbeInvalid => Verdict::Untested,
        }
    }

    /// Whether the entry counts toward the adjusted real
    /// count: probe-verified always, untested only on
    /// presence, `wrong` and `refused-typed` never.
    pub fn counts_real(self) -> bool {
        match self.verdict() {
            Verdict::ProbeVerified => true,
            Verdict::Untested => self.presence == Presence::Real,
            Verdict::RefusedTyped | Verdict::Wrong => false,
        }
    }
}

/// Verdict counts over a set of entries, with the presence
/// real count and the verdict-adjusted real count beside
/// them so the overlay's effect is visible, not silent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VerdictTally {
    pub probe_verified: usize,
    pub refused_typed: usize,
    pub wrong: usize,
    pub untested: usize,
    /// Entries presence alone counted real.
    pub presence_real: usize,
    /// Entries counting real after the overlay.
    pub adjusted_real: usize,
}

impl VerdictTally {
    pub fn add(&mut self, entry: EntryEvidence) {
        match entry.verdict() {
            Verdict::ProbeVerified => self.probe_verified += 1,
            Verdict::RefusedTyped => self.refused_typed += 1,
            Verdict::Wrong => self.wrong += 1,
            Verdict::Untested => self.untested += 1,
        }
        if entry.presence == Presence::Real {
            self.presence_real += 1;
        }
        if entry.counts_real() {
            self.adjusted_real += 1;
        }
    }

    pub fn merge(&mut self, other: &VerdictTally) {
        self.probe_verified += other.probe_verified;
        self.refused_typed += other.refused_typed;
        self.wrong += other.wrong;
        self.untested += other.untested;
        self.presence_real += other.presence_real;
        self.adjusted_real += other.adjusted_real;
    }

    /// Classified entries: the score denominator. Untested
    /// entries are excluded by design.
    pub fn tested(&self) -> usize {
        self.probe_verified + self.refused_typed + self.wrong
    }

    pub fn total(&self) -> usize {
        self.tested() + self.untested
    }

    /// probe-verified / (probe-verified + refused-typed +
    /// wrong). `None` when nothing is classified yet; an
    /// all-untested set has no score, not a zero score.
    pub fn score(&self) -> Option<f64> {
        let tested = self.tested();
        if tested == 0 {
            None
        } else {
            Some(self.probe_verified as f64 / tested as f64)
        }
    }
}

impl FromIterator<EntryEvidence> for VerdictTally {
    fn from_iter<I: IntoIterator<Item = EntryEvidence>>(entries: I) -> VerdictTally {
        let mut tally = VerdictTally::default();
        for entry in entries {
            tally.add(entry);
        }
        tally
    }
}

/// Per-framework tallies from `(framework, evidence)` pairs,
/// sorted by framework name.
pub fn tally_by_framework<'a, I>(entries: I) -> BTreeMap<&'a str, VerdictTally>
where
    I: IntoIterator<Item = (&'a str, EntryEvidence)>,
{
    let mut by_framework: BTreeMap<&'a str, VerdictTally> = BTreeMap::new();
    for (framework, entry) in entries {
        by_framework.entry(framework).or_default().add(entry);
    }
    by_framework
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(presence: Presence, probe: ProbeOutcome) -> EntryEvidence {
        EntryEvidence::new(presence, probe)
    }

    #[test]
    fn each_verdict_classifies() {
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::Passed).verdict(),
            Verdict::ProbeVerified
        );
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::RefusedTyped).verdict(),
            Verdict::RefusedTyped
        );
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::WrongResult).verdict(),
            Verdict::Wrong
        );
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::SilentFailure).verdict(),
            Verdict::Wrong
        );
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::NotProbed).verdict(),
            Verdict::Untested
        );
        // An invalid probe says nothing about the entry.
        assert_eq!(
            entry(Presence::Real, ProbeOutcome::ProbeInvalid).verdict(),
            Verdict::Untested
        );
        assert_eq!(Verdict::ProbeVerified.label(), "probe-verified");
        assert_eq!(Verdict::RefusedTyped.label(), "refused-typed");
        assert_eq!(Verdict::Wrong.label(), "wrong");
        assert_eq!(Verdict::Untested.label(), "untested");
    }

    #[test]
    fn placeholder_counts_wrong() {
        // No probe needed: placeholder behavior in place of
        // the feature is a wrong result.
        assert_eq!(
            entry(Presence::Placeholder, ProbeOutcome::NotProbed).verdict(),
            Verdict::Wrong
        );
        // A probe cannot verify a placeholder into supported.
        assert_eq!(
            entry(Presence::Placeholder, ProbeOutcome::Passed).verdict(),
            Verdict::Wrong
        );
        assert!(!entry(Presence::Placeholder, ProbeOutcome::Passed).counts_real());
    }

    #[test]
    fn score_excludes_untested() {
        // 3 verified, 1 refused, 2 wrong, 4 untested.
        let tally: VerdictTally = [
            entry(Presence::Real, ProbeOutcome::Passed),
            entry(Presence::Real, ProbeOutcome::Passed),
            entry(Presence::StorageOnly, ProbeOutcome::Passed),
            entry(Presence::Real, ProbeOutcome::RefusedTyped),
            entry(Presence::Real, ProbeOutcome::WrongResult),
            entry(Presence::Placeholder, ProbeOutcome::NotProbed),
            entry(Presence::Real, ProbeOutcome::NotProbed),
            entry(Presence::Real, ProbeOutcome::ProbeInvalid),
            entry(Presence::StorageOnly, ProbeOutcome::NotProbed),
            entry(Presence::Shell, ProbeOutcome::NotProbed),
        ]
        .into_iter()
        .collect();
        assert_eq!(tally.probe_verified, 3);
        assert_eq!(tally.refused_typed, 1);
        assert_eq!(tally.wrong, 2);
        assert_eq!(tally.untested, 4);
        assert_eq!(tally.tested(), 6);
        assert_eq!(tally.total(), 10);
        // 3 / (3 + 1 + 2); the 4 untested stay out.
        assert_eq!(tally.score(), Some(0.5));
    }

    #[test]
    fn all_untested_has_no_score() {
        let tally: VerdictTally = [
            entry(Presence::Real, ProbeOutcome::NotProbed),
            entry(Presence::Shell, ProbeOutcome::ProbeInvalid),
        ]
        .into_iter()
        .collect();
        assert_eq!(tally.score(), None);
        assert_eq!(VerdictTally::default().score(), None);
    }

    #[test]
    fn wrong_and_refused_leave_the_real_count() {
        // Presence counts 4 real; the overlay keeps the
        // verified and the untested, drops the wrong-value
        // IMP and the typed refusal, and credits the
        // probe-verified storage-only entry presence missed.
        let tally: VerdictTally = [
            entry(Presence::Real, ProbeOutcome::Passed),
            entry(Presence::Real, ProbeOutcome::WrongResult),
            entry(Presence::Real, ProbeOutcome::RefusedTyped),
            entry(Presence::Real, ProbeOutcome::NotProbed),
            entry(Presence::StorageOnly, ProbeOutcome::Passed),
            entry(Presence::Placeholder, ProbeOutcome::NotProbed),
        ]
        .into_iter()
        .collect();
        assert_eq!(tally.presence_real, 4);
        assert_eq!(tally.adjusted_real, 3);
        assert_eq!(tally.wrong, 2);
    }

    #[test]
    fn guest_verdicts_map_to_presence() {
        assert_eq!(Presence::from_guest_verdict("real"), Some(Presence::Real));
        assert_eq!(
            Presence::from_guest_verdict("storage-only"),
            Some(Presence::StorageOnly)
        );
        assert_eq!(Presence::from_guest_verdict("shell"), Some(Presence::Shell));
        // Bridge plumbing is never a registry entry.
        assert_eq!(Presence::from_guest_verdict("internal"), None);
        assert_eq!(Presence::from_guest_verdict("bogus"), None);
    }

    #[test]
    fn framework_tallies_merge_to_overall() {
        let by_framework = tally_by_framework([
            ("UIKit", entry(Presence::Real, ProbeOutcome::Passed)),
            (
                "UIKit",
                entry(Presence::Placeholder, ProbeOutcome::NotProbed),
            ),
            (
                "Foundation",
                entry(Presence::Real, ProbeOutcome::RefusedTyped),
            ),
            ("Foundation", entry(Presence::Real, ProbeOutcome::NotProbed)),
        ]);
        assert_eq!(by_framework["UIKit"].score(), Some(0.5));
        assert_eq!(by_framework["Foundation"].score(), Some(0.0));
        assert_eq!(by_framework["Foundation"].untested, 1);
        let mut overall = VerdictTally::default();
        for tally in by_framework.values() {
            overall.merge(tally);
        }
        assert_eq!(overall.total(), 4);
        assert_eq!(overall.tested(), 3);
        assert_eq!(overall.adjusted_real, 2);
    }
}
