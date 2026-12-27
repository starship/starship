# Использование памяти

Модуль `memory_usage` отображает текущую системную память и использование подкачки.

По умолчанию использование подкачки отображается, если общая сумма подкачки системы не равна нулю.

> [!TIP] This module is disabled by default.
> Чтобы включить его, установите `disabled` на `false` в файле конфигурации.

### Опции

| Параметр    | По умолчанию                              | Описание                                                           |
| ----------- | ----------------------------------------- | ------------------------------------------------------------------ |
| `threshold` | `75`                                      | Скрывать использование памяти, если она не превышает этот процент. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | Формат модуля.                                                     |
| `symbol`    | `'🐏 '`                                   | Символ, используемый перед отображением использования памяти.      |
| `style`     | `'bold dimmed white'`                     | Стиль модуля.                                                      |
| `disabled`  | `true`                                    | Отключает модуль `memory_usage`.                                   |

### Переменные

| Переменная   | Пример        | Описание                                                           |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol       | `🐏`          | Отражает значение параметра `symbol`                               |
| style\*      |               | Отражает значение параметра `style`                                |

\*: This variable can only be used as a part of a style string \*\*: The SWAP file information is only displayed if detected on the current system

### Пример

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
