# Helm

The `helm` module shows the currently installed version of [Helm](https://helm.sh/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `helmfile.yaml` file
- The current directory contains a `Chart.yaml` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `[]`                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['helmfile.yaml', 'Chart.yaml']`    | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `símbolo`           | `'⎈ '`                               | O formato de string que representa o simbolo do Helm.                     |
| `style`             | `'bold white'`                       | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `helm` module.                                               |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v3.1.1` | The version of `helm`             |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[helm]
format = 'via [⎈ $version](bold white) '
```
