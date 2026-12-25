# deepseek-peak

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Трей-индикатор скидки DeepSeek API (off-peak) для Windows. Один exe без внешних зависимостей: нужны только системные DLL Windows 10/11. Конфиг создаётся сам при первом запуске.

![Окно программы](assets/preview.png)

## Что показывает

- Крупно — когда действует скидка, в местном времени компьютера.
- Плашка статуса: зелёная при скидке, красная при полной цене.
- Иконка в трее меняет цвет так же.
- Крестик, минимизация и кнопка скрывают окно в трей. Выход — ПКМ по иконке → «Выход».
- Автоперезагрузка `deepseek-peak.conf` при изменении файла.

## Конфиг

При первом запуске exe создаёт `%TEMP%\deepseek-peak\deepseek-peak.conf`. Путь берётся через системный API временного каталога. Всё расписание в этом файле, в коде расписания нет. Время — UTC. Если временные файлы Windows удалены, конфиг пересоздастся со значениями по умолчанию.

```ini
peak = 01:00-04:00 Mon-Fri
peak = 06:00-10:00 Mon-Fri
discount = 0.5
holiday = 2026-01-01
holiday = 2027-01-01
```

- `peak` — окно пика: диапазон часов и дни (`Daily`, `Mon-Fri`, `Mon,Wed,Fri`). Ключ можно повторять.
- `discount` — множитель цены в off-peak: `0.5` = половина.
- `holiday` — дата `YYYY-MM-DD`, в этот день пика нет. Ключ можно повторять.

Схема цен: https://api-docs.deepseek.com/quick_start/pricing

## Сборка и тесты

```sh
cargo test
cargo build --release
```

Нужен Rust с таргетом `x86_64-pc-windows-gnullvm` и llvm-mingw в `PATH` (для `windres`: иконка exe-файла). Без `windres` сборка пройдёт без иконки файла.

## Готовый exe

В [Releases](https://github.com/for1lord/deepseek-peak/releases). Скачайте `deepseek-peak.exe` и запустите.

## Лицензия

[MIT](LICENSE).