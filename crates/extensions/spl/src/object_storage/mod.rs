//! SplObjectStorage maps object identity to associated PHP values.
//!
//! ```php
//! $storage = new SplObjectStorage;
//! $storage[$object] = 'info';
//! ```

mod dimensions;
mod entries;
mod handles;
mod iteration;
mod registration;
mod views;

use phera_extension_api::value::Shared;
pub(crate) use registration::register;

use phera_extension_api::{Context, NativeError, Object, PhpString, Value};

use self::entries::Entries;

const CLASS: &str = "SplObjectStorage";

enum Key {
    Handle(u32),
    Custom(PhpString),
}

#[derive(Clone)]
struct Entry {
    object: Shared<Object>,
    info: Value,
}

#[derive(Clone, Default)]
struct Storage {
    entries: Entries,
    slot: usize,
    index: i64,
}

fn read<T>(object: &Object, f: impl FnOnce(&Storage) -> T) -> Result<T, NativeError> {
    crate::read_state(object, f)
}

fn update<T>(object: &Object, f: impl FnOnce(&mut Storage) -> T) -> Result<T, NativeError> {
    crate::update_state(object, f)
}

async fn hash(
    context: &mut dyn Context,
    storage: &Shared<Object>,
    object: &Shared<Object>,
) -> Result<Key, NativeError> {
    if !context.is_user_method(storage, "getHash") {
        return Ok(Key::Handle(object.id));
    }
    let value = context
        .call_method(
            storage.clone(),
            "getHash",
            vec![Value::Object(object.clone())],
        )
        .await?;
    if let Some(string) = value.to_php_string() {
        return Ok(Key::Custom(string));
    }
    let returned = match &*value.deref() {
        Value::Boolean(value) => value.get().to_string(),
        value => value.type_name(),
    };
    Err(NativeError::type_error(format!(
        "{}::getHash(): Return value must be of type string, {returned} returned",
        storage.class.display_name()
    )))
}

fn attach(
    storage: &Object,
    key: Key,
    object: Shared<Object>,
    info: Value,
) -> Result<(), NativeError> {
    update(storage, |storage| storage.entries.attach(key, object, info))
}

fn detach(storage: &Object, key: &Key, rewind: bool) -> Result<(), NativeError> {
    let removed = update(storage, |storage| {
        let removed = storage.entries.detach(key);
        if rewind {
            storage.slot = 0;
            storage.index = 0;
        } else if removed
            .as_ref()
            .is_some_and(|(slot, _)| *slot < storage.slot)
        {
            storage.slot -= 1;
        }
        removed
    })?;
    // Nothing is borrowed here, for a destructor of what was removed.
    drop(removed);
    Ok(())
}

pub(crate) async fn legacy_attach(
    context: &mut dyn Context,
    storage: &Shared<Object>,
    item: Shared<Object>,
    info: Value,
) -> Result<(), NativeError> {
    let key = hash(context, storage, &item).await?;
    attach(storage, key, item, info)
}

/// Keys are object ids, which a fork keeps.
impl crate::native_state::ForkValues for Storage {
    fn fork_values(
        &mut self,
        fork: &mut phera_extension_api::value::Fork<'_>,
    ) -> Result<(), String> {
        self.entries.for_each_mut(|entry| {
            entry.object = fork.object(&entry.object);
            crate::native_state::fork_value(&mut entry.info, fork);
        });
        Ok(())
    }

    fn trace_kept(&self, visit: crate::native_state::Visit<'_>) -> bool {
        self.entries.values().all(|entry| {
            visit(crate::native_state::Held::Value(&Value::Object(
                entry.object.clone(),
            ))) && visit(crate::native_state::Held::Value(&entry.info))
        })
    }
}

pub(crate) const FORK: crate::native_state::StoredFork = crate::native_state::stored::<Storage>();
