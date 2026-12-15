// This is config/application.rb: the app's code, compiled as a library so the
// binary and the test suite share it.

#[path = "../app/mod.rs"]
pub mod app;
#[path = "../config/routes.rs"]
pub mod routes;
#[path = "../db/migrate/mod.rs"]
pub mod migrate;
#[path = "../db/seeds.rs"]
pub mod seeds;

pub fn application() -> nails::Application {
    nails::Application::new("cookbook")
        .routes(routes::draw)
        .jobs(app::jobs::register)
        .cable(app::channels::register)
        .migrations(migrate::all())
        .seeds(seeds::run)
}
