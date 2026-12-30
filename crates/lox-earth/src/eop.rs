// SPDX-FileCopyrightText: 2025 Helge Eichhorn <git@helgeeichhorn.de>
//
// SPDX-License-Identifier: MPL-2.0

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use csv::{ByteRecord, ReaderBuilder};
use lox_core::math::series::{InterpolationType, Series, SeriesError};
use lox_core::time::constants::{SECONDS_BETWEEN_MJD_AND_J2000, SECONDS_PER_DAY};
use lox_core::units::Angle;
use lox_frames::iers::{Corrections, polar_motion::PoleCoords};
use lox_io::spice::lsk::LeapSecondsKernel;
use lox_time::{
    Time, TimeDelta,
    julian_dates::JulianDate,
    time_scales::{Tai, Ut1},
    utc::{
        Utc, UtcError,
        leap_seconds::{DefaultLeapSecondsProvider, LeapSecondsProvider},
        transformations::ToUtc,
    },
};
use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Deserialize)]
struct EopRecord {
    #[serde(rename = "MJD")]
    modified_julian_date: f64,
    #[serde(rename = "Year")]
    year: i64,
    #[serde(rename = "Month")]
    month: u8,
    #[serde(rename = "Day")]
    day: u8,
    x_pole: Option<f64>,
    y_pole: Option<f64>,
    #[serde(rename = "UT1-UTC")]
    delta_ut1_utc: Option<f64>,
    #[serde(rename = "dPsi")]
    dpsi: Option<f64>,
    #[serde(rename = "dEpsilon")]
    deps: Option<f64>,
    #[serde(rename = "dX")]
    dx: Option<f64>,
    #[serde(rename = "dY")]
    dy: Option<f64>,
}

impl EopRecord {
    fn merge(mut self, other: &Self) -> Self {
        self.dpsi = self.dpsi.or(other.dpsi);
        self.deps = self.deps.or(other.deps);
        self.dx = self.dx.or(other.dx);
        self.dy = self.dy.or(other.dy);
        self
    }
}

/// Errors that can occur when parsing EOP data files.
#[derive(Debug, Error)]
pub enum EopParserError {
    /// CSV parsing error.
    #[error("{0}")]
    Csv(String),
    /// No input files were provided.
    #[error("either a 'finals.all.csv' or a 'finals2000A.all.csv' file needs to be provided")]
    NoFiles,
    /// Column lengths do not match.
    #[error("mismatched dimensions for columns '{0} (n={1})' and '{2} (n={3})'")]
    DimensionMismatch(String, usize, String, usize),
    /// UTC conversion error.
    #[error(transparent)]
    Utc(#[from] UtcError),
    /// Interpolation series error.
    #[error(transparent)]
    Series(#[from] SeriesError),
}

impl From<csv::Error> for EopParserError {
    fn from(err: csv::Error) -> Self {
        EopParserError::Csv(err.to_string())
    }
}

/// Builder for parsing IERS EOP CSV files into an [`EopProvider`].
#[derive(Default)]
pub struct EopParser {
    paths: (Option<PathBuf>, Option<PathBuf>),
    lsk: Option<LeapSecondsKernel>,
}

impl EopParser {
    /// Creates a new parser with no files configured.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a single EOP CSV file path.
    pub fn from_path(mut self, path: impl AsRef<Path>) -> Self {
        self.paths = (Some(path.as_ref().to_owned()), None);
        self
    }

    /// Sets two EOP CSV file paths (IAU 1980 and IAU 2000).
    pub fn from_paths(mut self, path1: impl AsRef<Path>, path2: impl AsRef<Path>) -> Self {
        self.paths = (
            Some(path1.as_ref().to_owned()),
            Some(path2.as_ref().to_owned()),
        );
        self
    }

    /// Configures a leap seconds kernel for UTC conversion.
    pub fn with_leap_seconds_kernel(mut self, lsp: LeapSecondsKernel) -> Self {
        self.lsk = Some(lsp);
        self
    }

    /// Parses the configured files and returns an [`EopProvider`].
    pub fn parse(self) -> Result<EopProvider, EopParserError> {
        let n = if let Some(iau1980) = self.paths.0.as_ref() {
            let mut reader = ReaderBuilder::new().delimiter(b';').from_path(iau1980)?;
            reader.records().count()
        } else {
            return Err(EopParserError::NoFiles);
        };

        let mut j2000: Vec<f64> = Vec::with_capacity(n);
        let mut delta_ut1_tai: Vec<f64> = Vec::with_capacity(n);
        let mut x_pole: Vec<f64> = Vec::with_capacity(n);
        let mut y_pole: Vec<f64> = Vec::with_capacity(n);
        let mut dpsi: Vec<f64> = Vec::with_capacity(n);
        let mut deps: Vec<f64> = Vec::with_capacity(n);
        let mut dx: Vec<f64> = Vec::with_capacity(n);
        let mut dy: Vec<f64> = Vec::with_capacity(n);

        // The EOP from the IERS are split into two different files based on the two IAU conventions for some reason.
        // Both files have the same header and identical data except that the columns for the IAU1980 parameters are
        // only populated in `finals.all.csv` and the columns for the IAU2000 parameters are only populated in
        // `finals2000A.all.csv`.
        // We do not want to force the user to provide both files if they do not need them. At the same time, we want
        // to parse both files in one pass if they are present to avoid looping over tens of thousands of lines
        // multiple time.
        // I have not been able to fulfil both requirements and make the compiler happy without pretending that there
        // are always two files. In case the user provided two files, we parse both files and merge the records.
        // If we have only one file, we still parse it twice and record merging is a no-op.
        let mut rdr1 = ReaderBuilder::new()
            .delimiter(b';')
            .from_path(self.paths.0.as_ref().unwrap())?;
        let mut rdr2 = ReaderBuilder::new()
            .delimiter(b';')
            .from_path(self.paths.1.as_ref().or(self.paths.0.as_ref()).unwrap())?;

        let mut raw1 = ByteRecord::new();
        let mut raw2 = ByteRecord::new();
        let headers = rdr1.byte_headers()?.clone();

        while rdr1.read_byte_record(&mut raw1)? && rdr2.read_byte_record(&mut raw2)? {
            let r1: EopRecord = raw1.deserialize(Some(&headers))?;
            let r2: EopRecord = raw2.deserialize(Some(&headers))?;
            let r = r1.merge(&r2);

            j2000.push(
                r.modified_julian_date * SECONDS_PER_DAY as f64
                    - SECONDS_BETWEEN_MJD_AND_J2000 as f64,
            );

            if let Some(delta_ut1_utc) = r.delta_ut1_utc {
                let utc = Utc::builder().with_ymd(r.year, r.month, r.day).build()?;
                let delta_tai_utc = self
                    .lsk
                    .as_ref()
                    .map(|lsp| lsp.delta_utc_tai(utc))
                    .unwrap_or_else(|| DefaultLeapSecondsProvider.delta_utc_tai(utc));
                delta_ut1_tai.push(delta_ut1_utc + delta_tai_utc.as_seconds_f64())
            }

            if let (Some(xp), Some(yp)) = (r.x_pole, r.y_pole) {
                x_pole.push(xp);
                y_pole.push(yp);
            }

            if let (Some(d_psi), Some(d_eps)) = (r.dpsi, r.deps) {
                dpsi.push(d_psi);
                deps.push(d_eps);
            }

            if let (Some(d_x), Some(d_y)) = (r.dx, r.dy) {
                dx.push(d_x);
                dy.push(d_y);
            }
        }

        let n = x_pole.len();
        let npn = dpsi.len().max(dx.len());

        let index: Arc<[f64]> = Arc::from(&j2000[0..n]);
        let np_index: Arc<[f64]> = Arc::from(&j2000[0..npn]);

        Ok(EopProvider {
            polar_motion: (
                Series::try_new(index.clone(), x_pole, InterpolationType::CubicSpline)?,
                Series::try_new(index.clone(), y_pole, InterpolationType::CubicSpline)?,
            ),
            delta_ut1_tai: Series::try_new(
                index.clone(),
                delta_ut1_tai,
                InterpolationType::CubicSpline,
            )?,
            nut_prec: NutPrecCorrections {
                iau1980: if !dpsi.is_empty() {
                    Some((
                        Series::try_new(np_index.clone(), dpsi, InterpolationType::CubicSpline)?,
                        Series::try_new(np_index.clone(), deps, InterpolationType::CubicSpline)?,
                    ))
                } else {
                    None
                },
                iau2000: if !dx.is_empty() {
                    Some((
                        Series::try_new(np_index.clone(), dx, InterpolationType::CubicSpline)?,
                        Series::try_new(np_index.clone(), dy, InterpolationType::CubicSpline)?,
                    ))
                } else {
                    None
                },
            },
            lsk: self.lsk.clone(),
        })
    }
}

/// Errors returned by [`EopProvider`] queries.
#[derive(Debug, Error)]
pub enum EopProviderError {
    /// Time-scale offset conversion failed.
    #[error("offset error: {0}")]
    Offset(String),
    /// The queried epoch lies outside the data range (single value).
    #[error("value was extrapolated")]
    ExtrapolatedValue(f64),
    /// The queried epoch lies outside the data range (pair of values).
    #[error("values were extrapolated")]
    ExtrapolatedValues(f64, f64),
    /// No IAU 1980 nutation/precession data was loaded.
    #[error("no 'finals.all.csv' file was loaded")]
    MissingIau1980,
    /// No IAU 2000 nutation/precession data was loaded.
    #[error("no 'finals2000A.all.csv' file was loaded")]
    MissingIau2000,
}

#[derive(Debug, Clone)]
struct NutPrecCorrections {
    iau1980: Option<(Series, Series)>,
    iau2000: Option<(Series, Series)>,
}

/// Interpolates Earth orientation parameters from parsed IERS data.
#[derive(Debug)]
pub struct EopProvider {
    polar_motion: (Series, Series),
    delta_ut1_tai: Series,
    nut_prec: NutPrecCorrections,
    lsk: Option<LeapSecondsKernel>,
}

impl EopProvider {
    /// Returns the pole coordinates at the given epoch.
    pub fn polar_motion<T: ToUtc>(&self, t: T) -> Result<PoleCoords, EopProviderError> {
        let t = t.to_utc().seconds_since_j2000();
        let xp = self.polar_motion.0.interpolate(t);
        let yp = self.polar_motion.1.interpolate(t);
        let (min, _) = self.polar_motion.0.first();
        let (max, _) = self.polar_motion.0.last();
        if t < min || t > max {
            return Err(EopProviderError::ExtrapolatedValues(xp, yp));
        }
        Ok(PoleCoords {
            xp: Angle::arcseconds(xp),
            yp: Angle::arcseconds(yp),
        })
    }

    /// Returns the IAU 1980 nutation/precession corrections at the given epoch.
    pub fn nutation_precession_iau1980<T: ToUtc>(
        &self,
        t: T,
    ) -> Result<Corrections, EopProviderError> {
        let Some(nut_prec) = &self.nut_prec.iau1980 else {
            return Err(EopProviderError::MissingIau1980);
        };
        let t = t.to_utc().seconds_since_j2000();
        let dpsi = nut_prec.0.interpolate(t);
        let deps = nut_prec.1.interpolate(t);
        let (min, _) = nut_prec.0.first();
        let (max, _) = nut_prec.0.last();
        if t < min || t > max {
            return Err(EopProviderError::ExtrapolatedValues(dpsi, deps));
        }
        Ok(Corrections(
            Angle::arcseconds(dpsi * 1e-3),
            Angle::arcseconds(deps * 1e-3),
        ))
    }

    /// Returns the IAU 2000 nutation/precession corrections at the given epoch.
    pub fn nutation_precession_iau2000<T: ToUtc>(
        &self,
        t: T,
    ) -> Result<Corrections, EopProviderError> {
        let Some(nut_prec) = &self.nut_prec.iau2000 else {
            return Err(EopProviderError::MissingIau2000);
        };
        let t = t.to_utc().seconds_since_j2000();
        let dx = nut_prec.0.interpolate(t);
        let dy = nut_prec.1.interpolate(t);
        let (min, _) = nut_prec.0.first();
        let (max, _) = nut_prec.0.last();
        if t < min || t > max {
            return Err(EopProviderError::ExtrapolatedValues(dx, dy));
        }
        Ok(Corrections(
            Angle::arcseconds(dx * 1e-3),
            Angle::arcseconds(dy * 1e-3),
        ))
    }

    /// Returns the UT1-TAI offset for the given TAI epoch.
    pub fn tai_to_ut1(&self, tai: Time<Tai>) -> Result<TimeDelta, EopProviderError> {
        let seconds = tai.to_delta().as_seconds_f64();
        let (t0, _) = self.delta_ut1_tai.first();
        let (tn, _) = self.delta_ut1_tai.last();
        let val = self.delta_ut1_tai.interpolate(seconds);
        if seconds < t0 || seconds > tn {
            return Err(EopProviderError::ExtrapolatedValue(val));
        }
        Ok(TimeDelta::from_seconds_f64(val))
    }

    /// Returns the TAI-UT1 offset for the given UT1 epoch.
    pub fn ut1_to_tai(&self, ut1: Time<Ut1>) -> Result<TimeDelta, EopProviderError> {
        let seconds = ut1.to_delta().as_seconds_f64();
        let (t0, _) = self.delta_ut1_tai.first();
        let (tn, _) = self.delta_ut1_tai.last();
        // Use the UT1 offset as an initial guess even though the table is based on TAI
        let mut val = self.delta_ut1_tai.interpolate(seconds);
        // Interpolate again with the adjusted offsets
        for _ in 0..2 {
            val = self.delta_ut1_tai.interpolate(seconds - val);
        }
        if seconds < t0 || seconds > tn {
            return Err(EopProviderError::ExtrapolatedValue(val));
        }
        Ok(-TimeDelta::from_seconds_f64(val))
    }

    /// Returns the leap seconds kernel, if one was configured.
    pub fn get_lsk(&self) -> Option<&LeapSecondsKernel> {
        self.lsk.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use lox_test_utils::data_file;
    use lox_time::{Time, time_scales::Tai};

    use super::*;

    #[test]
    #[should_panic(expected = "NoFiles")]
    fn test_eop_parser_no_files() {
        EopParser::new().parse().unwrap();
    }

    #[test]
    #[should_panic(expected = "MissingIau2000")]
    fn test_eop_provider_missing_iau2000() {
        let t: Time<Tai> = Time::default();
        let eop = EopParser::new()
            .from_path(data_file("iers/finals.all.csv"))
            .parse()
            .unwrap();
        eop.nutation_precession_iau2000(t).unwrap();
    }

    #[test]
    #[should_panic(expected = "MissingIau1980")]
    fn test_eop_provider_missing_iau1980() {
        let t: Time<Tai> = Time::default();
        let eop = EopParser::new()
            .from_path(data_file("iers/finals2000A.all.csv"))
            .parse()
            .unwrap();
        eop.nutation_precession_iau1980(t).unwrap();
    }
}
