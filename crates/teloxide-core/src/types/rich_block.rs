use serde::{Deserialize, Serialize};

use crate::types::{Animation, Audio, Location, PhotoSize, RichText, Video, Voice};

/// A block of a rich message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum RichBlock {
    /// A known rich message block.
    Known(RichBlockKnown),

    /// An unknown rich message block, forwarded as-is.
    Unknown(serde_json::Value),
}

/// A known rich message block.
///
/// The `type` field determines the block kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum RichBlockKnown {
    /// A section heading.
    #[serde(rename = "heading")]
    SectionHeading { text: RichText, size: i64 },

    /// Preformatted text.
    #[serde(rename = "pre")]
    Preformatted { text: RichText, language: Option<String> },

    /// A paragraph.
    Paragraph { text: RichText },

    /// A footer.
    Footer { text: RichText },

    /// A horizontal divider.
    Divider,

    /// A mathematical expression.
    MathematicalExpression { expression: String },

    /// An anchor.
    Anchor { name: String },

    /// A list.
    List { items: Vec<RichBlockListItem> },

    /// A block quotation.
    #[serde(rename = "blockquote")]
    BlockQuotation { blocks: Vec<RichBlock>, credit: Option<RichText> },

    /// A pull quotation.
    #[serde(rename = "pullquote")]
    PullQuotation { text: RichText, credit: Option<RichText> },

    /// A collage of blocks.
    Collage { blocks: Vec<RichBlock>, caption: Option<RichBlockCaption> },

    /// A slideshow of blocks.
    Slideshow { blocks: Vec<RichBlock>, caption: Option<RichBlockCaption> },

    /// A table.
    Table {
        cells: Vec<Vec<RichBlockTableCell>>,
        /// `true`, if the table is bordered.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_bordered: bool,
        /// `true`, if the table is striped.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_striped: bool,
        /// Caption of the table.
        caption: Option<RichText>,
    },

    /// A details block.
    Details {
        summary: RichText,
        blocks: Vec<RichBlock>,
        /// `true`, if the details block is open.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        is_open: bool,
    },

    /// A map block.
    Map {
        location: Location,
        zoom: i64,
        width: i64,
        height: i64,
        caption: Option<RichBlockCaption>,
    },

    /// An animation block.
    Animation {
        animation: Animation,
        /// `true`, if the animation is covered by a spoiler.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_spoiler: bool,
        caption: Option<RichBlockCaption>,
    },

    /// An audio block.
    Audio { audio: Audio, caption: Option<RichBlockCaption> },

    /// A photo block.
    Photo {
        photo: Vec<PhotoSize>,
        /// `true`, if the photo is covered by a spoiler.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_spoiler: bool,
        caption: Option<RichBlockCaption>,
    },

    /// A video block.
    Video {
        video: Video,
        /// `true`, if the video is covered by a spoiler.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        has_spoiler: bool,
        caption: Option<RichBlockCaption>,
    },

    /// A voice note block.
    VoiceNote { voice_note: Voice, caption: Option<RichBlockCaption> },

    /// A thinking block.
    Thinking { text: RichText },
}

/// Caption of a rich message block.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockCaption {
    /// Text of the caption.
    pub text: RichText,

    /// Credit of the caption.
    pub credit: Option<RichText>,
}

/// Item of a list rich message block.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockListItem {
    /// Label of the item.
    pub label: String,

    /// Blocks of the item.
    pub blocks: Vec<RichBlock>,

    /// `true`, if the item has a checkbox.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,

    /// `true`, if the item is checked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,

    /// Value of the item.
    pub value: Option<i64>,

    /// Type of the item.
    #[serde(rename = "type")]
    pub r#type: Option<String>,
}

/// A cell of a table rich message block.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockTableCell {
    /// Text of the cell.
    pub text: Option<RichText>,

    /// `true`, if the cell is a header cell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_header: bool,

    /// Number of columns the cell spans.
    pub colspan: Option<i64>,

    /// Number of rows the cell spans.
    pub rowspan: Option<i64>,

    /// Horizontal alignment of the cell.
    pub align: Option<String>,

    /// Vertical alignment of the cell.
    pub valign: Option<String>,
}

#[cfg(test)]
mod tests {
    use cool_asserts::assert_matches;

    use super::*;

    #[test]
    fn deserialize() {
        assert_matches!(
            serde_json::from_str::<RichBlock>(r#"{"type":"heading","text":"Header","size":2}"#)
                .unwrap(),
            RichBlock::Known(RichBlockKnown::SectionHeading { text, size })
                if matches!(&text, RichText::Plain(plain) if plain == "Header") && size == 2
        );

        assert_matches!(
            serde_json::from_str::<RichBlock>(r#"{"type":"pre","text":"code","language":"rust"}"#)
                .unwrap(),
            RichBlock::Known(RichBlockKnown::Preformatted { text, language })
                if matches!(&text, RichText::Plain(plain) if plain == "code")
                    && language.as_deref() == Some("rust")
        );

        assert_matches!(
            serde_json::from_str::<RichBlock>(r#"{"type":"divider"}"#).unwrap(),
            RichBlock::Known(RichBlockKnown::Divider)
        );

        assert_matches!(
            serde_json::from_str::<RichBlock>(r#"{"type":"future_block","x":1}"#).unwrap(),
            RichBlock::Unknown(_)
        );
    }
}
