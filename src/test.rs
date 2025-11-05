/* DO NOT MODIFY THIS FILE */

use std::collections::HashMap;

use super::*;
use market_map::AskMarketMap;

struct EntryRef<'a> {
    id: &'a str,
    level: Price,
    quantity: Quantity,
}

static TEST_ENTRIES: [EntryRef<'static>; 8] = [
    EntryRef {
        id: "T1",
        level: 950,
        quantity: 600,
    },
    EntryRef {
        id: "T2",
        level: 1005,
        quantity: 500,
    },
    EntryRef {
        id: "T3",
        level: 970,
        quantity: 9100,
    },
    EntryRef {
        id: "T4",
        level: 1010,
        quantity: 5700,
    },
    EntryRef {
        id: "T5",
        level: 950,
        quantity: 500,
    },
    EntryRef {
        id: "T6",
        level: 1030,
        quantity: 2500,
    },
    EntryRef {
        id: "T7",
        level: 1040,
        quantity: 600,
    },
    EntryRef {
        id: "T8",
        level: 1030,
        quantity: 1000,
    },
];

fn on_test_entries() -> impl Iterator<Item = Entry> {
    TEST_ENTRIES.iter().map(|entry| Entry {
        id: entry.id.to_string(),
        params: EntryParams {
            quantity: entry.quantity,
            price: entry.level,
        },
    })
}

fn setup_ask_market_map() -> AskMarketMap {
    let mut market_map = AskMarketMap::new();

    on_test_entries().for_each(|entry| {
        market_map.add_entry(entry);
    });

    market_map
}

fn map_id_params(market_map: &AskMarketMap) -> HashMap<String, EntryParams> {
    market_map
        .get_all_entries()
        .into_iter()
        .map(|Entry { id, params }| (id, params))
        .collect::<HashMap<String, EntryParams>>()
}

fn assert_at_initial_state(market_map: &AskMarketMap) {
    let all_entries = map_id_params(market_map);

    // Verify entries
    assert_eq!(all_entries.len(), 8);

    on_test_entries().for_each(|Entry { id, params }| {
        assert_eq!(all_entries.get(&id), Some(&params));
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
            entries: vec![String::from("T7")],
        }
    );

    assert_eq!(
        levels[1],
        Level {
            price: 1030,
            quantity: 3500,
            entries: vec![String::from("T6"), String::from("T8")],
        }
    );

    assert_eq!(
        levels[2],
        Level {
            price: 1010,
            quantity: 5700,
            entries: vec![String::from("T4")],
        }
    );

    assert_eq!(
        levels[3],
        Level {
            price: 1005,
            quantity: 500,
            entries: vec![String::from("T2")],
        }
    );

    assert_eq!(
        levels[4],
        Level {
            price: 970,
            quantity: 9100,
            entries: vec![String::from("T3")],
        }
    );

    assert_eq!(
        levels[5],
        Level {
            price: 950,
            quantity: 1100,
            entries: vec![String::from("T1"), String::from("T5")],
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
    assert_eq!(results.quantity, 600);

    let level_prices: Vec<Price> = market_map
        .get_all_price_levels()
        .into_iter()
        .map(|l| l.price)
        .collect();
    assert_eq!(level_prices, vec![1030, 1010, 1005, 970, 950]);

    let all_entries = map_id_params(&market_map);
    assert_eq!(all_entries.len(), 7);
    assert!(
        TEST_ENTRIES
            .iter()
            .all(|&EntryRef { id, .. }| all_entries.contains_key(id) ^ (id == "T7"))
    );
}

#[test]
fn ask_single_bucket_multiple_matching() {
    let mut market_map = setup_ask_market_map();

    let results = market_map.match_entry(1000);

    assert_eq!(results.entries, vec!["T7", "T6", "T8", "T4", "T2"]);
    assert_eq!(results.levels, vec![1040, 1030, 1010, 1005]);
    assert_eq!(results.quantity, 10_300);

    let level_prices: Vec<Price> = market_map
        .get_all_price_levels()
        .into_iter()
        .map(|l| l.price)
        .collect();
    assert_eq!(level_prices, vec![970, 950]);
    let all_entries = map_id_params(&market_map);
    assert_eq!(all_entries.len(), 3);
    assert!(
        TEST_ENTRIES
            .iter()
            .all(|&EntryRef { id, .. }| all_entries.contains_key(id)
                ^ (["T4", "T2", "T6", "T7", "T8"].contains(&id)))
    );
}
