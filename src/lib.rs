use std::fs;
use zed::LanguageServerId;
use zed_extension_api::{self as zed, serde_json, settings::LspSettings, Result};

struct MPLSExtension {
    cached_binary_path: Option<String>,
}

impl MPLSExtension {
    fn language_server_binary(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<MPLSLangserverBinary> {
        if let Some(path) = worktree.which("mpls") {
            let environment = worktree.shell_env();
            return Ok(MPLSLangserverBinary {
                path,
                environment: Some(environment),
            });
        }

        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(&path).map_or(false, |stat| stat.is_file()) {
                return Ok(MPLSLangserverBinary {
                    path: path.clone(),
                    environment: None,
                });
            }
        }

        let binary_path = "mpls".to_string();
        self.cached_binary_path = Some(binary_path.clone());
        Ok(MPLSLangserverBinary {
            path: binary_path,
            environment: None,
        })
    }
}

#[derive(Clone)]
struct MPLSLangserverBinary {
    path: String,
    environment: Option<Vec<(String, String)>>,
}

impl zed::Extension for MPLSExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // Try to get custom binary path and arguments from settings
        if let Ok(lsp_settings) = LspSettings::for_worktree("mpls", worktree) {
            if let Some(binary_settings) = lsp_settings.binary {
                let command = binary_settings.path.unwrap_or_else(|| "mpls".to_string());
                let args = binary_settings.arguments.unwrap_or_default();

                return Ok(zed::Command {
                    command,
                    args,
                    env: worktree.shell_env(),
                });
            }
        }

        // Fallback to default behavior
        let binary = self.language_server_binary(language_server_id, worktree)?;
        Ok(zed::Command {
            command: binary.path,
            args: vec![],
            env: binary.environment.unwrap_or_default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(serde_json::json!({
            "documentSelector": [
                {
                    "language": "markdown",
                    "scheme": "file"
                }
            ]
        })))
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(serde_json::json!({
            "mpls": {
                "documentSelector": [
                    {
                        "language": "markdown",
                        "scheme": "file"
                    }
                ]
            }
        })))
    }
}
zed::register_extension!(MPLSExtension);
