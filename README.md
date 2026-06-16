# tmuh

This is a highly experimental tmux session manager.

> [!WARNING]
> Please use it with caution and be aware that it might not work as expected.
> Breaking changes can (and will) be introduced by any update.

This session manager can be used to create and view packages inside a picker like fzf-tmux.

> This package is inspired by [sesh](https://github.com/joshmedeski/sesh)

## Why

I personally like to configure each tmux session right inside the folder where the project lives.
Usually inside a `.local` folder. This is not a feature that a lot of tools provide.

In addition I like to create and enter sessions using a simple picker. So I built this package.

## Installation

You need to build this project yourself.

Either using the normal cargo build:

```bash
cargo build --release
```

or use nix.

### Requirements after building

- `tmux` for managing sessions
- `tmuxinator` for managing tmux sessions
- `fzf-tmux` for the interactive session selection

## Usage

Create a tmux binding to switch to the next session:

```bash
bind-key "k" run-shell '\
    tmuh connect "$(\
        tmuh list \
            | fzf-tmux -p 80%,70% \
                --no-sort --ansi --border-label " tmuh " --prompt "⚡  " \
                --header "  enter connect | ctrl-r reload " \
                --bind "tab:down,btab:up" \
                --bind "ctrl-r:reload(tmuh list)" \
                --bind "ctrl-p:toggle-preview" \
                --with-nth=4 \
                --delimiter="\t" \
                --preview-window "right:55%,hidden" \
                --preview "tmuh preview {2}" \
            | cut -f2 \
    )"\
'

```

This will allow you to press `prefix + k` to open a fzf menu with all your tmux sessions. You can then select a session to switch to it.

## Configuration

The configuration is done via a yaml file, that is located at `~/.config/tmuh/config.yml`. The configuration file has the following structure:

```yaml
session_config_paths:
  - .tmuh.yml
  - .local/tmuh.yml
```

`session_config_paths` defines the relative paths (based on the git root) where we search for the session configuration.

## Session

The session configuration allows you to define the sessions name and windows.

To create a session configuration, you can run the following command inside your project:

```bash
tmuh session-config create --type json tmuh.json
```

Or use `--type yaml` to create a yaml configuration.


```yml
name: tmuh2 # optional name

windows:
  - global_commands: # optional global commands that are executed in every pane of the window
      - echo "This is a global command"
  - hello:
      panes:
        - echo "Hello, World"
  - tmuh:
      layout: main-vertical # optional layout
      panes:
        - somePane:
            commands: [] # pane without commands
        - otherPane:
            commands: # pane with multiple commands
              - echo "first command"
              - echo "second command"
  - third-window:
      layout: main-horizontal
      panes:
        - echo "tmuh is fantastic" # pane that is only defined by its command
        - echo "tmuh is amazing"
```
