//! Nested RESP replies are converted iteratively, without recursion on PHP data depth.
use super::*;
use smallvec::SmallVec;
enum Task {
    Visit(Reply),
    List(usize),
    Map(usize),
    Zip(usize),
}

pub fn convert(reply: Reply, options: &ReplyOptions) -> NativeResult {
    convert_inner(reply, options, false)
}

pub fn zipped(reply: Reply, options: &ReplyOptions) -> NativeResult {
    convert_inner(reply, options, true)
}

fn scalar(reply: Reply, literal: bool) -> Result<Value, Reply> {
    Ok(match reply {
        Reply::Nil | Reply::ServerError(_) => Value::Bool(false),
        Reply::Int(i) => Value::Int(i),
        Reply::Double(f) => Value::Float(f),
        Reply::Boolean(b) => Value::Bool(b),
        Reply::BulkString(b) | Reply::BigNumber(b) => bulk_string(b),
        Reply::Okay if literal => Value::from("OK"),
        Reply::SimpleString(s) if literal => Value::from(s),
        Reply::Okay | Reply::SimpleString(_) => Value::Bool(true),
        Reply::VerbatimString { text, .. } => Value::from(text),
        other => return Err(other),
    })
}

fn convert_inner(reply: Reply, options: &ReplyOptions, zip: bool) -> NativeResult {
    match scalar(reply, options.reply_literal) {
        Ok(value) => Ok(value),
        Err(reply) => nested(reply, options.reply_literal, zip),
    }
}

#[inline(never)]
fn nested(reply: Reply, literal: bool, zip: bool) -> NativeResult {
    let mut tasks: SmallVec<[Task; 4]> = SmallVec::new();
    tasks.push(Task::Visit(reply));
    let mut results: SmallVec<[Value; 8]> = SmallVec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Visit(reply) => match scalar(reply, literal) {
                Ok(value) => results.push(value),
                Err(Reply::Attribute { data, .. }) => tasks.push(Task::Visit(*data)),
                Err(Reply::Array(items) | Reply::Set(items) | Reply::Push { data: items, .. }) => {
                    tasks.push(if zip {
                        Task::Zip(items.len())
                    } else {
                        Task::List(items.len())
                    });
                    tasks.extend(items.into_iter().rev().map(Task::Visit));
                }
                Err(Reply::Map(items)) => {
                    tasks.push(Task::Map(items.len() * 2));
                    for (k, v) in items.into_iter().rev() {
                        tasks.push(Task::Visit(v));
                        tasks.push(Task::Visit(k));
                    }
                }
                _ => return Err(crate::connection::exception("Unsupported RESP value")),
            },
            Task::List(count) | Task::Map(count) | Task::Zip(count) => {
                let mut array = match task {
                    Task::Map(_) => PhpArray::with_map_capacity(count / 2),
                    _ => PhpArray::with_capacity(count),
                };
                {
                    let mut values = results.drain(results.len() - count..);
                    if matches!(task, Task::Zip(_)) {
                        while let Some(k) = values.next() {
                            if k.is_string()
                                && let Some(v) = values.next()
                            {
                                array.insert(ArrayKey::from_value(&k)?, v);
                            } else {
                                array.push(k)?;
                            }
                        }
                    } else if matches!(task, Task::Map(_)) {
                        while let (Some(k), Some(v)) = (values.next(), values.next()) {
                            array.insert(ArrayKey::from_value(&k)?, v);
                        }
                    } else {
                        for value in values {
                            array.push(value)?;
                        }
                    }
                }
                results.push(Value::from(array));
            }
        }
    }
    Ok(results.pop().unwrap_or(Value::Bool(false)))
}
