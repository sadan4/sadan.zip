use std::collections::HashMap;

use ast_parser::exts::{ExpressionExt, NumericLiteralExt as _};
use explorer_types::ModuleId;
use oxc::ast::ast::{ObjectExpression, ObjectPropertyKind};
use parser_diag::{LocalSource, PResult, err};
use tracing::warn;

use crate::{Sealed, types::ModuleEntry};

pub(crate) trait WebpackChunkParserImpl<'ast>: Sealed {
	/// the object with each module defined, should conform to `Record<PropertyKey, (e, t, n) => void)>`
	fn get_module_object(&self) -> PResult<&'ast ObjectExpression<'ast>>;
	fn get_source_text(&self) -> &'ast str;
	fn try_parse_chunk_entry(
		&self,
		entry: &'ast ObjectPropertyKind<'ast>,
	) -> PResult<ModuleEntry> {
		let (id, entry_src) = self.try_get_chunk_entry_src(entry)?;
		let src = match entry_src {
			ChunkEntrySrc::Method(body) => format!("function{body}"),
			ChunkEntrySrc::Function(func) => func.to_string(),
		};
		Ok(ModuleEntry(id, src))
	}
	/// Like [`Self::try_parse_chunk_entry`], but borrows the module source
	/// instead of copying it
	fn try_get_chunk_entry_src(
		&self,
		entry: &'ast ObjectPropertyKind<'ast>,
	) -> PResult<(ModuleId, ChunkEntrySrc<'ast>)> {
		match entry {
			ObjectPropertyKind::ObjectProperty(entry) => {
				let func = entry
					.value
					.as_function_expression()
					.ok_or_else(|| {
						err(&entry.value, "value is not a function expression")
					})?;
				let key = entry
					.key
					.as_numeric_literal()
					.ok_or_else(|| {
						err(&entry.key, "key is not a numeric literal")
					})?
					.as_u32()
					.ok_or_else(|| err(&entry.key, "key is not a u32"))?
					.into();
				// function(...) {...} of `{foo: function(...) {...}}`
				Ok((
					key,
					ChunkEntrySrc::Function(&self.get_source_text()[func.span]),
				))
			}
			ObjectPropertyKind::MethodProperty(entry) => {
				let func = &*entry.value;
				let key = entry
					.key
					.as_numeric_literal()
					.ok_or_else(|| {
						err(&entry.key, "key is not a numeric literal")
					})?
					.as_u32()
					.ok_or_else(|| err(&entry.key, "key is not a u32"))?
					.into();
				// (...) {...} of `{foo(...) {...}}`
				Ok((
					key,
					ChunkEntrySrc::Method(&self.get_source_text()[func.span]),
				))
			}
			ObjectPropertyKind::SpreadProperty(spread_element) => {
				Err(err(&**spread_element, "chunk entry is a spread property"))
			}
		}
	}
}

/// The source of a module in a chunk, borrowed from the chunk source
pub(crate) enum ChunkEntrySrc<'ast> {
	/// `(...) {...}` of `{foo(...) {...}}`, missing the leading `function`
	Method(&'ast str),
	/// `function(...) {...}` of `{foo: function(...) {...}}`
	Function(&'ast str),
}

impl<'ast> ChunkEntrySrc<'ast> {
	/// The borrowed source text, see the variants for what each one covers
	pub(crate) const fn text(&self) -> &'ast str {
		match self {
			Self::Method(s) | Self::Function(s) => s,
		}
	}
}

pub trait WebpackChunkParser<'ast> {
	fn collect_defined_modules(
		&self,
	) -> PResult<impl Iterator<Item = (ModuleId, String)>>;
	fn get_defined_modules(&self) -> PResult<HashMap<ModuleId, String>> {
		let ret = HashMap::from_iter(self.collect_defined_modules()?);
		Ok(ret)
	}
}

impl<'ast, T: WebpackChunkParserImpl<'ast>> WebpackChunkParser<'ast> for T {
	fn collect_defined_modules(
		&self,
	) -> PResult<impl Iterator<Item = (ModuleId, String)>> {
		let other = self
			.get_module_object()?
			.properties
			.iter()
			.filter_map(|entry| match self.try_parse_chunk_entry(entry) {
				Ok(s) => Some(s),
				Err(e) => {
					let e = LocalSource {
						inner: e.into(),
						source: self.get_source_text(),
						name: "file.js",
					};
					warn!("Failed to parse chunk entry:{e:?}");
					None
				}
			})
			.map(Into::into);
		Ok(other)
	}
}
