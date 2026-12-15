use nails::Routes;
#[allow(unused_imports)]
use crate::app::controllers::*;

pub fn draw(r: &mut Routes) {
    r.resources::<RecipesController>("recipes");
    r.get("/about", HomeController::about);
    // Define your application routes per the DSL in the Nails routing docs.

    // Reveal health status on /up that returns 200 if the app boots with no
    // exceptions, otherwise 500. Can be used by load balancers and uptime
    // monitors to verify that the app is live.
    r.get("/up", nails::health::show).as_("nails_health_check");

    // Defines the root path route ("/")
    r.root(HomeController::index);
}
