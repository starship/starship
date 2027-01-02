# Variabel Environment

The `env_var` module displays the current value of a selected environment variable.
A variable is selected by the `variable` configuration option, or for a named module such as
`[env_var.USER]` by the module name when `variable` is not set. The module will be shown only if
any of the following conditions are met:

- The selected environment variable is defined
- The selected environment variable is not defined, but the `default` configuration option is

> [!WARNING]
> The legacy single-instance `[env_var]` configuration is no longer supported.
> Define each environment variable as a named instance, such as `[env_var.SHELL]`.

> [!TIP]
> The order in which env_var modules are shown can be individually set by including
> `${env_var.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `env_var` module will simply show all env_var modules in the order they were defined.

> [!TIP]
> Multiple environmental variables can be displayed by using a `.`. (see example)
> If the `variable` configuration option is not set, the module will display value of variable under the name of text after the `.` character.
>
> Contoh: konfigurasi berikut akan menampilkan nilai dari variabel USER environment
>
> ```toml
>
> # ~/.config/starship.toml
>
> [env_var.USER] default = 'unknown user' ```
> ```

### Opsi

| Opsi               | Bawaan                                | Deskripsi                                                                                   |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `symbol`           | `""`                                  | Simbol yang digunakan sebelum menampilkan nilai dari variabel.                              |
| `variabel`         |                                       | Variabel environment yang akan ditampilkan.                                                 |
| `bawaan`           |                                       | Nilai bawaan yang akan ditampilkan ketika variabel yang terpilih tidak didefinisikan.       |
| `format`           | `"with [$symbol$env_value]($style) "` | Format dari modul.                                                                          |
| `deskripsi`        | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Menonaktifkan modul `env_var`.                                                              |
| `style`            | `"black bold dimmed"`                 | Gaya penataan untuk modul.                                                                  |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### Variabel

| Variabel  | Contoh                                            | Deskripsi                              |
| --------- | ------------------------------------------------- | -------------------------------------- |
| env_value | `Windows NT` (jika _variable_ akan menjadi `$OS`) | Nilai environment dari opsi `variable` |
| symbol    |                                                   | Menyalin nilai dari opsi `style`       |
| style\*   |                                                   | Menyalin nilai dari opsi `style`       |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
```

Menampilkan multi-variabel environment:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```
