//! A small CSV reader: comma delimiter, double-quote quoting, doubled quotes
//! inside quotes, and LF, CR LF, or CR line ends. A blank line gives an
//! empty record, as in the Python `csv` module.

#[derive(Clone, Copy, PartialEq)]
enum State {
    StartRecord,
    StartField,
    InField,
    InQuoted,
    QuoteInQuoted,
}

/// Split CSV text into records of fields.
pub fn records(text: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut state = State::StartRecord;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        let line_end = c == '\n' || c == '\r';
        // Read CR LF as one line end, except inside quotes.
        if c == '\r' && state != State::InQuoted && i < chars.len() && chars[i] == '\n' {
            i += 1;
        }
        let current = state;
        match current {
            State::StartRecord | State::StartField => {
                if line_end {
                    if current == State::StartField {
                        row.push(std::mem::take(&mut field));
                    }
                    out.push(std::mem::take(&mut row));
                    state = State::StartRecord;
                } else if c == '"' {
                    state = State::InQuoted;
                } else if c == ',' {
                    row.push(std::mem::take(&mut field));
                    state = State::StartField;
                } else {
                    field.push(c);
                    state = State::InField;
                }
            }
            State::InField => {
                if line_end {
                    row.push(std::mem::take(&mut field));
                    out.push(std::mem::take(&mut row));
                    state = State::StartRecord;
                } else if c == ',' {
                    row.push(std::mem::take(&mut field));
                    state = State::StartField;
                } else {
                    field.push(c);
                }
            }
            State::InQuoted => {
                if c == '"' {
                    state = State::QuoteInQuoted;
                } else {
                    field.push(c);
                }
            }
            State::QuoteInQuoted => {
                if c == '"' {
                    field.push('"');
                    state = State::InQuoted;
                } else if c == ',' {
                    row.push(std::mem::take(&mut field));
                    state = State::StartField;
                } else if line_end {
                    row.push(std::mem::take(&mut field));
                    out.push(std::mem::take(&mut row));
                    state = State::StartRecord;
                } else {
                    field.push(c);
                    state = State::InField;
                }
            }
        }
    }
    if state != State::StartRecord {
        row.push(field);
        out.push(row);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn quotes_commas_and_blank_lines() {
        let got = records("a,\"b, c\",\"d\"\"e\"\n\nx,,\r\nlast");
        assert_eq!(got.len(), 4);
        assert_eq!(got[0], strings(&["a", "b, c", "d\"e"]));
        assert!(got[1].is_empty());
        assert_eq!(got[2], strings(&["x", "", ""]));
        assert_eq!(got[3], strings(&["last"]));
    }

    #[test]
    fn newline_inside_quotes_is_kept() {
        let got = records("\"a\nb\",c\n");
        assert_eq!(got, vec![strings(&["a\nb", "c"])]);
        assert!(records("").is_empty());
    }
}
