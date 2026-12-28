# omni-hollywood

[English](README.md) | [Русский](README.ru.md)

![omni-hollywood](docs/images/banner.svg)

hollywood in one Rust binary. No tmux, no external programs: the binary
draws the panels and widgets itself. Zero dependencies, just ANSI escapes
plus `stty` for raw mode and terminal size.

The original hollywood is 744 lines of shell wrappers around tmux and
about 20 external tools (htop, cmatrix, hexdump and friends). This rewrite
keeps the idea, a terminal full of Hollywood technobabble, in a single
process. If a widget program is not installed, the original pane dies.
Here every widget is built in, so nothing dies.

## Install

The install script asks how to install it, where to put it, and whether to add the `hollywood` alias:

```sh
curl -fsSL https://raw.githubusercontent.com/Zukioralian/omni-hollywood/main/install.sh | sh
```

On Windows:

```powershell
irm https://raw.githubusercontent.com/Zukioralian/omni-hollywood/main/install.ps1 | iex
```

With Cargo:

```sh
cargo install omni-hollywood
```

Homebrew:

```sh
brew install Zukioralian/tap/omni-hollywood
```

mise:

```sh
mise use -g github:Zukioralian/omni-hollywood
```

Ready-made archives are on the [releases page](https://github.com/Zukioralian/omni-hollywood/releases).

From source:

```sh
git clone https://github.com/Zukioralian/omni-hollywood
cd omni-hollywood
cargo build --release
```

## Run

```sh
omni-hollywood -s 9 -d 8
```

- `-s` splits (default: 2 x CPU count, capped at 20, same as the original)
- `-d` delay in seconds between rearrangements (default 10, same as the original)
- `--theme default|green|amber|rose|mono`
- `--seed N` reproducible layout, handy for screenshots
- `--widget cmatrix,htop,map` only the listed widgets
- `--og` original look, bugs included: dead and empty panes, per-widget palettes, jp2a map, htop tabs
- `q` quit, `r` rearrange, `space` pause
- config: `~/.config/omni-hollywood/config.toml` with `splits`, `delay`, `theme`

## Widgets

The same 20 widgets as the original, no more and no less:
apg, atop, bat, bmon, cmatrix, code, errno, figlet, hexdump, htop, jp2a,
logs, man, map, mplayer, pv, speedometer, sshart, stat, tree.
They get shuffled and each one shows up at most once, like the original.

Most widget data is baked into the binary. htop, atop and bmon read real
numbers from `/proc`, tree walks `/sys`, stat shows real file data.

## Measured

140x42 terminal, 12 panes, 10 second run (v0.8):

- first frame: about 7 ms, no file IO at startup
- CPU: 0.03 s user + 0.02 s sys over 10 s, roughly 0.5% of one core
- memory: 3.1 MiB RSS
- terminal output: about 181 KiB over 10 s (diff rendering at 10 fps)
- binary: 546 KiB, one process. The original runs tmux plus one external
  program per pane, 13 processes at 12 panes.

## vs original

|  | hollywood (original) | omni-hollywood |
|---|---|---|
| widgets | 20 shell wrappers | same 20, built in |
| runtime deps | tmux/byobu + ~20 programs (htop, cmatrix, apg, ccze, figlet, jp2a, mplayer, pv, speedometer, bat, tree, errno, ssh-keygen, pygmentize...) | none (stty only) |
| processes | tmux + one per pane | 1 |
| code | 744 lines of shell | 1023 lines of Rust |
| look | tmux panes, no titles, green status bar | same |
| defaults | splits = 2 x nproc (cap 20), delay 10 | same |
| missing widget | pane dies if the program is not installed | always present |

## License

Apache-2.0. See [LICENSE](LICENSE).
