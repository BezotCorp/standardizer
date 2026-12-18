use crate::{project_file::FileLocation, versioning_system::Versioning};

pub(crate) struct FileEntity {
    location: FileLocation,
    versioning: Option<Versioning>,
}

impl FileEntity {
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
