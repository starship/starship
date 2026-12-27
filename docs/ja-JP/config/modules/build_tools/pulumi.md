# Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load then most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### オプション

| オプション            | デフォルト                                        | 説明                                                                  |
| ---------------- | -------------------------------------------- | ------------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | モジュールのフォーマット文字列。                                                    |
| `version_format` | `'v${raw}'`                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`             | `' '`                                       | A format string shown before the Pulumi stack.                      |
| `style`          | `'bold 5'`                                   | モジュールのスタイルです。                                                       |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories.      |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                       |

### 変数

| 変数       | 設定例        | 説明                          |
| -------- | ---------- | --------------------------- |
| version  | `v0.12.24` | The version of `pulumi`     |
| stack    | `dev`      | The current Pulumi stack    |
| username | `alice`    | The current Pulumi username |
| symbol   |            | オプション `symbol` の値をミラーする     |
| style\*  |            | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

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
