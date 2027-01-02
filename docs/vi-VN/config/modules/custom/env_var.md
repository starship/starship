# Biến môi trường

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
> Example: following configuration will display value of USER environment variable
>
> ```toml
>
> # ~/.config/starship.toml
>
> [env_var.USER] default = 'unknown user' ```
> ```

### Các tuỳ chọn

| Tuỳ chọn           | Mặc định                              | Mô tả                                                                                       |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `symbol`           | `""`                                  | Biểu tượng sử dụng để hiển thị trước giá trị của biến.                                      |
| `biến`             |                                       | Biến môi trường được hiển thị.                                                              |
| `ví dụ`            |                                       | Giá trị mặc định được hiển thị khi biến được chọn không được định nghĩa.                    |
| `format`           | `"with [$symbol$env_value]($style) "` | Định dạng cho module.                                                                       |
| `mô tả`            | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Vô hiệu `env_var`.                                                                          |
| `style`            | `"black bold dimmed"`                 | Kiểu cho module.                                                                            |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### Các biến

| Biến      | Ví dụ                                     | Mô tả                                           |
| --------- | ----------------------------------------- | ----------------------------------------------- |
| env_value | `Windows NT` (nếu _variable_ sẽ là `$OS`) | Giá trị biến môi trường của tùy chọn `variable` |
| symbol    |                                           | Giá trị ghi đè của `style`                      |
| style\*   |                                           | Giá trị ghi đè của `style`                      |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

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
