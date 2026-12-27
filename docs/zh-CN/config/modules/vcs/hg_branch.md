# Mercurial Branch

The `hg_branch` module shows the active branch and topic of the repo in your current directory.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                  | 默认值                                       | 描述                                                    |
| ------------------- | ----------------------------------------- | ----------------------------------------------------- |
| `符号`                | `' '`                                    | 该字段的内容显示于当前仓库的 hg 书签或活动分支名之前。                         |
| `style`             | `'bold purple'`                           | 此组件的样式。                                               |
| `format`            | `'on [$symbol$branch(:$topic)]($style) '` | 组件格式化模板。                                              |
| `truncation_length` | `2^63 - 1`                                | Truncates the hg branch / topic name to `N` graphemes |
| `truncation_symbol` | `'…'`                                     | 此字段的内容用来表示分支名称被截断。                                    |
| `disabled`          | `true`                                    | 禁用 `hg_branch` 组件。                                    |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| branch  | `master`  | The active mercurial branch          |
| topic   | `feature` | The active mercurial topic           |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[hg_branch]
format = 'on [🌱 $branch](bold purple)'
truncation_length = 4
truncation_symbol = ''
```
