//! `$s->fetchAll(PDO::FETCH_CLASS, User::class)`: the columns of a row become
//! properties, as an assignment in the class itself would make them.

use std::rc::Rc;

use phera_extension_api::{NativeError, NativeResult};
use phera_value::{ArrayKey, Object, Value};

use crate::Vm;
use crate::classes::property_facts::PropertyFacts;
use crate::classes::{Class, class::PropertyDefault};

impl Vm {
    pub(crate) fn create_row(
        &mut self,
        class: Rc<Class>,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        whole: bool,
    ) -> NativeResult {
        let object = self.allocate_linked_object(&class)?;
        self.fill_row(&class, &object, row, whole)?;
        if class.is_throwable {
            self.initialize_throwable(&object, crate::exceptions::TraceOrigin::Construction)?;
        }
        Ok(Value::Object(object))
    }

    pub(crate) fn fill_row(
        &mut self,
        class: &Class,
        object: &Object,
        row: &mut dyn Iterator<Item = (ArrayKey, Value)>,
        whole: bool,
    ) -> Result<(), NativeError> {
        let facts = class
            .property_facts
            .get_or_init(|| PropertyFacts::of(class));
        let quiet = PropertyFacts::DYNAMIC.with(PropertyFacts::MAGIC_SET);
        let bare = whole && class.defaults.is_empty();
        let adopts = bare && !facts.has_any(PropertyFacts::MAGIC_SET);
        let quiet = facts.has_any(quiet) || bare;
        for (place, (key, value)) in row.enumerate() {
            // Only `pg_fetch_object` gives such keys, for a column "1".
            if !adopts && matches!(key, ArrayKey::Int(_)) {
                continue;
            }
            let Some((slot, property)) = declared(class, place, &key) else {
                if !quiet
                    && object.get(&key).is_none()
                    && let Some(name) = key.as_str_bytes()
                {
                    let name = String::from_utf8_lossy(name);
                    self.announce_dynamic_property(class, object, &name)?;
                }
                object.set(key, value);
                continue;
            };
            let value = match &property.ty {
                Some(ty) => self.coerce_property_in_mode(value, property, ty, Some(false))?,
                None => value,
            };
            object.update(|storage| {
                storage.insert_at(property.key.clone(), Some(slot), value);
            });
        }
        Ok(())
    }
}

/// The property that `$this->$key = 1` means in the class itself. Mostly a
/// class declares its properties in the order of the columns.
fn declared<'c>(
    class: &'c Class,
    place: usize,
    key: &ArrayKey,
) -> Option<(usize, &'c PropertyDefault)> {
    let usual = class.defaults.get(place);
    let position = match usual {
        Some(property) if property.key == *key => place,
        _ => {
            let name = std::str::from_utf8(key.as_str_bytes()?).ok()?;
            class.instance_property_named(name, Some(&class.name))?
        }
    };
    let property = class.defaults.get(position)?;
    let hidden = property.visibility == phera_bytecode::Visibility::Private
        && property.declaring != class.name;
    (!hidden).then_some((position, property))
}
