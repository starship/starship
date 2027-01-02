# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP] This module is disabled by default.
> Чтобы включить его, установите `disabled` на `false` в файле конфигурации.

### Опции

| Параметр            | По умолчанию                      | Описание                                                                             |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `symbol`            | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | Стиль модуля.                                                                        |
| `format`            | `'on [$symbol$channel]($style) '` | Формат модуля.                                                                       |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | Символ, используемый для обозначения усечения названия ветки.                        |
| `disabled`          | `true`                            | Disables the `pijul_channel` module.                                                 |
