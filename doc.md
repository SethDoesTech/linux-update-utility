# Linux Update Utility guide

(This is heavily AI, I do apologize. I am trying to move a bunch of private documentation
out right now and there is a lot to write. I'll clean this up at some point, or if you
want to help just fork and PR. Thanks.)

Linux Update Utility runs the package managers already installed on your Linux system.
Use the setup AppImage to install or replace the application. Use **Update System**
inside the updater to update packages from your configured repositories.

[Installation](#install-or-replace-the-app) · [Updates](#inspect-and-run-updates) ·
[Authorization](#authorization) · [Settings and removal](#settings-and-removal) ·
[Source layout](#source-layout) · [Build](#build-from-source) · [Tests](#check-the-build) ·
[Packaging](#package-appimages) · [Release checks](#release-checks) · [Troubleshooting](#troubleshooting)

## Install or replace the app

1. Download the setup AppImage for x86_64 Linux. From the download directory,
   make it executable and start it as your regular user.

   ```sh
   chmod +x LUU_Setup_Utility-x86_64.AppImage
   ./LUU_Setup_Utility-x86_64.AppImage
   ```

2. Choose **Yes, Set Up** for a first installation or **Update Existing Install**
   to replace the installed version with the one bundled in setup.
   **No, Do Nothing** exits without installing.
3. Authorize the installation. Setup adds a launcher and icon, then tries to
   open the updater as your regular user. If automatic launch fails after a
   successful installation, try the application menu or run
   `/usr/local/bin/linux-update-utility.AppImage` directly.

## Inspect and run updates

**System Info** shows the distribution, architecture, kernel, detected package
managers, and whether a saved script exists.

**Generate Script** saves a readable copy of [the update script](scripts/update-system.sh)
without running updates. Open `$XDG_DATA_HOME/linux-update-utility/update-script-output.sh`
in a text editor. The default location is
`~/.local/share/linux-update-utility/update-script-output.sh`.

The script contains all supported commands. It checks which tools are available
at runtime and runs the matching commands in this order.

| Manager | Commands | Runs as |
| --- | --- | --- |
| pacman | `pacman -Syu --noconfirm` | Administrator |
| apt | `apt update` then `apt upgrade -y` | Administrator |
| dnf | `dnf upgrade -y` | Administrator |
| Snap | `snap refresh` | Administrator |
| Flatpak | `flatpak update -y` | Current user |

**Update System runs real updates.** Several commands automatically accept changes.
The app regenerates the saved copy and runs the script embedded in the build.
Editing the saved copy will not customize an update. On a Flatpak-only system,
updates can begin immediately without an administrator prompt.

Watch the output for errors. A failed command can stop the script before later
managers run. Earlier changes can remain in effect.

## Authorization

System updates, installation, and removal use sudo. The password prompt masks
input. The GUI sends the password through standard input and clears its Rust
password buffers after use. The backend never receives the password. It stays
out of command arguments, environment variables, and saved scripts.

The app tries fingerprint authorization when sudo's PAM configuration enables
`pam_fprintd.so` and an attached reader has an enrolled finger for your account.
It checks PAM includes and uses the optional `busctl` tool to query the
[fprintd D-Bus API](https://fprint.freedesktop.org/fprintd-dev/Device.html).
If discovery fails, you can still enter a password. The app leaves PAM and
reader settings unchanged.

The masked field stays focused during scanning. Typing, pasting, using an
input method, or choosing **Use password** stops the scan and keeps your
input in the field. Canceling or closing the prompt abandons authorization.
After a failed or timed-out scan, you can enter a password. Local PAM policy
may still require a fingerprint timeout.

Sudo and PAM decide whether to grant access. The app reuses a valid sudo
credential with `sudo -n` from the same parent process. If sudo credential
caching is disabled, the app falls back to password entry.

## Settings and removal

Choose Light, Dark, Green Phosphor, Amber CRT, or Classic Blue in **Settings**.
The app reads `$XDG_CONFIG_HOME/Seth Langer/Linux Update Utility.conf` and
defaults to `~/.config/Seth Langer/Linux Update Utility.conf`. It retains the
earlier theme format and falls back to Light for unknown names.

```ini
[appearance]
theme=light
```

Choose **Settings → Uninstall Linux Update Utility**, confirm, and authorize
removal. The app preserves your settings and saved script. It removes only
these system-wide files.

| File | Installed path |
| --- | --- |
| Updater | `/usr/local/bin/linux-update-utility.AppImage` |
| Launcher | `/usr/share/applications/linux-update-utility.desktop` |
| Icon | `/usr/share/icons/hicolor/scalable/apps/linux-update-utility.svg` |

## Source layout

Keep package commands explicit and separate from the GUI. Prefer the tools
already available on the host and avoid unnecessary desktop dependencies.
Review changes to authorization, script handling, and installation paths carefully.

| Path | Responsibility |
| --- | --- |
| [src/bin](linux-updater-app/src/bin/) | Entry points for the updater, setup, and backend |
| [lib.rs](linux-updater-app/src/lib.rs) | egui windows, prompts, themes, legal notice, and worker state |
| [operations.rs](linux-updater-app/src/operations.rs) | Subprocesses, streamed output, system info, installation, and removal |
| [fingerprint.rs](linux-updater-app/src/fingerprint.rs) | Reader discovery and sudo authorization |
| [backend.rs](linux-updater-app/src/backend.rs) | Detection, validation, and script generation |
| [detect-package-managers.sh](scripts/detect-package-managers.sh) | Looks up each supported manager |
| [update-system.sh](scripts/update-system.sh) | Explicit commands compiled into the Rust application |
| [CMakeLists.txt](linux-updater-app/CMakeLists.txt) | Build and AppDir layout |
| [Cargo.toml](linux-updater-app/Cargo.toml) and [Cargo.lock](linux-updater-app/Cargo.lock) | Rust dependencies and locked versions |
| [SVG](linux-updater-app/luu-icon.svg) and [PNG](linux-updater-app/luu-icon.png) | Launcher and window icons |

### How an update runs

1. The GUI starts the `linux-update-utility` backend beside its own executable.
   The backend finds the detector two directories above the executable under
   `scripts/`. Keep this layout in development builds and AppImages.
2. The backend runs the detector with Bash and a fixed system PATH. It accepts
   known executables whose owner matches the containing directory's owner.
   Neither may be writable by group or others.
3. The GUI sets `LINUX_UPDATE_SCRIPT_OUTPUT` to a temporary path in the data
   directory. The backend writes a private file with mode `0600` and atomically
   renames it. The GUI promotes only a fresh result. If no managers are found,
   the backend can exit successfully without writing a file.
4. For an update, the GUI checks whether system commands need authorization.
   The password path groups system commands under one sudo invocation. With a
   validated sudo credential, the GUI runs the privileged phase with `sudo -n`
   and the user phase separately. Flatpak stays in the user phase.

Workers drain stdout and stderr concurrently and limit the output kept in memory.
The GUI blocks overlapping operations and defers closing during active work.
A nonzero process exit status signals failure.

### How setup finds the updater

Setup looks for `../share/linux-update-utility/payload/Linux_Update_Utility-x86_64.AppImage`
relative to its executable directory. For development it also accepts that
filename beside the setup executable. Building the executables alone does
not provide a payload.

Setup stages the payload, launcher, and icon in a private temporary directory
outside the AppImage mount so sudo can read them. It copies the updater to a
`.new` file, renames it into place, then installs the launcher and icon.
The worker cleans up staging when it finishes.

## Build from source

Run development and packaging commands from the repository root. Use Rust and
Cargo 1.88 or newer, CMake 3.16 or newer, Bash, pkg-config, and development
libraries for X11, Wayland, xkbcommon, and OpenGL. Qt is no longer required.

On Ubuntu 24.04, install Rust separately. This example includes packaging tools.

```sh
sudo apt install build-essential cmake pkg-config libx11-dev libxkbcommon-dev \
  libwayland-dev libgl1-mesa-dev libegl1-mesa-dev patchelf desktop-file-utils \
  squashfs-tools file curl wget libfuse2t64
```

On Arch Linux, the distribution Rust package is available with
`sudo pacman -S --needed rust`.

```sh
cmake -S linux-updater-app -B linux-updater-app/build
cmake --build linux-updater-app/build -j2
```

CMake runs `cargo build --locked --release`, keeps Cargo intermediates in
`linux-updater-app/build/cargo/`, and places the three executables together
in `linux-updater-app/build/`. Use this layout so the backend can find the
detector. Launch either window with its own command.

```sh
./linux-updater-app/build/linux-updater-app
./linux-updater-app/build/luu-setup-utility
```

## Check the build

```sh
cargo fmt --manifest-path linux-updater-app/Cargo.toml --check
cargo clippy --locked --manifest-path linux-updater-app/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path linux-updater-app/Cargo.toml
for script in build-appimages.sh linux-updater-app/package-*.sh scripts/*.sh; do
  bash -n "$script" || break
done
```

To check generation without running updates, use a fresh temporary directory.
The standalone backend otherwise defaults to `./scripts/update-script-output.sh`.
On a host with a supported manager, both the syntax check and comparison should pass.

```sh
(
  set -e
  work=$(mktemp -d)
  output="$work/update.sh"
  LINUX_UPDATE_SCRIPT_OUTPUT="$output" ./linux-updater-app/build/linux-update-utility
  if test -f "$output"; then
    bash -n "$output"
    cmp scripts/update-system.sh "$output"
    stat -c '%a %n' "$output"  # Expect 600
  else
    echo "No script generated. Check the detected managers above."
  fi
)
```

Keep real updates, installation, and removal out of automated smoke tests.
For backend changes, test command selection, shell quoting, file permissions,
and privilege separation.

## Package AppImages

Build official x86_64 artifacts on the oldest distribution you intend to support
using its own runtime libraries. Keep generic CPU settings. Avoid `-march=native`
and Rust `target-cpu=native` for distributed binaries. Claim compatibility only
for systems where the resulting artifacts have been tested.

### Build both images

```sh
./build-appimages.sh
```

[The combined script](build-appimages.sh) downloads linuxdeploy from its
continuous GitHub release if the local tool is missing, builds the project,
then embeds the newly packaged updater in setup. It stages both images in
temporary directories before **replacing these outputs**. Archive any copies
you want to keep first.

| Artifact | Output |
| --- | --- |
| Updater to test | `input-release/Linux_Update_Utility-x86_64.AppImage` |
| Setup to distribute | `linux-updater-app/release/LUU_Setup_Utility-x86_64.AppImage` |

### Package separately or reuse a tested updater

Start with a CMake build and an executable
`linux-updater-app/linuxdeploy-x86_64.AppImage`, or set `LINUXDEPLOY` to
the absolute path of your linuxdeploy executable. The individual scripts
refuse to overwrite existing outputs.

1. To build a new updater, run the following command and test the result.
   Skip this step if you already have a tested updater.

   ```sh
   ./linux-updater-app/package-appimage.sh linux-updater-app/build input-release
   ```

2. Put exactly one `*.AppImage` in the Git-ignored `input-release/` directory.
   Any filename works. Package it with the following command.

   ```sh
   ./linux-updater-app/package-setup-utility.sh linux-updater-app/build
   ```

   Alternatively, pass the updater path as argument two and the output
   directory as argument three. Setup embeds the supplied file unchanged
   under the canonical updater filename.

Both packagers use [package-rust-runtime.sh](linux-updater-app/package-rust-runtime.sh)
to include the X11, xkbcommon, and Wayland libraries that winit loads dynamically.
ELF dependency scanning alone misses these libraries. The host provides the
graphics drivers for the OpenGL renderer.

## Release checks

Keep `Cargo.lock` committed. Match the package version in `Cargo.toml` to the
project version in `CMakeLists.txt`. The footer in `src/lib.rs` reads
`CARGO_PKG_VERSION`. Update this guide when behavior, commands, or paths change.

### Verify the embedded updater

From the repository root, extract the payload from the finished setup image
in a fresh directory. Compare it with the exact updater you tested. For a
custom payload, change the first path to the original file.

```sh
(
  set -e
  updater="$PWD/input-release/Linux_Update_Utility-x86_64.AppImage"
  setup="$PWD/linux-updater-app/release/LUU_Setup_Utility-x86_64.AppImage"
  payload=usr/share/linux-update-utility/payload/Linux_Update_Utility-x86_64.AppImage
  work=$(mktemp -d)
  cd "$work"
  "$setup" --appimage-extract "$payload"
  cmp "$updater" "squashfs-root/$payload"
  sha256sum "$updater" "$setup"
)
```

A successful `cmp` produces no output. Record the checksums with the release.
Both temporary-directory examples leave their files available for inspection.

### Test the final artifacts

Use a disposable VM for changes to installed software. Repeat the relevant
checks on each target distribution and desktop.

- [ ] Open both windows on X11 and Wayland. Check scaling, text input,
      accessibility, the on-screen keyboard, icons, footer, and legal dialog.
- [ ] Try all five themes and restart to verify persistence. Check **System Info**
      and compare **Generate Script** with the expected commands.
- [ ] Test password cancellation, an incorrect password, a successful update,
      streamed output, launch failures, nonzero exits, repeated attempts,
      and closing the window while work is active.
- [ ] On hardware, try enrolled and unenrolled readers, successful and failed
      scans, reader removal, timeout, typing, paste, input methods, and
      cancellation. Also test password entry without a reader.
- [ ] Decline setup and verify nothing was installed. Then install, verify all
      three paths, and reopen the updater from the application menu.
- [ ] Run setup again, replace the existing installation, and verify that the
      installed updater matches the tested payload. Recheck script generation.
- [ ] Cancel removal once, then uninstall. Verify that the launcher, icon,
      and updater are gone and that user settings and data remain.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No fresh script | Check **System Info** and the detector location. An older saved copy can remain after failed generation. |
| Setup cannot find the payload | Check the [runtime layout](#how-setup-finds-the-updater). The packager reads `input-release/` at build time. |
| AppImage fails to mount | Try `APPIMAGE_EXTRACT_AND_RUN=1 ./LUU_Setup_Utility-x86_64.AppImage` from the download directory. Record whether extraction works separately from normal launch. |
| Stripping fails on newer RELR libraries | Prefix the individual packaging command with `NO_STRIP=1 APPIMAGE_EXTRACT_AND_RUN=1`. The combined script defaults to extraction and enables this stripping workaround on Arch-family hosts. |
| Window fails to open | Compare the CMake build with the packaged app on the same desktop. Check the session type, bundled runtime libraries, and host graphics drivers. |
| A package manager fails | Identify the failing command in the log. Check the host's repository configuration and package state before changing the bundle. |

When reporting a problem, include the distribution and release, desktop and
session type, kernel, CPU architecture, and the first step that failed. For
setup issues, mention whether mounting, installation, the menu icon, and
reopening the updater worked. Include relevant errors or screenshots after
redacting private repository URLs, package names, and personal details.
Never share passwords.

Linux Update Utility was created by Seth Langer and is licensed under the
GNU GPLv3. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
