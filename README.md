# Rust Hedge - ITW Coding Test

Welcome! This repository contains our coding test challenge in Rust. Your goal is to implement an _ask-side market map_.

We ask you to implement adding an order and matching entries in the map for a given price level.

---

## Overview

You will implement a limit order book for the "ask" (sell) side, supporting basic operations like:

- **Adding an order**
- **Matching incoming orders**
- **Querying price levels and entries**

using the provided input and output type definitions.

---

## File Structure

- `src/main.rs`  
  Contains input/output type definitions (`Entry`, `MatchResult`, `Level`, etc.). The main function is not used. You must not modify the type definition of the file but you can derive all the traits you need for them.

- `src/market_map.rs`  
  Where **your implementation** of the `AskMarketMap` lives. You will need to flesh out the struct definition and its methods with provided signatures.

- `src/test.rs`  
  Where we put some simple tests to check if solution is correct. Please DO NOT MODIFY THIS FILE AT ALL.

---

## Running tests

We expect your solution to pass the tests in `src/test.rs`.

To run and test your implementation:

```sh
cargo test
```

---

## Guidelines

- You _may_ add helper methods (in any file other than `test.rs` or new ones) or derive more traits on provided types as needed.
- Make sure your implementation passes all the provided tests.
- Vibe coding is fine as long as you can **fully** explain your code and the choices you made (comments included).
- There is not time constraints, your code will be reviewed at our office or if not possible in Google Meet.
- Create a repository on github and open a pull request with your changes, add @vafanassieff and @Pantamis as reviewer.

---

**Good luck!**
