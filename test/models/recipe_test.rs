use crate::test_helper::{Error, Model, Recipe, setup};

fn valid_recipe() -> Recipe {
    Recipe {
        title: "Ice water".into(),
        ingredients: ["one glass", "water", "ice"].join("<br>"),
        instructions:
            "Combine all ingredients into the glass and let sit for two minutes. Serve immediately."
                .into(),
        ..Recipe::default()
    }
}

#[test]
fn creates_a_valid_record() {
    let _db = setup();
    let mut recipe = valid_recipe();

    recipe.save().expect("valid recipe should save");
}

#[test]
fn rejects_a_blank_title() {
    let mut recipe = valid_recipe();
    recipe.title.clear();

    assert_blank_error(recipe, "title");
}

#[test]
fn rejects_blank_ingredients() {
    let mut recipe = valid_recipe();
    recipe.ingredients.clear();

    assert_blank_error(recipe, "ingredients");
}

#[test]
fn rejects_blank_instructions() {
    let mut recipe = valid_recipe();
    recipe.instructions.clear();

    assert_blank_error(recipe, "instructions");
}

fn assert_blank_error(mut recipe: Recipe, attribute: &str) {
    let _db = setup();
    let error = recipe
        .save()
        .expect_err("incomplete recipe should fail to save");
    let Error::RecordInvalid(errors) = error else {
        panic!("expected a validation error for {attribute}, got {error}");
    };

    let messages = errors.on(attribute);
    assert!(
        messages.contains(&"can't be blank"),
        "expected a blank validation error for {attribute}, got {messages:?}"
    );
}
