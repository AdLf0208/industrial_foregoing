# Validation — `industrialforegoing` 0.2.23

The ladder actually run for the delivered package, cheapest first. Rust compile steps went through
`ports/tools/build-slot.sh` (forwarded to `AdLf-PC`, `CARGO_INCREMENTAL=0`, no `--target-dir`,
no `BUILD_LOCAL=1`); `check` and both `fits` runs are the tool's own non-compiling checks, run in
the port. The in-game legs are launcher builds of this port at the campaign pin
**`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** + mixins `e59da909…`; the launcher's own output
reads `Compiling industrialforegoing (1 of 1)` and the exported manifest's `version = "0.2.23"`.
Evidence: `ports/_shared/evidence/industrialforegoing/` and `ports/_shared/evidence/industrialforegoing-e2e/`.

The last **verified and published** slice is **the Washing Factory** (`industrialforegoing:washing_factory`),
from gap 9. `src/runtime.rs` is untouched; the new pure rules are in `src/washing.rs`, the glue in
`src/washingnet.rs`, the carried files in `tools/assemble_washing.py`. The artefact's fields (not
comments) give 60 FE a tick, 100 ticks, two 8,000 mB tanks and a one-slot input; its recipe is not
carried because `industrialforegoing:meat_feeder` is undeclared here. The earlier ladders below are
kept as history.

## Slice 25 — the Fermentation Station: non-game ladder only (2026-11-25, no version appended)

The family was chosen from `notes.md`'s `## Next slice` and the gate passed (both
`industrialforegoing:raw_ore_meat` and `:fermented_ore_meat` are declared keys at this pin). Every
non-game step below ran; the game leg did not, so no `PASS`/`EXIT:0`, control `EXIT:1` or
`SELFTEST=fermentation` `EXIT:1` exists for this slice and **no version was appended** — the
manifest was restored to 0.2.23 and the unverified 0.2.24 build was moved into
`evidence/industrialforegoing/industrialforegoing-slice25-unverified-0.2.24.hmod`.

| step | command | result | evidence |
|---|---|---|---|
| rules, red | `cargo test fermentation::` with the 12 bodies at `todo!()` | **2 passed, 12 failed** — `not yet implemented: decode the saved compound into a Machine` | `industrialforegoing/sdk-test-red-slice25.log` |
| glue, red | `cargo test fermentationnet::` with `tanks`/`read_tanks`/`write_tanks`/`has_contents`/`carried_patch` at `todo!()` | **1 passed, 4 failed** — `not yet implemented: the three declared tanks and their faces` | `industrialforegoing/sdk-test-red-slice25-glue.log` |
| carried files, red | `cargo test content::` before `assemble_fermentation.py` wrote anything | **22 passed, 2 failed** — `…/horizon/block/fermentation_station.json: No such file or directory (os error 2)` | `industrialforegoing/sdk-test-red-slice25-content.log` |
| tests | `cargo test` | **439 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build) |
| format | `cargo fmt --package industrialforegoing --check` (not `--all`) | clean; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-fmt-clippy-slice25.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-fmt-clippy-slice25.log` |
| content | `python3 tools/assemble_fermentation.py --check` | `checked 13 fermentation files: identical` | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, one lease | `BUILD-CMP-IDENTICAL`, no lock; **563,549 B**, 604 files, sha256 `c3f12d2f2e1d4151ff0153537ee89cc1859933b17b5deb1c066c627bade2d856` | `industrialforegoing/sdk-build-slice25.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.24 (native-mod, …)`, exit 0 | `industrialforegoing/sdk-check-fits-slice25.log` |
| fits (pin) | `… --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-check-fits-slice25.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-check-fits-slice25.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** at the time of the 0.2.24 build: runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 439 tests, 0 warnings, check + fits, skills | run in this report |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=97 ok=97 missing-exit=0 bad-exit=0` — the 97 earlier legs are untouched | run in this report |
| in-game | `launcher-game.sh build industrialforegoing …` | **not run** — `blocked(in-game-green: launcher-sdk-assets)`, verbatim below | `/tmp/opencode/if-slice25-launcher-build.log` |

```
Getting the mod tools for the Nov 20 update: 0 of 102 MB
error: The mod tools for the Nov 20 update were refused: missing SDK assets: runtime-x86_64-unknown-linux-gnu.tar.xz
launcher-game.sh: horizon-launcher native-build failed for industrialforegoing 10
```

The cached SDK asset was a 155-byte saved HTTP error body and no valid copy exists anywhere on
disk; the orchestrator measured the same failure on five other ports. Offline mode,
`HORIZON_SDK_BASE` and SDK-cache repair do not help. After the orchestrator restored the shared
`prebuilt/{runtime,api}` slices, four more attempts (three `launcher-game.sh build` calls and one
staged clean-folder `native-build` via `tools/build-game.sh`) still refused — one with
`error: A native build or cache cleanup is running. Try again when it finishes.`, the others with
the verbatim error above (`evidence/industrialforegoing/launcher-sdk-refusal{,-staged}-slice25.log`).
Phase DW (`tools/e2e.sh`) and
`SELFTEST=fermentation` are written — seeded 4,000 mB of `raw_ore_meat`, force `energy 40` /
`progress 99`, assert `data get block <pos> fluids` and the parsed `info` show input 4,000 → 0 and
output 0 → 8,000 mB of `fermented_ore_meat`, with an empty-input counterfactual and the output id
inverted under the selftest — but they were never executed, so they are not evidence.

## 0.2.23 (slice 24, the Washing Factory)

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test washing::` with `bar_length`/`can_increase`/`tick` at `todo!()` | **3 passed, 7 failed** — every new failure `not yet implemented: the washing bar's per-tick FE, rise, reset and 100-mB transform` | `industrialforegoing/sdk-test-red-slice24.log` |
| glue, red | `cargo test` with `tanks`/`container`/`read_tanks`/`write_tanks` at `todo!()` | **411 passed, 6 failed** — four `not yet implemented` glue tests, the census learning `washing_factory`, and the carried-file test before its files existed | `industrialforegoing/sdk-test-red-slice24-glue.log` |
| tests | `cargo test` | **419 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build at `Compiling industrialforegoing v0.2.23`) |
| format | `cargo fmt --package industrialforegoing --check` (not `--all`) | clean after four signature diffs were formatted; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-fmt-clippy-slice24.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-fmt-clippy-slice24.log` |
| content | `python3 tools/assemble_washing.py --check`, `content::the_washing_factory_is_carried` | 10 washing files identical; the recipe is intentionally absent | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, in one lease | two `cmp`-identical builds, no lock; **547,683 B**, 592 files, sha256 `66400a195a34114ce90d2d26f82fb135c10f702855d65fc2056ed89452fb33b1` | `industrialforegoing/sdk-build-slice24.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.23 (native-mod, …)`, exit 0 | `industrialforegoing/sdk-check-fits-slice24.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-check-fits-slice24.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-check-fits-slice24.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 419 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DV) | **`PASS` + `EXIT:0`**; DV: 8,000 mB of `industrialforegoing:meat` and one `minecraft:raw_iron` seeded, one 60-FE tick → input 7,900 mB, output 100 mB of `industrialforegoing:raw_ore_meat` in both the `info` line and `data get block … fluids`, item consumed; empty slot leaves FE and both tanks untouched | `industrialforegoing-e2e/e2e-launcher-slice24.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice24.log` |
| selftest | `SELFTEST=washing` (output fluid → asserted lava) | `FAIL: the saved output tank holds the artefact's declared fluid and amount is industrialforegoing:raw_ore_meat|100, expected industrialforegoing:lava|100` → `EXIT:1` | `…-selftest-washing.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=97 ok=97 missing-exit=0 bad-exit=0` | run in this report |

Notes on this run: the launcher build ran locally (AdLf-PC; the far box lacks libxkbcommon-x11) with
the old `native-*` tag replaced by `native-0a875da-0ee086796399` and the exported manifest reading
`version = "0.2.23"`. The first DV leg died before its assertion because the new parser emitted an
unquoted `|` into `eval` (`7900: command not found`); the root fix is `shlex.quote` in
`tools/parse_washing.py`, and that log is kept as `e2e-launcher-slice24-parse-fix.log` — no assertion
was weakened. Both clean-lock builds were produced in one lease. Both `fits` verdicts used full
40-hex shas. `sdk-test.log` was regenerated outside `ports/` and copied in after the final forwarded
lease, which otherwise restores the remote evidence copy.

## 0.2.22 (slice 23, the Fluid Sieving Machine)

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `bar_length`/`tick` bodies at `todo!()` | **387 passed, 7 failed** — every new failure `not yet implemented: the sieving bar's per-tick FE, rise, reset and one-hundred-mB drain` | `industrialforegoing/sdk-test-red-slice23.log` |
| glue, red | `cargo test` with `tanks`/`container`/`behind` at `todo!()` | **389 passed, 13 failed** — four `not yet implemented` glue tests, the declared-id census learning `fluid_sieving_machine`, and the carried-file test before its files existed | `industrialforegoing/sdk-test-red-slice23-glue.log` |
| tests | `cargo test` | **402 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build at `Compiling industrialforegoing v0.2.22`) |
| format | `cargo fmt --package industrialforegoing --check` (not `--all`) | clean after the signature diffs were formatted; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-clippy-slice23.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (two findings fixed: needless borrow, useless `format!`) | `industrialforegoing/sdk-clippy-slice23.log` |
| content | `python3 tools/assemble_fluidsieving.py --check`, `content::the_fluid_sieving_machine_is_carried` | 13 fluid-sieving files identical; recipe's five ingredients ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, in one lease | two `cmp`-identical builds, no lock; **535,423 B**, 583 files, sha256 `5854b1c23e3cc40eb04d9cf7e2613913ddad16b43a4598e67e8272fa974d84ae` | `industrialforegoing/sdk-build-slice23.log`, `sdk-build-2-slice23.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.22 (native-mod, …)`, exit 0 | `industrialforegoing/sdk-check-fits-slice23.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-check-fits-slice23.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-check-fits-slice23.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 402 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DU) | **`PASS` + `EXIT:0`**; DU: 8,000 mB of `industrialforegoing:fermented_ore_meat` seeded, one sand, 40 → 0 FE, 8,000 → 7,900 mB, `container.0` = `minecraft:redstone` ×1; empty tank leaves FE/tank/sand/output untouched; phase K crafts the `pcp/ggg/aba` recipe | `industrialforegoing-e2e/e2e-launcher-slice23.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice23.log` |
| selftest | `SELFTEST=fluidsieving` (dust → asserted dirt) | `FAIL: container.0 holds the artefact's declared dust is minecraft:redstone|1, expected minecraft:dirt|1` → `EXIT:1` | `…-selftest-fluidsieving.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=93 ok=93 missing-exit=0 bad-exit=0` | run in this report |

Notes on this run: the launcher build ran locally (AdLf-PC; the far box lacks libxkbcommon-x11) and
reported `Compiling industrialforegoing (1 of 1)` with tag `native-0a875da-9dc970ff0bb2` and
exported `version = "0.2.22"`. Two pre-existing plant-gatherer cooldown timing flakes (30/40 and
31/40 after the 12-tick cooldown had ended and the idle bar reset) are kept as
`e2e-launcher-flake-gatherer-slice23.log` and `e2e-launcher-flake-gatherer-2-slice23.log`; the harness
now reads that bar immediately after the forced tick, before the slow `Items`/python read chain, with
the assertion unchanged. Both clean-lock builds were produced in one lease. Both `fits` verdicts
used full 40-hex shas.

## 0.2.21 (slice 22, the Fluid Collector)

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `tick` body at `todo!()` | **370 passed, 7 failed** — every new failure `not yet implemented: the fluid collector's per-operation 1000 FE, one bucket and 100-tick cooldown` | `industrialforegoing/sdk-test-red-slice22.log` |
| glue, red | `cargo test` with `behind`/`area` at `todo!()` | **380 passed, 4 failed** — two `not yet implemented` area tests, the declared-id census learning `fluid_collector`, and the carried-file test before the files existed | `industrialforegoing/sdk-test-red-slice22-glue.log` |
| tests | `cargo test` | **384 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build at `Compiling industrialforegoing v0.2.21`) |
| format | `cargo fmt --package industrialforegoing --check` (not `--all`) | clean after the signature diffs were formatted; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-fmt-clippy-slice22.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-fmt-clippy-slice22.log` |
| content | `python3 tools/assemble_fluidcollector.py --check`, `content::the_fluid_collector_is_carried` | 13 fluid-collector files identical; recipe's five ingredients ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, in one lease | two `cmp`-identical builds, no lock; **521,177 B**, 571 files, sha256 `be7d18b3be923713ae0df8bbb18993b6a44bc98e00aacbb28842900c7f4b3208` | `industrialforegoing/sdk-build-slice22.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.21 (native-mod, …)`, exit 0 | `industrialforegoing/sdk-check-fits-slice22.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-check-fits-slice22.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-check-fits-slice22.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 384 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DT) | **`PASS` + `EXIT:0`**; DT: source cell → air, `minecraft:water 1000/16000 mB` in the tank and saved `fluids`, 10,000 → 9,000 FE, bar inside 1..100; empty cell leaves cell/FE/tank untouched | `industrialforegoing-e2e/e2e-launcher-slice22.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice22.log` |
| selftest | `SELFTEST=fluidcollector` (collected water → asserted lava) | `FAIL: the fluid id in the tank is minecraft:water, expected minecraft:lava` → `EXIT:1` | `…-selftest-fluidcollector.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=88 ok=88 missing-exit=0 bad-exit=0` | run in this report |

Notes on this run: the launcher build could not run on the far box (missing
`libxkbcommon-x11.so.0`), so the launcher leg ran on `AdLf-PC` with the old `native-0a875da-c7bf…`
tag and its export removed first. Three earlier-phase timing flakes in the selftest were kept as
named logs (`e2e-launcher-flake-drill-facing-slice22.log`,
`e2e-launcher-flake-sources-slice22.log`); the retry reached DT. Both clean-lock builds were
produced in one lease. Both `fits` verdicts used full 40-hex shas.

## 0.2.20 (slice 21, the Block Breaker)

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `tick` body at `todo!()` | **352 passed, 7 failed** — every new failure `not yet implemented: the block breaker's per-operation 1000 FE, one routed drop and 100-tick cooldown` | `industrialforegoing/sdk-test-red-slice21.log` |
| glue, red | `cargo test` with `behind`/`area` at `todo!()` | **362 passed, 3 failed** — two `not yet implemented` area tests plus the declared-id census learning `block_breaker` | `industrialforegoing/sdk-test-red-slice21-glue.log` |
| tests | `cargo test` | **366 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build at `Compiling industrialforegoing v0.2.20`) |
| format | `cargo fmt --check` (not `--all`) | clean after the one `break_cell` signature diff was fixed; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-fmt-clippy-slice21.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-fmt-clippy-slice21.log` |
| content | `python3 tools/assemble_blockbreaker.py --check`, `content::the_block_breaker_is_carried` | 14 block-breaker files identical; recipe's seven ingredients ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, in one lease | two `cmp`-identical builds, no lock; **507,683 B**, 559 files, sha256 `a551748585262c6cf62fe70569749666e97019bcb19f0df476ca8f844a7557ab` | `sdk-build-slice21.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.20 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 | `industrialforegoing/sdk-check-fits-slice21.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-check-fits-slice21.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-check-fits-slice21.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 366 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DS) | **`PASS` + `EXIT:0`**; DS: stone cell → air, one `minecraft:stone` in `container.0`, 10,000 → 9,000 FE, bar inside 1..100; empty cell leaves cell/FE/output untouched | `industrialforegoing-e2e/e2e-launcher-slice21.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice21.log` |
| selftest | `SELFTEST=blockbreaker` (stone drop → asserted dirt) | `FAIL: the drop id in container.0 is minecraft:stone, expected minecraft:dirt` → `EXIT:1` | `…-selftest-blockbreaker.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=81 ok=81 missing-exit=0 bad-exit=0` | run in this report |

Notes on this run: one pre-existing phase-O speed-4 flake (an 18-tick window crossed a bar reset,
52 → 60) is kept as `e2e-launcher-flake-augment-slice21.log`; the retry reached DS and phase K
crafted the breaker's `PGP/IMD/SRS` recipe. Both clean-lock builds were produced in one lease (the
forwarder restores its archive between leases). Both `fits` verdicts used full 40-hex shas.

## 0.2.19 (slice 20, the Block Placer) — history

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `tick` body at `todo!()` | **334 passed, 7 failed** — every new failure `not yet implemented: the block placer's per-operation 1000 FE, one consumed item and 100-tick cooldown` | `industrialforegoing/sdk-test-red-slice20.log` |
| glue, red | `cargo test` with `behind` at `todo!()` | **344 passed, 3 failed** — two `not yet implemented: the six-way face's opposite cell` plus the declared-id census learning the new id | `industrialforegoing/sdk-test-red-slice20-glue.log` |
| tests | `cargo test` | **348 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build at `Compiling industrialforegoing v0.2.19`) |
| format | `cargo fmt --check` (not `--all`) | clean; `src/runtime.rs` hash unchanged (`83ae3b111494…`) | `industrialforegoing/sdk-fmt-slice20.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (one `useless_format` in the new carried-content test fixed at its root) | `industrialforegoing/sdk-clippy-slice20.log` |
| content | `python3 tools/assemble_blockplacer.py --check`, `content::the_block_placer_is_carried` | 14 block-placer files identical; recipe's three ingredients ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2, in one lease | two `cmp`-identical builds, no lock; **494,293 B**, 546 entries, sha256 `bf5ff409565853177ff146c67d67177a988d02ea33e7fb910e955bc18b73a05f` | `sdk-build-slice20.log`, `sdk-build-2-slice20.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.19 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 | `industrialforegoing/sdk-check-slice20.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-fits-slice20.log` |
| fits (other) | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-fits-slice20.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 348 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DR) | **`PASS` + `EXIT:0`**; DR: 10,000 → 9,000 FE, input `1x minecraft:stone` → `empty`, bar inside 1..100, `minecraft:stone` at `[361, 101, 0]`; empty input leaves cell/FE/input untouched | `industrialforegoing-e2e/e2e-launcher-slice20.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice20.log` |
| selftest | `SELFTEST=blockplacer` (stone → asserted dirt) | `FAIL: the block written at the pointed cell is minecraft:stone, expected minecraft:dirt` → `EXIT:1` | `…-selftest-blockplacer.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=77 ok=77 missing-exit=0 bad-exit=0` | run in this report |

## 0.2.18 (slice 19, the Fluid Placer) — history

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `tick` body at `todo!()` | **316 passed, 7 failed** — every new failure `not yet implemented: the fluid placer's per-operation 1000 mB, 1000 FE and 100-tick cooldown` | `industrialforegoing/sdk-test-red-slice19.log` |
| glue, red | `cargo test` with `behind` at `todo!()` | **327 passed, 3 failed** — two `not yet implemented: the six-way face's opposite cell` plus the declared-id census learning the new id | `industrialforegoing/sdk-test-red-slice19-glue.log` |
| tests | `cargo test` | **330 passed**, 0 failed | `industrialforegoing/sdk-test.log` (regenerated after the final build) |
| format | `cargo fmt --check` (not `--all`) | clean; `src/runtime.rs` hash unchanged | `industrialforegoing/sdk-fmt-slice19.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-clippy-slice19.log` |
| content | `python3 tools/assemble_fluidplacer.py --check`, `content::the_fluid_placer_is_carried` | 13 fluid-placer files identical; recipe's three tags ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | two `cmp`-identical builds, no lock; **480,481 B**, 533 entries, sha256 `5696e1ec05118a4e399795a0fee8f2c732d071c9a1387a662dc4866beaed4700` | `sdk-build-slice19.log`, `sdk-build-2-slice19.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.18 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 | `industrialforegoing/sdk-check-slice19.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da` | `0a875da  made for`, exit 0 (local SDK mirror: GitHub's releases API 404'd) | `industrialforegoing/sdk-fits-slice19.log` |
| fits (other) | `… --build 0b14f8a` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-fits-slice19.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | **1/1** — runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 330 tests, 0 warnings, check + fits, skills | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DQ) | **`PASS` + `EXIT:0`**; DQ: 2,000 → 1,000 mB, 10,000 → 9,000 FE, bar 97/100, `minecraft:water` at `[351, 101, 0]`; empty tank leaves cell/FE/tank untouched | `industrialforegoing-e2e/e2e-launcher-slice19.log` |
| control | the same script on `GAME=$CONTROL_GAME` | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice19.log` |
| selftest | `SELFTEST=fluidplacer` (water → asserted lava) | `FAIL: the fluid written at the pointed cell is minecraft:water, expected minecraft:lava` → `EXIT:1` | `…-selftest-fluidplacer.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=73 ok=73 missing-exit=0 bad-exit=0` | run in this report |

## 0.2.17 (slice 18, the Plant Sower) — history

The slice is **the Plant Sower** (`industrialforegoing:plant_sower`): the planting half of the
agriculture family, from gap 9. `src/runtime.rs` is untouched; the new pure rules are in
`src/plantsower.rs`, the glue in `src/plantsowernet.rs`, the carried files in
`tools/assemble_plantsower.py`.

| step | command | result | evidence |
|---|---|---|---|
| tests, red | `cargo test` with the new `tick` body at `todo!()` | **299 passed, 6 failed** — every new failure `not yet implemented: the planting cooldown, the 1000 FE cost and the 20 FE powered miss` | `industrialforegoing/sdk-test-red-slice18.log` |
| glue, red | `cargo test` with `area`/`soil_for` at `todo!()` | **310 passed, 2 failed** — `not yet implemented: the TOP_UP area and its soil` / `not yet implemented: the crop soils` | `industrialforegoing/sdk-test-red-slice18-glue.log` |
| tests | `cargo test` | **312 passed**, 0 failed (`Compiling industrialforegoing v0.2.17`) | `industrialforegoing/sdk-test.log` (regenerated after the final build) |
| format | `cargo fmt --check` (not `--all`) | clean; `src/runtime.rs` hash unchanged (`83ae3b111494…`) | `industrialforegoing/sdk-fmt-slice18.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** | `industrialforegoing/sdk-clippy-slice18.log` |
| content | `python3 tools/assemble_plantsower.py --check`, `content::the_plant_sower_is_carried` | 13 plant-sower files identical; recipe's three tags ship | run in this report |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `cmp`-identical, no `Cargo.lock` | `industrialforegoing/sdk-build-slice18.log`, `sdk-build-2-slice18.log` |
| check | `cargo horizon-mod check industrialforegoing.hmod` | `industrialforegoing 0.2.17 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **466,468 B**, 521 entries, sha256 `b0e540b3adb98a4d3bd89e3b3bec189802505b0e02754916fc61eba2f258d115`, exit 0 | `industrialforegoing/sdk-check-slice18.log` |
| fits (pin) | `cargo horizon-mod fits industrialforegoing.hmod --build 0a875da` | `0a875da  made for`, exit 0 | `industrialforegoing/sdk-fits-slice18.log` |
| fits (other) | `… --build 0b14f8a` | `0b14f8a  fits`, exit 0 | `industrialforegoing/sdk-fits-slice18.log` |
| runtime | packed `src/runtime.rs` = tree | identical, `83ae3b111494…` | gate row below |
| package gate | `python3 ports/tools/verify-sdk-package.py industrialforegoing` | 1/1 (runtime byte-identical, `package matches the tree`, R9 clean, no packed lock, 312 tests, 0 warnings, check + fits, skills) | run in this report |
| in-game, green | `launcher-game.sh build industrialforegoing` + `tools/e2e.sh` (phases A–DP) | **`PASS` + `EXIT:0`**; DP: one `wheat_seeds` plants `minecraft:wheat[age=0]` at `[340, 103, 0]` from farmland at `[340, 102, 0]`, buffer 10,000 → 9,000 FE, input 1 → 0, bar inside 1..8; empty powered box 10,000 → 9,980 FE; empty uncharged box 0 → 0 FE | `industrialforegoing-e2e/e2e-launcher-slice18.log` |
| control | the same script on `GAME=$CONTROL_GAME` (same Nightly, no package) | `FAIL: the machine item did not register` → `EXIT:1` | `…-control-slice18.log` |
| selftest, plantsower | `SELFTEST=plantsower` (planted crop age 0 → asserted 1) | `FAIL: the planted cell state (wheat default state) is minecraft:wheat[age=0], expected minecraft:wheat[age=1]` → `EXIT:1` | `…-selftest-plantsower.log` |
| log gate | `python3 ports/tools/check-e2e-logs.py industrialforegoing-e2e --strict` | `logs=61 ok=61 missing-exit=0 bad-exit=0` | run in this report |
| skills gate | `python3 ports/tools/check-skills.py --notes industrialforegoing` | PASS | `verify-sdk-package.py` row |

Artifact: **466,468 B**, SHA-256
`b0e540b3adb98a4d3bd89e3b3bec189802505b0e02754916fc61eba2f258d115`, **521** entries, no packed
`Cargo.lock`, `src/runtime.rs` byte-identical to the tree (`83ae3b111494…`). The in-game reads that
matter: the machine at `[340, 101, 0]`, facing west, points at `[340, 103, 0]` with farmland at
`[340, 102, 0]`; one seed plants the crop's default state, costs 1,000 FE and rests inside the
`floor(40 × 0.2) = 8` branch. The artefact's powered miss costs exactly 20 FE; only the uncharged
buffer leaves FE untouched (the brief's prose is recorded as discrepancy 83 in `notes.md`).

## Notes on the 0.2.19 run

- The artefact's stale "400FE" comment was rejected in favour of the field (1,000 FE), and the
  0.2.18 Next-slice prose's "9-slot input" was rejected in favour of the tile's `3 * 6 = 18`, read
  from `BlockPlacerTile`/`BlockPlacerConfig` at `ce2852db` before any number was chosen.
- The first green attempt failed in phase K: my new `PDP/DMD/PRP` craft grid supplied plastic at
  100/102 but omitted the two cells at 106/108, so the recipe could not match. The failing log is
  kept as `e2e-launcher-slice20-craft-grid.log`; the grid was repaired, no assertion weakened.
- Clippy caught a `useless_format` in the new carried-content test; it was fixed to a plain string,
  then `fmt --check` + clippy were both clean.
- The two clean-lock builds were produced in **one** lease; the forwarder re-syncs the port and
  restores its archive between leases, so two separate build leases would compare old vs new bytes.
- `sdk-test.log` was regenerated after the final build (through the forwarded lease, whose pull
  brings the canonical evidence log back) and shows `Compiling industrialforegoing v0.2.19` and
  348 tests. Both `fits` verdicts used full 40-hex shas; the upstream releases API answered this
  run, so no local-SDK mirror was needed.

## Notes on the 0.2.18 run

- The artefact's two stale config comments (400 FE, 8,000 mB) were rejected in favour of the fields
  (1,000 FE, 16,000 mB), as in slices 16–18. `maxProgress`'s comment agrees at 100.
- Two harness bugs were fixed at the root, not by weakening assertions: the `fluid` command takes a
  `<fluid:word>` so the e2e now sends `water` (the command's `qualify_fluid` makes it
  `minecraft:water`), and the cell assertion uses `ctl block`'s `.name` because 26.3 spells the
  source state `minecraft:water[level=0]`. Their failing logs are kept as
  `e2e-launcher-flake-retry1-slice19.log` and `e2e-launcher-waterstate-attempt{4,5,6}-slice19.log`.
- Pre-existing timing flakes (water-flow source count, augment seating, farmland hydration, pink
  slime stock, a launch race) are kept as `e2e-launcher-flake-{sources,augment,launch,retry2,retry3,retry5,retry6}-slice19.log`;
  the green run reached phase DQ on attempt 7. No assertion was weakened.
- `cargo horizon-mod fits` could not reach `api.github.com/repos/horizon-rust/horizon/releases`
  (HTTP 404 for the whole org during this run). Both verdicts were produced by the tool against the
  in-tree SDKs via `HORIZON_SDK_BASE=ports/_shared/sdk`; the launcher's own cached release list
  confirms the two builds. No package content was changed for this workaround.
- Both clean-lock builds were produced inside **one** lease: the forwarder re-syncs the port before
  each lease and had restored the previous archive between two separate build leases, so the
  first `cmp` attempt compared the old package with the new one.

## Notes on the 0.2.17 run

- The artefact's `RangeManager.RangeType.TOP_UP` points two blocks above the machine, not behind it;
  the brief's "behind" wording is superseded. Its `maxProgress` comment says 100 but the field is 40.
- The 8-tick plant cooldown is shorter than the `ctl block` / `data get` read chain: the first run
  read 8,980 FE because a second (powered-miss) attempt ran before the buffer read. The leg now
  reads the exact FE first after a two-tick wait; the failed log is kept as
  `e2e-launcher-slice18-cooldown-race.log` and no assertion was weakened.
- Eight pre-DP flakes (a stale gatherer cooldown, a chamber that did not place, the water-flow count,
  an aim failure, an unanswered chat path and an aim timeout) are kept as named logs; the green run
  and the `SELFTEST=plantsower` failure both reached phase DP.
- The forwarded slot runner pulls the remote `ports/_shared/evidence/` back at the end of a lease;
  `sdk-test.log` was therefore regenerated through a path outside `ports/` and copied in after the
  last forwarded run, so the log shows `Compiling industrialforegoing v0.2.17` and 312 tests.
- The earlier ladders (0.2.0 migration, retired `.hnmod`, slices 1–17) are kept in `notes.md` as
  history.
