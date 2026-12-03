use std::net::UdpSocket;
use super::console;
use crate::{
  Result, cli, ui,
  net::{self, candidate::Candidates, session::Session},
};

pub fn punch(port: u16, target: Option<&str>) -> Result<()> {
  let socket = UdpSocket::bind(("0.0.0.0", port))?;
  let port   = socket.local_addr()?.port();

  println!("> bound to 0.0.0.0:{port}");

  let mut candidates = Candidates::gather(&socket, port);
  console::show(&candidates);

  let input = match target {
    Some(target) => target.to_string(),
    None         => console::read_peer()?,
  };

  if let Some((announced, current)) = candidates.recheck_public(&socket) {
    console::show_drift(announced, current, &candidates);
  }

  let peer_addrs = Candidates::resolve_target(&input)?;
  let peer_addr  = net::punch::start(&socket, &peer_addrs)?;
  let session    = Session::start(socket, peer_addr)?;

  ui::start(session)
}

pub fn help() -> Result<()> {
  print!("{}", cli::HELP_MSG);
  Ok(())
}

pub fn version() -> Result<()> {
  let version = env!("CARGO_PKG_VERSION");
  println!("v{}", version);
  Ok(())
}
