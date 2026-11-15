//! `timSort(list, comparator)`: a stable sort of a Lua list in place by a comparing function.

use std::cmp::Ordering;

use pz_lua::{Exception, Function, ParamType, Return, Table, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::params::nothing;

// pzr:dev D547 timSort is a stable merge sort over the list's positions 1 up to the first nil; a comparing function answers a number (below 0: first goes first) or a flag (true: first goes first)
/// Adds `timSort` to the global functions.
pub fn table_sort_functions(b: ClassBuilder) -> ClassBuilder {
	b.static_fn("timSort", &[ParamType::LuaTable, ParamType::LuaFunction], "void", sort_in_place)
}

fn sort_in_place(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let (Some(Value::Table(list)), Some(Value::Function(compare))) =
		(c.value_arg(0), c.value_arg(1))
	else {
		return Err(fail("timSort wants a list and a function"));
	};
	let values = listed(&list)?;
	let sorted = merge_sort(values, &compare)?;
	for (at, value) in sorted.iter().enumerate() {
		list.set(&Value::Number((at + 1) as f64), value).map_err(|why| fail(why.message()))?;
	}
	nothing()
}

/// The values at positions 1, 2, ... up to the first nil.
fn listed(list: &Table) -> Result<Vec<Value>, Exception> {
	let mut values = Vec::new();
	loop {
		let at = Value::Number((values.len() + 1) as f64);
		match list.get(&at).map_err(|why| fail(why.message()))? {
			Value::Nil => return Ok(values),
			value => values.push(value),
		}
	}
}

fn merge_sort(
	mut values: Vec<Value>,
	compare: &Function,
) -> Result<Vec<Value>, Exception> {
	if values.len() < 2 {
		return Ok(values);
	}
	let second_half = values.split_off(values.len() / 2);
	let first = merge_sort(values, compare)?;
	let second = merge_sort(second_half, compare)?;
	merge(first, second, compare)
}

/// Merges two sorted halves; on a tie the first half's value goes first, which keeps the sort stable.
fn merge(
	first: Vec<Value>,
	second: Vec<Value>,
	compare: &Function,
) -> Result<Vec<Value>, Exception> {
	let mut merged = Vec::with_capacity(first.len() + second.len());
	let (mut first, mut second) = (first.into_iter().peekable(), second.into_iter().peekable());
	while let (Some(a), Some(b)) = (first.peek(), second.peek()) {
		let take_second = order(compare, a, b)? == Ordering::Greater;
		merged.extend(if take_second {
			second.next()
		} else {
			first.next()
		});
	}
	merged.extend(first);
	merged.extend(second);
	Ok(merged)
}

fn order(
	compare: &Function,
	a: &Value,
	b: &Value,
) -> Result<Ordering, Exception> {
	let answer = compare.call(&[a.clone(), b.clone()]).map_err(|why| fail(why.message()))?;
	Ok(match answer.first() {
		Some(Value::Number(number)) => number.partial_cmp(&0.0).unwrap_or(Ordering::Equal),
		Some(Value::Bool(true)) => Ordering::Less,
		Some(Value::Bool(false)) => match reversed_flag(compare, a, b)? {
			true => Ordering::Greater,
			false => Ordering::Equal,
		},
		_ => Ordering::Equal,
	})
}

/// For a comparing function that answers a flag: whether the second goes first.
fn reversed_flag(
	compare: &Function,
	a: &Value,
	b: &Value,
) -> Result<bool, Exception> {
	let answer = compare.call(&[b.clone(), a.clone()]).map_err(|why| fail(why.message()))?;
	Ok(matches!(answer.first(), Some(Value::Bool(true))))
}
