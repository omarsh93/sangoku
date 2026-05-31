mod game;
mod ui;

use std::io;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let _ = terminal.hide_cursor();

    let mut game = game::GameState::new();

    while !matches!(game.mode, game::GameMode::GameOver { .. }) {
        terminal.draw(|f| ui::render(f, &game))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                game.handle_key(key);
            }
        }
    }

    // Final render for game over screen
    terminal.draw(|f| ui::render(f, &game))?;

    // Wait for quit
    loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => break,
                    _ => {}
                }
            }
        }
    }

    let _ = terminal.show_cursor();
    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
