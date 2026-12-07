// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Cristian Molina

//! Zed extension for iyi: starts `iyi lsp` over stdio.
//!
//! The binary is found on the worktree's PATH (Zed reads the project's shell
//! environment, so mise-managed `iyi` is picked up). It can be overridden in
//! Zed's settings:
//!
//! ```json
//! "lsp": { "iyi": { "binary": { "path": "/abs/path/to/iyi", "arguments": ["lsp"] } } }
//! ```
use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

struct IyiExtension;

impl zed::Extension for IyiExtension {
    fn new() -> Self {
        IyiExtension
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);

        let path = binary
            .as_ref()
            .and_then(|b| b.path.clone())
            .or_else(|| worktree.which("iyi"))
            .ok_or_else(|| {
                "iyi not found on PATH. Install it (https://www.iyi.dev/install/) \
                 or set lsp.iyi.binary.path in Zed's settings."
                    .to_string()
            })?;

        let args = binary
            .and_then(|b| b.arguments)
            .unwrap_or_else(|| vec!["lsp".to_string()]);

        Ok(zed::Command {
            command: path,
            args,
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(IyiExtension);
