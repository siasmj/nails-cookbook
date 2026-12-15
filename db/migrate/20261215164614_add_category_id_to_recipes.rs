use nails::migration::*;

pub fn change(m: &mut Schema) {
    m.add_column("recipes", "category_id", "references");
}
