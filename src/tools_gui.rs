use crate::runnung_operation::RunningOperation;
use crate::tools::{BiomeInstallation, ToolManager, ToolOperation};
use arboard::Clipboard;
use eframe::egui;
use standardizer_common::tools::Tool;
use std::{
    error::Error,
    path::PathBuf,
    sync::mpsc::{self, TryRecvError},
    thread,
    time::Duration,
};

const CLIPBOARD_UNAVAILABLE: &str = "standardizer: clipboard unavailable";

pub(crate) struct ToolsGui;

impl ToolsGui {
    pub(crate) fn run(project_root: Option<PathBuf>) -> Result<(), Box<dyn Error>> {
        let mut tool = Tool::Biome;
        let mut pending_removal: Option<ToolOperation> = None;
        let mut status = ToolManager::status(tool, project_root.as_deref())?;
        let mut message = String::new();
        let mut clipboard = Clipboard::new().ok();
        let mut running_operation: Option<RunningOperation> = None;
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Standardizer")
                .with_inner_size([760.0, 440.0])
                .with_min_inner_size([620.0, 360.0]),
            ..Default::default()
        };
        eframe::run_ui_native("standardizer", options, move |ui, _frame| {
            let operation_result = match running_operation.as_ref() {
                Some(operation) => match operation.receiver().try_recv() {
                    Ok(result) => Some(result),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => Some(Err(
                        "L’opération s’est interrompue de manière inattendue".to_owned(),
                    )),
                },
                None => None,
            };
            if let Some(result) = operation_result {
                message = match result {
                    Ok(result) => result,
                    Err(error) => error,
                };
                running_operation = None;
                match ToolManager::status(tool, project_root.as_deref()) {
                    Ok(new_status) => {
                        status = new_status;
                    }
                    Err(error) => {
                        message = format!("{message}\nStatus refresh failed: {error}",);
                    }
                }
            }
            if running_operation.is_some() {
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(8.0);
                ui.heading("Standardizer");
                ui.label("Gestionnaire d’outils");

                let previous_tool = tool;

                ui.add_enabled_ui(
                    running_operation.is_none() && pending_removal.is_none(),
                    |ui| {
                        ui.horizontal(|ui| {
                            for candidate in ToolManager::MANAGED_TOOLS {
                                ui.selectable_value(
                                    &mut tool,
                                    candidate,
                                    candidate.display_name(),
                                );
                            }
                        });
                    },
                );

                if previous_tool != tool {
                    match ToolManager::status(tool, project_root.as_deref()) {
                        Ok(new_status) => {
                            status = new_status;
                            message.clear();
                        }
                        Err(error) => {
                            tool = previous_tool;
                            message = error.to_string();
                        }
                    }
                }

                ui.add_space(18.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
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
                        Tool::Rustfmt => "Chaîne Rust active".to_owned(),
                    };

                    let managed_version = match tool {
                        Tool::Biome => BiomeInstallation::managed_version()
                            .map(|version| version.to_string())
                            .unwrap_or_else(|error| error.to_string()),
                        Tool::Rustfmt => "Déterminée par Rustup".to_owned(),
                    };
                    let active_version = status
                        .active_version()
                        .unwrap_or_else(|| "Indisponible".to_owned());
                    let active_source = status
                        .active()
                        .map(|resolved| match resolved.source().label() {
                            "project" => "Projet",
                            "standardizer" => "Standardizer",
                            "system" => "Système (PATH)",
                            _ => "Inconnue",
                        })
                        .unwrap_or("Aucune")
                        .to_owned();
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

                    let managed_path = if status.managed_path().as_os_str().is_empty() {
                        "Indisponible".to_owned()
                    } else {
                        status.managed_path().display().to_string()
                    };
                    egui::Grid::new("tool_status")
                        .num_columns(3)
                        .spacing([24.0, 8.0])
                        .striped(true)
                        .show(ui, |ui| {
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                "Version requise",
                                &required_version,
                                true,
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                match tool {
                                    Tool::Biome => "Version gérée",
                                    Tool::Rustfmt => "Version du composant",
                                },
                                &managed_version,
                                true,
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                "Version active",
                                &active_version,
                                status.active().is_some(),
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                "Source active",
                                &active_source,
                                status.active().is_some(),
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                "Chemin actif",
                                &active_path,
                                status.active().is_some(),
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                match tool {
                                    Tool::Biome => "Installation Standardizer",
                                    Tool::Rustfmt => "Composant Rustup",
                                },
                                managed_state,
                                false,
                            );
                            Self::value_row(
                                ui,
                                &mut clipboard,
                                match tool {
                                    Tool::Biome => "Chemin de l’installation",
                                    Tool::Rustfmt => "Chemin du composant",
                                },
                                &managed_path,
                                !status.managed_path().as_os_str().is_empty(),
                            );
                        });
                    ui.add_space(16.0);
                    let busy =
                        running_operation.is_some() || pending_removal.is_some();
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
                                pending_removal = Some(ToolOperation::Reinstall);
                            } else {
                                running_operation = Some(Self::start_install(tool));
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
                            pending_removal = Some(ToolOperation::Uninstall);
                        }
                        if ui
                            .add_enabled(!busy, egui::Button::new("Actualiser"))
                            .clicked()
                        {
                            match ToolManager::status(tool, project_root.as_deref()) {
                                Ok(new_status) => {
                                    status = new_status;
                                    message = "État actualisé".to_owned();
                                }
                                Err(error) => {
                                    message = format!("Échec de l’actualisation : {error}",);
                                }
                            }
                        }
                    });
                    if let Some(operation) = &running_operation {
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(match operation.label() {
                                "Installing" | "Installing..." => "Installation en cours…",
                                "Reinstalling" | "Reinstalling..." => "Réinstallation en cours…",
                                "Uninstalling" | "Uninstalling..." => "Désinstallation en cours…",
                                _ => "Opération en cours…",
                            });
                        });
                    }
                });
                if !message.is_empty() {
                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Label::new(&message).selectable(true));
                        if ui.small_button("Copier").clicked()
                            && let Err(error) = Self::copy_text(&mut clipboard, &message)
                        {
                            eprintln!("{CLIPBOARD_UNAVAILABLE}: {error}",);
                        }
                    });
                }
                ui.add_space(18.0);
                ui.separator();
                ui.add_space(8.0);
                match tool {
                    Tool::Biome => {
                        ui.label("Seule l’installation gérée par Standardizer est concernée.");
                    }
                    Tool::Rustfmt => {
                        ui.label("Rustfmt est géré par Rustup.");
                    }
                }

                if let Some(operation) = pending_removal.as_ref() {
                    let (title, warning, action, color) = match (tool, operation) {
                        (Tool::Biome, ToolOperation::Reinstall) => (
                            "Réinstaller Biome",
                            "La copie de Biome gérée par Standardizer sera remplacée. En cas d’échec, cette installation pourrait devenir indisponible. Les installations externes ne seront pas modifiées.",
                            "Réinstaller",
                            egui::Color32::from_rgb(210, 130, 20),
                        ),
                        (Tool::Biome, ToolOperation::Uninstall) => (
                            "Désinstaller Biome",
                            "La copie de Biome gérée par Standardizer sera supprimée. Les installations externes ne seront pas modifiées.",
                            "Désinstaller",
                            egui::Color32::from_rgb(200, 45, 45),
                        ),
                        (Tool::Rustfmt, ToolOperation::Reinstall) => (
                            "Réinstaller Rustfmt",
                            "Rustfmt sera désinstallé avant d’être réinstallé. En cas d’échec, Rustfmt pourrait rester indisponible pour tous les projets et applications utilisant la chaîne Rust active.",
                            "Réinstaller",
                            egui::Color32::from_rgb(210, 130, 20),
                        ),
                        (Tool::Rustfmt, ToolOperation::Uninstall) => (
                            "Désinstaller Rustfmt",
                            "Cette désinstallation affectera tous les projets et applications utilisant la chaîne Rust active, notamment les éditeurs de code. Cette opération ne concerne pas uniquement Standardizer.",
                            "Désinstaller",
                            egui::Color32::from_rgb(200, 45, 45),
                        ),
                        (_, ToolOperation::Install) => unreachable!(),
                    };

                    egui::Window::new(title)
                        .collapsible(false)
                        .resizable(false)
                        .show(ui.ctx(), |ui| {
                            ui.set_max_width(440.0);

                            egui::Frame::group(ui.style())
                                .stroke(egui::Stroke::new(2.0, color))
                                .inner_margin(12)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("Attention")
                                            .strong()
                                            .color(color),
                                    );

                                    ui.add_space(6.0);
                                    ui.label(warning);
                                });

                            ui.add_space(12.0);

                            ui.horizontal(|ui| {
                                if ui.button("Annuler").clicked() {
                                    pending_removal = None;
                                }

                                let confirm = egui::Button::new(
                                    egui::RichText::new(action)
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                )
                                .fill(color);

                                if ui.add(confirm).clicked() {
                                    match pending_removal.take() {
                                        Some(ToolOperation::Reinstall) => {
                                            running_operation =
                                                Some(Self::start_reinstall(tool));
                                        }
                                        Some(ToolOperation::Uninstall) => {
                                            running_operation =
                                                Some(Self::start_uninstall(tool));
                                        }
                                        _ => {}
                                    }
                                }
                            });
                        });
                }
            });
        })?;
        Ok(())
    }

    fn start_install(tool: Tool) -> RunningOperation {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let result = ToolManager::install(tool)
                .map(|path| format!("{} installé : {}", tool.display_name(), path.display(),))
                .map_err(|error| format!("Échec de l’installation : {error}",));
            let _ = sender.send(result);
        });
        RunningOperation::new(ToolOperation::Install, receiver)
    }

    fn start_reinstall(tool: Tool) -> RunningOperation {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let result = ToolManager::reinstall(tool)
                .map(|path| format!("{} réinstallé : {}", tool.display_name(), path.display(),))
                .map_err(|error| format!("Échec de la réinstallation : {error}",));

            let _ = sender.send(result);
        });
        RunningOperation::new(ToolOperation::Reinstall, receiver)
    }

    fn start_uninstall(tool: Tool) -> RunningOperation {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let result = ToolManager::uninstall(tool)
                .map(|removed| {
                    if removed {
                        format!("{} : installation désinstallée", tool.display_name(),)
                    } else {
                        format!("{} : aucune installation gérée", tool.display_name(),)
                    }
                })
                .map_err(|error| format!("Échec de la désinstallation : {error}",));

            let _ = sender.send(result);
        });
        RunningOperation::new(ToolOperation::Uninstall, receiver)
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
                eprintln!("{CLIPBOARD_UNAVAILABLE}: {error}",);
            }
        } else {
            ui.label("");
        }
        ui.end_row();
    }
}
