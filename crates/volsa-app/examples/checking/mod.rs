//! What the programs that check Volsa against real scans share: waiting for the workers.

use std::time::{Duration, Instant};

use volsa_app::Session;

/// Long enough for any worker on a real scan; a check that waits this long has failed.
const PATIENCE: Duration = Duration::from_secs(300);

/// Take in what the workers report until `done` holds, or give up after [`PATIENCE`].
pub fn until(session: &mut Session, done: impl Fn(&Session) -> bool) -> Result<(), String> {
    let started = Instant::now();
    while !done(session) {
        if started.elapsed() > PATIENCE {
            return Err("Gave up waiting for the workers.".to_owned());
        }
        session.wait(Duration::from_millis(50));
    }
    Ok(())
}
