//! `array_merge_recursive` and `array_replace_recursive`, which go into
//! nested arrays. PHP recurses; here a stack of frames, one per nested
//! array being combined, does the same without Rust recursion, so deep
//! input cannot overflow the stack.

use phera_extension_api::value::Shared;

use phera_extension_api::{ArrayKey, Context, NativeError, PhpArray, Value};

use super::combine::Collision;

struct Frame {
    result: PhpArray,
    source: Shared<PhpArray>,
    position: Option<usize>,
    parent_key: Option<ArrayKey>,
    identities: Vec<*const PhpArray>,
}

impl Frame {
    fn new(
        result: PhpArray,
        source: Shared<PhpArray>,
        parent_key: Option<ArrayKey>,
        identities: Vec<*const PhpArray>,
    ) -> Self {
        Self {
            result,
            position: source.first_position(),
            source,
            parent_key,
            identities,
        }
    }

    /// Advance before descending so a completed child resumes at the next entry.
    fn next_entry(&mut self) -> Option<(ArrayKey, Value)> {
        let position = self.position?;
        let (key, value) = self.source.entry_at(position)?;
        let entry = (key, self.source.copy_element(value));
        self.position = self.source.next_position(position);
        Some(entry)
    }
}

enum Resolution {
    Store(Value),
    /// `replaced` is the array of the result that a replacement goes into. It
    /// may not be one that is being read, but may itself come back inside its
    /// copy: `$a['self'] = &$a`.
    Descend {
        child: Frame,
        replaced: Option<*const PhpArray>,
    },
}

/// Combines `source` into `result`, descending when values collide.
pub(super) fn combine_pair(
    context: &mut dyn Context,
    result: PhpArray,
    source: Shared<PhpArray>,
    collision: Collision,
) -> Result<PhpArray, NativeError> {
    let mut frames = vec![Frame::new(result, source, None, Vec::new())];
    loop {
        let frame = frames
            .last_mut()
            .expect("the outermost frame is returned when it completes");
        let Some((key, value)) = frame.next_entry() else {
            let completed = frames.pop().expect("this frame was just read");
            let Some(parent) = frames.last_mut() else {
                return Ok(completed.result);
            };
            if let Some(key) = completed.parent_key {
                parent.result.insert(key, Value::from(completed.result));
            }
            continue;
        };
        // Merge treats integer keys as positions; replace treats them as names.
        if matches!(collision, Collision::Merge) && matches!(key, ArrayKey::Int(_)) {
            frame.result.push(value)?;
            continue;
        }
        let previous = frame.result.get(&key).cloned();
        let resolution = match previous {
            Some(previous) => resolve(context, key.clone(), previous, value, collision)?,
            None => Resolution::Store(value),
        };
        match resolution {
            Resolution::Store(value) => {
                frame.result.insert(key, value);
            }
            Resolution::Descend { child, replaced } => {
                check_recursion(&frames, &child.identities)?;
                check_recursion(&frames, replaced.as_slice())?;
                frames.push(child);
            }
        }
    }
}

/// Recursive replacement descends only into two arrays; merging also combines scalars.
fn resolve(
    context: &mut dyn Context,
    key: ArrayKey,
    previous: Value,
    value: Value,
    collision: Collision,
) -> Result<Resolution, NativeError> {
    let left = previous.deref().clone();
    let right = value.deref().clone();
    let right = if right.is_object() && matches!(collision, Collision::Merge) {
        Value::from(phera_extension_api::value::to_array(
            &right,
            context.diagnostics(),
        ))
    } else {
        right
    };
    if matches!(collision, Collision::Replace) && !(left.is_array() && right.is_array()) {
        return Ok(Resolution::Store(value));
    }
    // PHP takes one reference in both arrays for recursion when it has an odd
    // number of owners. `previous` and `value` are two more than PHP counts.
    if matches!(collision, Collision::Replace)
        && let (Value::Reference(left_reference), Value::Reference(right_reference)) =
            (&previous, &value)
        && Shared::ptr_eq(left_reference, right_reference)
        && !Shared::strong_count(left_reference).is_multiple_of(2)
    {
        return Err(NativeError::error("Recursion detected"));
    }
    let mut destination = destination(context, &left)?;
    if let Value::Array(source) = right {
        let previous = match &left {
            Value::Array(array) => Some(Shared::as_ptr(array)),
            _ => None,
        };
        let (identities, replaced) = match collision {
            Collision::Merge => (Vec::from_iter(previous), None),
            Collision::Replace => (vec![Shared::as_ptr(&source)], previous),
        };
        return Ok(Resolution::Descend {
            child: Frame::new(destination, source, Some(key), identities),
            replaced,
        });
    }
    destination.push(right)?;
    Ok(Resolution::Store(Value::from(destination)))
}

/// Null collisions become a one-element array rather than PHP's empty null cast.
fn destination(context: &mut dyn Context, value: &Value) -> Result<PhpArray, NativeError> {
    Ok(match value {
        Value::Array(array) => (**array).clone(),
        Value::Null => {
            let mut array = PhpArray::new();
            array.push(Value::Null)?;
            array
        }
        _ => phera_extension_api::value::to_array(value, context.diagnostics()),
    })
}

/// Preserve PHP's recursion error while enforcing the runtime's explicit depth limit.
fn check_recursion(frames: &[Frame], identities: &[*const PhpArray]) -> Result<(), NativeError> {
    if frames.len() > 10_000 {
        return Err(NativeError::error("Maximum array recursion depth exceeded"));
    }
    if frames.iter().any(|frame| {
        identities
            .iter()
            .any(|identity| frame.identities.contains(identity))
    }) {
        return Err(NativeError::error("Recursion detected"));
    }
    Ok(())
}
