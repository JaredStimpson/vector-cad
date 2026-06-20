use crate::geometry::EntityId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartDimensionState {
    WaitingForPick,
    EditingValue { target: EntityId },
}
