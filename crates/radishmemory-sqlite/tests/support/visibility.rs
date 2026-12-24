//! Shared by the file-backed integration test and the in-memory candidate observations.
use radishmemory_core::Sensitivity::{self, Personal, Restricted};

pub const QUERY: &str = "白桦乐团的集合地点在哪";
pub const NOW: &str = "2026-08-02T00:00:00Z";

// Fragment label, namespace, sensitivity, capture time, synthetic body.
pub const SOURCES: [(&str, &str, Sensitivity, &str, &str); 8] = [
    ("restricted", "ns", Restricted, NOW, QUERY),
    ("foreign", "other", Personal, NOW, QUERY),
    ("future", "ns", Personal, "2026-08-03T00:00:00Z", QUERY),
    ("below-threshold", "ns", Personal, NOW, "白桦乐团的集合。"),
    ("tight", "ns", Personal, NOW, "白桦乐团的集合地。"),
    ("split", "ns", Personal, NOW, "白桦乐团。集合地点在哪？"),
    ("spread", "ns", Personal, NOW, "白桦乐团的另一个集合地点。"),
    (
        "strong",
        "ns",
        Personal,
        NOW,
        "🌱白桦乐团的集合地点是南门。",
    ),
];
