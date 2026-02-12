use crate::app::{App, AppMode};
use ratatui::{
    Frame,
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

pub fn draw_ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(3), Constraint::Length(3)].as_ref())
        .split(f.area());

    draw_task_list(f, app, chunks[0]);
    draw_input_area(f, app, chunks[1]);
}

fn draw_task_list(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let status = if task.completed { "[x]" } else { "[ ]" };
            let content = format!("{} {}", status, task.description);
            let style = if i == app.selected_index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(Span::raw(content))).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Tareas"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    f.render_stateful_widget(list, area, &mut ListState::default());
}

fn draw_input_area(f: &mut Frame, app: &App, area: Rect) {
    let (text, style) = match app.mode {
        AppMode::Normal => (
            &String::from("Modo Normal - Presiona 'a' para agregar tarea"),
            Style::default().fg(Color::Cyan),
        ),
        AppMode::Adding => (
            &format!("Agregar Tarea: {}", app.input_buffer),
            Style::default().fg(Color::Green),
        ),
    };

    let paragraph = Paragraph::new(text.as_str())
        .block(Block::default().borders(Borders::ALL).title("Entrada"))
        .style(style)
        .alignment(Alignment::Left);

    f.render_widget(paragraph, area);
}
