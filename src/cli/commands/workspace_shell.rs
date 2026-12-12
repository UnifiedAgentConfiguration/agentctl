use super::super::*;
use agentctl::config::Config;
use std::collections::BTreeMap;
use std::path::Path;

const NAME: &str = "AGENTCTL_WORKSPACE_NAME";
const ID: &str = "AGENTCTL_WORKSPACE_ID";
const KEYS: &str = "AGENTCTL_WORKSPACE_ENV_KEYS";

#[derive(Clone, Copy)]
pub(super) enum Shell {
    Bash,
    Zsh,
    Power,
}

impl Shell {
    pub(super) fn parse(value: &str) -> Result<Self> {
        match value {
            "bash" => Ok(Self::Bash),
            "zsh" => Ok(Self::Zsh),
            "powershell" | "pwsh" => Ok(Self::Power),
            _ => Err(err(2, "Supported shells: bash, zsh, powershell")),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Power => "powershell",
        }
    }
}

fn sh_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(super) fn init(shell: Shell) -> String {
    match shell {
        Shell::Bash | Shell::Zsh => format!(
            "agentctl() {{\n  if [ \"${{1-}}\" = workspace ] && {{ [ -z \"${{2-}}\" ] || [ \"${{2-}}\" = load ] || [ \"${{2-}}\" = unload ]; }}; then\n    local __agentctl_code\n    __agentctl_code=\"$(command agentctl \"$@\" --shell {})\" || return $?\n    eval \"$__agentctl_code\"\n  else\n    if [ \"${{1-}}\" = start ] && [ -n \"${{2-}}\" ] && [ -z \"${{AGENTCTL_WORKSPACE_ID-}}\" ]; then\n      agentctl workspace || return $?\n    fi\n    command agentctl \"$@\"\n  fi\n}}\n",
            shell.name()
        ),
        Shell::Power => "$global:AgentCtlBinary = (Get-Command agentctl -CommandType Application).Source\nfunction global:agentctl {\n  $items = @($args)\n  if ($items.Count -ge 1 -and $items[0] -eq 'workspace' -and ($items.Count -eq 1 -or $items[1] -in @('load', 'unload'))) {\n    $code = & $global:AgentCtlBinary @items --shell powershell\n    if ($LASTEXITCODE -ne 0) { return }\n    Invoke-Expression ($code -join [Environment]::NewLine)\n  } else {\n    if ($items.Count -ge 2 -and $items[0] -eq 'start' -and -not $env:AGENTCTL_WORKSPACE_ID) {\n      agentctl workspace\n      if ($LASTEXITCODE -ne 0) { return }\n    }\n    & $global:AgentCtlBinary @items\n  }\n}\n".to_owned(),
    }
}

pub(super) fn instructions() -> &'static str {
    "Workspace shell integration\n\nAn external command cannot change its parent shell. Run the matching initializer in your terminal, or add it to your shell profile:\n\n  bash (~/.bashrc):\n    eval \"$(agentctl workspace shell-init bash)\"\n\n  zsh (~/.zshrc):\n    eval \"$(agentctl workspace shell-init zsh)\"\n\n  PowerShell ($PROFILE):\n    Invoke-Expression (agentctl workspace shell-init powershell | Out-String)\n\nThen use 'agentctl workspace' to choose and load a workspace, or 'agentctl workspace load [PROJECT_ID]' and 'agentctl workspace unload'.\n"
}

fn saved_keys() -> Result<Vec<String>> {
    let value = std::env::var(KEYS).unwrap_or_default();
    value
        .split_whitespace()
        .map(|key| {
            if valid_key(key) {
                Ok(key.to_owned())
            } else {
                Err(err(2, "Invalid saved workspace environment key"))
            }
        })
        .collect()
}

pub(super) fn unload(shell: Shell) -> Result<String> {
    if std::env::var_os(ID).is_none() {
        return Err(err(10, "No workspace is loaded in this shell."));
    }
    let mut code = String::new();
    match shell {
        Shell::Bash | Shell::Zsh => {
            for key in saved_keys()? {
                code.push_str(&format!(
                    "if [ \"${{__agentctl_saved_{key}_set-}}\" = x ]; then export {key}=\"${{__agentctl_saved_{key}_value}}\"; else unset {key}; fi\nunset __agentctl_saved_{key}_set __agentctl_saved_{key}_value\n"
                ));
            }
            code.push_str("if [ -n \"${__agentctl_previous_dir-}\" ]; then builtin cd -- \"$__agentctl_previous_dir\"; fi\nunset __agentctl_previous_dir\n");
        }
        Shell::Power => {
            code.push_str("if ($null -eq $global:__AgentCtlSavedEnv) { throw 'Workspace shell state is missing.' }\nforeach ($entry in $global:__AgentCtlSavedEnv.GetEnumerator()) { $value = if ($entry.Value.Exists) { $entry.Value.Value } else { $null }; [Environment]::SetEnvironmentVariable($entry.Key, $value, 'Process') }\nif ($global:__AgentCtlPreviousLocation) { Set-Location -LiteralPath $global:__AgentCtlPreviousLocation }\nRemove-Variable __AgentCtlSavedEnv, __AgentCtlPreviousLocation -Scope Global -ErrorAction SilentlyContinue\n");
        }
    }
    Ok(code)
}

pub(super) fn load(
    shell: Shell,
    workspace: &workspace::Workspace,
    config: &Config,
    checkout: &Path,
) -> Result<String> {
    let mut values = BTreeMap::new();
    for var in &config.manifest.project.environment_variables {
        if [NAME, ID, KEYS].contains(&var.key.as_str()) {
            return Err(err(
                11,
                format!(
                    "Environment variable {} is reserved for workspace load.",
                    var.key
                ),
            ));
        }
        values.insert(var.key.clone(), var.string_value()?);
    }
    values.insert(NAME.to_owned(), workspace.project_id.clone());
    values.insert(ID.to_owned(), workspace.id.clone());
    let key_list = values
        .keys()
        .cloned()
        .chain(std::iter::once(KEYS.to_owned()))
        .collect::<Vec<_>>();
    values.insert(KEYS.to_owned(), key_list.join(" "));

    let mut code = if std::env::var_os(ID).is_some() {
        unload(shell)?
    } else {
        String::new()
    };
    match shell {
        Shell::Bash | Shell::Zsh => {
            code.push_str(&format!(
                "__agentctl_previous_dir=$PWD\nbuiltin cd -- {} || return 1\n",
                sh_quote(&checkout.display().to_string())
            ));
            for (key, value) in values {
                code.push_str(&format!("if [ \"${{{key}+x}}\" = x ]; then __agentctl_saved_{key}_set=x; __agentctl_saved_{key}_value=\"${key}\"; else __agentctl_saved_{key}_set=; __agentctl_saved_{key}_value=; fi\nexport {key}={}\n", sh_quote(&value)));
            }
        }
        Shell::Power => {
            code.push_str(&format!("$global:__AgentCtlPreviousLocation = $PWD.Path\nSet-Location -LiteralPath {} -ErrorAction Stop\n$global:__AgentCtlSavedEnv = @{{}}\n", ps_quote(&checkout.display().to_string())));
            for (key, value) in values {
                code.push_str(&format!("$item = Get-Item -Path 'Env:{key}' -ErrorAction SilentlyContinue\n$global:__AgentCtlSavedEnv['{key}'] = @{{ Exists = ($null -ne $item); Value = $(if ($null -ne $item) {{ $item.Value }} else {{ $null }}) }}\n[Environment]::SetEnvironmentVariable('{key}', {}, 'Process')\n", ps_quote(&value)));
            }
        }
    }
    Ok(code)
}
