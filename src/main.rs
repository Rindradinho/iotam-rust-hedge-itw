/* Do not modify type and struct definitions of this file
you can derive more traits on them if you wish */

type Price = u32;
/// Signed quantity: positive sign is considered a buy, negative sign is considered a sell
type Quantity = i32;
type EntryId = String;

#[derive(Copy, Clone, Debug, PartialEq)]
struct EntryParams {
    quantity: Quantity,
    price: Price,
}

#[derive(Debug, PartialEq, Clone)]
/// A trade entry in the ask market map
struct Entry {
    id: EntryId,
    params: EntryParams,
}

#[derive(Debug, PartialEq)]
/// The result of a match operation
struct MatchResult {
    /// The price levels that were matched in descending order
    levels: Vec<Price>,
    /// The entries that were matched in matching order
    entries: Vec<EntryId>,
    // Matched quantity
    quantity: Quantity,
}

#[derive(Debug, PartialEq, Clone)]
/// A price level in the ask market map
struct Level {
    price: Price,
    quantity: Quantity,
    entries: Vec<EntryId>,
}

/// Module containing your implementation of the ask market map
mod market_map;

fn main() {
    println!("Run cargo test to run the tests");
}

#[cfg(test)]
mod test;
