//! Benches the intl key scans (`get_intl_keys` and the scoring in
//! `generate_finds`) over the modules of a real main chunk.
//!
//! Every iteration times freshly parsed modules, so per-parser caches start
//! cold like they do for a one-off request. Parsing itself is not timed.

use std::{
	hint::black_box,
	panic::{self, AssertUnwindSafe},
	time::{Duration, Instant},
};

use criterion::{Bencher, Criterion, criterion_group, criterion_main};
use oxc::allocator::Allocator;
use webpack_ast_parser::WebpackAstParser;
use webpack_chunk_parser::{WebpackMainChunkParser, base::WebpackChunkParser};

const MAIN_CHUNK: &str =
	include_str!("../../webpack_chunk_parser/src/test_data/fullWeb5.js");

/// Modules with the most intl keys, used for the slower `generate_finds` bench
const NUM_FIND_MODULES: usize = 50;

fn module_sources() -> Vec<String> {
	let chunk_alloc = Allocator::new();
	let chunk =
		WebpackMainChunkParser::try_new(&chunk_alloc, MAIN_CHUNK).unwrap();
	chunk
		.collect_defined_modules()
		.unwrap()
		.map(|(id, mut src)| {
			WebpackAstParser::format_module_header(&mut src, id, false);
			src
		})
		.collect()
}

/// Parses every source with its own allocator from `allocs`, skipping modules
/// that fail to parse
fn parse_all<'a>(
	allocs: &'a [Allocator],
	sources: &'a [String],
) -> Vec<WebpackAstParser<'a>> {
	sources
		.iter()
		.zip(allocs)
		.filter_map(|(src, alloc)| WebpackAstParser::try_new(alloc, src).ok())
		.collect()
}

/// Times `f` over freshly parsed `sources`, excluding the parsing
fn bench_cold(
	b: &mut Bencher,
	sources: &[String],
	f: impl Fn(&WebpackAstParser<'_>),
) {
	b.iter_custom(|iters| {
		let mut total = Duration::ZERO;
		for _ in 0..iters {
			let allocs: Vec<Allocator> = sources
				.iter()
				.map(|_| Allocator::new())
				.collect();
			let parsers = parse_all(&allocs, sources);
			let start = Instant::now();
			for p in &parsers {
				f(p);
			}
			total += start.elapsed();
		}
		total
	});
}

fn bench_intl_keys(c: &mut Criterion) {
	let sources = module_sources();

	// modules `generate_finds` doesn't panic on, and the subset with the most
	// intl keys
	let (find_sources, top_sources) = {
		let allocs: Vec<Allocator> = sources
			.iter()
			.map(|_| Allocator::new())
			.collect();
		let parsers: Vec<_> = sources
			.iter()
			.zip(&allocs)
			.filter_map(|(src, alloc)| {
				Some((src, WebpackAstParser::try_new(alloc, src).ok()?))
			})
			.collect();
		let num_keys: usize = parsers
			.iter()
			.map(|(_, p)| p.get_intl_keys().len())
			.sum();
		eprintln!("{} modules, {num_keys} intl keys", parsers.len());

		let mut find_parsers: Vec<_> = parsers
			.iter()
			.filter(|(_, p)| {
				panic::catch_unwind(AssertUnwindSafe(|| p.generate_finds()))
					.is_ok()
			})
			.collect();
		let find_sources: Vec<String> = find_parsers
			.iter()
			.map(|&&(src, _)| src.clone())
			.collect();
		find_parsers
			.sort_by_key(|(_, p)| std::cmp::Reverse(p.get_intl_keys().len()));
		find_parsers.truncate(NUM_FIND_MODULES);
		let top_sources: Vec<String> = find_parsers
			.iter()
			.map(|&&(src, _)| src.clone())
			.collect();
		(find_sources, top_sources)
	};

	let mut group = c.benchmark_group("intl");
	group.sample_size(10);
	group.bench_function("get_intl_keys/all_modules", |b| {
		bench_cold(b, &sources, |p| {
			black_box(p.get_intl_keys());
		});
	});
	group.bench_function("generate_finds/top_intl_modules", |b| {
		bench_cold(b, &top_sources, |p| {
			black_box(p.generate_finds());
		});
	});
	group.bench_function("generate_finds/all_modules", |b| {
		bench_cold(b, &find_sources, |p| {
			black_box(p.generate_finds());
		});
	});
	group.finish();
}

criterion_group!(benches, bench_intl_keys);
criterion_main!(benches);
