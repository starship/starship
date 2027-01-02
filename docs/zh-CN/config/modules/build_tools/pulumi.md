# Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load than most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### 配置项

| 选项               | 默认值                                          | 描述                                                             |
| ---------------- | -------------------------------------------- | -------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | The format string for the module.                              |
| `version_format` | `'v${raw}'`                                  | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`     |
| `符号`             | `' '`                                       | A format string shown before the Pulumi stack.                 |
| `style`          | `'bold 5'`                                   | 此组件的样式。                                                        |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories. |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                  |

### 变量

| 字段      | 示例         | 描述                                   |
| ------- | ---------- | ------------------------------------ |
| version | `v0.12.24` | The version of `pulumi`              |
| stack   | `dev`      | The current Pulumi stack             |
| 用户名     | `alice`    | The current Pulumi username          |
| symbol  |            | Mirrors the value of option `symbol` |
| style\* |            | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Without Pulumi version

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```
