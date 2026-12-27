# Git commit

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### Opções

| Opções               | Padrão                       | Descrição                                                                            |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | O tamanho do git commit hash para ser exibido.                                       |
| `format`             | `'[\($hash$tag\)]($style) '` | O formato do módulo.                                                                 |
| `style`              | `'bold green'`               | O estilo do módulo.                                                                  |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                              |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                    |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. The default only allows exact matches. |
| `tag_symbol`         | `' 🏷  '`                    | Simbolo da tag prefixado na informação a ser exibida                                 |
| `disabled`           | `false`                      | Disables the `git_commit` module.                                                    |

### Variáveis

| Variável | Exemplo   | Descrição                                    |
| -------- | --------- | -------------------------------------------- |
| hash     | `b703eb3` | A hash atual do git commit                   |
| tag      | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\*  |           | Espelha o valor da opção `style`             |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
