/* Complete this file with your proposed implementation */

use crate::{Entry, EntryId, Level, MatchResult, Price, Quantity};

pub struct AskMarketMap {
    entries: Vec<Entry>,
    levels: Vec<Level>
}

impl AskMarketMap {
    /// Create a new instance of your ask half book.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            levels: Vec::new()}
    }

    /// Add an entry to the ask half book.
    pub fn add_entry(&mut self, entry: Entry) {
        let price : Price = entry.params.price;
        let qty : Quantity = entry.params.quantity;
        let entry_id : EntryId = entry.id.clone();

        self.entries.push(entry);
        self.add_or_update_levels(price, qty, entry_id);
    }

    pub fn add_or_update_levels(&mut self, price: Price, quantity: Quantity, entry_id: EntryId){

        match self.levels.iter_mut().find(|l| l.price == price){
            Some(level) => {
                level.quantity += quantity;
                level.entries.push(entry_id);
            }
            None => self.levels.push(Level
            {
                price,
                quantity,
                entries: vec![entry_id],
            })
        }
    }

    /// Match a price against the ask market map.
    pub fn match_entry(&mut self, price: Price) -> MatchResult {
        let mut matched_levels: Vec<&Level> = self.levels
            .iter()
            .filter(|p| p.price>=price)
            .collect();

        matched_levels.sort_by(|a, b| b.price.cmp(&a.price));

        let matched_prices:Vec<Price> = matched_levels
            .iter()
            .map(|l| l.price)
            .collect();


        let matched_entries:Vec<EntryId> = matched_levels
            .iter()
            .filter(|p| p.price>=price)
            .flat_map(|l| l.entries.clone())
            .collect();


        let matched_quantity: Quantity = matched_levels
            .iter()
            .filter(|&p| p.price>=price)
            .map(|l| l.quantity)
            .sum();

        self.entries.retain(|entry| !matched_entries.contains(&entry.id));
        self.levels.retain(|l| !matched_prices.contains(&l.price));

        MatchResult{
            levels: matched_prices,
            entries:matched_entries,
            quantity: matched_quantity
        }
    }

    /// Get all ask price levels in your book in descending order by price
    pub fn get_all_price_levels(&self) -> impl IntoIterator<Item = Level> {
        let mut levels= self.levels.clone();
        levels.sort_by(|a, b| b.price.cmp(&a.price));
        levels
    }
    /// Get all entries in the book (order does not matter)
    pub fn get_all_entries(&self) -> impl IntoIterator<Item = Entry> {
        let entries = self.entries.clone();// dummy iterator, replace with actual implementation
        entries
    }
}
