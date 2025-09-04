use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color as Colour, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::json::app::App;
use crate::json::state::EditorField;
use crate::json::ui::components::centered_rect;

pub fn render_editor(frame: &mut Frame, app: &App, current_field: EditorField) {
    let editor = Block::default()
        .title("Enter a new key-value pair")
        .borders(Borders::NONE)
        .style(Style::default());

    let area = centered_rect(60, 25, frame.area());
    frame.render_widget(editor, area);

    let popup_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .margin(1)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);


    let mut key_block = Block::default().title("Key").borders(Borders::ALL);
    let mut value_block = Block::default().title("Value").borders(Borders::ALL);

    let active_style =
        Style::default().bg(Colour::LightYellow).fg(Colour::Black);

    match current_field {
        EditorField::Key => key_block = key_block.style(active_style),
        EditorField::Value => value_block = value_block.style(active_style),
    };

    let key_text = Paragraph::new(app.key_input.clone()).block(key_block);
    frame.render_widget(key_text, popup_chunks[0]);

    let value_text = Paragraph::new(app.value_input.clone()).block(value_block);
    frame.render_widget(value_text, popup_chunks[1]);
}
