use std::time::Duration;
use ratatui::{DefaultTerminal, crossterm::event};
use crate::{Result, net::session::Session};
use self::app::App;

mod app;
mod view;

const UI_TICK: Duration = Duration::from_millis(50);

pub fn start(session: Session) -> Result<()> {
  let mut terminal = ratatui::init();
  let result       = run(&mut terminal, session);

  ratatui::restore();
  result
}

fn run(terminal: &mut DefaultTerminal, session: Session) -> Result<()> {
  let mut app = App::new(session.peer_addr());

  loop {
    while let Some(frame) = session.poll()? {
      app.on_frame(frame);
    }

    terminal.draw(|frame| view::draw(&app, frame))?;

    if event::poll(UI_TICK)? && app.on_event(event::read()?) {
      return Ok(());
    }
  }
}

