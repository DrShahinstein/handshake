use std::net::SocketAddr;
use ratatui::crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use crate::net;

pub struct App {
  peer: SocketAddr,
}

impl App {
  pub fn new(peer: SocketAddr) -> Self {
    Self { peer }
  }

  #[allow(unused)]
  pub fn peer(&self) -> SocketAddr {
    self.peer
  }

  pub fn on_frame(&mut self, _frame: net::Frame) {}

  pub fn on_event(&mut self, event: Event) -> bool {
    let Event::Key(key) = event else {
      return false;
    };

    if key.kind != KeyEventKind::Press {
      return false;
    }

    let ctrl_c = key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);

    ctrl_c || matches!(key.code, KeyCode::Esc)
  }
}

