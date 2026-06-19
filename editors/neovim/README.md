# Forge Neovim reactions

This module triggers Forge AI mentor reactions from Neovim and can react automatically after every saved buffer. It runs asynchronously, so Neovim remains usable while Forge requests context and produces guidance.

## Install from this checkout

Add this directory to Neovim's runtime path and configure the module. With `lazy.nvim`:

```lua
{
  dir = "/absolute/path/to/forge/editors/neovim",
  config = function()
    require("forge").setup({
      command = {
        "cargo", "run", "--manifest-path", "/Users/nickmoore/Desktop/dev/projects/forge/Cargo.toml",
        "-p", "forge-cli", "--bin", "forge", "--",
      },
      default_mode = "reviewer",
      provider = "ollama",
      connection = {
        name = "Local Ollama",
        base_url = "http://127.0.0.1:11434",
        model = "qwen2.5-coder:7b",
      },
    })
  end,
}
```

If `forge` is installed and on `PATH`, set `command = "forge"` or omit it.

Start the Forge backend separately. The default backend URL is `http://127.0.0.1:4848`; set `env = { FORGE_BACKEND_URL = "http://host:port" }` in `setup()` to use another one.

## Select a model

Set a provider and local connection in `setup()` as shown above. The provider
must match the server type at `base_url`; Forge forwards `model` to that
provider.

```lua
require("forge").setup({
  provider = "ollama",
  connection = {
    name = "Local Ollama",
    base_url = "http://127.0.0.1:11434",
    model = "qwen2.5-coder:7b",
  },
})
```

For LM Studio, use `provider = "lm_studio"` and its server URL, commonly
`http://127.0.0.1:1234`. Without a connection, Forge uses its deterministic
`mock` provider.

## Commands

```vim
:ForgeReact
:ForgeReact debugger
:ForgeWatch reviewer
:ForgeWatch off
:ForgeReactions
```

`ForgeReact [type]` immediately reacts to the current saved file. Valid types are `tutor`, `reviewer`, `debugger`, and `architect`.

`ForgeWatch [type]` starts one persistent Forge worker for the current workspace. The worker uses Forge's filesystem event stream to react after saves, so Neovim does not start a new Cargo process for every reaction. Neovim displays a `reviewing…` notification while Forge is working. By default, the marked inline comment from each response is inserted above its changed line and the complete response is retained in `:ForgeReactions` for the session. `:ForgeWatch off` stops the worker and disables this behavior.

Set `insert_on_watch = false` in `setup()` to retain save reactions without buffer edits.

Reviewer reactions use `git diff --unified=3` for the focused file by default. Forge sends only the changed hunks plus three lines of surrounding context to the provider, and requires the provider to mark its single most relevant inline comment as `INLINE: L<new-file-line-number> | <comment>`. Neovim inserts that marked comment directly above the selected changed line, with one empty line above the comment. If the provider omits the line marker, Neovim falls back to the first changed line from `git diff`. This includes untracked files. Set `review_git_diff = false` in `setup()` to return to full workspace context for reviewers.

Automatic reactions deliberately occur on save, not on every keystroke. This matches Forge's workspace context model, avoids sending incomplete edits, and prevents a provider request for each text change.
