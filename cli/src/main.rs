//! `epochal`: the Epochal command line. `epochal live` searches and reads the web as it is now;
//! `epochal time-portal` does the same as the web stood at an as-of, and runs an agent in a sandbox
//! held to it. The agent's model calls and web tools are made from this machine, so the model key
//! never enters the box.

mod cli;
mod commands;
mod lines;
mod output;
mod sampler;
mod session;

use std::io;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

use cli::{AsOfArgs, OutputArgs};
use commands::{Command, Done, FetchArgs, RunArgs, SearchArgs, WebCommand};
use epochal_api::Client;
use epochal_api::web::Web;
use output::trace::Trace;
use output::{Report, Sink};

/// Progress has its own lines on stderr; anything quieter than a warning would break them up.
const DEFAULT_LOG: &str = "warn";

#[derive(Parser)]
#[command(name = "epochal", version, about = "The Epochal command line")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Subcommand)]
enum Cmd {
    /// Search and fetch on the live web, as it is now
    #[command(subcommand)]
    Live(Live),
    /// Agents, search and fetch held to an as-of
    #[command(subcommand)]
    TimePortal(TimePortal),
}

#[derive(Subcommand)]
enum Live {
    /// Search the web as it is now
    Search(SearchArgs),
    /// Read a page as it is now
    Fetch(FetchArgs),
}

#[derive(Subcommand)]
enum TimePortal {
    /// Run an agent on a prompt in a new box
    Run(Box<RunArgs>),
    /// Search the web as it stood at --as-of
    Search {
        #[command(flatten)]
        args: SearchArgs,
        #[command(flatten)]
        at: AsOfArgs,
    },
    /// Read a page as it stood at --as-of
    Fetch {
        #[command(flatten)]
        args: FetchArgs,
        #[command(flatten)]
        at: AsOfArgs,
    },
}

#[tokio::main]
async fn main() -> Result<ExitCode> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .init();
    let cli = Cli::parse();
    let out = &cli.output;
    let code = match cli.cmd {
        Cmd::Live(Live::Search(a)) => on_web(a, &Client::builder().build()?.live(), out).await?,
        Cmd::Live(Live::Fetch(a)) => on_web(a, &Client::builder().build()?.live(), out).await?,
        Cmd::TimePortal(TimePortal::Run(a)) => report(*a, out).await?,
        Cmd::TimePortal(TimePortal::Search { args, at }) => {
            on_web(args, &Client::builder().build()?.time_portal(at.as_of), out).await?
        }
        Cmd::TimePortal(TimePortal::Fetch { args, at }) => {
            on_web(args, &Client::builder().build()?.time_portal(at.as_of), out).await?
        }
    };
    Ok(ExitCode::from(u8::try_from(code).unwrap_or(u8::MAX)))
}

/// Runs `cmd` and writes its report where and how `--output` and `--format` say.
async fn report<C: Command>(cmd: C, out: &OutputArgs) -> Result<i32> {
    let done = cmd.run(trace(out)?).await?;
    write(done, out)
}

/// Runs the web command `cmd` on `web`, live or held, and writes its report as [`report`] does.
async fn on_web<C: WebCommand>(cmd: C, web: &impl Web, out: &OutputArgs) -> Result<i32> {
    let done = cmd.run(web, trace(out)?).await?;
    write(done, out)
}

fn trace(out: &OutputArgs) -> Result<Option<Trace>> {
    out.trace.as_deref().map(Trace::open).transpose()
}

fn write(Done { report, code }: Done<impl Report>, out: &OutputArgs) -> Result<i32> {
    Sink::new(out.output.clone()).write(&report, out.format)?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cmd, clap::Error> {
        Cli::try_parse_from([&["epochal"], args].concat()).map(|cli| cli.cmd)
    }

    #[test]
    fn search_and_fetch_take_the_same_flags_live_and_held() {
        for (live, held) in [
            (
                &[
                    "live",
                    "search",
                    "q",
                    "--num-results",
                    "5",
                    "--domains",
                    "a.com",
                ][..],
                &[
                    "time-portal",
                    "search",
                    "q",
                    "--num-results",
                    "5",
                    "--domains",
                    "a.com",
                ][..],
            ),
            (
                &[
                    "live",
                    "fetch",
                    "https://a.example",
                    "--max-characters",
                    "9",
                ][..],
                &[
                    "time-portal",
                    "fetch",
                    "https://a.example",
                    "--max-characters",
                    "9",
                ][..],
            ),
        ] {
            assert!(parse(live).is_ok(), "{live:?}");
            let held = [held, &["--as-of", "2025-03-12"][..]].concat();
            assert!(parse(&held).is_ok(), "{held:?}");
        }
    }

    #[test]
    fn only_the_time_portal_takes_and_needs_an_as_of() {
        assert!(parse(&["live", "search", "q", "--as-of", "2025-03-12"]).is_err());
        assert!(parse(&["time-portal", "search", "q"]).is_err());
        assert!(parse(&["time-portal", "fetch", "https://a.example"]).is_err());
        assert!(parse(&["live", "run", "p"]).is_err(), "no live sandbox");
    }

    #[test]
    fn the_time_portal_search_is_held_to_its_as_of() {
        let Ok(Cmd::TimePortal(TimePortal::Search { at, .. })) =
            parse(&["time-portal", "search", "q", "--as-of", "2025-03-12"])
        else {
            panic!("not a time-portal search");
        };
        assert_eq!(at.as_of, epochal_mcp::parse_as_of("2025-03-12").unwrap());
    }
}
