//! What `var_dump($closure)`, `print_r($closure)` and `debug_zval_refcount()`
//! show of a closure: where it is written, the variables it keeps, the object
//! it is bound to and its parameters.
//!
//! ```text
//! var_dump(fn (int $x, $y = 1) => $x + $offset);
//! object(Closure)#1 (5) {
//!   ["name"]=> "{closure:/app/a.php:3}"  ["file"]=> "/app/a.php"  ["line"]=> 3
//!   ["static"]=> ["offset" => 10]
//!   ["parameter"]=> ["$x" => "<required>", "$y" => "<optional>"]
//! }
//! ```
//!
//! A closure made of a function that has a name (`strlen(...)`) shows only
//! that name, as `function`.

use phera_value::Shared;

use phera_bytecode::Instruction;
use phera_extension_api::NativeError;
use phera_extension_api::reflection::{FunctionInfo, FunctionTarget};
use phera_value::{ArrayKey, Object, PhpArray, Value};

use crate::Vm;
use crate::calls::call_state::CallTarget;
use crate::closures::{ClosureOrigin, ClosureState};
use crate::code_table::{CodeTable, FunctionIndex};

impl Vm {
    /// The entries PHP shows of `object`, or `None` if it is no closure.
    pub(crate) fn closure_dump(
        &self,
        object: &Shared<Object>,
    ) -> Result<Option<PhpArray>, NativeError> {
        let native = object.native.borrow();
        let Some(closure) = native
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>())
        else {
            return Ok(None);
        };
        let info = self.reflection_function(&FunctionTarget::Closure(Shared::downgrade(object)))?;
        let mut shown = PhpArray::new();
        let function = closure.user_function();
        let target = closure.describe(&self.code)?.target;
        if closure.origin == ClosureOrigin::Lexical {
            shown.insert(ArrayKey::str("name"), Value::from(info.name.as_str()));
            if let Some(source) = &info.source {
                shown.insert(ArrayKey::str("file"), Value::from(source.file.as_str()));
                let line = i64::from(source.start_line);
                shown.insert(ArrayKey::str("line"), Value::Int(line));
            }
        } else {
            let name = match &target {
                CallTarget::Method { method, .. } => {
                    format!("{}::{}", method.declaring, method.name)
                }
                CallTarget::Magic(magic) => {
                    format!("{}::{}", magic.method.declaring, magic.written)
                }
                _ => closure.shown_name(&self.code)?,
            };
            shown.insert(ArrayKey::str("function"), Value::from(name));
        }
        if let Some(function) = function {
            let kept = self.kept_variables(function, closure);
            if !kept.is_empty() {
                shown.insert(ArrayKey::str("static"), Value::from(kept));
            }
        }
        let receiver = match (&closure.context, &target) {
            (_, CallTarget::Method { method, .. }) if method.is_static => None,
            (Some(context), _) | (None, CallTarget::Method { context, .. }) => {
                context.receiver.clone()
            }
            (None, CallTarget::Magic(magic)) => magic.context.receiver.clone(),
            _ => None,
        };
        if let Some(receiver) = receiver {
            shown.insert(ArrayKey::str("this"), Value::Object(receiver));
        }
        if matches!(target, CallTarget::Magic(_)) {
            let mut arguments = PhpArray::new();
            arguments.insert(ArrayKey::str("$arguments"), Value::from("<optional>"));
            shown.insert(ArrayKey::str("parameter"), Value::from(arguments));
        } else if !info.parameters.is_empty() {
            shown.insert(ArrayKey::str("parameter"), Value::from(parameters(&info)));
        }
        Ok(Some(shown))
    }

    /// The captured variables and then the static ones. A reference that
    /// nothing else holds shows as its value.
    fn kept_variables(&self, function: FunctionIndex, closure: &ClosureState) -> PhpArray {
        let unit = self.code.unit(function);
        let body = self.code.function(function);
        let mut kept = PhpArray::new();
        let captures = body.locals.iter().skip(body.parameters.len());
        for (name, value) in captures.zip(&closure.captures) {
            // `fn() => $x` keeps nothing of a variable that is not set.
            if let Some(value) = value {
                let name = unit.names[name.index()].as_str();
                kept.insert(ArrayKey::str(name), shared_or_value(value));
            }
        }
        for (index, name) in (0..).zip(&body.statics) {
            let own = closure.statics.as_ref().map(|statics| statics.borrow());
            let value = match &own {
                Some(statics) => statics.get(&index),
                None => self.static_variables.get(&crate::references::StaticKey {
                    function,
                    variable: index,
                }),
            };
            let value = value
                .map(shared_or_value)
                .unwrap_or_else(|| self.code.first_static_value(function, index));
            kept.insert(ArrayKey::str(unit.names[name.index()].as_str()), value);
        }
        kept
    }
}

fn shared_or_value(value: &Value) -> Value {
    match value {
        Value::Reference(cell) if Shared::strong_count(cell) > 1 => value.clone(),
        _ => value.deref().clone(),
    }
}

fn parameters(info: &FunctionInfo) -> PhpArray {
    let mut shown = PhpArray::new();
    for parameter in &info.parameters {
        let mark = if parameter.by_reference { "&" } else { "" };
        let need = if parameter.optional || parameter.variadic {
            "<optional>"
        } else {
            "<required>"
        };
        shown.insert(
            ArrayKey::str(format!("{mark}${}", parameter.name).as_str()),
            Value::from(need),
        );
    }
    shown
}

impl CodeTable {
    /// What static variable `variable` of a function starts with, before the
    /// function has run: the literal in `static $calls = 0;`. An initial value
    /// that takes code to compute is null until then, as PHP reports it.
    pub(crate) fn first_static_value(&self, function: FunctionIndex, variable: u16) -> Value {
        let body = self.function(function);
        let bound = body.instructions.iter().position(|instruction| {
            matches!(instruction, Instruction::BindStatic { variable: bound, .. }
                if bound.index() == usize::from(variable))
        });
        let start = bound.map_or(&[][..], |at| &body.instructions[at + 1..]);
        let [load, Instruction::InitStatic { src, .. }, ..] = start else {
            return Value::Null;
        };
        match *load {
            Instruction::LoadInt { dst, value } if dst == *src => Value::Int(value.into()),
            Instruction::LoadBool { dst, value } if dst == *src => Value::Bool(value),
            Instruction::LoadConst { dst, constant } if dst == *src => {
                let constants = &self.unit(function).constants;
                crate::unit_caches::value(&constants[constant.index()])
            }
            _ => Value::Null,
        }
    }
}
