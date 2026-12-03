use super::app::App;
use ratatui::{
  Frame,
  layout::{Constraint, Layout, Rect},
  widgets::{Block, Paragraph, Wrap},
};

const NOTE: &str = "\
Note to fellow reading this:

The connection has been established at this point. Now we can implement \
file-transfer or voice chat... Since this part of the process didn't interest \
me enough, I just left it at that. You could fork it and work on some \
interesting things...";

pub fn draw(app: &App, frame: &mut Frame) {
  let [header, body, footer] = Layout::vertical([
    Constraint::Length(3),
    Constraint::Min(6),
    Constraint::Length(1),
  ])
  .areas(frame.area());

  draw_header(app, frame, header);
  draw_note(frame, body);
  draw_footer(frame, footer);
}

fn draw_header(app: &App, frame: &mut Frame, area: Rect) {
  let text = format!("connected to {}", app.peer);

  frame.render_widget(
    Paragraph::new(text).block(Block::bordered().title(" handshake ")),
    area,
  );
}

fn draw_note(frame: &mut Frame, area: Rect) {
  let note = format!("\n{NOTE}");

  frame.render_widget(
    Paragraph::new(note)
      .wrap(Wrap { trim: false })
      .block(Block::bordered().title(" note ")),
    area,
  );
}

fn draw_footer(frame: &mut Frame, area: Rect) {
  frame.render_widget(Paragraph::new("esc quit"), area);
}
