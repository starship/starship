# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### Opsi

| Opsi       | Bawaan                         | Deskripsi                                        |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | Format dari modul.                               |
| `symbol`   | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | Gaya penataan untuk modul.                       |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### Variabel

| Variabel | Contoh       | Deskripsi                        |
| -------- | ------------ | -------------------------------- |
| env      | `centos.img` | The current Singularity image    |
| symbol   |              | Menyalin nilai dari opsi `style` |
| style\*  |              | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
