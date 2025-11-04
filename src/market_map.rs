/* Complete this file with your proposed implementation */

use crate::{Entry, Level, MatchResult, Price};

pub struct AskMarketMap {/* your choice here */}

impl AskMarketMap {
    /// Create a new instance of your ask half book.
    pub fn new() -> Self {
        todo!()
    }

    /// Add an entry to the ask half book.
    pub fn add_entry(&mut self, entry: Entry) {
        todo!()
    }

    /// Match a price against the ask market map.
    pub fn match_entry(&mut self, price: Price) -> MatchResult {
        todo!()
    }

    /// Get all ask price levels in your book in descending order by price
    pub fn get_all_price_levels(&self) -> impl IntoIterator<Item = Level> {
        [] // dummy iterator, replace with actual implementation
    }
    /// Get all entries in the book (order does not matter)
    pub fn get_all_entries(&self) -> impl IntoIterator<Item = Entry> {
        [] // dummy iterator, replace with actual implementation
    }
}
