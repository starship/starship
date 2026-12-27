# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### オプション

| オプション               | デフォルト                                                                                                                               | 説明                                                                                                    |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | module のフォーマットです。                                                                                     |
| `version_format`    | `'v${raw}'`                                                                                                                         | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch`                                   |
| `記号`                | `' '`                                                                                                                              | A format string representing the symbol of Node.js.                                                   |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | どの拡張子がこのモジュールをアクティブにするか                                                                               |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | どのファイル名がこのモジュールをアクティブにするか                                                                             |
| `detect_folders`    | `['node_modules']`                                                                                                                  | どのフォルダーがこのモジュールをアクティブにするか                                                                             |
| `style`             | `'bold green'`                                                                                                                      | モジュールのスタイルです。                                                                                         |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                         |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### 変数

| 変数              | 設定例        | 説明                                                                                                                                                        |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | オプション `symbol` の値をミラーする                                                                                                                                   |
| style\*         |            | オプション `style` の値をミラーする                                                                                                                                    |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
