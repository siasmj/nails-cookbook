use nails::migration::*;

pub fn change(m: &mut Schema) {
    m.create_table("categories", |t| {
        t.string("name");
        t.timestamps();
    });
}
