use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct DimensionId(pub Uuid);

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Dimension {
    pub id: DimensionId,
    pub label: String,
    pub value: f32,
}
