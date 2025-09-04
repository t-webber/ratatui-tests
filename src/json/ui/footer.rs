use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color as Colour, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Widget};

use crate::json::app::App;
use crate::json::state::{EditorField, Screen};


pub fn footer(frame: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    frame.render_widget(app_state_hint(app), chunks[0]);
    frame.render_widget(app_keymap_hints(app), chunks[1]);
}


fn app_keymap_hints(app: &App) -> impl Widget {
    let current_keys_hint = match app.current_screen {
        Screen::Summary => "(q) exit / (e) open editor",
        Screen::Editing(_) =>
            "(Tab) switch box / (Enter) save / (Esc) close editor",
        Screen::Exit => "(y) exit and print / (n) exit without printing",
    };

    Paragraph::new(Line::from(Span::styled(current_keys_hint, Colour::Red)))
        .block(Block::default().borders(Borders::ALL))
}

fn app_state_hint(app: &App) -> impl Widget {
    let current_screen_name = match app.current_screen {
        Screen::Summary =>
            Span::styled("Summary", Style::default().fg(Colour::Green)),
        Screen::Editing(_) =>
            Span::styled("Editor", Style::default().fg(Colour::Yellow)),
        Screen::Exit =>
            Span::styled("Exit", Style::default().fg(Colour::LightRed)),
    };

    let current_editor_focus = {
        let (value, colour) = if let Screen::Editing(field) =
            app.current_screen
        {
            match field {
                EditorField::Key => ("Editing JSON key", Colour::Green),
                EditorField::Value =>
                    ("Editing JSON value", Colour::LightGreen),
            }
        } else {
            ("Not editing anything", Colour::DarkGray)
        };
        Span::style(value.into(), Style::default().fg(colour))
    };

    let current_navigation_text = vec![
        current_screen_name,
        Span::styled(" | ", Style::default().fg(Colour::White)),
        current_editor_focus,
    ];

    Paragraph::new(Line::from(current_navigation_text))
        .block(Block::default().borders(Borders::ALL))
}
