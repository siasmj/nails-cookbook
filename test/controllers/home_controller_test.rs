use crate::test_helper::app;

#[test]
fn should_get_index() {
    let mut t = app();
    t.get(&t.path("root"));
    t.assert_response("success");
}

#[test]
fn should_get_about() {
    let mut t = app();
    t.get(&t.path("about"));
    t.assert_response("success");
}
