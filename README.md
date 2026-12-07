# iyi for Zed

[Zed](https://zed.dev) support for the [iyi](https://www.iyi.dev/) programming language.

- **`.iyi` files**: syntax highlighting (tree-sitter Crystal grammar, plus iyi's
  `pub`, `import`, `impl`, `trait` and `forall`), brackets, indentation and outline.
- **`.eiy` templates**: highlighting for iyi's embedded templates (`<% %>`, `<%= %>`),
  with HTML and iyi code injected.
- **Language server**: starts `iyi lsp`, which provides diagnostics on every keystroke,
  completion (including the `import` line), hover, go to definition, references,
  rename, formatting, inlay hints and semantic tokens.

## Requirements

`iyi` must be on your `PATH`. See <https://www.iyi.dev/install/>. Zed reads the
project's shell environment, so version managers such as mise or asdf work.

## Configuration

To use a specific `iyi` binary, set it in Zed's `settings.json`:

```json
{
  "lsp": {
    "iyi": {
      "binary": { "path": "/path/to/iyi", "arguments": ["lsp"] }
    }
  }
}
```

## Development

1. Install Rust with [rustup](https://rustup.rs) (Zed compiles the extension to WebAssembly).
2. In Zed, open Extensions (`Ctrl+Shift+X` / `Cmd+Shift+X`) and choose **Install Dev Extension**.
3. Select this directory and open any `.iyi` file. Logs: `zed: open log`.

## Credits

The tree-sitter grammars and the highlighting queries come from
[zed-crystal](https://github.com/crystal-lang-tools/zed-crystal) (MIT, see
`LICENSE.zed-crystal`), adapted for iyi.

## License

Copyright (C) 2026 Cristian Molina

This extension is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. See `LICENSE`.

The grammars and the queries taken from zed-crystal remain under the MIT
License (`LICENSE.zed-crystal`).
