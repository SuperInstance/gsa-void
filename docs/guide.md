# gsa-void guide

## Why GSA fix needs its own map

GSA reports fix mode as integer `1`, `2`, or `3`. Mode `1` is no fix. Mode `2` is 2D. Mode `3` is 3D. The GSA lifter stores that integer as `gsa_fix`. It does not emit `no_fix`. GGA quality 0 is the sentence that emits `no_fix`. RMC uses status `A` or `V`.

`nmea-void` reads status letters and `no_fix`. It does not read `gsa_fix`. A caller who passes only GSA facts to `nmea-void` has no status letter and no `no_fix` fact. `gsa-void` maps `gsa_fix` so that hole is a named decision.

## Caller job

1. Lift the GSA sentence with the caller's lifter.
2. If the lift is rejected, record reject. Do not invent `gsa_fix`.
3. Pass the lifted `gsa_fix` integer to `classify_gsa_fix`.
4. If RMC status is also present, do not mix it into this call. Classify RMC with `nmea-void`.
5. On VOID, do not invent position facts. On LIVE, the GSA fix mode is 2D or 3D.

This library does not call `nmea-gsa` or `nmea-void`. Published `nmea-gsa` 0.1.0 and `nmea-void` 0.1.0 are the contracts this crate names.

## Decision rules

| Input | Result |
|---|---|
| `gsa_fix` `1` | VOID, no fix |
| `gsa_fix` `2` | LIVE, 2D |
| `gsa_fix` `3` | LIVE, 3D |
| missing `gsa_fix` | refusal, not no-fix |
| `gsa_fix` other than `1`, `2`, or `3` | refusal |
| `gsa_fix` mixed with RMC status | refusal |

## Worked no fix

`$GNGSA,A,1,,,,,,,,,,,,,*00` lifts `gsa_sel` `A` and `gsa_fix` `1`. Empty satellite slots emit no satellite facts. Empty DOP fields emit no DOP facts.

```rust
use gsa_void::{classify_gsa_fix, FixDecision};

assert_eq!(classify_gsa_fix(Some(1)), Ok(FixDecision::NoFix));
assert_eq!(classify_gsa_fix(Some(1)).unwrap().verdict(), "VOID");
```

That VOID is a GSA fix-mode decision. It is not a GGA `no_fix` fact.

## Worked live 3D

`$GNGSA,A,3,80,71,73,79,69,,,,,,,,1.83,1.09,1.47*17` lifts `gsa_fix` `3`.

```rust
use gsa_void::{classify_gsa_fix, FixDecision};

assert_eq!(classify_gsa_fix(Some(3)), Ok(FixDecision::Live3d));
```

## Worked missing fact

No `gsa_fix` fact:

```rust
use gsa_void::{classify_gsa_fix, GsaVoidError};

assert_eq!(classify_gsa_fix(None), Err(GsaVoidError::MissingGsaFix));
```

That refusal is not VOID. A missing sentence never produced `gsa_fix`. A reject never produced `gsa_fix`.

## Worked mix with RMC

RMC status `V` is a different contract. Mixing it with `gsa_fix` refuses.

```rust
use gsa_void::{classify, GsaVoidError};

assert_eq!(
    classify(Some(1), Some("V")),
    Err(GsaVoidError::MixedWithRmcStatus { status: "V".into() })
);
```

Classify GSA here. Classify RMC status with `nmea-void`. Do not merge the two calls.

## Derived boolean

`derived_no_fix` is true only for no-fix. The GSA lifter still did not emit `no_fix`. Keep the predicate name `gsa_fix` on the lifted fact.
