# Docker Context

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, and does not start with `unix://`.
The `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or `DOCKER_CONTEXT` environment variables
override the context in use. By default, `only_with_files` is `true`, so the module
is also only shown when the current directory contains a matching file.

### オプション

| オプション               | デフォルト                                                                                        | 説明                                                                                |
| ------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | module のフォーマットです。                                                                 |
| `記号`                | `'🐳 '`                                                                                      | Dockerコンテキストを表示する前に使用される記号です。                                                     |
| `only_with_files`   | `true`                                                                                       | ファイルに一致する場合にのみ表示                                                                  |
| `detect_extensions` | `[]`                                                                                         | Which extensions should trigger this module (needs `only_with_files` to be true). |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Which filenames should trigger this module (needs `only_with_files` to be true).  |
| `detect_folders`    | `[]`                                                                                         | Which folders should trigger this module (needs `only_with_files` to be true).    |
| `style`             | `'blue bold'`                                                                                | モジュールのスタイルです。                                                                     |
| `disabled`          | `false`                                                                                      | Disables the `docker_context` module.                                             |

### 変数

| 変数      | 設定例            | 説明                      |
| ------- | -------------- | ----------------------- |
| context | `test_context` | 現在の Docker コンテキスト       |
| symbol  |                | オプション `symbol` の値をミラーする |
| style\* |                | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
