# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### 選項

| 選項                  | 預設                                                                                                       | 說明                                                                        |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                                                                              | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🐪 '`                                                                                                  | 顯示在 Perl 版本之前的符號                                                          |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                                                     | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold 149'`                                                                                             | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                               |

### 變數

| 變數      | 範例        | 說明                    |
| ------- | --------- | --------------------- |
| version | `v5.26.1` | The version of `perl` |
| symbol  |           | 對應 `symbol` 選項的設定值    |
| style\* |           | 對應 `style` 選項的設定值     |

### 範例

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
