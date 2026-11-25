//! Benches reading the build number out of real main chunks, alone and
//! followed by the module collection the scraper does right after it.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use oxc::allocator::Allocator;
use webpack_chunk_parser::{WebpackMainChunkParser, base::WebpackChunkParser};

const CHUNKS: &[(&str, &str)] = &[
	("fullWeb", include_str!("../src/test_data/fullWeb.js")),
	("fullWeb5", include_str!("../src/test_data/fullWeb5.js")),
];

fn bench_build_number(c: &mut Criterion) {
	let mut group = c.benchmark_group("main_chunk");
	group.sample_size(20);
	for &(name, src) in CHUNKS {
		let alloc = Allocator::new();
		let parser = WebpackMainChunkParser::try_new(&alloc, src).unwrap();
		group.bench_function(format!("{name}/get_build_number"), |b| {
			b.iter(|| black_box(parser.get_build_number().unwrap()));
		});
		group.bench_function(format!("{name}/build_number+collect"), |b| {
			b.iter(|| {
				black_box(parser.get_build_number().unwrap());
				for m in parser
					.collect_defined_modules()
					.unwrap()
				{
					black_box(m);
				}
			});
		});
	}
	group.finish();
}

criterion_group!(benches, bench_build_number);
criterion_main!(benches);
