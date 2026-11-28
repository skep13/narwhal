# Narwhal

A security and coding assistant that runs on my own hardware. It started as two
projects, Songbird (offensive and defensive security) and Forge (a coding
agent), and both histories are kept here.

| Folder | What it is |
|---|---|
| [`app/`](app) | **Narwhal.app** for macOS (Rust): chat, the Code view, Claude and Mac control. Chats sync with the iPhone app through lab3. |
| [`code/`](code) | The coding agent behind the Code view and the `narwhal` command, with its theme. Was Forge. |
| [`songbird/`](songbird) | The security side: the RAG knowledge base, the Kali box setup, the display theme, the desk pet and the hardware token. |
| [`moonwake/`](https://github.com/skep13/marina) | **Moonwake**, the iPhone app with Marina and Narwhal side by side. A submodule: it lives in [skep13/marina](https://github.com/skep13/marina) under `ios/`, since it builds against Marina's avatar renderer. |

The models run on lab3 behind llama-swap: `narwhal` (an abliterated
Qwen3.6-35B-A3B) for security and `forge` (KAT-Coder) for code. Each message
goes to whichever fits.

## Getting Moonwake too

```bash
git clone --recurse-submodules https://github.com/skep13/narwhal.git
```

or, in an existing clone, `git submodule update --init`. Build instructions are
in `moonwake/ios/README.md`.

## Use

This is for security work on systems you own or are allowed to test.
