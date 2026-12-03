use crate::Result;

pub mod cmd;
pub mod parser;

pub const DEFAULT_PORT: u16 = 6969;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
  Punch {port: u16, target: Option<String>},
  Help,
  Version,
}

pub fn launch() -> Result<()> {
  match parser::run()? {
    Command::Punch {port,target} => cmd::punch(port, target.as_deref()),
    Command::Help                => cmd::help(),
    Command::Version             => cmd::version(),
  }
}

pub const HELP_MSG: &str = "\
Usage: handshake <command>

Commands:
 - punch [IP:PORT / base64-link]
 - help
 - version

Options:
  -p, --port <PORT>  Local UDP port to bind [default: 6969]
";


pub mod console {
  use std::net::SocketAddr;
  use std::io::{self, Write};
  use crate::{Result, HshError};
  use crate::net::candidate::Candidates;

  pub fn read_peer() -> Result<String> {
    print!(">> paste your peer's handshake link or endpoint: ");
    io::stdout().flush()?;

    let mut link = String::new();
    io::stdin().read_line(&mut link)?;

    let link = link.trim().to_string();
    if link.is_empty() {
      return Err(HshError::InvalidLink);
    }

    Ok(link)
  }

  pub fn show(cnds: &Candidates) {
    println!("  * loopback: {}", cnds.loopback);

    if let Some(lan) = cnds.lan {
      println!("  * lan: {lan}");
    } else {
      println!("  ! lan: offline");
    }

    if let Some(public) = cnds.public {
      println!("> discovered public nat endpoint: \x1b[1;32m{public}\x1b[0m");
    } else {
      println!("> nat discovery failed or skipped.");
    }

    show_link("share this link with your peer", cnds);
  }

  pub fn show_drift(announced: SocketAddr, current: SocketAddr, cnds: &Candidates) {
    println!();
    println!("! public endpoint moved: \x1b[90m{announced}\x1b[0m -> \x1b[1;32m{current}\x1b[0m");
    println!("  your shared link is now stale; this attempt may fail.");

    show_link("fresh link", cnds);
  }

  pub fn show_link(label: &str, cnds: &Candidates) {
    let link   = cnds.to_base64();
    let styled = format!("\x1b[4;36m{link}\x1b[0m");

    println!("> {label}:\n{styled}\n");
  }
}
