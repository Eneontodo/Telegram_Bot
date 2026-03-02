from aiogram.types import InlineKeyboardButton, KeyboardButton
from aiogram.utils.keyboard import InlineKeyboardBuilder, ReplyKeyboardBuilder

# Инлайн-клавиатура (каталог)
_inline = InlineKeyboardBuilder()
_inline.row(
    InlineKeyboardButton(text="Холодильник",       callback_data="Холодильник"),
    InlineKeyboardButton(text="Тостер",            callback_data="Тостер"),
)
_inline.row(
    InlineKeyboardButton(text="Микроволновка",     callback_data="Микроволновка"),
    InlineKeyboardButton(text="Морозильная камера",callback_data="Морозильная камера"),
)
_inline.row(
    InlineKeyboardButton(text="Стиральная машина", callback_data="Стиральная машина"),
    InlineKeyboardButton(text="Телевизор",         callback_data="Телевизор"),
)
_inline.row(
    InlineKeyboardButton(text="Духовка",           callback_data="Духовка"),
    InlineKeyboardButton(text="Мобильный телефон", callback_data="Телефон"),
)
ass = _inline.as_markup()

# Reply-клавиатура (главное меню)
_reply = ReplyKeyboardBuilder()
_reply.add(KeyboardButton(text="Каталог"))
_reply.add(KeyboardButton(text="Контакты"))
_reply.adjust(1)
explor = _reply.as_markup(resize_keyboard=True)
