//! Rich messages demo.
//!
//! Sends an example rich message (Bot API 10.1/10.2) to the chat where the
//! command was issued. This is a validation of the wire format of our
//! `sendRichMessage` implementation against the real Telegram API.
//!
//! Run:
//! ```bash
//! TELOXIDE_TOKEN=<your bot token> cargo run --example rich_message
//! ```
//!
//! Commands:
//! - `/start` — sends a rich message with a photo collage;
//! - `/text` — sends the same rich message without media, to compare.

use std::error::Error;

use teloxide::{
    prelude::*,
    types::{
        InputFile, InputMediaPhoto, InputRichBlock, InputRichMessage, RichBlockCaption, RichText,
    },
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    pretty_env_logger::init();
    log::info!("Starting rich message bot...");

    let bot = Bot::from_env();

    let handler = dptree::entry().branch(Update::filter_message().endpoint(message_handler));

    Dispatcher::builder(bot, handler).enable_ctrlc_handler().build().dispatch().await;
    Ok(())
}

/// A simple text paragraph block.
fn paragraph(text: impl Into<String>) -> InputRichBlock {
    InputRichBlock::Paragraph { text: RichText::Plain(text.into()) }
}

/// A photo block with a given `picsum` seed.
fn photo(seed: &str) -> InputRichBlock {
    InputRichBlock::Photo {
        photo: InputMediaPhoto::new(InputFile::url(
            format!("https://picsum.photos/seed/{seed}/1024/768").parse().unwrap(),
        )),
        caption: None,
    }
}

/// Paragraphs of the demo announcement.
fn announcement_paragraphs() -> Vec<InputRichBlock> {
    vec![
        paragraph("Смартфон Nova X — флагман с нейросетью на борту"),
        paragraph("Цена: 79 990 ₽"),
        paragraph("8 ГБ ОЗУ, 256 ГБ ПЗУ, AMOLED 120 Гц, камера 200 МП"),
        paragraph("Теги: #смартфон #nova #флагман"),
    ]
}

/// A rich message with a photo collage on top of the announcement paragraphs.
fn rich_message_with_collage() -> InputRichMessage {
    let collage = InputRichBlock::Collage {
        blocks: vec![photo("rich1"), photo("rich2"), photo("rich3")],
        caption: Some(RichBlockCaption {
            text: RichText::Plain("Nova X — вид со всех сторон".to_owned()),
            credit: None,
        }),
    };

    let mut blocks = vec![collage];
    blocks.extend(announcement_paragraphs());

    InputRichMessage::new().blocks(blocks)
}

/// The same announcement without media.
fn rich_message_text_only() -> InputRichMessage {
    InputRichMessage::new().blocks(announcement_paragraphs())
}

async fn message_handler(bot: Bot, msg: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    if let Some(text) = msg.text() {
        match text.trim() {
            "/start" => {
                bot.send_rich_message(msg.chat.id, rich_message_with_collage()).await?;
            }
            "/text" => {
                bot.send_rich_message(msg.chat.id, rich_message_text_only()).await?;
            }
            _ => {
                bot.send_message(
                    msg.chat.id,
                    "Используйте /start или /text для проверки rich-сообщений.",
                )
                .await?;
            }
        }
    }

    Ok(())
}
