# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                             | 説明                                                                                   |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `記号`                | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | モジュールのスタイルです。                                                                        |
| `format`            | `'on [$symbol$channel]($style) '` | module のフォーマットです。                                                                    |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | ブランチ名が切り捨てられていることを示すための記号です。                                                         |
| `disabled`          | `true`                            | Disables the `pijul_channel` module.                                                 |
