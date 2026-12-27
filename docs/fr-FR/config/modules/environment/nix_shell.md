# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
Ce module s’affichera quand vous serez à l’intérieur d’un environnement nix-shell.

### Options

| Option        | Défaut                                       | Description                                                           |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | Format du module.                                                     |
| `symbole`     | `'❄️  '`                                     | Une chaîne de format représentant le symbole de nix-shell.            |
| `style`       | `'bold blue'`                                | Le style pour le module.                                              |
| `impure_msg`  | `'impure'`                                   | Une chaîne de format affichée lorsque le shell est impur.             |
| `pure_msg`    | `'pure'`                                     | Une chaîne de format affichée lorsque le shell est pur.               |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### Variables

| Variable | Exemple | Description                                                                   |
| -------- | ------- | ----------------------------------------------------------------------------- |
| state    | `pure`  | L’état du nix-shell                                                           |
| name     | `lorri` | Le nom du nix-shell                                                           |
| level    | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbole  |         | Reflète la valeur de l'option `symbol`                                        |
| style\*  |         | Reflète la valeur de l'option `style`                                         |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
