// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The proof that a warm pass of the worker allocates nothing, frees nothing and opens no file
//! (WardBeckSystems/WBSps.ca-Site-building-tools#64). The looks of the opener thread run between the passes, not counted.

use super::recording_tests::Console;
use super::tests::rack_in_use;
use std::time::{Duration, Instant};
use wbs_pass_proof::{watch, Counting, Found};
use wbs_rackio::block_loop::BlockWorker;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Does `passes` passes, and gives what the passes alone allocated, freed and opened.
fn watched(console: &mut Console, passes: usize) -> Found {
    let mut total = Found::NOTHING;
    for _pass in 0..passes {
        console.feed(|_, _| true);
        let found = watch(|| {
            console.worker.pass();
        });
        total.allocations += found.allocations;
        total.releases += found.releases;
        total.file_opens += found.file_opens;
        console.look();
    }
    total
}

#[test]
fn a_warm_pass_allocates_nothing_and_opens_no_file() {
    let _alone = rack_in_use();
    let mut console = Console::new();
    console.patch();
    console.settle();
    // Longer than a second of real time: the reader marks are due in it.
    let started = Instant::now();
    let mut passes = 0;
    while passes < 500 || started.elapsed() < Duration::from_millis(1200) {
        assert_eq!(watched(&mut console, 50), Found::NOTHING, "after {passes} warm passes");
        passes += 50;
    }

    // With the `PRE EQ` and the POST FADER INSERT in, and a return on each.
    console.add_source(&crate::before_equaliser_return_flow(0));
    console.add_source(&crate::after_fader_return_flow(0));
    let body = serde_json::json!({"ch": 1, "ins_pre_eq": true, "ins_post": true});
    crate::post(body.as_object().expect("an object")).expect("the rack takes the body");
    console.settle();
    console.run(50, |_, _| true);
    assert_eq!(watched(&mut console, 100), Found::NOTHING, "in passes with the INSERT points in");
    assert!(console.worker.returns[crate::BEFORE_EQUALISER_SLOT].reader.is_some() && console.worker.returns[crate::AFTER_FADER_SLOT].reader.is_some(), "both returns are read");

    // The settings change and a source is made again while the audio runs: the opener thread does the work of it.
    console.change();
    assert_eq!(watched(&mut console, 100), Found::NOTHING, "in the passes after a change of the settings");
    console.make_again("test-first", 2);
    assert_eq!(watched(&mut console, 100), Found::NOTHING, "in the passes after a source was made again");
    assert!(console.worker.inputs[0].reader.as_ref().is_some_and(|reader| reader.reader().channels() == 2), "the new flow is read");
}
