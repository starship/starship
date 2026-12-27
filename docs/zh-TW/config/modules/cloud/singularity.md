# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### 選項

| 選項         | 預設                             | 說明                                               |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | 此模組的格式。                                          |
| `符號`       | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | 這個模組的風格。                                         |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### 變數

| 變數      | 範例           | 說明                            |
| ------- | ------------ | ----------------------------- |
| env     | `centos.img` | The current Singularity image |
| symbol  |              | 對應 `symbol` 選項的設定值            |
| style\* |              | 對應 `style` 選項的設定值             |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
