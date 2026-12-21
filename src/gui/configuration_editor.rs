use crate::{
    configuration::{Authority, Settings, StandardizerDirectory},
    durable_filesystem,
    transactions::TemporaryFile,
    versioning_system::GitRepository,
};
use eframe::egui;
use serde_json::{Map, Value};
use std::{error::Error, fs, io::ErrorKind, path::Path};

/// The editor of the configuration file of one authority. Its path is the one
/// the authority prescribes, and its content is validated by the parser the
/// corrections use.
pub(crate) struct ConfigurationEditor {
    authority: Authority,
    /// The content on disk when it was loaded, `None` when the file is absent.
    loaded: Option<Vec<u8>>,
    text: String,
    /// The fields of the root properties, as typed.
    fields: Vec<String>,
    error: Option<String>,
}

impl ConfigurationEditor {
    pub(crate) fn load(root: &Path, authority: Authority) -> Result<Self, Box<dyn Error>> {
        let loaded = Self::read(&root.join(authority.path()))?;
        let text = match &loaded {
            Some(content) => String::from_utf8(content.clone())
                .map_err(|_| format!("{} is not valid UTF-8", authority.path()))?,
            None => String::new(),
        };
        let mut editor = Self {
            authority,
            loaded,
            text,
            fields: vec![String::new(); Self::fields(authority).len()],
            error: None,
        };

        editor.refresh();

        Ok(editor)
    }

    /// The optional properties a form field edits, by authority: dotted path,
    /// label and accepted values.
    fn fields(
        authority: Authority,
    ) -> &'static [(&'static [&'static str], &'static str, &'static str)] {
        match authority {
            Authority::Team => &[
                (
                    &["rust", "version"],
                    "Version de Rust",
                    "\"1.85.0\", \"1.85\", \"stable\", \"beta\", \"nightly\"",
                ),
                (
                    &["rust", "min_version"],
                    "Version minimale",
                    "exception : une version, au plus égale à la précédente",
                ),
                (
                    &["rust", "edition"],
                    "Édition",
                    "exception : \"2015\", \"2018\", \"2021\" ou \"2024\"",
                ),
                (
                    &["versioning", "automatic_deletions"],
                    "Suppressions automatiques",
                    "\"never\", \"only_deletions_remaining\" ou \"always\"",
                ),
            ],
            Authority::Developer => &[(
                &["versioning", "automatic_deletions"],
                "Suppressions automatiques",
                "\"never\", \"only_deletions_remaining\" ou \"always\"",
            )],
        }
    }

    pub(crate) fn is_modified(&self) -> bool {
        self.loaded.as_deref().unwrap_or_default() != self.text.as_bytes()
    }

    /// Validates the text and copies its root properties into the fields.
    fn refresh(&mut self) {
        let document = if self.text.trim().is_empty() {
            Ok(Value::Object(Map::new()))
        } else {
            Settings::document(&self.text)
        };

        self.error = document
            .as_ref()
            .map_err(ToString::to_string)
            .and_then(|document| {
                Settings::from_value(document, self.authority)
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
            .err();

        if let Ok(document) = document {
            for (field, (path, _, _)) in self.fields.iter_mut().zip(Self::fields(self.authority)) {
                *field = Self::lookup(&document, path)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
            }
        }
    }

    fn lookup<'v>(document: &'v Value, path: &[&str]) -> Option<&'v Value> {
        path.iter().try_fold(document, |value, key| value.get(key))
    }

    /// Writes field `number` into the text: an empty field removes the
    /// property, and the objects it leaves empty.
    fn apply(&mut self, number: usize) -> Result<(), Box<dyn Error>> {
        let (path, _, _) = Self::fields(self.authority)[number];
        let mut document = if self.text.trim().is_empty() {
            Value::Object(Map::new())
        } else {
            Settings::document(&self.text)?
        };
        let value = self.fields[number].trim();

        Self::assign(
            &mut document,
            path,
            (!value.is_empty()).then(|| Value::from(value)),
        )?;

        self.text = if document.as_object().is_some_and(Map::is_empty) && self.loaded.is_none() {
            String::new()
        } else {
            format!("{}\n", serde_json::to_string_pretty(&document)?)
        };

        Ok(())
    }

    fn assign(
        document: &mut Value,
        path: &[&str],
        value: Option<Value>,
    ) -> Result<(), Box<dyn Error>> {
        let object = document
            .as_object_mut()
            .ok_or("the configuration must be a JSON object")?;
        let Some((key, rest)) = path.split_first() else {
            return Ok(());
        };

        if rest.is_empty() {
            match value {
                Some(value) => {
                    object.insert((*key).to_owned(), value);
                }
                None => {
                    object.remove(*key);
                }
            }

            return Ok(());
        }

        if value.is_none() && !object.contains_key(*key) {
            return Ok(());
        }

        let child = object
            .entry((*key).to_owned())
            .or_insert_with(|| Value::Object(Map::new()));

        Self::assign(child, rest, value)?;

        if child.as_object().is_some_and(Map::is_empty) {
            object.remove(*key);
        }

        Ok(())
    }

    pub(crate) fn show(&mut self, ui: &mut egui::Ui) {
        let title = match self.authority {
            Authority::Team => "Conventions de l’équipe",
            Authority::Developer => "Préférences personnelles",
        };
        let scope = match self.authority {
            Authority::Team => "versionné : partagé par tous les clones",
            Authority::Developer => "local : jamais versionné",
        };

        ui.heading(title);
        ui.label(format!("{} ({scope})", self.authority.path()));

        if self.loaded.is_none() {
            ui.label("Fichier absent : aucune valeur n’est imposée.");
        }

        ui.add_space(6.0);

        let mut changed = None;

        egui::Grid::new(("fields", self.authority.path()))
            .num_columns(2)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                for (number, (_, label, hint)) in Self::fields(self.authority).iter().enumerate() {
                    ui.label(*label);

                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.fields[number])
                                .hint_text("absent"),
                        )
                        .on_hover_text(*hint)
                        .changed()
                    {
                        changed = Some(number);
                    }

                    ui.end_row();
                }
            });

        if let Some(number) = changed {
            match self.apply(number) {
                Ok(()) => self.refresh(),
                Err(error) => self.error = Some(error.to_string()),
            }
        }

        ui.add_space(6.0);
        ui.label("Contenu complet (espaces de travail, projets, autonomes) :");

        if ui
            .add(
                egui::TextEdit::multiline(&mut self.text)
                    .code_editor()
                    .desired_rows(10)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.refresh();
        }

        match &self.error {
            Some(error) => {
                ui.colored_label(egui::Color32::from_rgb(200, 45, 45), error);
            }
            None => {
                ui.label("Configuration valide.");
            }
        }
    }

    /// Publishes the text, unless the file changed since it was loaded. An
    /// empty text removes the file: every property is optional.
    pub(crate) fn save(&mut self, repository: &GitRepository) -> Result<String, Box<dyn Error>> {
        if let Some(error) = &self.error {
            return Err(format!("configuration invalide : {error}").into());
        }

        let _lock = repository
            .try_fix_lock()?
            .ok_or("une correction est en cours : réessayez une fois terminée")?;
        let path = repository.root().join(self.authority.path());

        self.ensure_unchanged(&path)?;

        // Local data never appears in Git, not even for an instant.
        StandardizerDirectory::new(repository).protect()?;

        if self.text.trim().is_empty() {
            self.ensure_unchanged(&path)?;
            if self.loaded.is_some() {
                fs::remove_file(&path)?;
                if let Some(parent) = path.parent() {
                    durable_filesystem::sync_directory(parent)?;
                }
            }

            self.loaded = None;
            self.text.clear();

            return Ok(format!("{} supprimé", self.authority.path()));
        }

        let directory = path.parent().ok_or("invalid configuration path")?;
        let name = path.file_name().ok_or("invalid configuration path")?;
        let mut temporary = name.to_owned();

        temporary.push(".saving");
        fs::create_dir_all(directory)?;

        let permissions = match fs::metadata(&path) {
            Ok(metadata) => Some(metadata.permissions()),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };

        let temporary = TemporaryFile::create_new(
            directory.join(temporary),
            self.text.as_bytes(),
            permissions,
        )?;

        if let Err(error) = self.ensure_unchanged(&path) {
            temporary.discard()?;
            return Err(error);
        }

        temporary.replace(&path)?;
        self.loaded = Some(self.text.as_bytes().to_vec());

        Ok(format!("{} enregistré", self.authority.path()))
    }

    fn ensure_unchanged(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        if Self::read(path)? != self.loaded {
            return Err(format!(
                "{} a été modifié entre-temps : rechargez-le avant de l’enregistrer",
                self.authority.path()
            )
            .into());
        }

        Ok(())
    }

    fn read(path: &Path) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
        let parent = path.parent().ok_or("invalid configuration path")?;

        match fs::symlink_metadata(parent) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(format!("invalid directory {}", parent.display()).into()),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        }
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() => Ok(Some(fs::read(path)?)),
            Ok(_) => Err(format!("{} is not a regular file", path.display()).into()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}
