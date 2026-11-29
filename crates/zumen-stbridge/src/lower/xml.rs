//! UTF-8 の新しい文書を書く。要素名・属性名は書き手の定数だけを受け取る。
use zumen_base::{Cx, Kind};
use zumen_sdk::Error;

#[derive(Default)]
pub(super) struct Xml(pub String);

impl Xml {
    pub fn raw(&mut self, text: &str, cx: &mut Cx) -> Result<(), Error> {
        cx.check(Kind::DecodedBytes, text.len() as u64)?;
        cx.check(Kind::Work, 1 + text.len() as u64 / 64)?;
        self.0.push_str(text);
        Ok(())
    }

    pub fn tag(
        &mut self,
        name: &'static str,
        attrs: &[(&str, &str)],
        empty: bool,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        self.raw("<", cx)?;
        self.raw(name, cx)?;
        for &(name, value) in attrs {
            self.raw(" ", cx)?;
            self.raw(name, cx)?;
            self.raw("=\"", cx)?;
            cx.check(Kind::Work, 1 + value.len() as u64 / 64)?;
            let mut start = 0;
            for (offset, ch) in value.char_indices() {
                let escaped = match ch {
                    '&' => "&amp;",
                    '<' => "&lt;",
                    '>' => "&gt;",
                    '"' => "&quot;",
                    '\n' => "&#10;",
                    '\r' => "&#13;",
                    '\t' => "&#9;",
                    '\0'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => return Err(Error::Invalid),
                    _ => continue,
                };
                self.raw(value.get(start..offset).ok_or(Error::Invalid)?, cx)?;
                self.raw(escaped, cx)?;
                start = offset + ch.len_utf8();
            }
            self.raw(value.get(start..).ok_or(Error::Invalid)?, cx)?;
            self.raw("\"", cx)?;
        }
        self.raw(if empty { "/>\n" } else { ">\n" }, cx)
    }

    pub fn close(&mut self, name: &'static str, cx: &mut Cx) -> Result<(), Error> {
        self.raw("</", cx)?;
        self.raw(name, cx)?;
        self.raw(">\n", cx)
    }
}
