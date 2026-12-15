use nails::prelude::*;
use regex_syntax::hir::{ClassUnicode, ClassUnicodeRange};

// Every model is in scope, like Rails autoloading.
#[allow(unused_imports)]
use super::*;

#[nails::model]
#[derive(Debug, Clone, Default)]
pub struct Recipe {
    pub id: i64,
    pub title: String,
    pub ingredients: String,
    pub instructions: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
    pub category_id: Option<i64>,
}

impl Validations for Recipe {
    fn validate(&self, errors: &mut Errors) {
        errors.validates_presence_of("title", &self.title);
        errors.validates_presence_of("ingredients", &self.ingredients);
        errors.validates_presence_of("instructions", &self.instructions);
    }
}

impl Recipe {
    pub fn category(&self) -> nails::Result<Option<Category>> {
        match self.category_id {
            Some(id) => Category::find_by("id", id),
            None => Ok(None),
        }
    }

    pub fn search(query: &str) -> Relation<Self> {
        let pattern = search_pattern(query);

        Self::where_(
            "title GLOB ? OR ingredients GLOB ? OR instructions GLOB ?",
            &[&pattern, &pattern, &pattern],
        )
    }
}

fn search_pattern(query: &str) -> String {
    let mut pattern = String::from("*");
    for character in query.chars() {
        match character {
            // Keep the existing LIKE wildcards and escape GLOB metacharacters.
            '%' => pattern.push('*'),
            '_' => pattern.push('?'),
            '*' => pattern.push_str("[*]"),
            '?' => pattern.push_str("[?]"),
            '[' => pattern.push_str("[[]"),
            _ => {
                // SQLite GLOB can match a character class without changing stored text.
                let mut class = ClassUnicode::new([ClassUnicodeRange::new(character, character)]);
                class.case_fold_simple();
                if class.ranges() == [ClassUnicodeRange::new(character, character)] {
                    pattern.push(character);
                } else {
                    pattern.push('[');
                    for range in class.ranges() {
                        pattern.extend(range.start()..=range.end());
                    }
                    pattern.push(']');
                }
            }
        }
    }
    pattern.push('*');
    pattern
}
