# Phase 10 · Publishing on AUR

[Español](../10-aur.md)

The package is called `wacom-deck` and builds the version published on [GitHub Releases](https://github.com/Stevenjsg/wacom-deck/releases). The AUR recipe is the same one that comes with each version. On December 28, 2026 the name was free.

## Prepare

With the version already [published on GitHub](08-release.md#publish-a-version):

```bash
./packaging/aur.sh
```

The script checks that the recipe matches the project version, downloads the public archive into an empty folder, verifies the checksum and leaves `PKGBUILD` and `.SRCINFO` in `target/aur/`. It does not upload anything.

## Account and key

This is only needed once.

1. Create the account at [aur.archlinux.org/register](https://aur.archlinux.org/register). The user name is public.
2. Create a key only for AUR and give it a passphrase.

   ```bash
   ssh-keygen -t ed25519 -f ~/.ssh/aur -C aur
   ```

3. Add these lines to `~/.ssh/config`.

   ```
   Host aur.archlinux.org
       IdentityFile ~/.ssh/aur
       User aur
   ```

4. Copy the content of `~/.ssh/aur.pub` into the SSH public key field of your account. The `~/.ssh/aur` file, without an extension, is private and must not be shared.
5. Run `ssh aur@aur.archlinux.org help`. The first time, compare the fingerprint shown with those published on the AUR home page before accepting it.

## Upload

```bash
./packaging/aur.sh --push
```

The commit uses the private GitHub address, because the AUR history is public. If the recipe has not changed, nothing is uploaded.

## Maintain

For each new version, publish it on GitHub and repeat the upload. If only the recipe changes, increase `pkgrel`. Check the comments and notices on the package page.

`bash tests/aur.sh` simulates the preparation, the upload and the rejections in a temporary repository.
