# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-alpha.18](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.17...lox-analysis-v0.1.0-alpha.18) - 2026-12-03

### Other

- *(lox-comms)* [**breaking**] type absolute power levels as PowerLevel
- *(lox-analysis)* [**breaking**] type the power, line-of-sight and imaging geometry as units

## [0.1.0-alpha.17](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.16...lox-analysis-v0.1.0-alpha.17) - 2026-11-24

### Added

- *(lox-analysis)* apply elevation-dependent propagation losses per ground station
- *(lox-core)* [**breaking**] add typed physical constants
- *(lox-core)* [**breaking**] limit trajectory extrapolation and sample interval ends

### Fixed

- *(lox-analysis)* refuse a site profile on a link without an elevation
- *(lox-analysis)* assert that a spacecraft is centred on the station's body
- *(lox-analysis)* keep the elevation finite straight overhead
- *(lox-analysis)* [**breaking**] return errors instead of panicking when building passes
- *(lox-space)* clean up feature gates

### Other

- remove redundant homepage metadata
- *(lox-analysis)* drop the unused chrono feature of lox-time
- *(lox-analysis)* share the per-station loop of site propagation
- *(lox-analysis)* always resolve the elevation of a ground-space link
- *(lox-analysis)* cache the ground station geometry of a link
- *(lox-analysis)* filter the plan's losses once per profiled link
- cover site-propagation error paths and SitePropagation equality
- *(lox-comms)* type the atmospheric losses of an elevation profile
- tidy site-propagation review findings and add SPDX attribution
- Added max propagation delay to `LinkWindowPart`
- Split `LinkWindow` into parts, one for each rate
- *(lox-time)* [**breaking**] re-export TimeDelta at the crate root
- *(lox-time)* [**breaking**] remove the ToDelta trait
- *(lox-orbits,lox-analysis)* drop module docs duplicated on mod declarations
- *(lox-space)* [**breaking**] make dimensioned Python scalars unitful
- *(lox-core)* [**breaking**] move the literal traits into units::literals
- *(lox-core)* [**breaking**] rework angle wrapping and sexagesimal angles
- *(lox-core)* [**breaking**] give all unit types a uniform named-unit API
- *(lox-core)* [**breaking**] move the comms module to lox-comms
- *(lox-orbits)* [**breaking**] take KeplerianOrbit in J2/J4 propagator constructors
- *(lox-analysis)* convert trajectory once per pair in to_passes
- remove unnecessary Seconds type
- repair changelogs broken by SPDX headers

## [0.1.0-alpha.16](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.15...lox-analysis-v0.1.0-alpha.16) - 2026-10-14

### Added

- *(lox-analysis)* implement eager LinkBudgetAnalysis

### Other

- *(lox-analysis)* [**breaking**] normalise HorizonMask azimuths to make it domain-independent
- *(lox-analysis)* [**breaking**] split ElevationMask into HorizonMask and a min-elevation floor
- *(lox-analysis)* clean up empty where clauses

### Changed

- [**breaking**] split the conflated `ElevationMask` into two concepts: `HorizonMask`, the measured azimuth→elevation skyline profile (the former `Variable` variant; the `Fixed` variant is gone, `min_elevation(azimuth)` is now `elevation_at(azimuth)`, and `ElevationMaskError` is now `HorizonMaskError`), and an operational `min_elevation` floor on `GroundStation`. `GroundStation::new` no longer takes a mask — use the `with_min_elevation`/`with_horizon_mask` builders (`None` means unconstrained and flat 0° horizon respectively, reproducing the old `Fixed(0°)` default). Visibility detection and pass computation test elevation against `GroundStation::threshold_at(azimuth)`, the maximum of horizon and floor; `Pass::from_interval` and `VisibilityResults::to_passes` take the `GroundStation` instead of a location/mask pair. The serde format changes: `GroundStation` serializes optional `min_elevation`/`horizon_mask` fields instead of `mask`, and `HorizonMask` serializes as a bare interpolation series without the `Fixed`/`Variable` tag.

## [0.1.0-alpha.15](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.14...lox-analysis-v0.1.0-alpha.15) - 2026-08-25

### Added

- *(lox-space)* add pyodide-compatible wheel
- *(lox-approx)* add lox-approx crate

### Fixed

- revert prose renames in IERS docs, drop Python reference from Scenario docs

### Other

- *(lox-orbits)* [**breaking**] key ground locations on body-fixed frames
- *(lox-analysis)* compare uniform and adaptive visibility scans
- *(lox-analysis)* replace eager event detection with a lazy scan
- *(lox-analysis)* make the Scenario interval runtime-scaled
- *(lox-analysis)* drop the time-scale parameter from events and detection
- drop the time-scale type parameter from the orbit and analysis layers
- document the runtime/static type split, add prelude enums and changelog entries
- default Time/Orbit/Trajectory type params to the runtime enums, drop Dyn aliases
- rename DynOrigin/DynFrame/DynTimeScale to Origin/Frame/TimeScale
- rename Origin trait to CoordinateOrigin, TimeScale trait to ContinuousTimeScale
- *(lox-frames)* simplify composed rotations via ICRF
- *(lox-core)* extract callback and zero-crossing modules from roots
- *(lox-analysis)* gate import properly
- *(lox-core)* introduce type-erased LoxError and make plain closures the Callback default
- *(lox-orbits/lox-analysis)* move events to lox-analysis
- *(lox-orbits)* clean up trajectory API
- dependency cleanup
- *(deps)* bump geo to 0.33 and geojson to 1.0
- *(lox-core)* [**breaking**] move FrequencyBand and FrequencyRange to new comms module
- *(lox-analysis)* [**breaking**] attach named comms terminals to assets
### Changed

- [**breaking**] `Scenario` is now runtime-scaled: `Scenario::new`, `with_interval` and `interval` take/return `Time`/`TimeInterval` instead of their TAI-pinned forms. The analysis layer no longer references `Tai` at all.

### Changed

- [**breaking**] drop the time-scale type parameter from event detection: `Event`, `DetectFn`, `EventDetector`, `IntervalDetector` and `IntervalDetectorExt` now work in runtime-scaled `Time`, matching the events2 rewrite. Detection outputs (`TimeSeries`, `TimeInterval`, `AccessWindow`) follow.

### Changed

- [**breaking**] `Pass` is no longer parametrised on the time scale. The analysis layer keeps its internal TAI axis; `events` stays generic over the scale because it is a general-purpose root-finding utility.

### Changed

- [**breaking**] `Scenario` and `Pass` now default their origin, frame and time scale parameters to the runtime enums; the `DynScenario` and `DynPass` aliases are removed

## [0.1.0-alpha.14](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.13...lox-analysis-v0.1.0-alpha.14) - 2026-06-08

### Added

- *(lox-analysis)* make ephemeris optional via NoEphemeris type-state

### Other

- *(lox-analysis)* split inter-sat LOS detect fn

## [0.1.0-alpha.13](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.12...lox-analysis-v0.1.0-alpha.13) - 2026-05-26

### Added

- *(lox-analysis)* wire pass_direction_of into AccessAnalysis::compute
- *(lox-analysis)* add AccessError::PassDirection variant
- *(lox-analysis)* add pass_direction_of classifier
- *(lox-analysis)* add PassDirection and AccessWindow types
- *(lox-analysis)* add SarAccessAnalysis and Sentinel-1 test
- *(lox-analysis)* implement AccessPayload for SarPayload
- *(lox-analysis)* add SarPayload
- *(lox-analysis)* add AccessPayload and PayloadAccessor traits

### Other

- *(lox-analysis)* clarify PassDirection contract; fix stale 6h test message
- *(lox-analysis)* assert PassDirection; pin both-directions over Europe
- *(lox-analysis)* [**breaking**] AccessResults stores AccessWindow
- *(lox-analysis)* extract sub_sat_sample helper
- address review comments
- cleanups
- *(lox-analysis)* [**breaking**] rename imaging_payload to optical_payload
- *(lox-analysis)* [**breaking**] replace ImagingAnalysis with generic analysis
- *(lox-analysis)* [**breaking**] port ImagingPayload to OpticalPayload, impl AccessPayload
- *(lox-analysis)* split imaging module into submodules
- *(lox-analysis)* [**breaking**] rename "coverage" feature to "imaging"

## [0.1.0-alpha.12](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.11...lox-analysis-v0.1.0-alpha.12) - 2026-05-18

### Added

- *(lox-core)* [**breaking**] port ERFA spherical and geodetic helpers
- *(lox-math/lox-units)* add no_std compat

### Other

- *(lox-core)* add no_std tests and clippy
- *(lox-core)* replace datetime regex with nom parser

## [0.1.0-alpha.11](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.10...lox-analysis-v0.1.0-alpha.11) - 2026-05-16

### Other

- updated the following local packages: lox-core, lox-time, lox-orbits, lox-test-utils, lox-bodies, lox-comms, lox-ephem, lox-frames, lox-math

## [0.1.0-alpha.10](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.9...lox-analysis-v0.1.0-alpha.10) - 2026-05-12

### Fixed

- *(lox-analysis)* densify sparse polygons

## [0.1.0-alpha.9](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.8...lox-analysis-v0.1.0-alpha.9) - 2026-05-11

### Fixed

- *(lox-time)* error when comparing mismatched time scales

## [0.1.0-alpha.8](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.7...lox-analysis-v0.1.0-alpha.8) - 2026-04-26

### Fixed

- add missing serde derives

## [0.1.0-alpha.7](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.6...lox-analysis-v0.1.0-alpha.7) - 2026-04-20

### Other

- updated the following local packages: lox-core, lox-bodies, lox-comms, lox-time, lox-ephem, lox-frames, lox-math, lox-orbits

## [0.1.0-alpha.6](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.5...lox-analysis-v0.1.0-alpha.6) - 2026-04-03

### Other

- updated the following local packages: lox-core, lox-comms, lox-bodies, lox-time, lox-ephem, lox-frames, lox-math, lox-orbits

## [0.1.0-alpha.5](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.4...lox-analysis-v0.1.0-alpha.5) - 2026-03-31

### Other

- updated the following local packages: lox-core, lox-comms, lox-bodies, lox-time, lox-ephem, lox-frames, lox-math, lox-orbits

## [0.1.0-alpha.4](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.3...lox-analysis-v0.1.0-alpha.4) - 2026-03-26

### Added

- *(lox-orbits)* add Kozai J2/J4 propagators
- *(lox-orbits)* add Brouwer-Lyddane J2 propagator
- *(lox-analysis)* implement AOI-based coverage detection
- *(lox-analysis)* add G/S<->S/C filter to vis analysis
- *(lox-analysis)* accept a closure as inter-satellite filter
- *(lox-analysis)* adds an optional satellite pair filter to visibility analysis
- *(lox-analysis)* add basic environmental analysis for power budget
- *(lox-analysis)* add accessors for network/constellation ids

### Fixed

- *(lox-analysis)* always check for occultation by central body

### Other

- re-export glam types from lox-core
- *(lox-analysis)* use `TimeSeries` for `Pass`
- fix all cargo-shear lints

## [0.1.0-alpha.3](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.2...lox-analysis-v0.1.0-alpha.3) - 2026-03-05

### Other

- add crate-level READMEs
- *(lox-analysis/lox-earth/lox-ephem)* add doc comments
- clean up metadata

## [0.1.0-alpha.2](https://github.com/lox-space/lox/compare/lox-analysis-v0.1.0-alpha.1...lox-analysis-v0.1.0-alpha.2) - 2026-03-05

### Added

- *(lox-orbits/lox-analysis)* add constellation design tools

## [0.1.0-alpha.1](https://github.com/lox-space/lox/releases/tag/lox-analysis-v0.1.0-alpha.1) - 2026-03-04

### Added

- *(lox-analysis)* add `lox-analysis` crate

### Other

- *(lox-analysis)* add more tests
- *(lox-analysis)* add body-fixed frame to G/S
- *(lox-analysis)* monomorphize scenarios and analyses
- *(lox-analysis)* use scenario-based analyses
