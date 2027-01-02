# Variable d'environnement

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
> Exemple : la configuration suivante va afficher la valeur de la variable d’environnement UTILISATEUR
>
> ```toml
> # ~/.config/starship.toml
>
> [env_var.USER]
> default = 'unknown user'
> ```

### Options

| Option             | Défaut                                | Description                                                                                 |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `symbole`          | `""`                                  | Le symbole utilisé avant d'afficher la valeur de la variable.                               |
| `variable`         |                                       | La variable d'environnement à afficher.                                                     |
| `défaut`           |                                       | La valeur par défaut à afficher lorsque la variable sélectionnée n'est pas définie.         |
| `format`           | `"with [$symbol$env_value]($style) "` | Format du module.                                                                           |
| `description`      | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Disables the `env_var` module.                                                              |
| `style`            | `"black bold dimmed"`                 | Le style pour le module.                                                                    |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### Variables

| Variable  | Exemple                                     | Description                                |
| --------- | ------------------------------------------- | ------------------------------------------ |
| env_value | `Windows NT` (if _variable_ would be `$OS`) | The environment value of option `variable` |
| symbole   |                                             | Reflète la valeur de l'option `symbol`     |
| style\*   |                                             | Reflète la valeur de l'option `style`      |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
```

Afficher plusieurs variables d’environnement:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```
