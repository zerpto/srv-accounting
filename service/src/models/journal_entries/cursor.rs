use chrono::NaiveDate;
use uuid::Uuid;

use super::SortKey;

/// Where a page ended: the sort value of its last entry, and its id.
pub struct Cursor {
    pub date: Option<NaiveDate>,
    pub id: Uuid,
}

impl Cursor {
    /// The opaque text handed to the client.
    pub fn encode(&self) -> String {
        let date = self.date.map(|d| d.to_string()).unwrap_or_default();
        hex::encode(format!("{date}|{}", self.id))
    }

    /// Reads a cursor back; `None` for text this list did not hand out, or
    /// one made for another sort order.
    pub fn decode(value: &str, key: SortKey) -> Option<Self> {
        let text = String::from_utf8(hex::decode(value).ok()?).ok()?;
        let (date, id) = text.split_once('|')?;
        let id = id.parse().ok()?;
        let date = match key {
            SortKey::Date => Some(date.parse().ok()?),
            SortKey::CreatedAt if date.is_empty() => None,
            SortKey::CreatedAt => return None,
        };
        Some(Self { date, id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_reads_back_only_for_its_own_sort_order() {
        let id = Uuid::now_v7();
        let date = NaiveDate::from_ymd_opt(2026, 10, 5);
        let text = Cursor { date, id }.encode();
        let back = Cursor::decode(&text, SortKey::Date).unwrap();
        assert_eq!((back.date, back.id), (date, id));
        assert!(Cursor::decode(&text, SortKey::CreatedAt).is_none());
        assert!(Cursor::decode("not a cursor", SortKey::Date).is_none());
    }
}
