//! Small S3 control documents only. Object data never goes through XML.
use crate::{Error, Result, transport::Reply};
use quick_xml::{Reader, escape::resolve_xml_entity, events::Event};

#[derive(Default)]
pub struct Node {
    pub name: String,
    pub text: String,
    pub children: Vec<Node>,
}

impl Node {
    pub fn field(&self, name: &str) -> Option<&str> {
        self.children
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.text.as_str())
    }
    pub fn required(&self, name: &str) -> Result<&str> {
        self.field(name)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::new("InvalidResponse", format!("Missing {name}")))
    }
}

fn malformed() -> Error {
    Error::new("InvalidResponse", "Invalid S3 XML response")
}

pub fn parse(body: &[u8]) -> Result<Node> {
    let mut reader = Reader::from_reader(body);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = vec![Node::default()];
    let mut nodes = 0;
    loop {
        let current = stack.last_mut().ok_or_else(malformed)?;
        match reader.read_event().map_err(|_| malformed())? {
            Event::Start(e) => {
                nodes += 1;
                if stack.len() > 16 || nodes > 50_000 {
                    return Err(malformed());
                }
                stack.push(Node {
                    name: e.local_name().as_ref().into(),
                    ..Node::default()
                });
            }
            Event::End(_) => {
                let node = stack.pop().ok_or_else(malformed)?;
                stack.last_mut().ok_or_else(malformed)?.children.push(node);
            }
            Event::Text(e) => current.text.push_str(&e),
            Event::CData(e) => current.text.push_str(&e),
            Event::GeneralRef(e) => {
                if let Some(ch) = e.resolve_char_ref().map_err(|_| malformed())? {
                    current.text.push(ch)
                } else {
                    current
                        .text
                        .push_str(resolve_xml_entity(&e).ok_or_else(malformed)?)
                }
            }
            Event::Eof => break,
            Event::DocType(_) => return Err(malformed()),
            _ => {}
        }
    }
    if stack.len() != 1 || stack[0].children.len() != 1 || !stack[0].text.trim().is_empty() {
        return Err(malformed());
    }
    stack[0].children.pop().ok_or_else(malformed)
}

pub fn result(reply: &Reply, expected: &str) -> Result<Node> {
    let root = parse(&reply.body)?;
    // CopyObject and CompleteMultipartUpload may start a 200 response
    // before the service knows whether the operation succeeded.
    if root.name == "Error" {
        return Err(reply.failure());
    }
    if root.name != expected {
        return Err(malformed());
    }
    Ok(root)
}

pub fn escape(text: &str) -> String {
    quick_xml::escape::escape(text).replace('\r', "&#13;")
}
