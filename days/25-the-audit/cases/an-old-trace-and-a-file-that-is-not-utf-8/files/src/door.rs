use crate::key;

/// Opens the door for a guest who has the key.
pub fn open(key: &str) -> bool {
    if key::is_good(key) {
        return true;
    }
    false
}

pub fn close() -> bool {
    true
}

