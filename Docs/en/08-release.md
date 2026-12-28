# Phase 8 · Wacom Deck 1.0.0-rc.4

[Español](../08-entrega.md)

This candidate makes it possible to test recovery after suspend and to extend validation to other tablets. The PTH-660 over USB is the reference model. The other readers are still being tested. The version needs Linux, Hyprland and Quickshell. A recipe for x86_64 is included for Arch.

## Clean installation

Choose one way. A previous installation in `~/.local` and the units in the user directory may take priority over a system installation. To update that installation use the [user installer](../../README.md#user-service).

### Local package

From the `target/dist` folder of the local build run the following.

```bash
sha256sum -c SHA256SUMS
sudo pacman -U ./wacom-deck-1.0.0rc4-1-x86_64.pkg.tar.zst
```

### Building with the release recipe

Download `wacom-deck-1.0.0rc4.tar.gz`, `PKGBUILD` and `SHA256SUMS.public` into the same folder. With the base-devel tools installed, review the recipe and build without sudo.

```bash
sha256sum -c SHA256SUMS.public
makepkg -si
```

### First run of the package

Reconnect the tablet to apply the udev permissions. An old rule with the same name in `/etc/udev/rules.d` takes priority over the one in the package. Check the profiles and start the services from the Hyprland session.

```bash
wacom-deck init
wacom-deck devices
systemctl --user daemon-reload
systemctl --user enable --now wacom-deck.service wacom-deck-panel.service
wacom-deck status
wacom-deck edit
```

`init` keeps existing settings and only adds the Krita profile if the profile folder is empty. It writes the initial files in the active [language](../../README.md#language). A clean installation starts in observation mode. You can see the map without configuring a shortcut emitter.

If you do not use the previous emitter and already have session permission on `/dev/uinput`, check that no other program emits the same shortcuts. To enable the native output create the empty file `${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/native` and restart `wacom-deck.service`. Remove the marker and restart to go back to observation. Experimental models also need the [authorization per model](06-models.md). If you use the old Python script follow the [migration](../../README.md#pth-660-shortcut-emitter).

## Verification and rollback

1. Run `wacom-deck preview` and `wacom-deck preview --ring` with the Krita profile.
2. Switch between Krita and another application. Check the map, the pen and disconnecting the pad, also with a button pressed.
3. Follow the [suspend test](INCIDENTS.md#inc-016) without closing Krita. At the next startup check [INC-017](INCIDENTS.md#inc-017).
4. Before uninstalling, undo in the editor the Krita settings you want to revert. To remove the package use `systemctl --user disable --now wacom-deck-panel.service wacom-deck.service` and `sudo pacman -R wacom-deck`. The profiles are kept.

## Prepare a release

From a Git clone, `./packaging/release.sh` builds HEAD in a temporary directory with makepkg and Cargo without downloads. It also accepts a revision. It generates the source archive, the recipe with the SHA-256 checksum, the package and the manifest in `target/dist/`. It checks the binaries and the panel paths in an extracted installation. The `packaging/PKGBUILD.in` file is the recipe template.

## Publish a version

Update the version in the three `Cargo.toml` files, `Cargo.lock` and `packaging/PKGBUILD.in`, and write what is new in `packaging/release-notes.md`. After the commit, create the tag, generate the files and publish with an authenticated gh session with write access.

```bash
git tag -a v1.0.0-rc.4 -m 'Wacom Deck 1.0.0-rc.4'
./packaging/release.sh v1.0.0-rc.4
./packaging/publish.sh Stevenjsg/wacom-deck
```

The script checks the account, the visibility and the checksums. The content of `main` on GitHub must match a local revision. Only the later commits are added on top, one by one, with the private GitHub email address. That is why the local and public identifiers differ. If `main` has unrelated changes or the tag already exists, nothing is published. `-rc` versions are marked as pre-releases. Afterwards [AUR](10-aur.md) can be updated.

The public release distributes the code and the verifiable recipe. The binary created on the development machine is kept for local use because its Arch metadata includes the package inventory of that machine.
