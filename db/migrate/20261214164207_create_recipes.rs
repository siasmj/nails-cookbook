use nails::migration::*;

pub fn change(m: &mut Schema) {
    m.create_table("recipes", |t| {
        t.string("title");
        t.text("ingredients");
        t.text("instructions");
        t.timestamps();
    });
}
