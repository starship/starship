# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- Thư mục hiện tại chứa một tập tin `package.json`
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                                                                                                            | Mô tả                                                                                                 |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | Định dạng cho module.                                                                                 |
| `version_format`    | `'v${raw}'`                                                                                                                         | The version format. Available vars are `raw`, `major`, `minor`, & `patch`                             |
| `symbol`            | `' '`                                                                                                                              | A format string representing the symbol of Node.js.                                                   |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                                                   |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                                            |
| `detect_folders`    | `['node_modules']`                                                                                                                  | Những thư mục nào sẽ kích hoạt mô-đun này.                                                            |
| `style`             | `'bold green'`                                                                                                                      | Kiểu cho module.                                                                                      |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                         |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### Các biến

| Biến            | Ví dụ      | Mô tả                                                                                                                                                     |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | Giá trị ghi đè của `style`                                                                                                                                |
| style\*         |            | Mirrors the value of option `style`, or `not_capable_style` if `engines.node` rejects the installed version                                               |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
