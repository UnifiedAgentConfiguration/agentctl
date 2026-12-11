#!/bin/sh
set -eu
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo_root=$(CDPATH= cd -- "$script_dir/../.." && pwd)
demo_root=$(mktemp -d "${TMPDIR:-/tmp}/agentctl-demo.XXXXXX")
demo_root=$(CDPATH= cd -- "$demo_root" && pwd -P)
cp -R "$script_dir/private-config" "$demo_root/private-config"
cp -R "$script_dir/code-repo" "$demo_root/code-repo"
mkdir -p "$demo_root/home"
git -C "$demo_root/code-repo" init -q
git -C "$demo_root/code-repo" remote add origin https://github.com/UnifiedAgentConfiguration/project-dummy.git
AGENTCTL_USER_HOME="$demo_root/home" "$repo_root/target/debug/agentctl" setup "$demo_root/private-config" --target "$demo_root/code-repo"
AGENTCTL_USER_HOME="$demo_root/home" "$repo_root/target/debug/agentctl" --workspace "$demo_root/private-config" doctor
printf '\nDemo workspace: %s\n' "$demo_root"
printf 'Private source: %s\n' "$demo_root/private-config"
printf 'Code checkout: %s\n' "$demo_root/code-repo"
printf 'Managed home: %s\n' "$demo_root/home/.agentctl"
printf '\nTry: cd "%s/frontend" && AGENTCTL_USER_HOME="%s/home" "%s/target/debug/agentctl" start codex resume\n' "$demo_root/code-repo" "$demo_root" "$repo_root"
