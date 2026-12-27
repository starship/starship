# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### 選項

| 選項                  | 預設                                     | 說明                                                                                                                                                    |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `符號`                | `'🅢 '`                                | 環境名稱前使用的符號。                                                                                                                                           |
| `style`             | `'bold blue'`                          | 這個模組的風格。                                                                                                                                              |
| `format`            | `'via [$symbol$environment]($style) '` | 此模組的格式。                                                                                                                                               |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                          |

### 變數

| 變數          | 範例           | 說明                 |
| ----------- | ------------ | ------------------ |
| environment | `astronauts` | 目前的 spack 環境       |
| symbol      |              | 對應 `symbol` 選項的設定值 |
| style\*     |              | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
