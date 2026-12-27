# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                | 說明                                                                                   |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `符號`                | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | 這個模組的風格。                                                                             |
| `format`            | `'on [$symbol$channel]($style) '` | 此模組的格式。                                                                              |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | 用來指示分支名稱被縮減的符號。                                                                      |
| `disabled`          | `true`                            | Disables the `pijul` module.                                                         |
