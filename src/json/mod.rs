use std::io::{self, Stderr};

use ratatui::Terminal;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyEvent, KeyEventKind
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode
};
use ratatui::prelude::CrosstermBackend;

use crate::json::app::App;

mod app;
mod state;
mod ui;

struct Tui {
    terminal: Terminal<CrosstermBackend<Stderr>>,
    app:      App,
}

impl Tui {
    fn create() -> Self {
        enable_raw_mode().unwrap();
        let mut stderr = io::stderr();
        execute!(stderr, EnterAlternateScreen, EnableMouseCapture).unwrap();
        let terminal = Terminal::new(CrosstermBackend::new(stderr)).unwrap();

        Self { app: App::default(), terminal }
    }

    fn run(&mut self) -> color_eyre::Result<()> {
        loop {
            self.terminal.draw(|f| ui::render(f, &self.app))?;
            if let Event::Key(KeyEvent {
                kind: KeyEventKind::Press,
                code,
                ..
            }) = event::read()?
            {
                match self.app.handle_key_event(code) {
                    app::ExitTui::NoExit => (),
                    app::ExitTui::ExitWithoutPrint => break,
                    app::ExitTui::ExitAndPrint => {
                        self.app.print_json()?;
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    fn destroy(&mut self) {
        disable_raw_mode().unwrap();
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )
        .unwrap();
        self.terminal.show_cursor().unwrap();
    }
}

pub fn main() -> color_eyre::Result<()> {
    let mut tui = Tui::create();
    let res = tui.run();
    tui.destroy();
    res
}
