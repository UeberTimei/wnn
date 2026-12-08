use wnn_entries::UsageScan;

use crate::session::Session;

const RECORDS_PER_POLL: usize = 50;

impl Session {
    /// Starts requested scans and folds finished sizes into their contexts.
    pub fn poll_usage(&mut self) {
        for (context, scan) in self.contexts.iter_mut().zip(&mut self.scans) {
            if let Some((dirs, basis)) = context.take_scan_request() {
                *scan = Some(UsageScan::start(dirs, basis));
            }
            if !context.usage() {
                *scan = None;
            }
            if let Some(running) = scan.as_mut() {
                context.apply_sizes(running.step(RECORDS_PER_POLL));
            }
            if scan.as_ref().is_some_and(|running| !running.is_running()) {
                *scan = None;
            }
        }
    }

    pub fn is_scanning(&self) -> bool {
        self.scans.iter().flatten().any(UsageScan::is_running)
    }
}
