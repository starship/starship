# Container

The `container` module displays a symbol and container name, if inside a container.

### Options

| Option     | Default                          | Description                               |
| ---------- | -------------------------------- | ----------------------------------------- |
| `기호`       | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | The style for the module.                 |
| `format`   | `'[$symbol \[$name\]]($style) '` | The format for the module.                |
| `disabled` | `false`                          | Disables the `container` module.          |

### Variables

|         | 예시                  | Description                          |
| ------- | ------------------- | ------------------------------------ |
| name    | `fedora-toolbox:35` | The name of the container            |
| 기호      |                     | Mirrors the value of option `symbol` |
| style\* |                     | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### 예시

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
