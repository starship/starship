# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                                                             | Mô tả                                                                     |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                                                                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🦕 '`                                                                              | A format string representing the symbol of Deno                           |
| `detect_extensions` | `[]`                                                                                 | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                                                                 | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'green bold'`                                                                       | Kiểu cho module.                                                          |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                               |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v1.8.3` | The version of `deno`      |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

### Ví dụ

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
