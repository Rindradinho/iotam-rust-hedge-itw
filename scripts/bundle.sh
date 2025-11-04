#! /usr/bin/env bash

rm itoam-rust-hedge-itw.bundle.gz
git bundle create itoam-rust-hedge-itw.bundle main
git bundle verify itoam-rust-hedge-itw.bundle
gzip itoam-rust-hedge-itw.bundle
