# CPP

The `cpp` module shows some information about your `C++` compiler. When enabled,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                                                               | 說明                                                                        |
| ------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                                                      | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'C++ '`                                                                         | The symbol used before displaying the compiler details                    |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                                                             | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                             | 應觸發此模組的資料夾名稱。                                                             |
| `commands`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | 辨識編譯器的方法 (指令)。                                                            |
| `style`             | `'bold 149'`                                                                     | 這個模組的風格。                                                                  |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                                |

### 變數

| 變數      | 範例      | 說明                 |
| ------- | ------- | ------------------ |
| name    | clang++ | 編譯器的名稱             |
| version | 13.0.0  | 編譯器的版本             |
| symbol  |         | 對應 `symbol` 選項的設定值 |
| style   |         | 對應 `style` 選項的設定值  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 範例

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```
