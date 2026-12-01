pub struct FileStats {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
    pub non_empty_lines: usize,
}

pub fn analyze(content: &str) -> FileStats {
    let lines = content.lines().count();
    let non_empty_lines = content.lines().filter(|l| !l.trim().is_empty()).count();
    let words = content.split_whitespace().count();
    let bytes = content.len();
    FileStats {
        lines,
        words,
        bytes,
        non_empty_lines,
    }
}
