// SPDX-License-Identifier: AGPL-3.0-only
use super::{json, Failure, Notebook, MAX_BYTES};
use std::cell::RefCell;
thread_local! {
    static INPUT: RefCell<[u8; MAX_BYTES]> = const { RefCell::new([0; MAX_BYTES]) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}
// The caller copies bytes into the fixed buffer, then copies the response before its next call.
#[no_mangle]
pub extern "C" fn centl_abi_version() -> u32 { 1 }
#[no_mangle]
pub extern "C" fn centl_input() -> *mut u8 { INPUT.with(|i| i.as_ptr().cast()) }
#[no_mangle]
pub extern "C" fn centl_evaluate(len: usize) -> *const u8 {
    let result = INPUT.with(|i| {
        let input=i.borrow();
        let source=input.get(..len).and_then(|s| std::str::from_utf8(s).ok())
            .ok_or_else(|| Failure {line:1,message:"Invalid UTF-8 or input length.".into()})?;
        Notebook::default().run(source)
    });
    OUTPUT.with(|o| { let mut value=o.borrow_mut(); *value=json(&result); value.as_ptr() })
}
#[no_mangle]
pub extern "C" fn centl_output_len() -> usize { OUTPUT.with(|o|o.borrow().len()) }
