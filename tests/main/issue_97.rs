// Copyright (c) 2023 CtrlC developers
// Licensed under the Apache License, Version 2.0
// <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT
// license <LICENSE-MIT or http://opensource.org/licenses/MIT>,
// at your option. All files in the project carrying such
// notice may not be copied, modified, or distributed except
// according to those terms.

#[macro_use]
mod harness;
use harness::{platform, run_harness};

mod test_signal_hook;
use test_signal_hook::run_signal_hook;

fn expect_multiple_handlers() {
    #[cfg(not(windows))]
    match ctrlc::try_set_handler(|| {}) {
        Err(ctrlc::Error::MultipleHandlers) => {}
        _ => panic!("Expected Error::MultipleHandlers"),
    }
}

fn set_handler_after_failed_init() {
    // The previous `try_set_handler()` call failed, so overwriting the existing
    // handler must still work (and must not initialize the semaphore twice).
    #[cfg(not(windows))]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        ctrlc::set_handler(move || {
            let _ = tx.send(());
        })
        .unwrap();

        unsafe {
            platform::raise_ctrl_c();
        }

        rx.recv_timeout(std::time::Duration::from_secs(10))
            .expect("Ctrl-C handler was not called");

        match ctrlc::try_set_handler(|| {}) {
            Err(ctrlc::Error::MultipleHandlers) => {}
            _ => panic!("Expected Error::MultipleHandlers"),
        }
    }
}

fn tests() {
    run_tests!(run_signal_hook);
    run_tests!(expect_multiple_handlers);
    run_tests!(set_handler_after_failed_init);
}

fn main() {
    run_harness(tests);
}
