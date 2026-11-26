/// Why a period could not be closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeriodError {
    /// It is closed already.
    AlreadyClosed,
    /// An earlier period, by `start_date`, is still open; periods close in
    /// order.
    PreviousPeriodOpen,
}
