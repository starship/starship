# Fill

The `fill` module fills any extra space on the line with a symbol. If multiple `fill` modules are
present in a line they will split the space evenly between them. これは、他のモジュールの位置合わせに便利です。

### オプション

| オプション      | デフォルト          | 説明                         |
| ---------- | -------------- | -------------------------- |
| `記号`       | `'.'`          | 行を埋めるために使う記号               |
| `style`    | `'bold black'` | モジュールのスタイルです。              |
| `disabled` | `false`        | Disables the `fill` module |

### 設定例

```toml
# ~/.config/starship.toml
format = 'AA $fill BB $fill CC'

[fill]
symbol = '-'
style = 'bold green'
```

このような出力になります:

```
AA -------------------------------------------- BB -------------------------------------------- CC
```
