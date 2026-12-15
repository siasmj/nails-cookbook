use crate::application_system_test_case::*;

fn setup() -> (SystemTest, Recipe) {
    (browser(), fixture::<Recipe>("one"))
}

#[test]
fn should_filter_recipes_while_typing() {
    let (t, recipe) = setup();
    t.visit(&t.path("recipes"));
    t.assert_selector_with_text("main h2", "Recipes");
    t.assert_selector_count("#recipe_results tbody tr", 2);

    t.fill_in("query", "One");
    t.assert_selector_count("#recipe_results[complete] tbody tr", 1);
    t.assert_selector_with_text("#recipe_results tbody tr", &recipe.title);
    t.assert_selector("#query:focus");

    t.fill_in("query", "");
    t.assert_selector_count("#recipe_results tbody tr", 2);

    t.click_on(&recipe.title);
    t.assert_current_path(&t.path_for("recipe", &recipe));
}

#[test]
fn should_create_recipe() {
    let (t, recipe) = setup();
    t.visit(&t.path("recipes"));
    t.click_on("New Recipe");

    t.fill_in("Ingredients", &recipe.ingredients);
    t.fill_in("Instructions", &recipe.instructions);
    t.fill_in("Title", &recipe.title);

    t.click_on("Create Recipe");

    t.assert_text("Recipe was successfully created");
    t.click_on("Back to recipes");
}

#[test]
fn should_update_recipe() {
    let (t, recipe) = setup();
    t.visit(&t.path_for("recipe", &recipe));
    t.click_on("Edit");

    let updated_title = format!("{} updated", recipe.title);
    t.fill_in("Ingredients", &recipe.ingredients);
    t.fill_in("Instructions", &recipe.instructions);
    t.fill_in("Title", &updated_title);

    t.click_on("Update Recipe");

    t.assert_text("Recipe was successfully updated");
    t.assert_selector_with_text("article h2", &updated_title);
    t.click_on("Back to recipes");
}

#[test]
fn should_destroy_recipe() {
    let (t, recipe) = setup();
    t.visit(&t.path("recipes"));
    t.fill_in("query", "One");
    t.assert_selector_count("#recipe_results[complete] tbody tr", 1);

    t.click_on("Delete");
    t.assert_selector_with_text("#delete-recipe-dialog[open] strong", &recipe.title);
    t.assert_selector("#delete-recipe-dialog button[formmethod=dialog]:focus");
    t.click_on("Cancel");
    t.assert_no_selector("#delete-recipe-dialog[open]");
    t.assert_selector_with_text("#recipe_results tbody tr", &recipe.title);

    t.click_on("Delete");
    t.click_on("Delete recipe");
    t.assert_text("Recipe was successfully destroyed");
    t.assert_no_selector(&format!("#recipe_{}", recipe.id));
    t.assert_selector_count("#recipe_results tbody tr", 1);
}
