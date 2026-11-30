use crate::accessibility::to_wide;
use crate::settings::Language;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONQUESTION, MB_YESNO};
use windows::core::PCWSTR;

pub(crate) fn editable_markup(
    hwnd: HWND,
    language: Language,
    text: &str,
    html: Option<&str>,
) -> Option<Option<String>> {
    let markup =
        html.and_then(|source| crate::epub_editor::html_for_export(source, text, language));
    if html.is_some() && markup.is_none() {
        let message = to_wide(&crate::i18n::tr(language, "file.save_formatting_changed"));
        let caption = to_wide(&crate::i18n::tr(language, "file.save_as").replace('&', ""));
        if crate::message_box_modal(
            hwnd,
            PCWSTR(message.as_ptr()),
            PCWSTR(caption.as_ptr()),
            MB_ICONQUESTION | MB_YESNO,
        ) != IDYES
        {
            return None;
        }
    }
    Some(markup)
}

pub(crate) fn as_markdown(source: &str) -> std::io::Result<String> {
    htmd::HtmlToMarkdown::builder()
        .skip_tags(vec!["head", "script", "style"])
        .build()
        .convert(source)
}

pub(crate) fn as_html(title: &str, text: &str) -> String {
    fn escaped(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
    // Keep leading empty lines in pre-wrap text. For subsequent breaks use
    // the same explicit markup as edits so Markdown readers see them too.
    let body = text.trim_start_matches('\n');
    let mut markup = text[..text.len() - body.len()].to_owned();
    for ch in body.chars() {
        crate::epub_editor::append_inserted_xhtml_char(&mut markup, ch);
    }
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title></head><body style=\"white-space:pre-wrap\">{}</body></html>",
        escaped(title),
        markup
    )
}

pub(crate) fn save_markup(
    path: &std::path::Path,
    title: &str,
    text: String,
    markup: Option<String>,
    encoding: crate::settings::TextEncoding,
) -> std::io::Result<String> {
    use std::io::Write;
    let content = if crate::file_handler::is_html_path(path) {
        markup.unwrap_or_else(|| as_html(title, &text))
    } else if let Some(html) = markup {
        as_markdown(&html)?
    } else {
        text
    };
    let mut tmp =
        tempfile::NamedTempFile::new_in(path.parent().unwrap_or(std::path::Path::new(".")))?;
    tmp.write_all(&crate::file_handler::encode_text(&content, encoding))?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(content)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn html_saved_as_markdown_includes_edits_and_links() {
        let source = "<h2>Old heading</h2><p>See <a href='https://example.org/page'>details</a> and <strong>bold</strong>.</p>";
        let edited =
            crate::file_handler::html_to_text(source).replace("Old heading", "New heading");
        let html = crate::epub_editor::html_for_export(source, &edited, Language::English).unwrap();
        let md = as_markdown(&html).unwrap();
        assert!(md.contains("## New heading"));
        assert!(md.contains("[details](https://example.org/page)") && md.contains("**bold**"));
    }

    #[test]
    fn saved_html_round_trips_the_current_editor_text() {
        let text = "\n\nCittà < & >\n\nMore text\n";
        let html = as_html("Title < &", text);
        assert_eq!(crate::file_handler::html_to_text(&html), text);
        let md = as_markdown(&html).unwrap();
        let lines: Vec<_> = md.lines().map(str::trim_end).collect();
        let first = lines
            .iter()
            .position(|line| line.contains("Città"))
            .unwrap();
        assert_eq!(lines[first + 1], "");
        assert_eq!(lines[first + 2], "More text");
    }
}
