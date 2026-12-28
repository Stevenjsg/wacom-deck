#!/usr/bin/env bash
# Publica la etiqueta de la versión actual. No hereda los remotos del directorio.
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${1:?Indica usuario/wacom-deck}
[[ $repo =~ ^[A-Za-z0-9-]+/wacom-deck$ ]]
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' crates/cli/Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$ ]]
tag=v$version
ref=refs/tags/$tag
rev=$(git rev-parse --verify "$ref^{commit}")
arch=${version/-rc./rc}
dir=$PWD/target/dist
src=wacom-deck-$arch.tar.gz
notes=$PWD/packaging/release-notes.md
[[ $(head -1 "$notes") == "# Wacom Deck $version" ]] || {
    echo "Faltan las novedades de $version en packaging/release-notes.md." >&2
    exit 1
}
expected=$(git archive --prefix="wacom-deck-$arch/" --format=tar "$rev" | gzip -n | sha256sum)
[[ ${expected%% *} == "$(sha256sum "$dir/$src" | cut -d' ' -f1)" ]]
# Comprobar todo antes de subir: una etiqueta publicada no se puede repetir.
(cd "$dir" && sha256sum -c SHA256SUMS && sha256sum -c SHA256SUMS.public)
export GH_HOST=github.com
owner=$(gh api user --jq .login)
[[ $repo == "$owner/wacom-deck" ]]
[[ $(gh repo view "$repo" --json visibility --jq .visibility) == PUBLIC ]]
# Los commits de trabajo se publican con la dirección privada de GitHub.
email=$(gh api user --jq '"\(.id)+\(.login)@users.noreply.github.com"')
[[ $email =~ ^[0-9]+\+[A-Za-z0-9-]+@users\.noreply\.github\.com$ ]]
url="https://github.com/$repo.git"
github_git() {
    git -c credential.helper= -c 'credential.helper=!gh auth git-credential' "$@"
}
if [[ -n $(github_git ls-remote "$url" "$ref") ]]; then
    echo "$tag ya está publicada." >&2
    exit 1
fi
github_git fetch --no-tags "$url" refs/heads/main
head=$(git rev-parse FETCH_HEAD)
# Los identificadores locales y públicos difieren. El contenido de main debe
# coincidir con una revisión local para añadir encima solo los commits nuevos.
tree=$(git rev-parse "$head^{tree}")
base=$(git log --first-parent --format='%H %T' "$rev" | awk -v t="$tree" '$2 == t && !n++ {print $1}')
if [[ -z $base ]]; then
    echo 'main contiene cambios adicionales. Revisa las diferencias antes de publicar.' >&2
    exit 1
fi
new=$head
while read -r commit; do
    [[ -n $commit ]] || continue
    date=$(git show -s --format=%aI "$commit")
    name=$(git show -s --format=%an "$commit")
    new=$(git show -s --format=%B "$commit" |
        GIT_AUTHOR_NAME=$name GIT_AUTHOR_EMAIL=$email GIT_AUTHOR_DATE=$date \
        GIT_COMMITTER_NAME=$name GIT_COMMITTER_EMAIL=$email GIT_COMMITTER_DATE=$date \
        git commit-tree "$commit^{tree}" -p "$new")
done < <(git rev-list --first-parent --reverse "$base..$rev")
git diff --quiet "$new" "$rev"
github_git push --atomic "$url" "$new:refs/heads/main" "$new:$ref"
# .BUILDINFO del paquete local enumera los paquetes del equipo de compilación.
# La entrega pública solo incluye el código y la receta con suma verificada.
cd "$dir"
kind=(--latest)
if [[ $version == *-rc.* ]]; then kind=(--prerelease); fi
gh release create "$tag" --repo "$repo" --verify-tag "${kind[@]}" --title "Wacom Deck $tag" \
    --notes-file <(tail -n +3 "$notes") "$src" PKGBUILD SHA256SUMS.public
