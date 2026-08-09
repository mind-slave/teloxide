use serde::{Serialize, Serializer};

use crate::types::{
    InputFile, InputMedia, InputMediaAnimation, InputMediaAudio, InputMediaPhoto, InputMediaVideo,
    InputMediaVoiceNote, Location, RichBlock, RichBlockCaption, RichBlockKnown, RichBlockListItem,
    RichBlockTableCell, RichText,
};

/// A block in a rich formatted message to be sent.
///
/// The `type` field determines the block kind.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum InputRichBlock {
    /// A text paragraph, corresponding to the HTML tag `<p>`.
    Paragraph { text: RichText },

    /// A section heading, corresponding to the HTML tags `<h1>`-`<h6>`.
    #[serde(rename = "heading")]
    SectionHeading { text: RichText, size: i64 },

    /// A preformatted text block, corresponding to the nested HTML tags
    /// `<pre>` and `<code>`.
    #[serde(rename = "pre")]
    Preformatted { text: RichText, language: Option<String> },

    /// A footer, corresponding to the HTML tag `<footer>`.
    Footer { text: RichText },

    /// A divider, corresponding to the HTML tag `<hr/>`.
    Divider,

    /// A block with a mathematical expression in LaTeX format, corresponding
    /// to the custom HTML tag `<tg-math-block>`.
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression { expression: String },

    /// A block with an anchor, corresponding to the HTML tag `<a>` with the
    /// attribute `name`.
    Anchor { name: String },

    /// A list of blocks, corresponding to the HTML tag `<ul>` or `<ol>` with
    /// multiple nested tags `<li>`.
    List { items: Vec<InputRichBlockListItem> },

    /// A block quotation, corresponding to the HTML tag `<blockquote>`.
    #[serde(rename = "blockquote")]
    BlockQuotation { blocks: Vec<InputRichBlock>, credit: Option<RichText> },

    /// A quotation with centered text, loosely corresponding to the HTML tag
    /// `<aside>`.
    #[serde(rename = "pullquote")]
    PullQuotation { text: RichText, credit: Option<RichText> },

    /// A collage, corresponding to the custom HTML tag `<tg-collage>`.
    Collage { blocks: Vec<InputRichBlock>, caption: Option<RichBlockCaption> },

    /// A slideshow, corresponding to the custom HTML tag `<tg-slideshow>`.
    Slideshow { blocks: Vec<InputRichBlock>, caption: Option<RichBlockCaption> },

    /// A table, corresponding to the HTML tag `<table>`.
    Table {
        cells: Vec<Vec<RichBlockTableCell>>,
        /// Pass `true`, if the table has borders.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_bordered: bool,
        /// Pass `true`, if the table is striped.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_striped: bool,
        /// Caption of the table.
        caption: Option<RichText>,
    },

    /// An expandable block for details disclosure, corresponding to the HTML
    /// tag `<details>`.
    Details {
        summary: RichText,
        blocks: Vec<InputRichBlock>,
        /// Pass `true`, if the content of the block is visible by default.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_open: bool,
    },

    /// A block with a map, corresponding to the custom HTML tag `<tg-map>`.
    Map {
        location: Location,
        zoom: i64,
        width: i64,
        height: i64,
        caption: Option<RichBlockCaption>,
    },

    /// A block with an animation, corresponding to the HTML tag `<video>`.
    Animation {
        #[serde(serialize_with = "serialize_animation")]
        animation: InputMediaAnimation,
        caption: Option<RichBlockCaption>,
    },

    /// A block with a music file, corresponding to the HTML tag `<audio>`.
    Audio {
        #[serde(serialize_with = "serialize_audio")]
        audio: InputMediaAudio,
        caption: Option<RichBlockCaption>,
    },

    /// A block with a photo, corresponding to the HTML tag `<img>`.
    Photo {
        #[serde(serialize_with = "serialize_photo")]
        photo: InputMediaPhoto,
        caption: Option<RichBlockCaption>,
    },

    /// A block with a video, corresponding to the HTML tag `<video>`.
    Video {
        #[serde(serialize_with = "serialize_video")]
        video: InputMediaVideo,
        caption: Option<RichBlockCaption>,
    },

    /// A block with a voice note, corresponding to the HTML tag `<audio>`.
    #[serde(rename = "voice_note")]
    VoiceNote {
        #[serde(serialize_with = "serialize_voice_note")]
        voice_note: InputMediaVoiceNote,
        caption: Option<RichBlockCaption>,
    },

    /// A block with a "Thinking…" placeholder, corresponding to the custom
    /// HTML tag `<tg-thinking>`. The block may be used only in
    /// `sendRichMessageDraft`, therefore it can't be received in messages.
    Thinking { text: RichText },
}

// The `InputMedia*` structs don't serialize their own `type` tag — the tag is
// added by the `InputMedia` enum wrapper. Since Telegram requires the nested
// media object of an `InputRichBlock` to contain the `type` field, we
// serialize the media through the corresponding `InputMedia` variant. The tag
// always matches the block kind, so a mismatch is impossible.

fn serialize_photo<S>(photo: &InputMediaPhoto, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    InputMedia::Photo(photo.clone()).serialize(serializer)
}

fn serialize_video<S>(video: &InputMediaVideo, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    InputMedia::Video(video.clone()).serialize(serializer)
}

fn serialize_animation<S>(animation: &InputMediaAnimation, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    InputMedia::Animation(animation.clone()).serialize(serializer)
}

fn serialize_audio<S>(audio: &InputMediaAudio, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    InputMedia::Audio(audio.clone()).serialize(serializer)
}

fn serialize_voice_note<S>(
    voice_note: &InputMediaVoiceNote,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    InputMedia::VoiceNote(voice_note.clone()).serialize(serializer)
}

/// An item of a list to be sent.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockListItem {
    /// The content of the item.
    pub blocks: Vec<InputRichBlock>,

    /// Pass `true`, if the item has a checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,

    /// Pass `true`, if the item has a checked checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,

    /// For ordered lists, the numeric value of the item label.
    pub value: Option<i64>,

    /// For ordered lists, the type of the item label; must be one of "a" for
    /// lowercase letters, "A" for uppercase letters, "i" for lowercase Roman
    /// numerals, "I" for uppercase Roman numerals, or "1" for decimal numbers.
    #[serde(rename = "type")]
    pub r#type: Option<String>,
}

impl InputRichBlockListItem {
    /// Creates a new list item.
    pub fn new(blocks: Vec<InputRichBlock>) -> Self {
        Self { blocks, has_checkbox: false, is_checked: false, value: None, r#type: None }
    }

    pub fn blocks(mut self, val: Vec<InputRichBlock>) -> Self {
        self.blocks = val;
        self
    }

    /// Sets [`has_checkbox`] to `true`.
    ///
    /// [`has_checkbox`]: InputRichBlockListItem::has_checkbox
    pub fn has_checkbox(mut self) -> Self {
        self.has_checkbox = true;
        self
    }

    /// Sets [`is_checked`] to `true`.
    ///
    /// [`is_checked`]: InputRichBlockListItem::is_checked
    pub fn is_checked(mut self) -> Self {
        self.is_checked = true;
        self
    }

    pub const fn value(mut self, val: i64) -> Self {
        self.value = Some(val);
        self
    }

    pub fn r#type<S>(mut self, val: S) -> Self
    where
        S: Into<String>,
    {
        self.r#type = Some(val.into());
        self
    }
}

impl InputRichBlockListItem {
    pub(crate) fn files(&self) -> Vec<&InputFile> {
        self.blocks.iter().flat_map(InputRichBlock::files).collect()
    }

    pub(crate) fn files_mut(&mut self) -> Vec<&mut InputFile> {
        self.blocks.iter_mut().flat_map(InputRichBlock::files_mut).collect()
    }
}

impl InputRichBlock {
    /// Returns all files contained in this block (including nested blocks).
    pub(crate) fn files(&self) -> Vec<&InputFile> {
        let mut files = Vec::new();
        self.collect_files(&mut files);
        files
    }

    /// Returns all files contained in this block (including nested blocks).
    pub(crate) fn files_mut(&mut self) -> Vec<&mut InputFile> {
        let mut files = Vec::new();
        self.collect_files_mut(&mut files);
        files
    }

    fn collect_files<'a>(&'a self, files: &mut Vec<&'a InputFile>) {
        use InputRichBlock::*;

        match self {
            Animation { animation, .. } => {
                files.push(&animation.media);
                files.extend(animation.thumbnail.iter());
            }
            Audio { audio, .. } => {
                files.push(&audio.media);
                files.extend(audio.thumbnail.iter());
            }
            Photo { photo, .. } => files.push(&photo.media),
            Video { video, .. } => {
                files.push(&video.media);
                files.extend(video.thumbnail.iter());
            }
            VoiceNote { voice_note, .. } => files.push(&voice_note.media),
            List { items, .. } => items.iter().for_each(|item| files.extend(item.files())),
            BlockQuotation { blocks, .. }
            | Collage { blocks, .. }
            | Slideshow { blocks, .. }
            | Details { blocks, .. } => blocks.iter().for_each(|b| b.collect_files(files)),
            _ => {}
        }
    }

    fn collect_files_mut<'a>(&'a mut self, files: &mut Vec<&'a mut InputFile>) {
        use InputRichBlock::*;

        match self {
            Animation { animation, .. } => {
                files.push(&mut animation.media);
                files.extend(animation.thumbnail.iter_mut());
            }
            Audio { audio, .. } => {
                files.push(&mut audio.media);
                files.extend(audio.thumbnail.iter_mut());
            }
            Photo { photo, .. } => files.push(&mut photo.media),
            Video { video, .. } => {
                files.push(&mut video.media);
                files.extend(video.thumbnail.iter_mut());
            }
            VoiceNote { voice_note, .. } => files.push(&mut voice_note.media),
            List { items, .. } => items.iter_mut().for_each(|item| files.extend(item.files_mut())),
            BlockQuotation { blocks, .. }
            | Collage { blocks, .. }
            | Slideshow { blocks, .. }
            | Details { blocks, .. } => blocks.iter_mut().for_each(|b| b.collect_files_mut(files)),
            _ => {}
        }
    }
}

impl From<RichBlock> for InputRichBlock {
    fn from(value: RichBlock) -> Self {
        use RichBlockKnown::*;

        match value {
            RichBlock::Unknown(_) => {
                // Unknown blocks cannot be sent back, so they're dropped.
                InputRichBlock::Divider
            }
            RichBlock::Known(SectionHeading { text, size }) => {
                InputRichBlock::SectionHeading { text, size }
            }
            RichBlock::Known(Preformatted { text, language }) => {
                InputRichBlock::Preformatted { text, language }
            }
            RichBlock::Known(Paragraph { text }) => InputRichBlock::Paragraph { text },
            RichBlock::Known(Footer { text }) => InputRichBlock::Footer { text },
            RichBlock::Known(Divider) => InputRichBlock::Divider,
            RichBlock::Known(MathematicalExpression { expression }) => {
                InputRichBlock::MathematicalExpression { expression }
            }
            RichBlock::Known(Anchor { name }) => InputRichBlock::Anchor { name },
            RichBlock::Known(List { items }) => {
                InputRichBlock::List { items: items.into_iter().map(Into::into).collect() }
            }
            RichBlock::Known(BlockQuotation { blocks, credit }) => InputRichBlock::BlockQuotation {
                blocks: blocks.into_iter().map(Into::into).collect(),
                credit,
            },
            RichBlock::Known(PullQuotation { text, credit }) => {
                InputRichBlock::PullQuotation { text, credit }
            }
            RichBlock::Known(Collage { blocks, caption }) => InputRichBlock::Collage {
                blocks: blocks.into_iter().map(Into::into).collect(),
                caption,
            },
            RichBlock::Known(Slideshow { blocks, caption }) => InputRichBlock::Slideshow {
                blocks: blocks.into_iter().map(Into::into).collect(),
                caption,
            },
            RichBlock::Known(Table { cells, is_bordered, is_striped, caption }) => {
                InputRichBlock::Table { cells, is_bordered, is_striped, caption }
            }
            RichBlock::Known(Details { summary, blocks, is_open }) => InputRichBlock::Details {
                summary,
                blocks: blocks.into_iter().map(Into::into).collect(),
                is_open,
            },
            RichBlock::Known(Map { location, zoom, width, height, caption }) => {
                InputRichBlock::Map { location, zoom, width, height, caption }
            }
            RichBlock::Known(Animation { animation, has_spoiler, caption }) => {
                let mut input =
                    InputMediaAnimation::new(InputFile::file_id(animation.file.id.clone()));
                if has_spoiler {
                    input = input.spoiler();
                }
                InputRichBlock::Animation { animation: input, caption }
            }
            RichBlock::Known(Audio { audio, caption }) => InputRichBlock::Audio {
                audio: InputMediaAudio::new(InputFile::file_id(audio.file.id.clone())),
                caption,
            },
            RichBlock::Known(Photo { photo, has_spoiler, caption }) => {
                let largest = photo.into_iter().max_by_key(|p| p.width * p.height);
                let mut input = largest
                    .map(|p| InputMediaPhoto::new(InputFile::file_id(p.file.id)))
                    .unwrap_or_else(|| InputMediaPhoto::new(InputFile::file_id("".into())));
                if has_spoiler {
                    input = input.spoiler();
                }
                InputRichBlock::Photo { photo: input, caption }
            }
            RichBlock::Known(Video { video, has_spoiler, caption }) => {
                let mut input = InputMediaVideo::new(InputFile::file_id(video.file.id.clone()));
                if has_spoiler {
                    input = input.spoiler();
                }
                InputRichBlock::Video { video: input, caption }
            }
            RichBlock::Known(VoiceNote { voice_note, caption }) => InputRichBlock::VoiceNote {
                voice_note: InputMediaVoiceNote::new(InputFile::file_id(
                    voice_note.file.id.clone(),
                )),
                caption,
            },
            RichBlock::Known(Thinking { text }) => InputRichBlock::Thinking { text },
        }
    }
}

impl From<RichBlockListItem> for InputRichBlockListItem {
    fn from(value: RichBlockListItem) -> Self {
        Self {
            blocks: value.blocks.into_iter().map(Into::into).collect(),
            has_checkbox: value.has_checkbox,
            is_checked: value.is_checked,
            value: value.value,
            r#type: value.r#type,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize() {
        let block = InputRichBlock::Paragraph { text: RichText::Plain("Hello".to_owned()) };
        let json = serde_json::to_string(&block).unwrap();
        assert_eq!(json, r#"{"type":"paragraph","text":"Hello"}"#);

        let block =
            InputRichBlock::SectionHeading { text: RichText::Plain("Header".to_owned()), size: 2 };
        let json = serde_json::to_string(&block).unwrap();
        assert_eq!(json, r#"{"type":"heading","text":"Header","size":2}"#);

        let block = InputRichBlock::VoiceNote {
            voice_note: InputMediaVoiceNote::new(crate::types::InputFile::file_id("id".into())),
            caption: None,
        };
        let json = serde_json::to_string(&block).unwrap();
        assert_eq!(
            json,
            r#"{"type":"voice_note","voice_note":{"type":"voice_note","media":"id"}}"#
        );
    }
}
