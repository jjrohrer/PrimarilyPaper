mod inspire;

use laravel::schedule::{self, Schedule};

use crate::domains::signing;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // (ai) Cloud may run several instances; each signer should get one reminder, not one per instance.
    schedule
        .call(signing::ops::send_due_reminders)
        .name("signing-reminders")
        .hourly()
        .on_one_runner();
}
