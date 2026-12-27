# Git State

The `git_state` module will show in directories which are part of a git
repository, and where there is an operation in progress, such as: _REBASING_,
_BISECTING_, etc. Nếu có thông tin tiến trình (ví dụ, REBASING 3/10), thông tin đó cũng sẽ được hiển thị.

### Các tuỳ chọn

| Tuỳ chọn       | Mặc định                                                      | Mô tả                                                                              |
| -------------- | ------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| `rebase`       | `'REBASING'`                                                  | Một format sring hiển thị khi một `rebase` đang trong quá trình.                   |
| `merge`        | `'MERGING'`                                                   | Một format sring hiển thị khi một `merge` đang trong quá trình.                    |
| `revert`       | `'REVERTING'`                                                 | Một format sring hiển thị khi một `revert` đang trong quá trình.                   |
| `cherry_pick`  | `'CHERRY-PICKING'`                                            | Một format sring hiển thị khi một `cherry-pick` đang trong quá trình.              |
| `bisect`       | `'BISECTING'`                                                 | Một format sring hiển thị khi một `bisect` đang trong quá trình.                   |
| `am`           | `'AM'`                                                        | Một format sring hiển thị khi một `apply-mailbox` (`git am`) đang trong quá trình. |
| `am_or_rebase` | `'AM/REBASE'`                                                 | Một format sring hiển thị khi một `apply-mailbox` (`rebase`) đang trong quá trình. |
| `style`        | `'bold yellow'`                                               | Kiểu cho module.                                                                   |
| `format`       | `'\([$state( $progress_current/$progress_total)]($style)\) '` | Định dạng cho module.                                                              |
| `disabled`     | `false`                                                       | Vô hiệu `git_state` module.                                                        |

### Các biến

| Biến             | Ví dụ      | Mô tả                             |
| ---------------- | ---------- | --------------------------------- |
| state            | `REBASING` | Trạng thái của repo hiện tại      |
| progress_current | `1`        | Trạng thái của quá trình hiện tại |
| progress_total   | `2`        | Tổng số các quá trình             |
| style\*          |            | Giá trị ghi đè của `style`        |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[git_state]
format = '[\($state( $progress_current of $progress_total)\)]($style) '
cherry_pick = '[🍒 PICKING](bold red)'
```
