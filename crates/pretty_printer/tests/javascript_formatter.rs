#![allow(clippy::needless_raw_string_hashes)]
//! ported from <https://github.com/ChromeDevTools/devtools-frontend/blob/main/front_end/entrypoints/formatter_worker/JavaScriptFormatter.test.ts>
//! most recent ported commit: 067f4f42d80d42793b32d4d3ab7b94fe5bc4edce
use anyhow::Result;
use insta::assert_snapshot;
use macros::test;
use pretty_printer::format_to_str;

fn format2(source: &str) -> Result<String> {
	format_to_str(source, 2)
}

#[test]
fn await_expressions() {
	let source = r#"(async () => { await someFunctionThatNeedsAwaiting(); callSomeOtherFunction(); })();"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	(async () => {
	  await someFunctionThatNeedsAwaiting();
	  callSomeOtherFunction();
	}
	)();
	");
}

#[test]
fn async_function_expressions() {
	let source = "async function foo() {return await Promise.resolve(1);}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	async function foo() {
	  return await Promise.resolve(1);
	}
	");
}

#[test]
fn top_level_await() {
	let source = "const myFile=await import(\n\"my-file.mjs\");";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r#"const myFile = await import("my-file.mjs");"#);
}

#[test]
fn idents_with_escaped_characters() {
	let source = r#"const x=42;let \u0275_escaped;"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r"
	const x = 42;
	let \u0275_escaped;
	");
}

#[test]
fn nullish_coalescing() {
	let source = "false??true";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"false ?? true");
}

#[test]
fn optional_chaining() {
	let source = "var x=a?.b;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"var x = a?.b;");
}

#[test]
fn logical_assignment() {
	let source = "x||=1;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"x ||= 1;");
}

#[test]
fn numeric_separators() {
	let source = "x=1_000;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"x = 1_000;");
}

#[test]
fn do_while_loops() {
	let source = r#"
	function demo() {
	do {} while (false);
	if (true) {}
	}
	function demo() {do {} while (false);if (true) {}}
	"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	function demo() {
	  do {} while (false);
	  if (true) {}
	}
	function demo() {
	  do {} while (false);
	  if (true) {}
	}
	");
}

#[test]
fn do_while_loops_without_semicolons() {
	assert_eq!(
		format2("do {} while (condition) statement").unwrap(),
		"do {} while (condition)\nstatement\n",
	);
	assert_eq!(
		format2("function demo() {do {} while (false) if (true) {}}").unwrap(),
		"function demo() {\n  do {} while (false)\n  if (true) {}\n}\n",
	);
	assert_eq!(
		format2("do a(); while (condition) statement").unwrap(),
		"do\n  a();\nwhile (condition)\nstatement\n",
	);
	assert_eq!(
		format2("do {} while (condition) (foo)()").unwrap(),
		"do {} while (condition)\n(foo)()\n",
	);
	assert_eq!(
		format2("if (a) do {} while (b) c();").unwrap(),
		"if (a)\n  do {} while (b)\nc();\n",
	);
}

#[test]
fn while_loops() {
	let source = "while(true){print('infinity');}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	while (true) {
	  print('infinity');
	}
	");
}

#[test]
fn function_statements() {
	let source = "function test(a,b,c){a*=b;return c+a;}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	function test(a, b, c) {
	  a *= b;
	  return c + a;
	}
	");
}

#[test]
fn variable_statements() {
	let source =
		r#"var a=1,b={},c=2,d="hello world";var a,b,c,d=2,e,f=3;var a={};"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r#"
	var a = 1
	  , b = {}
	  , c = 2
	  , d = "hello world";
	var a, b, c, d = 2, e, f = 3;
	var a = {};
	"#);
}

#[test]
fn array_literals() {
	let source = "var arr=[3,2,1,0]";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"var arr = [3, 2, 1, 0]");
}

#[test]
fn ternary_expressions() {
	let source = "a>b?a:b";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"a > b ? a : b");
}

#[test]
fn labeled_statements() {
	let source = "firstLoop:while(true){break firstLoop;continue firstLoop;}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	firstLoop: while (true) {
	  break firstLoop;
	  continue firstLoop;
	}
	");
}

#[test]
fn multiple_statements_on_one_line() {
	let source = "rebuild(),show(),hasNew?refresh():noop();";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	rebuild(),
	show(),
	hasNew ? refresh() : noop();
	");
}

#[test]
fn if_statements() {
	let source = "if(a<b)log(a);else log(b);if(a<b){log(a)}else{log(b);}if(a===b)log('equals');if(a!==b){log('non-eq');}if(a>b&&b>c){print(a);print(b);}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	if (a < b)
	  log(a);
	else
	  log(b);
	if (a < b) {
	  log(a)
	} else {
	  log(b);
	}
	if (a === b)
	  log('equals');
	if (a !== b) {
	  log('non-eq');
	}
	if (a > b && b > c) {
	  print(a);
	  print(b);
	}
	");
}

#[test]
fn break_and_continue() {
	let source = "for(var i in set)if(i%2===0)break;else continue;
function foo(){while(1){if (a)continue;test();}}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	for (var i in set)
	  if (i % 2 === 0)
	    break;
	  else
	    continue;
	function foo() {
	  while (1) {
	    if (a)
	      continue;
	    test();
	  }
	}
	");
}

#[test]
fn null_keyword() {
	let source = "1||null;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"1 || null;");
}

#[test]
fn exponential_operators() {
	let source = "2**3;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"2 ** 3;");
}

#[test]
fn for_loops() {
	let source = "for(var value of map)if (value.length%3===0)console.log(value);for(var key in myMap)print(key);for(var value of myMap)print(value);";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	for (var value of map)
	  if (value.length % 3 === 0)
	    console.log(value);
	for (var key in myMap)
	  print(key);
	for (var value of myMap)
	  print(value);
	");
}

#[test]
fn chained_and_nested_if_statements() {
	let source = "if(a%7===0)b=1;else if(a%9===1) b =  2;else if(a%5===3){b=a/2;b++;} else b= 3;{if (a>b){a();pretty();}else if (a+b)e();reset();}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	if (a % 7 === 0)
	  b = 1;
	else if (a % 9 === 1)
	  b = 2;
	else if (a % 5 === 3) {
	  b = a / 2;
	  b++;
	} else
	  b = 3;
	{
	  if (a > b) {
	    a();
	    pretty();
	  } else if (a + b)
	    e();
	  reset();
	}
	");
}

#[test]
fn try_catch_statements() {
	let source = "try{a(b());}catch(e){f()}finally{f();}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	try {
	  a(b());
	} catch (e) {
	  f()
	} finally {
	  f();
	}
	");
}

#[test]
fn object_spreads() {
	let source = "const a = {a:4,...{a: 5,b: 42}};";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	const a = {
	  a: 4,
	  ...{
	    a: 5,
	    b: 42
	  }
	};
	");
}

#[test]
fn object_destructuring() {
	let source = "let{x,y}=getXYFromTouchOrPointer(e);var test = function({x,y}){foo(x,y);}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	let {x, y} = getXYFromTouchOrPointer(e);
	var test = function({x, y}) {
	  foo(x, y);
	}
	");
}

#[test]
fn declaration_for_dollar_sign() {
	let source = "let $=1;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"let $ = 1;");
}

#[test]
fn declaration_for_underscore() {
	let source = "let _=1;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"let _ = 1;");
}

#[test]
fn declaration_for_unicode_name() {
	let source = "let \u{00e1}=1;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"let \u{00e1} = 1;");
}

#[test]
fn const_declaration_for_unicode_name() {
	let source = "const \u{00e1}=1;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"const \u{00e1} = 1;");
}

#[test]
fn yield_number() {
	let source = "function *one() {yield 1;}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	function *one() {
	  yield 1;
	}
	");
}

#[test]
fn object_expressions() {
	let source = r#"var mapping={original:[1,2,3],formatted:[],count:0};var obj={'foo':1,bar:"2",cat:{dog:'1989'}}"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r#"
	var mapping = {
	  original: [1, 2, 3],
	  formatted: [],
	  count: 0
	};
	var obj = {
	  'foo': 1,
	  bar: "2",
	  cat: {
	    dog: '1989'
	  }
	}
	"#);
}

#[test]
fn block_statements() {
	let source = "{ print(1); print(2); }";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	{
	  print(1);
	  print(2);
	}
	");
}

#[test]
fn assignment_expressions() {
	let source = "var exp='a string';c=+a+(0>a?b:0);c=(1);var a=(1);";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	var exp = 'a string';
	c = +a + (0 > a ? b : 0);
	c = (1);
	var a = (1);
	");
}

#[test]
fn with_statements() {
	let source = "with(obj)log('first');with(nice){log(1);log(2);}done();";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	with (obj)
	  log('first');
	with (nice) {
	  log(1);
	  log(2);
	}
	done();
	");
}

#[test]
fn switch_statements() {
	let source = r#"switch (a) { case 1, 3: log("odd");break;case 2:log("even");break;case 42:case 89: log(a);default:log("interesting");log(a);}log("done");"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r#"
	switch (a) {
	case 1, 3:
	  log("odd");
	  break;
	case 2:
	  log("even");
	  break;
	case 42:
	case 89:
	  log(a);
	default:
	  log("interesting");
	  log(a);
	}
	log("done");
	"#);
}

#[test]
fn generator_expressions() {
	let source = "function *max(){var a=yield;var b=yield 10;if(a>b)return a;else return b;}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	function *max() {
	  var a = yield;
	  var b = yield 10;
	  if (a > b)
	    return a;
	  else
	    return b;
	}
	");
}

#[test]
fn block_comments() {
	let source = r#"/** this
 * is
 * block
 * comment
 */
var a = 10;"#;
	let out = format2(source).unwrap();
	assert_eq!(out, format!("{source}\n"));
}
#[test]
fn let_assignments() {
	let source = "for(var i=0;i<names.length;++i){let name=names[i];let person=persons[i];}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	for (var i = 0; i < names.length; ++i) {
	  let name = names[i];
	  let person = persons[i];
	}
	");
}

#[test]
fn anonymous_functions() {
	let source = "setTimeout(function(){alert(1);},2000); function test(arg){console.log(arg);}test(a=>a+2);
var onClick = function() { console.log('click!'); };console.log('done');var onStart = function() { a(); }, onFinish = function() { b(); };
var onStart = function() {}, delay=1000, belay=document.activeElement;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	setTimeout(function() {
	  alert(1);
	}, 2000);
	function test(arg) {
	  console.log(arg);
	}
	test(a => a + 2);
	var onClick = function() {
	  console.log('click!');
	};
	console.log('done');
	var onStart = function() {
	  a();
	}
	  , onFinish = function() {
	  b();
	};
	var onStart = function() {}
	  , delay = 1000
	  , belay = document.activeElement;
	");
}

#[test]
fn arrow_functions() {
	let source1 = "const double=x=>x*2;";
	let source2 = "const sum=(a,b)=>a+b;";
	let source3 = "const double=x=>{return x*2;}";
	let source4 = "const sum=(a,b,c)=>{const val=a+b+c;return val;}";
	let out1 = format2(source1).unwrap();
	let out2 = format2(source2).unwrap();
	let out3 = format2(source3).unwrap();
	let out4 = format2(source4).unwrap();
	assert_snapshot!(out1, @"const double = x => x * 2;");
	assert_snapshot!(out2, @"const sum = (a, b) => a + b;");
	assert_snapshot!(out3, @"
	const double = x => {
	  return x * 2;
	}
	");
	assert_snapshot!(out4, @"
	const sum = (a, b, c) => {
	  const val = a + b + c;
	  return val;
	}
	");
}

mod files_with_comments;

mod files_with_classes;
mod template_literals;

#[test]
fn removes_consecutive_newlines() {
	let source = "a();








b();";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	a();

	b();
	");
}

#[test]
fn formats_expressions_in_parentheses() {
	let source = "if((a))((b));else (c);";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	if ((a))
	  ((b));
	else
	  (c);
	");
}

#[test]
fn formats_obfuscated_code() {
	let source = include_str!("./obfuscated_code");
	let out = format2(source).unwrap();
	assert_snapshot!(out);
}

#[test]
fn formats_import_meta() {
	let source = "function foo(){console.log(import.meta.url);}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	function foo() {
	  console.log(import.meta.url);
	}
	");
}

#[test]
fn class_fields() {
	let source = "class Clazz {map=new Map();someMethod(){console.log(42);}map2=new Map();}";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	class Clazz {
	  map = new Map();
	  someMethod() {
	    console.log(42);
	  }
	  map2 = new Map();
	}
	");
}

#[test]
fn template_literals() {
	let source = "`foo${bar}foo${bar}`";
	let out = format2(source).unwrap();
	assert_eq!(out, format!("{source}\n"));
}

#[test]
fn deeply_nested_template_literals() {
	let formatted_code = "`foo${`foo${x instanceof foo}`}`";
	let out = format2(formatted_code).unwrap();
	assert_snapshot!(out, @"
	`foo${`foo${x instanceof foo}`}`
	");

	let formatted_code_2 = "`${`x` instanceof foo}` instanceof foo";
	let out2 = format2(formatted_code_2).unwrap();
	assert_snapshot!(out2, @"`${`x` instanceof foo}` instanceof foo");

	let formatted_code_3 =
		"`${`x`, async function() {}}`, async function*() {}";
	let out3 = format2(formatted_code_3).unwrap();
	assert_snapshot!(out3, @"
	`${`x`,
	async function() {}}`,
	async function*() {}
	");
}

#[test]
fn expressions_in_template_literals() {
	let source = "`${function(){let a}}`";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	`${function() {
	  let a
	}}`
	");
}

#[test]
fn methods_on_literals() {
	let source = r#"num=1 .toString();str="abc" . toUpperCase();"#;
	let out = format2(source).unwrap();
	assert_snapshot!(out, @r#"
	num = 1 .toString();
	str = "abc".toUpperCase();
	"#);
}

#[test]
fn import_attributes() {
	let source =
		"import  data  from  './data.json'  with  {  type:  'json'  };";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	import data from \'./data.json\' with {type: \'json\'};
	");
}

#[test]
fn space_in_template_literals() {
	let source = "`${foo instanceof bar}`;`${async function() {}}`;`${async function*() {}}`;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"
	`${foo instanceof bar}`;
	`${async function() {}}`;
	`${async function*() {}}`;
	");
	let source_2 = "function _() {
  bar = function() {};
  `${foo instanceof bar}`;
  `${async function() {}}`;
  `${async function*() {}}`;
}";
	let out2 = format2(source_2).unwrap();
	assert_snapshot!(out2, @"
	function _() {
	  bar = function() {};
	  `${foo instanceof bar}`;
	  `${async function() {}}`;
	  `${async function*() {}}`;
	}
	");
}

#[test]
fn regex_literals() {
	let source = "/abc/g;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"/abc/g;");

	let source2 = "/abc/g instanceof String;";
	let out2 = format2(source2).unwrap();
	assert_snapshot!(out2, @"/abc/g instanceof String;");

	let source3 = "/abc/ instanceof String;";
	let out3 = format2(source3).unwrap();
	assert_snapshot!(out3, @"/abc/ instanceof String;");

	let source4 = "/[a-z]/v;";
	let out4 = format2(source4).unwrap();
	assert_snapshot!(out4, @"/[a-z]/v;");

	let source5 = "/[\\p{ASCII}&&[a-z]]/v;";
	let out5 = format2(source5).unwrap();
	assert_snapshot!(out5, @"/[\\p{ASCII}&&[a-z]]/v;");
}

#[test]
fn regex_literals_in_templates() {
	let source = "`${/abc/g}`;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"`${/abc/g}`;");

	let source2 = "`${/abc/g instanceof String}`;";
	let out2 = format2(source2).unwrap();
	assert_snapshot!(out2, @"`${/abc/g instanceof String}`;");

	let source3 = "`${/abc/ instanceof String}`;";
	let out3 = format2(source3).unwrap();
	assert_snapshot!(out3, @"`${/abc/ instanceof String}`;");
}

#[test]
fn tagged_templates_with_html() {
	let source = "const myView = $`<div><span>Hello</span></div>`;";
	let out = format2(source).unwrap();
	assert_snapshot!(out, @"const myView = $`<div><span>Hello</span></div>`;");

	let source2 = "const myView = html`<div><span>Hello</span></div>`;";
	let out2 = format2(source2).unwrap();
	assert_snapshot!(out2, @"const myView = html`<div><span>Hello</span></div>`;");

	let source3 = "const str = \"<div><span>foo</span></div>\";";
	let out3 = format2(source3).unwrap();
	assert_snapshot!(out3, @"const str = \"<div><span>foo</span></div>\";");
}

mod custom_tests {
	use super::{test, *};

	/// <https://issues.chromium.org/442209349>
	#[test]
	fn keywords_in_template_literals() {
		let source = r"function _() {
  bar = function (){};
  `${foo instanceof bar}`;
  `${async function () { }}`;
  `${async function* () { }}`;
}
_()";
		let out = format2(source).unwrap();
		assert_snapshot!(out, @"
		function _() {
		  bar = function() {};
		  `${foo instanceof bar}`;
		  `${async function() {}}`;
		  `${async function*() {}}`;
		}
		_()
		");
	}

	#[test]
	fn formats_new_target() {
		let source = "function foo(){console.log(new.target);}";
		let out = format2(source).unwrap();
		assert_snapshot!(out, @"
		function foo() {
		  console.log(new.target);
		}
		");
	}

	#[test]
	fn handles_import_statements() {
		let source =
			"import {a as foo} from 'bar';import {$ as baz} from 'qux';";
		let out = format2(source).unwrap();
		assert_snapshot!(out, @"
		import {a as foo} from 'bar';
		import {$ as baz} from 'qux';
		");
	}

	#[test]
	fn empty_statement_branches_keep_indentation() {
		let source = "{function se(){if(_);else if(_);return;}}";
		let out = format2(source).unwrap();
		assert_snapshot!(out, @"
		{
		  function se() {
		    if (_)
		      ;
		    else if (_)
		      ;
		    return;
		  }
		}
	");
	}

	#[test]
	fn nested_if_without_block_consequent_keeps_indentation() {
		let source = "function f(){if(a)b();else if(c)d();if(e)g();else{h();}if(i)j();else k();after();}";
		let out = format2(source).unwrap();
		assert_snapshot!(out, @"
		function f() {
		  if (a)
		    b();
		  else if (c)
		    d();
		  if (e)
		    g();
		  else {
		    h();
		  }
		  if (i)
		    j();
		  else
		    k();
		  after();
		}
	");
	}
}
