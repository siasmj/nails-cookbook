use std::collections::HashMap;

use nails::prelude::*;

use crate::app::models::{Category, Recipe};

pub struct RecipesController;

impl Controller for RecipesController {
    // GET /recipes
    fn index(c: &mut Ctx) -> Result<Response> {
        let query = c.params().get("q").unwrap_or_default().to_owned();
        let recipes = if query.trim().is_empty() {
            Recipe::all()?
        } else {
            Recipe::search(query.trim()).load()?
        };
        if c.wants_json() {
            return c.render(context! { recipes });
        }

        let category_names: HashMap<i64, String> = Category::query()
            .pluck2("id", "name")?
            .into_iter()
            .collect();
        c.render(context! { recipes, category_names, query })
    }

    // GET /recipes/1
    fn show(c: &mut Ctx) -> Result<Response> {
        let recipe = set_recipe(c)?;
        if c.wants_json() {
            return c.render(context! { recipe });
        }

        let category = recipe.category()?;
        c.render(context! { recipe, category })
    }

    // GET /recipes/new
    fn new(c: &mut Ctx) -> Result<Response> {
        let recipe = Recipe::default();
        let categories = Category::all()?;
        c.render(context! { recipe, categories })
    }

    // GET /recipes/1/edit
    fn edit(c: &mut Ctx) -> Result<Response> {
        let recipe = set_recipe(c)?;
        let categories = Category::all()?;
        c.render(context! { recipe, categories })
    }

    // POST /recipes or /recipes.json
    fn create(c: &mut Ctx) -> Result<Response> {
        let mut recipe = Recipe::new(&recipe_params(c)?);

        match recipe.save().map_err(recipe_save_error) {
            Ok(()) => c.respond_to(
                |c| {
                    c.flash("notice", "Recipe was successfully created.");
                    c.redirect_to(c.path_for("recipe", &recipe))
                },
                |c| Ok(c.render_status("show", 201, context! { recipe })?.location(&c.url_for("recipe", &recipe))),
            ),
            Err(Error::RecordInvalid(errors)) => c.respond_to(
                |c| {
                    let categories = Category::all()?;
                    c.render_status("new", 422, context! { recipe, errors, categories })
                },
                |c| c.render_json(422, &errors.as_json()),
            ),
            Err(e) => Err(e),
        }
    }

    // PATCH/PUT /recipes/1 or /recipes/1.json
    fn update(c: &mut Ctx) -> Result<Response> {
        let mut recipe = set_recipe(c)?;

        match recipe.update(&recipe_params(c)?).map_err(recipe_save_error) {
            Ok(()) => c.respond_to(
                |c| {
                    c.flash("notice", "Recipe was successfully updated.");
                    c.redirect_to_status(c.path_for("recipe", &recipe), 303)
                },
                |c| Ok(c.render_status("show", 200, context! { recipe })?.location(&c.url_for("recipe", &recipe))),
            ),
            Err(Error::RecordInvalid(errors)) => c.respond_to(
                |c| {
                    let categories = Category::all()?;
                    c.render_status("edit", 422, context! { recipe, errors, categories })
                },
                |c| c.render_json(422, &errors.as_json()),
            ),
            Err(e) => Err(e),
        }
    }

    // DELETE /recipes/1 or /recipes/1.json
    fn destroy(c: &mut Ctx) -> Result<Response> {
        let recipe = set_recipe(c)?;
        recipe.destroy()?;

        c.respond_to(
            |c| {
                c.flash("notice", "Recipe was successfully destroyed.");
                c.redirect_to_status(c.path("recipes"), 303)
            },
            |c| c.head(204),
        )
    }
}

// Use callbacks to share common setup or constraints between actions.
fn set_recipe(c: &Ctx) -> Result<Recipe> {
    Recipe::find(c.params().id()?)
}

// Only allow a list of trusted parameters through.
fn recipe_params(c: &Ctx) -> Result<Params> {
    c.params().expect("recipe", &["title", "ingredients", "instructions", "category_id"])
}

fn recipe_save_error(error: Error) -> Error {
    match error {
        // The recipe's only foreign key is its optional category.
        Error::InvalidForeignKey(_) => {
            let mut errors = Errors::for_model("recipe");
            errors.add("category_id", "must refer to an existing category");
            Error::RecordInvalid(errors)
        }
        other => other,
    }
}
