use ratatui::Frame;
use ratatui::style::{Color as Colour, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Widget};
mod components;
mod editor;
use ratatui::layout::{Constraint, Direction, Layout};

use crate::json::app::App;
use crate::json::state::Screen;
use crate::json::ui::editor::render_editor;
use crate::json::ui::footer::footer;

mod footer;

fn title() -> impl Widget {
    let title_block =
        Block::default().borders(Borders::ALL).style(Style::default());

    Paragraph::new(Text::styled(
        "Create New Json",
        Style::default().fg(Colour::Green),
    ))
    .block(title_block)
}

fn pairs(app: &App) -> impl Widget {
    let mut list_items = Vec::<ListItem>::new();

    for key in app.pairs.keys() {
        list_items.push(ListItem::new(Line::from(Span::styled(
            format!("{: <25} : {}", key, app.pairs.get(key).unwrap()),
            Style::default().fg(Colour::Yellow),
        ))));
    }

    if matches!(app.current_screen, Screen::Exit) {
        let (text, colour) = match app.as_json() {
            Ok(text) => (text, Colour::Green),
            Err(text) => (text.to_string(), Colour::Red),
        };
        list_items.push(ListItem::new(Line::from(Span::styled(text, colour))));
    }

    List::new(list_items)
}

pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(frame.area());

    frame.render_widget(title(), chunks[0]);
    frame.render_widget(pairs(app), chunks[1]);
    footer(frame, chunks[2], app);

    if let Screen::Editing(field) = app.current_screen {
        render_editor(frame, app, field)
    }
}
