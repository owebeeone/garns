//! Break only at whole runs of spaces. Offsets refer to the original spelling.
use super::WIDTH;

const MIN: usize = 60;

/// After a space an ASCII graphic (other than an escape introducer) is a
/// guaranteed grapheme boundary. Leave uncertain Unicode boundaries alone.
pub(super) fn split(raw: &str, indent: usize, suffix: usize) -> Option<Vec<&str>> {
    let room = WIDTH.checked_sub(indent + 4)?; // quotes, space and +
    if room < MIN {
        return None;
    }
    let mut cuts = vec![(0, 0)];
    let mut chars = 0;
    let first_word = raw.len() - raw.trim_start().len();
    for (i, c) in raw.char_indices() {
        if i > first_word && raw.as_bytes()[i - 1] == b' ' && c.is_ascii_graphic() && c != '\\' {
            cuts.push((i, chars));
        }
        chars += 1;
    }
    if chars < 2 * MIN || chars + indent + 2 + suffix <= WIDTH {
        return None;
    }
    let end = cuts.len();
    cuts.push((raw.len(), chars));
    // Only consider successors within the fixed column window. Picking
    // the latest one unconditionally can strand a too-short final word.
    let mut next = vec![None; end];
    for i in (0..end).rev() {
        let remaining = chars - cuts[i].1;
        if remaining >= MIN && remaining + indent + 2 + suffix <= WIDTH {
            next[i] = Some(end);
            continue;
        }
        for j in i + 1..end {
            let len = cuts[j].1 - cuts[i].1;
            if len > room {
                break;
            }
            if len >= MIN && next[j].is_some() {
                next[i] = Some(j);
            }
        }
    }
    let mut parts = vec![];
    let mut i = 0;
    while i < end {
        let j = next[i]?;
        parts.push(&raw[cuts[i].0..cuts[j].0]);
        i = j;
    }
    Some(parts)
}
