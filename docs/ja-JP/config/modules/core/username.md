# ユーザー名

The `username` module shows active user's username.
次の条件のいずれかが満たされると、モジュールが表示されます:

- 現在のユーザーが root/admin である
- カレントユーザーが、ログインしているユーザーとは異なる
- ユーザーがSSHセッションとして接続されている
- The variable `show_always` is set to true
- A non-negated entry in `detect_env_vars` names an environment variable that is set; a negated entry suppresses this module when that environment variable is set

> [!TIP]
> SSH connection is detected by checking environment variables
> `SSH_CONNECTION`, `SSH_CLIENT`, and `SSH_TTY`. お使いの SSH ホストがこれらの変数を設定しない場合、回避策として例えばこれらの変数にダミー値を設定してください。

### オプション

| オプション             | デフォルト                   | 説明                                            |
| ----------------- | ----------------------- | --------------------------------------------- |
| `style_root`      | `'bold red'`            | ユーザーが root/admin のときに使用されるスタイルです。             |
| `style_user`      | `'bold yellow'`         | 非rootユーザーに使用されるスタイルです。                        |
| `detect_env_vars` | `[]`                    | このモジュールを活性化する環境変数。                            |
| `format`          | `'[$user]($style) in '` | module のフォーマットです。                             |
| `show_always`     | `false`                 | Always shows the `username` module.           |
| `disabled`        | `false`                 | Disables the `username` module.               |
| `aliases`         | `{}`                    | Translate system usernames to something else. |

### 変数

| 変数      | 設定例          | 説明                                                                                          |
| ------- | ------------ | ------------------------------------------------------------------------------------------- |
| `style` | `'red bold'` | Mirrors the value of option `style_root` when root is logged in and `style_user` otherwise. |
| `user`  | `'matchai'`  | 現在ログインしているユーザーID。                                                                           |

### 設定例

#### Always show the username

```toml
# ~/.config/starship.toml

[username]
style_user = 'white bold'
style_root = 'black bold'
format = 'user: [$user]($style) '
disabled = false
show_always = true
aliases = { "corpuser034g" = "matchai" }
```
