# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### 配置项

| 选项                  | 默认值                                    | 描述                                                                                                                                                    |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `符号`                | `'🅢 '`                                | 在环境名之前显示的符号。                                                                                                                                          |
| `style`             | `'bold blue'`                          | 此组件的样式。                                                                                                                                               |
| `format`            | `'via [$symbol$environment]($style) '` | 组件格式化模板。                                                                                                                                              |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                          |

### 变量

| 字段          | 示例           | 描述                                   |
| ----------- | ------------ | ------------------------------------ |
| environment | `astronauts` | The current spack environment        |
| symbol      |              | Mirrors the value of option `symbol` |
| style\*     |              | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
