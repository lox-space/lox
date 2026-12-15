# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-alpha.53](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.52...lox-space-v0.1.0-alpha.53) - 2026-12-15

### Added

- *(lox-space)* expose UTC.now and Time.now in Python
- *(lox-time)* add js feature for now() on wasm32-unknown-unknown
- *(lox-space)* add hifitime feature

### Other

- Re-export `odm` from `orbits`
- *(lox-comms)* [**breaking**] type absolute power levels as PowerLevel
- *(lox-core)* [**breaking**] rename DecibelWatts to PowerLevel
- *(lox-itur)* [**breaking**] type the remaining inputs as units and name the untyped ones
- *(lox-analysis)* [**breaking**] type the power, line-of-sight and imaging geometry as units
- *(lox-orbits)* [**breaking**] take NumericalPropagator step bounds as TimeDelta

## [0.1.0-alpha.52](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.51...lox-space-v0.1.0-alpha.52) - 2026-11-24

### Added

- *(lox-space)* add jiff and time-rs features
- *(lox-analysis)* apply elevation-dependent propagation losses per ground station
- *(lox-core)* add fallible TimeDelta quotients of data volume, distance and angle
- *(lox-space)* add unary plus, abs and division to Python TimeDelta
- *(lox-space)* [**breaking**] replace Python unit constants with unit objects
- *(lox-core)* [**breaking**] add typed physical constants
- *(lox-core)* [**breaking**] add SpecificEnergy and SpecificAngularMomentum
- *(lox-core)* [**breaking**] add DecibelWatts for absolute power levels
- *(lox-core)* [**breaking**] add runtime unit enums, unit parsing, and SI display
- *(lox-space)* expose Cartesian.is_physical in Python
- *(lox-orbits)* [**breaking**] add equinoctial orbit types and Python bindings
- *(lox-core)* [**breaking**] rework equinoctial elements and their conversion graph
- *(lox-core)* [**breaking**] limit trajectory extrapolation and sample interval ends
- *(lox-space)* accept semi_parameter in the Keplerian constructor
- *(lox-core)* [**breaking**] validate every Keplerian element set
- *(lox-core)* [**breaking**] return Option from Keplerian::semi_major_axis
- *(lox-space)* expose Keplerian derived quantities
- *(lox-core)* [**breaking**] store the semi-parameter in Keplerian
- *(lox-core)* add as_angle to element angle types
- *(lox-space)* export UndefinedOriginPropertyError and FrameTransformationError

### Fixed

- *(lox-orbits)* [**breaking**] validate the frame when deserializing element orbits
- *(lox-core)* [**breaking**] report Kepler's equation failures instead of panicking
- *(lox-core)* [**breaking**] validate every equinoctial conversion
- *(lox-orbits)* [**breaking**] reject rotating frames in Cartesian to Keplerian conversions
- *(lox-orbits)* [**breaking**] reject precomputed trajectories that do not cover the interval
- *(lox-time)* merge sub-microsecond last steps in step_by_inclusive
- *(lox-analysis)* [**breaking**] return errors instead of panicking when building passes
- *(lox-orbits)* preserve extrapolation limit in propagate_to and Python conversions
- *(lox-orbits)* [**breaking**] return validation errors from trajectory importers and drop Trajectory::new
- *(lox-core)* [**breaking**] validate trajectory states and drop panicking FromIterator impls
- *(lox-space)* clean up feature gates

### Other

- remove redundant homepage metadata
- *(lox-space)* [**breaking**] convert TLE epochs without lox-time's chrono feature
- *(lox-analysis)* share the per-station loop of site propagation
- list the elevation-profile types on the communications page
- build the site profile on the default elevation grid
- *(lox-itur)* type the default profile elevations as angles
- cover site-propagation error paths and SitePropagation equality
- *(lox-comms)* type the atmospheric losses of an elevation profile
- tidy site-propagation review findings and add SPDX attribution
- *(lox-space)* fix units and formatting in ISS example
- *(lox-space)* add coordinate transformation example
- Split `LinkWindow` into parts, one for each rate
- *(lox-time)* [**breaking**] re-export TimeDelta at the crate root
- *(lox-time)* move module docs into the modules
- *(lox-core)* [**breaking**] flatten the lox_core::time module
- *(lox-time)* [**breaking**] remove the ToDelta trait
- *(lox-core,lox-time)* [**breaking**] move calendar, Julian date and civil time types to lox-time
- *(lox-space)* improve test coverage of Python units
- *(lox-space)* simplify the py_quantity macro
- *(lox-core)* [**breaking**] trim TimeDelta constructors and decouple Julian dates
- *(lox-space)* [**breaking**] make dimensioned Python scalars unitful
- *(lox-core)* [**breaking**] move the literal traits into units::literals
- *(lox-core)* [**breaking**] give GravitationalParameter the named-unit API
- *(lox-core)* [**breaking**] give all unit types a uniform named-unit API
- *(lox-core)* [**breaking**] move the comms module to lox-comms
- lint and format the Python code with ruff
- *(lox-space)* solve the same Kepler equation in both benchmarks
- *(lox-space)* check that every Cartesian conversion rejects unphysical states in Python
- document the physical-state requirement of the Cartesian conversions
- *(lox-space)* benchmark the equinoctial Kepler solve rather than the true longitude
- *(lox-space)* measure both Kepler benchmarks the same way
- *(lox-space)* describe the measured cost of returning the Result in the Kepler benchmark
- *(lox-space)* measure the equinoctial conversion alone in the Kepler benchmark
- *(lox-space)* add equinoctial Kepler equation benchmark
- *(lox-orbits)* [**breaking**] take KeplerianOrbit in J2/J4 propagator constructors
- *(lox-space)* add Kepler equation benchmarks
- explain the mean motion discontinuity at the parabolic threshold
- [**breaking**] rename perigee to periapsis
- *(lox-space)* [**breaking**] rename seconds accessors
- remove unnecessary Seconds type
- *(lox-space)* check the Python stub with mypy.stubtest
- *(lox-space)* add trajectory interpolation benchmarks
- repair changelogs broken by SPDX headers

## [0.1.0-alpha.51](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.50...lox-space-v0.1.0-alpha.51) - 2026-10-14

### Added

- *(lox-analysis)* implement eager LinkBudgetAnalysis

### Other

- *(lox-space)* [**breaking**] remove core, math and units features
- depend on lox-core directly instead of lox-units/lox-math
- *(lox-core)* [**breaking**] remove types module
- *(lox-analysis)* [**breaking**] normalise HorizonMask azimuths to make it domain-independent
- *(lox-analysis)* [**breaking**] split ElevationMask into HorizonMask and a min-elevation floor
- generate README from lox-space crate docs with cargo-rdme
- Run readme as doctests to ensure examples are valid

### Changed

- [**breaking**] `ElevationMask` is now `HorizonMask` in the Python API and only models the measured azimuth→elevation skyline profile: the `fixed`/`variable` constructors and `fixed_elevation` are gone, and `min_elevation(azimuth)` is now `elevation_at(azimuth)`. `GroundStation` takes optional `min_elevation` and `horizon_mask` keyword arguments instead of a mask, exposes them via `min_elevation()`/`horizon_mask()`, and resolves the effective constraint via `threshold_at(azimuth)` (the maximum of horizon and floor; omitting both reproduces the old fixed 0° mask).

## [0.1.0-alpha.50](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.49...lox-space-v0.1.0-alpha.50) - 2026-08-25

### Added

- *(lox-space)* add pyodide-compatible wheel
- *(lox-approx)* add lox-approx crate
- *(lox-comms)* line-item budget report and C/N combining (Track F.1/F.2)
- *(lox-comms)* integrate ACM into the pipeline via LinkBudget::modulate_best
- *(lox-space)* [**breaking**] rebind Python channel API to waveform/modcod split
- *(lox-space)* [**breaking**] expose rain-degraded G/T via link_type in Python API
- *(lox-comms)* direction-aware link-budget pointing via Pointing enum
- *(lox-comms)* replace pfd_mask with piecewise-linear PfdMask
- *(lox-comms)* add phi angle to antenna gain trait

### Fixed

- read stub as UTF-8 in stub-coverage test for Windows
- validate bandwidth in budget views, restore stub coverage
- bandwidth-mismatch guard in evaluate, stale docs, broken pyi stub

### Other

- *(lox-orbits)* [**breaking**] key ground locations on body-fixed frames
- *(lox-analysis)* make the Scenario interval runtime-scaled
- *(lox-analysis)* drop the time-scale parameter from events and detection
- drop the time-scale type parameter from the orbit and analysis layers
- *(lox-frames)* move the iau module to rotations::to_iau
- document the runtime/static type split, add prelude enums and changelog entries
- default Time/Orbit/Trajectory type params to the runtime enums, drop Dyn aliases
- privatize the dynamic modules as origin/frame, re-export at crate root
- rename DynOrigin/DynFrame/DynTimeScale to Origin/Frame/TimeScale
- rename Origin trait to CoordinateOrigin, TimeScale trait to ContinuousTimeScale
- *(lox-frames)* fuse TEME<->ICRF, evaluate nutation once
- *(lox-space)* benchmark cleanup
- *(lox-frames)* simplify composed rotations via ICRF
- *(lox-space)* add frames benchmarks
- *(lox-frames)* tighten tolerances
- *(lox-space)* benchmark cleanup
- *(lox-core)* extract callback and zero-crossing modules from roots
- *(lox-core)* introduce type-erased LoxError and make plain closures the Callback default
- *(lox-orbits/lox-analysis)* move events to lox-analysis
- *(lox-orbits)* clean up trajectory API
- *(lox-orbits)* remove direct trajectory event API
- dependency cleanup
- *(lox-core/lox-time)* remove TimeDelta sentinels
- *(lox-comms)* flatten noise_power to Result via AbsolutePowerUnavailable
- *(lox-comms)* [**breaking**] rework the link budget into a discoverable pipeline
- close coverage gaps in modcod, channel, and Python bindings
- *(lox-space)* [**breaking**] expose PropagationLosses in Python API and ITU provider
- *(lox-core)* [**breaking**] move FrequencyBand and FrequencyRange to new comms module
- *(lox-comms)* [**breaking**] introduce LinkParameters for LinkStats::for_link
- *(lox-space)* [**breaking**] rebind comms Python API to link terminals
- *(lox-comms)* use Angle::ZERO everywhere
- *(lox-comms)* use antenna frame for patterned antenna
- *(lox-comms)* remove beamwidth from AntennaGain trait

### Changed

- [**breaking**] `Scenario(start, end, ...)` no longer normalizes its bounds to TAI; the supplied time scale is preserved

### Changed

- add `TimeScale`, `Origin` and `Frame` to the prelude

## [0.1.0-alpha.49](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.48...lox-space-v0.1.0-alpha.49) - 2026-06-08

### Added

- *(lox-space)* proper pickle for lumped CommunicationSystem; close test gaps
- *(lox-space)* rename comms wrappers; add Eirp/Gt; ModulatedLinkStats
- *(lox-comms)* add Channel::apply for modulation-aware link stats
- *(lox-comms)* add Eirp/Gt lumped variants and Option<Antenna> on CommunicationSystem
- *(python)* make VisibilityAnalysis.compute ephemeris optional
- *(lox-analysis)* make ephemeris optional via NoEphemeris type-state

### Fixed

- *(lox-comms)* return Result from with_interference; pickle lumped TX/RX
- *(lox-comms)* wire up FrequencyMismatch error; tighten Python stub union

### Other

- *(lox-space)* close Python binding coverage gaps
- *(lox-space)* document lumped Eirp/Gt tier and ModulatedLinkStats split
- *(lox-space)* update comms tests for renames and ModulatedLinkStats
- *(lox-comms)* split LinkStats; introduce ModulatedLinkStats
- *(lox-comms)* mark AntennaPattern/Modulation/LinkDirection non_exhaustive
- *(lox-comms)* lift Transmitter into enum over AmplifierTransmitter
- *(lox-comms)* rename Receiver Simple/Complex to NoiseTemperature/Cascade
- *(lox-comms)* rename Antenna Simple/Complex to Constant/Patterned
- *(lox-analysis)* add comprehensive benchmarks
- *(lox-space)* add sentinel_visibility example
- *(python)* cover optional ephemeris in VisibilityAnalysis
- *(lox-space)* migrate visibility benches to new API

## [0.1.0-alpha.48](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.47...lox-space-v0.1.0-alpha.48) - 2026-05-26

### Added

- *(lox-space)* expose ItuProvider; grid-using itur fns become methods
- *(lox-space)* hashable PassDirection/LookSide; richer AccessWindow repr
- *(lox-space)* add PyPassDirection + PyAccessWindow
- *(lox-space)* [**breaking**] rename optical Python types, add SAR Python bindings

### Fixed

- *(lox-space)* opt PyAccessWindow into FromPyObject (pyo3 0.28 deprecation)

### Other

- *(lox-space)* enable missing_docs and document crate and Python bindings
- *(lox-space)* update Python itur docs for provider pattern
- *(lox-space)* Python tests + stubs route through ItuProvider
- *(lox-space)* document pass direction; update examples to windows() API
- *(lox-space)* AccessWindow serde round-trip
- *(lox-space)* adapt Python tests to AccessWindow API
- address review comments
- *(lox-space)* add dual payload serde test
- *(lox-space)* better Python test coverage
- cleanups
- *(lox-space)* update imaging docs
- *(lox-space)* upsert imaging tests
- *(lox-analysis)* [**breaking**] rename "coverage" feature to "imaging"

## [0.1.0-alpha.47](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.46...lox-space-v0.1.0-alpha.47) - 2026-05-18

### Added

- *(lox-core)* [**breaking**] port ERFA spherical and geodetic helpers
- *(lox-math/lox-units)* add no_std compat

### Other

- *(lox-core)* add no_std tests and clippy

## [0.1.0-alpha.46](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.45...lox-space-v0.1.0-alpha.46) - 2026-05-16

### Added

- *(lox-odm)* integrate with other crates

### Other

- *(lox-orbits)* fix try_new bug and consolidate trajectory error

## [0.1.0-alpha.45](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.44...lox-space-v0.1.0-alpha.45) - 2026-05-12

### Fixed

- *(lox-analysis)* densify sparse polygons

## [0.1.0-alpha.44](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.43...lox-space-v0.1.0-alpha.44) - 2026-05-11

### Fixed

- *(lox-time)* error when comparing mismatched time scales
- fix ZST serialization

## [0.1.0-alpha.43](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.42...lox-space-v0.1.0-alpha.43) - 2026-04-26

### Added

- *(python)* add Python wrapper for Modified Equinoctial Elements

## [0.1.0-alpha.42](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.41...lox-space-v0.1.0-alpha.42) - 2026-04-20

### Other

- updated the following local packages: lox-core, lox-bodies, lox-itur, lox-comms, lox-time, lox-ephem, lox-units, lox-frames, lox-math, lox-io, lox-earth, lox-orbits, lox-analysis

## [0.1.0-alpha.41](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.40...lox-space-v0.1.0-alpha.41) - 2026-04-03

### Added

- *(lox-itur)* port `itur` to Rust

### Other

- *(lox-itur)* refactor constructors

## [0.1.0-alpha.40](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.39...lox-space-v0.1.0-alpha.40) - 2026-03-31

### Added

- *(lox-comms)* add better receiver model and PFD calc

### Other

- *(lox-comms)* validate new features against spacelink

## [0.1.0-alpha.39](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.38...lox-space-v0.1.0-alpha.39) - 2026-03-26

### Other

- fix docs build

## [0.1.0-alpha.38](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.37...lox-space-v0.1.0-alpha.38) - 2026-03-26

### Added

- *(lox-orbits)* add Kozai J2/J4 propagators
- *(lox-orbits)* add Brouwer-Lyddane J2 propagator
- *(lox-core)* implement Hermite interpolation for trajectories
- *(lox-analysis)* implement AOI-based coverage detection
- *(lox-analysis)* add G/S<->S/C filter to vis analysis
- *(lox-analysis)* accept a closure as inter-satellite filter
- *(lox-analysis)* adds an optional satellite pair filter to visibility analysis
- *(lox-analysis)* add basic environmental analysis for power budget
- *(lox-time)* add time series
- *(lox-space)* add Python type registration func
- *(lox-analysis)* add accessors for network/constellation ids
- *(lox-orbits)* add RAAN to constellation design tools

### Fixed

- *(lox-time)* use $crate paths in time! and utc! macros
- *(lox-space)* fix Python wrapper visibility and bump PyO3
- *(lox-analysis)* always check for occultation by central body

### Other

- move pyproject.toml to root
- *(lox-orbits)* remove Brouwer-Lyddane again
- *(lox-orbits)* clean-up J2 API
- *(python)* fix coverage links
- *(lox-space)* flatten facade re-exports to remove path stutter
- add --all-targets to clippy and nextest
- re-export glam types from lox-core
- *(lox-space)* add missing type stubs and doc references
- *(lox-space)* update Python deps and fix lib type
- fix all cargo-shear lints

## [0.1.0-alpha.37](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.36...lox-space-v0.1.0-alpha.37) - 2026-03-05

### Added

- *(lox-space)* add prelude and re-write README

### Other

- *(lox-space)* remove deprecated PyO3 feature
- add crate-level READMEs
- *(lox-space)* update Python docs
- clean up metadata

## [0.1.0-alpha.36](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.35...lox-space-v0.1.0-alpha.36) - 2026-03-05

### Added

- *(lox-orbits/lox-analysis)* add constellation design tools

## [0.1.0-alpha.35](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.34...lox-space-v0.1.0-alpha.35) - 2026-03-04

### Added

- *(lox-space)* add TLE class
- *(lox-analysis)* add `lox-analysis` crate

### Other

- *(lox-space)* fix Python docs
- *(lox-analysis)* add more tests
- *(lox-analysis)* fix benchmarks
- *(lox-analysis)* add body-fixed frame to G/S
- *(lox-analysis)* monomorphize scenarios and analyses
- *(lox-analysis)* use scenario-based analyses

## [0.1.0-alpha.34](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.33...lox-space-v0.1.0-alpha.34) - 2026-03-02

### Added

- *(lox-core)* add time units

### Fixed

- *(lox-orbits)* align J2 APIs

### Other

- *(lox-core/lox-time)* deduplicate time range APIs
- *(lox-space)* used interval time range API

## [0.1.0-alpha.33](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.32...lox-space-v0.1.0-alpha.33) - 2026-03-02

### Other

- updated the following local packages: lox-orbits

## [0.1.0-alpha.32](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.31...lox-space-v0.1.0-alpha.32) - 2026-03-02

### Added

- *(lox-orbits)* add more orbit constructors

## [0.1.0-alpha.31](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.30...lox-space-v0.1.0-alpha.31) - 2026-02-27

### Added

- *(lox-space)* add Python SSO constructor
- *(lox-orbits)* add slew rate constraint
- *(lox-orbits)* add min/max range to ISL
- *(lox-orbits)* improve visibility results API
- *(lox-space)* expose intervals from Python
- *(lox-space)* allow names/ids for origins and frames
- *(lox-space)* add more __repr__s
- *(lox-space)* make Python wrapper unitful

### Fixed

- *(lox-orbits/lox-space)* fix inter-satellite vis API

### Other

- *(lox-space)* more tests
- *(lox-space)* denoise ephem benchmarks
- *(lox-orbits)* update Python docs and type stubs
- *(lox-orbits)* add Python visibility tests
- *(lox-orbits)* improve performance
- fix formatting
- *(lox-orbits)* refactor visibility analysis
- *(lox-orbits)* refactor event detection

## [0.1.0-alpha.30](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.29...lox-space-v0.1.0-alpha.30) - 2026-02-25

### Added

- *(spacelink-validation)* map Lox calulations to Spacelink and cross-validate implementations
- *(lox-comms)* add Python wrapper

### Fixed

- *(lox-space)* add comms type stubs to fix Python docs build
- add spacelink and bump python version to >=3.11
- correct inconsistent trait-contract AntennaGain::beamwidth()
- update dipole-test comment
- explicitly handle case where beamwidth is not defined
- fix various lints
- *(lox-space)* fix core re-exports

### Other

- *(lox-orbits)* fix performance regression
- *(lox-orbits)* address review comments
- *(lox-orbits)* remove frame change and change time parameters
- *(lox-orbits)* re-design propagator API
- more simplifications
- *(lox-orbits)* simplify based on `into_dyn` and co.
- *(lox-comms)* add Python wrapper docs
- *(lox-ephem)* clean-up API and style
- *(lox-ephem)* refactor ephemeris interface

## [0.1.0-alpha.29](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.28...lox-space-v0.1.0-alpha.29) - 2026-02-22

### Added

- *(lox-frames)* add J2000 frame
- add optional serde feature
- *(lox-time)* implement chrono interop
- *(lox-time)* use compensated sum for two-float deltas
- *(lox-orbits)* re-design trajectories

### Fixed

- *(lox-frames/lox-orbits)* fix TEME transformation
- *(lox-orbits)* fix unit mismatches

### Other

- *(lox-frames)* test Earth-based frames
- *(lox-time)* simplify TAI<->UTC conversions
- *(lox-orbits)* deduplicate API
- *(lox-space)* add tests for IAU frames
- get coverage from pytest
- clean up lints and simplify errors
- simplify pytest failure checking
- rewrite from closures to a Callback trait, should_panic for roots tests
- Combine all root errors to common error domain, bubble up errors everywhere.
- failing test cases: expect errors
- *(lox-core)* simplify Series type
- *(lox-space)* fix doctests
- *(lox-frames)* rewrite frame transforms
- *(lox-space)* add Python docs
- *(lox-time)* make LSP trait easier to implement
- *(lox-time)* implement offsets via `OffsetProvider` trait
- *(lox-space)* update MkDocs config
- *(lox-space)* test Python reference docs

## [0.1.0-alpha.28](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.27...lox-space-v0.1.0-alpha.28) - 2025-10-29

### Added

- *(lox-time)* add attosecond-resolution deltas
- *(lox-derive)* implement OffsetProvider derive macro
- add lox-test-utils crate and refine EOP parser interface
- *(lox-earth)* implement new EOP parser and data provider
- *(lox-units)* add Python wrapper

### Fixed

- *(lox-space)* fix uv cache again
- *(lox-space)* fix Python module rebuild

### Other

- move lox-units code to lox-core
- add 3rd-party data licenses
- update SPDX headers and add helper script
- make Lox REUSE-compliant
- get rid of float_eq and lox_math::is_close
- *(lox-units)* make Angle value private
- start reimplementation of frame transformations
- move type aliases to lox-units
- refactor all the things
- *(lox-space/lox-units)* move unit wrappers to lox-space and add feature
- *(lox-time)* fix Python tests

## [0.1.0-alpha.27](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.26...lox-space-v0.1.0-alpha.27) - 2025-09-19

### Other

- disable noisy benchmark

## [0.1.0-alpha.26](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.24...lox-space-v0.1.0-alpha.26) - 2025-07-18

### Other

- updated the following local packages: lox-time, lox-frames, lox-orbits

## [0.1.0-alpha.24](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.23...lox-space-v0.1.0-alpha.24) - 2025-07-18

### Fixed

- fix Python type stubs

### Other

- fix formatting
- add lox-frames crate
- use uv for all the Python things

## [0.1.0-alpha.23](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.22...lox-space-v0.1.0-alpha.23) - 2025-07-01

### Other

- fix clippy lints

## [0.1.0-alpha.22](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.21...lox-space-v0.1.0-alpha.22) - 2025-06-23

### Added

- add Pass struct

## [0.1.0-alpha.21](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.20...lox-space-v0.1.0-alpha.21) - 2025-06-19

### Other

- clean up pytest config
- try Claude-optimised parallel visibility

## [0.1.0-alpha.20](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.19...lox-space-v0.1.0-alpha.20) - 2025-03-04

### Other

- update formatting

## [0.1.0-alpha.19](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.18...lox-space-v0.1.0-alpha.19) - 2025-02-12

### Fixed

- *(lox-orbits)* expose methods for PyElevationMask

## [0.1.0-alpha.18](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.17...lox-space-v0.1.0-alpha.18) - 2025-02-12

### Added

- *(lox-orbits)* check los with other bodies

## [0.1.0-alpha.17](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.16...lox-space-v0.1.0-alpha.17) - 2025-02-11

### Fixed

- make `Time` and `TimeScale` pickable

## [0.1.0-alpha.16](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.15...lox-space-v0.1.0-alpha.16) - 2025-02-10

### Other

- *(lox-orbits)* switch loop order for visibility

## [0.1.0-alpha.15](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.14...lox-space-v0.1.0-alpha.15) - 2025-02-10

### Other

- *(lox-space)* fix type stubs again

## [0.1.0-alpha.14](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.13...lox-space-v0.1.0-alpha.14) - 2025-02-10

### Added

- *(lox-orbits)* implement line-of-sight calculations

### Other

- *(lox-space)* update Python type stubs
- *(lox-orbits)* parallelise visibility

## [0.1.0-alpha.13](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.12...lox-space-v0.1.0-alpha.13) - 2025-01-24

### Added

- implement `DynTimeScale`

### Other

- simplify rotational elements

## [0.1.0-alpha.12](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.11...lox-space-v0.1.0-alpha.12) - 2024-12-19

### Fixed

- fix switched radii

## [0.1.0-alpha.11](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.10...lox-space-v0.1.0-alpha.11) - 2024-12-19

### Fixed

- fix Python types

## [0.1.0-alpha.10](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.9...lox-space-v0.1.0-alpha.10) - 2024-12-19

### Other

- updated the following local packages: lox-bodies, lox-orbits

## [0.1.0-alpha.9](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.8...lox-space-v0.1.0-alpha.9) - 2024-12-18

### Other

- implement dynamic origin and frame types
- bump minimum Python version
- add visibility benchmark and codspeed integration

## [0.1.0-alpha.8](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.6...lox-space-v0.1.0-alpha.8) - 2024-11-15

### Fixed

- add pickle support for `ElevationMask`

## [0.1.0-alpha.6](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.5...lox-space-v0.1.0-alpha.6) - 2024-11-14

### Fixed

- fix Python CI workflows

## [0.1.0-alpha.5](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.4...lox-space-v0.1.0-alpha.5) - 2024-11-14

### Fixed

- fix Python typings

## [0.1.0-alpha.4](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.3...lox-space-v0.1.0-alpha.4) - 2024-11-14

### Other

- updated the following local packages: lox-orbits

## [0.1.0-alpha.3](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.2...lox-space-v0.1.0-alpha.3) - 2024-11-12

### Added

- *(lox-orbits)* implement frame and origin change for Python classes

## [0.1.0-alpha.2](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.1...lox-space-v0.1.0-alpha.2) - 2024-07-19

### Added
- *(lox-space)* Expose `Observables` constructor ([#152](https://github.com/lox-space/lox/pull/152))

## [0.1.0-alpha.1](https://github.com/lox-space/lox/compare/lox-space-v0.1.0-alpha.0...lox-space-v0.1.0-alpha.1) - 2024-07-19

### Other
- Use GitHub app for release workflow ([#150](https://github.com/lox-space/lox/pull/150))

## [0.1.0-alpha.0](https://github.com/lox-space/lox/releases/tag/lox-space-v0.1.0-alpha.0) - 2024-07-19

### Other
- Rename lox-utils to lox-math because the former is taken ([#146](https://github.com/lox-space/lox/pull/146))
- Add crate descriptions ([#145](https://github.com/lox-space/lox/pull/145))
- Align versions ([#143](https://github.com/lox-space/lox/pull/143))
- Release preparation ([#140](https://github.com/lox-space/lox/pull/140))
- Implement trajectory to Numpy array method ([#134](https://github.com/lox-space/lox/pull/134))
- Implement `from_numpy` constructor for `PyTrajectory` ([#133](https://github.com/lox-space/lox/pull/133))
- Fix tests
- Implement state to ground
- Implement PyObservables
- Wrap `Series`
- Simplify elevation analysis
- Expose elevation
- Fix Python ground propagator
- Implement visibility window detection
- Add `from_seconds` constructor to Python
- Expose event/window detection func from Python
- Python API fixes
- Implement SGP4 propagator
- Implement ground propagator
- Return Numpy arrays
- Use `State` as callback parameter
- Impl event and window detection from Python
- Expose `Frame` class from Python
- Fix benchmarks
- Remove `lox-coords` crate
- Prototype trajectory
- Prototype orbit state representations
- Fix benchmark deps ([#108](https://github.com/lox-space/lox/pull/108))
- Move Python wrappers to `lox-bodies` ([#107](https://github.com/lox-space/lox/pull/107))
- Fix typings ([#106](https://github.com/lox-space/lox/pull/106))
- Implement new Python API for `lox-time` and add `TryToScale` trait ([#103](https://github.com/lox-space/lox/pull/103))
- Refactor `lox-time` Rust and Python API - Part I ([#94](https://github.com/lox-space/lox/pull/94))
- Align casing of types with Rust API guidelines ([#86](https://github.com/lox-space/lox/pull/86))
- Hoist shared constants and type aliases ([#84](https://github.com/lox-space/lox/pull/84))
- Implement TAI <-> UTC conversion ([#81](https://github.com/lox-space/lox/pull/81))
- Replace lox_time::continuous with smaller top-level modules ([#72](https://github.com/lox-space/lox/pull/72))
- Subsecond-based time implementation ([#67](https://github.com/lox-space/lox/pull/67))
- Core No More ([#68](https://github.com/lox-space/lox/pull/68))
- Factor lox-time into new crate ([#65](https://github.com/lox-space/lox/pull/65))
- Streamline public API for the `time` module ([#62](https://github.com/lox-space/lox/pull/62))
- Refactor Time ([#56](https://github.com/lox-space/lox/pull/56))
- Add pickle support for bodies ([#51](https://github.com/lox-space/lox/pull/51))
- Refine time representations ([#44](https://github.com/lox-space/lox/pull/44))
- Refactor two-body state vector representation and expose from Python ([#46](https://github.com/lox-space/lox/pull/46))
- Calculate celestial to intermediate-frame-of-date matrix ([#38](https://github.com/lox-space/lox/pull/38))
- Implement IAU1980 nutation ([#23](https://github.com/lox-space/lox/pull/23))
- Add NaifId newtype and mapping to bodies ([#18](https://github.com/lox-space/lox/pull/18))
- Define bodies manually ([#17](https://github.com/lox-space/lox/pull/17))
- Update copyright
- Use flat cargo workspace
