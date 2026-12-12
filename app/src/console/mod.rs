mod demo;
mod embed;
mod inspire;
mod projects;
mod vault;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
