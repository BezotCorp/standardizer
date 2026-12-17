use std::ffi::OsString;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GitObjectId(OsString);

impl GitObjectId {
    pub(crate) fn new(value: OsString) -> Self {
        Self(value)
    }
}
