//! The VM resolves classes, autoloads and supplies linked names in PHP order.
//! Traversable objects still require the callback-capable iterator path.
use phera_extension_api::value::Shared;
use phera_extension_api::{ArrayKey, Object, PhpArray, Value};

/// Shared byte IDs follow standard (0–49), date (50–59), SPL (60–65),
/// reflection (66–79), ctype (80–90) and hash (91–93).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FramelessId {
    /// [spl_object_id]
    SplObjectId = 60,
    /// [spl_object_hash]
    SplObjectHash,
    /// [class_parents] nearest parent first
    ClassParents,
    /// [class_implements] including inherited interfaces in PHP order
    ClassImplements,
    /// [class_uses] direct traits only
    ClassUses,
    /// [iterator_to_array] arrays only
    IteratorToArray,
}

pub fn spl_object_id(object: &Object) -> i64 {
    i64::from(object.id)
}

pub fn spl_object_hash(object: &Object) -> [u8; 32] {
    handle_hash(object.id)
}

fn handle_hash(mut id: u32) -> [u8; 32] {
    let mut bytes = [b'0'; 32];
    for digit in bytes[8..16].iter_mut().rev() {
        *digit = b"0123456789abcdef"[(id & 15) as usize];
        id >>= 4;
    }
    bytes
}

/// Share the linked PHP string between the key and value. Decline unprepared names.
pub fn class_parents<'a>(names: impl IntoIterator<Item = &'a Value>) -> Option<PhpArray> {
    let names = names.into_iter();
    let mut result = PhpArray::with_map_capacity(names.size_hint().0);
    for name in names {
        let key = match name {
            Value::InternedStr(s) => ArrayKey::Interned(s),
            Value::String(s) => ArrayKey::String(s.clone()),
            _ => return None,
        };
        result.insert(key, name.clone());
    }
    Some(result)
}

pub use class_parents as class_implements;

pub fn class_uses(direct_traits: &Shared<PhpArray>) -> Shared<PhpArray> {
    direct_traits.clone()
}

pub fn iterator_to_array(items: &Shared<PhpArray>, preserve_keys: bool) -> Shared<PhpArray> {
    if preserve_keys {
        return items.clone();
    }
    Shared::new(phera_ext_standard::frameless::array_values(items))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn php_handle_layout() {
        assert_eq!(
            &handle_hash(0xdeadbeef),
            b"00000000deadbeef0000000000000000"
        );
    }
    #[test]
    fn relation_order_and_reindexing() {
        let names = [Value::from("B"), Value::from("A"), Value::from("B")];
        let map = phera_extension_api::value::Shared::new(class_implements(&names).unwrap());
        assert_eq!(map.len(), 2);
        assert!(phera_extension_api::value::Shared::ptr_eq(
            &map,
            &iterator_to_array(&map, true)
        ));
        let list = iterator_to_array(&map, false);
        assert!(list.is_list());
        assert_eq!(
            list.get(&ArrayKey::Int(0)).unwrap().as_str_bytes(),
            Some(&b"B"[..])
        );
    }
}
