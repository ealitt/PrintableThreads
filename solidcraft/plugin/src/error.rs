//! Plugin errors, independent of the generated WIT bindings so the planner runs natively.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A field the user can correct.
    Invalid { field: String, reason: String },
    /// An app command refused or failed.
    Command { command: String, reason: String },
    /// A valid request this plugin does not handle.
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn invalid(field: &str, reason: &str) -> Error {
        Error::Invalid {
            field: field.into(),
            reason: reason.into(),
        }
    }
    pub fn command(command: &str, reason: impl ToString) -> Error {
        Error::Command {
            command: command.into(),
            reason: reason.to_string(),
        }
    }
}

/// The app's command surface: the same ids, parameters and replies as MCP and `solidcraft-cli`.
pub trait Host {
    fn run(&mut self, command: &str, args: Value) -> Result<Value>;
    fn log(&mut self, _message: &str) {}
    fn progress(&mut self, _fraction: f32, _message: &str) {}
    /// Replace the docked panel's table with `rows`; `show` also opens it. Hosts without
    /// panels ignore it.
    fn panel(&mut self, _rows: &[crate::panel::Row], _show: bool) {}
    /// Requests a populated form for another entry (capability `forms@0.1`).
    fn open_form(&mut self, _entry: &str, _params: Value) -> Result<()> {
        Err(Error::Unsupported(
            "Editing needs the interactive SolidCraft app.".into(),
        ))
    }
}
