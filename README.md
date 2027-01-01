# Token Saver

A Claude Code plugin that encourages focused repository exploration and concise tool output. On tasks dominated by unnecessary file reads or repeated context, it can reduce token use substantially—up to 90% in favorable cases. Savings vary by task; this is a target, not a measured or guaranteed result.

## Install

In Claude Code, add this repository as a marketplace and install the plugin:

```text
/plugin marketplace add theone103414/rust-cli
/plugin install token-saver@rust-cli
```

For local development, start Claude Code with this repository as a plugin directory:

```bash
claude --plugin-dir .
```

## Use

Invoke the opt-in command with the task you want to complete:

```text
/token-saver:lean Find and fix the bug in the date parser
```

The command prioritizes targeted searches and small file ranges, avoids redundant reads, and still requires appropriate verification. It does not intercept Claude Code calls, count tokens, or guarantee a particular reduction.

## Plugin contents

- `.claude-plugin/plugin.json` — plugin metadata
- `.claude-plugin/marketplace.json` — marketplace listing for this repository
- `commands/lean.md` — the `/token-saver:lean` command
