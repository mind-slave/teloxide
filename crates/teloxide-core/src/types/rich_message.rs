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

    use crate::types::{Message, MessageId, MessageKind, MessageOrigin, RichBlockKnown, RichText};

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
    fn de_channel_copy_keeps_forward_origin() {
        // Regression: a rich channel post copied into a linked discussion
        // group arrives with `forward_origin` at the top level of the Message
        // object. It used to be dropped because `forward_origin` lived inside
        // `MessageCommon` (never populated for rich messages), so
        // `forward_from_message_id` returned `None` and system-copy handlers
        // never fired.
        let json = r#"{
            "message_id": 1,
            "date": 0,
            "chat": {
                "id": -1001277684982,
                "type": "group",
                "title": "Test group"
            },
            "sender_chat": {
                "id": -1001630712298,
                "type": "channel",
                "title": "TEST_CHANNEL1"
            },
            "forward_origin": {
                "type": "channel",
                "chat": {
                    "id": -1001630712298,
                    "type": "channel",
                    "title": "TEST_CHANNEL1"
                },
                "message_id": 777,
                "date": 0
            },
            "rich_message": {
                "blocks": [
                    {
                        "type": "paragraph",
                        "text": "Hello"
                    }
                ]
            }
        }"#;

        let message = serde_json::from_str::<Message>(json).unwrap();
        assert_matches!(message.kind, MessageKind::Empty {});

        let origin = message.forward_origin().unwrap();
        assert_matches!(
            origin,
            MessageOrigin::Channel { message_id, .. } if *message_id == MessageId(777)
        );
        assert_eq!(message.forward_from_message_id(), Some(MessageId(777)));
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
