import asyncio
from os import getenv
from aiogram import Bot, Dispatcher, types, F
from aiogram.filters import Command
from aiogram.enums import ParseMode
from dotenv import load_dotenv
import inline

load_dotenv()

bot = Bot(token=getenv("TOKEN"))
dp = Dispatcher()

@dp.message(Command("start"))
async def start(message: types.Message):
    await message.answer(
        f"Привет! {message.from_user.first_name}, добро пожаловать в магазин Earldom",
        reply_markup=inline.explor
    )

@dp.callback_query()
async def catalogue(callback: types.CallbackQuery):
    products = {
        "Холодильник":      ("Kit fort КТ–3159–1",      getenv("PRICE_HOLOD")),
        "Микроволновка":    ("Hi M020B03 Black",         getenv("PRICE_MICRO")),
        "Тостер":           ("Hi HTS–002",               getenv("PRICE_TOSTER")),
        "Стиральная машина":("Indent EWSB 5085 CIS",     getenv("PRICE_STIR")),
        "Морозильная камера":("Indent DFZ 5175",         getenv("PRICE_MOROZ")),
        "Телевизор":        ("Hi IPHIX-32H181MSY",       getenv("PRICE_TV")),
        "Телефон":          ("15 Pro Maximum",           getenv("PRICE_PHONE")),
        "Духовка":          ("Goren BOS6737E13FBG",      getenv("PRICE_DUN")),
    }
    if callback.data in products:
        model, price = products[callback.data]
        await callback.message.answer(
            f"вы выбрали:\t{callback.data},\n"
            f"модель:\t{model}\n"
            f"стоимость:\t{price}/ 0$\n"
            f"за доставку: {getenv('PRICE_DOST')}",
            parse_mode=ParseMode.HTML
        )
    await callback.answer()  # обязательно, чтобы убрать "часики" у кнопки

@dp.message(F.text == "Каталог")
async def assort(message: types.Message):
    await message.answer("*" * 10 + "каталог" + "*" * 10, reply_markup=inline.ass)

@dp.message(F.text == "Контакты")
async def contact(message: types.Message):
    await message.answer("Консультант–продавец:\n\t@nostaz09\nРазработчик:\n\t@Pontooned")

async def main():
    await dp.start_polling(bot)

if __name__ == "__main__":
    asyncio.run(main())
