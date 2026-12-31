// One slot per direction. The receiver needs a wakeup only when an empty
// slot becomes occupied. Updates arriving before take() replace stale work.
use std::sync::{Arc, Mutex};

pub struct Latest<T>(Arc<Mutex<Option<T>>>);

impl<T> Clone for Latest<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}
impl<T> Latest<T> {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(None)))
    }
    pub fn put(&self, value: T) -> bool {
        self.0.lock().unwrap().replace(value).is_none()
    }
    pub fn take(&self) -> Option<T> {
        self.0.lock().unwrap().take()
    }
}

#[test]
fn coalesces_a_blocked_receiver() {
    let slot = Latest::new();
    let tx = slot.clone();
    assert!(tx.put(0));
    for n in 1..100_000 {
        assert!(!tx.put(n));
    }
    assert_eq!(slot.take(), Some(99_999));
    assert!(slot.take().is_none());
    assert!(tx.put(100_000));
    assert_eq!(slot.take(), Some(100_000));
}
