// SPDX-FileCopyrightText: 2026 Helge Eichhorn <git@helgeeichhorn.de>
// SPDX-FileCopyrightText: 2026 Torkil Rein Gustavsen <torkilrg@ksat.no>
//
// SPDX-License-Identifier: MPL-2.0

use std::string::String;

use lox_core::glam::DVec3;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use lox_comms::antenna::{Antenna, AntennaFrame, AntennaGain, ConstantAntenna, PatternedAntenna};

use lox_comms::LinkBudgetError;
use lox_comms::channel::{Channel, LinkDirection, Modulation};
use lox_comms::link_budget::{Eirp, GOverT};
use lox_comms::link_budget::{
    InterferenceStats, LineKind, LinkBudget, LinkConditions, ModulatedLinkBudget, combine_c_n,
    frequency_overlap_factor,
};
use lox_comms::modcod::{self, ErrorMetric, ModCod};
use lox_comms::pattern::{AntennaPattern, DipolePattern, GaussianPattern, ParabolicPattern};
use lox_comms::pfd;
use lox_comms::pointing::Pointing;
use lox_comms::receiver::{CascadeReceiver, NoiseStage, NoiseTempReceiver, Receiver};
use lox_comms::terminal::{EirpModel, GtModel, RxChain, RxTerminal, TxChain, TxTerminal};
use lox_comms::transmitter::AmplifierTransmitter;
use lox_comms::utils::{free_space_path_loss, slant_range as comms_slant_range};
use lox_comms::{
    AtmosphericLosses, ElevationProfile, FrequencyBand, FrequencyRange, PropagationLosses,
    SitePropagation,
};
use lox_core::units::{Angle, Decibel};

use crate::units::python::{
    PyAngle, PyDataRate, PyDecibel, PyDistance, PyFrequency, PyPower, PyPowerLevel, PyTemperature,
    repr_f64,
};

// --- Modulation ---

/// Digital modulation scheme.
///
/// Args:
///     name: One of "BPSK", "QPSK", "8PSK", "16QAM", "32QAM", "64QAM", "128QAM", "256QAM".
#[pyclass(name = "Modulation", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone, Copy)]
pub struct PyModulation(pub Modulation);

#[pymethods]
impl PyModulation {
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        name.parse()
            .map(Self)
            .map_err(|e: lox_comms::channel::ParseModulationError| {
                PyValueError::new_err(e.to_string())
            })
    }

    /// Returns the number of bits per symbol.
    fn bits_per_symbol(&self) -> u8 {
        self.0.bits_per_symbol()
    }

    fn __eq__(&self, other: &PyModulation) -> bool {
        self.0 == other.0
    }

    fn __getnewargs__(&self) -> (&str,) {
        (self.0.name(),)
    }

    fn __repr__(&self) -> String {
        format!("Modulation('{}')", self.0.name())
    }
}

// --- Antenna Patterns ---

/// Parabolic antenna gain pattern.
///
/// Args:
///     diameter: Antenna diameter as Distance.
///     efficiency: Aperture efficiency (0, 1].
#[pyclass(
    name = "ParabolicPattern",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyParabolicPattern(pub ParabolicPattern);

#[pymethods]
impl PyParabolicPattern {
    #[new]
    fn new(diameter: PyDistance, efficiency: f64) -> PyResult<Self> {
        ParabolicPattern::new(diameter.0, efficiency)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Creates a parabolic pattern from a desired beamwidth.
    ///
    /// Args:
    ///     beamwidth: Half-power beamwidth as Angle.
    ///     frequency: Frequency.
    ///     efficiency: Aperture efficiency (0, 1].
    #[staticmethod]
    fn from_beamwidth(
        beamwidth: PyAngle,
        frequency: PyFrequency,
        efficiency: f64,
    ) -> PyResult<Self> {
        ParabolicPattern::from_beamwidth(beamwidth.0, frequency.0, efficiency)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the gain in dBi at the given frequency and pattern angles.
    #[pyo3(signature = (frequency, theta, phi=None))]
    fn gain(&self, frequency: PyFrequency, theta: PyAngle, phi: Option<PyAngle>) -> PyDecibel {
        PyDecibel(
            self.0
                .gain(frequency.0, theta.0, phi.map_or(Angle::ZERO, |p| p.0)),
        )
    }

    /// Returns the half-power beamwidth, or ``None`` when the
    /// antenna diameter is smaller than ~0.51 wavelengths at this frequency.
    fn beamwidth(&self, frequency: PyFrequency) -> Option<PyAngle> {
        self.0.beamwidth(frequency.0).map(PyAngle)
    }

    /// Returns the peak gain in dBi.
    fn peak_gain(&self, frequency: PyFrequency) -> PyDecibel {
        PyDecibel(self.0.peak_gain(frequency.0))
    }

    fn __eq__(&self, other: &PyParabolicPattern) -> bool {
        self.0.diameter() == other.0.diameter() && self.0.efficiency() == other.0.efficiency()
    }

    fn __getnewargs__(&self) -> (PyDistance, f64) {
        (PyDistance(self.0.diameter()), self.0.efficiency())
    }

    fn __repr__(&self) -> String {
        format!(
            "ParabolicPattern(diameter={}, efficiency={})",
            PyDistance(self.0.diameter()).__repr__(),
            repr_f64(self.0.efficiency()),
        )
    }
}

/// Gaussian antenna gain pattern.
///
/// Args:
///     diameter: Antenna diameter as Distance.
///     efficiency: Aperture efficiency (0, 1].
#[pyclass(name = "GaussianPattern", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyGaussianPattern(pub GaussianPattern);

#[pymethods]
impl PyGaussianPattern {
    #[new]
    fn new(diameter: PyDistance, efficiency: f64) -> PyResult<Self> {
        GaussianPattern::new(diameter.0, efficiency)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the gain in dBi at the given frequency and pattern angles.
    #[pyo3(signature = (frequency, theta, phi=None))]
    fn gain(&self, frequency: PyFrequency, theta: PyAngle, phi: Option<PyAngle>) -> PyDecibel {
        PyDecibel(
            self.0
                .gain(frequency.0, theta.0, phi.map_or(Angle::ZERO, |p| p.0)),
        )
    }

    /// Returns the half-power beamwidth.
    fn beamwidth(&self, frequency: PyFrequency) -> PyAngle {
        PyAngle(self.0.beamwidth(frequency.0))
    }

    /// Returns the peak gain in dBi.
    fn peak_gain(&self, frequency: PyFrequency) -> PyDecibel {
        PyDecibel(self.0.peak_gain(frequency.0))
    }

    fn __eq__(&self, other: &PyGaussianPattern) -> bool {
        self.0.diameter() == other.0.diameter() && self.0.efficiency() == other.0.efficiency()
    }

    fn __getnewargs__(&self) -> (PyDistance, f64) {
        (PyDistance(self.0.diameter()), self.0.efficiency())
    }

    fn __repr__(&self) -> String {
        format!(
            "GaussianPattern(diameter={}, efficiency={})",
            PyDistance(self.0.diameter()).__repr__(),
            repr_f64(self.0.efficiency()),
        )
    }
}

/// Dipole antenna gain pattern.
///
/// Args:
///     length: Dipole length as Distance.
#[pyclass(name = "DipolePattern", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyDipolePattern(pub DipolePattern);

#[pymethods]
impl PyDipolePattern {
    #[new]
    fn new(length: PyDistance) -> PyResult<Self> {
        DipolePattern::new(length.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the gain in dBi at the given frequency and pattern angles.
    #[pyo3(signature = (frequency, theta, phi=None))]
    fn gain(&self, frequency: PyFrequency, theta: PyAngle, phi: Option<PyAngle>) -> PyDecibel {
        PyDecibel(
            self.0
                .gain(frequency.0, theta.0, phi.map_or(Angle::ZERO, |p| p.0)),
        )
    }

    /// Returns the peak gain in dBi.
    fn peak_gain(&self, frequency: PyFrequency) -> PyDecibel {
        PyDecibel(self.0.peak_gain(frequency.0))
    }

    fn __eq__(&self, other: &PyDipolePattern) -> bool {
        self.0.length() == other.0.length()
    }

    fn __getnewargs__(&self) -> (PyDistance,) {
        (PyDistance(self.0.length()),)
    }

    fn __repr__(&self) -> String {
        format!(
            "DipolePattern(length={})",
            PyDistance(self.0.length()).__repr__(),
        )
    }
}

// --- Antennas ---

/// An antenna with constant gain.
///
/// Args:
///     gain: Peak gain as Decibel.
#[pyclass(name = "ConstantAntenna", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyConstantAntenna {
    /// The wrapped [`ConstantAntenna`] value.
    pub inner: ConstantAntenna,
}

#[pymethods]
impl PyConstantAntenna {
    #[new]
    fn new(gain: PyDecibel) -> PyResult<Self> {
        Ok(Self {
            inner: ConstantAntenna::new(gain.0)
                .map_err(|err| PyValueError::new_err(err.to_string()))?,
        })
    }

    fn __eq__(&self, other: &PyConstantAntenna) -> bool {
        self.inner.peak_gain() == other.inner.peak_gain()
    }

    fn __getnewargs__(&self) -> (PyDecibel,) {
        (PyDecibel(self.inner.peak_gain()),)
    }

    fn __repr__(&self) -> String {
        format!(
            "ConstantAntenna(gain={})",
            PyDecibel(self.inner.peak_gain()).__repr__(),
        )
    }
}

/// Right-handed antenna coordinate frame expressed in a parent frame.
///
/// Args:
///     boresight: Antenna +Z axis as [x, y, z].
///     reference: Direction used to define the antenna +X axis after projection
///         into the plane perpendicular to boresight.
#[pyclass(name = "AntennaFrame", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone, Copy)]
pub struct PyAntennaFrame(pub AntennaFrame);

#[pymethods]
impl PyAntennaFrame {
    #[new]
    fn new(boresight: [f64; 3], reference: [f64; 3]) -> PyResult<Self> {
        Self::from_boresight_and_reference(boresight, reference)
    }

    /// Creates an antenna frame aligned with the parent frame.
    #[staticmethod]
    fn identity() -> Self {
        Self(AntennaFrame::identity())
    }

    /// Creates an antenna frame from boresight and reference directions.
    #[staticmethod]
    fn from_boresight_and_reference(boresight: [f64; 3], reference: [f64; 3]) -> PyResult<Self> {
        AntennaFrame::from_boresight_and_reference(
            DVec3::from_array(boresight),
            DVec3::from_array(reference),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the antenna-frame +X axis in the parent frame.
    fn x(&self) -> [f64; 3] {
        self.0.x().to_array()
    }

    /// Returns the antenna-frame +Y axis in the parent frame.
    fn y(&self) -> [f64; 3] {
        self.0.y().to_array()
    }

    /// Returns the antenna-frame +Z axis in the parent frame.
    fn z(&self) -> [f64; 3] {
        self.0.z().to_array()
    }

    /// Returns the pattern angles for a parent-frame direction vector.
    fn angles_for(&self, direction: [f64; 3]) -> PyResult<(PyAngle, PyAngle)> {
        self.0
            .angles_for(DVec3::from_array(direction))
            .map(|(theta, phi)| (PyAngle(theta), PyAngle(phi)))
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __eq__(&self, other: &PyAntennaFrame) -> bool {
        self.0 == other.0
    }

    fn __getnewargs__(&self) -> ([f64; 3], [f64; 3]) {
        (self.0.z().to_array(), self.0.x().to_array())
    }

    fn __repr__(&self) -> String {
        let z = self.0.z();
        let x = self.0.x();
        format!(
            "AntennaFrame(boresight=[{}, {}, {}], reference=[{}, {}, {}])",
            repr_f64(z.x),
            repr_f64(z.y),
            repr_f64(z.z),
            repr_f64(x.x),
            repr_f64(x.y),
            repr_f64(x.z),
        )
    }
}

/// An antenna with a physics-based gain pattern and antenna frame.
///
/// Args:
///     pattern: An antenna pattern (ParabolicPattern, GaussianPattern, or DipolePattern).
///     frame: Antenna frame defining the pattern orientation. Defaults to identity.
#[pyclass(
    name = "PatternedAntenna",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyPatternedAntenna(pub PatternedAntenna);

#[pymethods]
impl PyPatternedAntenna {
    #[new]
    #[pyo3(signature = (pattern, frame=None))]
    fn new(pattern: &Bound<'_, PyAny>, frame: Option<&PyAntennaFrame>) -> PyResult<Self> {
        let pattern = extract_antenna_pattern(pattern)?;
        Ok(Self(PatternedAntenna {
            pattern,
            frame: frame.map_or_else(AntennaFrame::identity, |f| f.0),
        }))
    }

    /// Returns the gain in dBi at the given frequency and pattern angles.
    #[pyo3(signature = (frequency, theta, phi=None))]
    fn gain(&self, frequency: PyFrequency, theta: PyAngle, phi: Option<PyAngle>) -> PyDecibel {
        PyDecibel(
            self.0
                .gain(frequency.0, theta.0, phi.map_or(Angle::ZERO, |p| p.0)),
        )
    }

    /// Returns the peak gain in dBi.
    fn peak_gain(&self, frequency: PyFrequency) -> PyDecibel {
        PyDecibel(self.0.peak_gain(frequency.0))
    }

    /// Returns the gain in dBi toward a parent-frame direction vector.
    fn gain_toward(&self, frequency: PyFrequency, direction: [f64; 3]) -> PyResult<PyDecibel> {
        self.0
            .gain_toward(frequency.0, DVec3::from_array(direction))
            .map(PyDecibel)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the half-power beamwidth, or ``None`` when the underlying
    /// pattern does not define one (e.g. ``DipolePattern``, or a
    /// ``ParabolicPattern`` whose diameter is below ~0.51 wavelengths).
    fn beamwidth(&self, frequency: PyFrequency) -> Option<PyAngle> {
        self.0.pattern.beamwidth(frequency.0).map(PyAngle)
    }

    fn __getnewargs__<'py>(&self, py: Python<'py>) -> (Bound<'py, PyAny>, PyAntennaFrame) {
        let pattern = pattern_to_py(py, &self.0.pattern);
        (pattern, PyAntennaFrame(self.0.frame))
    }

    fn __eq__(&self, other: &PyPatternedAntenna) -> bool {
        self.__repr__() == other.__repr__()
    }

    fn __repr__(&self) -> String {
        let pattern_repr = match &self.0.pattern {
            AntennaPattern::Parabolic(p) => format!(
                "ParabolicPattern(diameter={}, efficiency={})",
                PyDistance(p.diameter()).__repr__(),
                repr_f64(p.efficiency()),
            ),
            AntennaPattern::Gaussian(p) => format!(
                "GaussianPattern(diameter={}, efficiency={})",
                PyDistance(p.diameter()).__repr__(),
                repr_f64(p.efficiency()),
            ),
            AntennaPattern::Dipole(p) => {
                format!(
                    "DipolePattern(length={})",
                    PyDistance(p.length()).__repr__()
                )
            }
            &_ => unreachable!("unknown antenna variant"),
        };
        format!(
            "PatternedAntenna(pattern={pattern_repr}, frame={})",
            PyAntennaFrame(self.0.frame).__repr__(),
        )
    }
}

fn extract_antenna_pattern(obj: &Bound<'_, PyAny>) -> PyResult<AntennaPattern> {
    if let Ok(p) = obj.extract::<PyRef<'_, PyParabolicPattern>>() {
        Ok(AntennaPattern::Parabolic(p.0.clone()))
    } else if let Ok(p) = obj.extract::<PyRef<'_, PyGaussianPattern>>() {
        Ok(AntennaPattern::Gaussian(p.0.clone()))
    } else if let Ok(p) = obj.extract::<PyRef<'_, PyDipolePattern>>() {
        Ok(AntennaPattern::Dipole(p.0.clone()))
    } else {
        Err(PyValueError::new_err(
            "expected a ParabolicPattern, GaussianPattern, or DipolePattern",
        ))
    }
}

fn pattern_to_py<'py>(py: Python<'py>, pattern: &AntennaPattern) -> Bound<'py, PyAny> {
    match pattern {
        AntennaPattern::Parabolic(p) => Bound::new(py, PyParabolicPattern(p.clone()))
            .unwrap()
            .into_any(),
        AntennaPattern::Gaussian(p) => Bound::new(py, PyGaussianPattern(p.clone()))
            .unwrap()
            .into_any(),
        AntennaPattern::Dipole(p) => Bound::new(py, PyDipolePattern(p.clone()))
            .unwrap()
            .into_any(),
        _ => unreachable!("unknown antenna variant"),
    }
}

fn build_antenna(obj: &Bound<'_, PyAny>) -> PyResult<Antenna> {
    if let Ok(a) = obj.extract::<PyRef<'_, PyConstantAntenna>>() {
        Ok(Antenna::Constant(a.inner.clone()))
    } else if let Ok(a) = obj.extract::<PyRef<'_, PyPatternedAntenna>>() {
        Ok(Antenna::Patterned(a.0.clone()))
    } else {
        Err(PyValueError::new_err(
            "expected a ConstantAntenna or PatternedAntenna",
        ))
    }
}

fn build_receiver(obj: &Bound<'_, PyAny>) -> PyResult<Receiver> {
    if let Ok(r) = obj.extract::<PyRef<'_, PyNoiseTempReceiver>>() {
        Ok(Receiver::NoiseTemperature(r.0.clone()))
    } else if let Ok(r) = obj.extract::<PyRef<'_, PyCascadeReceiver>>() {
        Ok(Receiver::Cascade(r.0.clone()))
    } else {
        Err(PyValueError::new_err(
            "expected NoiseTempReceiver or CascadeReceiver",
        ))
    }
}

// --- AmplifierTransmitter ---

/// A radio transmitter with an RF power amplifier.
///
/// Args:
///     power: Transmit power.
///     output_back_off: Output back-off as Decibel (default 0 * lox.dB).
#[pyclass(
    name = "AmplifierTransmitter",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyAmplifierTransmitter(pub AmplifierTransmitter);

#[pymethods]
impl PyAmplifierTransmitter {
    #[new]
    #[pyo3(signature = (power, output_back_off=None))]
    fn new(power: PyPower, output_back_off: Option<PyDecibel>) -> PyResult<Self> {
        AmplifierTransmitter::new(
            power.0,
            output_back_off.map_or(Decibel::decibels(0.0), |d| d.0),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Transmit power.
    #[getter]
    fn power(&self) -> PyPower {
        PyPower(self.0.power())
    }

    /// Output back-off.
    #[getter]
    fn output_back_off(&self) -> PyDecibel {
        PyDecibel(self.0.output_back_off())
    }

    fn __eq__(&self, other: &PyAmplifierTransmitter) -> bool {
        self.0.power() == other.0.power() && self.0.output_back_off() == other.0.output_back_off()
    }

    fn __getnewargs__(&self) -> (PyPower, Option<PyDecibel>) {
        (
            PyPower(self.0.power()),
            Some(PyDecibel(self.0.output_back_off())),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "AmplifierTransmitter(power={}, output_back_off={})",
            PyPower(self.0.power()).__repr__(),
            PyDecibel(self.0.output_back_off()).__repr__(),
        )
    }
}

// --- Receivers ---

/// A receiver with a known input-referred noise temperature.
///
/// Args:
///     noise_temperature: Equivalent noise temperature at the receiver input connector.
#[pyclass(
    name = "NoiseTempReceiver",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyNoiseTempReceiver(pub NoiseTempReceiver);

#[pymethods]
impl PyNoiseTempReceiver {
    #[new]
    fn new(noise_temperature: PyTemperature) -> PyResult<Self> {
        NoiseTempReceiver::new(noise_temperature.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Equivalent noise temperature at the receiver input connector.
    #[getter]
    fn noise_temperature(&self) -> PyTemperature {
        PyTemperature(self.0.noise_temperature())
    }

    fn __eq__(&self, other: &PyNoiseTempReceiver) -> bool {
        self.0.noise_temperature() == other.0.noise_temperature()
    }

    fn __getnewargs__(&self) -> (PyTemperature,) {
        (PyTemperature(self.0.noise_temperature()),)
    }

    fn __repr__(&self) -> String {
        format!(
            "NoiseTempReceiver(noise_temperature={})",
            PyTemperature(self.0.noise_temperature()).__repr__(),
        )
    }
}

// --- Noise Stage ---

/// A single stage in an RF receiver chain.
///
/// Args:
///     gain: Stage gain as Decibel.
///     noise_temperature: Stage equivalent noise temperature.
#[pyclass(name = "NoiseStage", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyNoiseStage(pub NoiseStage);

#[pymethods]
impl PyNoiseStage {
    #[new]
    fn new(gain: PyDecibel, noise_temperature: PyTemperature) -> PyResult<Self> {
        NoiseStage::new(gain.0, noise_temperature.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __getnewargs__(&self) -> (PyDecibel, PyTemperature) {
        (
            PyDecibel(self.0.gain()),
            PyTemperature(self.0.noise_temperature()),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "NoiseStage(gain={}, noise_temperature={})",
            PyDecibel(self.0.gain()).__repr__(),
            PyTemperature(self.0.noise_temperature()).__repr__(),
        )
    }
}

// --- Cascade Receiver ---

/// An N-stage cascade receiver using the Friis noise formula.
///
/// Args:
///     stages: Non-empty list of NoiseStage (ordered: LNA first, then downstream).
///     demodulator_loss: Demodulator loss as Decibel (default 0 * lox.dB).
///     implementation_loss: Other implementation losses as Decibel (default 0 * lox.dB).
#[pyclass(name = "CascadeReceiver", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyCascadeReceiver(pub CascadeReceiver);

#[pymethods]
impl PyCascadeReceiver {
    #[new]
    #[pyo3(signature = (stages, demodulator_loss=None, implementation_loss=None))]
    fn new(
        stages: Vec<PyNoiseStage>,
        demodulator_loss: Option<PyDecibel>,
        implementation_loss: Option<PyDecibel>,
    ) -> PyResult<Self> {
        CascadeReceiver::new(
            stages.into_iter().map(|s| s.0).collect(),
            demodulator_loss.map_or(Decibel::decibels(0.0), |d| d.0),
            implementation_loss.map_or(Decibel::decibels(0.0), |d| d.0),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Creates a two-stage model: LNA → receiver (from noise figure).
    #[staticmethod]
    #[pyo3(signature = (lna_gain, lna_noise_temperature, receiver_noise_figure, demodulator_loss=None, implementation_loss=None))]
    fn from_lna_and_noise_figure(
        lna_gain: PyDecibel,
        lna_noise_temperature: PyTemperature,
        receiver_noise_figure: PyDecibel,
        demodulator_loss: Option<PyDecibel>,
        implementation_loss: Option<PyDecibel>,
    ) -> PyResult<Self> {
        CascadeReceiver::from_lna_and_noise_figure(
            lna_gain.0,
            lna_noise_temperature.0,
            receiver_noise_figure.0,
            demodulator_loss.map_or(Decibel::decibels(0.0), |d| d.0),
            implementation_loss.map_or(Decibel::decibels(0.0), |d| d.0),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the chain's equivalent noise temperature referred to its
    /// input connector, via the Friis formula.
    fn chain_noise_temperature(&self) -> PyTemperature {
        PyTemperature(self.0.chain_noise_temperature())
    }

    /// Returns the total RF chain gain in dB.
    fn chain_gain(&self) -> PyDecibel {
        PyDecibel(self.0.chain_gain())
    }

    fn __eq__(&self, other: &PyCascadeReceiver) -> bool {
        self.0.stages().len() == other.0.stages().len()
            && self
                .0
                .stages()
                .iter()
                .zip(other.0.stages().iter())
                .all(|(a, b)| {
                    a.gain() == b.gain() && a.noise_temperature() == b.noise_temperature()
                })
            && self.0.demodulator_loss() == other.0.demodulator_loss()
            && self.0.implementation_loss() == other.0.implementation_loss()
    }

    fn __getnewargs__(&self) -> (Vec<PyNoiseStage>, Option<PyDecibel>, Option<PyDecibel>) {
        (
            self.0
                .stages()
                .iter()
                .map(|s| PyNoiseStage(s.clone()))
                .collect(),
            Some(PyDecibel(self.0.demodulator_loss())),
            Some(PyDecibel(self.0.implementation_loss())),
        )
    }

    fn __repr__(&self) -> String {
        let stages_repr: Vec<String> = self
            .0
            .stages()
            .iter()
            .map(|s| {
                format!(
                    "NoiseStage(gain={}, noise_temperature={})",
                    PyDecibel(s.gain()).__repr__(),
                    PyTemperature(s.noise_temperature()).__repr__(),
                )
            })
            .collect();
        format!(
            "CascadeReceiver(stages=[{}], demodulator_loss={}, implementation_loss={})",
            stages_repr.join(", "),
            PyDecibel(self.0.demodulator_loss()).__repr__(),
            PyDecibel(self.0.implementation_loss()).__repr__(),
        )
    }
}

// --- Channel ---

/// A communication channel: the waveform's occupancy of spectrum.
///
/// Args:
///     symbol_rate: Symbol rate in symbols per second.
///     roll_off: Pulse-shaping roll-off factor (default 0.35).
///     chip_rate: Chip rate for DSSS in chips per second (optional).
#[pyclass(name = "Channel", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyChannel(pub Channel);

fn parse_link_direction(s: &str) -> PyResult<LinkDirection> {
    s.parse().map_err(|e: String| PyValueError::new_err(e))
}

#[pymethods]
impl PyChannel {
    #[new]
    #[pyo3(signature = (symbol_rate, roll_off=0.35, chip_rate=None))]
    fn new(
        symbol_rate: PyFrequency,
        roll_off: f64,
        chip_rate: Option<PyFrequency>,
    ) -> PyResult<Self> {
        let mut builder = Channel::builder(symbol_rate.0).roll_off(roll_off);
        if let Some(chip_rate) = chip_rate {
            builder = builder.chip_rate(chip_rate.0);
        }
        builder
            .build()
            .map(Self)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Symbol rate.
    #[getter]
    fn symbol_rate(&self) -> PyFrequency {
        PyFrequency(self.0.symbol_rate())
    }

    /// Pulse-shaping roll-off factor.
    #[getter]
    fn roll_off(&self) -> f64 {
        self.0.roll_off()
    }

    /// DSSS chip rate, or None for narrowband.
    #[getter]
    fn chip_rate(&self) -> Option<PyFrequency> {
        self.0.chip_rate().map(PyFrequency)
    }

    /// Returns the occupied channel bandwidth.
    fn bandwidth(&self) -> PyFrequency {
        PyFrequency(self.0.bandwidth())
    }

    /// Computes Es/N0 from a given C/N0.
    fn es_n0(&self, c_n0: &PyDecibel) -> PyDecibel {
        PyDecibel(self.0.es_n0(c_n0.0))
    }

    /// Computes C/N from a given C/N0.
    fn c_n(&self, c_n0: &PyDecibel) -> PyDecibel {
        PyDecibel(self.0.c_n(c_n0.0))
    }

    /// Returns the DSSS spreading factor, or None for narrowband.
    fn spreading_factor(&self) -> Option<f64> {
        self.0.spreading_factor()
    }

    /// Returns the DSSS processing gain in dB, or None for narrowband.
    fn processing_gain(&self) -> Option<PyDecibel> {
        self.0.processing_gain().map(PyDecibel)
    }

    fn __eq__(&self, other: &PyChannel) -> bool {
        self.0 == other.0
    }

    fn __getnewargs__(&self) -> (PyFrequency, f64, Option<PyFrequency>) {
        (
            PyFrequency(self.0.symbol_rate()),
            self.0.roll_off(),
            self.0.chip_rate().map(PyFrequency),
        )
    }

    fn __repr__(&self) -> String {
        let chip = self.0.chip_rate().map_or(String::new(), |cr| {
            format!(", chip_rate={}", PyFrequency(cr).__repr__())
        });
        format!(
            "Channel(symbol_rate={}, roll_off={}{})",
            PyFrequency(self.0.symbol_rate()).__repr__(),
            repr_f64(self.0.roll_off()),
            chip
        )
    }
}

// --- ModCod ---

/// A modulation and coding scheme with its performance threshold.
///
/// Constructed from the classic hand-rolled specification — a modulation,
/// an aggregate code rate, and the Eb/N0 required for a target error rate —
/// or taken from a built-in table such as ``ModCod.dvb_s2()``.
///
/// Args:
///     name: Name of the scheme.
///     modulation: Modulation scheme.
///     code_rate: Aggregate code rate in (0, 1].
///     required_eb_n0: Eb/N0 threshold as Decibel.
///     metric: Error metric ("BER", "WER", "FER", or "PER"; default "BER").
///     error_rate: Error rate at the threshold (default 1e-6).
#[pyclass(name = "ModCod", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyModCod(pub ModCod);

fn parse_error_metric(s: &str) -> PyResult<ErrorMetric> {
    match s.to_ascii_uppercase().as_str() {
        "BER" => Ok(ErrorMetric::Ber),
        "WER" => Ok(ErrorMetric::Wer),
        "FER" => Ok(ErrorMetric::Fer),
        "PER" => Ok(ErrorMetric::Per),
        _ => Err(PyValueError::new_err(format!(
            "unknown error metric: '{s}', expected 'BER', 'WER', 'FER', or 'PER'"
        ))),
    }
}

#[pymethods]
impl PyModCod {
    #[new]
    #[pyo3(signature = (name, modulation, code_rate, required_eb_n0, metric="BER", error_rate=1e-6))]
    fn new(
        name: &str,
        modulation: &PyModulation,
        code_rate: f64,
        required_eb_n0: PyDecibel,
        metric: &str,
        error_rate: f64,
    ) -> PyResult<Self> {
        ModCod::from_required_eb_n0(
            name,
            modulation.0,
            code_rate,
            required_eb_n0.0,
            parse_error_metric(metric)?,
            error_rate,
        )
        .map(Self)
        .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Returns the DVB-S2 MODCOD table (normal FECFRAME, no pilots).
    ///
    /// 28 modes from QPSK 1/4 through 32APSK 9/10 with quasi-error-free
    /// thresholds per ETSI EN 302 307-1 Table 13.
    #[staticmethod]
    fn dvb_s2() -> Vec<PyModCod> {
        modcod::dvb_s2().iter().cloned().map(PyModCod).collect()
    }

    /// Selects the highest-efficiency MODCOD that closes at the given Es/N0
    /// with the given margin, or None when none does.
    #[staticmethod]
    fn select(es_n0: PyDecibel, margin: PyDecibel, table: Vec<PyModCod>) -> Option<PyModCod> {
        let table: Vec<ModCod> = table.into_iter().map(|mc| mc.0).collect();
        ModCod::select(es_n0.0, margin.0, &table)
            .cloned()
            .map(PyModCod)
    }

    /// Name of the scheme.
    #[getter]
    fn name(&self) -> String {
        self.0.mode().name().to_owned()
    }

    /// Modulation scheme.
    #[getter]
    fn modulation(&self) -> PyModulation {
        PyModulation(self.0.mode().modulation())
    }

    /// Overall code rate: the product of the coding chain's rates.
    #[getter]
    fn code_rate(&self) -> f64 {
        self.0.mode().code_rate()
    }

    /// The coding chain as (name, rate) tuples in encoding order.
    #[getter]
    fn codes(&self) -> Vec<(String, f64)> {
        self.0
            .mode()
            .codes()
            .iter()
            .map(|c| (c.name().to_owned(), c.rate()))
            .collect()
    }

    /// Information bits per symbol including all coding and framing overhead.
    #[getter]
    fn info_bits_per_symbol(&self) -> f64 {
        self.0.mode().info_bits_per_symbol()
    }

    /// Required Eb/N0 threshold.
    #[getter]
    fn required_eb_n0(&self) -> PyDecibel {
        PyDecibel(self.0.required_eb_n0())
    }

    /// Required Es/N0 threshold.
    #[getter]
    fn required_es_n0(&self) -> PyDecibel {
        PyDecibel(self.0.required_es_n0())
    }

    /// Error metric of the threshold ("BER", "WER", "FER", or "PER").
    #[getter]
    fn metric(&self) -> String {
        self.0.performance().metric().to_string()
    }

    /// Error rate at the threshold.
    #[getter]
    fn error_rate(&self) -> f64 {
        self.0.performance().error_rate()
    }

    /// Source of the mode definition.
    #[getter]
    fn reference(&self) -> String {
        self.0.mode().reference().to_owned()
    }

    /// Returns the information bit rate at the given symbol rate.
    fn information_rate(&self, symbol_rate: PyFrequency) -> PyDataRate {
        PyDataRate(self.0.mode().information_rate(symbol_rate.0))
    }

    fn __eq__(&self, other: &PyModCod) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        format!(
            "ModCod('{}', required_eb_n0={:.2} dB, info_bits_per_symbol={:.3})",
            self.0.mode().name(),
            self.0.required_eb_n0().to_decibels(),
            self.0.mode().info_bits_per_symbol(),
        )
    }
}

/// Builds a [`Pointing`] from mutually exclusive angle/direction arguments.
fn build_pointing(
    angle: Option<PyAngle>,
    direction: Option<[f64; 3]>,
    endpoint: &str,
) -> PyResult<Pointing> {
    match (angle, direction) {
        (Some(_), Some(_)) => {
            let (angle_kwarg, direction_kwarg) = if endpoint.is_empty() {
                ("angle".to_owned(), "direction".to_owned())
            } else {
                (format!("{endpoint}_angle"), format!("{endpoint}_direction"))
            };
            Err(PyValueError::new_err(format!(
                "specify either {angle_kwarg} or {direction_kwarg}, not both"
            )))
        }
        (Some(angle), None) => Ok(Pointing::off_boresight(angle.0)),
        (None, Some(direction)) => Ok(Pointing::Direction(DVec3::from_array(direction))),
        (None, None) => Ok(Pointing::Boresight),
    }
}

// --- Propagation Losses ---

/// Itemized excess propagation losses along a link path, beyond free-space
/// path loss.
#[pyclass(
    name = "PropagationLosses",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyPropagationLosses(pub PropagationLosses);

#[pymethods]
impl PyPropagationLosses {
    /// Creates propagation losses from per-kind values and custom lines.
    ///
    /// Args:
    ///     rain: Rain attenuation as Decibel (optional).
    ///     gaseous: Gaseous absorption as Decibel (optional).
    ///     cloud: Cloud attenuation as Decibel (optional).
    ///     scintillation: Scintillation loss as Decibel (optional).
    ///     depolarization: Depolarization loss as Decibel (optional).
    ///     other: Custom lines as (label, value, absorptive) tuples (optional).
    #[new]
    #[pyo3(signature = (rain=None, gaseous=None, cloud=None, scintillation=None, depolarization=None, other=None))]
    fn new(
        rain: Option<PyDecibel>,
        gaseous: Option<PyDecibel>,
        cloud: Option<PyDecibel>,
        scintillation: Option<PyDecibel>,
        depolarization: Option<PyDecibel>,
        other: Option<Vec<(String, PyDecibel, bool)>>,
    ) -> PyResult<Self> {
        let mut builder = PropagationLosses::builder();
        if let Some(value) = rain {
            builder = builder.rain(value.0);
        }
        if let Some(value) = gaseous {
            builder = builder.gaseous(value.0);
        }
        if let Some(value) = cloud {
            builder = builder.cloud(value.0);
        }
        if let Some(value) = scintillation {
            builder = builder.scintillation(value.0);
        }
        if let Some(value) = depolarization {
            builder = builder.depolarization(value.0);
        }
        for (label, value, absorptive) in other.into_iter().flatten() {
            builder = builder.other(label, value.0, absorptive);
        }
        builder
            .build()
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns zero propagation losses.
    #[staticmethod]
    fn none() -> Self {
        Self(PropagationLosses::none())
    }

    /// Returns the total excess loss.
    fn total(&self) -> PyDecibel {
        PyDecibel(self.0.total())
    }

    /// Returns the absorptive part of the loss — the attenuation that also
    /// raises the receive antenna noise temperature.
    fn absorptive(&self) -> PyDecibel {
        PyDecibel(self.0.absorptive())
    }

    /// The loss lines as (label, value, absorptive) tuples, in insertion order.
    #[getter]
    fn lines(&self) -> Vec<(String, PyDecibel, bool)> {
        self.0
            .lines()
            .iter()
            .map(|line| {
                (
                    line.kind().label().to_owned(),
                    PyDecibel(line.value()),
                    line.kind().is_absorptive(),
                )
            })
            .collect()
    }

    fn __eq__(&self, other: &PyPropagationLosses) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        let lines: Vec<String> = self
            .0
            .lines()
            .iter()
            .map(|line| {
                format!(
                    "({:?}, {}, {})",
                    line.kind().label(),
                    PyDecibel(line.value()).__repr__(),
                    if line.kind().is_absorptive() {
                        "True"
                    } else {
                        "False"
                    }
                )
            })
            .collect();
        format!("PropagationLosses([{}])", lines.join(", "))
    }
}

/// The atmospheric excess losses of an Earth–space path: rain, gaseous,
/// cloud and scintillation.
///
/// The fixed set of elevation-dependent losses tabulated by an
/// `ElevationProfile`.
///
/// Args:
///     rain: Rain attenuation. Defaults to 0 dB.
///     gaseous: Gaseous absorption. Defaults to 0 dB.
///     cloud: Cloud attenuation. Defaults to 0 dB.
///     scintillation: Scintillation loss. Defaults to 0 dB.
///
/// Raises:
///     ValueError: If a value is negative or not finite.
#[pyclass(
    name = "AtmosphericLosses",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyAtmosphericLosses(pub AtmosphericLosses);

#[pymethods]
impl PyAtmosphericLosses {
    #[new]
    #[pyo3(signature = (rain=None, gaseous=None, cloud=None, scintillation=None))]
    fn new(
        rain: Option<PyDecibel>,
        gaseous: Option<PyDecibel>,
        cloud: Option<PyDecibel>,
        scintillation: Option<PyDecibel>,
    ) -> PyResult<Self> {
        let value = |v: Option<PyDecibel>| v.map_or(Decibel::decibels(0.0), |v| v.0);
        AtmosphericLosses::new(
            value(rain),
            value(gaseous),
            value(cloud),
            value(scintillation),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Rain attenuation.
    #[getter]
    fn rain(&self) -> PyDecibel {
        PyDecibel(self.0.rain())
    }

    /// Gaseous absorption.
    #[getter]
    fn gaseous(&self) -> PyDecibel {
        PyDecibel(self.0.gaseous())
    }

    /// Cloud attenuation.
    #[getter]
    fn cloud(&self) -> PyDecibel {
        PyDecibel(self.0.cloud())
    }

    /// Scintillation loss.
    #[getter]
    fn scintillation(&self) -> PyDecibel {
        PyDecibel(self.0.scintillation())
    }

    /// Returns the total atmospheric loss.
    fn total(&self) -> PyDecibel {
        PyDecibel(self.0.total())
    }

    /// Returns the absorptive part — rain, gaseous and cloud — which also
    /// raises the receive antenna noise temperature.
    fn absorptive(&self) -> PyDecibel {
        PyDecibel(self.0.absorptive())
    }

    /// Returns these losses as PropagationLosses with four lines: rain,
    /// gaseous, cloud and scintillation.
    fn to_propagation_losses(&self) -> PyPropagationLosses {
        PyPropagationLosses(self.0.into())
    }

    fn __eq__(&self, other: &PyAtmosphericLosses) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        format!(
            "AtmosphericLosses(rain={}, gaseous={}, cloud={}, scintillation={})",
            self.rain().__repr__(),
            self.gaseous().__repr__(),
            self.cloud().__repr__(),
            self.scintillation().__repr__(),
        )
    }
}

/// Propagation losses of one site at one carrier, as a function of elevation.
///
/// Tabulates `AtmosphericLosses` over a grid of elevations and interpolates
/// between them, linearly in the cosecant of the elevation. Outside the grid
/// the profile holds its end values. A single sample yields an
/// elevation-independent profile.
///
/// Args:
///     carrier: The carrier frequency the profile was computed for.
///     samples: (elevation, losses) pairs. The elevations must be strictly
///         increasing and lie in (0°, 90°].
///
/// Raises:
///     ValueError: If the samples do not form a valid profile.
#[pyclass(
    name = "ElevationProfile",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyElevationProfile(pub ElevationProfile);

#[pymethods]
impl PyElevationProfile {
    #[new]
    fn new(carrier: PyFrequency, samples: Vec<(PyAngle, PyAtmosphericLosses)>) -> PyResult<Self> {
        let samples = samples
            .into_iter()
            .map(|(elevation, losses)| (elevation.0, losses.0))
            .collect();
        ElevationProfile::new(carrier.0, samples)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// The carrier frequency the profile was computed for.
    #[getter]
    fn carrier(&self) -> PyFrequency {
        PyFrequency(self.0.carrier())
    }

    /// The (elevation, losses) samples in increasing elevation.
    #[getter]
    fn samples(&self) -> Vec<(PyAngle, PyAtmosphericLosses)> {
        self.0
            .samples()
            .iter()
            .map(|(elevation, losses)| (PyAngle(*elevation), PyAtmosphericLosses(*losses)))
            .collect()
    }

    /// Returns the losses at the given elevation.
    ///
    /// Args:
    ///     elevation: Elevation angle.
    ///
    /// Returns:
    ///     AtmosphericLosses interpolated between the neighbouring samples.
    fn at(&self, elevation: PyAngle) -> PyAtmosphericLosses {
        PyAtmosphericLosses(self.0.at(elevation.0))
    }

    fn __eq__(&self, other: &PyElevationProfile) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        format!(
            "ElevationProfile({:.3} GHz, {} samples)",
            self.0.carrier().to_gigahertz(),
            self.0.samples().len()
        )
    }
}

/// The elevation-dependent propagation losses of one ground site: one
/// `ElevationProfile` per carrier.
///
/// A link looks its profile up by carrier, within a 1 % tolerance, so a site
/// typically carries one profile for the downlink carrier and one for the
/// uplink carrier.
///
/// Args:
///     profiles: The profiles of the site.
///
/// Raises:
///     ValueError: If two profiles describe carriers within 1 % of each other.
#[pyclass(name = "SitePropagation", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PySitePropagation(pub SitePropagation);

#[pymethods]
impl PySitePropagation {
    #[new]
    fn new(profiles: Vec<PyElevationProfile>) -> PyResult<Self> {
        SitePropagation::new(profiles.into_iter().map(|p| p.0).collect())
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// The profiles of this site.
    #[getter]
    fn profiles(&self) -> Vec<PyElevationProfile> {
        self.0
            .profiles()
            .iter()
            .cloned()
            .map(PyElevationProfile)
            .collect()
    }

    /// Returns the profile describing a carrier.
    ///
    /// Args:
    ///     carrier: Carrier frequency.
    ///
    /// Returns:
    ///     The nearest ElevationProfile within 1 % of the carrier, or None.
    fn for_carrier(&self, carrier: PyFrequency) -> Option<PyElevationProfile> {
        self.0
            .for_carrier(carrier.0)
            .cloned()
            .map(PyElevationProfile)
    }

    fn __eq__(&self, other: &PySitePropagation) -> bool {
        self.0 == other.0
    }

    fn __repr__(&self) -> String {
        let carriers: Vec<String> = self
            .0
            .profiles()
            .iter()
            .map(|p| format!("{:.3} GHz", p.carrier().to_gigahertz()))
            .collect();
        format!("SitePropagation([{}])", carriers.join(", "))
    }
}

fn line_kind_name(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Gain => "gain",
        LineKind::Loss => "loss",
        LineKind::Subtotal => "subtotal",
        LineKind::Total => "total",
        _ => "unknown",
    }
}

fn budget_lines_py(
    lines: Vec<lox_comms::link_budget::BudgetLine>,
) -> Vec<(String, PyDecibel, String)> {
    lines
        .into_iter()
        .map(|l| {
            (
                l.label,
                PyDecibel(l.value),
                line_kind_name(l.kind).to_owned(),
            )
        })
        .collect()
}

// --- Link Budget ---

/// A modulation-agnostic link budget between two link terminals.
#[pyclass(name = "LinkBudget", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyLinkBudget(pub LinkBudget);

#[pymethods]
impl PyLinkBudget {
    /// Computes a modulation-agnostic link budget between two link terminals.
    ///
    /// The carrier must lie inside both terminals' frequency ranges. Each
    /// terminal's pointing is given either as an off-boresight angle or as a
    /// line-of-sight direction vector in the antenna's parent frame; omitting
    /// both assumes ideal (boresight) pointing. All outputs are
    /// bandwidth-free; use ``modulate`` to apply a waveform and MODCOD, or
    /// the ``c_n``/``noise_power`` methods for ad-hoc bandwidths.
    ///
    /// Args:
    ///     tx: The transmit terminal (TxChain or EirpModel).
    ///     rx: The receive terminal (RxChain or GtModel).
    ///     carrier: Carrier frequency.
    ///     range: Slant range as Distance.
    ///     tx_angle: Off-boresight angle at transmitter as Angle (optional).
    ///     rx_angle: Off-boresight angle at receiver as Angle (optional).
    ///     tx_direction: Line-of-sight direction at transmitter as [x, y, z] (optional).
    ///     rx_direction: Line-of-sight direction at receiver as [x, y, z] (optional).
    ///     losses: PropagationLosses (optional, defaults to none).
    ///     link_type: "uplink", "downlink", or "crosslink" (optional). On
    ///         downlinks the budget uses the rain-degraded G/T
    ///         (ITU-R P.618 §8.2).
    #[new]
    #[pyo3(signature = (tx, rx, carrier, range, tx_angle=None, rx_angle=None, tx_direction=None, rx_direction=None, losses=None, link_type=None))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        tx: &Bound<'_, PyAny>,
        rx: &Bound<'_, PyAny>,
        carrier: PyFrequency,
        range: PyDistance,
        tx_angle: Option<PyAngle>,
        rx_angle: Option<PyAngle>,
        tx_direction: Option<[f64; 3]>,
        rx_direction: Option<[f64; 3]>,
        losses: Option<&PyPropagationLosses>,
        link_type: Option<&str>,
    ) -> PyResult<Self> {
        let tx = build_tx_terminal(tx)?;
        let rx = build_rx_terminal(rx)?;
        let tx_pointing = build_pointing(tx_angle, tx_direction, "tx")?;
        let rx_pointing = build_pointing(rx_angle, rx_direction, "rx")?;
        let env_losses = losses
            .map(|l| l.0.clone())
            .unwrap_or_else(PropagationLosses::none);

        let mut builder = LinkConditions::builder(carrier.0, range.0)
            .losses(env_losses)
            .tx_pointing(tx_pointing)
            .rx_pointing(rx_pointing);
        if let Some(link_type) = link_type {
            builder = builder.direction(parse_link_direction(link_type)?);
        }
        let conditions = builder
            .build()
            .map_err(|err| PyValueError::new_err(err.to_string()))?;
        LinkBudget::new(&tx, &rx, &conditions)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Selects and applies the best MODCOD from a table: the
    /// highest-efficiency mode that closes on this channel with the given
    /// design margin (adaptive coding and modulation). The result always
    /// closes; ``None`` means no mode in the table closes.
    ///
    /// Args:
    ///     channel: The waveform the link runs on.
    ///     table: Candidate MODCODs, e.g. ``ModCod.dvb_s2()``.
    ///     design_margin: Margin applied on top of the threshold (default 0 dB).
    #[pyo3(signature = (channel, table, design_margin=None))]
    fn modulate_best(
        &self,
        channel: &PyChannel,
        table: Vec<PyModCod>,
        design_margin: Option<PyDecibel>,
    ) -> Option<PyModulatedLinkBudget> {
        let margin = design_margin.map(|m| m.0).unwrap_or(Decibel::decibels(0.0));
        let table: Vec<ModCod> = table.into_iter().map(|mc| mc.0).collect();
        self.0
            .modulate_best(&channel.0, &table, margin)
            .map(PyModulatedLinkBudget)
    }

    /// Applies a waveform and a MODCOD to this budget.
    ///
    /// Everything bandwidth-dependent derives from the channel.
    ///
    /// Args:
    ///     channel: The waveform the link runs on.
    ///     modcod: The modulation and coding scheme.
    ///     design_margin: Margin applied on top of the threshold (default 0 dB).
    #[pyo3(signature = (channel, modcod, design_margin=None))]
    fn modulate(
        &self,
        channel: &PyChannel,
        modcod: &PyModCod,
        design_margin: Option<PyDecibel>,
    ) -> PyModulatedLinkBudget {
        let margin = design_margin.map(|m| m.0).unwrap_or(Decibel::decibels(0.0));
        PyModulatedLinkBudget(self.0.modulate(&channel.0, &modcod.0, margin))
    }

    /// Slant range.
    #[getter]
    fn slant_range(&self) -> PyDistance {
        PyDistance(self.0.slant_range)
    }

    /// Free-space path loss in dB.
    #[getter]
    fn fspl(&self) -> PyDecibel {
        PyDecibel(self.0.fspl)
    }

    /// EIRP.
    #[getter]
    fn eirp(&self) -> PyPowerLevel {
        PyPowerLevel(self.0.eirp)
    }

    /// Receiver G/T in dB/K under clear-sky conditions.
    #[getter]
    fn gt(&self) -> PyDecibel {
        PyDecibel(self.0.gt)
    }

    /// Rain-degraded receiver G/T in dB/K. ``None`` unless the link is a
    /// downlink with a component receive chain; when present, this is the
    /// value the budget used.
    #[getter]
    fn gt_degraded(&self) -> Option<PyDecibel> {
        self.0.gt_degraded.map(PyDecibel)
    }

    /// Link direction ("uplink", "downlink", or "crosslink"), if specified.
    #[getter]
    fn link_type(&self) -> Option<String> {
        self.0.direction.map(|d| d.to_string())
    }

    /// Carrier-to-noise density ratio in dB·Hz.
    #[getter]
    fn c_n0(&self) -> PyDecibel {
        PyDecibel(self.0.c_n0)
    }

    /// Returns the budget as ordered (label, value, kind) report lines,
    /// where kind is "gain", "loss", "subtotal", or "total". Gains minus
    /// losses equal the C/N0 total exactly.
    fn budget_lines(&self) -> Vec<(String, PyDecibel, String)> {
        budget_lines_py(self.0.budget_lines())
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    /// Returns C/N in dB for the given noise bandwidth.
    fn c_n(&self, bandwidth: PyFrequency) -> PyResult<PyDecibel> {
        self.0
            .c_n(bandwidth.0)
            .map(PyDecibel)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    /// Received carrier power. ``None`` for lumped G/T receivers.
    #[getter]
    fn carrier_rx_power(&self) -> Option<PyPowerLevel> {
        self.0.carrier_rx_power.map(PyPowerLevel)
    }

    /// Returns the noise power for the given bandwidth. ``None`` for
    /// lumped G/T receivers.
    fn noise_power(&self, bandwidth: PyFrequency) -> PyResult<Option<PyPowerLevel>> {
        match self.0.noise_power(bandwidth.0) {
            Ok(power) => Ok(Some(PyPowerLevel(power))),
            Err(LinkBudgetError::AbsolutePowerUnavailable) => Ok(None),
            Err(e) => Err(PyValueError::new_err(e.to_string())),
        }
    }

    /// Link frequency.
    #[getter]
    fn frequency(&self) -> PyFrequency {
        PyFrequency(self.0.frequency)
    }

    fn __repr__(&self) -> String {
        format!(
            "LinkBudget(c_n0={:.2} dB·Hz, eirp={:.2} dBW, gt={:.2} dB/K)",
            self.0.c_n0.to_decibels(),
            self.0.eirp.to_decibel_watts(),
            self.0.gt.to_decibels(),
        )
    }
}

// --- Interference Stats ---

/// Interference statistics for a link with a given interferer power.
#[pyclass(
    name = "InterferenceStats",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyInterferenceStats(pub InterferenceStats);

#[pymethods]
impl PyInterferenceStats {
    /// Interference power.
    #[getter]
    fn interference_power(&self) -> PyPower {
        PyPower(self.0.interference_power)
    }

    /// Carrier-to-noise-plus-interference density ratio in dB·Hz.
    #[getter]
    fn c_n0i0(&self) -> PyDecibel {
        PyDecibel(self.0.c_n0i0)
    }

    /// Eb/(N0+I0) in dB.
    #[getter]
    fn eb_n0i0(&self) -> PyDecibel {
        PyDecibel(self.0.eb_n0i0)
    }

    /// Link margin with interference in dB.
    #[getter]
    fn margin_with_interference(&self) -> PyDecibel {
        PyDecibel(self.0.margin_with_interference)
    }

    fn __repr__(&self) -> String {
        format!(
            "InterferenceStats(interference_power={} W, c_n0i0={:.2} dB·Hz, eb_n0i0={:.2} dB, margin_with_interference={:.2} dB)",
            repr_f64(self.0.interference_power.to_watts()),
            self.0.c_n0i0.to_decibels(),
            self.0.eb_n0i0.to_decibels(),
            self.0.margin_with_interference.to_decibels(),
        )
    }
}

// --- Modulated Link Budget ---

/// Link-budget output with a modulation and coding scheme applied.
#[pyclass(
    name = "ModulatedLinkBudget",
    module = "lox_space",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyModulatedLinkBudget(pub ModulatedLinkBudget);

#[pymethods]
impl PyModulatedLinkBudget {
    /// The underlying modulation-agnostic link budget.
    #[getter]
    fn budget(&self) -> PyLinkBudget {
        PyLinkBudget(self.0.budget.clone())
    }

    /// C/N in dB in the channel's occupied bandwidth.
    #[getter]
    fn c_n(&self) -> PyDecibel {
        PyDecibel(self.0.c_n)
    }

    /// Returns whether the link closes: margin >= 0.
    fn closes(&self) -> bool {
        self.0.closes()
    }

    /// Returns the budget as ordered (label, value, kind) report lines,
    /// extended with C/N, Es/N0, Eb/N0, the MODCOD threshold, the design
    /// margin, and the link margin.
    fn budget_lines(&self) -> Vec<(String, PyDecibel, String)> {
        budget_lines_py(self.0.budget_lines())
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    /// The waveform the link was evaluated on.
    #[getter]
    fn channel(&self) -> PyChannel {
        PyChannel(self.0.channel.clone())
    }

    /// The modulation and coding scheme the link was evaluated against.
    #[getter]
    fn modcod(&self) -> PyModCod {
        PyModCod(self.0.modcod.clone())
    }

    /// Design margin applied on top of the MODCOD threshold.
    #[getter]
    fn design_margin(&self) -> PyDecibel {
        PyDecibel(self.0.design_margin)
    }

    /// Symbol rate from the channel.
    #[getter]
    fn symbol_rate(&self) -> PyFrequency {
        PyFrequency(self.0.symbol_rate())
    }

    /// Information bit rate: symbol rate × info bits per symbol.
    fn information_rate(&self) -> PyDataRate {
        PyDataRate(self.0.information_rate())
    }

    /// Es/N0 (energy per symbol to noise spectral density) in dB.
    #[getter]
    fn es_n0(&self) -> PyDecibel {
        PyDecibel(self.0.es_n0)
    }

    /// Eb/N0 (energy per information bit to noise spectral density) in dB.
    #[getter]
    fn eb_n0(&self) -> PyDecibel {
        PyDecibel(self.0.eb_n0)
    }

    /// Link margin in dB.
    #[getter]
    fn margin(&self) -> PyDecibel {
        PyDecibel(self.0.margin)
    }

    /// Computes interference statistics for a given interferer power.
    fn with_interference(&self, interference_power: PyPower) -> PyResult<PyInterferenceStats> {
        self.0
            .with_interference(interference_power.0)
            .map(PyInterferenceStats)
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    fn __repr__(&self) -> String {
        format!(
            "ModulatedLinkBudget(eb_n0={:.2} dB, margin={:.2} dB)",
            self.0.eb_n0.to_decibels(),
            self.0.margin.to_decibels(),
        )
    }
}

// --- Free functions ---

/// Combines carrier-to-noise contributions in the linear domain:
/// 1/(C/N)_total = sum(1/(C/N)_i).
///
/// Args:
///     contributions: C/N values as Decibel.
#[pyfunction]
pub fn combine_carrier_to_noise(contributions: Vec<PyDecibel>) -> PyDecibel {
    let contributions: Vec<Decibel> = contributions.into_iter().map(|c| c.0).collect();
    PyDecibel(combine_c_n(&contributions))
}

/// Computes the free-space path loss in dB.
///
/// Args:
///     distance: Distance.
///     frequency: Frequency.
///
/// Returns:
///     Free-space path loss as a Decibel value.
#[pyfunction]
pub fn fspl(distance: PyDistance, frequency: PyFrequency) -> PyDecibel {
    PyDecibel(free_space_path_loss(distance.0, frequency.0))
}

/// Computes the frequency overlap factor between a receiver and an interferer.
///
/// Args:
///     rx_freq: Receiver center frequency.
///     rx_bw: Receiver bandwidth.
///     tx_freq: Interferer center frequency.
///     tx_bw: Interferer bandwidth.
///
/// Returns:
///     Overlap factor in [0, 1].
#[pyfunction]
pub fn freq_overlap(
    rx_freq: PyFrequency,
    rx_bw: PyFrequency,
    tx_freq: PyFrequency,
    tx_bw: PyFrequency,
) -> f64 {
    frequency_overlap_factor(rx_freq.0, rx_bw.0, tx_freq.0, tx_bw.0)
}

/// Computes the power flux density in dBW/m²/ref_bw.
///
/// Args:
///     eirp: EIRP as PowerLevel.
///     distance: Distance.
///     occupied_bw: Occupied bandwidth as Frequency.
///     reference_bw: ITU reference bandwidth as Frequency.
///
/// Returns:
///     PFD as Decibel.
#[pyfunction]
pub fn power_flux_density(
    eirp: PyPowerLevel,
    distance: PyDistance,
    occupied_bw: PyFrequency,
    reference_bw: PyFrequency,
) -> PyDecibel {
    PyDecibel(pfd::power_flux_density(
        eirp.0,
        distance.0,
        occupied_bw.0,
        reference_bw.0,
    ))
}

/// A piecewise-linear PFD mask over elevation in dBW/m²/ref_bw.
///
/// The mask is linear in elevation between consecutive breakpoints and constant
/// below the first and above the last.
///
/// Args:
///     nodes: (elevation, value) breakpoints with strictly ascending elevations.
#[pyclass(name = "PfdMask", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyPfdMask(pub pfd::PfdMask);

#[pymethods]
impl PyPfdMask {
    #[new]
    fn new(nodes: Vec<(PyAngle, PyDecibel)>) -> PyResult<Self> {
        pfd::PfdMask::new(
            nodes
                .into_iter()
                .map(|(elevation, value)| (elevation.0, value.0))
                .collect(),
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// The ITU RR Article 21.16 mask shape for a given low-elevation limit.
    ///
    /// Rises from `start` at 5° elevation by 0.5 dB per degree to `start + 10 dB`
    /// at 25° and is constant outside that range.
    #[staticmethod]
    fn art_21_16(start: PyDecibel) -> Self {
        Self(pfd::PfdMask::art_21_16(start.0))
    }

    /// Returns the mask value at the given elevation angle.
    fn value_at(&self, elevation: PyAngle) -> PyDecibel {
        PyDecibel(self.0.value_at(elevation.0))
    }

    /// Returns the mask breakpoints as (elevation, value) tuples.
    fn nodes(&self) -> Vec<(PyAngle, PyDecibel)> {
        self.0
            .nodes()
            .iter()
            .map(|&(elevation, value)| (PyAngle(elevation), PyDecibel(value)))
            .collect()
    }

    fn __eq__(&self, other: &PyPfdMask) -> bool {
        self.0 == other.0
    }

    fn __getnewargs__(&self) -> (Vec<(PyAngle, PyDecibel)>,) {
        (self.nodes(),)
    }

    fn __repr__(&self) -> String {
        let nodes = self
            .0
            .nodes()
            .iter()
            .map(|(elevation, value)| {
                format!(
                    "({}, {})",
                    PyAngle(*elevation).__repr__(),
                    PyDecibel(*value).__repr__()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("PfdMask(nodes=[{nodes}])")
    }
}

/// Computes the slant range from a ground station to a satellite.
///
/// Args:
///     elevation: Elevation angle.
///     earth_radius: Earth radius as Distance.
///     altitude: Satellite altitude as Distance.
///
/// Returns:
///     Slant range as Distance.
#[pyfunction]
pub fn slant_range(
    elevation: PyAngle,
    earth_radius: PyDistance,
    altitude: PyDistance,
) -> PyDistance {
    PyDistance(comms_slant_range(elevation.0, earth_radius.0, altitude.0))
}

// --- Frequency ranges ---

/// A contiguous frequency range with inclusive bounds.
///
/// Args:
///     min: Lower frequency bound.
///     max: Upper frequency bound.
#[pyclass(
    name = "FrequencyRange",
    module = "lox_space",
    frozen,
    eq,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PyFrequencyRange(pub FrequencyRange);

#[pymethods]
impl PyFrequencyRange {
    #[new]
    fn new(min: PyFrequency, max: PyFrequency) -> PyResult<Self> {
        FrequencyRange::new(min.0, max.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Creates a frequency range from wavelength bounds (e.g. optical bands).
    #[staticmethod]
    fn from_wavelengths(min_wavelength: PyDistance, max_wavelength: PyDistance) -> PyResult<Self> {
        FrequencyRange::from_wavelengths(min_wavelength.0, max_wavelength.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Returns the lower frequency bound.
    fn min(&self) -> PyFrequency {
        PyFrequency(self.0.min())
    }

    /// Returns the upper frequency bound.
    fn max(&self) -> PyFrequency {
        PyFrequency(self.0.max())
    }

    /// Returns whether the frequency lies within the range (bounds inclusive).
    fn contains(&self, frequency: PyFrequency) -> bool {
        self.0.contains(frequency.0)
    }

    fn __getnewargs__(&self) -> (PyFrequency, PyFrequency) {
        (self.min(), self.max())
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    fn __repr__(&self) -> String {
        format!(
            "FrequencyRange(min={}, max={})",
            self.min().__repr__(),
            self.max().__repr__(),
        )
    }
}

// --- Link terminals ---

fn antenna_to_py<'py>(py: Python<'py>, antenna: &Antenna) -> Bound<'py, PyAny> {
    match antenna {
        Antenna::Constant(a) => Bound::new(py, PyConstantAntenna { inner: a.clone() })
            .unwrap()
            .into_any(),
        Antenna::Patterned(a) => Bound::new(py, PyPatternedAntenna(a.clone()))
            .unwrap()
            .into_any(),
        _ => unreachable!("unknown antenna variant"),
    }
}

fn receiver_to_py<'py>(py: Python<'py>, receiver: &Receiver) -> Bound<'py, PyAny> {
    match receiver {
        Receiver::NoiseTemperature(r) => Bound::new(py, PyNoiseTempReceiver(r.clone()))
            .unwrap()
            .into_any(),
        Receiver::Cascade(r) => Bound::new(py, PyCascadeReceiver(r.clone()))
            .unwrap()
            .into_any(),
        _ => unreachable!("unknown receiver variant"),
    }
}

fn antenna_repr(antenna: &Antenna) -> String {
    match antenna {
        Antenna::Constant(a) => PyConstantAntenna { inner: a.clone() }.__repr__(),
        Antenna::Patterned(a) => PyPatternedAntenna(a.clone()).__repr__(),
        _ => unreachable!("unknown antenna variant"),
    }
}

fn receiver_repr(receiver: &Receiver) -> String {
    match receiver {
        Receiver::NoiseTemperature(r) => PyNoiseTempReceiver(r.clone()).__repr__(),
        Receiver::Cascade(r) => PyCascadeReceiver(r.clone()).__repr__(),
        _ => unreachable!("unknown receiver variant"),
    }
}

/// Extracts a frequency range from a FrequencyRange or an IEEE letter-band
/// name such as "Ka".
fn build_band(obj: &Bound<'_, PyAny>) -> PyResult<FrequencyRange> {
    if let Ok(range) = obj.extract::<PyFrequencyRange>() {
        Ok(range.0)
    } else if let Ok(name) = obj.extract::<String>() {
        name.parse::<FrequencyBand>()
            .map(FrequencyRange::from)
            .map_err(|_| PyValueError::new_err(format!("unknown frequency band: '{name}'")))
    } else {
        Err(PyValueError::new_err(
            "expected a FrequencyRange or a band name like \"Ka\"",
        ))
    }
}

/// Extracts a transmit terminal from a TxChain or EirpModel.
pub fn build_tx_terminal(obj: &Bound<'_, PyAny>) -> PyResult<TxTerminal> {
    if let Ok(chain) = obj.extract::<PyRef<'_, PyTxChain>>() {
        Ok(TxTerminal::Component(chain.0.clone()))
    } else if let Ok(model) = obj.extract::<PyRef<'_, PyEirpModel>>() {
        Ok(TxTerminal::Lumped(model.0.clone()))
    } else {
        Err(PyValueError::new_err("expected a TxChain or EirpModel"))
    }
}

/// Extracts a receive terminal from an RxChain or GtModel.
pub fn build_rx_terminal(obj: &Bound<'_, PyAny>) -> PyResult<RxTerminal> {
    if let Ok(chain) = obj.extract::<PyRef<'_, PyRxChain>>() {
        Ok(RxTerminal::Component(chain.0.clone()))
    } else if let Ok(model) = obj.extract::<PyRef<'_, PyGtModel>>() {
        Ok(RxTerminal::Lumped(model.0.clone()))
    } else {
        Err(PyValueError::new_err("expected an RxChain or GtModel"))
    }
}

/// Converts a transmit terminal into its Python class (TxChain or EirpModel).
pub fn tx_terminal_to_py<'py>(py: Python<'py>, terminal: &TxTerminal) -> Bound<'py, PyAny> {
    match terminal {
        TxTerminal::Component(chain) => {
            Bound::new(py, PyTxChain(chain.clone())).unwrap().into_any()
        }
        TxTerminal::Lumped(model) => Bound::new(py, PyEirpModel(model.clone()))
            .unwrap()
            .into_any(),
        _ => unreachable!("unknown terminal variant"),
    }
}

/// Converts a receive terminal into its Python class (RxChain or GtModel).
pub fn rx_terminal_to_py<'py>(py: Python<'py>, terminal: &RxTerminal) -> Bound<'py, PyAny> {
    match terminal {
        RxTerminal::Component(chain) => {
            Bound::new(py, PyRxChain(chain.clone())).unwrap().into_any()
        }
        RxTerminal::Lumped(model) => Bound::new(py, PyGtModel(model.clone())).unwrap().into_any(),
        _ => unreachable!("unknown terminal variant"),
    }
}

/// A transmit chain: an antenna fed by a transmitter.
///
/// The feed loss between transmitter output and antenna subtracts from EIRP.
///
/// Args:
///     antenna: ConstantAntenna or PatternedAntenna.
///     transmitter: AmplifierTransmitter.
///     band: Supported frequency range, as a FrequencyRange or an IEEE
///         letter-band name like "Ka".
///     feed_loss: Feed loss as Decibel (default 0 * lox.dB).
#[pyclass(name = "TxChain", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyTxChain(pub TxChain);

#[pymethods]
impl PyTxChain {
    #[new]
    #[pyo3(signature = (antenna, transmitter, band, feed_loss=None))]
    fn new(
        antenna: &Bound<'_, PyAny>,
        transmitter: PyAmplifierTransmitter,
        band: &Bound<'_, PyAny>,
        feed_loss: Option<PyDecibel>,
    ) -> PyResult<Self> {
        TxChain::new(
            build_antenna(antenna)?,
            transmitter.0.clone(),
            feed_loss.map_or(Decibel::decibels(0.0), |d| d.0),
            build_band(band)?,
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Supported frequency range of this chain.
    #[getter]
    fn band(&self) -> PyFrequencyRange {
        PyFrequencyRange(self.0.band())
    }

    /// The antenna radiating this chain.
    #[getter]
    fn antenna<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        antenna_to_py(py, self.0.antenna())
    }

    /// The transmitter driving this chain.
    #[getter]
    fn transmitter(&self) -> PyAmplifierTransmitter {
        PyAmplifierTransmitter(self.0.transmitter().clone())
    }

    /// Feed loss between transmitter output and antenna.
    #[getter]
    fn feed_loss(&self) -> PyDecibel {
        PyDecibel(self.0.feed_loss())
    }

    /// Returns the EIRP at the given carrier and pointing.
    ///
    /// Pointing is given as an off-boresight angle or a line-of-sight
    /// direction vector; omitting both assumes boresight. Raises ValueError
    /// when the carrier lies outside the chain's band.
    #[pyo3(signature = (carrier, angle=None, direction=None))]
    fn eirp_at(
        &self,
        carrier: PyFrequency,
        angle: Option<PyAngle>,
        direction: Option<[f64; 3]>,
    ) -> PyResult<PyPowerLevel> {
        let pointing = build_pointing(angle, direction, "")?;
        self.0
            .eirp_at(carrier.0, pointing)
            .map(PyPowerLevel)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __eq__(&self, other: &PyTxChain) -> bool {
        self.__repr__() == other.__repr__()
    }

    #[allow(clippy::type_complexity)]
    fn __getnewargs__<'py>(
        &self,
        py: Python<'py>,
    ) -> (
        Bound<'py, PyAny>,
        PyAmplifierTransmitter,
        PyFrequencyRange,
        Option<PyDecibel>,
    ) {
        (
            antenna_to_py(py, self.0.antenna()),
            PyAmplifierTransmitter(self.0.transmitter().clone()),
            PyFrequencyRange(self.0.band()),
            Some(PyDecibel(self.0.feed_loss())),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "TxChain(antenna={}, transmitter={}, band={}, feed_loss={})",
            antenna_repr(self.0.antenna()),
            PyAmplifierTransmitter(self.0.transmitter().clone()).__repr__(),
            PyFrequencyRange(self.0.band()).__repr__(),
            PyDecibel(self.0.feed_loss()).__repr__(),
        )
    }
}

/// A receive chain: a receiver fed by an antenna.
///
/// The feed loss between antenna and receiver input is a noise contribution:
/// it is synthesized as a passive attenuator at 290 K ahead of the receiver
/// and referred back to the antenna flange.
///
/// Args:
///     antenna: ConstantAntenna or PatternedAntenna.
///     receiver: NoiseTempReceiver or CascadeReceiver.
///     band: Supported frequency range, as a FrequencyRange or an IEEE
///         letter-band name like "Ka".
///     antenna_noise_temperature: Clear-sky antenna noise temperature at the flange.
///     feed_loss: Feed loss as Decibel (default 0 * lox.dB).
#[pyclass(name = "RxChain", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyRxChain(pub RxChain);

#[pymethods]
impl PyRxChain {
    #[new]
    #[pyo3(signature = (antenna, receiver, band, antenna_noise_temperature, feed_loss=None))]
    fn new(
        antenna: &Bound<'_, PyAny>,
        receiver: &Bound<'_, PyAny>,
        band: &Bound<'_, PyAny>,
        antenna_noise_temperature: PyTemperature,
        feed_loss: Option<PyDecibel>,
    ) -> PyResult<Self> {
        RxChain::new(
            build_antenna(antenna)?,
            build_receiver(receiver)?,
            feed_loss.map_or(Decibel::decibels(0.0), |d| d.0),
            antenna_noise_temperature.0,
            build_band(band)?,
        )
        .map(Self)
        .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Supported frequency range of this chain.
    #[getter]
    fn band(&self) -> PyFrequencyRange {
        PyFrequencyRange(self.0.band())
    }

    /// The antenna feeding this chain.
    #[getter]
    fn antenna<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        antenna_to_py(py, self.0.antenna())
    }

    /// The receiver terminating this chain.
    #[getter]
    fn receiver<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        receiver_to_py(py, self.0.receiver())
    }

    /// Feed loss between antenna and receiver input.
    #[getter]
    fn feed_loss(&self) -> PyDecibel {
        PyDecibel(self.0.feed_loss())
    }

    /// Clear-sky antenna noise temperature at the flange.
    #[getter]
    fn antenna_noise_temperature(&self) -> PyTemperature {
        PyTemperature(self.0.antenna_noise_temperature())
    }

    /// Returns the system noise temperature referred to the antenna flange.
    fn system_noise_temperature(&self) -> PyTemperature {
        PyTemperature(self.0.system_noise_temperature())
    }

    /// Returns the G/T in dB/K at the given carrier and pointing.
    ///
    /// Pointing is given as an off-boresight angle or a line-of-sight
    /// direction vector; omitting both assumes boresight. Raises ValueError
    /// when the carrier lies outside the chain's band.
    #[pyo3(signature = (carrier, angle=None, direction=None))]
    fn gt_at(
        &self,
        carrier: PyFrequency,
        angle: Option<PyAngle>,
        direction: Option<[f64; 3]>,
    ) -> PyResult<PyDecibel> {
        let pointing = build_pointing(angle, direction, "")?;
        self.0
            .gt_at(carrier.0, pointing)
            .map(PyDecibel)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __eq__(&self, other: &PyRxChain) -> bool {
        self.__repr__() == other.__repr__()
    }

    #[allow(clippy::type_complexity)]
    fn __getnewargs__<'py>(
        &self,
        py: Python<'py>,
    ) -> (
        Bound<'py, PyAny>,
        Bound<'py, PyAny>,
        PyFrequencyRange,
        PyTemperature,
        Option<PyDecibel>,
    ) {
        (
            antenna_to_py(py, self.0.antenna()),
            receiver_to_py(py, self.0.receiver()),
            PyFrequencyRange(self.0.band()),
            PyTemperature(self.0.antenna_noise_temperature()),
            Some(PyDecibel(self.0.feed_loss())),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "RxChain(antenna={}, receiver={}, band={}, antenna_noise_temperature={}, feed_loss={})",
            antenna_repr(self.0.antenna()),
            receiver_repr(self.0.receiver()),
            PyFrequencyRange(self.0.band()).__repr__(),
            PyTemperature(self.0.antenna_noise_temperature()).__repr__(),
            PyDecibel(self.0.feed_loss()).__repr__(),
        )
    }
}

/// A lumped transmit terminal: an aggregate EIRP figure over a band.
///
/// Args:
///     band: Frequency range over which the figure applies, as a
///         FrequencyRange or an IEEE letter-band name like "Ka".
///     eirp: Effective isotropic radiated power as PowerLevel.
#[pyclass(name = "EirpModel", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyEirpModel(pub EirpModel);

#[pymethods]
impl PyEirpModel {
    #[new]
    fn new(band: &Bound<'_, PyAny>, eirp: PyPowerLevel) -> PyResult<Self> {
        EirpModel::new(build_band(band)?, eirp.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Frequency range over which the figure applies.
    #[getter]
    fn band(&self) -> PyFrequencyRange {
        PyFrequencyRange(Eirp::band(&self.0))
    }

    /// Effective isotropic radiated power.
    #[getter]
    fn eirp(&self) -> PyPowerLevel {
        PyPowerLevel(self.0.eirp())
    }

    /// Returns the EIRP at the given carrier; the pointing is ignored.
    ///
    /// Raises ValueError when the carrier lies outside the band.
    #[pyo3(signature = (carrier, angle=None, direction=None))]
    fn eirp_at(
        &self,
        carrier: PyFrequency,
        angle: Option<PyAngle>,
        direction: Option<[f64; 3]>,
    ) -> PyResult<PyPowerLevel> {
        let pointing = build_pointing(angle, direction, "")?;
        self.0
            .eirp_at(carrier.0, pointing)
            .map(PyPowerLevel)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __eq__(&self, other: &PyEirpModel) -> bool {
        Eirp::band(&self.0) == Eirp::band(&other.0) && self.0.eirp() == other.0.eirp()
    }

    fn __getnewargs__(&self) -> (PyFrequencyRange, PyPowerLevel) {
        (
            PyFrequencyRange(Eirp::band(&self.0)),
            PyPowerLevel(self.0.eirp()),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "EirpModel(band={}, eirp={})",
            PyFrequencyRange(Eirp::band(&self.0)).__repr__(),
            PyPowerLevel(self.0.eirp()).__repr__(),
        )
    }
}

/// A lumped receive terminal: an aggregate G/T figure over a band.
///
/// The absolute gain and noise temperature are not recoverable from a G/T
/// figure, so links using a GtModel carry no absolute carrier or noise
/// powers.
///
/// Args:
///     band: Frequency range over which the figure applies, as a
///         FrequencyRange or an IEEE letter-band name like "Ka".
///     gt: Gain-to-noise-temperature ratio as Decibel (dB/K).
#[pyclass(name = "GtModel", module = "lox_space", frozen, from_py_object)]
#[derive(Debug, Clone)]
pub struct PyGtModel(pub GtModel);

#[pymethods]
impl PyGtModel {
    #[new]
    fn new(band: &Bound<'_, PyAny>, gt: PyDecibel) -> PyResult<Self> {
        GtModel::new(build_band(band)?, gt.0)
            .map(Self)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// Frequency range over which the figure applies.
    #[getter]
    fn band(&self) -> PyFrequencyRange {
        PyFrequencyRange(GOverT::band(&self.0))
    }

    /// Gain-to-noise-temperature ratio in dB/K.
    #[getter]
    fn gt(&self) -> PyDecibel {
        PyDecibel(self.0.gt())
    }

    /// Returns the G/T in dB/K at the given carrier; the pointing is ignored.
    ///
    /// Raises ValueError when the carrier lies outside the band.
    #[pyo3(signature = (carrier, angle=None, direction=None))]
    fn gt_at(
        &self,
        carrier: PyFrequency,
        angle: Option<PyAngle>,
        direction: Option<[f64; 3]>,
    ) -> PyResult<PyDecibel> {
        let pointing = build_pointing(angle, direction, "")?;
        self.0
            .gt_at(carrier.0, pointing)
            .map(PyDecibel)
            .map_err(|err| PyValueError::new_err(err.to_string()))
    }

    fn __eq__(&self, other: &PyGtModel) -> bool {
        GOverT::band(&self.0) == GOverT::band(&other.0) && self.0.gt() == other.0.gt()
    }

    fn __getnewargs__(&self) -> (PyFrequencyRange, PyDecibel) {
        (
            PyFrequencyRange(GOverT::band(&self.0)),
            PyDecibel(self.0.gt()),
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "GtModel(band={}, gt={})",
            PyFrequencyRange(GOverT::band(&self.0)).__repr__(),
            PyDecibel(self.0.gt()).__repr__(),
        )
    }
}
