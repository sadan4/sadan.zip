use ast_parser::exts::{MemberExpressionExt as _, StringLiteralExt as _};
use oxc::{
	ast::ast::{
		CallExpression,
		ComputedMemberExpression,
		Expression,
		StaticMemberExpression,
	},
	ast_visit::Visit,
	span::Span,
};
use smol_str::{SmolStr, ToSmolStr as _};

/// Collects the hashed intl keys passed to Discord intl formatting calls in
/// one pass over the AST, see [`super::WebpackAstParser::get_intl_keys`]
///
/// A key is a 6 byte identifier or string that is the object or property of a
/// member expression, and whose nearest enclosing call is `<x>.string(...)` /
/// `<x>.format*(...)` with the key inside its arguments.
#[derive(Default)]
pub(super) struct IntlKeyCollector {
	/// whether the nearest enclosing call is an intl formatting call, and we
	/// are inside its arguments
	in_intl_args: bool,
	/// in visit order, which is source order
	pub keys: Vec<(Span, SmolStr)>,
}

impl IntlKeyCollector {
	fn push_expr_key(&mut self, expr: &Expression) {
		match expr {
			Expression::Identifier(id) => self.push_key(id.span, &id.name),
			Expression::StringLiteral(s) => {
				if let Ok(value) = s.as_utf8() {
					self.push_key(s.span, value);
				}
			}
			_ => {}
		}
	}

	fn push_key(&mut self, span: Span, key: &str) {
		if self.in_intl_args && key.len() == 6 {
			self.keys.push((span, key.to_smolstr()));
		}
	}
}

fn is_intl_format_callee(callee: &Expression) -> bool {
	callee
		.as_static_member_expression()
		.is_some_and(|m| {
			let method = m.property.name.as_str();
			method == "string" || method.starts_with("format")
		})
}

impl<'ast> Visit<'ast> for IntlKeyCollector {
	fn visit_call_expression(&mut self, it: &CallExpression<'ast>) {
		let outer = self.in_intl_args;
		// a key in the callee is never an argument of this call (e.g. the
		// `string` in `intl.string(...)` is itself a 6-char member)
		self.in_intl_args = false;
		self.visit_expression(&it.callee);
		self.in_intl_args = is_intl_format_callee(&it.callee);
		self.visit_arguments(&it.arguments);
		self.in_intl_args = outer;
	}

	fn visit_static_member_expression(
		&mut self,
		it: &StaticMemberExpression<'ast>,
	) {
		// object before property, so nested member keys stay in source order
		self.push_expr_key(&it.object);
		self.visit_expression(&it.object);
		self.push_key(it.property.span, &it.property.name);
	}

	fn visit_computed_member_expression(
		&mut self,
		it: &ComputedMemberExpression<'ast>,
	) {
		self.push_expr_key(&it.object);
		self.visit_expression(&it.object);
		self.push_expr_key(&it.expression);
		self.visit_expression(&it.expression);
	}
}
