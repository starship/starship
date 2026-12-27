# Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP] This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### 配置项

| 选项                  | 默认值                                    | 描述                                                                                                                                                                                                                 |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to, if the environment was created via `conda create -p [path]`. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `符号`                | `'🅒 '`                                | 在环境名之前显示的符号。                                                                                                                                                                                                       |
| `style`             | `'bold green'`                         | 此组件的样式。                                                                                                                                                                                                            |
| `format`            | `'via [$symbol$environment]($style) '` | 组件格式化模板。                                                                                                                                                                                                           |
| `ignore_base`       | `true`                                 | 激活时忽略 `base` 环境。                                                                                                                                                                                                   |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | Which environment variable(s) should trigger this module. If it's a pixi environment, this module is not being triggered by default.                                                                               |
| `disabled`          | `false`                                | 禁用 `conda` 组件。                                                                                                                                                                                                     |

### 变量

| 字段          | 示例           | 描述                                   |
| ----------- | ------------ | ------------------------------------ |
| environment | `astronauts` | 当前 conda 环境                          |
| symbol      |              | Mirrors the value of option `symbol` |
| style\*     |              | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
