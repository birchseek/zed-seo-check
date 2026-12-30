use zed_extension_api::{
    self as zed, Command, LanguageServerId, LanguageServerInstallationStatus as Status, Result,
    Worktree,
    serde_json::{Value, json},
    settings::LspSettings,
};

const PACKAGE: &str = "@birchseek/language-server";
const PROGRAM: &str = "birchseek-language-server";
const SCRIPT: &str = "node_modules/@birchseek/language-server/dist/main.js";
/// The section of the settings that the server asks for.
const SECTION: &str = "birchseekSeo";

struct SeoCheck {
    /// The server in the folder of the extension, after the first look for a new version.
    script: Option<String>,
}

impl zed::Extension for SeoCheck {
    fn new() -> Self {
        Self { script: None }
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let own = LspSettings::for_worktree(id.as_ref(), worktree)?.binary;
        let env = worktree.shell_env();
        if let Some(command) = own.as_ref().and_then(|binary| binary.path.clone()) {
            let args = own.and_then(|binary| binary.arguments);
            return Ok(Command {
                command,
                args: args.unwrap_or_else(stdio),
                env,
            });
        }
        if let Some(command) = worktree.which(PROGRAM) {
            return Ok(Command {
                command,
                args: stdio(),
                env,
            });
        }
        let script = match &self.script {
            Some(script) => script.clone(),
            None => self.script.insert(install(id)?).clone(),
        };
        let args = std::iter::once(script).chain(stdio()).collect();
        Ok(Command {
            command: zed::node_binary_path()?,
            args,
            env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        Ok(LspSettings::for_worktree(id.as_ref(), worktree)?.initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        let settings = LspSettings::for_worktree(id.as_ref(), worktree)?.settings;
        Ok(Some(json!({ SECTION: settings })))
    }
}

fn stdio() -> Vec<String> {
    vec!["--stdio".into()]
}

/// Installs the newest server and gives the path of its script. Without a network, an installed
/// server goes on.
fn install(id: &LanguageServerId) -> Result<String> {
    zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
    let installed = zed::npm_package_installed_version(PACKAGE)?;
    let updated = zed::npm_package_latest_version(PACKAGE).and_then(|latest| {
        if installed.as_ref() == Some(&latest) {
            return Ok(());
        }
        zed::set_language_server_installation_status(id, &Status::Downloading);
        zed::npm_install_package(PACKAGE, &latest)
    });
    if installed.is_none() {
        updated.map_err(|error| format!("npm could not install {PACKAGE}: {error}"))?;
    }
    zed::set_language_server_installation_status(id, &Status::None);
    let folder = std::env::current_dir().map_err(|error| error.to_string())?;
    Ok(folder.join(SCRIPT).to_string_lossy().into_owned())
}

zed::register_extension!(SeoCheck);
