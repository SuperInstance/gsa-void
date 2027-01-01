# gsa-void

`gsa-void` maps lifted `gsa_fix` to a void or live decision. Fix `1` is no fix. Fix `2` is live 2D. Fix `3` is live 3D. Missing `gsa_fix` is a refusal, not no-fix.

This crate does not parse NMEA and does not open a serial port. The caller lifts first and passes the integer.

Published `nmea-gsa` 0.1.0 emits `gsa_fix` as integer `1`, `2`, or `3` and does not emit `no_fix`. Published `nmea-void` 0.1.0 classifies status `A`/`V` and `no_fix` only. It does not read `gsa_fix`. This crate maps `gsa_fix`. It does not invent a sentence `nmea-gsa` does not emit, and it does not invent a `no_fix` fact as if GSA had emitted one.

This is an independent crate. The library has no dependencies.

## Install

The library name is `gsa_void`.

```rust
use gsa_void::{classify_gsa_fix, FixDecision, GsaVoidError};

match classify_gsa_fix(Some(1)) {
    Ok(FixDecision::NoFix) => println!("VOID"),
    Ok(FixDecision::Live2d) | Ok(FixDecision::Live3d) => println!("LIVE"),
    Err(GsaVoidError::MissingGsaFix) => println!("refused: missing gsa_fix"),
    Err(reason) => println!("refused: {reason}"),
}
```

## Level 1 — map gsa_fix

| `gsa_fix` | Decision | Verdict |
|---|---|---|
| `1` | no fix | VOID |
| `2` | live 2D | LIVE |
| `3` | live 3D | LIVE |

`$GNGSA,A,1,,,,,,,,,,,,,*00` lifts `gsa_fix` `1`. `$GNGSA,A,3,80,71,73,79,69,,,,,,,,1.83,1.09,1.47*17` lifts `gsa_fix` `3`.

## Level 2 — refusals

| Call | Result |
|---|---|
| `classify_gsa_fix(None)` | `MissingGsaFix`, not no-fix |
| `classify_gsa_fix(Some(0))` | `UnknownFix` |
| `classify_gsa_fix(Some(4))` | `UnknownFix` |
| `classify(Some(1), Some("V"))` | `MixedWithRmcStatus` |
| `classify(Some(3), Some("A"))` | `MixedWithRmcStatus` |

A call that mixes `gsa_fix` with RMC status refuses. GSA fix mode and RMC status are different contracts.

## Level 3 — derived no-fix is a decision

`derived_no_fix` returns true only for `FixDecision::NoFix`. That boolean is this crate's decision from `gsa_fix`. It is not a fact `nmea-gsa` emitted. A caller who later asks `nmea-void` must not pretend GSA emitted `no_fix`. Pass GSA through this crate. Pass RMC status and GGA `no_fix` through `nmea-void`.

The caller lifts first. This crate consumes the integer. It does not call a lifter.

## Level 4 — what a successful map does not prove

`gsa_fix` `1` as VOID does not show that a GGA sentence emitted `no_fix`. `gsa_fix` `3` as LIVE does not show that RMC status was `A`. A missing `gsa_fix` does not show no-fix. A derived no-fix boolean does not show that `nmea-gsa` emitted `no_fix`.

The tests map fix `1` to VOID, map fix `3` to LIVE, refuse a missing `gsa_fix`, refuse a mix with RMC status `V`, and keep the read predicate as `gsa_fix`.

## For agents

1. Lift first. Pass `gsa_fix` when that fact was emitted.
2. Do not treat missing `gsa_fix` as no-fix.
3. Do not mix `gsa_fix` with RMC status in one call.
4. Do not invent a `no_fix` fact or a GGA sentence from GSA.
5. Read [docs/guide.md](docs/guide.md) for the mix rules and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
