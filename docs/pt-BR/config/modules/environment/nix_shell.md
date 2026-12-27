# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
O módulo vai exibir quando estiver dentro de um ambiente nix-shell.

### Opções

| Opções        | Padrão                                       | Descrição                                                             |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | O formato do módulo.                                                  |
| `símbolo`     | `'❄️  '`                                     | Uma string que representa o simbolo do nix-shell.                     |
| `style`       | `'bold blue'`                                | O estilo do módulo.                                                   |
| `impure_msg`  | `'impure'`                                   | Uma string que exibe quando o shell é impuro.                         |
| `pure_msg`    | `'pure'`                                     | Uma string que exibe quando o shell é puro.                           |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### Variáveis

| Variável | Exemplo | Descrição                                                                     |
| -------- | ------- | ----------------------------------------------------------------------------- |
| state    | `pure`  | O estado do nix-shell                                                         |
| name     | `lorri` | O nome do nix-shell                                                           |
| level    | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol   |         | Espelha o valor da opção `symbol`                                             |
| style\*  |         | Espelha o valor da opção `style`                                              |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
