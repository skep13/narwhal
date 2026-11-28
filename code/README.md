# Narwhal · Code

Narwhal's coding agent: DeepSeek Harness on this Mac driving KAT-Coder, which
llama-swap serves on lab3 (`192.168.1.15:8080`, model id `forge`). It used to
be a separate app called Forge; it now lives inside Narwhal.app.

- **In the app:** View → Code (⌘2), or **Code** in the chat sidebar. The agent
  starts the first time you open it and stops when Narwhal locks or quits.
  ⌘1 (or the **Chat** button, top right) goes back to the chat. Both views
  stay as they were when you switch.
- **From a terminal:** `narwhal` opens the agent's web UI for the current
  folder, `narwhal run "task"` does one task headless, and `narwhal status`
  checks lab3. The command isn't behind the YubiKey.

## Setup

Everything runs from `~/.narwhal/code` (`app/` with `@deepseek-ai/dsh`,
`home/` config, `kb/` + `kb-venv/` for the docs search, `lab3.key`).
`app/macos/install.sh` sets it up: it moves an old `~/.forge` there, renames
the config, links the theme, installs `narwhal` in `~/.local/bin` and removes
Forge.app. Needs `brew install node@24`. Agent output goes to
`~/.narwhal/code/app.log`.

## Look

`theme/` is the `dsh-narwhal-theme` plugin: the chat's dark palette, the
narwhal logo (read from `app/ui/index.html`, so there's one copy) and the
Chat button. Edit `client.template.js` or `build.py`, then regenerate
`lib/` (generated; don't edit it by hand) and press ⌘R in the Code view:

```bash
python3 theme/build.py
```
