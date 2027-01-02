# Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load than most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### Các tuỳ chọn

| Tuỳ chọn         | Mặc định                                     | Mô tả                                                                     |
| ---------------- | -------------------------------------------- | ------------------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | The format string for the module.                                         |
| `version_format` | `'v${raw}'`                                  | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`         | `' '`                                       | A format string shown before the Pulumi stack.                            |
| `style`          | `'bold 5'`                                   | Kiểu cho module.                                                          |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories.            |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                             |

### Các biến

| Biến     | Ví dụ      | Mô tả                       |
| -------- | ---------- | --------------------------- |
| version  | `v0.12.24` | The version of `pulumi`     |
| stack    | `dev`      | The current Pulumi stack    |
| username | `alice`    | The current Pulumi username |
| symbol   |            | Giá trị ghi đè của `style`  |
| style\*  |            | Giá trị ghi đè của `style`  |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Without Pulumi version

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```
