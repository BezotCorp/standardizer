/// What a formatter would write for one file, and whether the file passes.
pub(crate) struct ToolProjection {
    content: Option<Vec<u8>>,
    passed: bool,
}

impl ToolProjection {
    pub(crate) fn unchanged(passed: bool) -> Self {
        Self {
            content: None,
            passed,
        }
    }

    pub(crate) fn formatted(content: Vec<u8>, passed: bool) -> Self {
        Self {
            content: Some(content),
            passed,
        }
    }

    pub(crate) fn into_parts(self) -> (Option<Vec<u8>>, bool) {
        (self.content, self.passed)
    }
}
