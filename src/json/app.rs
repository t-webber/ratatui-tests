use std::collections::HashMap;
use std::mem::take;

use ratatui::crossterm::event::KeyCode;

use crate::json::state::{EditorField, Screen};

#[derive(Default)]
pub struct App {
    pub key_input:      String,
    pub value_input:    String,
    pub pairs:          HashMap<String, String>,
    pub current_screen: Screen,
}

impl App {
    pub fn save_key_value(&mut self) -> Result<(), ()> {
        if self
            .pairs
            .insert(take(&mut self.key_input), take(&mut self.value_input))
            .is_some()
        {
            return Err(());
        }
        self.current_screen.clear_editor()
    }

    pub fn as_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(&self.pairs)
    }

    pub fn print_json(&self) -> serde_json::Result<()> {
        println!("{}", self.as_json()?);
        Ok(())
    }

    fn as_field_input(&mut self, field: EditorField) -> &mut String {
        match field {
            EditorField::Key => &mut self.key_input,
            EditorField::Value => &mut self.value_input,
        }
    }

    pub fn handle_key_event(&mut self, key_code: KeyCode) -> ExitTui {
        if key_code == KeyCode::Delete {
            return ExitTui::ExitWithoutPrint;
        };

        match (self.current_screen, key_code) {
            (Screen::Summary, KeyCode::Char('e')) =>
                self.current_screen.enter_editor(),
            (Screen::Summary, KeyCode::Char('q')) => self.current_screen.exit(),
            //
            (Screen::Editing(_), KeyCode::Tab) =>
                self.current_screen.switch_field().unwrap(),
            (Screen::Editing(_), KeyCode::Enter) =>
                if !self.key_input.is_empty() && !self.value_input.is_empty() {
                    self.save_key_value().unwrap()
                },
            (Screen::Editing(_), KeyCode::Esc) =>
                self.current_screen.leave_editor(),
            (Screen::Editing(field), KeyCode::Char(c)) =>
                self.as_field_input(field).push(c),
            (Screen::Editing(field), KeyCode::Backspace) => {
                self.as_field_input(field).pop();
            }
            //
            (Screen::Exit, KeyCode::Char('y')) => return ExitTui::ExitAndPrint,
            (Screen::Exit, KeyCode::Char('n')) =>
                return ExitTui::ExitWithoutPrint,
            _ => (),
        }

        ExitTui::NoExit
    }
}

pub enum ExitTui {
    NoExit,
    ExitAndPrint,
    ExitWithoutPrint,
}
