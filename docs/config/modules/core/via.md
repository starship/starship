# Via

The `via` module shows a single shared `via` prefix when any toolchain version module is
detected.

By default, every toolchain version module renders its own `via` prefix, which results in a
prompt like `via node v20.0.0 via python v3.12.0` in a monorepo. With the `via` module you can
show the prefix once and remove it from the individual toolchain modules.

The module is disabled by default. To use it, enable `via` in your configuration and remove the
`via ` prefix from the `format` option of each toolchain module you want to group, e.g.:

```toml
# ~/.config/starship.toml
format = "$all"

[via]
disabled = false

[nodejs]
format = "[$symbol($version )]($style)"

[python]
format = "[$symbol($version )]($style)"
```

### Options

| Option     | Default  | Description                            |
| ---------- | -------- | -------------------------------------- |
| `format`   | `'via '` | The format string used for the prefix. |
| `style`    | `''`     | The style for the module.              |
| `disabled` | `true`   | Disables the `via` module.             |

### Variables

| Variable | Description                     |
| -------- | ------------------------------- |
| `style`  | A mirror of the `style` option. |
