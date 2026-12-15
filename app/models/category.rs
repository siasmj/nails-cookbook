use nails::prelude::*;

// Every model is in scope, like Rails autoloading.
#[allow(unused_imports)]
use super::*;

#[nails::model]
#[derive(Debug, Clone, Default)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl Validations for Category {
    fn validate(&self, errors: &mut Errors) {
        errors.validates_presence_of("name", &self.name);
    }
}
