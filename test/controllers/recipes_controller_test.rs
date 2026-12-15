use crate::test_helper::*;

fn setup() -> (IntegrationTest, Recipe) {
    (app(), fixture::<Recipe>("one"))
}

#[test]
fn should_get_index() {
    let (mut t, mut recipe) = setup();
    let category = fixture::<Category>("one");
    recipe.category_id = Some(category.id);
    recipe.save().unwrap();
    let uncategorized = fixture::<Recipe>("two");

    t.get(&t.path("recipes"));
    t.assert_response("success");
    t.assert_select_text(&format!("#recipe_{} td:nth-child(2)", recipe.id), &category.name);
    t.assert_select_text(&format!("#recipe_{} td:nth-child(2)", uncategorized.id), "Uncategorized");
}

#[test]
fn should_search_recipes_by_keyword() {
    let (mut t, mut recipe) = setup();
    let category = fixture::<Category>("one");
    recipe.category_id = Some(category.id);
    recipe.save().unwrap();
    let index_path = t.path("recipes");
    let row = format!("#recipe_{}", recipe.id);

    for query in ["RECIPE+ONE", "INGREDIENTS+ONE", "INSTRUCTIONS+ONE"] {
        t.get(&format!("{index_path}?q={query}"));
        t.assert_response("success");
        t.assert_select_count("tbody tr", 1);
        t.assert_select_text(&format!("{row} td:nth-child(2)"), &category.name);
    }
    t.assert_select("form[method=get] input[name=q][value='INSTRUCTIONS ONE']");

    t.get(&format!("{index_path}?q=+++"));
    t.assert_response("success");
    t.assert_select_count("tbody tr", 2);
}

#[test]
fn should_search_accented_keywords_and_keep_like_wildcards() {
    let (mut t, mut recipe) = setup();
    recipe.title = "Éclair [special]".into();
    recipe.ingredients = "Crème".into();
    recipe.instructions = "Mix with a spoon?".into();
    recipe.save().unwrap();

    let index_path = t.path("recipes");
    for query in ["%C3%A9CLAIR", "%C3%89clair", "CR_ME", "mix%25spoon%3F", "%5Bspecial%5D"] {
        t.get(&format!("{index_path}?q={query}"));
        t.assert_response("success");
        t.assert_select_count("tbody tr", 1);
        t.assert_select_text("tbody td:first-child", &recipe.title);
    }
}

#[test]
fn should_get_new() {
    let (mut t, _) = setup();
    t.get(&t.path("new_recipe"));
    t.assert_response("success");
}

#[test]
fn should_create_recipe_with_selected_category() {
    let (mut t, recipe) = setup();
    let breakfast = fixture::<Category>("one");
    let selected_category = fixture::<Category>("two");
    t.get(&t.path("new_recipe"));
    t.assert_response("success");
    for category in [&breakfast, &selected_category] {
        let option = format!("#recipe_category_id option[value=\"{}\"]", category.id);
        t.assert_select_text(&option, &category.name);
    }

    let title = "New categorized recipe";
    assert_difference(|| Recipe::count().unwrap(), 1, || {
        t.post(
            &t.path("recipes"),
            &[
                ("recipe[title]", title.into()),
                ("recipe[ingredients]", recipe.ingredients),
                ("recipe[instructions]", recipe.instructions),
                ("recipe[category_id]", selected_category.id.to_string()),
            ],
        );
    });
    let created = Recipe::find_by("title", title).unwrap().unwrap();
    t.assert_redirected_to(&t.path_for("recipe", &created));
    assert_eq!(created.category_id, Some(selected_category.id));
}

#[test]
fn should_show_recipe() {
    let (mut t, mut recipe) = setup();
    let path = t.path_for("recipe", &recipe);

    t.get(&path);
    t.assert_response("success");
    t.assert_select_text(".recipe-card h3", "Category");
    t.assert_select_text(".recipe-card h3 + p", "Uncategorized");

    let category = fixture::<Category>("one");
    recipe.category_id = Some(category.id);
    recipe.save().unwrap();

    t.get(&path);
    t.assert_response("success");
    t.assert_select_text(".recipe-card h3 + p", &category.name);
}

#[test]
fn should_get_edit() {
    let (mut t, recipe) = setup();
    t.get(&t.path_for("edit_recipe", &recipe));
    t.assert_response("success");
}

#[test]
fn should_select_and_clear_an_optional_category() {
    let (mut t, mut recipe) = setup();
    let category = fixture::<Category>("one");
    recipe.category_id = Some(category.id);
    recipe.save().unwrap();

    let selected = format!("#recipe_category_id option[value=\"{}\"][selected]", category.id);
    let edit_path = t.path_for("edit_recipe", &recipe);
    t.get(&edit_path);
    t.assert_select(&selected);
    t.assert_select("#recipe_category_id option[value=\"\"]");

    let recipe_path = t.path_for("recipe", &recipe);
    let category_id = category.id.to_string();
    t.patch(&recipe_path, &[("recipe[title]", String::new()), ("recipe[category_id]", category_id.clone())]);
    t.assert_response(422);
    t.assert_select(&selected);

    let recipes_path = t.path("recipes");
    t.post(&recipes_path, &[("recipe[title]", String::new()), ("recipe[category_id]", category_id)]);
    t.assert_response(422);
    t.assert_select(&selected);

    t.patch(&recipe_path, &[("recipe[category_id]", String::new())]);
    t.assert_redirected_to(&recipe_path);
    assert_eq!(recipe.reload().unwrap().category_id, None);
}

#[test]
fn should_reject_a_missing_category() {
    let (mut t, recipe) = setup();
    let recipes_path = t.path("recipes");
    let recipe_count = Recipe::count().unwrap();
    t.post(&recipes_path, &[
        ("recipe[title]", recipe.title.clone()),
        ("recipe[ingredients]", recipe.ingredients.clone()),
        ("recipe[instructions]", recipe.instructions.clone()),
        ("recipe[category_id]", i64::MAX.to_string()),
    ]);
    t.assert_response(422);
    t.assert_body_includes("must refer to an existing category");
    t.assert_select("#recipe_category_id");
    assert_eq!(Recipe::count().unwrap(), recipe_count);

    let recipe_path = t.path_for("recipe", &recipe);
    t.patch(&format!("{recipe_path}.json"), &[
        ("recipe[title]", "Changed title".into()),
        ("recipe[category_id]", i64::MAX.to_string()),
    ]);
    t.assert_response(422);
    t.assert_body_includes("\"category_id\":[\"must refer to an existing category\"]");
    let saved_recipe = recipe.reload().unwrap();
    assert_eq!(saved_recipe.title, recipe.title);
    assert_eq!(saved_recipe.category_id, None);
}

#[test]
fn should_update_recipe() {
    let (mut t, recipe) = setup();
    t.patch(&t.path_for("recipe", &recipe), &[("recipe[title]", recipe.title.clone()), ("recipe[ingredients]", recipe.ingredients.clone()), ("recipe[instructions]", recipe.instructions.clone())]);
    t.assert_redirected_to(&t.path_for("recipe", &recipe));
}

#[test]
fn should_destroy_recipe() {
    let (mut t, recipe) = setup();
    assert_difference(|| Recipe::count().unwrap(), -1, || {
        t.delete(&t.path_for("recipe", &recipe));
    });
    t.assert_redirected_to(&t.path("recipes"));
}
