# cursor-rs (Cursor Studio)

[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows)](https://www.microsoft.com/windows)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

Процедурный генератор статических (`.cur`) и анимированных (`.ani`) курсоров и утилита для замены системного курсора Windows на чистом **Rust** — с графическим интерфейсом **Cursor Studio** и CLI.

Без готовых картинок внутри: каждый пиксель, свечение, сглаживание и бинарный заголовок `.cur`/`.ani` собираются программно на Rust и применяются напрямую через WinAPI.

---

<p align="center">
  <img src="assets/gui-screenshot.png" alt="Cursor Studio GUI" width="540" />
</p>

## Встроенные стили

<p align="center">
  <img src="assets/styles-showcase.png" alt="Cursor Styles Showcase" width="720" />
</p>

| Стиль | Описание | Hotspot |
| --- | --- | --- |
| **Modern** | Контрастная стрелка с тёмной заливкой, неоновой обводкой и мягкой тенью | Остриё стрелки |
| **Neon** | Киберпанк-стрелка с пульсирующим внешним свечением (отлично смотрится в `.ani`) | Остриё стрелки |
| **Crosshair** | Тактический прицел с центральной точкой и контрастной обводкой | Центр (`size/2`) |
| **Ring** | Минималистичное кольцо с точкой в центре и бегущим бликом | Центр (`size/2`) |

---

## Возможности

- **GUI в один клик (`eframe` / `egui`)**:
  - живое анимированное превью с переключением тёмного/светлого фона;
  - быстрые пресеты (`Кибер-циан`, `Неон-розовый`, `Лайм-прицел`, `Золотое кольцо`);
  - выбор любого цвета, размера (`16..128 px`), анимации и скорости кадров;
  - кнопки **«Применить курсор»**, **«Вернуть стандартный»**, **«Сохранить в файл»** и **«Загрузить свой .cur / .ani»** с нативными диалогами Windows.
- **Чистые бинарные энкодеры на Rust**:
  - `.cur` — 32-битный BGRA DIB с альфа-каналом и 1-битной AND-маской;
  - `.ani` — RIFF `ACON` контейнер с чанками `anih` и `LIST`/`fram`.
- **Прямая интеграция с WinAPI (`windows-sys`)**:
  - `LoadCursorFromFileW` + `SetSystemCursor` (для основной стрелки или всех 13 стандартных ролей курсора);
  - `SystemParametersInfoW(SPI_SETCURSORS)` для мгновенного безопасного восстановления системного курсора;
  - обработчик `Ctrl+C` в CLI-режиме для автовозврата курсора.
- **Нулевая нагрузка после применения** — после нажатия «Применить курсор» программу можно закрыть, отображением занимается композитор Windows (DWM).

---

## Быстрый старт

### Требования
- Windows 10 / 11
- [Rust toolchain](https://rustup.rs/) (`cargo`)

### Сборка и запуск GUI

```powershell
git clone https://github.com/Arbuzyakaby/cursor-rs.git
cd cursor-rs
cargo run --release
```

После сборки готовый исполняемый файл находится в `target\release\cursor-rs.exe` — в релизной сборке запускается сразу окно GUI без консоли.

---

## Использование через CLI

Если передать аргументы, программа работает в режиме командной строки:

```powershell
# Сгенерировать и временно применить анимированный курсор (Enter / Ctrl+C вернёт стандартный)
cargo run --release -- set --style neon --color "#FF2E93" --animated

# Сохранить анимированный .ani курсор в файл
cargo run --release -- generate --style ring --color "#00FF88" --animated --out ring.ani

# Применить любой готовый .cur или .ani файл навсегда (для всех ролей курсора)
cargo run --release -- apply ring.ani --persist --all

# Мгновенно вернуть стандартный системный курсор Windows
cargo run --release -- restore
```

---

## Структура проекта

```text
src/
├── main.rs    # Точка входа (GUI по умолчанию + CLI-команды)
├── gui.rs     # Графический интерфейс Cursor Studio на eframe/egui
├── render.rs  # Процедурный SDF-рендерер с 4×4 суперсэмплингом и анимацией
├── format.rs  # Кодировщики форматов .cur (DIB) и .ani (RIFF ACON)
└── winapi.rs  # Обёртка WinAPI: применение/восстановление курсора и диалоги файлов
```

---

## Тесты

```powershell
cargo test
```

Тесты проверяют структуру заголовков `.cur` и `.ani`, отсутствие обрезания свечения по краям с точным совпадением `hotspot`, а также реальную загрузку сгенерированных файлов через WinAPI `LoadCursorFromFileW`.

## Лицензия

[MIT](LICENSE)
