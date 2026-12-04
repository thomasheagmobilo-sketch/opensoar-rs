// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

use crate::ordered::task_factory_type::TaskFactoryType;
use crate::route_config::RoutePlannerConfig;
use engine_glide::GlideSettings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AbortTaskMode {
    SIMPLE = 0,
    TASK = 1,
    HOME = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct SectorDefaults {
    pub start_type: crate::ordered::task_point_factory_type::TaskPointFactoryType,
    pub start_radius: f64,
    pub turnpoint_type: crate::ordered::task_point_factory_type::TaskPointFactoryType,
    pub turnpoint_radius: f64,
    pub finish_type: crate::ordered::task_point_factory_type::TaskPointFactoryType,
    pub finish_radius: f64,
}

impl SectorDefaults {
    pub fn set_defaults(&mut self) {
        use crate::ordered::task_point_factory_type::TaskPointFactoryType as T;
        self.start_type = T::START_CYLINDER;
        self.start_radius = 1000.0;
        self.turnpoint_type = T::AST_CYLINDER;
        self.turnpoint_radius = 500.0;
        self.finish_type = T::FINISH_CYLINDER;
        self.finish_radius = 1000.0;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TaskStartMargins {
    pub max_speed_margin: f64,
    pub max_height_margin: u32,
}

impl TaskStartMargins {
    pub fn set_defaults(&mut self) {
        self.max_speed_margin = 0.0;
        self.max_height_margin = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AutoMCMode {
    FINALGLIDE = 0,
    CLIMBAVERAGE = 1,
    BOTH = 2,
}

#[derive(Clone, Debug)]
pub struct TaskBehaviour {
    pub glide: GlideSettings,
    pub optimise_targets_range: bool,
    pub optimise_targets_bearing: bool,
    pub optimise_targets_margin: f64,
    pub auto_mc: bool,
    pub auto_mc_mode: AutoMCMode,
    pub calc_cruise_efficiency: bool,
    pub calc_effective_mc: bool,
    pub calc_glide_required: bool,
    pub goto_nonlandable: bool,
    pub risk_gamma: f64,
    pub safety_mc: f64,
    pub safety_height_arrival: f64,
    pub task_type_default: TaskFactoryType,
    pub start_margins: TaskStartMargins,
    pub sector_defaults: SectorDefaults,
    pub ordered_defaults: crate::ordered::settings::OrderedTaskSettings,
    pub abort_task_mode: AbortTaskMode,
    pub route_planner: RoutePlannerConfig,
}

impl TaskBehaviour {
    pub fn default_values() -> Self {
        let mut s = Self {
            glide: GlideSettings::new(),
            optimise_targets_range: true,
            optimise_targets_bearing: true,
            optimise_targets_margin: 300.0,
            auto_mc: false,
            auto_mc_mode: AutoMCMode::CLIMBAVERAGE,
            calc_cruise_efficiency: true,
            calc_effective_mc: true,
            calc_glide_required: true,
            goto_nonlandable: true,
            risk_gamma: 0.0,
            safety_mc: 0.5,
            safety_height_arrival: 300.0,
            task_type_default: TaskFactoryType::RACING,
            start_margins: TaskStartMargins {
                max_speed_margin: 0.0,
                max_height_margin: 0,
            },
            sector_defaults: SectorDefaults {
                start_type: crate::ordered::task_point_factory_type::TaskPointFactoryType::START_SECTOR,
                start_radius: 0.0,
                turnpoint_type: crate::ordered::task_point_factory_type::TaskPointFactoryType::START_SECTOR,
                turnpoint_radius: 0.0,
                finish_type: crate::ordered::task_point_factory_type::TaskPointFactoryType::START_SECTOR,
                finish_radius: 0.0,
            },
            ordered_defaults: crate::ordered::settings::OrderedTaskSettings::default_values(),
            abort_task_mode: AbortTaskMode::SIMPLE,
            route_planner: RoutePlannerConfig::default_values(),
        };
        s.sector_defaults.set_defaults();
        s
    }

    pub fn set_defaults(&mut self) {
        self.glide.set_defaults();
        self.optimise_targets_range = true;
        self.optimise_targets_bearing = true;
        self.optimise_targets_margin = 300.0;
        self.auto_mc = false;
        self.auto_mc_mode = AutoMCMode::CLIMBAVERAGE;
        self.calc_cruise_efficiency = true;
        self.calc_effective_mc = true;
        self.calc_glide_required = true;
        self.goto_nonlandable = true;
        self.risk_gamma = 0.0;
        self.safety_mc = 0.5;
        self.safety_height_arrival = 300.0;
        self.task_type_default = TaskFactoryType::RACING;
        self.start_margins.set_defaults();
        self.sector_defaults.set_defaults();
        self.ordered_defaults.set_defaults();
        self.route_planner.set_defaults();
        self.abort_task_mode = AbortTaskMode::SIMPLE;
    }

    pub fn is_auto_mc_final_glide_enabled(&self) -> bool {
        self.auto_mc && self.auto_mc_mode != AutoMCMode::CLIMBAVERAGE
    }

    pub fn is_auto_mc_cruise_enabled(&self) -> bool {
        self.auto_mc && self.auto_mc_mode != AutoMCMode::FINALGLIDE
    }
}

impl Default for TaskBehaviour {
    fn default() -> Self {
        Self::default_values()
    }
}
