// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! XML/Writer.cpp: XMLNode::Serialise / SerialiseInner. Die Ausgabe landet in einem Byte-Puffer
//! (statt BufferedOutputStream).

use super::node::XmlNode;

const INDENTCHAR: u8 = b'\t';

fn write_xml_char(os: &mut Vec<u8>, ch: u8) {
    match ch {
        b'<' => os.extend_from_slice(b"&lt;"),
        b'>' => os.extend_from_slice(b"&gt;"),
        b'&' => os.extend_from_slice(b"&amp;"),
        b'\'' => os.extend_from_slice(b"&apos;"),
        b'"' => os.extend_from_slice(b"&quot;"),
        _ => {
            let c = if ch <= 0x20 { b' ' } else { ch };
            os.push(c);
        }
    }
}

fn write_xml_string(os: &mut Vec<u8>, source: &[u8]) {
    for &ch in source {
        write_xml_char(os, ch);
    }
}

fn write_indent(os: &mut Vec<u8>, mut n: u32) {
    while n > 0 {
        n -= 1;
        os.push(INDENTCHAR);
    }
}

impl XmlNode {
    fn serialise_inner(&self, os: &mut Vec<u8>, format: i32) {
        let mut has_children = false;

        // Ohne Namen ist es der Kopfknoten.
        if !self.name.is_empty() {
            let cb: u32 = if format == -1 { 0 } else { format as u32 };

            write_indent(os, cb);
            os.push(b'<');
            if self.is_declaration {
                os.push(b'?');
            }
            os.extend_from_slice(&self.name);

            for i in &self.attributes {
                os.push(b' ');
                os.extend_from_slice(&i.name);
                os.push(b'=');
                os.push(b'"');
                write_xml_string(os, &i.value);
                os.push(b'"');
            }

            has_children = self.has_children();
            if self.is_declaration {
                os.push(b'?');
                os.push(b'>');
                if format != -1 {
                    os.push(b'\n');
                }
            } else if has_children {
                os.push(b'>');
                if format != -1 {
                    os.push(b'\n');
                }
            }
        }

        let mut child_format: i32 = -1;
        if format != -1 {
            if !self.name.is_empty() {
                child_format = format + 1;
            } else {
                child_format = format;
            }
        }

        for i in &self.children {
            i.serialise_inner(os, child_format);
        }

        if !self.text.is_empty() {
            if format != -1 {
                write_indent(os, (format + 1) as u32);
                write_xml_string(os, &self.text);
                os.push(b'\n');
            } else {
                write_xml_string(os, &self.text);
            }
        }

        if !self.name.is_empty() && !self.is_declaration {
            if has_children {
                if format != -1 {
                    write_indent(os, format as u32);
                }
                os.extend_from_slice(b"</");
                os.extend_from_slice(&self.name);
                os.push(b'>');
            } else {
                os.extend_from_slice(b"/>");
            }

            if format != -1 {
                os.push(b'\n');
            }
        }
    }

    /// XMLNode::Serialise(os, format)
    pub fn serialise(&self, os: &mut Vec<u8>, format: bool) {
        self.serialise_inner(os, if format { 0 } else { -1 });
    }
}
