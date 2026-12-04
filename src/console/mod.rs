mod inspire;

use laravel::schedule::{self, Schedule};

use crate::domains::signing;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(signing::ops::send_due_reminders).hourly();
}
