//! Coverage of a test run: Go writes a cover profile, coverage.py a JSON
//! report. Both become the lines of the files that ran, for the `coverage`
//! gutter, and a summary below the output.
use std::{
    collections::HashMap,
    fmt::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

use helix_view::coverage::{Coverage, FileCoverage, LineCoverage};
use serde::Deserialize;

/// A Go cover profile: `mode: set`, then a block of statements per line,
/// `example.com/m/pkg/calc.go:12.34,14.2 2 1`, with its first and last
/// line, its number of statements and how often it ran. The profile names
/// files by import path; the tested package is in `dir`.
pub(super) fn go_profile(profile: &str, dir: &Path) -> HashMap<PathBuf, FileCoverage> {
    let mut files: HashMap<PathBuf, FileCoverage> = HashMap::new();
    // A block can be listed more than once; it ran if it ran in any.
    let mut blocks: HashMap<(&str, &str), (usize, bool)> = HashMap::new();
    let mut order = Vec::new();
    for line in profile.lines().filter(|line| !line.starts_with("mode:")) {
        let Some((file, rest)) = line.rsplit_once(".go:") else {
            continue;
        };
        let mut fields = rest.split(' ');
        let (Some(range), Some(statements), Some(count)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let (Ok(statements), Ok(count)) = (statements.parse(), count.parse::<u64>()) else {
            continue;
        };
        let block = blocks.entry((file, range)).or_insert_with(|| {
            order.push((file, range));
            (statements, false)
        });
        block.1 |= count > 0;
    }
    for (file, range) in order {
        let (statements, ran) = blocks[&(file, range)];
        let lines = range.split_once(',').and_then(|(start, end)| {
            let line = |position: &str| position.split('.').next()?.parse::<usize>().ok();
            Some((line(start)?, line(end)?))
        });
        let Some((first, last)) = lines else {
            continue;
        };
        let name = file.rsplit('/').next().unwrap_or(file);
        let coverage = files.entry(dir.join(format!("{name}.go"))).or_default();
        coverage.statements += statements;
        let mark = if ran {
            coverage.covered += statements;
            LineCoverage::Covered
        } else {
            LineCoverage::Missed
        };
        for line in first.max(1)..=last {
            coverage.mark(line - 1, mark);
        }
    }
    files
}

#[derive(Deserialize)]
struct Report {
    files: HashMap<String, ReportFile>,
}

#[derive(Deserialize)]
struct ReportFile {
    executed_lines: Vec<usize>,
    missing_lines: Vec<usize>,
    /// Only with branch coverage: the branches, from line to line, that
    /// were never taken.
    #[serde(default)]
    missing_branches: Vec<(i64, i64)>,
    summary: ReportSummary,
}

#[derive(Deserialize)]
struct ReportSummary {
    num_statements: usize,
    covered_lines: usize,
}

/// coverage.py's JSON report (`coverage json`). It names files relative to
/// the directory the tests ran in.
pub(super) fn python_report(
    report: &str,
    root: &Path,
) -> serde_json::Result<HashMap<PathBuf, FileCoverage>> {
    let report: Report = serde_json::from_str(report)?;
    let files = report.files.into_iter().map(|(path, file)| {
        let mut coverage =
            FileCoverage::new(file.summary.num_statements, file.summary.covered_lines);
        let lines = [
            (file.executed_lines, LineCoverage::Covered),
            (file.missing_lines, LineCoverage::Missed),
        ];
        for (lines, mark) in lines {
            for line in lines.into_iter().filter(|line| *line > 0) {
                coverage.mark(line - 1, mark);
            }
        }
        for (from, _) in file.missing_branches {
            if let Ok(line @ 1..) = usize::try_from(from) {
                coverage.mark(line - 1, LineCoverage::Partial);
            }
        }
        (root.join(path), coverage)
    });
    Ok(files.collect())
}

pub(super) fn collected(
    started: std::time::SystemTime,
    files: HashMap<PathBuf, FileCoverage>,
) -> Coverage {
    Coverage {
        started,
        files: files
            .into_iter()
            .map(|(path, file)| (helix_stdx::path::canonicalize(path), Arc::new(file)))
            .collect(),
    }
}

/// The total, then each file with the lines that did not run, the least
/// covered first.
pub(super) fn summary(coverage: &Coverage, base: &Path) -> String {
    let mut out = format!(
        "\nCOVERAGE: {:.1}% of statements ({} of {}) | Space t o: stop collecting\n",
        coverage.percent(),
        coverage.covered(),
        coverage.statements()
    );
    let mut files: Vec<_> = coverage.files.iter().collect();
    files.sort_by(|(a_path, a), (b_path, b)| {
        a.percent()
            .total_cmp(&b.percent())
            .then_with(|| a_path.cmp(b_path))
    });
    for (path, file) in files {
        let shown = path.strip_prefix(base).unwrap_or(path).display();
        let _ = write!(out, "{:>5.1}%  {shown}", file.percent());
        let missed = ranges(file.missed());
        if !missed.is_empty() {
            let _ = write!(out, "  missed {missed}");
        }
        out.push('\n');
    }
    out
}

/// 1-based line ranges, `3, 7-9`.
fn ranges(lines: impl Iterator<Item = usize>) -> String {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for line in lines.map(|line| line + 1) {
        match spans.last_mut() {
            Some((_, end)) if *end + 1 == line => *end = line,
            _ => spans.push((line, line)),
        }
    }
    let spans: Vec<_> = spans
        .into_iter()
        .map(|(start, end)| {
            if start == end {
                start.to_string()
            } else {
                format!("{start}-{end}")
            }
        })
        .collect();
    spans.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_profile_marks_lines_and_counts_statements() {
        let profile = "mode: set\n\
            example.com/m/calc/calc.go:3.24,4.12 1 1\n\
            example.com/m/calc/calc.go:4.12,6.3 1 0\n\
            example.com/m/calc/calc.go:7.2,7.14 1 1\n\
            example.com/m/calc/calc.go:7.2,7.14 1 0\n\
            example.com/m/calc/other.go:3.20,5.2 2 0\n";
        let files = go_profile(profile, Path::new("/src/calc"));
        let calc = &files[Path::new("/src/calc/calc.go")];
        assert_eq!((calc.statements, calc.covered), (3, 2));
        assert_eq!(calc.line(2), Some(LineCoverage::Covered));
        // The end of a block that ran, and the start of one that did not.
        assert_eq!(calc.line(3), Some(LineCoverage::Partial));
        assert_eq!(calc.line(4), Some(LineCoverage::Missed));
        // Listed twice, it ran once.
        assert_eq!(calc.line(6), Some(LineCoverage::Covered));
        let other = &files[Path::new("/src/calc/other.go")];
        assert_eq!((other.statements, other.covered), (2, 0));
        assert_eq!(other.missed().collect::<Vec<_>>(), [2, 3, 4]);
    }

    #[test]
    fn python_report_marks_lines_and_branches() {
        let report = r#"{"meta": {}, "files": {
            "src/demo/__init__.py": {
                "executed_lines": [1, 2, 4],
                "missing_lines": [3],
                "missing_branches": [[2, 3]],
                "summary": {"num_statements": 4, "covered_lines": 3}
            },
            "plain.py": {
                "executed_lines": [1],
                "missing_lines": [],
                "summary": {"num_statements": 1, "covered_lines": 1}
            }
        }, "totals": {}}"#;
        let files = python_report(report, Path::new("/project")).unwrap();
        let demo = &files[Path::new("/project/src/demo/__init__.py")];
        assert_eq!(demo.percent(), 75.0);
        assert_eq!(demo.line(0), Some(LineCoverage::Covered));
        assert_eq!(demo.line(1), Some(LineCoverage::Partial));
        assert_eq!(demo.line(2), Some(LineCoverage::Missed));
        assert!(files.contains_key(Path::new("/project/plain.py")));
        assert!(python_report("{}", Path::new("/")).is_err());
    }

    #[test]
    fn summary_lists_the_least_covered_first() {
        let mut low = FileCoverage::new(4, 1);
        for line in [1, 2, 3, 6] {
            low.mark(line, LineCoverage::Missed);
        }
        let coverage = Coverage {
            started: std::time::SystemTime::now(),
            files: HashMap::from([
                (
                    PathBuf::from("/p/full.py"),
                    Arc::new(FileCoverage::new(2, 2)),
                ),
                (PathBuf::from("/p/low.py"), Arc::new(low)),
            ]),
        };
        assert_eq!(
            summary(&coverage, Path::new("/p")),
            "\nCOVERAGE: 50.0% of statements (3 of 6) | Space t o: stop collecting\n\
             \x2025.0%  low.py  missed 2-4, 7\n\
             100.0%  full.py\n"
        );
    }
}
