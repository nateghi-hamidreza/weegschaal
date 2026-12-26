use crate::{compare::Change, size::Size};

const HEADER: [&str; 4] = ["File", "Old (gzip)", "New (gzip)", "Change"];

/// Draws one row per change, with the columns lined up.
pub fn render(changes: &[(String, Change)]) -> String {
    let name_width = changes
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or(0)
        .max(HEADER[0].len());

    let mut rows = vec![render_row(HEADER, name_width)];

    for (name, change) in changes {
        let (old, new, difference) = match *change {
            Change::Added { size } => ("-".to_string(), Size(size).to_string(), diff(0, size)),
            Change::Removed { size } => (Size(size).to_string(), "-".to_string(), diff(size, 0)),
            Change::Resized { before, after } => (
                Size(before).to_string(),
                Size(after).to_string(),
                diff(before, after),
            ),
        };

        rows.push(render_row([name, &old, &new, &difference], name_width));
    }

    rows.join("\n")
}

fn render_row([name, old, new, difference]: [&str; 4], name_width: usize) -> String {
    format!("{name:<name_width$}  {old:>12}  {new:>12}  {difference:>12}")
}

fn diff(before: u64, after: u64) -> String {
    if after >= before {
        format!("+{}", Size(after - before))
    } else {
        format!("-{}", Size(before - after))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_up_every_kind_of_change() {
        let changes = [
            ("about.js".to_string(), Change::Added { size: 900 }),
            (
                "assets/index.js".to_string(),
                Change::Resized {
                    before: 6200,
                    after: 5000,
                },
            ),
            ("old.js".to_string(), Change::Removed { size: 800 }),
        ];

        let expected = [
            "File               Old (gzip)    New (gzip)        Change",
            "about.js                    -         900 B        +900 B",
            "assets/index.js       6.20 kB       5.00 kB      -1.20 kB",
            "old.js                  800 B             -        -800 B",
        ];

        assert_eq!(render(&changes), expected.join("\n"));
    }
}
