//! `var_dump`, `print_r` and `var_export`, which show objects of the
//! program with their hidden properties.

use phera_bytecode::Visibility;

use super::array::{WordArray, WordKey};
use super::classes::is;
use super::convert::DEEPEST;
use super::heap::Payload;
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

/// One entry of an array or object to show.
struct Entry {
    key: WordKey,
    value: WordVal,
    /// Who may see a property, and for a private one its class.
    visibility: Visibility,
    declaring: u32,
}

impl WordVm<'_> {
    /// The entries of an array, or every property of an object.
    fn entries(&self, value: WordVal) -> Vec<Entry> {
        let public = |(key, value)| Entry {
            key,
            value,
            visibility: Visibility::Public,
            declaring: 0,
        };
        if !value.is_object() {
            let array = self.heap.array_ref(value);
            return array
                .into_iter()
                .flat_map(WordArray::iter)
                .map(public)
                .collect();
        }
        let object = self.heap.object(value);
        let class = &self.classes[object.class as usize];
        // An untyped property that was unset is gone; a typed one is shown as
        // uninitialized.
        let present = class
            .properties
            .iter()
            .zip(&object.slots)
            .filter(|(property, value)| !value.is_undef() || property.ty.is_some());
        let declared = present.map(|(property, &value)| Entry {
            key: self.heap.strings.name_key(property.name),
            value,
            visibility: property.visibility,
            declaring: property.declaring,
        });
        let dynamic = object
            .dynamic
            .iter()
            .flat_map(|array| array.iter())
            .map(public);
        declared.chain(dynamic).collect()
    }

    fn object_header(&self, value: WordVal) -> (String, bool) {
        let object = self.heap.object(value);
        let class = &self.classes[object.class as usize];
        let supported = !class.is(is::CLOSURE) && matches!(object.payload, Payload::None);
        (class.display.clone(), supported)
    }

    pub(super) fn var_dump(&mut self, value: WordVal) -> Res {
        let mut text = Vec::new();
        let mut open = std::mem::take(&mut self.shown);
        let depth = open.len();
        let result = self.dump(value, 0, &mut open, &mut text);
        open.truncate(depth);
        self.shown = open;
        self.output.append(&mut text);
        result
    }

    /// What `var_dump` and `print_r` show of a value: for an object with
    /// `__debugInfo`, the array that answers. The caller owns that array.
    fn shown_entries(&mut self, value: WordVal) -> Res<(Vec<Entry>, WordVal)> {
        let method = value.is_object().then(|| {
            let class = &self.classes[self.heap.object(value).class as usize];
            let name = self.heap.strings.find_interned(b"__debuginfo")?;
            class.methods.get(&name).copied()
        });
        let Some(method) = method.flatten() else {
            return Ok((self.entries(value), WordVal::UNDEF));
        };
        let info = match self.call_magic(method, value, &[]) {
            Ok(info) => info,
            Err(Unwind::Throw) => return self.unsupported("an exception in __debugInfo"),
            Err(error) => return Err(error),
        };
        let info = self.referent_of(info)?;
        if !info.is_array() && !info.is_null() {
            self.drop_quietly(info);
            let line = self.line_of(self.frames.len() - 1);
            return self.fatal("__debuginfo() must return an array".into(), line);
        }
        let entries = self.entries(info);
        let hidden = entries.iter().any(|entry| {
            let name = entry.key.as_string();
            name.is_some_and(|name| self.heap.strings.bytes(name).first() == Some(&0))
        });
        if hidden {
            self.drop_quietly(info);
            return self.unsupported("a property of another visibility from __debugInfo");
        }
        Ok((entries, info))
    }

    fn dump(
        &mut self,
        value: WordVal,
        indent: usize,
        open: &mut Vec<WordVal>,
        out: &mut Vec<u8>,
    ) -> Res {
        let pad = " ".repeat(indent);
        let shared = value.is_ref() && self.heap.count(value) > 1;
        let value = self.heap.deref(value);
        let recursive = value.is_rc() && open.contains(&value);
        let mark = if shared && !recursive { "&" } else { "" };
        out.extend_from_slice(format!("{pad}{mark}").as_bytes());
        if value.is_string() {
            let bytes = self.heap.strings.bytes(value);
            out.extend_from_slice(format!("string({}) \"", bytes.len()).as_bytes());
            out.extend_from_slice(&bytes);
            out.extend_from_slice(b"\"\n");
            return Ok(());
        }
        if !value.is_array() && !value.is_object() {
            let text = match value {
                WordVal::TRUE => "bool(true)".to_owned(),
                WordVal::FALSE => "bool(false)".to_owned(),
                value if value.is_float() => {
                    format!("float({})", phera_value::float_repr(value.as_float()))
                }
                value => match self.heap.as_int(value) {
                    Some(integer) => format!("int({integer})"),
                    None if value.is_unset() => "NULL".to_owned(),
                    None => return self.unsupported("var_dump of a resource"),
                },
            };
            out.extend_from_slice(text.as_bytes());
            out.push(b'\n');
            return Ok(());
        }
        if recursive {
            out.extend_from_slice(b"*RECURSION*\n");
            return Ok(());
        }
        // `__debugInfo` can print.
        self.output.append(out);
        open.push(value);
        let (entries, info) = self.shown_entries(value)?;
        if value.is_object() {
            let (class, supported) = self.object_header(value);
            if !supported {
                return self.unsupported("var_dump of a built-in object");
            }
            let shown = entries
                .iter()
                .filter(|entry| !entry.value.is_undef())
                .count();
            let id = value.handle() + 1;
            out.extend_from_slice(format!("object({class})#{id} ({shown}) {{\n").as_bytes());
        } else {
            out.extend_from_slice(format!("array({}) {{\n", entries.len()).as_bytes());
        }
        for entry in entries {
            out.extend_from_slice(format!("{pad}  [").as_bytes());
            match entry.key.as_string() {
                Some(name) => {
                    out.push(b'"');
                    out.extend_from_slice(&self.heap.strings.bytes(name));
                    out.push(b'"');
                }
                None => {
                    let key = entry.key.as_int().unwrap_or_default();
                    out.extend_from_slice(key.to_string().as_bytes());
                }
            }
            match entry.visibility {
                Visibility::Public => {}
                Visibility::Protected => out.extend_from_slice(b":protected"),
                Visibility::Private => {
                    let class = &self.classes[entry.declaring as usize].display;
                    out.extend_from_slice(format!(":\"{class}\":private").as_bytes());
                }
            }
            out.extend_from_slice(b"]=>\n");
            if entry.value.is_undef() {
                let ty = self.uninitialized_type(value, entry.key);
                out.extend_from_slice(format!("{pad}  uninitialized({ty})\n").as_bytes());
                continue;
            }
            self.dump(entry.value, indent + 2, open, out)?;
        }
        open.pop();
        self.drop_quietly(info);
        out.extend_from_slice(format!("{pad}}}\n").as_bytes());
        Ok(())
    }

    /// The declared type of a property without a value yet.
    fn uninitialized_type(&self, object: WordVal, key: WordKey) -> String {
        let class = &self.classes[self.heap.object(object).class as usize];
        key.as_string()
            .and_then(|name| class.slots.get(&name))
            .and_then(|&slot| class.properties[slot as usize].ty)
            .map_or("mixed".to_owned(), |ty| {
                self.type_display(ty, class.properties[0].declaring)
            })
    }

    /// `print_r($value, true)`.
    pub(super) fn print_r(&mut self, value: WordVal) -> Res<Vec<u8>> {
        let mut out = Vec::new();
        self.print_nested(value, 0, &mut Vec::new(), &mut out)?;
        Ok(out)
    }

    fn print_nested(
        &mut self,
        value: WordVal,
        indent: usize,
        open: &mut Vec<WordVal>,
        out: &mut Vec<u8>,
    ) -> Res {
        let value = self.heap.deref(value);
        if value.is_float() {
            // Without the warning that a conversion of NAN gives.
            out.extend_from_slice(
                phera_value::float_to_string_precision14(value.as_float()).as_bytes(),
            );
            return Ok(());
        }
        if !value.is_array() && !value.is_object() {
            let text = self.to_string_value(value)?;
            out.extend_from_slice(&self.heap.strings.bytes(text));
            return self.release(text);
        }
        if value.is_object() {
            let (class, supported) = self.object_header(value);
            if !supported {
                return self.unsupported("print_r of a built-in object");
            }
            out.extend_from_slice(format!("{class} Object\n").as_bytes());
        } else {
            out.extend_from_slice(b"Array\n");
        }
        if value.is_rc() && open.contains(&value) {
            out.extend_from_slice(b" *RECURSION*");
            return Ok(());
        }
        open.push(value);
        let (entries, info) = self.shown_entries(value)?;
        let pad = " ".repeat(indent);
        out.extend_from_slice(format!("{pad}(\n").as_bytes());
        for entry in entries {
            if entry.value.is_undef() {
                continue;
            }
            out.extend_from_slice(format!("{pad}    [").as_bytes());
            match entry.key.as_string() {
                Some(name) => out.extend_from_slice(&self.heap.strings.bytes(name)),
                None => {
                    let key = entry.key.as_int().unwrap_or_default();
                    out.extend_from_slice(key.to_string().as_bytes());
                }
            }
            match entry.visibility {
                Visibility::Public => {}
                Visibility::Protected => out.extend_from_slice(b":protected"),
                Visibility::Private => {
                    let class = &self.classes[entry.declaring as usize].display;
                    out.extend_from_slice(format!(":{class}:private").as_bytes());
                }
            }
            out.extend_from_slice(b"] => ");
            self.print_nested(entry.value, indent + 8, open, out)?;
            out.push(b'\n');
        }
        open.pop();
        self.drop_quietly(info);
        out.extend_from_slice(format!("{pad})\n").as_bytes());
        Ok(())
    }

    /// `var_export($value, true)`.
    pub(super) fn var_export(&mut self, value: WordVal) -> Res<Vec<u8>> {
        let mut out = Vec::new();
        self.export(value, 0, &mut out)?;
        Ok(out)
    }

    fn export(&mut self, value: WordVal, indent: usize, out: &mut Vec<u8>) -> Res {
        let value = self.heap.deref(value);
        if value.is_string() {
            let bytes = self.heap.strings.bytes(value);
            if bytes.contains(&0) {
                return self.unsupported("var_export of a string with a null byte");
            }
            out.push(b'\'');
            for &byte in bytes.iter() {
                if matches!(byte, b'\'' | b'\\') {
                    out.push(b'\\');
                }
                out.push(byte);
            }
            out.push(b'\'');
            return Ok(());
        }
        if indent > 2 * DEEPEST as usize {
            return self.unsupported("var_export of values nested this deep");
        }
        if !value.is_array() && !value.is_object() {
            let text = match value {
                WordVal::TRUE => "true".to_owned(),
                WordVal::FALSE => "false".to_owned(),
                value if value.is_float() => {
                    let text = phera_value::float_repr(value.as_float());
                    let whole = value.as_float().is_finite() && !text.contains(['.', 'E']);
                    if whole { text + ".0" } else { text }
                }
                value => match self.heap.as_int(value) {
                    Some(i64::MIN) => "-9223372036854775807-1".to_owned(),
                    Some(integer) => integer.to_string(),
                    None => "NULL".to_owned(),
                },
            };
            out.extend_from_slice(text.as_bytes());
            return Ok(());
        }
        let pad = " ".repeat(indent);
        let (close, inner) = if value.is_object() {
            let (class, supported) = self.object_header(value);
            if !supported {
                return self.unsupported("var_export of a built-in object");
            }
            if indent > 0 {
                out.extend_from_slice(format!("\n{pad}").as_bytes());
            }
            if class == "stdClass" {
                out.extend_from_slice(b"(object) array(\n");
                (")", "   ")
            } else {
                out.extend_from_slice(format!("\\{class}::__set_state(array(\n").as_bytes());
                ("))", "   ")
            }
        } else {
            if indent > 0 {
                out.extend_from_slice(format!("\n{pad}").as_bytes());
            }
            out.extend_from_slice(b"array (\n");
            (")", "  ")
        };
        for entry in self.entries(value) {
            if entry.value.is_undef() {
                continue;
            }
            out.extend_from_slice(format!("{pad}{inner}").as_bytes());
            match entry.key.as_string() {
                Some(name) => self.export(name, 0, out)?,
                None => {
                    let key = entry.key.as_int().unwrap_or_default();
                    out.extend_from_slice(key.to_string().as_bytes());
                }
            }
            out.extend_from_slice(b" => ");
            self.export(entry.value, indent + 2, out)?;
            out.extend_from_slice(b",\n");
        }
        out.extend_from_slice(format!("{pad}{close}").as_bytes());
        Ok(())
    }
}
