# omni-hollywood

[English](README.md) | [Русский](README.ru.md)

![omni-hollywood](docs/images/banner.svg)

hollywood одним Rust-бинарником. Без tmux и внешних программ: панели и
виджеты рисует сам бинарник. Зависимостей ноль, только ANSI-эскейпы и
`stty` для raw-режима и размера терминала.

Оригинальный hollywood это 744 строки shell-обёрток вокруг tmux и примерно
20 внешних утилит: htop, cmatrix, hexdump и компания. Здесь идея та же,
терминал, забитый голливудской техноболтовнёй, но в одном процессе. У
оригинала панель умирает, если программа виджета не установлена. Тут все
виджеты встроены, умирать некому.

## Установка

Скрипт установки спросит способ, папку и нужен ли алиас `hollywood`:

```sh
curl -fsSL https://raw.githubusercontent.com/Zukioralian/omni-hollywood/main/install.sh | sh
```

На Windows:

```powershell
irm https://raw.githubusercontent.com/Zukioralian/omni-hollywood/main/install.ps1 | iex
```

Через Cargo:

```sh
cargo install omni-hollywood
```

Homebrew:

```sh
brew install Zukioralian/tap/omni-hollywood
```

mise:

```sh
mise use -g github:Zukioralian/omni-hollywood
```

Готовые архивы лежат на [странице релизов](https://github.com/Zukioralian/omni-hollywood/releases).

Из исходников:

```sh
git clone https://github.com/Zukioralian/omni-hollywood
cd omni-hollywood
cargo build --release
```

## Запуск

```sh
omni-hollywood -s 9 -d 8
```

- `-s` число панелей (по умолчанию 2 x число ядер, максимум 20, как в оригинале)
- `-d` задержка в секундах между перестановками (по умолчанию 10, как в оригинале)
- `--theme default|green|amber|rose|mono`
- `--seed N` воспроизводимая раскладка, удобно для скриншотов
- `--widget cmatrix,htop,map` только перечисленные виджеты
- `--og` вид оригинала вместе с багами: мёртвые и пустые панели, свои палитры у виджетов, карта jp2a, вкладки htop
- `q` выход, `r` переставить, `space` пауза
- конфиг: `~/.config/omni-hollywood/config.toml`, ключи `splits`, `delay`, `theme`

## Виджеты

Те же 20 виджетов, что в оригинале, ни больше ни меньше:
apg, atop, bat, bmon, cmatrix, code, errno, figlet, hexdump, htop, jp2a,
logs, man, map, mplayer, pv, speedometer, sshart, stat, tree.
Перемешиваются, каждый встречается максимум один раз, как в оригинале.

Данные большинства виджетов зашиты в бинарник. htop, atop и bmon читают
настоящие цифры из `/proc`, tree ходит по `/sys`, stat показывает реальные
данные файлов.

## Замеры

Терминал 140x42, 12 панелей, прогон 10 секунд (v0.8):

- первый кадр: около 7 мс, файлового ввода-вывода на старте нет
- CPU: 0.03 с user + 0.02 с sys за 10 с, примерно 0.5% одного ядра
- память: 3.1 MiB RSS
- вывод в терминал: около 181 KiB за 10 с (diff-рендер на 10 fps)
- бинарник: 546 KiB, один процесс. Оригинал запускает tmux и по программе
  на панель, при 12 панелях это 13 процессов.

## Сравнение с оригиналом

|  | hollywood (оригинал) | omni-hollywood |
|---|---|---|
| виджеты | 20 shell-обёрток | те же 20, встроены |
| зависимости | tmux/byobu + ~20 программ (htop, cmatrix, apg, ccze, figlet, jp2a, mplayer, pv, speedometer, bat, tree, errno, ssh-keygen, pygmentize...) | нет (только stty) |
| процессы | tmux + по одному на панель | 1 |
| код | 744 строки shell | 1023 строки Rust |
| вид | панели tmux без заголовков, зелёный статус-бар | тот же |
| дефолты | splits = 2 x nproc (максимум 20), delay 10 | те же |
| нет программы виджета | панель умирает | виджет всегда на месте |

## Лицензия

Apache-2.0. См. [LICENSE](LICENSE).
