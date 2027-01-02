# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                     | 說明                                                      |
| ------------------- | -------------------------------------- | ------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | 此模組的格式。                                                 |
| `符號`                | `'direnv '`                            | The symbol used before displaying the direnv context.   |
| `style`             | `'bold bright-yellow'`                 | 這個模組的風格。                                                |
| `disabled`          | `true`                                 | Disables the `direnv` module.                           |
| `detect_extensions` | `[]`                                   | 應觸發此模組的副檔名。                                             |
| `detect_files`      | `['.envrc']`                           | 應觸發此模組的檔案名稱。                                            |
| `detect_folders`    | `[]`                                   | 應觸發此模組的資料夾名稱。                                           |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Which environment variables should trigger this module. |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.       |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not allowed.   |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.        |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.        |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.    |

### 變數

| 變數      | 範例                  | 說明                                      |
| ------- | ------------------- | --------------------------------------- |
| loaded  | `loaded`            | Whether the current rc file is loaded.  |
| allowed | `denied`            | Whether the current rc file is allowed. |
| rc_path | `/home/test/.envrc` | The current rc file path.               |
| symbol  |                     | Mirrors the value of option `symbol`.   |
| style\* | `red bold`          | Mirrors the value of option `style`.    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
