
mod app;
mod system;
mod ui;

use std::{
    error::Error,
    io,
    time::Duration,
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{
        disable_raw_mode,
        enable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};

use app::App;

fn main() -> Result<(), Box<dyn Error>> {
    // Aktifkan mode terminal
    enable_raw_mode()?;

    let mut stdout = io::stdout();

    execute!(
        stdout,
        EnterAlternateScreen
    )?;

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    // Jalankan aplikasi
    let result = run_app(&mut terminal, &mut app);

    // Pulihkan terminal
    disable_raw_mode()?;

    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen
    )?;

    terminal.show_cursor()?;

    result
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn Error>> {

    while app.running {
        terminal.draw(|frame| {
            ui::draw(frame, app);
        })?;

        // Tunggu input keyboard
        if event::poll(Duration::from_millis(app.refresh_rate))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') |
                    KeyCode::Esc => {
                        app.quit();
                    }

                    KeyCode::Char('r') => {
                        app.refresh();
                    }

                    _ => {}
                }
            }
        }

        // Perbarui informasi komputer
        app.refresh();
    }

    Ok(())
}
