/// What `seed_default_chart` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedOutcome {
    /// The standard chart was inserted; the count is its number of accounts.
    Seeded(usize),
    /// The tenant's marker exists already (a replayed or concurrent event).
    AlreadySeeded,
    /// The tenant had accounts of its own, so nothing was added; the marker
    /// is written all the same so a replay never adds the chart later.
    SkippedExistingAccounts,
}
