//! Map lifted `gsa_fix` to a void or live decision.
//!
//! `gsa_fix` `1` is no fix. `gsa_fix` `2` is live 2D. `gsa_fix` `3` is
//! live 3D. A GSA lifter emits `gsa_fix` and does not emit `no_fix`.
//! A VOID classifier that reads status letters and `no_fix` does not
//! read `gsa_fix`. This crate maps the integer. It does not invent a
//! sentence the GSA lifter does not emit.
//!
//! Missing `gsa_fix` is a refusal, not no-fix. A call that mixes
//! `gsa_fix` with RMC status refuses.
//!
//! ```
//! use gsa_void::{classify_gsa_fix, FixDecision};
//!
//! assert_eq!(classify_gsa_fix(Some(1)), Ok(FixDecision::NoFix));
//! assert_eq!(classify_gsa_fix(Some(3)), Ok(FixDecision::Live3d));
//! assert!(classify_gsa_fix(None).is_err());
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Predicate emitted by a GSA lifter for fix mode.
pub const PRED_GSA_FIX: &str = "gsa_fix";
/// Wire name for no fix.
pub const VOID: &str = "VOID";
/// Wire name for a live 2D or 3D fix.
pub const LIVE: &str = "LIVE";

/// Decision from a lifted `gsa_fix` integer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FixDecision {
    /// `gsa_fix` `1`. No fix. VOID.
    NoFix,
    /// `gsa_fix` `2`. Live 2D.
    Live2d,
    /// `gsa_fix` `3`. Live 3D.
    Live3d,
}

impl FixDecision {
    /// Stable verdict: `VOID` or `LIVE`.
    pub const fn verdict(self) -> &'static str {
        match self {
            FixDecision::NoFix => VOID,
            FixDecision::Live2d | FixDecision::Live3d => LIVE,
        }
    }

    /// True when the decision is no fix.
    pub const fn is_no_fix(self) -> bool {
        matches!(self, FixDecision::NoFix)
    }

    /// True when the decision is a live 2D or 3D fix.
    pub const fn is_live(self) -> bool {
        matches!(self, FixDecision::Live2d | FixDecision::Live3d)
    }

    /// Lifted `gsa_fix` integer for this decision.
    pub const fn gsa_fix(self) -> i64 {
        match self {
            FixDecision::NoFix => 1,
            FixDecision::Live2d => 2,
            FixDecision::Live3d => 3,
        }
    }
}

impl fmt::Display for FixDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.verdict())
    }
}

/// Why a GSA void check was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GsaVoidError {
    /// `gsa_fix` was absent. Missing is not no-fix.
    MissingGsaFix,
    /// `gsa_fix` was not `1`, `2`, or `3`.
    UnknownFix(i64),
    /// `gsa_fix` was mixed with an RMC status letter.
    MixedWithRmcStatus { status: String },
}

impl fmt::Display for GsaVoidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GsaVoidError::MissingGsaFix => write!(f, "missing gsa_fix"),
            GsaVoidError::UnknownFix(value) => write!(f, "unknown gsa_fix {value}"),
            GsaVoidError::MixedWithRmcStatus { status } => {
                write!(f, "gsa_fix mixed with RMC status {status}")
            }
        }
    }
}

impl std::error::Error for GsaVoidError {}

/// Map a lifted `gsa_fix` integer to a void or live decision.
///
/// `None` is [`GsaVoidError::MissingGsaFix`], not no-fix. Integers
/// other than `1`, `2`, or `3` are [`GsaVoidError::UnknownFix`].
pub fn classify_gsa_fix(gsa_fix: Option<i64>) -> Result<FixDecision, GsaVoidError> {
    match gsa_fix {
        None => Err(GsaVoidError::MissingGsaFix),
        Some(1) => Ok(FixDecision::NoFix),
        Some(2) => Ok(FixDecision::Live2d),
        Some(3) => Ok(FixDecision::Live3d),
        Some(other) => Err(GsaVoidError::UnknownFix(other)),
    }
}

/// Classify `gsa_fix`. If an RMC status letter is also present, refuse
/// the mix. GSA fix mode and RMC status are different contracts.
pub fn classify(
    gsa_fix: Option<i64>,
    rmc_status: Option<&str>,
) -> Result<FixDecision, GsaVoidError> {
    if let Some(status) = rmc_status {
        return Err(GsaVoidError::MixedWithRmcStatus {
            status: status.to_string(),
        });
    }
    classify_gsa_fix(gsa_fix)
}

/// Derived no-fix boolean from this crate's decision.
///
/// This boolean is not a fact the GSA lifter emitted. The lifter emits
/// `gsa_fix`. It does not emit `no_fix`.
pub fn derived_no_fix(decision: FixDecision) -> bool {
    decision.is_no_fix()
}

/// Predicate name this crate reads. It does not invent `no_fix`.
pub fn reads_predicate() -> &'static str {
    PRED_GSA_FIX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsa_fix_1_is_no_fix() {
        let decision = classify_gsa_fix(Some(1)).unwrap();
        assert_eq!(decision, FixDecision::NoFix);
        assert!(decision.is_no_fix());
        assert!(!decision.is_live());
        assert_eq!(decision.verdict(), VOID);
        assert!(derived_no_fix(decision));
    }

    #[test]
    fn gsa_fix_2_is_live_2d() {
        let decision = classify_gsa_fix(Some(2)).unwrap();
        assert_eq!(decision, FixDecision::Live2d);
        assert!(decision.is_live());
        assert!(!decision.is_no_fix());
        assert_eq!(decision.verdict(), LIVE);
        assert!(!derived_no_fix(decision));
    }

    #[test]
    fn gsa_fix_3_is_live_3d() {
        let decision = classify_gsa_fix(Some(3)).unwrap();
        assert_eq!(decision, FixDecision::Live3d);
        assert_eq!(decision.verdict(), LIVE);
        assert_eq!(decision.gsa_fix(), 3);
    }

    #[test]
    fn missing_gsa_fix_is_refused_and_is_not_no_fix() {
        assert_eq!(classify_gsa_fix(None), Err(GsaVoidError::MissingGsaFix));
        assert_ne!(classify_gsa_fix(None), Ok(FixDecision::NoFix));
    }

    #[test]
    fn mix_with_rmc_status_v_is_refused() {
        assert_eq!(
            classify(Some(1), Some("V")),
            Err(GsaVoidError::MixedWithRmcStatus { status: "V".into() })
        );
        assert_eq!(
            classify(Some(3), Some("V")),
            Err(GsaVoidError::MixedWithRmcStatus { status: "V".into() })
        );
    }

    #[test]
    fn mix_with_rmc_status_a_is_refused() {
        assert_eq!(
            classify(Some(3), Some("A")),
            Err(GsaVoidError::MixedWithRmcStatus { status: "A".into() })
        );
    }

    #[test]
    fn unknown_fix_is_refused() {
        assert_eq!(classify_gsa_fix(Some(0)), Err(GsaVoidError::UnknownFix(0)));
        assert_eq!(classify_gsa_fix(Some(4)), Err(GsaVoidError::UnknownFix(4)));
    }

    #[test]
    fn reads_gsa_fix_and_does_not_invent_no_fix_predicate() {
        assert_eq!(reads_predicate(), "gsa_fix");
        assert_ne!(reads_predicate(), "no_fix");
        assert_eq!(PRED_GSA_FIX, "gsa_fix");
    }

    #[test]
    fn classify_without_rmc_status_uses_gsa_fix() {
        assert_eq!(classify(Some(1), None), Ok(FixDecision::NoFix));
        assert_eq!(classify(Some(3), None), Ok(FixDecision::Live3d));
        assert_eq!(classify(None, None), Err(GsaVoidError::MissingGsaFix));
    }
}
