//! Parser for format strings.
//!
//! ```text
//! format      = value*
//! value       = text | variable | textgroup | conditional
//! text        = (string | escape)+      ; `string` is any run without special characters
//! escape      = "\" special             ; special = "[" | "]" | "(" | ")" | "\" | "$"
//! variable    = "$" (name | "{" scoped "}")
//! name        = [a-zA-Z_] [a-zA-Z0-9_]*
//! scoped      = [^special{}]+           ; e.g. `${env:HOME}`
//! textgroup   = "[" format "]" "(" style ")"
//! style       = (variable | string)*
//! conditional = "(" format ")"
//! ```

use std::borrow::Cow;

use winnow::combinator::{
    cut_err, delimited, dispatch, eof, fail, opt, peek, preceded, repeat, terminated,
};
use winnow::error::{ContextError, StrContext, StrContextValue};
use winnow::prelude::*;
use winnow::token::{any, one_of, take_while};

use super::model::*;

/// A format string that failed to parse.
///
/// Winnow renders the location and annotates it with the `Label` and `Expected` contexts
/// attached below. Only the innermost label is shown.
pub type ParseError<'a> = winnow::error::ParseError<&'a str, ContextError>;

fn is_special(c: char) -> bool {
    matches!(c, '[' | ']' | '(' | ')' | '\\' | '$')
}

fn is_plain(c: char) -> bool {
    !is_special(c)
}

fn is_variable_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_variable_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn expected(description: &'static str) -> StrContext {
    StrContext::Expected(StrContextValue::Description(description))
}

// Contexts are attached only where a failure aborts the parse: adding one to an error that is
// merely backtracked over would allocate on the hot path.

fn string<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    take_while(1.., is_plain).parse_next(input)
}

fn escape<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    preceded(
        '\\',
        cut_err(
            one_of(is_special)
                .take()
                .context(StrContext::Label("escape sequence"))
                .context(expected(
                    "an escaped character (`[`, `]`, `(`, `)`, `\\`, or `$`)",
                )),
        ),
    )
    .parse_next(input)
}

fn text<'i>(input: &mut &'i str) -> ModalResult<FormatElement<'i>> {
    // Stays borrowed unless an escape sequence forces the pieces to be joined. `value` only
    // calls this on a non-closing character, so the result is never empty.
    let mut plain = take_while(0.., is_plain);
    let mut text = Cow::Borrowed(plain.parse_next(input)?);
    while input.starts_with('\\') {
        let escaped = escape.parse_next(input)?;
        text.to_mut().push_str(escaped);
        text.to_mut().push_str(plain.parse_next(input)?);
    }
    Ok(FormatElement::Text(text))
}

fn variable_name<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    (one_of(is_variable_start), take_while(0.., is_variable_char))
        .take()
        .parse_next(input)
}

fn scoped_variable<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    delimited(
        '{',
        take_while(1.., |c: char| !is_special(c) && !matches!(c, '{' | '}'))
            .context(StrContext::Label("scoped variable name"))
            .context(expected("a non-empty variable name without `[]()\\${}`")),
        '}'.context(expected("`}` to close scoped variable")),
    )
    .context(StrContext::Label("scoped variable"))
    .parse_next(input)
}

fn variable_ref<'i>(input: &mut &'i str) -> ModalResult<&'i str> {
    preceded(
        '$',
        dispatch! { peek(opt(any));
            Some('{') => scoped_variable,
            Some(c) if is_variable_start(c) => variable_name,
            _ => fail.context(expected(
                "a variable name or `${...}` after `$` (write `\\$` for a literal `$`)",
            )),
        },
    )
    .context(StrContext::Label("variable"))
    .parse_next(input)
}

fn variable<'i>(input: &mut &'i str) -> ModalResult<FormatElement<'i>> {
    variable_ref
        .map(|name| FormatElement::Variable(Cow::Borrowed(name)))
        .parse_next(input)
}

fn style_variable<'i>(input: &mut &'i str) -> ModalResult<StyleElement<'i>> {
    variable_ref
        .map(|name| StyleElement::Variable(Cow::Borrowed(name)))
        .parse_next(input)
}

fn style_string<'i>(input: &mut &'i str) -> ModalResult<StyleElement<'i>> {
    string
        .map(|text| StyleElement::Text(Cow::Borrowed(text)))
        .parse_next(input)
}

fn style_item<'i>(input: &mut &'i str) -> ModalResult<StyleElement<'i>> {
    dispatch! { peek(opt(any));
        Some('$') => cut_err(style_variable),
        Some(')') | None => fail,
        Some('[' | ']' | '(' | '\\') => cut_err(
            fail
                .context(StrContext::Label("style"))
                .context(expected(
                    "style text, a variable, or `)` to close text group style",
                )),
        ),
        Some(_) => style_string,
    }
    .parse_next(input)
}

fn format_string<'i>(input: &mut &'i str) -> ModalResult<Vec<FormatElement<'i>>> {
    repeat(0.., value).parse_next(input)
}

fn style<'i>(input: &mut &'i str) -> ModalResult<Vec<StyleElement<'i>>> {
    repeat(0.., style_item).parse_next(input)
}

fn textgroup<'i>(input: &mut &'i str) -> ModalResult<FormatElement<'i>> {
    (
        delimited(
            '[',
            format_string,
            ']'.context(expected("`]` to close text group content")),
        ),
        delimited(
            '('.context(expected("`(` to start text group style")),
            style,
            ')'.context(expected("`)` to close text group style")),
        ),
    )
        .map(|(format, style)| FormatElement::TextGroup(TextGroup { format, style }))
        .context(StrContext::Label("text group"))
        .parse_next(input)
}

fn conditional<'i>(input: &mut &'i str) -> ModalResult<FormatElement<'i>> {
    delimited(
        '(',
        format_string,
        ')'.context(expected("`)` to close conditional")),
    )
    .map(FormatElement::Conditional)
    .context(StrContext::Label("conditional"))
    .parse_next(input)
}

fn value<'i>(input: &mut &'i str) -> ModalResult<FormatElement<'i>> {
    // Closers end the enclosing format; the opener of its construct reports what was expected.
    dispatch! { peek(opt(any));
        Some('$') => cut_err(variable),
        Some('[') => cut_err(textgroup),
        Some('(') => cut_err(conditional),
        Some(']' | ')') | None => fail,
        Some(_) => text,
    }
    .parse_next(input)
}

fn document<'i>(input: &mut &'i str) -> ModalResult<Vec<FormatElement<'i>>> {
    terminated(
        format_string,
        eof.context(StrContext::Label("format string"))
            .context(expected("end of format string")),
    )
    .parse_next(input)
}

pub fn parse(format: &str) -> Result<Vec<FormatElement<'_>>, ParseError<'_>> {
    document.parse(format)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The byte offset of the failure and the annotation shown with it.
    fn error(input: &str) -> (usize, String) {
        let Err(error) = parse(input) else {
            panic!("expected parse error for {input:?}");
        };
        (error.offset(), error.inner().to_string())
    }

    #[test]
    fn reports_missing_textgroup_style_close() {
        assert_eq!(
            error("[$symbol]($style"),
            (
                16,
                "invalid text group\nexpected `)` to close text group style".to_owned()
            )
        );
    }

    #[test]
    fn reports_unterminated_scoped_variable() {
        assert_eq!(
            error("${unterminated"),
            (
                14,
                "invalid scoped variable\nexpected `}` to close scoped variable".to_owned()
            )
        );
    }

    #[test]
    fn reports_invalid_escape_sequence() {
        assert_eq!(
            error("foo\\q"),
            (
                4,
                "invalid escape sequence\nexpected an escaped character (`[`, `]`, `(`, `)`, `\\`, or `$`)"
                    .to_owned()
            )
        );
    }

    #[test]
    fn reports_invalid_style() {
        assert_eq!(
            error("[foo](bar[$x])"),
            (
                9,
                "invalid style\nexpected style text, a variable, or `)` to close text group style"
                    .to_owned()
            )
        );
    }

    #[test]
    fn suggests_escaping_literal_dollar() {
        assert_eq!(
            error("$foo\n$ "),
            (
                6,
                "invalid variable\nexpected a variable name or `${...}` after `$` (write `\\$` for a literal `$`)"
                    .to_owned()
            )
        );
    }

    #[test]
    fn reports_trailing_textgroup_delimiter() {
        assert_eq!(
            error("foo)"),
            (
                3,
                "invalid format string\nexpected end of format string".to_owned()
            )
        );
    }

    #[test]
    fn borrows_plain_text_and_joins_escaped_text() {
        let parsed = parse("plain$a\\[b\\]c").unwrap();
        let [
            FormatElement::Text(Cow::Borrowed("plain")),
            FormatElement::Variable(_),
            FormatElement::Text(joined),
        ] = parsed.as_slice()
        else {
            panic!("unexpected elements");
        };
        assert_eq!(joined, "[b]c");
    }
}
