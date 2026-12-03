# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-alpha.30](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.29...lox-time-v0.1.0-alpha.30) - 2026-12-03

### Added

- *(lox-time)* add js feature for now() on wasm32-unknown-unknown
- *(lox-time)* convert between Time and hifitime epochs

## [0.1.0-alpha.29](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.28...lox-time-v0.1.0-alpha.29) - 2026-11-24

### Added

- *(lox-time)* [**breaking**] remove the chrono integration
- *(lox-time)* convert between Time and jiff and time timestamps
- *(lox-time)* convert between Time and SystemTime and add now constructors
- *(lox-core)* [**breaking**] limit trajectory extrapolation and sample interval ends

### Fixed

- *(lox-time)* avoid overflow for instants near the limits of i64
- *(lox-core,lox-time)* [**breaking**] convert TimeDelta to chrono::TimeDelta as a duration
- *(lox-time)* merge sub-microsecond last steps in step_by_inclusive
- *(lox-space)* clean up feature gates

### Other

- remove redundant homepage metadata
- *(lox-time)* [**breaking**] re-export TimeDelta at the crate root
- *(lox-time)* move module docs into the modules
- *(lox-core)* [**breaking**] flatten the lox_core::time module
- *(lox-time)* [**breaking**] take self by value in TimeOfDay::with_subsecond
- *(lox-time)* make TimeOfDay methods const
- *(lox-time)* [**breaking**] remove the ToDelta trait
- *(lox-core,lox-time)* [**breaking**] move calendar, Julian date and civil time types to lox-time
- *(lox-core)* [**breaking**] trim TimeDelta constructors and decouple Julian dates
- *(lox-core)* [**breaking**] remove TimeDeltaBuilder
- *(lox-core)* clean-up imports and constants
- *(lox-core)* [**breaking**] merge the numeric constant modules into time::constants
- remove unnecessary Seconds type
- repair changelogs broken by SPDX headers

## [0.1.0-alpha.28](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.27...lox-time-v0.1.0-alpha.28) - 2026-10-14

### Fixed

- *(lox-time)* re-enable chrono interop

### Other

- *(lox-core)* [**breaking**] remove types module

## [0.1.0-alpha.27](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.26...lox-time-v0.1.0-alpha.27) - 2026-08-25

### Added

- *(lox-approx)* add lox-approx crate

### Fixed

- *(lox-time,lox-frames)* correct the sign of the default TAI<->UT1 offset
- *(lox-time)* reject mismatched time scales in Sub and add checked constructors
- revert Origin type-parameter renames in offsets and rotations traits

### Other

- *(lox-time)* remove the unused UtcInterval and TimeInterval::to_utc
- *(lox-time)* represent intervals as an epoch plus a duration
- *(lox-analysis)* make the Scenario interval runtime-scaled
- drop the time-scale type parameter from the orbit and analysis layers
- document the runtime/static type split, add prelude enums and changelog entries
- default Time/Orbit/Trajectory type params to the runtime enums, drop Dyn aliases
- privatize the dynamic modules as origin/frame, re-export at crate root
- rename DynOrigin/DynFrame/DynTimeScale to Origin/Frame/TimeScale
- rename Origin trait to CoordinateOrigin, TimeScale trait to ContinuousTimeScale
- dependency cleanup
- *(lox-core/lox-time)* remove TimeDelta sentinels

### Changed

- [**breaking**] `Interval` is now represented as an epoch plus a `TimeDelta` instead of a pair of bounds, so a `TimeInterval` cannot straddle two time scales. `Interval::new(start, end)` still exists and derives the duration, which means a scale mismatch now panics at construction. Adds `Interval::from_duration`.
- [**breaking**] `Interval::new`, `end`, `contains_time`, `intersect`, `overlaps`, `contains`, `step_by` and `linspace` now require `T: Add<TimeDelta>` and/or `T: Sub<Output = TimeDelta>`, so `Interval` no longer works over bound types without time-delta arithmetic
- [**breaking**] remove `UtcInterval` and `TimeInterval::to_utc`; UTC has no well-defined `TimeDelta` arithmetic, and both were unused. Convert the bounds individually with `Time::to_utc` if needed.

### Changed

- [**breaking**] `Time - Time` now panics on mismatched time scales instead of silently subtracting raw deltas; the impl gains an `Eq` bound on the scale, consistent with `Ord`
- add `Time::checked_sub` and `TimeInterval::try_new` for recoverable handling of scale mismatches

### Changed

- [**breaking**] `TimeScale` now serializes as its standard abbreviation (`"TAI"`) rather than its variant name (`"Tai"`), matching the zero-sized scale types so the wire format no longer depends on which representation was used

### Changed

- `TimeInterval` and `TimeSeries` now default their scale parameter to `TimeScale`
- add `TimeInterval::into_dynamic`, mirroring `Time::into_dynamic`

### Changed

- [**breaking**] rename the `TimeScale` trait to `ContinuousTimeScale`
- [**breaking**] rename the `DynTimeScale` enum to `TimeScale`
- [**breaking**] `Time<T>` now defaults to `Time<TimeScale>`; the `DynTime` alias is removed
- [**breaking**] rename `Time::into_dyn` to `Time::into_dynamic` and `Utc::to_dyn_time` to `Utc::to_dynamic_time`

## [0.1.0-alpha.26](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.25...lox-time-v0.1.0-alpha.26) - 2026-05-26

### Other

- *(lox-time)* fix broken intra-doc links

## [0.1.0-alpha.25](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.24...lox-time-v0.1.0-alpha.25) - 2026-05-18

### Added

- *(lox-time)* add no_std compat
- *(lox-math/lox-units)* add no_std compat
- *(lox-core)* make lox-core no_std compatible

### Other

- remove num* dependencies
- *(lox-core)* add no_std tests and clippy
- *(lox-core)* replace datetime regex with nom parser

## [0.1.0-alpha.24](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.23...lox-time-v0.1.0-alpha.24) - 2026-05-16

### Added

- *(lox-time)* add GPS time scale

### Fixed

- *(lox-odm)* fix offset handling

## [0.1.0-alpha.23](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.22...lox-time-v0.1.0-alpha.23) - 2026-05-11

### Fixed

- *(lox-time)* error when comparing mismatched time scales
- fix ZST serialization

## [0.1.0-alpha.22](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.21...lox-time-v0.1.0-alpha.22) - 2026-04-26

### Other

- updated the following local packages: lox-core

## [0.1.0-alpha.21](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.20...lox-time-v0.1.0-alpha.21) - 2026-04-20

### Other

- updated the following local packages: lox-core

## [0.1.0-alpha.20](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.19...lox-time-v0.1.0-alpha.20) - 2026-04-03

### Other

- updated the following local packages: lox-core

## [0.1.0-alpha.19](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.18...lox-time-v0.1.0-alpha.19) - 2026-03-31

### Other

- updated the following local packages: lox-core

## [0.1.0-alpha.18](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.17...lox-time-v0.1.0-alpha.18) - 2026-03-26

### Added

- *(lox-time)* add time series

### Fixed

- *(lox-time)* use $crate paths in time! and utc! macros

### Other

- fix all cargo-shear lints

## [0.1.0-alpha.17](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.16...lox-time-v0.1.0-alpha.17) - 2026-03-05

### Other

- add crate-level READMEs
- *(lox-derive/lox-test-utils/lox-comms/lox-time)* add doc comments
- clean up metadata

## [0.1.0-alpha.16](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.15...lox-time-v0.1.0-alpha.16) - 2026-03-05

### Other

- updated the following local packages: lox-core, lox-math, lox-units

## [0.1.0-alpha.15](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.14...lox-time-v0.1.0-alpha.15) - 2026-03-02

### Added

- *(lox-core)* add time units

### Other

- *(lox-core/lox-time)* deduplicate time range APIs

## [0.1.0-alpha.14](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.13...lox-time-v0.1.0-alpha.14) - 2026-02-27

### Other

- *(lox-orbits)* refactor event detection

## [0.1.0-alpha.13](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.12...lox-time-v0.1.0-alpha.13) - 2026-02-25

### Added

- add conversions to `dyn` types

### Other

- *(lox-orbits)* address review comments
- *(lox-orbits)* re-design propagator API
- add into_dyn tests
- add fast paths for no-op conversions

## [0.1.0-alpha.12](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.11...lox-time-v0.1.0-alpha.12) - 2026-02-22

### Added

- add optional serde feature
- *(lox-core)* implement chrono interop
- *(lox-time)* implement chrono interop
- *(lox-time)* use compensated sum for two-float deltas
- *(lox-time)* add intervals
- *(lox-orbits)* re-design trajectories
- add SSO builder and Earth ephemeris

### Fixed

- *(lox-time)* fix chrono conversion
- *(lox-time)* re-export ChronoError
- *(lox-time)* improve precision of TCB and TCG conversions

### Other

- *(lox-time)* simplify TAI<->UTC conversions
- *(lox-frames)* rewrite frame transforms
- *(lox-time)* make LSP trait easier to implement
- *(lox-time)* implement offsets via `OffsetProvider` trait

## [0.1.0-alpha.11](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.10...lox-time-v0.1.0-alpha.11) - 2025-10-29

### Added

- *(lox-orbits)* add new Orbit types
- *(lox-time)* add attosecond-resolution deltas
- *(lox-derive)* implement OffsetProvider derive macro
- add lox-test-utils crate and refine EOP parser interface
- *(lox-earth)* implement new EOP parser and data provider

### Fixed

- fix formatting and use stable rustfmt

### Other

- move time primitives to lox-core
- move lox-units code to lox-core
- *(lox-units)* restructure constants to match std
- update SPDX headers and add helper script
- make Lox REUSE-compliant
- get rid of float_eq and lox_math::is_close
- start reimplementation of frame transformations
- consolidate constants in lox-units
- *(lox-time)* consolidate julian_dates modules
- move type aliases to lox-units
- refactor all the things
- *(lox-time)* fix Python tests
- *(lox-time)* remove obsolete trait
- *(lox-time)* use provider pattern
- *(lox-units/lox-math)* move constants to lox-units

## [0.1.0-alpha.10](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.9...lox-time-v0.1.0-alpha.10) - 2025-09-19

### Other

- update nom and quick-xml
- update deps

## [0.1.0-alpha.9](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.8...lox-time-v0.1.0-alpha.9) - 2025-07-18

### Other

- *(lox-time)* refactor module structure

## [0.1.0-alpha.8](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.7...lox-time-v0.1.0-alpha.8) - 2025-07-01

### Other

- fix clippy lints

## [0.1.0-alpha.7](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.6...lox-time-v0.1.0-alpha.7) - 2025-06-19

### Other

- update Cargo.toml dependencies

## [0.1.0-alpha.6](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.5...lox-time-v0.1.0-alpha.6) - 2025-03-04

### Other

- update formatting

## [0.1.0-alpha.5](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.4...lox-time-v0.1.0-alpha.5) - 2025-02-11

### Fixed

- make `Time` and `TimeScale` pickable

## [0.1.0-alpha.4](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.3...lox-time-v0.1.0-alpha.4) - 2025-02-10

### Other

- update Cargo.toml dependencies

## [0.1.0-alpha.3](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.2...lox-time-v0.1.0-alpha.3) - 2025-01-24

### Added

- implement `DynTimeScale`

## [0.1.0-alpha.2](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.1...lox-time-v0.1.0-alpha.2) - 2024-12-18

### Other

- implement dynamic origin and frame types
- fix clippy lints

## [0.1.0-alpha.1](https://github.com/lox-space/lox/compare/lox-time-v0.1.0-alpha.0...lox-time-v0.1.0-alpha.1) - 2024-11-12

### Other

- fix clippy lints
- update pyo3 and fix deprecations

## [0.1.0-alpha.0](https://github.com/lox-space/lox/releases/tag/lox-time-v0.1.0-alpha.0) - 2024-07-19

### Other
- Rename lox-utils to lox-math because the former is taken ([#146](https://github.com/lox-space/lox/pull/146))
- Add crate descriptions ([#145](https://github.com/lox-space/lox/pull/145))
- Align versions ([#143](https://github.com/lox-space/lox/pull/143))
- Add day of year accessor ([#137](https://github.com/lox-space/lox/pull/137))
- Add `Time` constructor for two-part Julian Dates ([#132](https://github.com/lox-space/lox/pull/132))
- Validate elevation and visibility analysis
- Add `from_seconds` constructor to Python
- Expose time component to Python
- Fix rebase
- Impl event and window detection from Python
- Implement `TimeDelta` ranges
- Fix transformations
- Add trajectory transformation
- Rename
- Fix some copypasta and AI bugs
- Re-implement propagation and Keplerian elements
- Prototype trajectory
- Generate body-fixed frame transformations
- Implement no-ops; remove blanket impl transforms
- Implement body-fixed transformation
- Update documentation for top-level lox-time modules ([#110](https://github.com/lox-space/lox/pull/110))
- Implement new Python API for `lox-time` and add `TryToScale` trait ([#103](https://github.com/lox-space/lox/pull/103))
- Refactor time scale transformations ([#102](https://github.com/lox-space/lox/pull/102))
- Implement `DeltaUt1Tai` provider ([#101](https://github.com/lox-space/lox/pull/101))
- Split up `lox-eop` ([#100](https://github.com/lox-space/lox/pull/100))
- Implement `LeapSecondsProvider` trait with builtin and LSK impls ([#99](https://github.com/lox-space/lox/pull/99))
- Refactor `lox-time` Rust and Python API - Part I ([#94](https://github.com/lox-space/lox/pull/94))
- Calculate delta UT1-TAI from EarthOrientationParams ([#93](https://github.com/lox-space/lox/pull/93))
- Clean up todos ([#88](https://github.com/lox-space/lox/pull/88))
- Align casing of types with Rust API guidelines ([#86](https://github.com/lox-space/lox/pull/86))
- Hoist shared constants and type aliases ([#84](https://github.com/lox-space/lox/pull/84))
- Implement TAI <-> UTC conversion ([#81](https://github.com/lox-space/lox/pull/81))
- Fix TimeDelta.from_decimal_seconds
- Implement TT <-> TDB transformations ([#73](https://github.com/lox-space/lox/pull/73))
- Replace lox_time::continuous with smaller top-level modules ([#72](https://github.com/lox-space/lox/pull/72))
- Implement two-way TCB <-> TDB conversion ([#71](https://github.com/lox-space/lox/pull/71))
- Implement two-way TT-TCG transformation ([#70](https://github.com/lox-space/lox/pull/70))
- Include InvalidTimeDelta detail in error message ([#69](https://github.com/lox-space/lox/pull/69))
- Subsecond-based time implementation ([#67](https://github.com/lox-space/lox/pull/67))
- Core No More ([#68](https://github.com/lox-space/lox/pull/68))
- Factor lox-time into new crate ([#65](https://github.com/lox-space/lox/pull/65))
