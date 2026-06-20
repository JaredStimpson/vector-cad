#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrimToolState {
    WaitingForCuttingEntities,
    TrimmingSegments,
}
