use std::error::Error;
use toml_edit::{DocumentMut, Item, Table, TableLike, Value};

/// Access to one TOML property that leaves the rest of the document untouched.
pub(crate) struct TomlProperty;

impl TomlProperty {
    pub(crate) fn item<'a>(document: &'a DocumentMut, path: &[&str]) -> Option<&'a Item> {
        let (first, rest) = path.split_first()?;

        rest.iter().try_fold(document.get(first)?, |item, key| {
            item.as_table_like()?.get(key)
        })
    }

    pub(crate) fn string<'a>(document: &'a DocumentMut, path: &[&str]) -> Option<&'a str> {
        Self::item(document, path)?.as_str()
    }

    /// Whether `package.<key>` is inherited from the workspace.
    pub(crate) fn inherited(document: &DocumentMut, key: &str) -> bool {
        Self::item(document, &["package", key, "workspace"]).and_then(Item::as_bool) == Some(true)
    }

    pub(crate) fn table<'a>(
        document: &'a mut DocumentMut,
        path: &[&str],
    ) -> Result<&'a mut dyn TableLike, Box<dyn Error>> {
        let mut table: &mut dyn TableLike = document.as_table_mut();

        for key in path {
            if !table.contains_key(key) {
                table.insert(key, Item::Table(Table::new()));
            }

            table = table
                .get_mut(key)
                .and_then(Item::as_table_like_mut)
                .ok_or_else(|| format!("'{}' is not a TOML table", path.join(".")))?;
        }

        Ok(table)
    }

    pub(crate) fn set_string(
        document: &mut DocumentMut,
        path: &[&str],
        key: &str,
        value: &str,
    ) -> Result<(), Box<dyn Error>> {
        let table = Self::table(document, path)?;
        let mut replacement = Value::from(value);

        if let Some(current) = table.get(key) {
            let current = current
                .as_value()
                .or_else(|| current.as_table_like()?.get("workspace")?.as_value());

            if let Some(current) = current {
                *replacement.decor_mut() = current.decor().clone();
            }
        }

        match table.get_mut(key) {
            Some(item) => *item = Item::Value(replacement),
            None => {
                table.insert(key, Item::Value(replacement));
            }
        }

        if let Some(mut key) = table.key_mut(key) {
            // A former dotted `key.workspace` entry carries its spacing on the key.
            if key.leaf_decor().suffix().and_then(|suffix| suffix.as_str()) == Some("") {
                key.leaf_decor_mut().set_suffix(" ");
            }
        }

        Ok(())
    }

    /// Writes `value` as `key` of the `target` table of the document, and removes
    /// `key` from the `other` one: Cargo refuses it in both. Returns whether the
    /// document changed.
    pub(crate) fn place_exclusively(
        document: &mut DocumentMut,
        key: &str,
        value: &str,
        target: &str,
        other: &str,
    ) -> Result<bool, Box<dyn Error>> {
        let redundant = Self::item(document, &[other, key]).is_some();
        let conforming = Self::string(document, &[target, key]) == Some(value);

        if conforming && !redundant {
            return Ok(false);
        }

        if redundant {
            Self::table(document, &[other])?.remove(key);
        }

        if !conforming {
            Self::set_string(document, &[target], key, value)?;
        }

        Ok(true)
    }

    /// Writes `package.<key>.workspace = true`.
    pub(crate) fn set_inherited(
        document: &mut DocumentMut,
        key: &str,
    ) -> Result<(), Box<dyn Error>> {
        let table = Self::table(document, &["package"])?;
        let mut inherited = Table::new();
        let mut value = Value::from(true);

        if let Some(current) = table.get(key).and_then(Item::as_value) {
            *value.decor_mut() = current.decor().clone();
        }

        inherited.set_dotted(true);
        inherited.insert("workspace", Item::Value(value));

        match table.get_mut(key) {
            Some(item) => *item = Item::Table(inherited),
            None => {
                table.insert(key, Item::Table(inherited));
            }
        }

        if let Some(mut key) = table.key_mut(key) {
            key.leaf_decor_mut().set_suffix("");
        }

        Ok(())
    }
}
