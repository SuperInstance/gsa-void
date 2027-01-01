use gsa_void::{
    classify, classify_gsa_fix, derived_no_fix, reads_predicate, FixDecision, GsaVoidError, LIVE,
    PRED_GSA_FIX, VOID,
};

/// Published `nmea-gsa` 0.1.0 on `$GNGSA,A,1,,,,,,,,,,,,,*00` emits
/// `gsa_fix` 1 and does not emit `no_fix`.
#[test]
fn gsa_no_fix_mode_is_void() {
    let gsa_fix = Some(1);
    let decision = classify_gsa_fix(gsa_fix).unwrap();
    assert_eq!(decision, FixDecision::NoFix);
    assert_eq!(decision.verdict(), VOID);
    assert!(derived_no_fix(decision));
    assert_eq!(reads_predicate(), PRED_GSA_FIX);
    assert_ne!(reads_predicate(), "no_fix");
}

/// Published `nmea-gsa` 0.1.0 on `$GNGSA,A,3,80,71,73,79,69,,,,,,,,1.83,1.09,1.47*17`
/// emits `gsa_fix` 3.
#[test]
fn gsa_3d_fix_is_live() {
    let decision = classify_gsa_fix(Some(3)).unwrap();
    assert_eq!(decision, FixDecision::Live3d);
    assert_eq!(decision.verdict(), LIVE);
    assert!(!derived_no_fix(decision));
}

#[test]
fn gsa_2d_fix_is_live() {
    let decision = classify_gsa_fix(Some(2)).unwrap();
    assert_eq!(decision, FixDecision::Live2d);
    assert_eq!(decision.verdict(), LIVE);
}

/// Published `nmea-void` 0.1.0 classifies status `A`/`V` and `no_fix`.
/// It does not read `gsa_fix`. This crate maps `gsa_fix` and does not
/// invent a `no_fix` fact as if GSA had emitted it.
#[test]
fn derived_no_fix_is_a_decision_not_a_lifted_gsa_fact() {
    let decision = classify_gsa_fix(Some(1)).unwrap();
    let derived = derived_no_fix(decision);
    assert!(derived);
    assert_eq!(PRED_GSA_FIX, "gsa_fix");
    assert_ne!(PRED_GSA_FIX, "no_fix");
}

#[test]
fn missing_gsa_fix_is_not_no_fix() {
    assert_eq!(classify_gsa_fix(None), Err(GsaVoidError::MissingGsaFix));
    assert_ne!(classify_gsa_fix(None), Ok(FixDecision::NoFix));
    assert_eq!(classify(None, None), Err(GsaVoidError::MissingGsaFix));
}

#[test]
fn mix_of_gsa_fix_with_rmc_status_v_refuses() {
    assert_eq!(
        classify(Some(1), Some("V")),
        Err(GsaVoidError::MixedWithRmcStatus { status: "V".into() })
    );
    assert_ne!(classify(Some(1), Some("V")), Ok(FixDecision::NoFix));
}

#[test]
fn mix_of_gsa_fix_with_rmc_status_a_refuses() {
    assert_eq!(
        classify(Some(3), Some("A")),
        Err(GsaVoidError::MixedWithRmcStatus { status: "A".into() })
    );
}

#[test]
fn unknown_gsa_fix_is_refused() {
    for value in [0, 4, -1, 9] {
        assert_eq!(
            classify_gsa_fix(Some(value)),
            Err(GsaVoidError::UnknownFix(value))
        );
    }
}

#[test]
fn void_is_not_live() {
    assert_ne!(VOID, LIVE);
    assert_eq!(FixDecision::NoFix.verdict(), VOID);
    assert_eq!(FixDecision::Live3d.verdict(), LIVE);
}

#[test]
fn this_crate_does_not_invent_a_gga_sentence() {
    let decision = classify_gsa_fix(Some(1)).unwrap();
    assert_eq!(decision.gsa_fix(), 1);
    assert_eq!(reads_predicate(), "gsa_fix");
}

#[test]
fn live_decision_derived_no_fix_is_false() {
    assert!(!derived_no_fix(FixDecision::Live2d));
    assert!(!derived_no_fix(FixDecision::Live3d));
}
