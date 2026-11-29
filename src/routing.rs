use standardizer_common::routes::Routing;
use std::error::Error;

pub(crate) fn load() -> Result<Routing, Box<dyn Error>> {
    Routing::decode(include_bytes!("../data/routing.bin"))
}
