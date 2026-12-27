# Singularidade

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### Opções

| Opções     | Padrão                         | Descrição                                   |
| ---------- | ------------------------------ | ------------------------------------------- |
| `format`   | `'[$symbol\[$env\]]($style) '` | O formato do módulo.                        |
| `símbolo`  | `''`                           | Uma string exibida antes do nome da imagem. |
| `style`    | `'bold dimmed blue'`           | O estilo do módulo.                         |
| `disabled` | `false`                        | Disables the `singularity` module.          |

### Variáveis

| Variável | Exemplo      | Descrição                         |
| -------- | ------------ | --------------------------------- |
| env      | `centos.img` | A imagem atual do Singularity     |
| symbol   |              | Espelha o valor da opção `symbol` |
| style\*  |              | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
