use crate::document::Units;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct DocumentSchema {
    pub schema_version: u32,
    pub units: Units,
}

impl Default for DocumentSchema {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            units: Units::Mm,
        }
    }
}
