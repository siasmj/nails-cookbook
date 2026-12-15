// Shared setup for system tests, like test/application_system_test_case.rb.
#![allow(dead_code, unused_imports)]

pub use cookbook::app::models::*;
pub use nails::prelude::*;
pub use nails::system_testing::*;
pub use nails::testing::{assert_difference, assert_no_difference, deliveries, fixture, fixture_id};

/// A browser session (`ApplicationSystemTestCase`) on a fresh copy of the
/// fixtures. A failing test saves a screenshot to tmp/screenshots/.
pub fn browser() -> SystemTest {
    SystemTest::new(cookbook::application)
}
