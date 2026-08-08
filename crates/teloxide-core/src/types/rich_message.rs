use serde::{Deserialize, Serialize};

use crate::types::RichBlock;

/// This object represents a rich message.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessage {
    /// Blocks of the rich message.
    pub blocks: Vec<RichBlock>,

    /// `true`, if the rich message content is right-to-left.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,
}

#[cfg(test)]
mod tests {
    use cool_asserts::assert_matches;

    use crate::types::{Message, MessageKind, RichBlockKnown, RichText};

    use super::*;

    #[test]
    fn de_message() {
        let json = r#"{
            "message_id": 1,
            "date": 0,
            "chat": {
                "id": 1,
                "type": "private"
            },
            "rich_message": {
                "blocks": [
                    {
                        "type": "paragraph",
                        "text": [
                            {"type": "bold", "text": "Жирный"},
                            " обычный"
                        ]
                    },
                    {
                        "type": "photo",
                        "photo": [
                            {
                                "file_id": "id",
                                "file_unique_id": "",
                                "file_size": 3452,
                                "width": 320,
                                "height": 320
                            }
                        ]
                    },
                    {
                        "type": "future_block",
                        "x": 1
                    }
                ]
            }
        }"#;

        let message = serde_json::from_str::<Message>(json).unwrap();
        assert_matches!(message.kind, MessageKind::Empty {});

        let rich_message = message.rich_message.as_ref().unwrap();
        assert_eq!(rich_message.blocks.len(), 3);
        assert_matches!(
            &rich_message.blocks[0],
            RichBlock::Known(RichBlockKnown::Paragraph { text: RichText::Concat(parts) })
                if parts.len() == 2
        );
        assert_matches!(
            &rich_message.blocks[1],
            RichBlock::Known(RichBlockKnown::Photo { photo, .. }) if photo.len() == 1
        );
        assert_matches!(&rich_message.blocks[2], RichBlock::Unknown(_));
    }

    #[test]
    fn round_trip() {
        let json = r#"{
            "blocks": [
                {"type": "paragraph", "text": "Hello"},
                {"type": "divider"}
            ],
            "is_rtl": true
        }"#;

        let rich_message: RichMessage = serde_json::from_str(json).unwrap();
        assert!(rich_message.is_rtl);

        let serialized = serde_json::to_string(&rich_message).unwrap();
        let deserialized: RichMessage = serde_json::from_str(&serialized).unwrap();
        assert_eq!(rich_message, deserialized);
    }
}
