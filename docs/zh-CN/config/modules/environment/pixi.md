# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### 配置项

| 选项                         | 默认值                                                     | 描述                                                                                |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | 组件格式化模板。                                                                          |
| `version_format`           | `'v${raw}'`                                             | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`.                       |
| `符号`                       | `'🧚 '`                                                 | 在环境名之前显示的符号。                                                                      |
| `style`                    | `'yellow bold'`                                         | 此组件的样式。                                                                           |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | 触发此组件的扩展名                                                                         |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | 触发此组件的文件名                                                                         |
| `detect_folders`           | `[]`                                                    | 触发此组件的文件夹                                                                         |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### 变量

| 字段           | 示例           | 描述                                   |
| ------------ | ------------ | ------------------------------------ |
| version      | `v0.33.0`    | The version of `pixi`                |
| environment  | `py311`      | The current pixi environment         |
| project_name | `my-project` | The current pixi project name        |
| symbol       |              | Mirrors the value of option `symbol` |
| style        |              | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
