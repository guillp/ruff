# `duplicated-suppression-comment` (`RUF107`)

```toml
[lint]
preview = true
select = ["RUF107", "F401", "E402"]
```

## `noqa` comments

Ruff honors only the first `noqa` comment on a line, so the rules listed by later `noqa` comments still fire:

```py
value = 1
# snapshot: duplicated-suppression-comment
# snapshot: module-import-not-at-top-of-file
import os  # noqa: F401 # noqa: E402
```

```snapshot
error[E402]: Module level import not at top of file
 --> src/mdtest_snippet.py:4:1
  |
4 | import os  # noqa: F401 # noqa: E402
  | ^^^^^^^^^
help: Move module level imports to top of file
  |
1 + import os  # noqa: F401 # noqa: E402
2 | value = 1
3 | # snapshot: duplicated-suppression-comment
4 | # snapshot: module-import-not-at-top-of-file
  - import os  # noqa: F401 # noqa: E402
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:4:12
  |
4 | import os  # noqa: F401 # noqa: E402
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
```

## Duplicate `noqa` comments

The fix deletes later `noqa` comments that repeat the first one word for word. A reason on the last comment is preserved:

```py
# snapshot: duplicated-suppression-comment
import os  # noqa: F401 # noqa: F401
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:2:12
  |
2 | import os  # noqa: F401 # noqa: F401
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
  |
1 | # snapshot: duplicated-suppression-comment
  - import os  # noqa: F401 # noqa: F401
2 + import os  # noqa: F401
3 | # snapshot: duplicated-suppression-comment
  |
```

```py
# snapshot: duplicated-suppression-comment
import sys  # noqa: F401 # noqa: F401 because sys is unused
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:4:13
  |
4 | import sys  # noqa: F401 # noqa: F401 because sys is unused
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
  |
3 | # snapshot: duplicated-suppression-comment
  - import sys  # noqa: F401 # noqa: F401 because sys is unused
4 + import sys  # noqa: F401 because sys is unused
  |
```

## Not suppressible on the same line

A `noqa` comment on the flagged line can't suppress the diagnostic; hiding a diagnostic about duplicated suppression comments behind another suppression comment would be circular:

```py
# snapshot: duplicated-suppression-comment
import os  # noqa: F401 # noqa: F401 # noqa: RUF107
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:2:12
  |
2 | import os  # noqa: F401 # noqa: F401 # noqa: RUF107
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
```

## `ruff: ignore` comments

All `ruff: ignore` comments on a line are honored. The fix merges them into a single comment:

```py
value = 1
# snapshot: duplicated-suppression-comment
import os  # ruff: ignore[F401] # ruff: ignore[E402]
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:3:12
  |
3 | import os  # ruff: ignore[F401] # ruff: ignore[E402]
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
  |
2 | # snapshot: duplicated-suppression-comment
  - import os  # ruff: ignore[F401] # ruff: ignore[E402]
3 + import os  # ruff: ignore[F401, E402]
  |
```

## Block-scoped `ruff: disable` comments

`ruff: disable` comments pair up with `ruff: enable` comments by the rules they list, so merging them could change which blocks they affect. No fix is offered:

```py
# snapshot: duplicated-suppression-comment
# ruff: disable[F401] # ruff: disable[E402]
import os
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:2:1
  |
2 | # ruff: disable[F401] # ruff: disable[E402]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
```

## File-level `ruff: file-ignore` comments

```py
# snapshot: duplicated-suppression-comment
# ruff: file-ignore[unused-import] # ruff: file-ignore[unused-import]
import os
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:2:1
  |
2 | # ruff: file-ignore[unused-import] # ruff: file-ignore[unused-import]
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
  |
1 | # snapshot: duplicated-suppression-comment
  - # ruff: file-ignore[unused-import] # ruff: file-ignore[unused-import]
2 + # ruff: file-ignore[unused-import]
3 | import os
  |
```

## `flake8: noqa` comments

`flake8: noqa` comments are legacy file-level exemptions. They're flagged on lines with other suppression comments, but no fix is offered for lines that contain them:

```py
# snapshot: duplicated-suppression-comment
import os  # noqa: F401 # flake8: noqa
```

```snapshot
error[RUF107]: Duplicated suppression comment
 --> src/mdtest_snippet.py:2:12
  |
2 | import os  # noqa: F401 # flake8: noqa
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove duplicated suppression comments
```

## Not suppression comments

Prose mentioning `ruff:` and other `ruff:` directives aren't suppression comments:

```py
value = 1
import os  # noqa: E402 # see ruff: 1234
print(os)
import sys  # noqa: E402 # ruff: isort: known-first-party
print(sys)
```

## A single suppression comment

A single comment can list multiple rules:

```py
value = 1
import os  # noqa: F401, E402
```
