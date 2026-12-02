// SPDX-FileCopyrightText: 2025 Helge Eichhorn <git@helgeeichhorn.de>
//
// SPDX-License-Identifier: MPL-2.0

#[cfg(feature = "comms")]
use std::collections::BTreeMap;
use std::fmt;

use lox_bodies::{CoordinateOrigin, Origin};
use lox_core::units::{Angle, AngularRate};

#[cfg(feature = "imaging")]
use crate::imaging::OpticalPayload;
#[cfg(feature = "imaging")]
use crate::imaging::SarPayload;
#[cfg(feature = "imaging")]
use crate::imaging::analysis::PayloadAccessor;
use lox_frames::rotations::TryRotation;
use lox_frames::{Frame, ReferenceFrame};
use lox_time::Time;
use lox_time::intervals::TimeInterval;
use lox_time::time_scales::TimeScale;

#[cfg(feature = "comms")]
use lox_comms::terminal::{RxTerminal, TxTerminal};

use crate::parallel;
use crate::visibility::HorizonMask;
use lox_orbits::constellations::{Constellation, ConstellationPropagator};
use lox_orbits::ground::EllipsoidLocation;
use lox_orbits::orbits::{Ensemble, KeplerianOrbit};
use lox_orbits::propagators::j2::J2Propagator;
use lox_orbits::propagators::j4::J4Propagator;
use lox_orbits::propagators::numerical::NumericalPropagator;
use lox_orbits::propagators::semi_analytical::Vallado;
use lox_orbits::propagators::{OrbitSource, PropagateError};

/// Unique identifier for a ground station or spacecraft.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AssetId(String);

impl AssetId {
    /// Creates a new asset identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Identifies one terminal: the asset carrying it and its name on that asset.
///
/// Terminal names are unique only within an asset, so neither half identifies
/// a terminal on its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TerminalId {
    asset: AssetId,
    name: String,
}

impl TerminalId {
    /// Creates a new terminal identifier.
    pub fn new(asset: AssetId, name: impl Into<String>) -> Self {
        Self {
            asset,
            name: name.into(),
        }
    }

    /// Returns the identifier of the asset carrying this terminal.
    pub fn asset(&self) -> &AssetId {
        &self.asset
    }

    /// Returns the terminal's name on its asset.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for TerminalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.asset, self.name)
    }
}

/// Unique identifier for a satellite constellation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ConstellationId(String);

impl ConstellationId {
    /// Creates a new constellation identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ConstellationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a ground station network.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NetworkId(String);

impl NetworkId {
    /// Creates a new network identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NetworkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A ground station with location, optional visibility constraints, and
/// optional network membership.
///
/// Visibility is constrained by two independent, optional settings:
/// - `horizon_mask`: the measured physical skyline around the station
///   (`None` means a flat 0° horizon), and
/// - `min_elevation`: the operational minimum-elevation floor
///   (`None` means unconstrained).
///
/// Detection tests elevation against the maximum of both, resolved via
/// [`threshold_at`](Self::threshold_at).
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GroundStation {
    id: AssetId,
    location: EllipsoidLocation,
    min_elevation: Option<Angle>,
    horizon_mask: Option<HorizonMask>,
    network: Option<NetworkId>,
    #[cfg(feature = "comms")]
    tx_terminals: BTreeMap<String, TxTerminal>,
    #[cfg(feature = "comms")]
    rx_terminals: BTreeMap<String, RxTerminal>,
}

impl GroundStation {
    /// Creates a new ground station at the given location, with a flat 0°
    /// horizon and no minimum-elevation floor.
    pub fn new(id: impl Into<String>, location: EllipsoidLocation) -> Self {
        Self {
            id: AssetId::new(id),
            location,
            min_elevation: None,
            horizon_mask: None,
            network: None,
            #[cfg(feature = "comms")]
            tx_terminals: BTreeMap::new(),
            #[cfg(feature = "comms")]
            rx_terminals: BTreeMap::new(),
        }
    }

    /// Sets the operational minimum-elevation floor.
    pub fn with_min_elevation(mut self, min_elevation: Angle) -> Self {
        self.min_elevation = Some(min_elevation);
        self
    }

    /// Sets the measured horizon profile of the station.
    pub fn with_horizon_mask(mut self, horizon_mask: HorizonMask) -> Self {
        self.horizon_mask = Some(horizon_mask);
        self
    }

    /// Assigns this ground station to a network.
    pub fn with_network_id(mut self, id: impl Into<String>) -> Self {
        self.network = Some(NetworkId(id.into()));
        self
    }

    /// Adds a named transmit terminal to this ground station.
    ///
    /// An existing terminal with the same name is replaced.
    #[cfg(feature = "comms")]
    pub fn with_tx_terminal(
        mut self,
        name: impl Into<String>,
        terminal: impl Into<TxTerminal>,
    ) -> Self {
        self.tx_terminals.insert(name.into(), terminal.into());
        self
    }

    /// Adds a named receive terminal to this ground station.
    ///
    /// An existing terminal with the same name is replaced.
    #[cfg(feature = "comms")]
    pub fn with_rx_terminal(
        mut self,
        name: impl Into<String>,
        terminal: impl Into<RxTerminal>,
    ) -> Self {
        self.rx_terminals.insert(name.into(), terminal.into());
        self
    }

    /// Returns the asset identifier.
    pub fn id(&self) -> &AssetId {
        &self.id
    }

    /// Returns the ground location.
    pub fn location(&self) -> &EllipsoidLocation {
        &self.location
    }

    /// Returns the operational minimum-elevation floor, if set.
    pub fn min_elevation(&self) -> Option<Angle> {
        self.min_elevation
    }

    /// Returns the measured horizon profile, if set.
    pub fn horizon_mask(&self) -> Option<&HorizonMask> {
        self.horizon_mask.as_ref()
    }

    /// Resolves the effective elevation threshold at the given azimuth: the
    /// maximum of the horizon profile (flat 0° when unset) and the
    /// minimum-elevation floor (unconstrained when unset).
    ///
    /// All visibility detection and pass computation resolves the station's
    /// constraints through this method.
    pub fn threshold_at(&self, azimuth: Angle) -> Angle {
        let horizon = self
            .horizon_mask
            .as_ref()
            .map_or(Angle::ZERO, |mask| mask.elevation_at(azimuth));
        match self.min_elevation {
            Some(floor) if floor > horizon => floor,
            _ => horizon,
        }
    }

    /// Returns the network identifier, if assigned.
    pub fn network_id(&self) -> Option<&NetworkId> {
        self.network.as_ref()
    }

    /// Returns the named transmit terminals of this ground station.
    #[cfg(feature = "comms")]
    pub fn tx_terminals(&self) -> &BTreeMap<String, TxTerminal> {
        &self.tx_terminals
    }

    /// Returns the named receive terminals of this ground station.
    #[cfg(feature = "comms")]
    pub fn rx_terminals(&self) -> &BTreeMap<String, RxTerminal> {
        &self.rx_terminals
    }

    /// Returns the transmit terminal with the given name, if any.
    #[cfg(feature = "comms")]
    pub fn tx_terminal(&self, name: &str) -> Option<&TxTerminal> {
        self.tx_terminals.get(name)
    }

    /// Returns the receive terminal with the given name, if any.
    #[cfg(feature = "comms")]
    pub fn rx_terminal(&self, name: &str) -> Option<&RxTerminal> {
        self.rx_terminals.get(name)
    }
}

/// A spacecraft with an orbit source, optional slew rate, and constellation membership.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Spacecraft {
    id: AssetId,
    orbit: OrbitSource,
    max_slew_rate: Option<AngularRate>,
    constellation: Option<ConstellationId>,
    #[cfg(feature = "imaging")]
    optical_payload: Option<OpticalPayload>,
    #[cfg(feature = "imaging")]
    sar_payload: Option<SarPayload>,
    #[cfg(feature = "comms")]
    tx_terminals: BTreeMap<String, TxTerminal>,
    #[cfg(feature = "comms")]
    rx_terminals: BTreeMap<String, RxTerminal>,
}

impl Spacecraft {
    /// Creates a new spacecraft with the given orbit source.
    pub fn new(id: impl Into<String>, orbit: OrbitSource) -> Self {
        Self {
            id: AssetId::new(id),
            orbit,
            max_slew_rate: None,
            constellation: None,
            #[cfg(feature = "imaging")]
            optical_payload: None,
            #[cfg(feature = "imaging")]
            sar_payload: None,
            #[cfg(feature = "comms")]
            tx_terminals: BTreeMap::new(),
            #[cfg(feature = "comms")]
            rx_terminals: BTreeMap::new(),
        }
    }

    /// Sets the maximum slew rate for the spacecraft.
    pub fn with_max_slew_rate(mut self, rate: AngularRate) -> Self {
        self.max_slew_rate = Some(rate);
        self
    }

    /// Assigns this spacecraft to a constellation.
    pub fn with_constellation_id(mut self, id: impl Into<String>) -> Self {
        self.constellation = Some(ConstellationId(id.into()));
        self
    }

    /// Sets the optical payload for this spacecraft.
    #[cfg(feature = "imaging")]
    pub fn with_optical_payload(mut self, payload: OpticalPayload) -> Self {
        self.optical_payload = Some(payload);
        self
    }

    /// Sets the SAR payload for this spacecraft.
    #[cfg(feature = "imaging")]
    pub fn with_sar_payload(mut self, payload: SarPayload) -> Self {
        self.sar_payload = Some(payload);
        self
    }

    /// Adds a named transmit terminal to this spacecraft.
    ///
    /// An existing terminal with the same name is replaced.
    #[cfg(feature = "comms")]
    pub fn with_tx_terminal(
        mut self,
        name: impl Into<String>,
        terminal: impl Into<TxTerminal>,
    ) -> Self {
        self.tx_terminals.insert(name.into(), terminal.into());
        self
    }

    /// Adds a named receive terminal to this spacecraft.
    ///
    /// An existing terminal with the same name is replaced.
    #[cfg(feature = "comms")]
    pub fn with_rx_terminal(
        mut self,
        name: impl Into<String>,
        terminal: impl Into<RxTerminal>,
    ) -> Self {
        self.rx_terminals.insert(name.into(), terminal.into());
        self
    }

    /// Returns the asset identifier.
    pub fn id(&self) -> &AssetId {
        &self.id
    }

    /// Returns the orbit source.
    pub fn orbit(&self) -> &OrbitSource {
        &self.orbit
    }

    /// Returns the constellation identifier, if assigned.
    pub fn constellation_id(&self) -> Option<&ConstellationId> {
        self.constellation.as_ref()
    }

    /// Returns the maximum slew rate, if set.
    pub fn max_slew_rate(&self) -> Option<AngularRate> {
        self.max_slew_rate
    }

    /// Returns the optical payload, if set.
    #[cfg(feature = "imaging")]
    pub fn optical_payload(&self) -> Option<OpticalPayload> {
        self.optical_payload
    }

    /// Returns the SAR payload, if set.
    #[cfg(feature = "imaging")]
    pub fn sar_payload(&self) -> Option<SarPayload> {
        self.sar_payload
    }

    /// Returns the named transmit terminals of this spacecraft.
    #[cfg(feature = "comms")]
    pub fn tx_terminals(&self) -> &BTreeMap<String, TxTerminal> {
        &self.tx_terminals
    }

    /// Returns the named receive terminals of this spacecraft.
    #[cfg(feature = "comms")]
    pub fn rx_terminals(&self) -> &BTreeMap<String, RxTerminal> {
        &self.rx_terminals
    }

    /// Returns the transmit terminal with the given name, if any.
    #[cfg(feature = "comms")]
    pub fn tx_terminal(&self, name: &str) -> Option<&TxTerminal> {
        self.tx_terminals.get(name)
    }

    /// Returns the receive terminal with the given name, if any.
    #[cfg(feature = "comms")]
    pub fn rx_terminal(&self, name: &str) -> Option<&RxTerminal> {
        self.rx_terminals.get(name)
    }
}

/// A scenario declaring the analysis origin, reference frame, time interval,
/// and the assets (ground stations and spacecraft) involved.
///
/// The type parameters `O` and `R` specify the "native" origin body and
/// reference frame. Both default to the runtime-determined [`Origin`] and
/// [`Frame`]; name the zero-sized types — `Scenario<Earth, Icrf>` — to have
/// the compiler track them.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Scenario<O: CoordinateOrigin = Origin, R: ReferenceFrame = Frame> {
    interval: TimeInterval,
    origin: O,
    frame: R,
    ground_stations: Vec<GroundStation>,
    spacecraft: Vec<Spacecraft>,
    constellations: Vec<Constellation>,
}

/// Errors from converting a constellation into individual [`Spacecraft`].
#[derive(Debug, thiserror::Error)]
pub enum ConstellationConvertError {
    /// Failed to create a Keplerian orbit from satellite elements.
    #[error("failed to create Keplerian orbit: {0}")]
    KeplerianOrbit(String),
    /// Failed to convert Keplerian orbit to Cartesian state.
    #[error("failed to convert to Cartesian orbit: {0}")]
    CartesianConversion(String),
    /// Failed to create an orbit propagator.
    #[error("failed to create propagator: {0}")]
    Propagator(String),
}

/// Errors from propagating spacecraft trajectories within a scenario.
#[derive(Debug, thiserror::Error)]
pub enum ScenarioPropagateError {
    /// Orbit propagation failed for the named spacecraft.
    #[error("propagation failed for spacecraft \"{0}\": {1}")]
    Propagate(AssetId, PropagateError),
    /// Frame transformation failed for the named spacecraft.
    #[error("frame transformation failed for spacecraft \"{0}\": {1}")]
    FrameTransformation(AssetId, String),
}

impl<O: CoordinateOrigin + Copy + Send + Sync, R: ReferenceFrame + Copy + Send + Sync>
    Scenario<O, R>
{
    /// Creates a new scenario from start/end times, origin, and frame.
    pub fn new(start_time: Time, end_time: Time, origin: O, frame: R) -> Self {
        let interval = TimeInterval::new(start_time, end_time);
        Self::with_interval(interval, origin, frame)
    }

    /// Creates a new scenario from a time interval, origin, and frame.
    pub fn with_interval(interval: TimeInterval, origin: O, frame: R) -> Self {
        Self {
            interval,
            origin,
            frame,
            ground_stations: Vec::new(),
            spacecraft: Vec::new(),
            constellations: Vec::new(),
        }
    }

    /// Sets the spacecraft for this scenario.
    pub fn with_spacecraft(mut self, spacecraft: &[Spacecraft]) -> Self {
        self.spacecraft = spacecraft.into();
        self
    }

    /// Sets the ground stations for this scenario.
    pub fn with_ground_stations(mut self, ground_stations: &[GroundStation]) -> Self {
        self.ground_stations = ground_stations.into();
        self
    }

    /// Returns the scenario time interval.
    pub fn interval(&self) -> &TimeInterval {
        &self.interval
    }

    /// Returns the central body origin.
    pub fn origin(&self) -> O {
        self.origin
    }

    /// Returns the reference frame.
    pub fn frame(&self) -> R {
        self.frame
    }

    /// Add a constellation to the scenario, converting each satellite into a
    /// [`Spacecraft`] using the constellation's selected propagator.
    pub fn with_constellation(
        mut self,
        constellation: Constellation,
    ) -> Result<Self, ConstellationConvertError> {
        let epoch = constellation.epoch();
        let origin = constellation.origin();
        let frame = constellation.frame();
        let propagator_kind = constellation.propagator();
        let name = constellation.name().to_string();

        for sat in constellation.satellites() {
            let keplerian_orbit =
                KeplerianOrbit::try_from_keplerian(sat.elements, epoch, origin, frame)
                    .map_err(|e| ConstellationConvertError::KeplerianOrbit(e.to_string()))?;
            let cartesian_orbit = || {
                keplerian_orbit
                    .try_to_cartesian()
                    .map_err(|e| ConstellationConvertError::CartesianConversion(e.to_string()))
            };

            let orbit_source = match propagator_kind {
                ConstellationPropagator::Vallado => {
                    let v = Vallado::try_new(cartesian_orbit()?)
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::Vallado(v)
                }
                ConstellationPropagator::Numerical => {
                    let n = NumericalPropagator::try_new(cartesian_orbit()?)
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::Numerical(n)
                }
                ConstellationPropagator::J2 => {
                    let p = J2Propagator::try_new(keplerian_orbit)
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::J2(p)
                }
                ConstellationPropagator::J2Osc => {
                    let p = J2Propagator::try_new(keplerian_orbit)
                        .map(|p| p.with_osculating(true))
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::J2(p)
                }
                ConstellationPropagator::J4 => {
                    let p = J4Propagator::try_new(keplerian_orbit)
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::J4(p)
                }
                ConstellationPropagator::J4Osc => {
                    let p = J4Propagator::try_new(keplerian_orbit)
                        .map(|p| p.with_osculating(true))
                        .map_err(|e| ConstellationConvertError::Propagator(e.to_string()))?;
                    OrbitSource::J4(p)
                }
            };

            let sc_id = format!("{} P{} S{}", name, sat.plane + 1, sat.index_in_plane + 1);
            let sc = Spacecraft::new(sc_id, orbit_source).with_constellation_id(&name);
            self.spacecraft.push(sc);
        }

        self.constellations.push(constellation);
        Ok(self)
    }

    /// Returns the constellations in this scenario.
    pub fn constellations(&self) -> &[Constellation] {
        &self.constellations
    }

    /// Returns the ground stations in this scenario.
    pub fn ground_stations(&self) -> &[GroundStation] {
        &self.ground_stations
    }

    /// Returns the spacecraft in this scenario.
    pub fn spacecraft(&self) -> &[Spacecraft] {
        &self.spacecraft
    }

    /// Propagate all spacecraft over the scenario interval, transforming
    /// trajectories to the scenario's frame using the provided rotation
    /// `provider`.
    ///
    /// Internally, each spacecraft's `OrbitSource` produces a `Trajectory`
    /// which is then rotated into the concrete frame `R` via the mixed
    /// `TryRotation<Frame, R, T>` impls, and finally re-tagged to
    /// `Trajectory<O, R>`.
    pub fn propagate<P>(
        &self,
        provider: &P,
    ) -> Result<Ensemble<AssetId, O, R>, ScenarioPropagateError>
    where
        R: Into<Frame>,
        P: TryRotation<Frame, R, TimeScale> + Send + Sync,
        P::Error: std::fmt::Display,
    {
        let dynamic_interval = TimeInterval::new(
            self.interval.start().into_dynamic(),
            self.interval.end().into_dynamic(),
        );
        let origin = self.origin;
        let frame = self.frame;
        let entries: Result<Vec<_>, _> = parallel::try_map(&self.spacecraft, |sc| {
            let traj = sc
                .orbit
                .propagate(dynamic_interval)
                .map_err(|e| ScenarioPropagateError::Propagate(sc.id.clone(), e))?;
            // Rotate Trajectory directly into concrete frame R
            // (uses mixed TryRotation<Frame, R, TimeScale>).
            let rotated = traj.into_frame(frame, provider).map_err(|e| {
                ScenarioPropagateError::FrameTransformation(sc.id.clone(), e.to_string())
            })?;
            // Re-tag origin and time scale (data unchanged, just type markers).
            let (epoch, _origin, frame, data) = rotated.into_parts();
            let typed = lox_orbits::orbits::Trajectory::from_parts(
                epoch.with_scale(TimeScale::Tai),
                origin,
                frame,
                data,
            );
            Ok((sc.id.clone(), typed))
        });
        Ok(Ensemble::new(entries?.into_iter().collect()))
    }

    /// Returns a new scenario containing only spacecraft belonging to the given constellations.
    pub fn filter_by_constellations(&self, constellations: &[ConstellationId]) -> Self {
        let spacecraft = self
            .spacecraft
            .clone()
            .into_iter()
            .filter(|s| s.constellation.is_some())
            .filter(|s| constellations.contains(s.constellation.as_ref().unwrap()))
            .collect();
        Scenario {
            spacecraft,
            ..self.clone()
        }
    }

    /// Returns a new scenario containing only ground stations belonging to the given networks.
    pub fn filter_by_networks(&self, networks: &[NetworkId]) -> Self {
        let ground_stations = self
            .ground_stations
            .clone()
            .into_iter()
            .filter(|s| s.network.is_some())
            .filter(|s| networks.contains(s.network.as_ref().unwrap()))
            .collect();
        Scenario {
            ground_stations,
            ..self.clone()
        }
    }
}

#[cfg(feature = "imaging")]
impl PayloadAccessor<OpticalPayload> for Spacecraft {
    fn extract(&self) -> Option<OpticalPayload> {
        self.optical_payload
    }
}

#[cfg(feature = "imaging")]
impl PayloadAccessor<SarPayload> for Spacecraft {
    fn extract(&self) -> Option<SarPayload> {
        self.sar_payload
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "comms")]
    use lox_comms::FrequencyBand;
    #[cfg(feature = "comms")]
    use lox_comms::terminal::{EirpModel, GtModel};
    use lox_core::coords::LonLatAlt;
    use lox_core::units::Angle;
    #[cfg(feature = "comms")]
    use lox_core::units::literals::{DecibelLiterals, PowerLevelLiterals};
    use lox_frames::Frame;
    use lox_orbits::ground::EllipsoidLocation;
    use lox_time::TimeDelta;

    fn dummy_location() -> EllipsoidLocation {
        let coords = LonLatAlt::from_degrees(-4.3676, 40.4527, 0.0).unwrap();
        EllipsoidLocation::try_new(coords, Frame::Iau(Origin::Earth)).unwrap()
    }

    #[cfg(feature = "comms")]
    fn eirp_terminal(eirp_dbw: f64) -> TxTerminal {
        EirpModel::new(FrequencyBand::Ka, eirp_dbw.dbw())
            .unwrap()
            .into()
    }

    #[cfg(feature = "comms")]
    fn gt_terminal(gt_db_k: f64) -> RxTerminal {
        GtModel::new(FrequencyBand::Ka, gt_db_k.db())
            .unwrap()
            .into()
    }

    #[cfg(feature = "comms")]
    #[test]
    fn test_ground_station_terminals() {
        let gs = GroundStation::new("gs1", dummy_location())
            .with_tx_terminal("beacon", eirp_terminal(40.0))
            .with_rx_terminal("main", gt_terminal(30.0))
            .with_rx_terminal("backup", gt_terminal(25.0));
        assert_eq!(gs.tx_terminals().len(), 1);
        assert_eq!(gs.rx_terminals().len(), 2);
        assert!(gs.tx_terminal("beacon").is_some());
        assert!(gs.rx_terminal("main").is_some());
        assert!(gs.tx_terminal("nonexistent").is_none());
        assert!(gs.rx_terminal("nonexistent").is_none());

        let bare = GroundStation::new("bare", dummy_location());
        assert!(bare.tx_terminals().is_empty());
        assert!(bare.rx_terminals().is_empty());
    }

    #[cfg(feature = "comms")]
    #[test]
    fn test_ground_station_terminal_names_are_unique() {
        // Re-adding under the same name replaces the terminal.
        let gs = GroundStation::new("gs1", dummy_location())
            .with_rx_terminal("main", gt_terminal(30.0))
            .with_rx_terminal("main", gt_terminal(25.0));
        assert_eq!(gs.rx_terminals().len(), 1);
        let RxTerminal::Lumped(model) = gs.rx_terminal("main").unwrap() else {
            panic!("expected lumped terminal");
        };
        assert_eq!(model.gt().to_decibels(), 25.0);
    }

    #[cfg(feature = "comms")]
    #[test]
    fn test_spacecraft_terminals() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj.clone()))
            .with_tx_terminal("downlink", eirp_terminal(20.0))
            .with_tx_terminal("beacon", eirp_terminal(10.0))
            .with_rx_terminal("uplink", gt_terminal(-5.0));
        assert_eq!(sc.tx_terminals().len(), 2);
        assert_eq!(sc.rx_terminals().len(), 1);
        assert!(sc.tx_terminal("downlink").is_some());
        assert!(sc.rx_terminal("uplink").is_some());
        assert!(sc.tx_terminal("nonexistent").is_none());
        assert!(sc.rx_terminal("nonexistent").is_none());

        let bare = Spacecraft::new("bare", OrbitSource::Trajectory(traj));
        assert!(bare.tx_terminals().is_empty());
        assert!(bare.rx_terminals().is_empty());
    }

    // --- ID types ---

    #[test]
    fn test_asset_id() {
        let id = AssetId::new("station-1");
        assert_eq!(id.as_str(), "station-1");
        assert_eq!(format!("{id}"), "station-1");
        assert_eq!(id, AssetId::new("station-1"));
        assert_ne!(id, AssetId::new("station-2"));
    }

    #[test]
    fn test_constellation_id() {
        let id = ConstellationId::new("oneweb");
        assert_eq!(id.as_str(), "oneweb");
        assert_eq!(format!("{id}"), "oneweb");
    }

    #[test]
    fn test_network_id() {
        let id = NetworkId::new("estrack");
        assert_eq!(id.as_str(), "estrack");
        assert_eq!(format!("{id}"), "estrack");
    }

    // --- GroundStation ---

    #[test]
    fn test_ground_station_new() {
        let loc = dummy_location();
        let gs = GroundStation::new("gs1", loc);
        assert_eq!(gs.id().as_str(), "gs1");
        assert!(gs.min_elevation().is_none());
        assert!(gs.horizon_mask().is_none());
    }

    #[test]
    fn test_ground_station_network_id_none_by_default() {
        let gs = GroundStation::new("gs1", dummy_location());
        assert!(gs.network_id().is_none());
    }

    #[test]
    fn test_ground_station_with_network_id() {
        let gs = GroundStation::new("gs1", dummy_location()).with_network_id("estrack");
        assert_eq!(gs.network_id(), Some(&NetworkId::new("estrack")));
        // Verify network via filter_by_networks round-trip.
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let scenario =
            Scenario::new(start, end, Origin::Earth, Frame::Icrf).with_ground_stations(&[gs]);
        let filtered = scenario.filter_by_networks(&[NetworkId::new("estrack")]);
        assert_eq!(filtered.ground_stations().len(), 1);
    }

    #[test]
    fn test_ground_station_location_getter() {
        let loc = dummy_location();
        let gs = GroundStation::new("gs1", loc.clone());
        let _ = gs.location(); // verify it compiles and returns
    }

    #[test]
    fn test_ground_station_threshold_at() {
        use std::f64::consts::PI;

        // Unconstrained station: flat 0° threshold everywhere.
        let gs = GroundStation::new("gs1", dummy_location());
        assert_eq!(gs.threshold_at(Angle::ZERO), Angle::ZERO);

        // The floor alone raises the threshold uniformly.
        let gs =
            GroundStation::new("gs1", dummy_location()).with_min_elevation(Angle::radians(0.1));
        assert_eq!(gs.min_elevation(), Some(Angle::radians(0.1)));
        assert_eq!(gs.threshold_at(Angle::ZERO), Angle::radians(0.1));
        assert_eq!(gs.threshold_at(Angle::PI), Angle::radians(0.1));

        // Horizon mask and floor combine via max: the horizon dominates where
        // it rises above the floor, the floor everywhere else.
        let mask = HorizonMask::new(vec![-PI, 0.0, PI], vec![0.3, 0.0, 0.3]).unwrap();
        let gs = GroundStation::new("gs1", dummy_location())
            .with_horizon_mask(mask.clone())
            .with_min_elevation(Angle::radians(0.1));
        assert_eq!(gs.horizon_mask(), Some(&mask));
        assert_eq!(gs.threshold_at(Angle::PI), Angle::radians(0.3));
        assert_eq!(gs.threshold_at(Angle::ZERO), Angle::radians(0.1));

        // Horizon mask without a floor: the profile alone applies.
        let gs = GroundStation::new("gs1", dummy_location()).with_horizon_mask(mask);
        assert_eq!(gs.threshold_at(Angle::ZERO), Angle::ZERO);
        assert_eq!(gs.threshold_at(Angle::PI), Angle::radians(0.3));
    }

    // --- Spacecraft ---

    #[test]
    fn test_spacecraft_new() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj));
        assert_eq!(sc.id().as_str(), "sc1");
        assert!(sc.max_slew_rate().is_none());
        assert!(sc.constellation_id().is_none());
    }

    #[test]
    fn test_spacecraft_with_max_slew_rate() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let rate = AngularRate::degrees_per_second(5.0);
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj)).with_max_slew_rate(rate);
        assert!(sc.max_slew_rate().is_some());
    }

    #[test]
    fn test_spacecraft_with_constellation_id() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc =
            Spacecraft::new("sc1", OrbitSource::Trajectory(traj)).with_constellation_id("oneweb");
        assert_eq!(sc.constellation_id(), Some(&ConstellationId::new("oneweb")));
    }

    #[test]
    fn test_spacecraft_orbit_getter() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj));
        assert!(matches!(sc.orbit(), OrbitSource::Trajectory(_)));
    }

    // --- Scenario ---

    #[test]
    fn test_scenario_construction() {
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let scenario = Scenario::new(start, end, Origin::Earth, Frame::Icrf);
        assert_eq!(scenario.origin(), Origin::Earth);
        assert_eq!(scenario.frame(), Frame::Icrf);
        assert!(scenario.spacecraft().is_empty());
        assert!(scenario.ground_stations().is_empty());
    }

    #[test]
    fn test_scenario_with_assets() {
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let gs = GroundStation::new("gs1", dummy_location());
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj));
        let scenario = Scenario::new(start, end, Origin::Earth, Frame::Icrf)
            .with_ground_stations(&[gs])
            .with_spacecraft(&[sc]);
        assert_eq!(scenario.ground_stations().len(), 1);
        assert_eq!(scenario.spacecraft().len(), 1);
    }

    #[test]
    fn test_scenario_filter_by_constellations() {
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let sc1 = Spacecraft::new("sc1", OrbitSource::Trajectory(traj.clone()))
            .with_constellation_id("oneweb");
        let sc2 = Spacecraft::new("sc2", OrbitSource::Trajectory(traj));
        let scenario =
            Scenario::new(start, end, Origin::Earth, Frame::Icrf).with_spacecraft(&[sc1, sc2]);
        let filtered = scenario.filter_by_constellations(&[ConstellationId::new("oneweb")]);
        assert_eq!(filtered.spacecraft().len(), 1);
        assert_eq!(filtered.spacecraft()[0].id().as_str(), "sc1");
    }

    #[test]
    fn test_scenario_filter_by_networks() {
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let gs1 = GroundStation::new("gs1", dummy_location()).with_network_id("estrack");
        let gs2 = GroundStation::new("gs2", dummy_location());
        let scenario =
            Scenario::new(start, end, Origin::Earth, Frame::Icrf).with_ground_stations(&[gs1, gs2]);
        let filtered = scenario.filter_by_networks(&[NetworkId::new("estrack")]);
        assert_eq!(filtered.ground_stations().len(), 1);
        assert_eq!(filtered.ground_stations()[0].id().as_str(), "gs1");
    }

    #[test]
    fn test_scenario_with_constellation() {
        use lox_core::units::literals::{AngleLiterals, DistanceLiterals};
        use lox_orbits::constellations::WalkerDeltaBuilder;

        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let scenario = Scenario::new(start, end, Origin::Earth, Frame::Icrf);

        let constellation = WalkerDeltaBuilder::new(6, 3)
            .with_semi_major_axis(7000.0_f64.km(), 0.0)
            .with_inclination(53.0_f64.deg())
            .build_constellation("test", start.into_dynamic(), Origin::Earth, Frame::Icrf)
            .unwrap()
            .into_dynamic();

        let scenario = scenario.with_constellation(constellation).unwrap();
        assert_eq!(scenario.spacecraft().len(), 6);
        assert_eq!(scenario.constellations().len(), 1);
        assert_eq!(scenario.constellations()[0].name(), "test");
        // Verify spacecraft IDs contain constellation name
        assert!(scenario.spacecraft()[0].id().as_str().contains("test"));
    }

    #[test]
    fn test_scenario_interval() {
        let start = Time::j2000(TimeScale::Tai);
        let end = start + TimeDelta::from_seconds(86400);
        let scenario = Scenario::new(start, end, Origin::Earth, Frame::Icrf);
        assert_eq!(scenario.interval().start(), start);
        assert_eq!(scenario.interval().end(), end);
    }

    #[test]
    fn test_scenario_propagate() {
        let traj = lox_orbits::orbits::Trajectory::from_csv_dynamic(
            &lox_test_utils::read_data_file("trajectory_lunar.csv"),
            Origin::Earth,
            Frame::Icrf,
        )
        .unwrap();
        let start = traj.start_time();
        let end = traj.end_time();
        let sc = Spacecraft::new("sc1", OrbitSource::Trajectory(traj));
        let scenario = Scenario::new(start, end, Origin::Earth, Frame::Icrf).with_spacecraft(&[sc]);
        let ensemble = scenario
            .propagate(&lox_frames::providers::DefaultRotationProvider)
            .unwrap();
        assert_eq!(ensemble.len(), 1);
        assert!(ensemble.get(&AssetId::new("sc1")).is_some());
    }
}
