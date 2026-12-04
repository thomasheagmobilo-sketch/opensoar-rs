// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! XML/DataNode.hpp/.cpp (ConstDataNode, WritableDataNode) und DataNodeXML.hpp/.cpp.
//! Die überladenen `GetAttribute(name, T &value)` heißen `get_attribute_<typ>`; der Rückgabewert ist
//! wie im Original "Attribut vorhanden", `value` bleibt sonst unverändert.

use super::node::XmlNode;
use crate::cfmt::format_g6;
use basis_core::RoughTime;
use basis_core::RoughTimeSpan;
use math_core::Angle;
use profile_core::cstr::{at, string_is_equal_ignore_case};
use profile_core::number_parser::{parse_double, parse_int, strtoul};

pub trait ConstDataNode {
    fn get_name(&self) -> &[u8];
    fn get_child_named(&self, name: &[u8]) -> Option<Box<dyn ConstDataNode + '_>>;
    fn list_children(&self) -> Vec<Box<dyn ConstDataNode + '_>>;
    fn list_children_named(&self, name: &[u8]) -> Vec<Box<dyn ConstDataNode + '_>>;
    fn get_attribute(&self, name: &[u8]) -> Option<&[u8]>;

    fn get_attribute_f64(&self, name: &[u8], value: &mut f64) -> bool {
        match self.get_attribute(name) {
            None => false,
            Some(val) => {
                *value = parse_double(val).0;
                true
            }
        }
    }

    fn get_attribute_angle(&self, name: &[u8], value: &mut Angle) -> bool {
        let mut v = 0.0;
        if self.get_attribute_f64(name, &mut v) {
            *value = Angle::degrees(v);
            true
        } else {
            false
        }
    }

    /// FloatDuration: Sekunden als double
    fn get_attribute_float_duration(&self, name: &[u8], value: &mut f64) -> bool {
        let mut v = 0.0;
        if self.get_attribute_f64(name, &mut v) {
            *value = v;
            true
        } else {
            false
        }
    }

    /// std::chrono::duration<unsigned>
    fn get_attribute_duration_unsigned(&self, name: &[u8], value: &mut u32) -> bool {
        let mut v = 0u32;
        if self.get_attribute_u32(name, &mut v) {
            *value = v;
            true
        } else {
            false
        }
    }

    fn get_attribute_i32(&self, name: &[u8], value: &mut i32) -> bool {
        match self.get_attribute(name) {
            None => false,
            Some(val) => {
                *value = parse_int(val, 10).0;
                true
            }
        }
    }

    /// `value = ParseInt(val)` (int nach unsigned)
    fn get_attribute_u32(&self, name: &[u8], value: &mut u32) -> bool {
        match self.get_attribute(name) {
            None => false,
            Some(val) => {
                *value = parse_int(val, 10).0 as u32;
                true
            }
        }
    }

    fn get_attribute_bool(&self, name: &[u8], value: &mut bool) -> bool {
        match self.get_attribute(name) {
            None => false,
            Some(val) => {
                *value = parse_int(val, 10).0 > 0;
                true
            }
        }
    }

    fn get_attribute_rough_time(&self, name: &[u8]) -> RoughTime {
        let p = match self.get_attribute(name) {
            None => return RoughTime::invalid(),
            Some(p) => p,
        };
        let (hours, endptr) = strtoul(p, 0, 10);
        let hours = hours as u32;
        if endptr == 0 || at(p, endptr) != b':' || hours >= 24 {
            return RoughTime::invalid();
        }
        let start = endptr + 1;
        let (minutes, endptr) = strtoul(p, start, 10);
        let minutes = minutes as u32;
        if endptr == start || at(p, endptr) != 0 || minutes >= 60 {
            return RoughTime::invalid();
        }
        RoughTime::new(hours, minutes)
    }

    fn get_attribute_rough_time_span(&self, start_name: &[u8], end_name: &[u8]) -> RoughTimeSpan {
        RoughTimeSpan::new(self.get_attribute_rough_time(start_name), self.get_attribute_rough_time(end_name))
    }
}

pub trait WritableDataNode {
    fn append_child(&mut self, name: &[u8]) -> Box<dyn WritableDataNode + '_>;
    fn set_attribute(&mut self, name: &[u8], value: &[u8]);

    fn set_attribute_angle(&mut self, name: &[u8], value: Angle) {
        self.set_attribute_f64(name, value.degrees_value());
    }

    /// StaticString<48>::UnsafeFormat("%g")
    fn set_attribute_f64(&mut self, name: &[u8], value: f64) {
        self.set_attribute(name, &format_g6(value));
    }

    fn set_attribute_float_duration(&mut self, name: &[u8], value: f64) {
        self.set_attribute_f64(name, value);
    }

    fn set_attribute_duration_unsigned(&mut self, name: &[u8], value: u32) {
        self.set_attribute_u32(name, value);
    }

    fn set_attribute_i32(&mut self, name: &[u8], value: i32) {
        self.set_attribute(name, value.to_string().as_bytes());
    }

    fn set_attribute_u32(&mut self, name: &[u8], value: u32) {
        self.set_attribute(name, value.to_string().as_bytes());
    }

    fn set_attribute_bool(&mut self, name: &[u8], value: bool) {
        self.set_attribute(name, (value as i32).to_string().as_bytes());
    }

    /// No-op bei ungültiger Zeit; sonst "%02u:%02u"
    fn set_attribute_rough_time(&mut self, name: &[u8], value: RoughTime) {
        if !value.is_valid() {
            return;
        }
        let s = format!("{:02}:{:02}", value.get_hour(), value.get_minute());
        self.set_attribute(name, s.as_bytes());
    }
}

/// ConstDataNodeXML
pub struct ConstDataNodeXml<'a> {
    node: &'a XmlNode,
}

impl<'a> ConstDataNodeXml<'a> {
    pub fn new(node: &'a XmlNode) -> Self {
        ConstDataNodeXml { node }
    }
}

impl<'a> ConstDataNode for ConstDataNodeXml<'a> {
    fn get_name(&self) -> &[u8] {
        self.node.get_name()
    }

    fn get_child_named(&self, name: &[u8]) -> Option<Box<dyn ConstDataNode + '_>> {
        let child = self.node.get_child_node(name)?;
        Some(Box::new(ConstDataNodeXml::new(child)))
    }

    fn list_children(&self) -> Vec<Box<dyn ConstDataNode + '_>> {
        self.node.children().iter().map(|i| Box::new(ConstDataNodeXml::new(i)) as Box<dyn ConstDataNode + '_>).collect()
    }

    fn list_children_named(&self, name: &[u8]) -> Vec<Box<dyn ConstDataNode + '_>> {
        self.node
            .children()
            .iter()
            .filter(|i| string_is_equal_ignore_case(i.get_name(), name))
            .map(|i| Box::new(ConstDataNodeXml::new(i)) as Box<dyn ConstDataNode + '_>)
            .collect()
    }

    fn get_attribute(&self, name: &[u8]) -> Option<&[u8]> {
        self.node.get_attribute(name)
    }
}

/// WritableDataNodeXML
pub struct WritableDataNodeXml<'a> {
    node: &'a mut XmlNode,
}

impl<'a> WritableDataNodeXml<'a> {
    pub fn new(node: &'a mut XmlNode) -> Self {
        WritableDataNodeXml { node }
    }
}

impl<'a> WritableDataNode for WritableDataNodeXml<'a> {
    fn append_child(&mut self, name: &[u8]) -> Box<dyn WritableDataNode + '_> {
        Box::new(WritableDataNodeXml::new(self.node.add_child(profile_core::cstr::c_str(name), false)))
    }

    fn set_attribute(&mut self, name: &[u8], value: &[u8]) {
        self.node.add_attribute(profile_core::cstr::c_str(name), profile_core::cstr::c_str(value));
    }
}

