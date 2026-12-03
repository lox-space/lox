# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-alpha.18](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.17...lox-core-v0.1.0-alpha.18) - 2026-12-03

### Added

- *(lox-core)* convert between TimeDelta and hifitime durations

### Other

- *(lox-core)* [**breaking**] rename DecibelWatts to PowerLevel

## [0.1.0-alpha.17](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.16...lox-core-v0.1.0-alpha.17) - 2026-11-24

### Added

- *(lox-core)* [**breaking**] remove the chrono integration
- *(lox-core)* convert between TimeDelta and jiff and time durations
- *(lox-core)* convert between TimeDelta and core::time::Duration
- *(lox-core)* add fallible TimeDelta quotients of data volume, distance and angle
- *(lox-core)* add an SI constant to the unit enums
- *(lox-core)* add TimeDeltaUnit
- *(lox-core)* [**breaking**] add typed physical constants
- *(lox-core)* [**breaking**] add SpecificEnergy and SpecificAngularMomentum
- *(lox-core)* add operators relating unit dimensions
- *(lox-core)* add DataRate and DataVolume
- *(lox-core)* [**breaking**] add DecibelWatts for absolute power levels
- *(lox-core)* [**breaking**] add runtime unit enums, unit parsing, and SI display
- *(lox-core)* [**breaking**] require physical Cartesian states for conversions to orbital elements
- *(lox-core)* [**breaking**] add oriented bracket entry points to the bracketed root finders
- *(lox-core)* [**breaking**] accept an initial guess in the bracketed root finders
- *(lox-core)* add a safeguarded Halley root finder
- *(lox-core)* [**breaking**] rework equinoctial elements and their conversion graph
- *(lox-core)* [**breaking**] limit trajectory extrapolation and sample interval ends
- *(lox-core)* add remaining float funcs
- *(lox-approx)* compare periodic element angles modulo 2π
- *(lox-core)* [**breaking**] validate every Keplerian element set
- *(lox-core)* [**breaking**] return Option from Keplerian::semi_major_axis
- *(lox-core)* [**breaking**] store the semi-parameter in Keplerian
- *(lox-core)* add as_angle to element angle types

### Fixed

- *(lox-core)* panic on overflow in TimeDelta constructors and negation
- *(lox-core)* handle short slices in Diff::diff
- *(lox-core)* pivot in the tridiagonal solver
- *(lox-core)* return NaN from Series::interpolate for NaN and document the spline
- *(lox-core)* [**breaking**] make the anomaly conversions robust for open orbits
- *(lox-core,lox-time)* [**breaking**] convert TimeDelta to chrono::TimeDelta as a duration
- *(lox-core)* keep the safeguarded root finders exact at the limits of the float range
- *(lox-core)* [**breaking**] report an invalid eccentricity vector separately from a failed Kepler solve
- *(lox-core)* reject Cartesian states whose position magnitude overflows
- *(lox-core)* report every Kepler solver failure as an error
- *(lox-core)* avoid overflow in the safeguarded root finders
- *(lox-core)* reject Cartesian states whose angular momentum overflows
- *(lox-core)* [**breaking**] report Kepler's equation failures instead of panicking
- *(lox-core)* share the safeguarded iteration of the bracketed root finders
- *(lox-core)* raise the iteration cap of the Kepler solver
- *(lox-core)* [**breaking**] validate every equinoctial conversion
- *(lox-core)* [**breaking**] validate Series and CartesianTrajectory on construction and deserialization
- *(lox-core)* handle empty and 1x1 tridiagonal matrices
- *(lox-core)* [**breaking**] validate trajectory states and drop panicking FromIterator impls
- *(lox-approx)* make periodic comparisons robust to overflow and rounding
- *(lox-orbits)* keep the epoch inside traced trajectories
- *(lox-core)* normalise node and periapsis angles in KeplerianBuilder
- *(lox-core)* correct Halley step and initial guess in Kepler solver
- *(lox-core)* [**breaking**] reject NaN and infinity in element and geodetic validators

### Other

- remove redundant homepage metadata
- Split `LinkWindow` into parts, one for each rate
- *(lox-core)* [**breaking**] flatten the lox_core::time module
- *(lox-core,lox-time)* [**breaking**] move calendar, Julian date and civil time types to lox-time
- *(lox-core)* [**breaking**] trim TimeDelta constructors and decouple Julian dates
- *(lox-core)* [**breaking**] remove TimeDeltaBuilder
- *(lox-core)* add an i64 fast path for f64 seconds in TimeDelta
- *(lox-core)* clean-up imports and constants
- *(lox-core)* improve data unit test coverage
- *(lox-core)* [**breaking**] move the literal traits into units::literals
- *(lox-core)* [**breaking**] merge the numeric constant modules into time::constants
- *(lox-bodies)* [**breaking**] move the Earth rotation rate to lox-bodies
- *(lox-core)* share the comparison methods of DecibelWatts and unit types
- *(lox-core)* [**breaking**] give GravitationalParameter the named-unit API
- *(lox-core)* [**breaking**] limit sexagesimal Display to precision and sign
- *(lox-core)* [**breaking**] rework angle wrapping and sexagesimal angles
- *(lox-core)* [**breaking**] give all unit types a uniform named-unit API
- *(lox-core)* [**breaking**] move the comms module to lox-comms
- document the physical-state requirement of the Cartesian conversions
- *(lox-core)* state the Kepler solver's failure assumption and tidy the conversions
- *(lox-core)* check every generated case in the modified equinoctial validity proptest
- *(lox-core)* construct EquinoctialError::KeplerEquation explicitly
- *(lox-core)* skip revalidating modified equinoctial elements derived from equinoctial elements
- *(lox-core)* test the production mean to true longitude conversion
- *(lox-core)* restore the initial guess for highly eccentric orbits in the Kepler solver
- *(lox-core)* skip the bracket end evaluations in the Kepler solver
- *(lox-core)* solve Kepler's equation with the bracketed Halley root finder
- *(lox-core)* add property tests for the Kepler equation solvers
- *(lox-core)* [**breaking**] merge the elliptic Kepler solvers
- *(lox-core)* cover default extrapolation limit when deserializing
- *(lox-core)* describe UNIX_EPOCH and Date::to_delta as durations since J2000
- *(lox-core)* [**breaking**] align BrentMinimizer and Tridiagonal APIs with the root finders
- *(lox-core)* [**breaking**] make series Interpolation enum private
- *(lox-core)* [**breaking**] make CartesianTrajectory internals private and times relative
- *(lox-core)* merge the duplicate anomaly test modules
- explain the mean motion discontinuity at the parabolic threshold
- *(lox-space)* [**breaking**] rename seconds accessors
- remove unnecessary Seconds type
- Implemented `Sum` trait for `TimeDelta`
- *(lox-core)* [**breaking**] keep revolution in anomaly conversions
- *(lox-core)* [**breaking**] replace generic Anomaly<K> with plain anomaly newtypes
- *(core)* [**breaking**] remove primitive From impls for TimeDelta

## [0.1.0-alpha.16](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.15...lox-core-v0.1.0-alpha.16) - 2026-10-14

### Added

- *(lox-math)* add Horner-based poly_array
- *(lox-math)* add mul_add_relaxed with unfused fallback

### Fixed

- *(lox-core)* import alloc items in no_std serde helper

### Other

- *(lox-core)* [**breaking**] remove types module
- *(lox-core)* remove obsolete glam module
- *(lox-core)* remove obsolete aliases
- *(lox-core)* remove unused type
- use custom poly_array impl

## [0.1.0-alpha.15](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.14...lox-core-v0.1.0-alpha.15) - 2026-08-25

### Added

- *(lox-core)* add bracketed root finding with derivatives and cancellation
- *(lox-core)* add tolerance and iteration builders to root finders
- *(lox-approx)* add lox-approx crate
- *(lox-core)* add itemized PropagationLosses to the comms module
- *(lox-core)* add FrequencyRange, FrequencyBand parsing, and Power/Temperature unit traits

### Fixed

- *(lox-core)* harden root-finder convergence errors
- *(lox-core)* harden Brent and remove unused Secant root-finder
- *(lox-core)* harden Brent and remove unused Secant root-finder

### Other

- *(lox-core)* extract callback and zero-crossing modules from roots
- *(lox-core)* split NonFinite into callback and diverged-step errors
- *(lox-core)* split NonFinite into callback and diverged-step errors
- *(lox-core)* introduce type-erased LoxError and make plain closures the Callback default
- *(lox-core)* improve roots test coverage
- *(lox-core/lox-orbits)* move ZeroCrossing into roots and reuse bracket endpoint values
- *(lox-core/lox-time)* remove TimeDelta sentinels
- *(lox-core)* [**breaking**] move FrequencyBand and FrequencyRange to new comms module

## [0.1.0-alpha.14](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.13...lox-core-v0.1.0-alpha.14) - 2026-05-26

### Other

- *(lox-core)* fix broken intra-doc links

## [0.1.0-alpha.13](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.12...lox-core-v0.1.0-alpha.13) - 2026-05-18

### Added

- *(lox-core)* [**breaking**] port ERFA spherical and geodetic helpers
- *(lox-core)* [**breaking**] port ERFA angle and day-fraction helpers
- *(lox-time)* add no_std compat
- *(lox-bodies)* add no_std compat
- *(lox-core)* make lox-core no_std compatible

### Other

- *(lox-core)* remove num-traits dependency
- *(lox-core)* add no_std tests and clippy
- *(lox-core)* use num_traits::Float for trig math
- swap std to core
- *(lox-core)* use core::error::Error
- *(lox-core)* replace datetime regex with nom parser

## [0.1.0-alpha.12](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.11...lox-core-v0.1.0-alpha.12) - 2026-05-16

### Added

- *(lox-odm)* add OMM type
- *(lox-core)* add new units for S/C modelling

### Other

- document trajectory constructor panics
- *(lox-odm)* add fuzzer and improve test cov
- move `MeanElements` to `lox-core`

## [0.1.0-alpha.11](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.10...lox-core-v0.1.0-alpha.11) - 2026-04-26

### Fixed

- add missing serde derives

## [0.1.0-alpha.10](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.9...lox-core-v0.1.0-alpha.10) - 2026-04-20

### Added

- *(core)* add modified equinoctial elements

## [0.1.0-alpha.9](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.8...lox-core-v0.1.0-alpha.9) - 2026-04-03

### Added

- *(lox-itur)* port `itur` to Rust

## [0.1.0-alpha.8](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.7...lox-core-v0.1.0-alpha.8) - 2026-03-31

### Added

- *(lox-comms)* add better receiver model and PFD calc

## [0.1.0-alpha.7](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.6...lox-core-v0.1.0-alpha.7) - 2026-03-26

### Added

- *(lox-core)* add equinoctial type I elements
- *(lox-core)* implement Hermite interpolation for trajectories
- *(lox-time)* add time series

### Other

- re-export glam types from lox-core
- fix all cargo-shear lints

## [0.1.0-alpha.6](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.5...lox-core-v0.1.0-alpha.6) - 2026-03-05

### Other

- add crate-level READMEs
- *(lox-core/lox-math/lox-units)* add doc comments
- clean up metadata

## [0.1.0-alpha.5](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.4...lox-core-v0.1.0-alpha.5) - 2026-03-05

### Added

- *(lox-orbits/lox-analysis)* add constellation design tools

## [0.1.0-alpha.4](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.3...lox-core-v0.1.0-alpha.4) - 2026-03-02

### Added

- *(lox-core)* add time units

### Other

- *(lox-core/lox-time)* deduplicate time range APIs

## [0.1.0-alpha.3](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.2...lox-core-v0.1.0-alpha.3) - 2026-02-27

### Added

- *(lox-space)* make Python wrapper unitful

### Other

- *(lox-space)* more tests
- *(lox-core)* improve interpolation performance
- *(lox-orbits)* refactor event detection

## [0.1.0-alpha.2](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.1...lox-core-v0.1.0-alpha.2) - 2026-02-25

### Added

- *(lox-core)* add `Decibel` unit type and `Kelvin` alias

### Other

- *(lox-orbits)* address review comments
- *(lox-orbits/lox-core)* move LLA <-> Cartesian logic to lox-core

## [0.1.0-alpha.1](https://github.com/lox-space/lox/compare/lox-core-v0.1.0-alpha.0...lox-core-v0.1.0-alpha.1) - 2026-02-22

### Added

- add optional serde feature
- *(lox-core)* implement chrono interop
- *(lox-time)* implement chrono interop
- *(lox-orbits)* implement basic J2 numerical propagator
- *(lox-time)* use compensated sum for two-float deltas
- *(lox-orbits)* re-design trajectories
- add SSO builder and Earth ephemeris

### Fixed

- *(lox-orbits)* fix unit mismatches
- *(lox-time)* improve precision of TCB and TCG conversions

### Other

- set q0 as remainder (from Helge)
- rewrite from closures to a Callback trait, should_panic for roots tests
- assert err directly, no need to match it first
- Combine all root errors to common error domain, bubble up errors everywhere.
- *(lox-core)* simplify Series type
- *(lox-frames)* rewrite frame transforms
- *(lox-time)* make LSP trait easier to implement
- refactor orbit tracing

## [0.1.0-alpha.0](https://github.com/lox-space/lox/releases/tag/lox-core-v0.1.0-alpha.0) - 2025-10-29

### Fixed

- fix doctests

### Other

- move time primitives to lox-core
- move math code to lox-core
- move lox-units code to lox-core
