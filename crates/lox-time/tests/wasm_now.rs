// SPDX-FileCopyrightText: 2026 Helge Eichhorn <git@helgeeichhorn.de>
//
// SPDX-License-Identifier: MPL-2.0

//! Tests `Utc::now` and `Time::now` on `wasm32-unknown-unknown`.

#![cfg(all(target_family = "wasm", target_os = "unknown", feature = "js"))]

use lox_time::Time;
use lox_time::time_scales::Tai;
use lox_time::utc::Utc;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn test_utc_now() {
    let now = Utc::now();
    let (seconds, _) = now.to_unix_timestamp().unwrap();
    // 2026-01-01T00:00:00Z
    assert!(seconds > 1_767_225_600);
}

#[wasm_bindgen_test]
fn test_time_now() {
    let utc = Utc::now();
    let tai = Time::now(Tai);
    assert!(tai >= utc.to_time());
}
