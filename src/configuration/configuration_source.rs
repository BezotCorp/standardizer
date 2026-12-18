use crate::configuration::{Authority, settings::Settings};

pub(crate) struct ConfigurationSource {
    authority: Authority,
    settings: Settings,
}

impl ConfigurationSource {
    pub(crate) fn new(authority: Authority, settings: Settings) -> Self {
        Self {
            authority,
            settings,
        }
    }

    pub(crate) fn authority(&self) -> Authority {
        self.authority
    }

    pub(crate) fn settings(&self) -> &Settings {
        &self.settings
    }
}
