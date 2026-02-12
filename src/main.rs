mod app;
mod db;
mod event;
mod ui;

use anyhow::Result;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;

use app::{App, AppMode};
use event::{Event, read_events};

fn main() -> Result<()> {
    // Configurar la terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Manejar errores y limpiar la terminal al salir
    let panic_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        disable_raw_mode().unwrap();
        execute!(io::stdout(), LeaveAlternateScreen).unwrap();
        panic_hook(info);
    }));

    // Conectar a la base de datos
    let connection = db::init_db()?;
    let mut app = App::new(connection);
    app.load_tasks()?;

    // Bucle principal de la aplicación
    while !app.should_quit {
        terminal.draw(|f| ui::draw_ui(f, &app))?;

        match read_events() {
            Event::Input(key_event) => match app.mode {
                AppMode::Normal => match key_event.code {
                    crossterm::event::KeyCode::Char('q') => {
                        app.should_quit = true;
                    }
                    crossterm::event::KeyCode::Char('a') => {
                        app.toggle_mode();
                    }
                    crossterm::event::KeyCode::Up => {
                        if app.selected_index > 0 {
                            app.selected_index -= 1;
                        }
                    }
                    crossterm::event::KeyCode::Down => {
                        if app.selected_index + 1 < app.tasks.len() {
                            app.selected_index += 1;
                        }
                    }
                    crossterm::event::KeyCode::Enter => {
                        app.toggle_task_completion()?;
                    }
                    _ => {}
                },
                AppMode::Adding => match key_event.code {
                    crossterm::event::KeyCode::Enter => {
                        app.add_task()?;
                        app.toggle_mode();
                    }
                    crossterm::event::KeyCode::Esc => {
                        app.toggle_mode();
                    }
                    crossterm::event::KeyCode::Char(c) => {
                        app.input_buffer.push(c);
                    }
                    crossterm::event::KeyCode::Backspace => {
                        app.input_buffer.pop();
                    }
                    _ => {}
                },
            },
            Event::Tick => {}
        }
    }

    // Restaurar la terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
