// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! XML/Parser.cpp (ParseString, ParseFile). Fehler sind `Err(Meldung)` mit dem Text der
//! `std::runtime_error` des Originals. Die Quelle ist ein Byte-Slice; hinter dem Ende liest jedes
//! `at()` als NUL (std::string_view aus std::string / C-String ist dort NUL-terminiert).

use super::node::XmlNode;
use profile_core::cstr::{at, string_is_equal_ignore_case_n, string_length};
use profile_core::number_parser::strtoul;

fn is_whitespace_or_null(ch: u8) -> bool {
    ch <= 0x20
}

struct Parser<'a> {
    src: &'a [u8],
    position: usize,
    /// `end_tag` als Position/Länge in `src` (Länge 0 = leer)
    end_tag: (usize, usize),
    n_first: bool,
}

impl<'a> Parser<'a> {
    fn new(src: &'a [u8]) -> Self {
        Parser { src, position: 0, end_tag: (0, 0), n_first: true }
    }

    fn peek_char(&self) -> u8 {
        if self.position >= self.src.len() {
            return 0;
        }
        self.src[self.position]
    }

    fn get_next_char(&mut self) -> u8 {
        if self.position >= self.src.len() {
            return 0;
        }
        let c = self.src[self.position];
        self.position += 1;
        c
    }

    fn find_non_white_space(&mut self) -> u8 {
        loop {
            let ch = self.get_next_char();
            if ch == 0 {
                return 0;
            }
            if !is_whitespace_or_null(ch) {
                return ch;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TokenType {
    Text,
    QuotedText,
    TagStart,
    TagEnd,
    CloseTag,
    Equals,
    Declaration,
    ShortHandClose,
    Error,
}

#[derive(Clone, Copy)]
struct NextToken {
    start: usize,
    len: usize,
    ty: TokenType,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Attrib {
    Name,
    Equals,
    Value,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    InsideTag,
    OutsideTag,
}

/// FromXMLString: `None` entspricht `nullptr` (ungültige Entität)
/// `src[start..end]` ist die String-View; wie im Original lesen Vergleiche und strtoul über `end`
/// hinaus weiter in den Puffer.
fn from_xml_string(src: &[u8], start: usize, end: usize) -> Option<Vec<u8>> {
    let mut ss = start;
    let mut d: Vec<u8> = Vec::with_capacity(end - start);
    while ss < end && at(src, ss) != 0 {
        if src[ss] == b'&' {
            ss += 1;
            let rest = &src[ss.min(src.len())..];
            if string_is_equal_ignore_case_n(rest, b"lt;", 3) {
                d.push(b'<');
                ss += 3;
            } else if string_is_equal_ignore_case_n(rest, b"gt;", 3) {
                d.push(b'>');
                ss += 3;
            } else if string_is_equal_ignore_case_n(rest, b"amp;", 4) {
                d.push(b'&');
                ss += 4;
            } else if string_is_equal_ignore_case_n(rest, b"apos;", 5) {
                d.push(b'\'');
                ss += 5;
            } else if string_is_equal_ignore_case_n(rest, b"quot;", 5) {
                d.push(b'"');
                ss += 5;
            } else if at(src, ss) == b'#' {
                // Zahl-Entität
                ss += 1;
                let (v, endptr) = strtoul(src, ss, 10);
                let i = v as u32;
                if endptr == ss || endptr >= end || at(src, endptr) != b';' {
                    return None;
                }
                let mut ch = i as u8;
                if ch == 0 {
                    ch = b' ';
                }
                d.push(ch);
                ss = endptr + 1;
            } else {
                return None;
            }
        } else {
            d.push(src[ss]);
            ss += 1;
        }
    }
    Some(d)
}

/// CompareTagName(cclose, copen): `copen` ist ein Zeiger in die Quelle (läuft bis zum NUL weiter)
fn compare_tag_name(cclose: &[u8], p: &Parser, copen: usize) -> bool {
    let l = string_length(cclose);
    let open = &p.src[copen.min(p.src.len())..];
    if !string_is_equal_ignore_case_n(cclose, open, l) {
        return false;
    }
    let c = at(open, l);
    is_whitespace_or_null(c) || c == b'/' || c == b'<' || c == b'>' || c == b'='
}

fn get_next_token(p: &mut Parser) -> NextToken {
    let mut size: usize = 0;
    let mut is_text = false;
    let mut ty = TokenType::Error;

    let mut ch = p.find_non_white_space();
    if ch == 0 {
        return NextToken { start: 0, len: 0, ty: TokenType::Error };
    }

    let start = p.position - 1;

    match ch {
        b'\'' | b'"' => {
            ty = TokenType::QuotedText;
            let temp_ch = ch;
            let n = p.position;
            size = 1;
            let mut found_match = false;
            loop {
                ch = p.get_next_char();
                if ch == 0 {
                    break;
                }
                size += 1;
                if ch == temp_ch {
                    found_match = true;
                    break;
                }
                if ch == b'<' {
                    break;
                }
            }
            if !found_match {
                p.position = n;
                is_text = true;
            } else if p.find_non_white_space() != 0 {
                p.position -= 1;
            }
        }
        b'=' => {
            size = 1;
            ty = TokenType::Equals;
        }
        b'>' => {
            size = 1;
            ty = TokenType::CloseTag;
        }
        b'<' => {
            let temp_ch = p.peek_char();
            if temp_ch == b'/' {
                p.get_next_char();
                ty = TokenType::TagEnd;
                size = 2;
            } else if temp_ch == b'?' {
                p.get_next_char();
                ty = TokenType::Declaration;
                size = 2;
            } else {
                ty = TokenType::TagStart;
                size = 1;
            }
        }
        b'/' => {
            let temp_ch = p.peek_char();
            if temp_ch == b'>' {
                p.get_next_char();
                ty = TokenType::ShortHandClose;
                size = 2;
            } else {
                is_text = true;
            }
        }
        _ => {
            is_text = true;
        }
    }

    if is_text {
        ty = TokenType::Text;
        size = 1;
        let mut n_exit = false;
        while !n_exit {
            ch = p.get_next_char();
            if ch == 0 {
                break;
            }
            if is_whitespace_or_null(ch) {
                break;
            }
            match ch {
                b'/' => {
                    let temp_ch = p.peek_char();
                    if temp_ch == b'>' {
                        p.position -= 1;
                        n_exit = true;
                    } else {
                        size += 1;
                    }
                }
                b'<' | b'>' | b'=' => {
                    p.position -= 1;
                    n_exit = true;
                }
                _ => {
                    size += 1;
                }
            }
        }
    }

    // string_view::substr klemmt die Länge am Ende der Quelle
    let len = size.min(p.src.len().saturating_sub(start));
    NextToken { start, len, ty }
}

fn strip_right(s: &[u8]) -> &[u8] {
    let mut n = s.len();
    while n > 0 && is_whitespace_or_null(s[n - 1]) {
        n -= 1;
    }
    &s[..n]
}

#[allow(clippy::never_loop)] // Schleifenform 1:1 zu C++
fn parse_xml_element(node: &mut XmlNode, p: &mut Parser) -> Result<(), String> {
    let mut text: Option<usize> = None;
    let mut attrib = Attrib::Name;
    let mut attribute_name: Vec<u8> = Vec::new();

    let mut status = if p.n_first {
        p.n_first = false;
        Status::OutsideTag
    } else {
        Status::InsideTag
    };

    loop {
        let mut token = get_next_token(p);
        if token.ty == TokenType::Error {
            return Ok(());
        }

        match status {
            Status::OutsideTag => match token.ty {
                TokenType::Text | TokenType::QuotedText | TokenType::Equals => {
                    if text.is_none() {
                        text = Some(token.start);
                    }
                }
                TokenType::TagStart | TokenType::Declaration => {
                    let is_declaration = token.ty == TokenType::Declaration;

                    if let Some(t) = text {
                        let unstripped = &p.src[t..token.start];
                        node.add_text(strip_right(unstripped));
                        text = None;
                    }

                    token = get_next_token(p);
                    if token.ty != TokenType::Text {
                        return Err("Missing start tag name".to_string());
                    }

                    let name = p.src[token.start..token.start + token.len].to_vec();
                    node.add_child(&name, is_declaration);
                    let idx = node.children.len() - 1;
                    loop {
                        parse_xml_element(&mut node.children[idx], p)?;

                        if p.end_tag.1 != 0 {
                            if node.is_null() {
                                return Err("Unmatched end tag".to_string());
                            }
                            if compare_tag_name(node.get_name(), p, p.end_tag.0) {
                                p.end_tag = (0, 0);
                            }
                            return Ok(());
                        } else {
                            break;
                        }
                    }
                }
                TokenType::TagEnd => {
                    if let Some(t) = text {
                        let unstripped = &p.src[t..token.start];
                        match from_xml_string(p.src, t, t + strip_right(unstripped).len()) {
                            Some(text2) => node.add_text(&text2),
                            None => return Err("Unexpected token found".to_string()),
                        }
                    }

                    token = get_next_token(p);
                    if token.ty != TokenType::Text {
                        return Err("Missing end tag name".to_string());
                    }

                    if get_next_token(p).ty != TokenType::CloseTag {
                        return Err("Missing end tag name".to_string());
                    }

                    if !compare_tag_name(node.get_name(), p, token.start) {
                        p.end_tag = (token.start, token.len);
                    }

                    return Ok(());
                }
                TokenType::CloseTag | TokenType::ShortHandClose => {
                    return Err("Unexpected token found".to_string());
                }
                TokenType::Error => {}
            },
            Status::InsideTag => match attrib {
                Attrib::Name => match token.ty {
                    TokenType::Text => {
                        attribute_name = p.src[token.start..token.start + token.len].to_vec();
                        attrib = Attrib::Equals;
                    }
                    TokenType::CloseTag => {
                        status = Status::OutsideTag;
                    }
                    TokenType::ShortHandClose => {
                        return Ok(());
                    }
                    TokenType::QuotedText
                    | TokenType::TagStart
                    | TokenType::TagEnd
                    | TokenType::Equals
                    | TokenType::Declaration => {
                        return Err("Unexpected token found".to_string());
                    }
                    TokenType::Error => {}
                },
                Attrib::Equals => match token.ty {
                    TokenType::Text => {
                        node.add_attribute(&std::mem::take(&mut attribute_name), &[]);
                        attribute_name = p.src[token.start..token.start + token.len].to_vec();
                    }
                    TokenType::ShortHandClose | TokenType::CloseTag => {
                        if node.is_declaration() && attribute_name.last() == Some(&b'?') {
                            attribute_name.pop();
                        }

                        if !attribute_name.is_empty() {
                            node.add_attribute(&std::mem::take(&mut attribute_name), &[]);
                        }

                        if token.ty == TokenType::ShortHandClose {
                            return Ok(());
                        }

                        status = Status::OutsideTag;
                    }
                    TokenType::Equals => {
                        attrib = Attrib::Value;
                    }
                    TokenType::QuotedText
                    | TokenType::TagStart
                    | TokenType::TagEnd
                    | TokenType::Declaration => {
                        return Err("Unexpected token found".to_string());
                    }
                    TokenType::Error => {}
                },
                Attrib::Value => match token.ty {
                    TokenType::Text | TokenType::QuotedText => {
                        if node.is_declaration() && token.len > 0 && p.src[token.start + token.len - 1] == b'?' {
                            token.len -= 1;
                        }

                        if token.ty == TokenType::QuotedText {
                            token.start += 1;
                            token.len -= 1;
                            token.len -= 1;
                        }

                        match from_xml_string(p.src, token.start, token.start + token.len) {
                            Some(value) => node.add_attribute(&attribute_name, &value),
                            None => return Err("Unexpected token found".to_string()),
                        }

                        attrib = Attrib::Name;
                    }
                    TokenType::TagStart
                    | TokenType::TagEnd
                    | TokenType::CloseTag
                    | TokenType::ShortHandClose
                    | TokenType::Equals
                    | TokenType::Declaration => {
                        return Err("Unexpected token found".to_string());
                    }
                    TokenType::Error => {}
                },
            },
        }
    }
}

/// XML::ParseString(xml_string)
pub fn parse_string(xml_string: &[u8]) -> Result<XmlNode, String> {
    let mut xnode = XmlNode::null();
    let mut xml = Parser::new(xml_string);

    parse_xml_element(&mut xnode, &mut xml)?;

    // GetRootElement: erster Kindknoten; ist er die XML-Deklaration, dessen erster Kindknoten
    let mut result: Option<XmlNode> = None;
    if let Some(first) = xnode.children.into_iter().next() {
        if first.is_declaration() {
            result = first.children.into_iter().next();
        } else {
            result = Some(first);
        }
    }
    result.ok_or_else(|| "No elements found".to_string())
}

/// XML::ParseFile: ReadTextFile (höchstens 65536 Byte) und ParseString(C-String), also bis zum ersten NUL.
pub fn parse_file_bytes(content: &[u8]) -> Result<XmlNode, String> {
    if content.len() > 65536 {
        return Err("File is too large".to_string());
    }
    let n = string_length(content);
    parse_string(&content[..n])
}
