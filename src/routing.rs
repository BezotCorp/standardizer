use standardizer_common::routes::Routing;
use std::error::Error;

pub(crate) fn load() -> Result<Routing, Box<dyn Error>> {
    #[cfg(feature = "ron")]
    let bytes = Routing::from_ron(include_str!("../data/routing.ron"))?.encode()?;

    #[cfg(feature = "ron")]
    let bytes = bytes.as_slice();

    #[cfg(all(not(feature = "ron"), feature = "bin"))]
    let bytes = include_bytes!("../data/routing.bin");

    Routing::decode(bytes)
}
