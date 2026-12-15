// Action Cable connection and channels. Channels are added here by
// `nails generate channel`.
use nails::prelude::*;

#[derive(Default)]
pub struct ApplicationConnection;

impl Connection for ApplicationConnection {
    fn connect(&mut self, _ctx: &mut ConnectionCtx) -> Result<()> {
        Ok(())
    }
}

pub fn register(c: &mut Cable) {
    nails_cable::install(c);
    c.connection::<ApplicationConnection>();
}
