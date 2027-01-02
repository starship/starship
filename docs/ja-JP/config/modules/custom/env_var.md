# 環境変数

The `env_var` module displays the current value of a selected environment variable.
A variable is selected by the `variable` configuration option, or for a named module such as
`[env_var.USER]` by the module name when `variable` is not set. The module will be shown only if
any of the following conditions are met:

- The selected environment variable is defined
- The selected environment variable is not defined, but the `default` configuration option is

> [!WARNING]
> The legacy single-instance `[env_var]` configuration is no longer supported.
> Define each environment variable as a named instance, such as `[env_var.SHELL]`.

> [!TIP]
> The order in which env_var modules are shown can be individually set by including
> `${env_var.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `env_var` module will simply show all env_var modules in the order they were defined.

> [!TIP]
> Multiple environmental variables can be displayed by using a `.`. (see example)
> If the `variable` configuration option is not set, the module will display value of variable under the name of text after the `.` character.
>
> 例: 次の設定ではUSER環境変数を表示します。
>
> ```toml
> # ~/.config/starship.toml
>
> [env_var.USER]
> default = 'unknown user'
> ```

### オプション

| オプション              | デフォルト                                 | 説明                                                                                          |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `記号`               | `""`                                  | 環境変数を表示する前に使用される記号です。                                                                       |
| `変数`               |                                       | 表示される環境変数です。                                                                                |
| `デフォルト`            |                                       | 上のvariableが定義されていない場合に表示されるデフォルトの値です。                                                       |
| `format`           | `"with [$symbol$env_value]($style) "` | module のフォーマットです。                                                                           |
| `説明`               | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Disables the `env_var` module.                                                              |
| `style`            | `"black bold dimmed"`                 | モジュールのスタイルです。                                                                               |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### 変数

| 変数        | 設定例                                         | 説明                                         |
| --------- | ------------------------------------------- | ------------------------------------------ |
| env_value | `Windows NT` (if _variable_ would be `$OS`) | The environment value of option `variable` |
| symbol    |                                             | オプション `symbol` の値をミラーする                    |
| style\*   |                                             | オプション `style` の値をミラーする                     |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[env_var.SHELL]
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
