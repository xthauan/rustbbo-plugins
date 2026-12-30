pub fn matches(pattern: &str, text: &str) -> bool {
    let pattern = pattern.trim().to_lowercase();
    if pattern.is_empty() {
        return true;
    }
    let starts = pattern.starts_with('^');
    let ends = pattern.ends_with('$');
    let core = pattern.trim_start_matches('^');
    let core = if ends { &core[..core.len() - 1] } else { core };
    let glob: Vec<char> = format!("{}{core}{}", if starts { "" } else { "*" }, if ends { "" } else { "*" }).chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    fits(&glob, &text)
}

fn fits(glob: &[char], text: &[char]) -> bool {
    let (mut at, mut read, mut star, mut resumed) = (0, 0, None, 0);
    while read < text.len() {
        if glob.get(at).is_some_and(|&letter| letter == '?' || letter == text[read]) {
            at += 1;
            read += 1;
        } else if glob.get(at) == Some(&'*') {
            star = Some(at);
            resumed = read;
            at += 1;
        } else if let Some(last) = star {
            at = last + 1;
            resumed += 1;
            read = resumed;
        } else {
            return false;
        }
    }
    glob[at..].iter().all(|&letter| letter == '*')
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn a_pattern_is_found_anywhere_unless_it_is_anchored() {
        assert!(matches("throne", "Royal Throne"));
        assert!(matches("", "anything"));
        assert!(matches("^roy", "Royal Throne") && !matches("^throne", "Royal Throne"));
        assert!(matches("throne$", "Royal Throne") && !matches("royal$", "Royal Throne"));
        assert!(matches("^royal throne$", "ROYAL THRONE"));
    }

    #[test]
    fn stars_and_question_marks_stand_for_letters() {
        assert!(matches("r*throne", "Royal Throne"));
        assert!(matches("^r?yal", "Royal Throne"));
        assert!(!matches("^r?al", "Royal Throne"));
        assert!(matches("^*$", "x") && matches("$", "x"));
    }
}
