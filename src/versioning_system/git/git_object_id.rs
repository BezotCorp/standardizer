use std::ffi::OsString;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GitObjectId(OsString);

impl GitObjectId {
    pub(crate) fn as_os_str(&self) -> &std::ffi::OsStr {
        &self.0
    }

    pub(crate) fn new(value: OsString) -> Self {
        Self(value)
    }
}
