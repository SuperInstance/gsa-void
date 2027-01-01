# gsa-void agent contract

## Call

- `classify_gsa_fix(gsa_fix: Option<i64>) -> Result<FixDecision, GsaVoidError>`
- `classify(gsa_fix, rmc_status) -> Result<FixDecision, GsaVoidError>`
- `derived_no_fix(decision) -> bool`
- `reads_predicate() -> &'static str` returns `gsa_fix`
- `PRED_GSA_FIX` is `gsa_fix`
- `FixDecision::NoFix`, `FixDecision::Live2d`, `FixDecision::Live3d`
- `FixDecision::verdict()` returns `VOID` or `LIVE`

The caller lifts first. Pass `Some(integer)` when `gsa_fix` was emitted. Pass `None` when that fact was absent. Do not parse NMEA here. Do not open a serial port.

Pass `rmc_status` as `None`. A present RMC status letter refuses the mix.

## Success

| `gsa_fix` | Decision | Verdict |
|---|---|---|
| `1` | `FixDecision::NoFix` | VOID |
| `2` | `FixDecision::Live2d` | LIVE |
| `3` | `FixDecision::Live3d` | LIVE |

`derived_no_fix` is true only for `NoFix`. That boolean is this crate's decision. It is not a lifted GSA fact.

## Failure

| Error | Meaning |
|---|---|
| `GsaVoidError::MissingGsaFix` | `gsa_fix` was absent. Not no-fix. |
| `GsaVoidError::UnknownFix` | `gsa_fix` was not `1`, `2`, or `3` |
| `GsaVoidError::MixedWithRmcStatus` | `gsa_fix` was mixed with an RMC status letter |

On any error, emit neither VOID nor LIVE. Do not retry missing `gsa_fix` as no-fix. Do not retry a mix as VOID.

## Invariants

- `nmea-gsa` emits `gsa_fix` and does not emit `no_fix`.
- `nmea-void` does not read `gsa_fix`.
- Missing `gsa_fix` is a refusal, not no-fix.
- GSA fix mode and RMC status stay separate contracts.
- This crate does not invent a sentence `nmea-gsa` does not emit.
- This crate does not invent a `no_fix` fact.
- Integers stay integers.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, classifying RMC status, classifying GGA `no_fix`, inventing a GGA sentence, inventing a `no_fix` fact, and any change to `nmea-gsa` or `nmea-void`.

## does-not-prove

`gsa_fix` `1` as VOID does not prove that a GGA sentence emitted `no_fix`.

`gsa_fix` `3` as LIVE does not prove that RMC status was `A`.

A missing `gsa_fix` does not prove no-fix.

A derived no-fix boolean does not prove that `nmea-gsa` emitted `no_fix`.

A successful map does not prove that the GNSS receiver has a certified fix.
