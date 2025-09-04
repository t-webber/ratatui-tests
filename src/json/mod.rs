use std::io::{self};

use ratatui::Terminal;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode
};
use ratatui::prelude::CrosstermBackend;


mod app;
mod state;


pub fn main() -> color_eyre::Result<()> {
    enable_raw_mode().unwrap();
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture).unwrap();
    let mut terminal = Terminal::new(CrosstermBackend::new(stderr)).unwrap();

    disable_raw_mode().unwrap();
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)
        .unwrap();
    terminal.show_cursor().unwrap();

    Ok(())
}
