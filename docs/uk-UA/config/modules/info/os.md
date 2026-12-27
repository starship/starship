# OS

Модуль `os` показує поточну операційну систему.
Інформація про ОС визначається за допомогою бібліотеки [os_info](https://lib.rs/crates/os_info).

> [!WARNING] Попередження
> Crate [os_info](https://lib.rs/crates/os_info), що використовується цим модулем, може бути не точним в деяких системах.

> [!TIP] Порада
> Типово цей модуль вимкнено.
> Щоб його увімкнути, встановіть значення параметра `disabled` в `false` у вашому файлі налаштувань.

### Параметри

| Параметр   | Стандартно            | Опис                                             |
| ---------- | --------------------- | ------------------------------------------------ |
| `format`   | `'[$symbol]($style)'` | Формат модуля.                                   |
| `style`    | `'bold white'`        | Стиль модуля.                                    |
| `disabled` | `true`                | Вимикає модуль `os`.                             |
| `symbols`  |                       | Таблиця символів для кожної операційної системи. |

`symbols` дозволяє визначити довільні символи для кожного типу операційної системи.
Типи операційних систем не визначені вашою конфігурацією, використовують стандартну таблицю символів, дивись нижче.
На цю мить усі операційні системи, що підтримуються модулем, перераховані нижче.
Якщо ви хочете, щоб була додана певна операційна система, створіть [запит на додавання функції](https://github.com/starship/starship/issues/new/choose).

```toml
# Це таблиця стандартних символів.
[os.symbols]
AIX = "➿ "
Alpaquita = "🔔 "
AlmaLinux = "💠 "
Alpine = "🏔️ "
ALTLinux = "Ⓐ "
Amazon = "🙂 "
Android = "🤖 "
AOSC = "🐱 "
Arch = "🎗️ "
Artix = "🎗️ "
Bazzite = "🎮 "
Bluefin = "🐟 "
CachyOS = "🎗️ "
CentOS = "💠 "
Debian = "🌀 "
DragonFly = "🐉 "
Elementary = "🍏 "
Emscripten = "🔗 "
EndeavourOS = "🚀 "
Fedora = "🎩 "
FreeBSD = "😈 "
Garuda = "🦅 "
Gentoo = "🗜️ "
HardenedBSD = "🛡️ "
Hurd = "🐂 "
Illumos = "🐦 "
Ios = "📱 "
InstantOS = "⏲️ "
Kali = "🐉 "
KDENeon = "⚛️ "
Linux = "🐧 "
Mabox = "📦 "
Macos = "🍎 "
Manjaro = "🥭 "
Mariner = "🌊 "
MidnightBSD = "🌘 "
Mint = "🌿 "
NetBSD = "🚩 "
NixOS = "❄️ "
Nobara = "🎩 "
OpenBSD = "🐡 "
OpenCloudOS = "☁️ "
openEuler = "🦉 "
openSUSE = "🦎 "
OracleLinux = "🦴 "
PikaOS = "🐤 "
Pop = "🍭 "
Raspbian = "🍓 "
Redhat = "🎩 "
RedHatEnterprise = "🎩 "
RockyLinux = "💠 "
Redox = "🧪 "
Solus = "⛵ "
SUSE = "🦎 "
Ubuntu = "🎯 "
Ultramarine = "🔷 "
Unknown = "❓ "
Uos = "🐲 "
Void = " "
Windows = "🪟 "
Zorin = "🔹 "
```

### Змінні

| Змінна   | Приклад      | Опис                                                                  |
| -------- | ------------ | --------------------------------------------------------------------- |
| symbol   | `🎗️`        | Поточний символ операційної системи з розширеного параметра `symbols` |
| name     | `Arch Linux` | Назва поточної операційної системи                                    |
| type     | `Arch`       | Тип поточної операційної системи                                      |
| codename |              | Поточна кодова назва операційної системи, за наявності                |
| edition  |              | Поточна редакція операційної системи, за наявності                    |
| version  |              | Поточна версія операційної системи, за наявності                      |
| style\*  |              | Віддзеркалює значення параметра `style`                               |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[os]
format = "on [($name )]($style)"
style = "bold blue"
disabled = false

[os.symbols]
Windows = " "
Arch = "Arch is the best! "
```
