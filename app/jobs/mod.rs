// Jobs are added here by `nails generate job`. Workers only run jobs
// registered below.
use nails::Jobs;

pub fn register(j: &mut Jobs) {
    nails_queue::install(j);
}
