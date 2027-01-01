mod scan;
use clap::{Parser, ValueEnum};
use serde::Serialize;
use std::{
    error::Error,
    io::{self, IsTerminal, Write},
    process::ExitCode,
    thread,
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
enum Protocol {
    Tcp,
    Udp,
}

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Local port (1-65535). Omit to list all ports.
    #[arg(value_parser=clap::value_parser!(u16).range(1..))]
    port: Option<u16>,
    /// List all ports explicitly
    #[arg(short, long, conflicts_with = "port")]
    all: bool,
    /// Only show sockets owned by this process ID
    #[arg(long)]
    pid: Option<u32>,
    /// Restrict results to one protocol
    #[arg(short, long, value_enum)]
    protocol: Option<Protocol>,
    /// Emit a JSON array per snapshot
    #[arg(short, long)]
    json: bool,
    /// Color protocol labels in table output
    #[arg(long, value_enum, default_value = "auto")]
    color: clap::ColorChoice,
    /// Refresh every second until interrupted
    #[arg(short, long)]
    watch: bool,
}

// Process names and paths can contain terminal control characters.
fn display(value: Option<&str>) -> String {
    value
        .unwrap_or("-")
        .chars()
        .map(|c| if c.is_control() { '�' } else { c })
        .collect()
}

fn table(out: &mut impl Write, rows: &[scan::Row], details: bool, color: bool) -> io::Result<()> {
    if rows.is_empty() {
        return writeln!(out, "No matching sockets.");
    }
    let width = rows
        .iter()
        .map(|r| r.address.to_string().len())
        .max()
        .unwrap_or(0)
        .max(15);
    writeln!(
        out,
        "{:<5}  {:<5}  {:<width$}  {:>8}  PROCESS",
        "PORT", "PROTO", "ADDRESS", "PID"
    )?;
    for r in rows {
        let (start, end) = match (color, r.protocol) {
            (true, Protocol::Tcp) => ("\x1b[36m", "\x1b[0m"),
            (true, Protocol::Udp) => ("\x1b[33m", "\x1b[0m"),
            _ => ("", ""),
        };
        let proto = match r.protocol {
            Protocol::Tcp => "TCP",
            Protocol::Udp => "UDP",
        };
        let pid = r.pid.map_or_else(|| "-".to_owned(), |p| p.to_string());
        writeln!(
            out,
            "{:<5}  {start}{proto:<5}{end}  {:<width$}  {pid:>8}  {}",
            r.port,
            r.address.to_string(),
            display(r.process.as_deref())
        )?;
        if details {
            writeln!(out, "       Path    {}", display(r.path.as_deref()))?;
            if let Some(id) = r.parent_pid {
                writeln!(
                    out,
                    "       Parent  {} ({id})",
                    display(r.parent.as_deref())
                )?;
            }
        }
    }
    Ok(())
}

fn run(args: Args) -> Result<ExitCode, Box<dyn Error>> {
    let mut out = io::stdout().lock();
    let color = match args.color {
        clap::ColorChoice::Always => true,
        clap::ColorChoice::Never => false,
        clap::ColorChoice::Auto => {
            out.is_terminal()
                && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
                && std::env::var("TERM").as_deref() != Ok("dumb")
        }
    };
    loop {
        let rows = scan::snapshot(&args)?;
        if args.json {
            writeln!(out, "{}", serde_json::to_string(&rows)?)?;
        } else {
            if args.watch && out.is_terminal() {
                write!(out, "\x1b[2J\x1b[H")?;
            }
            table(&mut out, &rows, args.port.is_some(), color)?;
        }
        out.flush()?;
        if !args.watch {
            return Ok(ExitCode::from(u8::from(rows.is_empty())));
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(status) => status,
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|err| err.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("portwho: {e}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutralizes_terminal_controls() {
        assert_eq!(display(Some("a\n\x1bb")), "a��b");
    }
}
