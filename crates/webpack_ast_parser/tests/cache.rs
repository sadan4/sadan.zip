#![allow(clippy::unreadable_literal, clippy::needless_raw_string_hashes)]
#[allow(dead_code, reason = "shared with other integration tests")]
mod util;

use std::sync::Arc;

use insta::{assert_debug_snapshot, assert_snapshot};
use macros::cache_test;

use util::Bundle;

#[cache_test]
async fn parsers_are_usable_across_threads(b: &Bundle) {
	let parser = b.parse(222222);
	let on_other_thread = Arc::clone(&parser);
	let handle = tokio::spawn(async move {
		let p = on_other_thread.parser();
		(
			p.get_module_id().unwrap(),
			format!(
				"{:?}",
				p.get_modules_that_require_this_module()
					.await
			),
		)
	});
	let p = parser.parser();
	let expected = (
		p.get_module_id().unwrap(),
		format!(
			"{:?}",
			p.get_modules_that_require_this_module()
				.await
		),
	);
	assert_eq!(handle.await.unwrap(), expected);
}

#[cache_test]
async fn simple_export_in_single_file(b: &Bundle) {
	let parser = b.parse(222222);
	let locs = b
		.dbg_gen_refs(&parser, 6, 8)
		.await
		.unwrap();
	assert_debug_snapshot!(locs, @r#"
	[
	    ReferenceDumper {
	        id: ModuleId(
	            111111,
	        ),
	        range: "[17:26->17:27) J",
	    },
	]
	"#);
}

#[cache_test]
async fn simple_export_in_many_files(b: &Bundle) {
	let parser = b.parse(222222);
	let locs = b.dbg_gen_refs(&parser, 5, 8).await;
	assert_debug_snapshot!(locs, @r#"
	Ok(
	    [
	        ReferenceDumper {
	            id: ModuleId(
	                111111,
	            ),
	            range: "[17:18->17:19) H",
	        },
	        ReferenceDumper {
	            id: ModuleId(
	                111111,
	            ),
	            range: "[17:40->17:41) H",
	        },
	        ReferenceDumper {
	            id: ModuleId(
	                999999,
	            ),
	            range: "[14:41->14:42) H",
	        },
	    ],
	)
	"#);
}

/// finds all uses of a default e.exports where the exports
/// are assigned to the default export first
mod e_exports_default {
	use crate::util::dbg_export_map;

	use super::*;
	#[cache_test]
	async fn test1(b: &Bundle) {
		let parser = b.parse(111113);
		let deps = parser
			.parser()
			.get_modules_that_require_this_module()
			.await
			.unwrap();
		assert_debug_snapshot!(deps, @"
		IncomingModuleDeps {
		    sync: [
		        ModuleId(
		            111112,
		        ),
		    ],
		    lazy: [],
		}
		");
		let map = dbg_export_map(&parser);
		assert_snapshot!(map, @r#"
		{
		    "bar": [
		        "[8:8->8:11) bar",
		        "[8:11->8:14) () ",
		    ],
		    "baz": 2(
		        [
		            "[11:8->11:11) baz",
		            "[11:13->11:14) 2",
		        ],
		    ),
		    "foo": [
		        "[5:8->5:11) foo",
		        "[5:13->5:24) function() ",
		    ],
		}
		"#);
		let locs = b
			.dbg_gen_refs(&parser, 5, 8)
			.await
			.unwrap();
		assert_debug_snapshot!(locs, @r#"
		[
		    ReferenceDumper {
		        id: ModuleId(
		            111111,
		        ),
		        range: "[33:28->33:31) foo",
		    },
		]
		"#);
	}
	#[cache_test]
	async fn test2(b: &Bundle) {
		let parser = b.parse(111113);
		let locs = b
			.dbg_gen_refs(&parser, 8, 8)
			.await
			.unwrap();
		assert_debug_snapshot!(locs, @r#"
		[
		    ReferenceDumper {
		        id: ModuleId(
		            111111,
		        ),
		        range: "[34:28->34:31) bar",
		    },
		]
		"#);
	}
	#[cache_test]
	async fn test3(b: &Bundle) {
		let parser = b.parse(111113);
		let locs = b
			.dbg_gen_refs(&parser, 11, 8)
			.await
			.unwrap();
		assert_debug_snapshot!(locs, @r#"
		[
		    ReferenceDumper {
		        id: ModuleId(
		            111111,
		        ),
		        range: "[35:28->35:31) baz",
		    },
		]
		"#);
	}
}

#[cache_test]
async fn react_class_component(b: &Bundle) {
	let parser = b.parse(555555);
	let locs = b
		.dbg_gen_refs(&parser, 11, 10)
		.await
		.unwrap();
	let locs2 = b
		.dbg_gen_refs(&parser, 6, 8)
		.await
		.unwrap();
	assert_eq!(locs, locs2);
	assert_debug_snapshot!(locs, @r#"
	[
	    ReferenceDumper {
	        id: ModuleId(
	            333333,
	        ),
	        range: "[14:52->14:53) H",
	    },
	]
	"#);
}

mod enum_uses {
	use super::*;
	mod style_1 {
		use super::*;
		#[cache_test]
		async fn uses_of_member(b: &Bundle) {
			let parser = b.parse(333333);
			let locs = b
				.dbg_gen_refs(&parser, 22, 27)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[20:25->20:29) FOO1",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[45:17->45:21) FOO1",
			    },
			]
			"#);
		}
		#[cache_test]
		async fn uses_of_object(b: &Bundle) {
			let parser = b.parse(333333);
			let locs = b
				.dbg_gen_refs(&parser, 21, 12)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[20:23->20:24) E",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[43:23->43:24) E",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[45:15->45:16) E",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[45:26->45:27) E",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            222222,
			        ),
			        range: "[20:23->20:24) E",
			    },
			]
			"#);
		}
	}
	mod style_2 {
		use super::*;
		#[cache_test]
		async fn uses_of_member(b: &Bundle) {
			let parser = b.parse(333333);
			let locs = b
				.dbg_gen_refs(&parser, 28, 14)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[20:36->20:40) BAR2",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[46:28->46:32) BAR2",
			    },
			]
			"#);
		}
		#[cache_test]
		async fn uses_of_object(b: &Bundle) {
			let parser = b.parse(333333);
			let locs = b
				.dbg_gen_refs(&parser, 26, 14)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[20:34->20:35) F",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[43:29->43:30) F",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[46:15->46:16) F",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            111111,
			        ),
			        range: "[46:26->46:27) F",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            222222,
			        ),
			        range: "[20:32->20:33) F",
			    },
			]
			"#);
		}
	}
}

// FIXME: test with invalid positions (make sure no panics)
mod definitions {
	use super::*;
	mod wreq_d {
		use super::*;
		#[cache_test]
		async fn simple_import(b: &Bundle) {
			let parser = b.parse(111111);
			let defs = b
				.dbg_defs(&parser, 23, 29)
				.await
				.unwrap();
			assert_debug_snapshot!(defs, @r#"
			[
			    DefinitionDumper {
			        id: ModuleId(
			            222222,
			        ),
			        range: "[17:13->17:15) _g",
			    },
			]
			"#);
		}
		#[cache_test]
		async fn simple_import_2(b: &Bundle) {
			let parser = b.parse(111111);
			let defs = b.dbg_defs(&parser, 26, 34).await;
			assert_debug_snapshot!(defs, @r#"
			Ok(
			    [
			        DefinitionDumper {
			            id: ModuleId(
			                333333,
			            ),
			            range: "[12:13->12:15) _u",
			        },
			    ],
			)
			"#);
		}
		/// `new (n(100001)).foo("bar")`
		#[cache_test(sub_dir = "new_wreq")]
		async fn new_on_wreq_call_member(b: &Bundle) {
			let parser = b.parse(100002);
			let defs = b
				.dbg_defs(&parser, 8, 28)
				.await
				.unwrap();
			assert_debug_snapshot!(defs, @r#"
			[
			    DefinitionDumper {
			        id: ModuleId(
			            100001,
			        ),
			        range: "[9:8->9:19) constructor",
			    },
			]
			"#);
		}

		#[cache_test(sub_dir = "import_separate_decl_assign")]
		async fn wreq_assigned_after_decl(b: &Bundle) {
			let parser = b.parse(735547);
			let defs = b
				.dbg_defs(&parser, 9, 14)
				.await
				.unwrap();
			assert_debug_snapshot!(defs, @r#"
			[
			    DefinitionDumper {
			        id: ModuleId(
			            558213,
			        ),
			        range: "[8:12->8:19) 1209600",
			    },
			]
			"#);
		}

		/// `premiumSkuToPlan: n.zE` inside an experiment config object
		#[cache_test(sub_dir = "experiment_config_import")]
		async fn import_in_experiment_config(b: &Bundle) {
			let parser = b.parse(56815);
			let defs = b
				.dbg_defs(&parser, 15, 32)
				.await
				.unwrap();
			assert_debug_snapshot!(defs, @r#"
			[
			    DefinitionDumper {
			        id: ModuleId(
			            202541,
			        ),
			        range: "[16:8->16:9) X",
			    },
			]
			"#);
		}
		mod enums {
			use super::*;

			mod style_1 {
				use super::*;
				#[cache_test]
				async fn obj_def_from_obj_use(b: &Bundle) {
					let parser = b.parse(111111);
					let defs = b
						.dbg_defs(&parser, 20, 23)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[21:8->21:18) style1Enum",
					    },
					]
					"#);
				}
				#[cache_test]
				async fn obj_def_from_computed_access(b: &Bundle) {
					let parser = b.parse(222222);
					let defs = b
						.dbg_defs(&parser, 20, 23)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[21:8->21:18) style1Enum",
					    },
					]
					"#);
				}
				#[cache_test]
				async fn member_def_from_normal_use(b: &Bundle) {
					let parser = b.parse(111111);
					let defs = b
						.dbg_defs(&parser, 20, 27)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[22:24->22:30) \"FOO1\"",
					    },
					]
					"#);
				}
			}
			mod style_2 {
				use super::*;
				#[cache_test]
				async fn obj_def_from_obj_use(b: &Bundle) {
					let parser = b.parse(111111);
					let defs = b
						.dbg_defs(&parser, 20, 34)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[26:8->26:18) style2Enum",
					    },
					]
					"#);
				}
				#[cache_test]
				async fn obj_def_from_computed_access(b: &Bundle) {
					let parser = b.parse(222222);
					let defs = b
						.dbg_defs(&parser, 20, 32)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[26:8->26:18) style2Enum",
					    },
					]
					"#);
				}
				#[cache_test]
				async fn member_def_from_normal_use(b: &Bundle) {
					let parser = b.parse(111111);
					let defs = b
						.dbg_defs(&parser, 20, 38)
						.await
						.unwrap();
					assert_debug_snapshot!(defs, @r#"
					[
					    DefinitionDumper {
					        id: ModuleId(
					            333333,
					        ),
					        range: "[28:19->28:20) 2",
					    },
					]
					"#);
				}
			}
		}
	}
}
mod stores {
	use super::*;
	#[cache_test]
	async fn definition_location_of_store_getter(b: &Bundle) {
		let parser = b.parse(111111);
		let defs = b
			.dbg_defs(&parser, 16, 27)
			.await
			.unwrap();
		assert_debug_snapshot!(defs, @r#"
		[
		    DefinitionDumper {
		        id: ModuleId(
		            999999,
		        ),
		        range: "[8:8->8:11) foo",
		    },
		]
		"#);
	}
}
mod hover_text {
	use crate::util::dbg_hover;

	use super::*;
	#[cache_test]
	async fn store_in_other_module(b: &Bundle) {
		let parser = b.parse(555555);
		let hov = dbg_hover(&parser, 38, 8)
			.await
			.unwrap()
			.unwrap();
		assert_debug_snapshot!(hov, @r#"
		(
		    "MyTestingStore",
		    "[38:11->38:13) ZP",
		)
		"#);
	}
	/// The span should be in 900003's source, not 900002's
	#[cache_test(sub_dir = "re_export_store")]
	async fn store_behind_explicit_re_export(b: &Bundle) {
		let parser = b.parse(900003);
		let hov = dbg_hover(&parser, 8, 17)
			.await
			.unwrap()
			.unwrap();
		assert_debug_snapshot!(hov, @r#"
		(
		    "ReExportedStore",
		    "[8:17->8:19) St",
		)
		"#);
	}
	#[cache_test(sub_dir = "auth_store_hover")]
	async fn store_with_three_ctor_args(b: &Bundle) {
		let parser = b.parse(240921);
		let hov = dbg_hover(&parser, 6, 14)
			.await
			.unwrap()
			.unwrap();
		assert_debug_snapshot!(hov, @r#"
		(
		    "AuthenticationStore",
		    "[6:14->6:40) getInstallationForTracking",
		)
		"#);
	}
	#[cache_test]
	async fn store_in_other_module_2(b: &Bundle) {
		let parser = b.parse(111111);
		let hov = dbg_hover(&parser, 15, 23)
			.await
			.unwrap()
			.unwrap();
		let hov2 = dbg_hover(&parser, 32, 23)
			.await
			.unwrap()
			.unwrap();
		assert_debug_snapshot!(hov2, @r#"
		(
		    "MyTestingStore",
		    "[32:23->32:25) ZP",
		)
		"#);
		assert_debug_snapshot!(hov, @r#"
		(
		    "MyTestingStore",
		    "[15:23->15:25) ZP",
		)
		"#);
	}
}

mod references {
	use super::*;
	mod re_exports {
		use super::*;
		#[cache_test(sub_dir = "re_export")]
		async fn handles_re_export(b: &Bundle) {
			let parser = b.parse(6151);
			let locs = b
				.dbg_gen_refs(&parser, 6, 8)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            67956,
			        ),
			        range: "[13:18->13:20) v7",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            637141,
			        ),
			        range: "[11:17->11:18) v",
			    },
			    ReferenceDumper {
			        id: ModuleId(
			            944355,
			        ),
			        range: "[5:20->5:21) v",
			    },
			]
			"#);
		}
	}

	mod weird_usage {
		use super::*;

		#[cache_test(sub_dir = "weird_use")]
		async fn handles_weird_use(b: &Bundle) {
			let parser = b.parse(891600);
			let locs = b
				.dbg_gen_refs(&parser, 8, 8)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            807081,
			        ),
			        range: "[9:30->9:44) reactParserFor",
			    },
			]
			"#);
		}
	}

	mod intl_create_loader {
		use super::*;

		/// `let {foo: x} = n(m_id)`
		#[cache_test(sub_dir = "intl_destructured_require")]
		async fn destructured_require(b: &Bundle) {
			let parser = b.parse(632296);
			let locs = b
				.dbg_gen_refs(&parser, 4, 6)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            39470,
			        ),
			        range: "[5:4->5:5) i",
			    },
			]
			"#);
		}

		/// Exports chained with `t.foo = t.bar = void 0;`
		#[cache_test(sub_dir = "intl_chained_export")]
		async fn chained_export_assignment(b: &Bundle) {
			let parser = b.parse(632296);
			let locs = b
				.dbg_gen_refs(&parser, 4, 34)
				.await
				.unwrap();
			assert_debug_snapshot!(locs, @r#"
			[
			    ReferenceDumper {
			        id: ModuleId(
			            724066,
			        ),
			        range: "[6:10->6:22) createLoader",
			    },
			]
			"#);
		}
	}
}

mod review_regressions {
	use std::{sync::mpsc, thread, time::Duration};

	use super::*;

	/// `e.exports = class A {...}` flattens to the `[Default]` export name,
	/// which is the whole module and has no member access to report
	#[cache_test(sub_dir = "cjs_default_refs")]
	async fn references_to_cjs_default_export(b: &Bundle) {
		let parser = b.parse(900301);
		let locs = b.dbg_gen_refs(&parser, 4, 22).await;
		assert_debug_snapshot!(locs, @"
		Ok(
		    [],
		)
		");
	}

	/// `static foo` in `e.exports = class A {...}` is `[Default, foo]`
	#[cache_test(sub_dir = "cjs_default_refs")]
	async fn references_to_member_of_cjs_default_export(b: &Bundle) {
		let parser = b.parse(900301);
		let locs = b.dbg_gen_refs(&parser, 5, 15).await;
		assert_debug_snapshot!(locs, @r#"
		Ok(
		    [
		        ReferenceDumper {
		            id: ModuleId(
		                900302,
		            ),
		            range: "[5:6->5:9) foo",
		        },
		        ReferenceDumper {
		            id: ModuleId(
		                900303,
		            ),
		            range: "[4:14->4:17) foo",
		        },
		    ],
		)
		"#);
	}

	/// `n(A).foo.bar` where A exports `foo: () => i.baz` should resolve to
	/// `baz.bar` in B, not just `baz`
	#[cache_test(sub_dir = "nested_re_export")]
	async fn definition_keeps_access_path_after_re_export(b: &Bundle) {
		let parser = b.parse(900503);
		let defs = b
			.dbg_defs(&parser, 5, 10)
			.await
			.unwrap();
		assert_debug_snapshot!(defs, @r#"
		[
		    DefinitionDumper {
		        id: ModuleId(
		            900502,
		        ),
		        range: "[8:13->8:14) 1",
		    },
		]
		"#);
	}

	/// control for [`definition_keeps_access_path_after_re_export`]:
	/// `n(B).baz.bar` without the re-export
	#[cache_test(sub_dir = "nested_re_export")]
	async fn definition_of_nested_export_without_re_export(b: &Bundle) {
		let parser = b.parse(900504);
		let defs = b
			.dbg_defs(&parser, 5, 10)
			.await
			.unwrap();
		assert_debug_snapshot!(defs, @r#"
		[
		    DefinitionDumper {
		        id: ModuleId(
		            900502,
		        ),
		        range: "[8:13->8:14) 1",
		    },
		]
		"#);
	}

	/// A does `e.exports = n(B)` and B does `e.exports = n(A)`
	#[cache_test(sub_dir = "re_export_cycle")]
	fn definition_terminates_on_re_export_cycle(b: &'static Bundle) {
		let parser = b.parse(900403);
		let (tx, rx) = mpsc::channel();
		// the loop never yields, so a tokio timeout would never fire
		thread::spawn(move || {
			let rt = tokio::runtime::Builder::new_current_thread()
				.build()
				.unwrap();
			let res = rt.block_on(b.dbg_defs(&parser, 5, 6));
			_ = tx.send(format!("{res:?}"));
		});
		rx.recv_timeout(Duration::from_secs(5))
			.expect("resolving the definition hung");
	}
}
