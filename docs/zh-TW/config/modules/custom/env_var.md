# 環境變數

The `env_var` module displays the current value of a selected environment variables.
這個模組只在下列條件其中之一達到時顯示：

- The `variable` configuration option matches an existing environment variable
- The `variable` configuration option is not defined, but the `default` configuration option is

> [!TIP]
> The order in which env_var modules are shown can be individually set by including
> `${env_var.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `env_var` module will simply show all env_var modules in the order they were defined.

> [!TIP]
> Multiple environmental variables can be displayed by using a `.`. (see example)
> If the `variable` configuration option is not set, the module will display value of variable under the name of text after the `.` character.
>
> Example: following configuration will display value of USER environment variable
>
> ```toml
> # ~/.config/starship.toml
>
> [env_var.USER]
> default = 'unknown user'
> ```

### 選項

| 選項                 | 預設                                    | 說明                                                                                          |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `符號`               | `""`                                  | 顯示在變數數值之前的符號。                                                                               |
| `變數`               |                                       | 要顯示的環境變數。                                                                                   |
| `預設`               |                                       | 在選擇的變數值沒有定義時，顯示的預設值。                                                                        |
| `format`           | `"with [$symbol$env_value]($style) "` | 此模組的格式。                                                                                     |
| `說明`               | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Disables the `env_var` module.                                                              |
| `style`            | `"black bold dimmed"`                 | 這個模組的風格。                                                                                    |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### 變數

| 變數        | 範例                                          | 說明                                         |
| --------- | ------------------------------------------- | ------------------------------------------ |
| env_value | `Windows NT` (if _variable_ would be `$OS`) | The environment value of option `variable` |
| symbol    |                                             | 對應 `symbol` 選項的設定值                         |
| style\*   |                                             | 對應 `style` 選項的設定值                          |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[env_var]
variable = 'SHELL'
default = 'unknown shell'
```

Displaying multiple environmental variables:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```
