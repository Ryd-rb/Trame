# Trame syntax highlighting

This declarative VS Code extension associates `.trame` with the
[TextMate grammar](syntaxes/trame.tmLanguage.json) at scope `source.trame`.
Copy this folder as `~/.vscode/extensions/ryd-rb.trame-language-0.1.0`
and reload VS Code. No build or package installation is required.

Try [UM16](../../examples/split.trame), [UM-S](../../examples/put.trame),
[host tools](../../tools/project.trame) or the
[application profiles](../../bootstrap/surface/sample/). Highlighting is
lexical, not validation. Compact records (`.trc`) are not programs.
