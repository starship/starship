# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Opsi

| Opsi                | Bawaan                                 | Deskripsi                                                                                                                                             |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `symbol`            | `'🅢 '`                                | Simbol yang digunakan sebelum nama environment.                                                                                                       |
| `style`             | `'bold blue'`                          | Gaya penataan untuk modul.                                                                                                                            |
| `format`            | `'via [$symbol$environment]($style) '` | Format dari modul.                                                                                                                                    |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                          |

### Variabel

| Variabel    | Contoh       | Deskripsi                        |
| ----------- | ------------ | -------------------------------- |
| environment | `astronauts` | The current spack environment    |
| symbol      |              | Menyalin nilai dari opsi `style` |
| style\*     |              | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
