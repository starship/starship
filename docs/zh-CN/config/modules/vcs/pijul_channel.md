# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                  | 默认值                               | 描述                                                                                   |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `符号`                | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | 此组件的样式。                                                                              |
| `format`            | `'on [$symbol$channel]($style) '` | 组件格式化模板。                                                                             |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | 此字段的内容用来表示分支名称被截断。                                                                   |
| `disabled`          | `true`                            | Disables the `pijul` module.                                                         |
