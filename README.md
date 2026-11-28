<h1 align="center">Docker Desktop Business - Container Development Platform on Windows 10/11</h1>

<p align="center"><i>Docker Desktop Business packages the Docker Engine, Compose, and Kubernetes into a single signed desktop application for Windows developers. This page documents requirements, configuration paths, CLI flags, shortcuts, and known issues for administrators and power users deploying it across engineering teams.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Docker Desktop Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sotoamira.github.io/docker-desktop-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Docker Desktop Business is the commercially licensed edition of Docker Desktop, adding centralized administration, enforced sign-in, and usage reporting on top of the standard container toolchain. It runs Linux containers through a managed WSL 2 or Hyper-V backend on Windows 10/11.

### What It Does

It builds images from Dockerfiles, runs multi-container stacks defined in Compose files, and provides a local Kubernetes cluster for pre-deployment testing. The Dashboard surfaces running containers, images, volumes, and logs from one window.

### Who It Is For

Development teams and platform engineers who need a supported, license-compliant Docker runtime on corporate Windows machines. Administrators use the Business tier for SSO enforcement, image access management, and seat tracking.

### What Ships in the Build

The installer bundles the Docker Engine, Docker CLI, Docker Compose v2, Kubernetes (optional), BuildKit builder, and the `com.docker.cli` helper. The Business license also unlocks the `docker desktop` management subcommands and admin console integration.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit 21H2 (build 19044) | Windows 11 22H2 or later |
| CPU | 64-bit, SLAT-capable, 4 cores | 8 cores with virtualization enabled in UEFI |
| RAM | 4 GB | 16 GB or more |
| Display | 1280x800 | 1920x1080 |
| Storage | 10 GB free on system drive | 40 GB SSD, with image cache on a separate volume |
| Backend | WSL 2 with kernel 5.10.16+ | WSL 2 with `wsl --update` current |

## Key Features

* **Managed WSL 2 backend** , runs the Linux engine inside a dedicated `docker-desktop` distro with automatic kernel updates.
* **Compose v2 orchestration** , brings up multi-service stacks from `compose.yaml` using the `docker compose` plugin.
* **Built-in Kubernetes** , enables a single-node cluster from Settings without installing kubeadm manually.
* **Business admin controls** , enforces sign-in, image access management, and registry policies via the Docker Admin Console.
* **BuildKit builder** , caches layers and executes multi-stage builds with `docker buildx`.
* **Port and volume forwarding** , publishes container ports to localhost and maps host folders into containers.
* **Resource tuner** , allocates CPU, memory, and swap to the VM from Settings, Resources.
* **Diagnostic bundle export** , collects logs and system state for support tickets from the Troubleshoot panel.

## Configuration

### Configuration files and folders

| Path | Purpose |
|---|---|
| `%APPDATA%\Docker\settings-store.json` | Primary settings file for the Dashboard and engine allocation |
| `%APPDATA%\Docker\daemon.json` | Daemon configuration (registries, proxies, insecure registries) |
| `%APPDATA%\Docker\config.json` | Registry credentials and CLI auth contexts |
| `%LOCALAPPDATA%\Docker\log\vm\` | Engine and VM logs used for diagnostics |
| `%PROGRAMDATA%\DockerDesktop\` | Machine-wide install data and admin policy files |
| `%USERPROFILE%\.docker\contexts\` | Named Docker contexts (remote hosts, TLS endpoints) |

### Key settings

| Setting | Default | Notes |
|---|---|---|
| Start Docker Desktop on login | Enabled | Toggle under Settings, General |
| Use WSL 2 based engine | Enabled | Requires virtualization; falls back to Hyper-V if disabled |
| Kubernetes cluster | Disabled | Enables `kubectl` against `docker-desktop` context |
| Update channel | Stable | Switch to Edge for pre-release engine builds |
| Resource allocation (CPU/RAM) | Host-dependent | Adjust under Settings, Resources |
| Send usage statistics | Enabled | Governed centrally by admin policy in Business tier |
| Expose daemon on `tcp://localhost:2375` | Disabled | Enable only for local tooling that needs the socket |

## Backend Comparison

| Backend | Container startup (cold, avg) | Idle memory | GPU passthrough | Best for |
|---|---|---|---|---|
| WSL 2 | ~2.1 s | ~1.4 GB | Yes (WSL GPU) | Default on Windows 11, Linux containers |
| Hyper-V | ~3.8 s | ~2.2 GB | No | Windows 10 hosts without WSL 2 |
| WSL 2 + Kubernetes | ~4.5 s | ~2.6 GB | Yes | Local cluster testing |
| Remote context (ssh) | Network-bound | < 200 MB local | Host-dependent | Offloading builds to a Linux server |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open Dashboard | `Ctrl` + `Shift` + `D` (from tray) |
| Focus search (images, containers) | `Ctrl` + `K` |
| Open terminal into running container | `Ctrl` + `Shift` + `T` |
| Toggle dark/light theme | `Ctrl` + `Shift` + `L` |
| Refresh container list | `F5` |
| Copy container ID to clipboard | `Ctrl` + `C` on selected row |
| Open Settings | `Ctrl` + `,` |
| Start/stop selected container | `Ctrl` + `Enter` |
| Quit Docker Desktop | `Ctrl` + `Q` |
| Open Troubleshoot panel | `Ctrl` + `Shift` + `X` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--version` | none | Print the Docker CLI version |
| `-H` | `tcp://host:port` or `npipe:////./pipe/docker_engine` | Override the daemon endpoint |
| `--context` | context name | Select a named Docker context |
| `--config` | directory | Point to an alternate config folder |
| `-D` / `--debug` | none | Enable debug output for troubleshooting |
| `--log-level` | `debug`, `info`, `warn`, `error` | Set CLI log verbosity |
| `docker desktop start` | none | Launch the Docker Desktop engine |
| `docker desktop stop` | none | Shut down the engine and VM |

```bash
docker --context desktop-linux -H npipe:////./pipe/docker_engine --log-level debug ps -a
```

| Exit Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Generic CLI or daemon error |
| 125 | Docker daemon returned an error |
| 126 | Command invoked cannot execute |
| 127 | Command not found in image |

## Troubleshooting

### Docker Desktop fails to start with "WSL 2 installation is incomplete"

The engine cannot launch because the WSL 2 kernel or virtual machine platform is missing or outdated.

1. Run `wsl --update` in an elevated PowerShell session.
2. Confirm `wsl --status` reports WSL 2 as the default version.
3. Enable the "Virtual Machine Platform" and "Windows Subsystem for Linux" optional features.
4. Reboot, then start Docker Desktop and check the Dashboard status badge.

### Containers cannot reach the internet or pull images

Builds and pulls time out, often due to corporate proxy or DNS settings not propagated to the WSL 2 VM.

1. Open Settings, Resources, Proxies and enter the HTTP/HTTPS proxy URLs.
2. Add corporate CA certificates under `%PROGRAMDATA%\DockerDesktop\certs\`.
3. Restart Docker Desktop so the `docker-desktop` distro reloads the proxy config.
4. Verify with `docker run --rm curlimages/curl -I https://registry-1.docker.io`.

### High memory usage or system slowdown

The WSL 2 VM reserves RAM beyond what containers need, starving the host.

1. Open Settings, Resources and cap CPU and memory to realistic values (for example 4 CPUs, 8 GB).
2. Create `%USERPROFILE%\.wslconfig` with a `[wsl2]` section limiting `memory` and `processors`.
3. Run `wsl --shutdown` to apply the new `.wslconfig`, then relaunch.
4. Remove unused images with `docker system prune` to reclaim disk and page cache.

### Port bindings fail with "address already in use"

A container cannot publish a port because another process, or a previous container, holds it.

1. Run `netstat -ano | findstr :<port>` to identify the owning PID.
2. Stop the conflicting process or choose a different host port in the run command.
3. Remove stale containers with `docker rm -f <container>` before re-publishing.
4. Verify WSL 2 port forwarding with `docker port <container>`.

## FAQ

### Does Docker Desktop Business require a paid subscription for every developer?

Yes. Each active user seat needs a Docker Business subscription, though the engine itself runs locally without measuring container counts. Administrators manage seats through the Docker Admin Console.

### Can I run Windows containers and Linux containers at the same time?

No. The engine switches between the Linux container mode (WSL 2 or Hyper-V) and Windows container mode via the tray menu, and each switch restarts the daemon. Plan builds accordingly rather than expecting simultaneous modes.

### How does the Business tier enforce sign-in on a developer machine?

Admins configure required sign-in through the Admin Console, after which Docker Desktop blocks engine startup until the user authenticates. This is enforced via the `com.docker.admin` policy file under `%PROGRAMDATA%\DockerDesktop\`.

## Notes

Docker, Docker Desktop, and the Docker logo are trademarks of Docker, Inc. This page documents the Windows 10/11 Business edition for administrative reference and is not affiliated with or endorsed by Docker, Inc.