/// The personal configuration of a developer, which stays local.
pub(crate) struct DeveloperConfiguration;

impl DeveloperConfiguration {
    pub(in crate::configuration) const PATH: &str = ".standardizer/dev.json";
}
