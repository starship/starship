# Buf

Модуль `buf` показує поточну встановлену версію [Buf](https://buf.build). Зазвичай, модуль показується якщо поточна тека містить файл конфігурації [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml) або [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml).

### Параметри

| Параметр            | Стандартно                                      | Опис                                         |
| ------------------- | ----------------------------------------------- | -------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | Формат для модуля `buf`.                     |
| `version_format`    | `'v${raw}'`                                     | Формат версії.                               |
| `символ`            | `'🐃 '`                                         | Символ, який знаходиться перед версією Buf.  |
| `detect_extensions` | `[]`                                            | Які розширення повинні запускати цей модуль. |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | Які імена файлів мають запускати цей модуль. |
| `detect_folders`    | `[]`                                            | В яких теках цей модуль має запускатись.     |
| `style`             | `'bold blue'`                                   | Стиль модуля.                                |
| `disabled`          | `false`                                         | Disables the `buf` module.                   |

### Змінні

| Змінна    | Приклад  | Опис                                    |
| --------- | -------- | --------------------------------------- |
| `version` | `v1.0.0` | Версія `buf`                            |
| `символ`  |          | Віддзеркалює значення параметра `style` |
| `style`\* |          | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
