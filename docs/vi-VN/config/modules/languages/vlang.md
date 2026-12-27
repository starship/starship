# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                     | Mô tả                                                                     |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                                  | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'V '`                                       | A format string representing the symbol of V                              |
| `detect_extensions` | `['v']`                                      | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                         | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'blue bold'`                                | Kiểu cho module.                                                          |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                              |

### Các biến

| Biến    | Ví dụ  | Mô tả                      |
| ------- | ------ | -------------------------- |
| version | `v0.2` | The version of `v`         |
| symbol  |        | Giá trị ghi đè của `style` |
| style\* |        | Giá trị ghi đè của `style` |

### Ví dụ

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
