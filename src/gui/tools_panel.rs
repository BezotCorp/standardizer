use crate::{
    running_operation::RunningOperation,
    tools::{BiomeInstallation, ToolContext, ToolManager, ToolOperation, ToolStatus},
};
use arboard::Clipboard;
use eframe::egui;
use standardizer_common::tools::Tool;
use std::{error::Error, time::Duration};

const CLIPBOARD_UNAVAILABLE: &str = "standardizer: clipboard unavailable";

/// The tools of the displayed context: what is shown is what `check` and `fix`
/// run there, and what an operation installs or removes.
pub(crate) struct ToolsPanel {
    context: ToolContext,
    tool: Tool,
    status: Option<ToolStatus>,
    message: String,
    clipboard: Option<Clipboard>,
    /// The operation waiting for the confirmation of the person.
    pending_removal: Option<ToolOperation>,
    running_operation: Option<RunningOperation>,
}

impl ToolsPanel {
    pub(crate) fn new(context: ToolContext) -> Self {
        let tool = Tool::Biome;
        let (status, message) = match ToolManager::status(tool, &context) {
            Ok(status) => (Some(status), String::new()),
            Err(error) => (None, error.to_string()),
        };

        Self {
            context,
            tool,
            status,
            message,
            clipboard: Clipboard::new().ok(),
            pending_removal: None,
            running_operation: None,
        }
    }

    /// Whether an operation is running or awaiting confirmation, during which
    /// the context must not change.
    pub(crate) fn is_busy(&self) -> bool {
        self.running_operation.is_some() || self.pending_removal.is_some()
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui) {
        self.collect_outcome();

        if self.running_operation.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }

        ui.label(format!("Contexte : {}", self.context.description()));
        self.show_selector(ui);

        ui.add_space(18.0);

        if self.status.is_some() {
            egui::Frame::group(ui.style()).show(ui, |ui| self.show_tool(ui));
        }

        self.show_message(ui);

        ui.add_space(18.0);
        ui.separator();
        ui.add_space(8.0);

        match self.tool {
            Tool::Biome => {
                ui.label("Seule l’installation gérée par Standardizer est concernée.");
            }
            Tool::Rustfmt => {
                ui.label("Rustfmt est géré par Rustup, pour la chaîne Rust de ce contexte.");
            }
        }

        self.show_confirmation(ui);
    }

    fn refresh(&mut self) -> Result<(), Box<dyn Error>> {
        self.status = Some(ToolManager::status(self.tool, &self.context)?);

        Ok(())
    }

    /// Takes the outcome of the running operation, once it is over.
    fn collect_outcome(&mut self) {
        let Some(outcome) = self
            .running_operation
            .as_ref()
            .and_then(RunningOperation::outcome)
        else {
            return;
        };

        self.message = outcome.unwrap_or_else(|error| error);
        self.running_operation = None;

        if let Err(error) = self.refresh() {
            self.message = format!("{}\nÉchec de l’actualisation : {error}", self.message);
        }
    }

    fn show_selector(&mut self, ui: &mut egui::Ui) {
        let previous_tool = self.tool;
        let enabled = self.running_operation.is_none() && self.pending_removal.is_none();
        let tool = &mut self.tool;

        ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal(|ui| {
                for candidate in ToolManager::MANAGED_TOOLS {
                    ui.selectable_value(tool, candidate, candidate.display_name());
                }
            });
        });

        if previous_tool != self.tool {
            match self.refresh() {
                Ok(()) => self.message.clear(),
                Err(error) => {
                    self.tool = previous_tool;
                    self.message = error.to_string();
                }
            }
        }
    }

    /// The state of the selected tool, and what can be done to it.
    fn show_tool(&mut self, ui: &mut egui::Ui) {
        let Self {
            context,
            tool,
            status,
            message,
            clipboard,
            pending_removal,
            running_operation,
        } = self;
        let tool = *tool;
        let Some(status) = status else {
            return;
        };

        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.heading(status.tool().display_name());
            ui.add_space(8.0);

            if status.active().is_some() {
                ui.label("Disponible");
            } else {
                ui.label("Non installé");
            }
        });
        ui.add_space(10.0);

        let required_version = match tool {
            Tool::Biome => BiomeInstallation::minimum_version()
                .map(|version| format!(">= {version}"))
                .unwrap_or_else(|error| error.to_string()),
            Tool::Rustfmt => context.rust().toolchain().map_or_else(
                || "Chaîne Rust native".to_owned(),
                |toolchain| format!("Chaîne {toolchain}"),
            ),
        };
        let managed_version = match tool {
            Tool::Biome => BiomeInstallation::managed_version()
                .map(|version| version.to_string())
                .unwrap_or_else(|error| error.to_string()),
            Tool::Rustfmt => "Déterminée par Rustup".to_owned(),
        };
        let active = status.active().is_some();
        let active_version = status
            .active_version()
            .unwrap_or_else(|| "Indisponible".to_owned());
        let active_source = status
            .active()
            .map_or("Aucune", |resolved| resolved.source().interface_label());
        let active_path = status
            .active()
            .map(|tool| tool.path().display().to_string())
            .unwrap_or_else(|| "Indisponible".to_owned());
        let managed_state = if status.managed_ready() {
            "Opérationnel"
        } else if status.managed_installed() {
            "Installation invalide"
        } else {
            "Non installé"
        };
        let managed_path_known = !status.managed_path().as_os_str().is_empty();
        let managed_path = if managed_path_known {
            status.managed_path().display().to_string()
        } else {
            "Indisponible".to_owned()
        };

        egui::Grid::new("tool_status")
            .num_columns(3)
            .spacing([24.0, 8.0])
            .striped(true)
            .show(ui, |ui| {
                Self::value_row(ui, clipboard, "Version requise", &required_version, true);
                Self::value_row(
                    ui,
                    clipboard,
                    match tool {
                        Tool::Biome => "Version gérée",
                        Tool::Rustfmt => "Version du composant",
                    },
                    &managed_version,
                    true,
                );
                Self::value_row(ui, clipboard, "Version active", &active_version, active);
                Self::value_row(ui, clipboard, "Source active", active_source, active);
                Self::value_row(ui, clipboard, "Chemin actif", &active_path, active);
                Self::value_row(
                    ui,
                    clipboard,
                    match tool {
                        Tool::Biome => "Installation Standardizer",
                        Tool::Rustfmt => "Composant Rustup",
                    },
                    managed_state,
                    false,
                );
                Self::value_row(
                    ui,
                    clipboard,
                    match tool {
                        Tool::Biome => "Chemin de l’installation",
                        Tool::Rustfmt => "Chemin du composant",
                    },
                    &managed_path,
                    managed_path_known,
                );
            });
        ui.add_space(16.0);

        let busy = running_operation.is_some() || pending_removal.is_some();

        ui.horizontal(|ui| {
            let install_label = if status.managed_ready() {
                "Réinstaller"
            } else if status.managed_installed() {
                "Réparer"
            } else {
                "Installer"
            };

            if ui
                .add_enabled(!busy, egui::Button::new(install_label))
                .clicked()
            {
                message.clear();

                if status.managed_installed() {
                    *pending_removal = Some(ToolOperation::Reinstall);
                } else {
                    *running_operation = Some(RunningOperation::start(
                        ToolOperation::Install,
                        tool,
                        context.clone(),
                    ));
                }
            }

            if ui
                .add_enabled(
                    !busy && status.managed_installed(),
                    egui::Button::new("Désinstaller"),
                )
                .clicked()
            {
                message.clear();
                *pending_removal = Some(ToolOperation::Uninstall);
            }

            if ui
                .add_enabled(!busy, egui::Button::new("Actualiser"))
                .clicked()
            {
                match ToolManager::status(tool, context) {
                    Ok(refreshed) => {
                        *status = refreshed;
                        *message = "État actualisé".to_owned();
                    }
                    Err(error) => {
                        *message = format!("Échec de l’actualisation : {error}");
                    }
                }
            }
        });

        if let Some(operation) = running_operation.as_ref() {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(operation.label());
            });
        }
    }

    fn show_message(&mut self, ui: &mut egui::Ui) {
        if self.message.is_empty() {
            return;
        }

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::Label::new(&self.message).selectable(true));

            if ui.small_button("Copier").clicked()
                && let Err(error) = Self::copy_text(&mut self.clipboard, &self.message)
            {
                eprintln!("{CLIPBOARD_UNAVAILABLE}: {error}");
            }
        });
    }

    /// Asks the person to confirm an operation that destroys something.
    fn show_confirmation(&mut self, ui: &mut egui::Ui) {
        let Some(operation) = self.pending_removal else {
            return;
        };
        let tool = self.tool;
        let Some(warning) = operation.warning(tool) else {
            return;
        };
        let color = match operation {
            ToolOperation::Uninstall => egui::Color32::from_rgb(200, 45, 45),
            ToolOperation::Install | ToolOperation::Reinstall => {
                egui::Color32::from_rgb(210, 130, 20)
            }
        };
        let action = operation.verb();

        egui::Window::new(format!("{action} {}", tool.display_name()))
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.set_max_width(440.0);

                egui::Frame::group(ui.style())
                    .stroke(egui::Stroke::new(2.0, color))
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Attention").strong().color(color));

                        ui.add_space(6.0);
                        ui.label(warning);
                    });

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    if ui.button("Annuler").clicked() {
                        self.pending_removal = None;
                    }

                    let confirm = egui::Button::new(
                        egui::RichText::new(action)
                            .color(egui::Color32::WHITE)
                            .strong(),
                    )
                    .fill(color);

                    if ui.add(confirm).clicked()
                        && let Some(operation) = self.pending_removal.take()
                    {
                        self.running_operation = Some(RunningOperation::start(
                            operation,
                            tool,
                            self.context.clone(),
                        ));
                    }
                });
            });
    }

    fn copy_text(clipboard: &mut Option<Clipboard>, text: &str) -> Result<(), Box<dyn Error>> {
        if clipboard.is_none() {
            *clipboard = Some(Clipboard::new()?);
        }

        let clipboard = clipboard.as_mut().ok_or("clipboard unavailable")?;

        clipboard.set_text(text.to_owned())?;

        Ok(())
    }

    fn value_row(
        ui: &mut egui::Ui,
        clipboard: &mut Option<Clipboard>,
        name: &str,
        value: &str,
        copyable: bool,
    ) {
        ui.label(name);
        ui.add(egui::Label::new(value).selectable(true));

        if copyable {
            if ui.small_button("Copier").clicked()
                && let Err(error) = Self::copy_text(clipboard, value)
            {
                eprintln!("{CLIPBOARD_UNAVAILABLE}: {error}");
            }
        } else {
            ui.label("");
        }

        ui.end_row();
    }
}
