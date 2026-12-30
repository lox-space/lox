// SPDX-FileCopyrightText: 2025 Helge Eichhorn <git@helgeeichhorn.de>
//
// SPDX-License-Identifier: MPL-2.0

//! Default rotation provider (no EOP data).

use std::convert::Infallible;

use lox_time::{
    Time, TimeDelta,
    offsets::{DefaultOffsetProvider, OffsetProvider},
    time_scales::{ContinuousTimeScale, Tai, Ut1},
};

use crate::{
    iers::{Corrections, ReferenceSystem, polar_motion::PoleCoords},
    rotations::RotationProvider,
};

/// Default rotation provider with no EOP data (zero corrections, zero polar motion).
#[derive(Copy, Clone, Debug)]
pub struct DefaultRotationProvider;

impl OffsetProvider for DefaultRotationProvider {
    type Error = Infallible;

    fn tai_to_ut1(&self, tai: Time<Tai>) -> Result<TimeDelta, Self::Error> {
        DefaultOffsetProvider.tai_to_ut1(tai)
    }

    fn ut1_to_tai(&self, ut1: Time<Ut1>) -> Result<TimeDelta, Self::Error> {
        DefaultOffsetProvider.ut1_to_tai(ut1)
    }
}

impl<T> RotationProvider<T> for DefaultRotationProvider
where
    T: ContinuousTimeScale,
{
    type EopError = Infallible;

    fn corrections(
        &self,
        _time: Time<T>,
        _sys: ReferenceSystem,
    ) -> Result<Corrections, Self::EopError> {
        Ok(Corrections::default())
    }

    fn pole_coords(&self, _time: Time<T>) -> Result<PoleCoords, Self::EopError> {
        Ok(PoleCoords::default())
    }
}
