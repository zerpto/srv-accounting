use super::Model;
use crate::models::_entities::journal_lines;

/// An entry with its lines, in the order they were given.
#[derive(Debug)]
pub struct Detail {
    pub entry: Model,
    pub lines: Vec<journal_lines::Model>,
}
