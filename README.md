
# tmuh

This is a highly experimental tmux session manager. 
> Please use it with caution and be aware that it might not work as expected. The main goal of this project is to provide me with a tool to manage my tmux sessions in a more efficient way. I want to be able to switch between different tmux sessions quickly and easily without having to remember the names of the sessions or the commands to switch to them.

The basic Idea is that you can switch and create different tmux sessions while using tmuxinator as a session manager.

> This package is inspired by [sesh](https://github.com/joshmedeski/sesh)

## Features

- Create a list of all tmux sessions and zoxide directories
- connect to an existing tmux session
- create a new tmux session (respect tmuxinator configuration if available)
- preview directory (show some general information about the session or directory)

## Installation

You need to build this project yourself.

```bash
RUST_LOG=error cargo build --release
```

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
                --with-nth=3 \
                --delimiter="\t" \
                --preview-window "right:55%,hidden" \
                --preview '\''echo {} | cut -f2 | xargs -r tmuh preview'\'' \
            | awk -F"\t" "{print \$2}"\
    )"\
'
```

This will allow you to press `prefix + k` to open a fzf menu with all your tmux sessions. You can then select a session to switch to it.

## Configuration

The configuration is done via a yaml file, that is located at `~/.config/tmuh/config.yml`. The configuration file has the following structure:

```yaml
project-tmuxinator-file-options:
    - .tmuxinator.yml
    - .local/tmuxinator.yml
    - .tmuxinator.conf
disable-git-root: false
```

The `project-tmuxinator-file-options` option allows you to specify the file names that tmuh will look for when trying to find a tmuxinator configuration file. The search will start from the current directory and go up until it finds a file that matches one of the specified names.

The `disable-git-root` option allows you to disable the git root search. If this option is set to true, tmuh will not search for a tmuxinator configuration file in the git root directory.
