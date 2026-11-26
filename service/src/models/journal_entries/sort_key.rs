/// What a journal list is ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// The entry's date, then creation order.
    Date,
    /// Creation order.
    CreatedAt,
}
