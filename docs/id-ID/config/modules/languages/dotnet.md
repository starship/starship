# Dotnet

The `dotnet` module shows the relevant version of the [.NET Core SDK](https://dotnet.microsoft.com/) for the current directory. Apabila SDK telah disematkan pada direktori terkni, maka veri yang telah disematkan tersebutlah yang ditampilkan. Jika tidak, maka modul akan menampilkan versi SDK terkini.

Secara bawaan, modul ini hanya akan ditampilkan ke prompt kamu ketika teradapat satu atau lebih file berikut di dalam direktorimu saat ini:

- `global.json`
- `project.json`
- `Directory.Build.props`
- `Directory.Build.targets`
- `Packages.props`
- `*.csproj`
- `*.fsproj`
- `*.xproj`

Kamu juga perlu memasang .NET Core SDK untuk menggunakannya dengan baik.

Secara internal, modul ini menggunakan mekenasimenya sendiri untuk melakukan pendeteksian versi. Typically it is twice as fast
as running `dotnet --version`, but it may show an incorrect version if your .NET project has an
unusual directory layout. If accuracy is more important than speed, you can disable the mechanism by
setting `heuristic = false` in the module options.

The module will also show the Target Framework Moniker (<https://docs.microsoft.com/en-us/dotnet/standard/frameworks#supported-target-frameworks>) when there is a `.csproj` file in the current directory.

### Opsi

| Opsi                | Bawaan                                                                                                  | Deskripsi                                                                |
| ------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )(🎯 $tfm )]($style)'`                                                          | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                                                                             | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'.NET '`                                                                                               | Simbol yang digunakan sebelum menampilkan versi dotnet terkini.          |
| `heuristic`         | `true`                                                                                                  | Menggunakan versi yang lebih cepat untuk membuat starship tetap trendi.  |
| `detect_extensions` | `['csproj', 'fsproj', 'xproj']`                                                                         | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['global.json', 'project.json', 'Directory.Build.props', 'Directory.Build.targets', 'Packages.props']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                                                                                    | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold blue'`                                                                                           | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                                                                                 | Menonaktifkan modul `dotnet`.                                            |

### Variabel

| Variabel | Contoh           | Deskripsi                                              |
| -------- | ---------------- | ------------------------------------------------------ |
| version  | `v3.1.201`       | Versi dari sdk `dotnet`                                |
| tfm      | `netstandard2.0` | Target Framework Moniket yang tengah ditarget starship |
| symbol   |                  | Menyalin nilai dari opsi `style`                       |
| style\*  |                  | Menyalin nilai dari opsi `style`                       |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[dotnet]
symbol = '🥅 '
style = 'green'
heuristic = false
```
