# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
El módulo se mostrará dentro de un entorno nix-shell.

### Opciones

| Opción        | Predeterminado                               | Descripción                                                                      |
| ------------- | -------------------------------------------- | -------------------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | El formato del módulo.                                                           |
| `simbol`      | `'❄️  '`                                     | Una cadena de formato que representa el símbolo de nix-shell.                    |
| `style`       | `'bold blue'`                                | El estilo del módulo.                                                            |
| `impure_msg`  | `'impure'`                                   | Una cadena de formato que se muestra cuando el intérprete de comandos es impuro. |
| `pure_msg`    | `'pure'`                                     | Una cadena de formato que se muestra cuando el intérprete de comandos es puro.   |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure.            |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                                 |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.                |

### Variables

| Variable | Ejemplo | Descripción                                                                   |
| -------- | ------- | ----------------------------------------------------------------------------- |
| state    | `pure`  | El estado de nix-shell                                                        |
| name     | `lorri` | El nombre de nix-shell                                                        |
| level    | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol   |         | Refleja el valor de la opción `symbol`                                        |
| style\*  |         | Refleja el valor de la opción `style`                                         |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
