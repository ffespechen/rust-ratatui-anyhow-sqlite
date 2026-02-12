# 🦀 Ratatui SQLite To‑Do

[![Rust 2021](https://img.shields.io/badge/Rust-2021-orange?logo=rust)](https://www.rust-lang.org)
[![Licencia: MIT](https://img.shields.io/badge/Licencia-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Ratatui](https://img.shields.io/badge/TUI-Ratatui-blueviolet)](https://ratatui.rs)
[![SQLite](https://img.shields.io/badge/base_de_datos-SQLite-blue)](https://www.sqlite.org)
[![Crossterm](https://img.shields.io/badge/terminal-Crossterm-brightgreen)](https://github.com/crossterm-rs/crossterm)

Una aplicación de terminal interactiva y con todas las funciones para gestionar tu lista de tareas pendientes, construida con **Rust**, **Ratatui** (framework TUI) y **SQLite** para almacenamiento persistente.

---

## 📋 Descripción

**Ratatui SQLite To‑Do** es un gestor de tareas minimalista que se ejecuta completamente en tu terminal. Te permite:

- Ver todas las tareas almacenadas localmente en una base de datos SQLite.
- Navegar por la lista usando las teclas de flecha.
- Añadir nuevas tareas.
- Marcar tareas como completadas / pendientes.
- Eliminar tareas.
- Disfrutar de una interfaz limpia y adaptable.

Ideal para aprender a combinar **Ratatui** con operaciones de base de datos en Rust, o simplemente para tener un gestor de tareas rápido sin salir de la terminal.

---

## ✨ Características

- ✅ **Persistencia local** con SQLite (un solo archivo `tasks.db`).
- 🎨 **Interfaz de terminal moderna** gracias a Ratatui y Crossterm.
- ⌨️ **Navegación intuitiva por teclado**.
- 📝 **Modo de inserción** para escribir descripciones de tareas.
- 🔄 **Actualización en tiempo real** tras cada operación.
- 🧱 **Código base modular** (UI, eventos, base de datos y estado están separados).
- 🐞 **Manejo robusto de errores** y restauración de la terminal incluso en caso de pánico.

---

## 🛠️ Construido con

- [Rust](https://www.rust-lang.org/) Edición 2024.
- [Ratatui](https://ratatui.rs/) – Framework TUI.
- [Crossterm](https://github.com/crossterm-rs/crossterm) – Backend de terminal multiplataforma.
- [Rusqlite](https://github.com/rusqlite/rusqlite) – Enlaces seguros para SQLite.
- [Anyhow](https://docs.rs/anyhow/) – Manejo sencillo de errores.

---

## 🚀 Instalación y uso

### Prerrequisitos

- Tener **Rust** y **Cargo** instalados ([rustup.rs](https://rustup.rs/)).

### Pasos

1. Clona el repositorio:

   ```bash
   git clone https://github.com/tuusuario/ratatui-sqlite-todo.git
   cd ratatui-sqlite-todo
   ```

2. Compila y ejecuta

   ```bash
   cargo run --release
   ```

## 📁 Estructura del proyecto

```text

├── Cargo.toml
├── README.md
└── src/
 ├── main.rs          # Punto de entrada, configuración de terminal, bucle principal
 ├── app.rs           # Estado de la aplicación y lógica de actualización
 ├── db.rs            # Funciones de base de datos (CRUD sobre SQLite)
 ├── ui.rs            # Renderizado con Ratatui
 └── event.rs         # Manejo de eventos de teclado
```

## 🤝 Contribuciones

Nota: Este README forma parte de un tutorial práctico sobre la construcción de aplicaciones TUI con Rust, SQLite y Ratatui. El código fuente completo está disponible con fines educativos.
