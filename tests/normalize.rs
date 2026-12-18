#[path = "../src/normalize.rs"]
mod normalize;

use normalize::normalize;

#[test]
fn collapses_redundant_segments() {
    let got = normalize("./a/../b//c");
    assert_eq!(got.path, "b/c");
    assert!(!got.traversal);
    assert!(!got.absolute);
}

#[test]
fn keeps_absolute_root() {
    let got = normalize("/../../tmp//x");
    assert_eq!(got.path, "/tmp/x");
    assert!(got.traversal);
    assert!(got.absolute);
}

#[test]
fn keeps_relative_escape_visible() {
    let got = normalize("../../etc/passwd");
    assert_eq!(got.path, "../../etc/passwd");
    assert!(got.traversal);
}

#[test]
fn empty_and_dot_become_dot() {
    assert_eq!(normalize("").path, ".");
    assert_eq!(normalize(".").path, ".");
    assert_eq!(normalize("a/..").path, ".");
}

#[test]
fn plain_path_has_no_traversal() {
    let got = normalize("webhooks/2024/payload.json");
    assert_eq!(got.path, "webhooks/2024/payload.json");
    assert!(!got.traversal);
}

#[test]
fn absolute_single_slash() {
    let got = normalize("///");
    assert_eq!(got.path, "/");
    assert!(!got.traversal);
    assert!(got.absolute);
}

#[test]
fn cannot_escape_absolute_root() {
    let got = normalize("/..");
    assert_eq!(got.path, "/");
    assert!(got.traversal);
}
