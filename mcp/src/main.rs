//! `epochal-mcp`: Epochal's web tools over MCP on stdio or streamable HTTP, over the live web or
//! through the time portal, held to a past instant.

use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{ArgGroup, CommandFactory, Parser};
use epochal_api::chrono::{DateTime, Utc};
use epochal_mcp::{Tools, parse_as_of};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// Serves `web_search` and `web_fetch` over MCP, over the live web (`--live`) or held to the
/// `--time-portal` instant. Reads the API key from EPOCHAL_API_KEY and the API's address from
/// EPOCHAL_BASE_URL.
#[derive(Debug, Parser)]
#[command(version, group(ArgGroup::new("web").required(true).args(["live", "time_portal"])))]
struct Args {
    /// Serve the live web.
    #[arg(long)]
    live: bool,
    /// Serve the web through the time portal as it stood at this instant: RFC 3339, an HTTP-date
    /// or YYYY-MM-DD (the end of that UTC day).
    #[arg(long, value_name = "INSTANT", value_parser = parse_as_of)]
    time_portal: Option<DateTime<Utc>>,
    /// How to serve: `stdio`, or `http:[HOST:]PORT` for streamable HTTP under /mcp. A bare port
    /// listens on 127.0.0.1 only.
    #[arg(long, value_name = "TRANSPORT", default_value = "stdio", value_parser = parse_serve)]
    serve: Serve,
    /// A Host the HTTP endpoint answers besides the loopback names; repeatable.
    #[arg(long, value_name = "HOST")]
    allow_host: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum Serve {
    Stdio,
    Http(SocketAddr),
}

fn parse_serve(text: &str) -> Result<Serve, String> {
    if text == "stdio" {
        return Ok(Serve::Stdio);
    }
    let Some(addr) = text.strip_prefix("http:") else {
        return Err("expected `stdio` or `http:[HOST:]PORT`".to_owned());
    };
    if let Ok(port) = addr.parse::<u16>() {
        return Ok(Serve::Http((Ipv4Addr::LOCALHOST, port).into()));
    }
    addr.parse()
        .map(Serve::Http)
        .map_err(|_| format!("`{addr}` is not PORT or HOST:PORT (an IPv6 host goes in brackets)"))
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(io::stderr)
        .init();
    let args = Args::parse();
    if args.serve == Serve::Stdio && !args.allow_host.is_empty() {
        Args::command()
            .error(
                ErrorKind::ArgumentConflict,
                "--allow-host needs --serve http:…",
            )
            .exit();
    }
    match run(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(args: Args) -> Result<(), Box<dyn Error>> {
    let tools = match args.time_portal {
        Some(as_of) => Tools::time_portal(as_of),
        None => Tools::live(),
    };
    let tools = tools.with_allowed_hosts(args.allow_host).build()?;
    let Serve::Http(addr) = args.serve else {
        return Ok(tools.serve_stdio().await?);
    };
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(addr = %listener.local_addr()?, "serving MCP at /mcp");
    Ok(tools.serve_http(listener).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_port_listens_on_loopback_only() {
        assert_eq!(
            parse_serve("http:8080"),
            Ok(Serve::Http("127.0.0.1:8080".parse().unwrap()))
        );
    }

    #[test]
    fn an_explicit_host_is_kept() {
        for addr in ["0.0.0.0:8080", "[::1]:9000"] {
            assert_eq!(
                parse_serve(&format!("http:{addr}")),
                Ok(Serve::Http(addr.parse().unwrap()))
            );
        }
        assert_eq!(parse_serve("stdio"), Ok(Serve::Stdio));
    }

    #[test]
    fn the_web_is_named_once_live_or_held_to_an_instant() {
        let parse = |args: &[&str]| Args::try_parse_from([&["epochal-mcp"], args].concat());
        let live = parse(&["--live"]).unwrap();
        assert_eq!((live.live, live.time_portal), (true, None));
        let held = parse(&["--time-portal", "2025-03-12"]).unwrap();
        assert_eq!(held.time_portal, parse_as_of("2025-03-12").ok());
        assert!(parse(&[]).is_err(), "neither");
        assert!(
            parse(&["--live", "--time-portal", "2025-03-12"]).is_err(),
            "both"
        );
    }

    #[test]
    fn anything_else_is_refused() {
        for bad in [
            "",
            "http",
            "http:",
            "sse:8080",
            "http:localhost:8080",
            "http:99999",
        ] {
            assert!(parse_serve(bad).is_err(), "{bad:?}");
        }
    }
}
