use semver::Version;
use standardizer_common::tools::ToolConfiguration;
use std::error::Error;

pub(crate) fn load() -> Result<ToolConfiguration, Box<dyn Error>> {
    #[cfg(feature = "ron")]
    let bytes = ToolConfiguration::from_ron(include_str!("../../data/tools.ron"))?.encode()?;

    #[cfg(feature = "ron")]
    let bytes = bytes.as_slice();

    #[cfg(all(not(feature = "ron"), feature = "bin"))]
    let bytes = include_bytes!("../../data/tools.bin");

    let configuration = ToolConfiguration::decode(bytes)?;

    for definition in configuration.tools() {
        let minimum = Version::parse(definition.minimum_version())?;

        let managed = Version::parse(definition.managed_version())?;

        if managed < minimum {
            return Err(format!(
                "{} managed version {} is older than minimum supported version {}",
                definition.id().name(),
                managed,
                minimum,
            )
            .into());
        }
    }

    Ok(configuration)
}
