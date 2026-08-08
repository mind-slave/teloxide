use serde::{Deserialize, Serialize};

use crate::types::User;

/// Rich text formatting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum RichText {
    /// Plain text.
    Plain(String),

    /// A concatenation of multiple rich text elements.
    Concat(Vec<RichText>),

    /// Rich text with additional styling.
    Styled(Box<RichTextStyled>),

    /// Unknown rich text representation, forwarded as-is.
    Unknown(serde_json::Value),
}

/// A styled rich text element.
///
/// The `type` field determines the styling.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum RichTextStyled {
    /// Bold text.
    Bold { text: RichText },

    /// Italic text.
    Italic { text: RichText },

    /// Underlined text.
    Underline { text: RichText },

    /// Strikethrough text.
    Strikethrough { text: RichText },

    /// Spoiler text.
    Spoiler { text: RichText },

    /// Subscript text.
    Subscript { text: RichText },

    /// Superscript text.
    Superscript { text: RichText },

    /// Marked text.
    Marked { text: RichText },

    /// Monowidth text.
    Code { text: RichText },

    /// A date and time.
    DateTime { text: RichText, unix_time: i64, date_time_format: String },

    /// A text mention of a user.
    TextMention { text: RichText, user: User },

    /// A custom emoji.
    CustomEmoji { custom_emoji_id: String, alternative_text: String },

    /// A mathematical expression.
    MathematicalExpression { expression: String },

    /// A clickable URL.
    Url { text: RichText, url: String },

    /// An email address.
    EmailAddress { text: RichText, email_address: String },

    /// A phone number.
    PhoneNumber { text: RichText, phone_number: String },

    /// A bank card number.
    BankCardNumber { text: RichText, bank_card_number: String },

    /// A username mention.
    Mention { text: RichText, username: String },

    /// A hashtag.
    Hashtag { text: RichText, hashtag: String },

    /// A cashtag.
    Cashtag { text: RichText, cashtag: String },

    /// A bot command.
    BotCommand { text: RichText, bot_command: String },

    /// An anchor.
    Anchor { name: String },

    /// A link to an anchor.
    AnchorLink { text: RichText, anchor_name: String },

    /// A reference.
    Reference { text: RichText, name: String },

    /// A link to a reference.
    ReferenceLink { text: RichText, reference_name: String },
}

#[cfg(test)]
mod tests {
    use cool_asserts::assert_matches;

    use super::*;

    #[test]
    fn deserialize() {
        assert_eq!(
            RichText::Plain("hello".to_owned()),
            serde_json::from_str::<RichText>(r#""hello""#).unwrap()
        );

        assert_matches!(
            serde_json::from_str::<RichText>(r#"["a", "b"]"#).unwrap(),
            RichText::Concat(parts) if parts == vec![
                RichText::Plain("a".to_owned()),
                RichText::Plain("b".to_owned()),
            ]
        );

        assert_matches!(
            serde_json::from_str::<RichText>(
                r#"{"type":"custom_emoji","custom_emoji_id":"123","alternative_text":"emoji"}"#
            )
            .unwrap(),
            RichText::Styled(styled) if matches!(
                styled.as_ref(),
                RichTextStyled::CustomEmoji { custom_emoji_id, alternative_text }
                    if custom_emoji_id == "123" && alternative_text == "emoji"
            )
        );

        assert_matches!(
            serde_json::from_str::<RichText>(r#"{"type":"x","y":1}"#).unwrap(),
            RichText::Unknown(_)
        );
    }
}
