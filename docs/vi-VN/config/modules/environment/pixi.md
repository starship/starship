# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Các tuỳ chọn

| Tuỳ chọn                   | Mặc định                                                | Mô tả                                                                             |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | Định dạng cho module.                                                             |
| `version_format`           | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch`.        |
| `symbol`                   | `'🧚 '`                                                 | Kí hiệu sử dụng trước tên biến môi trường.                                        |
| `style`                    | `'yellow bold'`                                         | Kiểu cho module.                                                                  |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                               |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Những tên tệp nào sẽ kích hoạt mô-đun này.                                        |
| `detect_folders`           | `[]`                                                    | Những thư mục nào sẽ kích hoạt mô-đun này.                                        |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Các biến

| Biến         | Ví dụ        | Mô tả                            |
| ------------ | ------------ | -------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`            |
| environment  | `py311`      | The current pixi environment     |
| project_name | `my-project` | Giá trị ghi đè tuỳ chọn `symbol` |
| symbol       |              | Giá trị ghi đè của `style`       |
| style        |              | Giá trị ghi đè của `style`       |

### Ví dụ

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
