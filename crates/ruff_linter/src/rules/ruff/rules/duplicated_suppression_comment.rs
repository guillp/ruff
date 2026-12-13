use ruff_macros::{ViolationMetadata, derive_message_formats};
use ruff_python_trivia::{CommentRanges, Cursor};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::checkers::ast::LintContext;
use crate::codes::Category;
use crate::suppression::{SuppressionAction, SuppressionParser};
use crate::{Edit, Fix, FixAvailability, Locator, Violation};

/// ## What it does
/// Checks for multiple suppression comments on a single line.
///
/// A suppression comment is a `# noqa` or `# ruff: ignore` comment that
/// suppresses one or more diagnostics. The legacy file-level `# ruff: noqa`
/// and `# flake8: noqa` comments count as suppression comments too.
///
/// ## Why is this bad?
/// A single suppression comment can list multiple rules, so more than one
/// suppression comment on the same line is always redundant.
///
/// For `noqa` comments, the duplication is silently misleading: Ruff only
/// honors the first `noqa` comment on a line, so any additional `noqa`
/// comments have no effect and the rules they list aren't suppressed. The
/// fix deletes later comments that repeat the first one word for word;
/// comments that list other rules aren't merged into the first comment,
/// because that would newly suppress their rules.
///
/// `ruff:` suppression comments, by contrast, are all honored. The fix merges
/// them into a single comment. No fix is offered for block-scoped
/// `ruff: disable` and `ruff: enable` comments, which pair up with later
/// comments by the rules they list, for lines that mix comment kinds, or for
/// `flake8: noqa` comments, which are legacy file-level exemptions.
///
/// The diagnostic can't be suppressed by a `noqa` comment on the flagged
/// line: hiding a diagnostic about duplicated suppression comments behind
/// another suppression comment would be circular.
///
/// ## Example
/// ```python
/// print("Hello")  # noqa: T201 # noqa: T202
/// ```
///
/// Use instead:
/// ```python
/// print("Hello")  # noqa: T201, T202
/// ```
///
/// or, for `ruff: ignore` comments:
///
/// ```python
/// import os  # ruff: ignore[F401] # ruff: ignore[E502]
/// ```
///
/// Use instead:
/// ```python
/// import os  # ruff: ignore[F401, E502]
/// ```
#[derive(ViolationMetadata)]
#[violation_metadata(preview_since = "NEXT_RUFF_VERSION", category = Category::Suspicious)]
pub(crate) struct DuplicatedSuppressionComment;

impl Violation for DuplicatedSuppressionComment {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        "Duplicated suppression comment".to_string()
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove duplicated suppression comments".to_string())
    }
}

/// RUF107
pub(crate) fn duplicated_suppression_comment(
    context: &LintContext,
    locator: &Locator,
    comment_ranges: &CommentRanges,
) {
    for comment_range in comment_ranges {
        let text = locator.slice(comment_range);
        let ranges = suppression_comment_ranges(text);
        if let [first, .., last] = ranges.as_slice() {
            // Span the suppression comments themselves, not any prose around
            // them.
            let range = TextRange::new(
                comment_range.start() + first.start(),
                comment_range.start() + last.end(),
            );
            let mut diagnostic = context.report_diagnostic(DuplicatedSuppressionComment, range);
            // `flake8: noqa` comments are legacy file-level exemptions, so no
            // fix is offered for them or for the lines that contain them:
            // fixing only the other comments would leave the line flagged.
            let fix = if has_flake8_directive(text, &ranges) {
                None
            } else {
                merge_suppression_comments(locator.contents(), comment_range).or_else(|| {
                    delete_duplicate_noqa_comments(text, &ranges, comment_range.start())
                })
            };
            if let Some(fix) = fix {
                diagnostic.set_fix(fix);
            }
        }
    }
}

/// Returns a fix that merges the `ruff:` suppression comments in the comment
/// token at `comment_range` into a single suppression comment, or `None` when
/// they can't be merged.
///
/// Every `ruff:` suppression comment in a token is honored, so a single
/// comment listing the union of their rules suppresses exactly the same
/// rules, and the fix is safe.
///
/// No fix is offered when:
///
/// - the comments use different actions, like
///   `# ruff: ignore[F401] # ruff: file-ignore[E502]`
/// - the comments are block-scoped `ruff: disable` or `ruff: enable`
///   comments, which pair up with later comments by the rules they list, so
///   merging them can change which blocks they affect
/// - a `noqa` comment or prose follows the first `ruff:` comment, because
///   the merged comment wouldn't preserve it
///
/// A reason on an earlier comment would be deleted by the merge, so reasons
/// on earlier comments also prevent the fix. A reason on the last comment,
/// like `# ruff: ignore[F401] # ruff: ignore[E402] reason`, is preserved.
fn merge_suppression_comments(source: &str, comment_range: TextRange) -> Option<Fix> {
    // Parse every `#`-prefixed sub-comment in the token. `SuppressionParser`
    // yields `Ok` for `ruff:` directives and `Err` for everything else, like
    // `noqa` comments and prose.
    let sub_comments: Vec<_> = SuppressionParser::new(source, comment_range)
        .map(Result::ok)
        .collect();

    let first = sub_comments.iter().position(Option::is_some)?;

    // Every sub-comment after the first `ruff:` comment must itself be a
    // `ruff:` comment.
    let directives: Vec<_> = sub_comments[first..]
        .iter()
        .map(Option::as_ref)
        .collect::<Option<Vec<_>>>()?;
    let (last, earlier) = directives.split_last()?;
    if earlier.is_empty() {
        return None;
    }

    let action = directives[0].action();
    let action_name = match action {
        SuppressionAction::Ignore => "ignore",
        SuppressionAction::FileIgnore => "file-ignore",
        // Merging block-scoped comments can change how `disable` and `enable`
        // comments pair up, which changes which blocks they affect.
        SuppressionAction::Disable | SuppressionAction::Enable => return None,
    };
    if directives
        .iter()
        .any(|directive| directive.action() != action)
    {
        return None;
    }

    // A reason on an earlier comment would be deleted by the merge.
    if earlier
        .iter()
        .any(|directive| !directive.reason().is_empty())
    {
        return None;
    }

    // Merge the rules, preserving their order and dropping duplicates.
    let mut codes: Vec<&str> = Vec::new();
    for directive in &directives {
        for code in directive.codes_as_str(source) {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
    }

    // Replace from the first comment's `#` through the end of the last
    // comment's codes. The replacement omits the closing `]` so the last
    // comment's own `]`, whitespace, and reason are preserved.
    let last_code_end = last.codes().last()?.end();
    let range = TextRange::new(directives[0].range().start(), last_code_end);
    let replacement = format!("# ruff: {action_name}[{}", codes.join(", "));
    Some(Fix::safe_edit(Edit::range_replacement(replacement, range)))
}

/// Returns a fix that deletes the `noqa` comments in `ranges`, the ranges of
/// the suppression comments in a comment token, or `None` when they can't be
/// deleted.
///
/// Ruff honors only the first `noqa` comment on a line, so later comments that
/// repeat it word for word have no effect and can be deleted safely. No fix is
/// offered when the comments differ, like `# noqa: F401 # noqa: E502`,
/// because deleting them would silently drop the rules they list, or when
/// text between them, like a reason on an earlier comment, would be deleted
/// along with them.
fn delete_duplicate_noqa_comments(
    text: &str,
    ranges: &[TextRange],
    offset: TextSize,
) -> Option<Fix> {
    let [first, .., last] = ranges else {
        return None;
    };

    // Every suppression comment must be a `noqa` comment that repeats the
    // first one word for word.
    let first_directive = text[*first].strip_prefix('#')?.trim_start();
    if !is_noqa(first_directive) {
        return None;
    }
    for range in ranges {
        if text[*range].strip_prefix('#')?.trim_start() != first_directive {
            return None;
        }
    }

    // Text between the comments, like a reason on an earlier comment, would
    // be deleted along with the duplicates.
    for (a, b) in ranges.iter().zip(ranges.iter().skip(1)) {
        if !text[TextRange::new(a.end(), b.start())].trim().is_empty() {
            return None;
        }
    }

    // Delete the duplicate comments, from the end of the first comment
    // through the end of the last one. A reason on the last comment is
    // preserved.
    let range = TextRange::new(offset + first.end(), offset + last.end());
    Some(Fix::safe_edit(Edit::range_deletion(range)))
}

/// Finds the suppression comments in a comment token, like `# noqa: F401` or
/// `# ruff: ignore[E501]`.
///
/// A comment token such as `# noqa: T201 # noqa: T202` can contain several
/// `#`-prefixed sub-comments. Returns the range of each sub-comment that
/// forms a suppression directive, spanning from its `#` through its suppressed
/// rules. Sub-comments that aren't suppression directives, like prose, are
/// skipped.
fn suppression_comment_ranges(text: &str) -> Vec<TextRange> {
    let mut ranges = Vec::new();
    let mut cursor = Cursor::new(text);
    while !cursor.is_eof() {
        // Skip over any leading content up to the next `#`.
        cursor.eat_while(|c| c != '#');
        let start = cursor.offset();
        if !cursor.eat_char('#') {
            break;
        }
        cursor.eat_while(char::is_whitespace);
        if let Some(directive_len) = suppression_directive_len(cursor.as_str()) {
            cursor.skip_bytes(directive_len);
            ranges.push(TextRange::new(start, cursor.offset()));
        }
    }
    ranges
}

/// Returns the length of the suppression directive at the start of `text`, or
/// `None` if `text` doesn't start with one.
fn suppression_directive_len(text: &str) -> Option<usize> {
    noqa_directive_len(text)
        .or_else(|| ruff_directive_len(text))
        .or_else(|| flake8_directive_len(text))
}

/// A `noqa` directive, like `# noqa` or `# noqa: F401, E402`.
///
/// Mirrors the acceptance rules of the `noqa` lexer: `noqa` is matched
/// case-insensitively and must be followed by `:`, `#`, whitespace, or the
/// end of the comment. A `:` introduces a comma-separated list of rule codes.
fn noqa_directive_len(text: &str) -> Option<usize> {
    if !is_noqa(text) {
        return None;
    }
    match text.as_bytes().get(4) {
        // A blanket directive, like `# noqa` or `# noqa# comment`.
        None | Some(b'#') => Some(4),
        // A directive with rule codes, like `# noqa: F401, E402`.
        Some(b':') => Some(5 + code_list_len(&text[5..])),
        // A blanket directive with trailing text, like `# noqa comment`, or a
        // directive with whitespace before the colon, like `# noqa : F401`.
        Some(c) if c.is_ascii_whitespace() => {
            let rest = text[4..].trim_start();
            if let Some(after_colon) = rest.strip_prefix(':') {
                Some(text.len() - after_colon.len() + 1 + code_list_len(after_colon))
            } else {
                Some(4)
            }
        }
        // A word that merely starts with `noqa`, like `# noqa-style`.
        _ => None,
    }
}

/// A `ruff:` directive, like `# ruff: ignore[F401]`.
///
/// Mirrors the acceptance rules of the `ruff:` suppression parser: `ruff`
/// followed by `:` and either the legacy `noqa` file-level exemption or an
/// action (`ignore`, `disable`, `enable`, or `file-ignore`) with a bracketed
/// list of rule codes. Anything else after `ruff:`, like `isort:`, isn't a
/// suppression comment.
fn ruff_directive_len(text: &str) -> Option<usize> {
    let after_ruff = text.strip_prefix("ruff")?;
    let after_colon = after_ruff.trim_start().strip_prefix(':')?;
    let directive = after_colon.trim_start();
    let mut len = text.len() - directive.len();

    // The legacy `ruff: noqa` file-level exemption.
    if let Some(noqa_len) = noqa_directive_len(directive) {
        return Some(len + noqa_len);
    }

    let (action, after_action) = ["ignore", "disable", "enable", "file-ignore"]
        .into_iter()
        .find_map(|action| directive.strip_prefix(action).map(|rest| (action, rest)))?;
    len += action.len();

    // A `ruff:` comment without a bracketed list of rule codes isn't a valid
    // suppression comment.
    let after_action = after_action.trim_start();
    len += text.len() - len - after_action.len();
    Some(len + bracketed_codes_len(after_action)?)
}

/// A `flake8: noqa` directive, like `# flake8: noqa` or `# flake8: noqa: F401`.
///
/// Mirrors the acceptance rules of the file-level exemption lexer, which
/// accepts `flake8:` in place of `ruff:` for the legacy `noqa` exemption.
fn flake8_directive_len(text: &str) -> Option<usize> {
    let after_flake8 = text.strip_prefix("flake8")?;
    let after_colon = after_flake8.trim_start().strip_prefix(':')?;
    let directive = after_colon.trim_start();
    let len = text.len() - directive.len();
    noqa_directive_len(directive).map(|noqa_len| len + noqa_len)
}

/// Returns whether any of the suppression comments in `ranges`, the ranges of
/// the suppression comments in a comment token, is a `flake8: noqa` comment.
fn has_flake8_directive(text: &str, ranges: &[TextRange]) -> bool {
    ranges.iter().any(|range| {
        text[*range]
            .strip_prefix('#')
            .is_some_and(|directive| flake8_directive_len(directive.trim_start()).is_some())
    })
}

/// A bracketed, comma-separated list of rule codes, like `[F401, E502]`.
/// Returns the length of the list, including the brackets.
///
/// An empty list isn't a valid suppression comment, mirroring the suppression
/// parser, which requires at least one rule code.
fn bracketed_codes_len(text: &str) -> Option<usize> {
    let mut rest = text.strip_prefix('[')?;
    let mut len = 1;
    let mut codes = 0;
    loop {
        let trimmed = rest.trim_start();
        len += rest.len() - trimmed.len();
        rest = trimmed;
        if rest.starts_with(']') {
            // An empty list of rule codes isn't a valid suppression comment.
            return if codes == 0 { None } else { Some(len + 1) };
        }
        let code = code_len(rest)?;
        codes += 1;
        len += code;
        rest = &rest[code..];
        let trimmed = rest.trim_start();
        len += rest.len() - trimmed.len();
        rest = trimmed;
        if let Some(after_comma) = rest.strip_prefix(',') {
            len += 1;
            rest = after_comma;
        } else if rest.starts_with(']') {
            return Some(len + 1);
        } else {
            // Missing comma or closing bracket.
            return None;
        }
    }
}

/// The comma-separated list of rule codes in a `noqa: ` directive, like
/// `F401, E402`. Returns the length of the list, which may be zero. The length
/// ends at the last code, excluding any trailing whitespace, so that the
/// extent of a directive doesn't depend on what follows it.
fn code_list_len(text: &str) -> usize {
    let mut len = 0;
    loop {
        let rest = &text[len..];
        let trimmed = rest.trim_start();
        len += rest.len() - trimmed.len();
        let Some(code) = code_len(trimmed) else {
            return len;
        };
        len += code;
        let rest = &text[len..];
        let trimmed = rest.trim_start();
        if trimmed.starts_with(',') {
            // Consume the whitespace before the comma and the comma itself.
            len += rest.len() - trimmed.len() + 1;
        } else {
            return len;
        }
    }
}

/// A rule code or name, like `F401` or `unused-import`. Mirrors the word rule
/// of the suppression parser: an alphabetic character followed by
/// alphanumeric characters, `_`, `-`, or `:`.
fn code_len(text: &str) -> Option<usize> {
    let mut char_indices = text.char_indices();
    let (_, first) = char_indices.next()?;
    if !first.is_alphabetic() {
        return None;
    }
    Some(
        char_indices
            .find(|(_, c)| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':')))
            .map_or(text.len(), |(index, _)| index),
    )
}

/// Returns whether `text` starts with a `noqa` directive.
///
/// `noqa` is matched case-insensitively and must be followed by `:`, `#`,
/// whitespace, or the end of the comment.
fn is_noqa(text: &str) -> bool {
    let bytes = text.as_bytes();
    if !matches!(
        bytes,
        [b'n' | b'N', b'o' | b'O', b'q' | b'Q', b'a' | b'A', ..]
    ) {
        return false;
    }
    match bytes.get(4).copied() {
        None | Some(b':' | b'#') => true,
        Some(c) if c.is_ascii_whitespace() => true,
        _ => false,
    }
}
