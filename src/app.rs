use crate::db::Task;
use rusqlite::Connection;

pub enum AppMode {
    Normal,
    Adding,
}

pub struct App {
    pub mode: AppMode,
    pub connection: Connection,
    pub tasks: Vec<Task>,
    pub selected_index: usize,
    pub input_buffer: String,
    pub should_quit: bool,
}

impl App {
    pub fn new(connection: Connection) -> Self {
        Self {
            mode: AppMode::Normal,
            connection,
            tasks: Vec::new(),
            selected_index: 0,
            input_buffer: String::new(),
            should_quit: false,
        }
    }

    /// Carga las tareas desde la base de datos.
    pub fn load_tasks(&mut self) -> anyhow::Result<()> {
        self.tasks = crate::db::get_all_tasks(&self.connection)?;
        if !self.tasks.is_empty() && self.selected_index >= self.tasks.len() {
            self.selected_index = self.tasks.len() - 1;
        }
        Ok(())
    }

    /// Cambia entre los modos de la aplicación.
    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            AppMode::Normal => AppMode::Adding,
            AppMode::Adding => AppMode::Normal,
        };
    }

    /// Agrega una nueva tarea usando el buffer de entrada.
    pub fn add_task(&mut self) -> anyhow::Result<()> {
        if !self.input_buffer.trim().is_empty() {
            crate::db::add_task(&self.connection, &self.input_buffer)?;
            self.input_buffer.clear();
            self.load_tasks()?;
        }
        Ok(())
    }

    /// Marca la tarea seleccionada como completada o no completada.
    pub fn toggle_task_completion(&mut self) -> anyhow::Result<()> {
        if let Some(task) = self.tasks.get_mut(self.selected_index) {
            let new_status = !task.completed;
            crate::db::update_task_status(&self.connection, task.id, new_status)?;
            self.load_tasks()?;
        }
        Ok(())
    }

    /// Elimina la tarea seleccionada.
    pub fn delete_selected_task(&mut self) -> anyhow::Result<()> {
        if let Some(task) = self.tasks.get(self.selected_index) {
            crate::db::delete_task(&self.connection, task.id)?;
            self.load_tasks()?;
        }
        Ok(())
    }
}
