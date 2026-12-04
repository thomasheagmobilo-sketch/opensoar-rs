// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! XML/Node.hpp + Node.cpp (XMLNode). Attribute liegen wie in der `std::forward_list` des Originals:
//! `AddAttribute` ruft `emplace_front`, die zuletzt hinzugefügte Eigenschaft steht also vorn.

use profile_core::cstr::{c_str, string_is_equal_ignore_case};

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: Vec<u8>,
    pub value: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct XmlNode {
    pub(crate) name: Vec<u8>,
    pub(crate) is_declaration: bool,
    pub(crate) children: Vec<XmlNode>,
    pub(crate) text: Vec<u8>,
    /// Reihenfolge wie `std::forward_list` (vorn = zuletzt hinzugefügt)
    pub(crate) attributes: Vec<Attribute>,
}

impl XmlNode {
    fn new(name: &[u8], is_declaration: bool) -> Self {
        XmlNode {
            name: name.to_vec(),
            is_declaration,
            children: Vec::new(),
            text: Vec::new(),
            attributes: Vec::new(),
        }
    }

    /// XMLNode::Null()
    pub fn null() -> Self {
        Self::new(&[], false)
    }

    /// XMLNode::CreateRoot(const char *name)
    pub fn create_root(name: &[u8]) -> Self {
        Self::new(c_str(name), false)
    }

    pub fn is_null(&self) -> bool {
        self.name.is_empty()
    }

    /// GetName(): `name.c_str()`
    pub fn get_name(&self) -> &[u8] {
        c_str(&self.name)
    }

    pub fn raw_name(&self) -> &[u8] {
        &self.name
    }

    pub fn children(&self) -> &[XmlNode] {
        &self.children
    }

    pub fn children_mut(&mut self) -> &mut Vec<XmlNode> {
        &mut self.children
    }

    pub fn text(&self) -> &[u8] {
        &self.text
    }

    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    pub fn has_children(&self) -> bool {
        !self.children.is_empty() || !self.text.is_empty()
    }

    pub fn get_first_child(&self) -> Option<&XmlNode> {
        self.children.first()
    }

    /// GetChildNode(name): erster Kindknoten mit gleichem Namen (ohne Groß/Klein)
    pub fn get_child_node(&self, name: &[u8]) -> Option<&XmlNode> {
        self.children.iter().find(|i| string_is_equal_ignore_case(i.get_name(), name))
    }

    /// GetAttribute(name): Wert als C-String
    pub fn get_attribute(&self, name: &[u8]) -> Option<&[u8]> {
        self.attributes
            .iter()
            .find(|i| string_is_equal_ignore_case(c_str(&i.name), name))
            .map(|i| c_str(&i.value))
    }

    pub fn is_declaration(&self) -> bool {
        self.is_declaration
    }

    /// AddChild(name, is_declaration): neuer Kindknoten am Ende, Rückgabe der Position
    pub fn add_child(&mut self, name: &[u8], is_declaration: bool) -> &mut XmlNode {
        self.children.push(XmlNode::new(name, is_declaration));
        self.children.last_mut().unwrap()
    }

    /// AddAttribute: `emplace_front`
    pub fn add_attribute(&mut self, name: &[u8], value: &[u8]) {
        self.attributes.insert(0, Attribute { name: name.to_vec(), value: value.to_vec() });
    }

    /// AddText: `text.append(value)`
    pub fn add_text(&mut self, value: &[u8]) {
        self.text.extend_from_slice(value);
    }
}
