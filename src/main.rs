mod market_map;

type Price = u32;
type Quantity = u32;
type EntryId = &'static str;

#[derive(Debug, PartialEq, Copy, Clone)]
/// A trade entry in the ask market map
struct Entry {
    id: EntryId,
    level: Price,
    quantity: Quantity,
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

#[derive(Debug, PartialEq)]
/// A price level in the ask market map
struct Level {
    price: Price,
    quantity: Quantity,
    entries: Vec<EntryId>,
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use market_map::AskMarketMap;

    static TEST_ENTRIES: [Entry; 8] = [
        Entry {
            id: "T1",
            level: 950,
            quantity: 600,
        },
        Entry {
            id: "T2",
            level: 1005,
            quantity: 500,
        },
        Entry {
            id: "T3",
            level: 970,
            quantity: 9100,
        },
        Entry {
            id: "T4",
            level: 1010,
            quantity: 5700,
        },
        Entry {
            id: "T5",
            level: 950,
            quantity: 500,
        },
        Entry {
            id: "T6",
            level: 1030,
            quantity: 2500,
        },
        Entry {
            id: "T7",
            level: 1040,
            quantity: 600,
        },
        Entry {
            id: "T8",
            level: 1030,
            quantity: 1000,
        },
    ];

    fn setup_ask_market_map() -> AskMarketMap {
        let mut market_map = AskMarketMap::new();

        TEST_ENTRIES.iter().copied().for_each(|entry| {
            market_map.add_entry(entry);
        });

        market_map
    }

    fn assert_at_initial_state(market_map: &AskMarketMap) {
        let all_entries = market_map
            .get_all_entries()
            .into_iter()
            .map(|e| (e.id, e))
            .collect::<HashMap<EntryId, Entry>>();

        // Verify entries
        assert_eq!(all_entries.len(), 8);

        TEST_ENTRIES.iter().for_each(|entry| {
            assert_eq!(all_entries.get(entry.id), Some(entry));
        });

        // Verify levels
        let levels = market_map
            .get_all_price_levels()
            .into_iter()
            .collect::<Vec<Level>>();
        assert_eq!(levels.len(), 6);

        let level_prices: Vec<Price> = levels.iter().map(|l| l.price).collect();
        assert_eq!(level_prices, vec![1040, 1030, 1010, 1005, 970, 950]);

        assert_eq!(
            levels[0],
            Level {
                price: 1040,
                quantity: 600,
                entries: vec!["T7"],
            }
        );

        assert_eq!(
            levels[1],
            Level {
                price: 1030,
                quantity: 3500,
                entries: vec!["T6", "T8"],
            }
        );

        assert_eq!(
            levels[2],
            Level {
                price: 1010,
                quantity: 5700,
                entries: vec!["T4"],
            }
        );

        assert_eq!(
            levels[3],
            Level {
                price: 1005,
                quantity: 500,
                entries: vec!["T2"],
            }
        );

        assert_eq!(
            levels[4],
            Level {
                price: 970,
                quantity: 9100,
                entries: vec!["T3"],
            }
        );

        assert_eq!(
            levels[5],
            Level {
                price: 950,
                quantity: 1100,
                entries: vec!["T1", "T5"],
            }
        );
    }

    #[test]
    fn ask_verify_input_data() {
        let market_map = setup_ask_market_map();
        assert_at_initial_state(&market_map);
    }

    #[test]
    fn ask_single_bucket_no_matching_level() {
        let mut market_map = setup_ask_market_map();

        let results = market_map.match_entry(1050);

        assert!(results.levels.is_empty());
        assert!(results.entries.is_empty());
        assert_eq!(results.quantity, 0);

        assert_at_initial_state(&market_map);
    }

    #[test]
    fn ask_single_bucket_matching_level_in_updated_bucket() {
        let mut market_map = setup_ask_market_map();

        let results = market_map.match_entry(1035);

        assert_eq!(results.levels, vec![1040]);
        assert_eq!(results.entries, vec!["T7"]);
        assert_eq!(results.quantity, 0);

        let level_prices: Vec<Price> = market_map
            .get_all_price_levels()
            .into_iter()
            .map(|l| l.price)
            .collect();
        assert_eq!(level_prices, vec![1030, 1010, 1005, 970, 950]);

        let all_entries = market_map
            .get_all_entries()
            .into_iter()
            .map(|e| (e.id, e))
            .collect::<HashMap<EntryId, Entry>>();
        assert_eq!(all_entries.len(), 7);
        assert!(
            TEST_ENTRIES
                .iter()
                .all(|&Entry { id, .. }| all_entries.contains_key(id) ^ (id == "T7"))
        );
    }

    #[test]
    fn ask_single_bucket_multiple_matching_levels() {
        let mut market_map = setup_ask_market_map();

        let results = market_map.match_entry(1030);

        assert_eq!(results.levels, vec![1040, 1030]);
        assert_eq!(results.entries, vec!["T7", "T6", "T8"]);
        assert_eq!(results.quantity, 0);

        let level_prices: Vec<Price> = market_map
            .get_all_price_levels()
            .into_iter()
            .map(|l| l.price)
            .collect();
        assert_eq!(level_prices, vec![1010, 1005, 970, 950]);

        let all_entries = market_map
            .get_all_entries()
            .into_iter()
            .map(|e| (e.id, e))
            .collect::<HashMap<EntryId, Entry>>();
        assert_eq!(all_entries.len(), 5);
        assert!(TEST_ENTRIES.iter().all(
            |Entry { id, .. }| all_entries.contains_key(id) ^ (["T7", "T6", "T8"].contains(id))
        ));
    }

    #[test]
    fn ask_single_bucket_multiple_matching_with_hedged_trades() {
        let mut market_map = setup_ask_market_map();

        let results = market_map.match_entry(1000);

        assert_eq!(results.levels, vec![1040, 1030, 1010, 1005]);
        assert_eq!(results.quantity, 6200);

        let level_prices: Vec<Price> = market_map
            .get_all_price_levels()
            .into_iter()
            .map(|l| l.price)
            .collect();
        assert_eq!(level_prices, vec![970, 950]);
        let all_entries = market_map
            .get_all_entries()
            .into_iter()
            .map(|e| (e.id, e))
            .collect::<HashMap<EntryId, Entry>>();
        assert_eq!(all_entries.len(), 3);
        assert!(
            TEST_ENTRIES
                .iter()
                .all(|Entry { id, .. }| all_entries.contains_key(id)
                    ^ (["T4", "T2", "T6", "T7", "T8"].contains(id)))
        );
    }
}
