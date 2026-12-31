# Luma Minimal

A fast, minimal native home screen for rooted LG TVs. It is a trimmed version of
[Luma](https://github.com/ecklf/lg-luma) by ecklf and the Luma contributors (MIT), made for an
LG C5 and C6. It is not affiliated with Luma or LG.

## What it does

- **Home** shows a large clock, the date, the weather and one row of large favorites.
- **Down** shows a second row of apps. **Down** again opens the list of every app. **Up** goes back.
- **Hold OK** on an app to move it, or to add it to or remove it from either row.
- **Quiet mode** hides the icons after 30 seconds, dims the screen after a minute and moves the
  clock a few pixels every minute. The first press only wakes it.
- **Settings → Home** has the icon sizes and the Quiet mode times.
- The app switcher, quick settings, input list and remote button remapping are Luma's.

## Install

1. In Homebrew Channel, open Settings, choose **Add repository** and enter
   `https://raw.githubusercontent.com/faptaincrunch/luma-minimal/main/homebrew-repository.json`
2. Install **Luma Minimal**.
3. To open it with the Home button, install **Home Chooser** from Homebrew Channel and select
   Luma Minimal there. Home Chooser can switch back to LG Home at any time.

Use one button remapper at a time. Before setting up **Settings → Remote**, remove LG Input Hook or
turn off the remapping in the original Luma.

## Differences from Luma

Based on Luma 3.29.0, commit `0f024e574739` (see `upstream.json`). Removed: stock, crypto and Lua
widgets, What's new, guest Wi-Fi, the paired phone page, the Chinese and Korean languages and fonts,
the extra weather icon sets, the startup helper for older TVs and the built-in updater. The TV build
uses the ARMv8 instruction set and is optimized for speed. It is meant for recent TVs, not older ones.

## Build

Needs Node 22.15 or newer, pnpm, Rust with the `armv7-unknown-linux-gnueabi` target, SDL2, woff2,
fonttools, cmake, gawk and pkg-config.

```sh
pnpm install
pnpm run sdk       # once, downloads the webOS toolchain
pnpm run package   # writes homebrew/ and homebrew-repository.json
```

`pnpm run dev` shows a preview on a computer. `pnpm test` and `pnpm run check` run the tests.
To release, change the version in `package.json`, run `pnpm run version:sync` and
`pnpm run package`, and commit the result.

## License

MIT, see `license`. Artwork and fonts are listed in `assets.md` and `assets/attributions.txt`.
