//! A write updates runtime fields only after PHP's setting-specific checks.
//!
//! ```php
//! ini_set('error_reporting', '0');
//! echo error_reporting(); // 0
//! ini_restore('error_reporting');
//! ```

use phera_extension_api::{NativeError, ini::IniDefinition};

use super::{Vm, boolean, integer, parse_quantity};

impl Vm {
    /// Whether setting this changes only fields of the VM that a fork copies
    /// (see `crate::snapshot`): not the ones below that act on a timer, the
    /// memory limit, the output, the thread's stack or how files are checked,
    /// nor one that an extension keeps in its own state. A name that is no
    /// setting changes nothing.
    pub(crate) fn ini_stays_in_vm(&self, name: &[u8]) -> bool {
        self.registry.ini_entry(name).is_none_or(|(_, entry)| {
            self.registry.ini_hook(entry.name).is_none()
                && !entry.name.starts_with("opcache.")
                && !matches!(
                    entry.name,
                    "max_execution_time"
                        | "memory_limit"
                        | "implicit_flush"
                        | "zend.max_allowed_stack_size"
                        | "zend.reserved_stack_size"
                )
        })
    }

    pub(super) fn ini_apply(
        &mut self,
        function: &str,
        entry: &IniDefinition,
        value: Option<&[u8]>,
    ) -> Result<bool, NativeError> {
        let bytes = value.unwrap_or_default();
        match entry.name {
            "include_path" | "arg_separator.output" if bytes.is_empty() => return Ok(false),
            "default_charset" | "default_mimetype" | "internal_encoding" | "input_encoding"
            | "output_encoding"
                if bytes.iter().any(|byte| matches!(byte, 0 | b'\r' | b'\n')) =>
            {
                return Ok(false);
            }
            "error_reporting" => {
                self.error_handlers.reporting =
                    value.map_or(30719, |text| i64::from(integer(text) as i32));
                self.ini_overrides.reporting_number = None;
                self.ini_overrides.reporting_ini_modified = false;
            }
            "fatal_error_backtraces" => self.error_handlers.fatal_error_backtraces = boolean(bytes),
            "max_execution_time" => self.execution_time.restart(integer(bytes)),
            "implicit_flush" => self.output_writer.set_implicit_flush(boolean(bytes)),
            "opcache.validate_timestamps"
            | "opcache.revalidate_freq"
            | "opcache.revalidate_path" => {
                self.include_state.policy.set_ini(entry.name, bytes);
            }
            "zend.exception_ignore_args" => {
                self.error_handlers.trace_ignore_args = boolean(bytes);
            }
            "zend.exception_string_param_max_len" => {
                let Ok(limit) = usize::try_from(integer(bytes)) else {
                    return Ok(false);
                };
                if limit > 1_000_000 {
                    return Ok(false);
                }
                self.error_handlers.trace_string_limit = limit;
            }
            "precision" => {
                let precision = integer(bytes);
                if precision < -1 {
                    return Ok(false);
                }
                self.ini_overrides.precision = Some(precision as i32);
            }
            "serialize_precision" => {
                let precision = integer(bytes);
                if precision < -1 {
                    return Ok(false);
                }
                self.ini_overrides.serialization_precision = Some(precision as i32);
            }
            "zend.assertions" => {
                let assertions = self.ini_number(entry.name, bytes);
                let previous = self.ini_overrides.assertions.unwrap_or(1);
                if function != "startup" && (assertions < 0) != (previous < 0) {
                    self.warn(
                        "zend.assertions may be completely enabled or disabled only in php.ini"
                            .into(),
                    );
                    return Ok(false);
                }
                self.ini_overrides.assertions = Some(assertions);
            }
            "unserialize_max_depth" | "memory_limit" | "fiber.stack_size" => {
                if !self.ini_quantity(entry.name, bytes) {
                    return Ok(false);
                }
                if entry.name == "memory_limit" {
                    self.call_stack.memory.set_limit(parse_quantity(bytes).0);
                }
            }
            "zend.max_allowed_stack_size" | "zend.reserved_stack_size" => {
                let this = self.ini_number(entry.name, bytes);
                let other = |name: &str| {
                    let value = self.ini_get(name.as_bytes()).unwrap_or_default();
                    parse_quantity(value.as_bytes()).0
                };
                let (maximum, reserved) = match entry.name {
                    "zend.reserved_stack_size" => (other("zend.max_allowed_stack_size"), this),
                    _ => (this, other("zend.reserved_stack_size")),
                };
                phera_value::stack::allow(maximum, reserved);
            }
            "auto_detect_line_endings" if boolean(bytes) => {
                self.diagnostic(
                    "Deprecated",
                    "auto_detect_line_endings is deprecated".into(),
                );
            }
            "assert.active" | "assert.exception" | "assert.warning" if !boolean(bytes) => {
                self.ini_assert_deprecation(function, entry.name);
            }
            "assert.bail" if boolean(bytes) => self.ini_assert_deprecation(function, entry.name),
            "assert.callback" if !bytes.is_empty() => {
                self.ini_assert_deprecation(function, entry.name);
            }
            _ => {}
        }
        match self.registry.ini_hook(entry.name) {
            Some(update) => update(self, entry.name, value, function),
            None => Ok(true),
        }
    }

    fn ini_number(&mut self, name: &str, bytes: &[u8]) -> i64 {
        let (number, diagnostic) = parse_quantity(bytes);
        if let Some(message) = diagnostic {
            self.warn(format!("Invalid \"{name}\" setting. {message}"));
        }
        number
    }

    fn ini_quantity(&mut self, name: &str, bytes: &[u8]) -> bool {
        let number = self.ini_number(name, bytes);
        if name == "fiber.stack_size" && number < 0 {
            self.warn("fiber.stack_size must be a positive number".into());
            return false;
        }
        // Zend allocates its heap in 2 MiB segments and rejects a limit below
        // the current usage (at least one 2 MiB segment).
        if name == "memory_limit" && number >= 0 {
            let current = self
                .call_stack
                .memory
                .real_usage_bytes(self.object_ids.live(), self.vm_buffer_bytes());
            if (number as u64) < current {
                self.warn(format!(
                    "Failed to set memory limit to {number} bytes (Current memory usage is {current} bytes)"
                ));
                return false;
            }
        }
        true
    }

    fn ini_assert_deprecation(&mut self, function: &str, name: &str) {
        self.diagnostic(
            "Deprecated",
            format!("{function}(): {name} INI setting is deprecated"),
        );
    }
}
