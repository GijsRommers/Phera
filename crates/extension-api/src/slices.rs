//! Request-local ownership for short, recurring byte ranges. A view of a
//! short string would cost the same allocation as a copy. Instead keep a
//! bounded set of immutable COW results. Never put request data in the
//! process interner or keep the source alive for a small fragment.

use crate::{NativeEnv, PhpString, StrRef, Value};
use std::ops::Range;

#[derive(Default)]
pub struct ShortSlices([[Option<PhpString>; 2]; 32]);
crate::state_slot!(ShortSlices);

impl ShortSlices {
    pub fn select(context: &mut dyn NativeEnv, owner: StrRef<'_>, range: Range<usize>) -> Value {
        if !(2..=32).contains(&range.len()) || range.len() == owner.len() {
            return owner.slice(range);
        }
        let bytes = &owner.as_bytes()[range.clone()];
        let hash = phera_value::byte_hash(bytes);
        let slots = &mut context.state().slot_or_default::<Self>().0[hash as usize & 31];
        for string in slots.iter().flatten() {
            if string.as_bytes() == bytes {
                return Value::String(string.clone());
            }
        }
        let value = owner.slice(range);
        if let Value::String(string) = &value {
            slots[1] = slots[0].take();
            slots[0] = Some(string.clone());
        }
        value
    }
}
