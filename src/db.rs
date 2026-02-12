use anyhow::Context;
use rusqlite::{Connection, Result};

#[derive(Debug)]
pub struct Task {
    pub id: i32,
    pub description: String,
    pub completed: bool,
}

/// Inicializa la base de datos y crea la tabla de tareas si no existe.
pub fn init_db() -> anyhow::Result<Connection> {
    let db_path = "tasks.db";
    let conn = Connection::open(db_path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS tasks (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            description TEXT NOT NULL,
            completed   BOOLEAN NOT NULL DEFAULT 0
        )",
        [],
    )
    .context("No se pudo crear la tabla de tareas")?;

    Ok(conn)
}

/// Obtiene todas las tareas de la base de datos.
pub fn get_all_tasks(conn: &Connection) -> anyhow::Result<Vec<Task>> {
    let mut stmt = conn
        .prepare("SELECT id, description, completed FROM tasks")
        .context("No se pudo preparar la consulta para obtener tareas")?;

    let task_iter = stmt
        .query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                description: row.get(1)?,
                completed: row.get(2)?,
            })
        })
        .context("No se pudo mapear las filas de tareas")?;

    let mut tasks = Vec::new();
    for task in task_iter {
        tasks.push(task.context("No se pudo obtener una tarea")?);
    }

    Ok(tasks)
}

/// Agrega una nueva tarea a la base de datos.
pub fn add_task(conn: &Connection, description: &str) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO tasks (description, completed) VALUES (?1, 0)",
        [description],
    )
    .context("No se pudo agregar la tarea")?;
    Ok(())
}

/// Actualiza el estado de una tarea en la base de datos.
pub fn update_task_status(conn: &Connection, task_id: i32, completed: bool) -> anyhow::Result<()> {
    conn.execute(
        "UPDATE tasks SET completed = ?1 WHERE id = ?2",
        [completed as i32, task_id],
    )
    .context("No se pudo actualizar el estado de la tarea")?;
    Ok(())
}

/// Elimina una tarea de la base de datos.
pub fn delete_task(conn: &Connection, task_id: i32) -> anyhow::Result<()> {
    conn.execute("DELETE FROM tasks WHERE id = ?1", [task_id])
        .context("No se pudo eliminar la tarea")?;
    Ok(())
}
