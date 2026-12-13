# Duplicated suppression comments: two `noqa` comments with the same rule code
print("Hello World!") # noqa: T201 # noqa: T201

# Duplicated suppression comments: two `noqa` comments with different rule codes
print("Hello World!") # noqa: T202 # noqa: T201
print("Hello World!") # noqa: T201 # noqa: T202

# Duplicated suppression comments: two blanket `noqa` comments
print("Hello World!")  # noqa # noqa

# Duplicated suppression comments: a blanket `noqa` comment and a `noqa` comment with a rule code
print("Hello World!")  # noqa # noqa: T201

# Duplicated suppression comments: with a reason on the first comment
print("Hello World!")  # noqa: T201 reason # noqa: T201

# Duplicated suppression comments: with a reason on the last comment
print("Hello World!")  # noqa: T201 # noqa: T201 reason

# Duplicated suppression comments: a `noqa: RUF107` comment can't suppress the diagnostic
print("Hello World!")  # noqa: T201 # noqa: T201 # noqa: RUF107

# Duplicated suppression comments: two `ruff: ignore` comments with the same rule code
import os  # ruff: ignore[F401] # ruff: ignore[F401]

# Duplicated suppression comments: two `ruff: ignore` comments with the same rule title
import os  # ruff: ignore[unused-import] # ruff: ignore[unused-import]

# Duplicated suppression comments: two `ruff: ignore` comments with different rule codes
import os  # ruff: ignore[F401] # ruff: ignore[E402]

# Duplicated suppression comments: two `ruff: ignore` comments with different rule titles
import os  # ruff: ignore[unused-import] # ruff: ignore[line-too-long]

# Duplicated suppression comments: two `ruff: disable` comments
import os  # ruff: disable[F401] # ruff: disable[E402]

# Duplicated suppression comments: a `ruff: disable` comment followed by a `ruff: enable` comment
import os  # ruff: disable[F401] # ruff: enable[F401]

# Duplicated suppression comments: two `ruff: ignore` comments with a trailing reason
import os  # ruff: ignore[F401] # ruff: ignore[E402] because os is unused

# Duplicated suppression comments: two `ruff: ignore` comments with interleaved prose
import os  # ruff: ignore[F401] # explanation # ruff: ignore[E402]

# Duplicated suppression comments: two `ruff: ignore` comments with leading prose
import os  # explanation # ruff: ignore[F401] # ruff: ignore[E402]

# Duplicated suppression comments: a `noqa` comment followed by a `ruff: ignore` comment
import os  # noqa: F401 # ruff: ignore[F401]

# Duplicated suppression comments: a `noqa` comment followed by a `ruff: ignore` comment with a rule title
import os  # noqa: F401 # ruff: ignore[unused-import]

# Duplicated suppression comments: a `ruff: ignore` comment followed by a `noqa` comment
import os  # ruff: ignore[F401] # noqa: F401

# Duplicated suppression comments: three `noqa` comments
print("Hello World!")  # noqa: T201 # noqa: T202 # noqa: T201

# Duplicated suppression comments: three comments mixing `noqa` and `ruff: ignore`
import os  # noqa: F401 # ruff: ignore[unused-import] # noqa: E402

# Duplicated suppression comments: on its own line
# ruff: ignore[unused-import] # ruff: ignore[unused-import]
import os

# Duplicated suppression comments: `noqa` is matched case-insensitively
print("Hello World!")  # NOQA: T201 # NoQa: T201

# Duplicated suppression comments: without a space after the `#`
print("Hello World!")  # noqa: T201 #noqa: T201

# Duplicated suppression comments: preceded by a regular comment
print("Hello World!")  # this print is intentional # noqa: T201 # noqa: T201

# Duplicated suppression comments: file-level `ruff: noqa` directives
# ruff: noqa # ruff: noqa
# ruff: noqa: T201 # ruff: noqa: T201

# Duplicated suppression comments: a `noqa` comment followed by a `flake8: noqa` comment
import os  # noqa: F401 # flake8: noqa

# Duplicated suppression comments: two `flake8: noqa` comments
# flake8: noqa # flake8: noqa

# Duplicated suppression comments: a `flake8: noqa` comment followed by a `ruff: ignore` comment
import os  # flake8: noqa # ruff: ignore[F401]

# Duplicated suppression comments: file-level `ruff: file-ignore` directives
# ruff: file-ignore[unused-import] # ruff: file-ignore[unused-import]

# Not flagged: a single `noqa` comment
print("Hello World!")  # noqa: T201

# Not flagged: a single blanket `noqa` comment
print("Hello World!")  # noqa

# Not flagged: a single `flake8: noqa` comment
import os  # flake8: noqa

# Not flagged: a single `ruff: ignore` comment
import os  # ruff: ignore[F401]

# Not flagged: a single `ruff: ignore` comment on its own line
# ruff: ignore[unused-import]
import os

# Not flagged: several rule codes in a single `noqa` comment
print("Hello World!")  # noqa: T201, T202

# Not flagged: several rule titles in a single `ruff: ignore` comment
import os  # ruff: ignore[unused-import, line-too-long]

# Not flagged: a suppression comment followed by a regular comment
print("Hello World!")  # noqa: T201 # this print is intentional

# Not flagged: a regular comment followed by a suppression comment
print("Hello World!")  # this print is intentional # noqa: T201

# Not flagged: two regular comments
print("Hello World!")  # foo # bar

# Not flagged: a word that merely starts with `noqa` is not a suppression comment
print("Hello World!")  # noqa-style suppression # noqa: T201

# Not flagged: a `type: ignore` comment is not a suppression comment
x = 1  # type: ignore # noqa: T201

# Not flagged: suppression comments on different lines
# ruff: ignore[unused-import]
import os  # noqa: E402

# Not flagged: `noqa` comments in a string literal are not comments
s = "# noqa: T201 # noqa: T201"

# Not flagged: a `ruff:` directive that isn't a suppression comment
import os  # noqa: F401 # ruff: isort: known-first-party

# Not flagged: prose that merely mentions `ruff:`
import os  # noqa: F401 # see ruff: 1234

# Not flagged: a `ruff: ignore` comment without a bracketed list of rules
import os  # noqa: F401 # ruff: ignore this
