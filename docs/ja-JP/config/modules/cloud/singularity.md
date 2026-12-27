# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### オプション

| オプション      | デフォルト                          | 説明                                               |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | module のフォーマットです。                                |
| `記号`       | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | モジュールのスタイルです。                                    |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### 変数

| 変数      | 設定例          | 説明                            |
| ------- | ------------ | ----------------------------- |
| env     | `centos.img` | The current Singularity image |
| symbol  |              | オプション `symbol` の値をミラーする       |
| style\* |              | オプション `style` の値をミラーする        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
