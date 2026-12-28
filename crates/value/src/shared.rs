//! PHP payloads share an ownership layout. Other runtime data keeps its
//! existing pointer type and never participates in value refcounting.

use crate::string::StringData;
use crate::{InternedStr, Object, PhpArray, Resource, Value};
use phera_value_repr::{Family, Kind, Payload, TaggedWord};
use std::cell::RefCell;

/// Type family fixing the payload associated with each PHP value tag.
pub struct Php;

impl Family for Php {
    type Interned = InternedStr;
    type String = StringData;
    type Array = PhpArray;
    type Object = Object;
    type Resource = Resource;
    type Reference = RefCell<Value>;
}

/// One strong owner of a PHP payload, with the kind carried by its type.
pub type Shared<T> = phera_value_repr::Shared<Php, T>;
/// A weak observer of a PHP allocation.
pub type WeakValue<T> = phera_value_repr::Weak<Php, T>;

impl Payload<Php> for StringData {
    const KIND: Kind<Php, Self> = TaggedWord::STRING;
}
impl Payload<Php> for PhpArray {
    const KIND: Kind<Php, Self> = TaggedWord::ARRAY;
}
impl Payload<Php> for Object {
    const KIND: Kind<Php, Self> = TaggedWord::OBJECT;
}
impl Payload<Php> for Resource {
    const KIND: Kind<Php, Self> = TaggedWord::RESOURCE;
}
impl Payload<Php> for RefCell<Value> {
    const KIND: Kind<Php, Self> = TaggedWord::REFERENCE;
}
