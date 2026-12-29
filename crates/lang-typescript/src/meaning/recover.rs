//! Cutting a broken block out of a file.

/// `source` with the top-level block around byte `at` turned into spaces. A
/// block starts at a line that is neither indented nor closes something.
pub fn without_block(source: &str, at: usize) -> Option<String> {
    let mut start = None;
    let mut end = source.len();
    let mut from = 0;
    for line in source.split_inclusive('\n') {
        if line.starts_with(|c: char| !c.is_whitespace() && !"}])".contains(c)) {
            if from <= at {
                start = Some(from);
            } else if start.is_some() {
                end = from;
                break;
            }
        }
        from += line.len();
    }
    let start = start?;
    let blank: String = source[start..end].bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }).collect();
    Some([&source[..start], &blank, &source[end..]].concat())
}
