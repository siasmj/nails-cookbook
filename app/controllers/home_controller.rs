use nails::prelude::*;

use crate::app::models::Recipe;

pub struct HomeController;

impl HomeController {
    // GET /home/index
    pub fn index(c: &mut Ctx) -> Result<Response> {
        let number_of_recipes = Recipe::count()?;
        c.render(context! { number_of_recipes })
    }

    // GET /home/about
    pub fn about(c: &mut Ctx) -> Result<Response> {
        c.render(context! {})
    }
}
