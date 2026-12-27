# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
這個模組將在下列其中一個條件滿足時顯示：

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'💎 '`                              | A format string representing the symbol of Ruby.                          |
| `detect_extensions` | `['rb']`                             | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.                   |
| `style`             | `'bold red'`                         | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `ruby` module.                                               |

### 變數

| 變數      | 範例       | 說明                                          |
| ------- | -------- | ------------------------------------------- |
| version | `v2.5.1` | The version of `ruby`                       |
| symbol  |          | 對應 `symbol` 選項的設定值                          |
| style\* |          | 對應 `style` 選項的設定值                           |
| gemset  | `test`   | Optional, gets the current RVM gemset name. |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
