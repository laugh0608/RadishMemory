//! One-shot synchronization for two real exports to the same selected target.
//! No path access, user callbacks or global state.
use super::FileExportRequest;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[derive(Default)]
struct Publication {
    arrived: Mutex<[bool; 2]>,
    ready: Condvar,
}

pub(super) struct Participant {
    shared: Arc<Publication>,
    index: usize,
}

impl Participant {
    pub(super) fn before_publish(&self) {
        let mut arrived = self.shared.arrived.lock().unwrap();
        assert!(
            !arrived[self.index],
            "test export entered publication twice"
        );
        arrived[self.index] = true;
        self.shared.ready.notify_all();
        // A missing peer must fail the test rather than hang a test process.
        let (arrived, _) = self
            .shared
            .ready
            .wait_timeout_while(arrived, Duration::from_secs(30), |seen| {
                !seen[1 - self.index]
            })
            .unwrap();
        assert!(arrived[1 - self.index], "peer did not reach publication");
    }
}

impl FileExportRequest {
    /// Only the final no-overwrite publication races. Both callers must have
    /// passed the normal destination and temporary-file checks first.
    #[doc(hidden)]
    pub fn competing_pair_for_test(self) -> [Self; 2] {
        assert!(self.publication.is_none());
        let shared = Arc::new(Publication::default());
        [0, 1].map(|index| Self {
            target_path: self.target_path.clone(),
            allowed_roots: self.allowed_roots.clone(),
            publication: Some(Participant {
                shared: shared.clone(),
                index,
            }),
        })
    }

    /// Reject a false positive if a refactor ever skips the synchronization.
    #[doc(hidden)]
    pub fn both_ready_for_test(&self) -> bool {
        self.publication
            .as_ref()
            .is_some_and(|peer| *peer.shared.arrived.lock().unwrap() == [true, true])
    }
}
