use serde::Serialize;

use crate::types::{InputFile, InputMedia, InputRichBlock, RichMessage};

/// Describes a rich message to be sent. Exactly one of the fields `html`,
/// `markdown`, or `blocks` must be used.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessage {
    /// Content of the rich message to send described as a list of blocks.
    pub blocks: Option<Vec<InputRichBlock>>,

    /// Content of the rich message to send described using HTML formatting.
    pub html: Option<String>,

    /// Content of the rich message to send described using Markdown formatting.
    pub markdown: Option<String>,

    /// List of media that are specified in the `markdown` or `html` fields
    /// using `tg://photo?id=`, `tg://video?id=`, and `tg://audio?id=` links.
    pub media: Option<Vec<InputRichMessageMedia>>,

    /// Pass `true`, if the rich message must be shown right-to-left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,

    /// Pass `true` to skip automatic detection of entities (e.g., URLs, email
    /// addresses, username mentions, hashtags, cashtags, bot commands, or
    /// phone numbers) in the text.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_entity_detection: bool,
}

impl InputRichMessage {
    /// Creates a new empty `InputRichMessage`.
    pub const fn new() -> Self {
        Self {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: false,
            skip_entity_detection: false,
        }
    }

    pub fn blocks(mut self, val: Vec<InputRichBlock>) -> Self {
        self.blocks = Some(val);
        self
    }

    pub fn html<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.html = Some(val.into());
        self
    }

    pub fn markdown<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.markdown = Some(val.into());
        self
    }

    pub fn media(mut self, val: Vec<InputRichMessageMedia>) -> Self {
        self.media = Some(val);
        self
    }

    /// Sets [`is_rtl`] to `true`.
    ///
    /// [`is_rtl`]: InputRichMessage::is_rtl
    pub fn is_rtl(mut self) -> Self {
        self.is_rtl = true;
        self
    }

    /// Sets [`skip_entity_detection`] to `true`.
    ///
    /// [`skip_entity_detection`]: InputRichMessage::skip_entity_detection
    pub fn skip_entity_detection(mut self) -> Self {
        self.skip_entity_detection = true;
        self
    }

    /// Returns all files contained in this message.
    pub(crate) fn files(&self) -> Vec<&InputFile> {
        let mut files = Vec::new();
        files.extend(self.blocks.iter().flatten().flat_map(InputRichBlock::files));
        files.extend(self.media.iter().flatten().flat_map(|m| m.media.files().collect::<Vec<_>>()));
        files
    }

    /// Returns all files contained in this message.
    pub(crate) fn files_mut(&mut self) -> Vec<&mut InputFile> {
        let mut files = Vec::new();
        files.extend(self.blocks.iter_mut().flatten().flat_map(InputRichBlock::files_mut));
        files.extend(
            self.media.iter_mut().flatten().flat_map(|m| m.media.files_mut().collect::<Vec<_>>()),
        );
        files
    }
}

impl Default for InputRichMessage {
    fn default() -> Self {
        Self::new()
    }
}

impl From<RichMessage> for InputRichMessage {
    fn from(value: RichMessage) -> Self {
        Self {
            blocks: Some(value.blocks.into_iter().map(Into::into).collect()),
            html: None,
            markdown: None,
            media: None,
            is_rtl: value.is_rtl,
            skip_entity_detection: false,
        }
    }
}

/// Describes a media element embedded in an outgoing rich message.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a `tg://photo?id=`,
    /// `tg://video?id=`, or `tg://audio?id=` link.
    pub id: String,

    /// The media to be sent. Everything except the media itself and its
    /// properties is ignored.
    pub media: InputMedia,
}

impl InputRichMessageMedia {
    pub fn new(id: String, media: InputMedia) -> Self {
        Self { id, media }
    }

    pub fn id<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.id = val.into();
        self
    }

    pub fn media(mut self, val: InputMedia) -> Self {
        self.media = val;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::InputMediaPhoto;

    #[test]
    fn serialize_blocks() {
        let message = InputRichMessage::new().blocks(vec![crate::types::InputRichBlock::Divider]);
        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(json, r#"{"blocks":[{"type":"divider"}]}"#);
    }

    #[test]
    fn serialize_html_media() {
        let message = InputRichMessage::new().html("<p>Hello</p>".to_owned()).media(vec![
            InputRichMessageMedia::new(
                "photo1".to_owned(),
                InputMedia::Photo(InputMediaPhoto::new(crate::types::InputFile::file_id(
                    "id".into(),
                ))),
            ),
        ]);
        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(
            json,
            r#"{"html":"<p>Hello</p>","media":[{"id":"photo1","media":{"type":"photo","media":"id"}}]}"#
        );
    }

    #[test]
    fn round_trip_from_rich_message() {
        let rich_message: RichMessage = serde_json::from_str(
            r#"{
                "blocks": [
                    {"type": "paragraph", "text": "Hello"},
                    {
                        "type": "photo",
                        "photo": [
                            {"file_id": "small_id", "file_unique_id": "su", "file_size": 100, "width": 100, "height": 100},
                            {"file_id": "large_id", "file_unique_id": "lu", "file_size": 1024, "width": 320, "height": 320}
                        ],
                        "has_spoiler": true,
                        "caption": {"text": "Photo caption", "credit": "Author"}
                    },
                    {"type": "future_block", "x": 1}
                ],
                "is_rtl": true
            }"#,
        )
        .unwrap();

        let input: InputRichMessage = rich_message.into();
        let json = serde_json::to_string(&input).unwrap();
        assert_eq!(
            json,
            r#"{"blocks":[{"type":"paragraph","text":"Hello"},{"type":"photo","photo":{"type":"photo","media":"large_id","has_spoiler":true},"caption":{"text":"Photo caption","credit":"Author"}},{"type":"divider"}],"is_rtl":true}"#
        );
    }
}
