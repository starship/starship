# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### オプション

| オプション               | デフォルト                                                                                | 説明                                                                  |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                                                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🦕 '`                                                                              | Deno のシンボルを表すフォーマット文字列                                              |
| `detect_extensions` | `[]`                                                                                 | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'green bold'`                                                                       | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                         |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.8.3` | The version of `deno`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
