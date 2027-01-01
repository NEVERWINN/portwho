# portwho

[![CI](https://github.com/NEVERWINN/portwho/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/NEVERWINN/portwho/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Find the process behind a local TCP listener or UDP binding. One command shows the executable, its parent and the address it bound to.

```console
$ portwho 3000
PORT   PROTO  ADDRESS               PID  PROCESS
3000   TCP    127.0.0.1            8420  node
       Path    /usr/bin/node
       Parent  npm (8312)
```

A server reports `EADDRINUSE`? Check the address as well as the PID. A listener on `0.0.0.0` binds every local IPv4 interface, while `127.0.0.1` is loopback only.

## Install

With stable Rust and a native linker installed, run:

```sh
cargo install --locked --git https://github.com/NEVERWINN/portwho.git
portwho --version
```

From a local checkout, use `cargo install --locked --path .`. For prebuilt binaries, check [GitHub Releases](https://github.com/NEVERWINN/portwho/releases). On Windows, run `.\portwho.exe 3000` from the extracted folder.

## Usage

Use `portwho --pid 8420` to list sockets owned by a single process. Combine it with a port, protocol or watch mode, for example `portwho --pid 8420 -p tcp -w`. Sockets without a visible PID are excluded when filtering.

| Command | Result |
| --- | --- |
| `portwho` or `portwho --all` | List TCP listeners and UDP bindings, ordered by local port |
| `portwho 8080 -p tcp` | Show listeners on TCP port 8080 with process details |
| `portwho -p udp` | Show UDP sockets with a local port |
| `portwho 3000 --watch` | Refresh the view every second until Ctrl+C |
| `portwho 3000 -wj` | Stream one JSON array per line, including empty snapshots |

Port numbers range from 1 to 65535. Use `--help` for the full option list.

TCP labels appear in cyan and UDP labels in yellow on interactive terminals. The default`--color auto` respects `NO_COLOR` and `TERM=dumb`. Use `--color never` to disable colors or `--color always` to preserve them in a pipe. JSON stays plain.

### Scripting

```powershell
.\portwho.exe 3000 --json | ConvertFrom-Json | Select-Object pid, process, path
```

```sh
portwho --json | jq '.[] | select(.address == "0.0.0.0")'
```

Example record in a snapshot:

```json
[
  {
    "port": 3000,
    "protocol": "tcp",
    "address": "127.0.0.1",
    "pid": 8420,
    "process": "node",
    "path": "/usr/bin/node",
    "parent_pid": 8312,
    "parent": "npm"
  }
]
```

Unavailable process fields are `null`. Each distinct address, port, protocol and PID combination gets its own row. Review paths before sharing output.

| Exit | Meaning |
| --- | --- |
| 0 | At least one match |
| 1 | No visible matches (`[]` in JSON mode) |
| 2 | Invalid arguments |
| 3 | Socket query or output error |

Watch mode continues through empty snapshots.

## How it works

[netstat2](https://crates.io/crates/netstat2) reads OS socket tables. portwho filters by local port and protocol, drops non-listening TCP connections and looks up owners with [sysinfo](https://crates.io/crates/sysinfo). It makes no connection attempts and never stops processes.

- UDP has no listen state. Outgoing UDP clients with a bound local port can appear.
- Socket and process snapshots happen separately. A process may exit or its PID may be reused between reads.
- Permissions and network namespaces affect visibility. An empty result cannot guarantee a future bind will succeed.
- Target platforms are Windows, Linux and macOS. CI runs native tests on each.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for local checks and the release process. Changes are recorded in the [changelog](CHANGELOG.md).

## License

[MIT](LICENSE)
