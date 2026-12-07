# gakumas-fast-launcher

[![Release](https://github.com/iwaDev3/gakumas-fast-launcher/actions/workflows/release.yml/badge.svg)](https://github.com/iwaDev3/gakumas-fast-launcher/actions/workflows/release.yml)

## **English** | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)


A lightweight Windows launcher for **Gakuen Idolmaster (Gakumas)** on DMM GAME PLAYER.

`gkms_fl` uses your existing DMM GAME PLAYER login session to launch the game directly, without requiring you to manually start the DMM client beforehand.

**Small binary size · Optional HTTP/SOCKS5 proxy · Written in Rust**

Release binaries are built automatically by GitHub Actions and include GitHub Artifact Attestations for build provenance verification.

## Features

* Launch Gakuen Idolmaster without manually starting DMM GAME PLAYER beforehand
* Reuse the existing DMM GAME PLAYER login session
* Report the installed DMM GAME PLAYER version to the launch API
* Optional HTTP or SOCKS5h proxy for the DMM launch API
* Automatically locate a standard DMM GAME PLAYER installation
* Show actionable error dialogs when something goes wrong, in English, Chinese, or Japanese depending on the Windows display language
* Offer to open the official DMM GAME PLAYER when an update or re-login is required
* No background service or installer required

## Requirements

* Windows
* DMM GAME PLAYER installed in the default folder, or `dmm_path` configured
* Signed in to DMM GAME PLAYER
* Gakuen Idolmaster installed and up to date

## Usage

1. Place `gkms_fl.exe` in a writable directory.
2. Optionally, copy [`example_cfg.toml`](example_cfg.toml) to `config.toml` in the same directory.
3. Run `gkms_fl.exe`.

No configuration file is required in Japan.

If `config.toml` is missing, or if `dmm_proxy` / `dmm_path` are omitted, the launcher will:

* connect to DMM directly;
* look for `DMMGamePlayer.exe` in the default `%PROGRAMFILES%` installation path;
* report the installed DMM GAME PLAYER version to the launch API.

If the game cannot be launched directly, an error dialog will explain the problem. When appropriate, the dialog provides an option to open the official DMM GAME PLAYER, for example when the game needs an update or your DMM session needs to be refreshed.

## Scope and Limitations

`gkms_fl` is intentionally limited to launching an already installed and playable game (Gakumas).

It does **not**:

* download or install game updates;
* update DMM GAME PLAYER;
* refresh expired DMM login sessions;
* replace the official DMM GAME PLAYER for account management;
* launch DRM-protected titles that require the official client.

When one of these operations is required, open the official DMM GAME PLAYER and handle them manually.

## Risk Notice

**DMM account:** `gkms_fl` sends launch requests to DMM directly instead of going through the official DMM GAME PLAYER. DMM does not officially support this, and its requests are not identical to the official client's. There is no guarantee that your DMM account carries **zero risk**: DMM may change its checks at any time and could restrict or lock accounts it considers suspicious.

**Gakumas game account:** `gkms_fl` only starts the game with the same launch parameters DMM issues to the official client. It does not modify game files, read or alter game memory, or communicate with the game servers. In theory, your Gakuen Idolmaster game account and save data are not affected in any way.

Use `gkms_fl` at your own risk.

## Configuration

Example `config.toml`:

```toml
dmm_proxy = "socks5h://127.0.0.1:20808"
dmm_path = "C:\\Program Files\\DMMGamePlayer\\DMMGamePlayer.exe"
```

### `dmm_proxy`

Optional proxy used **only for the DMM game launch API** at:

```text
apidgp-gameplayer.games.dmm.com
```

Supported schemes:

```text
http://
socks5h://
```

Example:

```toml
dmm_proxy = "socks5h://127.0.0.1:20808"
```

Leave it empty or omit it entirely to connect directly.

### `dmm_path`

Optional path to either:

* `DMMGamePlayer.exe`, or
* the directory containing `DMMGamePlayer.exe`.

Example:

```toml
dmm_path = "C:\\Program Files\\DMMGamePlayer\\DMMGamePlayer.exe"
```

Leave it empty or omit it to use the default installation path under `%PROGRAMFILES%`.

`gkms_fl` also reads the installed DMM GAME PLAYER version from this executable. If DMM GAME PLAYER is installed in a custom folder, set `dmm_path` so the correct version is reported to DMM.

### DMM GAME PLAYER version

`gkms_fl` reads the version from `DMMGamePlayer.exe` and reports it to the launch API. No setting is required.

If the executable or its version resource cannot be read, `gkms_fl` falls back to the built-in version compiled into this release. The fallback follows `gkms_fl` releases, so it can be older than the installed DMM GAME PLAYER. The launcher log records which version was used:

```text
dmm client_version 5.5.28 from C:\Program Files\DMMGamePlayer\DMMGamePlayer.exe
dmm client_version 5.5.28 (fallback: DMMGamePlayer.exe not found)
```

DMM rejects clients older than the version it requires (`result_code` 912). If that happens, open DMM GAME PLAYER and let it update. If DMM GAME PLAYER is installed in a custom folder, also set `dmm_path` so `gkms_fl` can read the updated version.

## Acknowledgements

This project was heavily inspired by [DMMGamePlayerFastLauncher](https://github.com/fa0311/DMMGamePlayerFastLauncher) by fa0311.

The launcher has been reimplemented in Rust with additional changes and features. The original project is distributed under the MIT License.

## License

This project is licensed under the MIT License. See [`LICENSE`](LICENSE) for details.

## Disclaimer

This is an unofficial community project and is not affiliated with, endorsed by, or maintained by DMM.com or Bandai Namco Entertainment.
