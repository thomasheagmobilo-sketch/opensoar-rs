// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Entspricht den `DeviceRegister`-Einträgen: Name -> neues Gerät (CreateOnPort ohne Port).
use crate::Device;

pub fn create(kat: &str) -> Option<Box<dyn Device>> {
    Some(match kat {
        "westerboer" => Box::new(crate::westerboer::WesterboerDevice),
        "vaulter" => Box::new(crate::vaulter::VaulterDevice),
        "eye" => Box::new(crate::eye::EyeDevice),
        "b50" => Box::new(crate::b50::B50Device),
        "zander" => Box::new(crate::zander::ZanderDevice),
        "cprobe" => Box::new(crate::cprobe::CProbeDevice),
        "flymaster" => Box::new(crate::flymaster::FlymasterF1Device),
        "ilec" => Box::new(crate::ilec::IlecDevice),
        "posigraph" => Box::new(crate::posigraph::PgDevice),
        "thermalexpress" => Box::new(crate::thermalexpress::ThermalExpressDevice),
        "leonardo" => Box::new(crate::leonardo::LeonardoDevice),
        "ew" => Box::new(crate::ew_microrecorder::EwMicroRecorderDevice),
        "altair" => Box::new(crate::altair_pro::AltairProDevice),
        "acd" => Box::new(crate::acd::AcdDevice),
        "openvario" => Box::new(crate::openvario::OpenVarioDevice),
        "larus" => Box::new(crate::larus::LarusDevice),
        "levil" => Box::new(crate::levil::LevilDevice::default()),
        "condor" => Box::new(crate::condor::CondorDevice::new(true)),
        "condor3" => Box::new(crate::condor::CondorDevice::new(false)),
        "flynet" => Box::new(crate::flynet::FlyNetDevice::new()),
        "xcvario" => Box::new(crate::xcvario::XvcDevice::new()),
        "flytec" => Box::new(crate::flytec::FlytecDevice::new()),
        "xctracer" => Box::new(crate::xctracer::XcTracerDevice::new()),
        "vega" => Box::new(crate::vega::VegaDevice::default()),
        "bluefly" => Box::new(crate::bluefly::BlueFlyDevice::new()),
        "flarm" => Box::new(crate::flarm::FlarmDevice::new(Box::leak(Box::new(crate::port::NullPort)))),
        "generic" => Box::new(crate::generic::GenericDevice),
        "eos" => Box::new(crate::lx_eos::LxEosDevice::default()),
        _ => return None,
    })
}
