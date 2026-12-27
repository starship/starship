# Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP]
> This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### Opsi

| Opsi                | Bawaan                                 | Deskripsi                                                                                                                                                                                                          |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to, if the environment was created via `conda create -p [path]`. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `symbol`            | `'🅒 '`                                | Simbol yang digunakan sebelum nama environment.                                                                                                                                                                    |
| `style`             | `'bold green'`                         | Gaya penataan untuk modul.                                                                                                                                                                                         |
| `format`            | `'via [$symbol$environment]($style) '` | Format dari modul.                                                                                                                                                                                                 |
| `ignore_base`       | `true`                                 | Mengabaikan `base` environment saat aktif.                                                                                                                                                                         |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | Which environment variable(s) should trigger this module. If it's a pixi environment, this module is not being triggered by default.                                                                               |
| `disabled`          | `false`                                | Menonaktifkan modul `conda`.                                                                                                                                                                                       |

### Variabel

| Variabel    | Contoh       | Deskripsi                        |
| ----------- | ------------ | -------------------------------- |
| environment | `astronauts` | Environment conda saat ini       |
| symbol      |              | Menyalin nilai dari opsi `style` |
| style\*     |              | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
