# Dotnet

The `dotnet` module shows the relevant version of the [.NET Core SDK](https://dotnet.microsoft.com/) for the current directory. 如果這個資料夾已經選定一個 SDK，則顯示這個 SDK 的版本。如果沒有的話，則顯示最新安裝的 SDK 版本。

By default this module will only be shown in your prompt when one or more of
the following files are present in the current directory:

- `global.json`
- `project.json`
- `Directory.Build.props`
- `Directory.Build.targets`
- `Packages.props`
- `*.csproj`
- `*.fsproj`
- `*.xproj`

You'll also need the .NET Core SDK installed in order to use it correctly.

這個模組內部是使用它自己的機制來偵測版本。 Typically it is twice as fast
as running `dotnet --version`, but it may show an incorrect version if your .NET project has an
unusual directory layout. If accuracy is more important than speed, you can disable the mechanism by
setting `heuristic = false` in the module options.

The module will also show the Target Framework Moniker
(<https://docs.microsoft.com/en-us/dotnet/standard/frameworks#supported-target-frameworks>)
when there is a `.csproj` file in the current directory.

### 選項

| 選項                  | 預設                                                                                                      | 說明                                                                        |
| ------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )(🎯 $tfm )]($style)'`                                                          | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                                                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'.NET '`                                                                                               | 在顯示 dotnet 版本之前用的符號。                                                      |
| `heuristic`         | `true`                                                                                                  | 使用更快速的版本偵測法來保持 starship 的速度。                                              |
| `detect_extensions` | `['csproj', 'fsproj', 'xproj']`                                                                         | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['global.json', 'project.json', 'Directory.Build.props', 'Directory.Build.targets', 'Packages.props']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                                                    | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold blue'`                                                                                           | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                                                                                 | Disables the `dotnet` module.                                             |

### 變數

| 變數      | 範例               | 說明                                                                 |
| ------- | ---------------- | ------------------------------------------------------------------ |
| version | `v3.1.201`       | The version of `dotnet` sdk                                        |
| tfm     | `netstandard2.0` | The Target Framework Moniker that the current project is targeting |
| symbol  |                  | 對應 `symbol` 選項的設定值                                                 |
| style\* |                  | 對應 `style` 選項的設定值                                                  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[dotnet]
symbol = '🥅 '
style = 'green'
heuristic = false
```
