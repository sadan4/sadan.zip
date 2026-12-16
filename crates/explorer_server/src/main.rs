#![feature(try_blocks)]
mod cache;
mod migrations;
mod server;
mod state;
mod watcher;

use clap::{ArgAction, Parser, ValueEnum};
use explorer_types::Channel;
use std::process;
use tokio::task::JoinSet;

use tracing::{debug, error, info, warn};

use cache::Cache;
use migrations::migrate_if_needed;
use tracing_subscriber::{
	EnvFilter,
	layer::SubscriberExt,
	util::SubscriberInitExt,
};

pub use crate::state::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Default)]
enum LogType {
	#[default]
	PlainText,
	Json,
}

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	#[arg(long, default_value_t = 8484)]
	port: u16,
	#[arg(long, default_value_t = String::from("0.0.0.0"))]
	host: String,
	#[arg(long)]
	redis_uri: Option<String>,
	#[arg(long, default_value_t = true, action = ArgAction::Set)]
	scrape_stable: bool,
	#[arg(long, default_value_t = true, action = ArgAction::Set)]
	scrape_canary: bool,
	#[arg(long, default_value_t = LogType::PlainText, value_enum)]
	log_fmt: LogType,
}

/// glibc loves to log gbs of memory and not return to the os, bloating RSS
pub fn trim_heap() {
	#[cfg(all(target_os = "linux", target_env = "gnu"))]
	// SAFETY: no args + thread-safe
	unsafe {
		libc::malloc_trim(0);
	}
}

fn install_tracing(log_type: LogType) {
	let filter_layer = EnvFilter::try_from_default_env()
		.or_else(|_| {
			EnvFilter::builder().parse(if cfg!(debug_assertions) {
				"trace,h2=info,hyper=info,rustls=info,reqwest::retry=debug"
			} else {
				"info"
			})
		})
		.unwrap();
	let base_fmt_layer = tracing_subscriber::fmt::layer()
		.with_ansi_sanitization(false)
		.with_ansi(true);
	match log_type {
		LogType::PlainText => tracing_subscriber::registry()
			.with(base_fmt_layer)
			.with(filter_layer)
			.init(),
		LogType::Json => tracing_subscriber::registry()
			.with(base_fmt_layer.json())
			.with(filter_layer)
			.init(),
	}
}

#[tokio::main]
async fn main() {
	let cli = Cli::parse();
	install_tracing(cli.log_fmt);
	miette_ui::install_miette_hook(false);
	info!("Starting explorer server...");
	// TODO: make async
	match migrate_if_needed() {
		Ok(()) => info!("Migrations complete"),
		Err(e) => {
			error!("Error during migration: {e}");
			error!("Exiting.");
			process::exit(1);
		}
	}
	let cache = if let Some(uri) = cli.redis_uri.as_deref() {
		match Cache::connect(uri).await {
			Ok(cache) => {
				info!("Connected to redis cache");
				cache
			}
			Err(e) => {
				error!("Failed to connect to redis: {e:?}");
				error!("Exiting.");
				process::exit(1);
			}
		}
	} else {
		warn!("No --redis-uri given, running without a cache");
		Cache::new()
	};
	let state = State::new(cache);
	// the watchers need the full build list: the canary watcher picks its
	// delta base from it, and populating replaces it wholesale, which would
	// drop builds a watcher added in the meantime
	if let Err(e) = state.populate_from_disk().await {
		error!("Failed to populate state from disk: {e:?}");
		error!("Exiting.");
		process::exit(1);
	}
	let mut tasks = JoinSet::new();
	if cli.scrape_stable {
		let state_ = state.clone();
		tasks.spawn(async move {
			watcher::start_watcher(state_, Channel::Stable).await;
		});
		debug!("spawned stable watcher");
	} else {
		info!("skipping stable watcher");
	}

	if cli.scrape_canary {
		let state_ = state.clone();
		tasks.spawn(async move {
			watcher::start_watcher(state_, Channel::Canary).await;
		});
		debug!("spawned canary watcher");
	}
	let state_ = state.clone();
	tasks.spawn(async move {
		if let Err(e) =
			server::serve(&format!("{}:{}", cli.host, cli.port), state_).await
		{
			error!("Error in HTTP server: {e}");
		}
		warn!("HTTP server exited");
	});
	debug!("spawned HTTP server");
	info!("Explorer server started");
	while let Some(task) = tasks.join_next().await {
		if let Err(e) = task {
			error!("Task failed: {e}");
			process::exit(1);
		}
	}
	warn!("All tasks exited, shutting down");
}
