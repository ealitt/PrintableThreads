//! Printable Threads for SolidCraft: a WebAssembly command plugin.
//!
//! The planner (`spec`, `build`, `faces`, `ops`) is plain Rust over a [`error::Host`] trait, so
//! it is unit-tested natively and replayed through `solidcraft-cli` by the `pt-dev` tool. The
//! guest glue below binds that trait to SolidCraft's `craft:plugin` WIT imports.

pub mod build;
pub mod error;
pub mod faces;
pub mod manifest;
pub mod ops;
pub mod panel;
pub mod spec;

#[cfg(target_arch = "wasm32")]
mod guest {
    #[cfg(not(feature = "panel"))]
    wit_bindgen::generate!({ path: "wit", world: "printable-threads" });
    #[cfg(feature = "panel")]
    wit_bindgen::generate!({ path: "wit-panel", world: "printable-threads-panel" });

    use crate::error::{Error, Host, Result};
    use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
    use craft::plugin::{commands, control, forms, log};
    use exports::craft::plugin::entry::Guest;
    use serde_json::Value;

    struct Wasm;

    fn from_host(command: &str, e: PluginError) -> Error {
        match e {
            PluginError::CommandFailed(f) => Error::Command {
                command: f.command,
                reason: f.reason,
            },
            PluginError::InvalidInput(f) => Error::Invalid {
                field: f.field,
                reason: f.reason,
            },
            PluginError::Unsupported(s) => Error::Unsupported(s),
            other => Error::Command {
                command: command.into(),
                reason: format!("{other:?}"),
            },
        }
    }

    impl Host for Wasm {
        fn run(&mut self, command: &str, args: Value) -> Result<Value> {
            if control::cancelled() {
                return Err(Error::Unsupported("Cancelled.".into()));
            }
            let reply =
                commands::run(command, &args.to_string()).map_err(|e| from_host(command, e))?;
            Ok(serde_json::from_str(&reply).unwrap_or(Value::Null))
        }
        fn log(&mut self, message: &str) {
            log::log(log::Level::Info, message);
        }
        fn progress(&mut self, fraction: f32, message: &str) {
            control::progress(fraction, message);
        }
        fn open_form(&mut self, entry: &str, params: Value) -> Result<()> {
            forms::open(entry, &params.to_string()).map_err(|e| match e {
                PluginError::Unsupported(_) => Error::Unsupported(
                    "Edit opens a form, so it needs the SolidCraft window. Call create or apply with the recipe from list and \"replace\" instead.".into(),
                ),
                other => from_host("forms.open", other),
            })
        }
        #[cfg(feature = "panel")]
        fn panel(&mut self, rows: &[crate::panel::Row], show: bool) {
            panel::update(rows, show);
        }
    }

    /// The docked panel: its declarations and data, through the `ui` imports.
    #[cfg(feature = "panel")]
    mod panel {
        use super::craft::plugin::types::{Datum, Value};
        use super::craft::plugin::ui;
        use super::exports::craft::plugin::ui_provider;
        use crate::panel::{BIND, COLUMNS, Cell, HELP, ON_EDIT, PANEL, Row, TITLE, TOOLBAR};

        /// Panels may be missing (a headless run, a scratch preview): the thread is still made.
        pub fn update(rows: &[Row], show: bool) {
            let mut data = vec![];
            for (i, row) in rows.iter().enumerate() {
                for (key, cell) in row {
                    let value = match cell {
                        Cell::Text(t) => Value::Text(t.clone()),
                        Cell::Number(n) => Value::Number(*n),
                        Cell::Integer(n) => Value::Integer(*n),
                    };
                    data.push(Datum { path: format!("{BIND}/{i}/{key}"), value });
                }
            }
            let _ = ui::clear_data(PANEL);
            if !data.is_empty() {
                let _ = ui::set_data(PANEL, &data);
            }
            if show {
                let _ = ui::show_panel(PANEL, true);
            }
        }

        pub fn declarations() -> ui::Declarations {
            use ui::{ButtonSpec, Column, DockZone, Layout, Node, PanelSpec, SelectionMode, TableSpec, Widget};
            let toolbar = TOOLBAR
                .iter()
                .map(|(label, entry)| ButtonSpec { label: (*label).into(), icon: None, entry: (*entry).into() })
                .collect();
            let columns = COLUMNS
                .iter()
                .map(|(key, label, unit)| Column { key: (*key).into(), label: (*label).into(), unit: unit.map(String::from) })
                .collect();
            ui::Declarations {
                ui_version: 1,
                panels: vec![PanelSpec {
                    id: PANEL.into(),
                    title: TITLE.into(),
                    zones: vec![DockZone::Left, DockZone::Right],
                    layout: Layout {
                        root: 0,
                        nodes: vec![
                            Node { widget: Widget::Group(vec![1, 2, 3]) },
                            Node { widget: Widget::Toolbar(toolbar) },
                            Node {
                                widget: Widget::Table(TableSpec {
                                    bind: BIND.into(),
                                    row_id: "id".into(),
                                    columns,
                                    select: SelectionMode::Single,
                                    on_select: None,
                                    on_edit: Some(ON_EDIT.into()),
                                }),
                            },
                            Node { widget: Widget::Text(HELP.into()) },
                        ],
                    },
                }],
                workspaces: vec![],
            }
        }

        pub struct Provider;

        impl ui_provider::Guest for Provider {
            fn describe() -> ui::Declarations {
                declarations()
            }
            // Panel actions run as ordinary entries (list, edit), which do the work.
            fn on_event(_event: ui::UiEvent) -> Result<(), super::PluginError> {
                Ok(())
            }
            fn on_enter(_workspace: String) -> Result<(), super::PluginError> {
                Ok(())
            }
            fn on_exit(_workspace: String) -> Result<(), super::PluginError> {
                Ok(())
            }
        }
    }

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> std::result::Result<String, PluginError> {
            match crate::ops::execute(&mut Wasm, &entry, &params) {
                Ok(v) => Ok(v.to_string()),
                Err(Error::Invalid { field, reason }) => {
                    Err(PluginError::InvalidInput(FieldFailure { field, reason }))
                }
                Err(Error::Command { command, reason }) => {
                    Err(PluginError::CommandFailed(CommandFailure {
                        command,
                        reason,
                    }))
                }
                Err(Error::Unsupported(s)) => Err(PluginError::Unsupported(s)),
            }
        }
    }

    #[cfg(feature = "panel")]
    impl exports::craft::plugin::ui_provider::Guest for Plugin {
        fn describe() -> craft::plugin::ui::Declarations {
            <panel::Provider as exports::craft::plugin::ui_provider::Guest>::describe()
        }
        fn on_event(event: craft::plugin::ui::UiEvent) -> std::result::Result<(), PluginError> {
            <panel::Provider as exports::craft::plugin::ui_provider::Guest>::on_event(event)
        }
        fn on_enter(workspace: String) -> std::result::Result<(), PluginError> {
            <panel::Provider as exports::craft::plugin::ui_provider::Guest>::on_enter(workspace)
        }
        fn on_exit(workspace: String) -> std::result::Result<(), PluginError> {
            <panel::Provider as exports::craft::plugin::ui_provider::Guest>::on_exit(workspace)
        }
    }

    export!(Plugin);
}
