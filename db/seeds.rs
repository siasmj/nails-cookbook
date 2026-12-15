// This file should ensure the existence of records required to run the
// application in every environment (production, development, test). The code
// here should be idempotent so that it can be executed at any point in every
// environment. The data can then be loaded with `nails db:seed` (or created
// alongside the database with `nails db:prepare`).
//
// Example:
//
//     for name in ["Action", "Comedy", "Drama", "Horror"] {
//         if MovieGenre::find_by("name", name)?.is_none() {
//             MovieGenre::create(&nails::Params::from_pairs(&[("name", name)]))?;
//         }
//     }

use crate::app::models::{Category, Recipe};
use nails::{Error, Model, Params};

// Each entry contains the title, category, ingredients, and instructions.
const RECIPES: [(&str, &str, &str, &str); 10] = [
    (
        "Honey Lemonade",
        "Beverages",
        "1/4 cup lemon juice, 2 tbsp honey, 2 cups water, ice",
        "Stir the honey into a splash of warm water. Add the lemon juice and remaining water, then pour over ice.",
    ),
    (
        "Banana Oat Smoothie",
        "Beverages",
        "1 banana, 1 cup milk, 2 tbsp rolled oats, pinch of cinnamon",
        "Blend everything until smooth and pour into a glass.",
    ),
    (
        "Tomato Basil Toasts",
        "Appetizers",
        "4 baguette slices, 1 tomato, 4 basil leaves, 1 tbsp olive oil, salt",
        "Toast the baguette. Dice the tomato and toss it with torn basil, oil, and salt. Spoon onto the toasts.",
    ),
    (
        "Lemon White Bean Dip",
        "Appetizers",
        "1 can white beans, drained, 1 tbsp lemon juice, 2 tbsp olive oil, 1 small garlic clove, salt",
        "Blend everything until smooth, adding a splash of water if needed. Serve with crackers or sliced vegetables.",
    ),
    (
        "Lemon Pea Pasta",
        "Entrees",
        "8 oz pasta, 1 cup frozen peas, 1 lemon, 2 tbsp olive oil, 1/4 cup grated Parmesan",
        "Cook the pasta according to the package, adding the peas for the last 2 minutes. Drain and toss with lemon zest and juice, oil, and Parmesan.",
    ),
    (
        "Smoky Black Bean Tacos",
        "Entrees",
        "1 can black beans, drained, 1 tsp smoked paprika, 4 tortillas, 1/2 cup salsa, 1 lime",
        "Warm the beans with the paprika and a splash of water. Spoon into warm tortillas and top with salsa and lime juice.",
    ),
    (
        "Apple Cinnamon Oats",
        "Breakfast",
        "1/2 cup rolled oats, 1 cup milk, 1 small apple, 1/4 tsp cinnamon, 1 tsp maple syrup",
        "Dice the apple. Simmer it with the oats, milk, and cinnamon for about 5 minutes, stirring occasionally. Drizzle with maple syrup.",
    ),
    (
        "Cucumber Hummus Sandwich",
        "Sandwiches",
        "2 slices whole-grain bread, 3 tbsp hummus, 1/4 cucumber, handful of spinach",
        "Spread hummus on both slices of bread. Layer with thinly sliced cucumber and spinach, then close the sandwich.",
    ),
    (
        "Chocolate-Dipped Strawberries",
        "Deserts",
        "8 strawberries, 3 oz dark chocolate",
        "Wash and dry the strawberries. Melt the chocolate, dip each berry halfway, and chill on parchment until set.",
    ),
    (
        "Maple Cinnamon Baked Apples",
        "Deserts",
        "2 apples, 1 tbsp maple syrup, 1 tbsp butter, 1/2 tsp cinnamon",
        "Halve and core the apples. Top with maple syrup, butter, and cinnamon, then bake at 375°F until tender, about 25 minutes.",
    ),
];

pub fn run() -> nails::Result<()> {
    for name in [
        "Beverages",
        "Deserts",
        "Appetizers",
        "Entrees",
        "Breakfast",
        "Sandwiches",
    ] {
        if Category::find_by("name", name)?.is_none() {
            Category::create(&Params::from_pairs(&[("name", name)]))?;
        }
    }
    println!("Created categories.");

    for (title, category_name, ingredients, instructions) in RECIPES {
        if Recipe::find_by("title", title)?.is_some() {
            continue;
        }

        let category = Category::find_by("name", category_name)?.ok_or_else(|| {
            Error::RecordNotFound(format!("Missing seed category {category_name}"))
        })?;
        Recipe::create(&Params::from_pairs(&[
            ("title", title),
            ("ingredients", ingredients),
            ("instructions", instructions),
            ("category_id", &category.id.to_string()),
        ]))?;
    }
    println!("Seeded recipes.");

    Ok(())
}
