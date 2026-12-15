// Shared setup for every test, like test/test_helper.rb.
#![allow(dead_code, unused_imports)]

pub use cookbook::app::channels::*;
pub use cookbook::app::jobs::*;
pub use cookbook::app::models::*;
pub use nails::prelude::*;
pub use nails::testing::*;

/// An integration session (`ActionDispatch::IntegrationTest`). Its database
/// changes roll back when it drops.
pub fn app() -> IntegrationTest {
    IntegrationTest::new(cookbook::application)
}

/// For model tests (`ActiveSupport::TestCase`): `let _db = setup();`
pub fn setup() -> TestTransaction {
    nails::testing::setup(cookbook::application)
}
