use crate::project_file::{FileLocation, Versioning};

pub(crate) struct File {
    location: FileLocation,
    versioning: Option<Versioning>,
}

impl File {
    pub(crate) fn new(location: FileLocation, versioning: Option<Versioning>) -> Self {
        Self {
            location,
            versioning,
        }
    }

    pub(crate) fn location(&self) -> &FileLocation {
        &self.location
    }

    pub(crate) fn versioning(&self) -> Option<&Versioning> {
        self.versioning.as_ref()
    }
}
