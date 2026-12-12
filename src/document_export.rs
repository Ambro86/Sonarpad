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

fn html_document(title: &str, body_attributes: &str, body: &str) -> String {
    let title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{title}</title></head><body{body_attributes}>{body}</body></html>"
    )
}

pub(crate) fn markdown_as_html(title: &str, text: &str) -> String {
    html_document(title, "", &markdown::to_html(text))
}

pub(crate) fn as_html(title: &str, text: &str) -> String {
    // Keep leading empty lines in pre-wrap text. For subsequent breaks use
    // the same explicit markup as edits so Markdown readers see them too.
    let body = text.trim_start_matches('\n');
    let mut markup = text[..text.len() - body.len()].to_owned();
    for ch in body.chars() {
        crate::epub_editor::append_inserted_xhtml_char(&mut markup, ch);
    }
    html_document(title, " style=\"white-space:pre-wrap\"", &markup)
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
    fn markdown_saved_as_html_keeps_formatting_on_subsequent_save() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("chapter.html");
        let title = "Story & notes";
        let md = "# Chapter one\n\nA **bold** word and an *italic* one.\n\n- [Next](chapter2.html)\n\n`**literal**`";
        let encoding = crate::settings::TextEncoding::Utf8Bom;
        let save = |text: &str, html| {
            save_markup(&path, title, text.to_owned(), Some(html), encoding).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            String::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap().to_vec()).unwrap()
        };
        let html = save(md, markdown_as_html(title, md));
        assert!(html.contains("<title>Story &amp; notes</title>"));
        assert!(html.contains("<h1>Chapter one</h1>"));
        assert!(html.contains("<strong>bold</strong>") && html.contains("<em>italic</em>"));
        assert!(html.contains("<li><a href=\"chapter2.html\">Next</a></li>"));
        assert!(html.contains("<code>**literal**</code>"));
        let edited = crate::file_handler::html_to_text(&html).replace("Chapter one", "Chapter two");
        let revised =
            crate::epub_editor::html_for_export(&html, &edited, Language::English).unwrap();
        let saved = save(&edited, revised);
        assert!(saved.contains("<h1>Chapter two</h1>") && saved.contains("<strong>bold</strong>"));
        assert_eq!(crate::file_handler::html_to_text(&saved), edited);
    }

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
