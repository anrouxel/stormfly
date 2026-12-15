# Stormfly

## Build release

Build an optimized release binary with:

```sh
cargo build --release
```

The binary is written to `target/release/stormfly`.

## Launch at login

Stormfly can register itself to start automatically when the current user logs in:

```sh
stormfly autostart enable
stormfly autostart status
stormfly autostart disable
```

On Windows, this uses the current user's `Run` registry key and does not require
administrator privileges. On Linux, it creates or removes a systemd user
service in `~/.config/systemd/user/Stormfly.service` (requires `systemctl
--user`).

On Windows, Stormfly reads the PAC URL from the current user's Windows Internet
proxy settings and refreshes the system configuration when it changes. On
Linux, set `WSL_PAC_URL` to the PAC URL. For autostart, make sure this variable
is available in the user's login environment; with systemd, import it into the
user manager, for example with `systemctl --user import-environment
WSL_PAC_URL` after setting it.