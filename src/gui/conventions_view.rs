use crate::{
    configuration::{DeletionPolicy, Resolved, Scope},
    project_files::RepositoryPath,
    rust_projects::{RustCompatibility, RustConvention, RustInventory},
};
use eframe::egui;
use std::fmt::Display;

/// The effective conventions of each scope of a repository, declared and
/// deduced, computed by the resolution the corrections use.
pub(crate) struct ConventionsView;

impl ConventionsView {
    pub(crate) fn label(scope: &Scope) -> String {
        match scope {
            Scope::Language => "Dépôt (langage Rust)".to_owned(),
            Scope::Workspace(directory) => {
                format!("Espace de travail {}", RepositoryPath::display(directory))
            }
            Scope::Project(directory) => format!("Projet {}", RepositoryPath::display(directory)),
        }
    }

    pub(crate) fn show(ui: &mut egui::Ui, inventory: &RustInventory, selected: &Scope) {
        let convention = inventory.convention(selected);

        ui.heading(Self::label(selected));
        ui.add_space(6.0);

        if !convention.is_declared() {
            ui.label("Aucune convention Rust : la configuration native s’applique.");
        }

        egui::Grid::new("conventions")
            .num_columns(3)
            .spacing([24.0, 8.0])
            .striped(true)
            .show(ui, |ui| {
                Self::row(ui, "Chaîne Rust", convention.toolchain());
                Self::row(
                    ui,
                    "Version minimale (rust-version)",
                    convention.min_version(),
                );
                Self::row(
                    ui,
                    "Édition",
                    convention
                        .edition()
                        .map(|edition| edition.map(|edition| edition.as_str()))
                        .as_ref(),
                );
                Self::row(ui, "Resolver", convention.resolver().as_ref());
                Self::inheritance(ui, &convention);

                let deletions = inventory.configuration().automatic_deletions();

                ui.label("Suppressions automatiques");
                match &deletions {
                    Some(policy) => {
                        ui.label(policy.value().as_str());
                        ui.label(policy.to_string());
                    }
                    None => {
                        ui.label(DeletionPolicy::default().as_str());
                        ui.label("valeur par défaut");
                    }
                }
                ui.end_row();
            });
    }

    fn row<T: Display>(ui: &mut egui::Ui, name: &str, value: Option<&Resolved<T>>) {
        ui.label(name);

        match value {
            Some(value) => {
                ui.label(value.value().to_string());
                ui.label(value.to_string());
            }
            None => {
                ui.label("—");
                ui.label("non imposé");
            }
        }

        ui.end_row();
    }

    fn inheritance(ui: &mut egui::Ui, convention: &RustConvention) {
        let minimum = convention
            .min_version()
            .map(|version| version.value().clone());

        ui.label("Héritage de l’espace de travail");
        ui.label(
            if RustCompatibility::supports_inheritance(minimum.as_ref()) {
                "possible"
            } else {
                "impossible : valeurs littérales"
            },
        );
        ui.label("déduit de la version minimale");
        ui.end_row();
    }
}
