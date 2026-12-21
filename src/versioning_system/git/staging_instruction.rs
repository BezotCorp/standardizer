use std::error::Error;

use crate::versioning_system::StagingRequest;

/// What is persisted with each file of a transaction about its versioning: the
/// staging request, and whether the published result must be validated before
/// it is staged.
#[derive(Eq, PartialEq)]
pub(crate) struct StagingInstruction {
    request: StagingRequest,
    validation: bool,
}

impl StagingInstruction {
    const VALIDATION_PREFIX: &str = "validate ";

    /// A formatted source is always validated: its formatter may report errors
    /// it cannot fix.
    pub(crate) fn new(request: StagingRequest) -> Self {
        Self {
            validation: request.is_formatted(),
            request,
        }
    }

    pub(crate) fn request(&self) -> &StagingRequest {
        &self.request
    }

    pub(crate) fn into_request(self) -> StagingRequest {
        self.request
    }

    pub(crate) fn requires_validation(&self) -> bool {
        self.validation
    }

    /// Requires validation independently of the staging authority.
    pub(crate) fn with_validation(mut self) -> Self {
        self.validation = true;
        self
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut encoded = String::new();

        if self.validation {
            encoded.push_str(Self::VALIDATION_PREFIX);
        }

        encoded.push_str(&self.request.encode());
        encoded.into_bytes()
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        let explicit = bytes.strip_prefix(Self::VALIDATION_PREFIX.as_bytes());
        let request = StagingRequest::decode(explicit.unwrap_or(bytes))?;

        Ok(Self {
            validation: explicit.is_some() || request.is_formatted(),
            request,
        })
    }
}
