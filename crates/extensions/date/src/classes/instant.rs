//! `$date->setTimezone($zone)` preserves the instant and changes its civil representation.

use phera_extension_api::value::Shared;
use std::{borrow::Cow, cell::Ref};

use phera_extension_api::{Context, MethodEnv, NativeError, NativeResult, Object, Value};

use super::{DateTimeValue, make_with_properties, store, uninitialized, zone_kind::ZoneKind};
use crate::{calendar::Civil, format::DateFormat, parse::state::State, zone::Offset};

pub const MUTABLE: &str = "DateTime";
pub const IMMUTABLE: &str = "DateTimeImmutable";
pub const INTERFACE: &str = "DateTimeInterface";

#[derive(Clone, Debug)]
pub(crate) struct Instant {
    pub timestamp: i64,
    pub micros: i64,
    zone: ZoneKind,
    civil: CivilFields,
    pub(super) offset: Offset,
    immutable: bool,
    wall_override: bool,
}

/// The local fields are normalized even when PHP retains a wall time in a DST gap.
#[derive(Clone, Copy, Debug)]
struct CivilFields {
    year: i64,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

impl From<Civil> for CivilFields {
    fn from(civil: Civil) -> Self {
        Self {
            year: civil.year,
            month: civil.month as u8,
            day: civil.day as u8,
            hour: civil.hour as u8,
            minute: civil.minute as u8,
            second: civil.second as u8,
        }
    }
}

impl Instant {
    pub fn new(timestamp: i64, micros: i64, zone: ZoneKind) -> Self {
        let offset = zone.local_offset(timestamp);
        let civil = local_civil(timestamp, offset.seconds);
        Self::with_fields(timestamp, micros, zone, offset, civil)
    }

    /// The parser already validated every field and the four-digit year
    /// keeps the wall timestamp well within i64. Only a gap can move it.
    pub(super) fn from_complete(civil: Civil, micros: i64, zone: ZoneKind) -> Self {
        let wall = crate::calendar::narrow_days(civil.year, civil.month, civil.day) * 86400
            + civil.hour * 3600
            + civil.minute * 60
            + civil.second;
        let (timestamp, offset) = match &zone {
            ZoneKind::Identifier(id) => super::wall_time::resolve_offset(id, wall, None),
            _ => (zone.resolve_wall(wall, None), None),
        };
        let offset = offset.unwrap_or_else(|| zone.local_offset(timestamp));
        let local = timestamp.wrapping_add(i64::from(offset.seconds));
        let civil = if local == wall {
            civil
        } else {
            Civil::from_timestamp(local)
        };
        Self::with_fields(timestamp, micros, zone, offset, civil)
    }

    fn with_fields(
        timestamp: i64,
        micros: i64,
        zone: ZoneKind,
        offset: Offset,
        civil: Civil,
    ) -> Self {
        Self {
            timestamp,
            micros,
            zone,
            civil: civil.into(),
            offset,
            immutable: false,
            wall_override: false,
        }
    }

    pub(super) fn from_value(date: DateTimeValue) -> Self {
        let mut instant = Self::new(date.timestamp, date.micros, date.zone);
        if let Some(civil) = date.civil_override {
            instant.civil = civil.into();
            instant.wall_override = true;
        }
        instant
    }

    pub(super) fn value(&self) -> DateTimeValue {
        DateTimeValue {
            timestamp: self.timestamp,
            micros: self.micros,
            zone: self.zone.clone(),
            civil_override: self.wall_override.then(|| self.civil()),
        }
    }

    pub(super) fn zone(&self) -> &ZoneKind {
        &self.zone
    }

    pub fn read(object: &Object) -> Result<Self, NativeError> {
        Self::borrow(object).map(|date| date.clone())
    }

    pub(crate) fn borrow(object: &Object) -> Result<Ref<'_, Self>, NativeError> {
        super::borrow(object).ok_or_else(|| Self::uninitialized(object))
    }

    #[cold]
    fn uninitialized(object: &Object) -> NativeError {
        uninitialized(object, Self::class_of(object))
    }

    pub(super) fn class_of(object: &Object) -> &'static str {
        match object.class.name() {
            MUTABLE => MUTABLE,
            IMMUTABLE => IMMUTABLE,
            _ if object.class.is_instance_of(IMMUTABLE) => IMMUTABLE,
            _ => MUTABLE,
        }
    }

    pub(super) fn base_class(&self) -> &'static str {
        if self.immutable { IMMUTABLE } else { MUTABLE }
    }

    pub(super) fn initialize(mut self, object: &Object) {
        self.immutable = Self::class_of(object) == IMMUTABLE;
        store(object, self);
    }

    pub(super) fn make(self, context: &mut dyn Context, class: &str) -> NativeResult {
        // Factories and DatePeriod may change the class of an existing instant.
        let value = context.create_object(class, Default::default())?;
        if let Value::Object(object) = &value {
            self.initialize(object);
        }
        Ok(value)
    }

    pub(crate) fn civil(&self) -> Civil {
        let c = self.civil;
        Civil {
            year: c.year,
            month: i64::from(c.month),
            day: i64::from(c.day),
            hour: i64::from(c.hour),
            minute: i64::from(c.minute),
            second: i64::from(c.second),
        }
    }

    pub(crate) fn format(&self) -> DateFormat<'_> {
        DateFormat {
            civil: self.civil(),
            offset: Cow::Borrowed(&self.offset),
            zone: self.zone.label(),
            timestamp: self.timestamp,
            microsecond: self.micros as u32,
            gmt: false,
        }
    }

    pub(super) fn set_zone(&mut self, zone: Option<ZoneKind>) {
        if let Some(zone) = zone {
            self.zone = zone;
        }
        self.refresh_local(None);
    }

    pub(super) fn set_timestamp(&mut self, timestamp: i64) {
        self.timestamp = timestamp;
        self.refresh_local(None);
    }

    fn refresh_local(&mut self, wall: Option<Civil>) {
        self.offset = self.zone.local_offset(self.timestamp);
        self.wall_override = wall.is_some();
        self.civil = wall
            .unwrap_or_else(|| local_civil(self.timestamp, self.offset.seconds))
            .into();
    }

    pub fn wall(&mut self, civil: Civil, micros: i64, daylight: Option<bool>, keep_wall: bool) {
        let civil = crate::normalize::civil(Civil {
            second: civil.second.wrapping_add(micros.div_euclid(1_000_000)),
            ..civil
        });
        self.timestamp = self.zone.resolve(civil, daylight);
        self.micros = micros.rem_euclid(1_000_000);
        self.refresh_local(keep_wall.then_some(civil));
    }

    pub(super) fn from_parsed(
        parsed: &State,
        zone: ZoneKind,
        base: Civil,
        daylight: Option<bool>,
    ) -> Self {
        let timestamp = zone.resolve(crate::parse::apply::wall(parsed, base), daylight);
        Self::new(timestamp, parsed_micros(parsed), zone)
    }

    pub(super) fn apply(
        &mut self,
        parsed: &State,
        base: Civil,
        daylight: Option<bool>,
        zone: Option<ZoneKind>,
    ) {
        if let Some(zone) = zone {
            self.zone = zone;
        }
        let civil = crate::parse::apply::wall(parsed, base);
        self.set_timestamp(self.zone.resolve(civil, daylight));
        self.micros = parsed_micros(parsed);
    }

    /// [`Self::changed`] without the VM's object factory. A date with a PHP
    /// reference in its properties, or of a class that factory must make,
    /// declines with nothing changed.
    pub(super) fn quiet_changed(
        self,
        env: &mut dyn MethodEnv,
        object: &Shared<Object>,
    ) -> Option<Value> {
        if !self.immutable {
            let mut state = object.native.try_borrow_mut().ok()?;
            *state.as_mut()?.downcast_mut::<Self>()? = self;
            return Some(Value::Object(object.clone()));
        }
        // Runs no PHP code, like `make_with_properties` on the normal path.
        let properties = object.with_properties(|properties| {
            let is_plain = !properties.holds_reference();
            is_plain.then(|| (!properties.is_empty()).then(|| properties.clone()))
        })??;
        let changed = env.allocate(object.class.name())?;
        if let Some(properties) = properties {
            changed.update(|own| *own = properties);
        }
        store(&changed, self);
        Some(Value::Object(changed))
    }

    pub fn changed(self, context: &mut dyn Context, object: &Shared<Object>) -> NativeResult {
        if self.immutable {
            make_with_properties(context, object.class.name(), self, object.to_array())
        } else {
            // Callers edited a copy after releasing the read guard.
            let mut state = object.native.borrow_mut();
            *state
                .as_mut()
                .and_then(|state| state.downcast_mut::<Self>())
                .expect("initialized mutable date") = self;
            Ok(Value::Object(object.clone()))
        }
    }
}

pub(super) fn local_civil(timestamp: i64, offset: i32) -> Civil {
    Civil::from_timestamp(timestamp.wrapping_add(i64::from(offset)))
}

fn parsed_micros(parsed: &State) -> i64 {
    parsed
        .parsed
        .microsecond
        .unwrap_or(0)
        .wrapping_add(parsed.delta[6])
        .rem_euclid(1_000_000)
}
