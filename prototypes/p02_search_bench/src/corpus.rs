//! Deterministic seeded synthetic corpus generator (with Unicode/EC-01 cases).

use unicode_normalization::UnicodeNormalization;

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut z = {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        };
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[inline]
    pub fn pick<'a>(&mut self, items: &'a [&'a str]) -> &'a str {
        items[(self.next_u64() as usize) % items.len()]
    }

    #[inline]
    pub fn range_u64(&mut self, lo: u64, hi_excl: u64) -> u64 {
        lo + (self.next_u64() % (hi_excl - lo))
    }

    #[inline]
    pub fn next_f32_signed(&mut self) -> f32 {
        // Uniform in [-1.0, 1.0)
        let u = (self.next_u64() >> 40) as f32 / ((1u64 << 24) as f32);
        u * 2.0 - 1.0
    }
}

#[derive(Clone, Debug)]
pub struct FileRecord {
    pub id: u64,
    pub root_id: u32,
    pub path: String,
    pub filename: String,
    pub ext: String,
    pub size_bytes: u64,
    pub mtime: i64,
    pub tag: String,
    pub body: String,
}

const DIRS: &[&str] = &[
    "Documents/Projects",
    "Documents/Finance",
    "Documents/Contracts",
    "Research/Papers",
    "Research/Notes",
    "Engineering/Architecture",
    "Engineering/Specs",
    "Media/Photos",
    "Media/Videos",
    "Archive/2024",
    "Archive/2025",
    "Archive/2026",
];

const EXTS: &[&str] = &[
    "pdf", "docx", "odt", "md", "txt", "csv", "xlsx", "png", "jpg", "mp3", "mp4",
];

const TAGS: &[&str] = &[
    "work", "personal", "finance", "legal", "draft", "final", "archived", "urgent", "reference",
];

const WORDS: &[&str] = &[
    "nexus", "architecture", "quarterly", "budget", "invoice", "security", "encryption",
    "database", "prototype", "benchmark", "migration", "protocol", "timeline", "contract",
    "research", "summary", "release", "roadmap", "client", "design", "policy", "compliance",
    "storage", "indexing", "search", "retrieval", "semantic", "vector", "metadata", "sync",
    "conflict", "backup", "recovery", "privacy", "audit", "meeting", "proposal", "report",
    "analysis", "metrics", "latency", "throughput", "memory", "battery", "thermal", "pipeline",
];

const UNICODE_NAMES: &[&str] = &[
    "café_résumé",
    "cafe\u{0301}_resume\u{0301}", // NFD variant
    "年度报告_财务",
    "تقرير_المشروع",
    "архитектура_план",
    "परियोजना_नोट्स",
    "notes_🚀_2026",
    "straße_übersicht",
];

pub const PLANTED_NEEDLE: &str = "zephyr_needle_42";

pub fn generate_record(id: u64, rng: &mut Rng, needle_id: u64) -> FileRecord {
    let root_id = (rng.next_u64() % 3) as u32;
    let dir = rng.pick(DIRS);
    let ext = rng.pick(EXTS);
    let tag = rng.pick(TAGS);

    let stem = if id % 10 == 0 {
        format!("{}_{}", rng.pick(UNICODE_NAMES), id)
    } else {
        format!("{}_{}_{}", rng.pick(WORDS), rng.pick(WORDS), id)
    };
    let filename = format!("{stem}.{ext}");
    let path = format!("/root{root_id}/{dir}/{filename}");

    let size_bytes = rng.range_u64(512, 250 * 1024 * 1024);
    let mtime = 1_700_000_000i64 + rng.range_u64(0, 95_000_000) as i64;

    let body_len = rng.range_u64(24, 48) as usize;
    let mut body_parts = Vec::with_capacity(body_len + 2);
    for _ in 0..body_len {
        body_parts.push(rng.pick(WORDS));
    }
    if id % 10 == 0 {
        // Normalize check: include multilingual tokens directly in body too
        body_parts.push("café");
        body_parts.push("年度报告");
    }
    if id == needle_id {
        body_parts.push(PLANTED_NEEDLE);
    }
    let body = body_parts.join(" ");

    FileRecord {
        id,
        root_id,
        path,
        filename,
        ext: ext.to_string(),
        size_bytes,
        mtime,
        tag: tag.to_string(),
        body,
    }
}

pub fn generate_corpus(count: usize, seed: u64) -> Vec<FileRecord> {
    let mut rng = Rng::new(seed);
    let needle_id = (count / 2) as u64;
    (0..count as u64)
        .map(|id| generate_record(id, &mut rng, needle_id))
        .collect()
}

pub fn normalize_nfc(s: &str) -> String {
    s.nfc().collect()
}
