//! Private utilities for [`super::WebpackAstParser`].
#![deny(clippy::missing_docs_in_private_items)]
use std::{iter, mem, ops};

use ast_parser::exts::{
	ExpressionExt,
	Functionish,
	MemberExprAccessKind,
	MemberExprRef,
	StatementExt as _,
};
use itertools::Itertools as _;
use oxc::{
	ast::ast::{
		ArrowFunctionExpression,
		CallExpression,
		Expression,
		Function,
		FunctionBody,
		IdentifierName,
		IdentifierReference,
		ParenthesizedExpression,
		Statement,
	},
	span::{GetSpan, Span},
};

use crate::{
	export_map::{ExportMap, ExportRange},
	parser::export_map::{
		ExportMapKey,
		RangeExportMap,
		RangeExportMapValue,
		RangeExportRange,
	},
};

use super::export_map::{ExportMapEntry, ExportValue};

/// Given a function like below, return `x`
/// ```js
/// function foo() {
///     return x;
/// }
/// const bar = () => x;
/// ```
/// Does not consider any early returns, only looks at the final return
pub fn find_return_identifier<'a, 'ast>(
	func: Functionish<'a, 'ast>,
) -> Option<&'a IdentifierReference<'ast>> {
	find_return_expr(func).and_then(Expression::as_identifier)
}

// TODO: analysis with CFG
/// Given a function like below, return `expr`
/// ```js
/// function foo() {
///     return (((((expr)))));
/// }
/// const bar = () => expr;
/// const baz = () => {
///     return expr;
/// };
/// ```
/// Returns none in cases like
/// ```js
/// const foo = () => {};
/// ```
/// Does not consider any early returns, only looks at the final return
pub fn find_return_expr<'a, 'ast>(
	func: Functionish<'a, 'ast>,
) -> Option<&'a Expression<'ast>> {
	if let Some(expr) = func
		.as_arrow()
		.and_then(ArrowFunctionExpression::get_expression)
	{
		return Some(expr);
	}

	let ret = func
		.body()
		.expect("unreachable: func is checked above to never have a expr body")
		.statements
		.last()?
		.as_return_statement()?
		.argument
		.as_ref()?
		.get_inner_expression();

	Some(ret)
}

/// A property access chain
/// For example `foo().bar.baz` would be represented as `("foo()", ["bar", "baz"])`
/// See: [`flatten_property_access_expression`]
pub type PropertyAccessChain<'ast> =
	(&'ast Expression<'ast>, Vec<MemberExprAccessKind<'ast>>);

/// Flattens a property access expression, producing a [`PropertyAccessChain`].
///
/// For example, `foo.bar.baz[0].qux.abc` would be represented as `("foo.bar.baz[0]", ["qux", "abc"])`
///
/// `expr` must be the last element in the chain.
///
/// [`ast_parser::AstParser::last_parent`] can be used to find the outermost static member expression
pub fn flatten_property_access_expression<'ast>(
	expr: impl Into<MemberExprRef<'ast>>,
) -> PropertyAccessChain<'ast> {
	let mut expr = expr.into();
	let mut ret = Vec::new();
	loop {
		ret.insert(0, expr.right());
		match expr.left() {
			Expression::StaticMemberExpression(next) => {
				expr = next.as_ref().into();
			}
			_ => break,
		}
	}
	(expr.left(), ret)
}

/// try to match `export_names` against `chain`
///
/// For example if `export_names` is `["foo", "bar"]` and the chain is `(module_ident, ["foo", "bar"])`, this will return Some("bar").
///
/// if `export_names` is `["foo", "bar", "baz", "qux"]` and the chain is `(module_ident, ["foo", "bar"])`, this will return None,
///
/// [`ExportMapKey::Default`] is `module.exports` itself, so it doesn't consume
/// an access from the chain. `export_names` of only [`ExportMapKey::Default`]
/// never match.
pub fn match_export_chain<'ast>(
	chain: &PropertyAccessChain<'ast>,
	export_names: &[ExportMapKey],
) -> Option<&'ast IdentifierName<'ast>> {
	let mut chain_parts = chain.1.iter().copied();
	let mut cur = None;
	for export_name in export_names {
		let ExportMapKey::Named(name) = export_name else {
			continue;
		};
		let chain_part = chain_parts
			.next()?
			.try_unwrap_static()
			.ok()?;
		if chain_part.name != name.as_str() {
			return None;
		}
		cur = Some(chain_part);
	}
	cur
}

/// Filter a given [`RangeExportMap`] to only include exports that include the range `pos`
pub fn filter_export_map(
	mut export_map: RangeExportMap,
	pos: u32,
) -> RangeExportMap {
	if let Some(cjs_def) = mem::take(&mut export_map.cjs_default) {
		let new_default = filter_export_value(*cjs_def, pos);
		if !new_default.is_empty() {
			export_map.cjs_default = Some(Box::new(new_default));
		}
	}

	export_map.exports = export_map
		.exports
		.into_iter()
		.filter_map(|(k, v)| {
			let new_v = filter_export_value(v, pos);
			if new_v.is_empty() {
				None
			} else {
				Some((k, new_v))
			}
		})
		.collect();
	export_map
}

/// Flattens a given [`RangeExportMap`] into a list of valid export keys
pub fn flatten_export_map(
	export_map: RangeExportMap,
	prefix: Option<&[ExportMapKey]>,
) -> Vec<Vec<ExportMapKey>> {
	let prefix = prefix.unwrap_or(&[]);
	export_map
		.into_iter()
		.flat_map(|ExportMapEntry(k, v)| {
			let current_path = prefix
				.iter()
				.cloned()
				.chain(iter::once(k))
				.collect_vec();
			debug_assert!(
				!v.is_empty(),
				"should have been filtered out by filter_export_map"
			);
			if let Ok(obj) = v.try_unwrap_map() {
				flatten_export_map(obj, Some(&current_path))
			} else {
				vec![current_path]
			}
		})
		.collect()
}

/// Filter a given [`RangeExportRange`] to only include exports that include the range `pos`
fn filter_export_range(
	export_range: RangeExportRange,
	pos: u32,
) -> RangeExportRange {
	if export_range
		.iter()
		.any(|rng| pos >= rng.start && pos < rng.end)
	{
		export_range
	} else {
		RangeExportRange::default()
	}
}

/// Filter a given [`RangeExportMapValue`] to only include exports that include the range `pos`
fn filter_export_value(
	export_value: RangeExportMapValue,
	pos: u32,
) -> RangeExportMapValue {
	match export_value {
		ExportValue::Range(export_range) => {
			filter_export_range(export_range, pos).into()
		}
		ExportValue::Map(export_map) => {
			filter_export_map(export_map, pos).into()
		}
	}
}

/// Resolve a nested export path inside an [`ExportMap`].
///
/// `keys` is iterated, and the looked up in `map`
///
/// If a key points to a map and [`ExportMap::cjs_default`] is
/// <code>[Some](Option::Some)[(ExportValue::Range)](ExportValue::Range)</code>,
///  that range is returned immediately.
///
/// Also returns how many of `keys` were used to reach the range. Any keys
/// after that are accesses on the range's value.
pub fn get_nested_export_from_map<'m, T>(
	keys: &[ExportMapKey],
	map: &'m ExportMap<T>,
) -> Option<(&'m ExportRange<T>, usize)> {
	let mut cur = map;
	for (i, key) in keys.iter().enumerate() {
		match cur.get(key)? {
			ExportValue::Range(rng) => return Some((rng, i + 1)),
			ExportValue::Map(export_map) => {
				if let Some(rng) = export_map
					.cjs_default
					.as_deref()
					.and_then(|a| a.try_unwrap_range_ref().ok())
				{
					return Some((rng, i + 1));
				}
				cur = export_map;
			}
		}
	}
	None
}

/// Converts a [`Span`] to an [`ops::Range<u32>`]
///
/// [`Span`] does not implement [`Into<ops::Range<u32>>`] even though it implements [`From<ops::Range<u32>>`]
pub const fn span_to_range(s: Span) -> ops::Range<u32> {
	ops::Range {
		start: s.start,
		end: s.end,
	}
}

/// Get the body of `func`, unwrapping functions that only return an IIFE.
///
/// ```js
/// function outer() {
///     return (function inner() {
///         return { ... }; // <- body of `inner` is returned
///     })();
/// }
/// ```
///
/// # Panics
///
/// If `func` or any unwrapped function has no body (e.g. a TS declaration)
pub fn get_inner_func_body<'ast>(
	func: &'ast Function<'ast>,
) -> &'ast FunctionBody<'ast> {
	let mut cur = func;
	loop {
		let body = cur.body.as_deref().unwrap();
		if let [Statement::ReturnStatement(ret)] = body.statements.as_slice()
			&& let Some(new) = try {
				ret.argument
					.as_ref()?
					.as_call_expression()?
					.callee
					.get_inner_expression()
					.as_function_expression()?
			} {
			cur = new;
			continue;
		}
		return cur.body.as_deref().unwrap();
	}
}

/// Determines if `expr` is an indirect call callee used by webpack for imported functions.
///
/// ```js
///    (0, imp.func)();
/// // ^^^^^^^^^^^^^
/// ```
pub fn is_imported_function_callee(expr: &ParenthesizedExpression) -> bool {
	try {
		let inner = expr
			.expression
			.as_sequence_expression()?
			.expressions
			.as_slice();
		if inner.len() != 2 {
			return false;
		}
		inner[0].as_numeric_literal()?.raw? == "0"
	}
	.unwrap_or_default()
}

/// Convert `v` to an `i32` if it can be converted losslessly, otherwise return `None`.
/// ```ignore
/// assert_eq!(f64_to_i32(42.0), Some(42));
/// assert_eq!(f64_to_i32(42.5), None);
/// assert_eq!(f64_to_i32(f64::INFINITY), None);
/// ```
pub fn f64_to_i32(v: f64) -> Option<i32> {
	if !v.is_finite() {
		return None;
	}
	if v.fract() != 0. {
		return None;
	}
	if v < f64::from(i32::MIN) || v > f64::from(i32::MAX) {
		return None;
	}
	Some(v as i32)
}

/// Get the span of the arguments of a [`CallExpression`].
///
/// if the call has no arguments, returns the span from the end of the callee to the end of the call expression
pub fn args_span(call: &CallExpression) -> Span {
	call.arguments_span()
		.unwrap_or_else(|| Span::new(call.callee.span().end, call.span.end))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_f64_to_i32() {
		assert_eq!(f64_to_i32(42.0), Some(42));
		assert_eq!(f64_to_i32(42.5), None);
		assert_eq!(f64_to_i32(f64::INFINITY), None);
		assert_eq!(f64_to_i32(f64::NAN), None);
		assert_eq!(f64_to_i32(f64::from(i32::MAX)), Some(i32::MAX));
		assert_eq!(f64_to_i32(f64::from(i32::MIN)), Some(i32::MIN));
	}
}
