#![cfg(test)]

use std::thread;

use crate::folder_of_a_test::folder_of;

#[test]
fn the_folder_of_a_test_is_gone_when_the_test_ends() {
    let folder = folder_of("ends");
    folder.write("inside/file", "text");
    let path = folder.to_path_buf();
    drop(folder);
    assert!(!path.exists());
}

#[test]
fn the_folder_of_a_test_that_fails_is_gone_too() {
    let folder = folder_of("fails");
    folder.write("inside/file", "text");
    let path = folder.to_path_buf();
    let failed = thread::spawn(move || assert!(!folder.exists(), "this test fails on purpose"));
    assert!(failed.join().is_err());
    assert!(!path.exists());
}
