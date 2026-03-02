use teloxide::{
    prelude::*,
    types::{
        InlineKeyboardButton, InlineKeyboardMarkup,
        KeyboardButton, KeyboardMarkup, ParseMode,
    },
};
use std::env;
use dotenv::dotenv;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let bot = Bot::from_env();
    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler))
        .branch(Update::filter_callback_query().endpoint(callback_handler));

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

async fn message_handler(bot: Bot, msg: Message) -> ResponseResult<()> {
    if let Some(text) = msg.text() {
        match text {
            "/start" => {
                let name = msg.from.as_ref().map(|u| u.first_name.as_str()).unwrap_or("друг");
                bot.send_message(
                    msg.chat.id,
                    format!("Привет! {name}, добро пожаловать в магазин Earldom"),
                )
                .reply_markup(main_keyboard())
                .await?;
            }
            "Каталог" => {
                bot.send_message(msg.chat.id, "**********каталог**********")
                    .reply_markup(catalogue_keyboard())
                    .await?;
            }
            "Контакты" => {
                bot.send_message(
                    msg.chat.id,
                    "Консультант–продавец:\n\t@nostaz09\nРазработчик:\n\t@Pontooned",
                )
                .await?;
            }
            _ => {}
        }
    }
    Ok(())
}

async fn callback_handler(bot: Bot, q: CallbackQuery) -> ResponseResult<()> {
    if let Some(data) = &q.data {
        let price_dost = env::var("PRICE_DOST").unwrap_or_default();

        let product = match data.as_str() {
            "Холодильник" => Some(("Kit fort КТ–3159–1", env::var("PRICE_HOLOD").unwrap_or_default())),
            "Микроволновка" => Some(("Hi M020B03 Black", env::var("PRICE_MICRO").unwrap_or_default())),
            "Тостер" => Some(("Hi HTS–002", env::var("PRICE_TOSTER").unwrap_or_default())),
            "Стиральная машина" => Some(("Indent EWSB 5085 CIS", env::var("PRICE_STIR").unwrap_or_default())),
            "Морозильная камера" => Some(("Indent DFZ 5175", env::var("PRICE_MOROZ").unwrap_or_default())),
            "Телевизор" => Some(("Hi IPHIX-32H181MSY", env::var("PRICE_TV").unwrap_or_default())),
            "Телефон" => Some(("15 Pro Maximum", env::var("PRICE_PHONE").unwrap_or_default())),
            "Духовка" => Some(("Goren BOS6737E13FBG", env::var("PRICE_DUN").unwrap_or_default())),
            _ => None,
        };

        if let Some((model, price)) = product {
            if let Some(msg) = &q.message {
                bot.send_message(
                    msg.chat().id,
                    format!(
                        "вы выбрали:\t{data}\nмодель:\t{model}\nстоимость:\t{price}/ 0$\nза доставку: {price_dost}"
                    ),
                )
                .parse_mode(ParseMode::Html)
                .await?;
            }
        }
    }

    bot.answer_callback_query(&q.id).await?;
    Ok(())
}

fn main_keyboard() -> KeyboardMarkup {
    KeyboardMarkup::new(vec![
        vec![KeyboardButton::new("Каталог")],
        vec![KeyboardButton::new("Контакты")],
    ])
    .resize_keyboard()
}

fn catalogue_keyboard() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            InlineKeyboardButton::callback("Холодильник", "Холодильник"),
            InlineKeyboardButton::callback("Тостер", "Тостер"),
        ],
        vec![
            InlineKeyboardButton::callback("Микроволновка", "Микроволновка"),
            InlineKeyboardButton::callback("Морозильная камера", "Морозильная камера"),
        ],
        vec![
            InlineKeyboardButton::callback("Стиральная машина", "Стиральная машина"),
            InlineKeyboardButton::callback("Телевизор", "Телевизор"),
        ],
        vec![
            InlineKeyboardButton::callback("Духовка", "Духовка"),
            InlineKeyboardButton::callback("Мобильный телефон", "Телефон"),
        ],
    ])
}
