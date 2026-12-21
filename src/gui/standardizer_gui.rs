use crate::{
    gui::{ConventionsView, OpenRepository, Page, ToolsPanel},
    tools::ToolContext,
};
use eframe::egui;
use std::{error::Error, path::PathBuf};

/// The graphical interface: one repository, one scope, its conventions, its
/// configuration files and its tools.
pub(crate) struct StandardizerGui {
    location: String,
    native: PathBuf,
    open: Option<OpenRepository>,
    tools: ToolsPanel,
    page: Page,
    message: String,
}

impl StandardizerGui {
    pub(crate) fn run(directory: PathBuf) -> Result<(), Box<dyn Error>> {
        let mut gui = Self {
            location: directory.display().to_string(),
            native: directory.clone(),
            open: None,
            tools: ToolsPanel::new(ToolContext::of(&directory)),
            page: Page::Conventions,
            message: String::new(),
        };

        gui.open_location();

        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Standardizer")
                .with_inner_size([860.0, 620.0])
                .with_min_inner_size([640.0, 420.0]),
            ..Default::default()
        };

        eframe::run_ui_native("standardizer", options, move |ui, _frame| gui.update(ui))?;

        Ok(())
    }

    /// Opens the repository holding the typed location, from its root even
    /// when a subdirectory is typed.
    fn open_location(&mut self) {
        let directory = if self.location == self.native.to_string_lossy() {
            self.native.clone()
        } else {
            PathBuf::from(&self.location)
        };

        match OpenRepository::open(&directory) {
            Ok(open) => {
                self.native = open.root().to_path_buf();
                self.location = open.root().display().to_string();
                self.message.clear();
                self.open = Some(open);
                self.select_scope(0);
            }
            Err(error) => {
                self.open = None;
                self.message = format!("Impossible d’ouvrir {} : {error}", directory.display());
            }
        }
    }

    /// Selects scope `number`, whose tools the tool page then shows.
    fn select_scope(&mut self, number: usize) {
        if let Some(open) = &mut self.open {
            self.tools = ToolsPanel::new(open.select(number));
        }
    }

    fn update(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Standardizer");
            ui.add_space(6.0);

            let busy = self.tools.is_busy();

            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Dépôt");

                    let field =
                        ui.add(egui::TextEdit::singleline(&mut self.location).desired_width(480.0));

                    if self.open.as_ref().is_some_and(OpenRepository::modified) {
                        if ui
                            .button("Abandonner les modifications et ouvrir")
                            .clicked()
                        {
                            self.open_location();
                        }
                    } else if ui.button("Ouvrir").clicked()
                        || (field.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter)))
                    {
                        self.open_location();
                    }
                });

                self.show_scope(ui);

                ui.horizontal(|ui| {
                    for page in Page::ALL {
                        ui.selectable_value(&mut self.page, page, page.label());
                    }
                });
            });

            if !self.message.is_empty() {
                ui.add(egui::Label::new(&self.message).selectable(true));
            }

            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                Page::Conventions => self.show_conventions(ui),
                Page::Configuration => self.show_configuration(ui),
                Page::Tools => match &self.open {
                    Some(open) if open.inventory().is_ok() => self.tools.show(ui),
                    _ => {
                        ui.label("Outils indisponibles pour ce dépôt.");
                    }
                },
            });
        });
    }

    fn show_scope(&mut self, ui: &mut egui::Ui) {
        let Some(open) = &self.open else {
            return;
        };
        let mut selected = open.scope();

        ui.horizontal(|ui| {
            ui.label("Portée");

            egui::ComboBox::from_id_salt("scope")
                .selected_text(ConventionsView::label(open.selected()))
                .show_ui(ui, |ui| {
                    for (number, scope) in open.scopes().iter().enumerate() {
                        ui.selectable_value(&mut selected, number, ConventionsView::label(scope));
                    }
                });
        });

        if selected != open.scope() {
            self.select_scope(selected);
        }
    }

    fn show_conventions(&mut self, ui: &mut egui::Ui) {
        let Some(open) = &self.open else {
            ui.label("Aucun dépôt ouvert.");
            return;
        };

        match open.inventory() {
            Ok(inventory) => ConventionsView::show(ui, inventory, open.selected()),
            Err(error) => {
                ui.colored_label(egui::Color32::from_rgb(200, 45, 45), error);
            }
        }
    }

    fn show_configuration(&mut self, ui: &mut egui::Ui) {
        let Some(open) = &mut self.open else {
            ui.label("Aucun dépôt ouvert.");
            return;
        };
        let (repository, editors) = open.editors();
        let mut saved = false;

        for editor in editors {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                editor.show(ui);

                if ui
                    .add_enabled(editor.is_modified(), egui::Button::new("Enregistrer"))
                    .clicked()
                {
                    match editor.save(repository) {
                        Ok(message) => {
                            self.message = message;
                            saved = true;
                        }
                        Err(error) => self.message = error.to_string(),
                    }
                }
            });
            ui.add_space(12.0);
        }

        if saved {
            // The conventions on display follow the saved configuration.
            open.reload();
            let scope = open.scope();
            self.select_scope(scope);
        }
    }
}
