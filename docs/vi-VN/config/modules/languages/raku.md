# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                         | Mô tả                                                                     |
| ------------------- | ------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | The format string for the module.                                         |
| `version_format`    | `'${raw}'`                                       | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🦋 '`                                          | The symbol used before displaying the version of Raku                     |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['META6.json']`                                 | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                             | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'bold 149'`                                     | Kiểu cho module.                                                          |
| `disabled`          | `false`                                          | Disables the `raku` module.                                               |

### Các biến

| Biến       | Ví dụ  | Mô tả                                |
| ---------- | ------ | ------------------------------------ |
| version    | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol     |        | Giá trị ghi đè của `style`           |
| style\*    |        | Giá trị ghi đè của `style`           |

### Ví dụ

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
