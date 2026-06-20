pub trait ConstraintSolver {
    fn solve(&mut self) -> anyhow::Result<()>;
}
