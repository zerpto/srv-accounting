use super::Model;

/// One page of a cursor-paged list.
#[derive(Debug)]
pub struct Page {
    pub items: Vec<Model>,
    /// Pass back as `cursor` for the next page; `None` on the last page.
    pub next_cursor: Option<String>,
}

/// The cursor was not one this list handed out.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidCursor;
