# Strata Source File Associations

Strata source files use the `.str` extension and the `text/x-strata` content type.

## Git

The repository-level `.gitattributes` file treats `*.str` as text and normalizes line endings to LF:

```gitattributes
*.str text eol=lf
```

## VS Code Compatible Editors

The repository includes a minimal VS Code language contribution in `tools/vscode-strata/`. It registers:

- language id: `strata`
- extension: `.str`
- MIME type: `text/x-strata`
- line and block comments
- bracket pairing
- basic TextMate syntax highlighting for the current prototype source surface

For extension-development use:

```sh
code --extensionDevelopmentPath="$PWD/tools/vscode-strata" "$PWD"
```

For a persistent local install without packaging a VSIX:

```sh
mkdir -p "$HOME/.vscode/extensions"
ln -sfn "$PWD/tools/vscode-strata" "$HOME/.vscode/extensions/strata-language-0.1.0"
```

Reload VS Code after creating or updating the symlink.

## Linux MIME Database

The shared-mime-info file at `tools/mime/strata.xml` maps `*.str` to `text/x-strata`.

Install it for the current user with:

```sh
xdg-mime install --mode user tools/mime/strata.xml
update-mime-database "$HOME/.local/share/mime"
```

Verify with:

```sh
xdg-mime query filetype milestones/corpus/prototype-2/positive/parser.accept.local.roundtrip.str
```

The expected result is `text/x-strata`.

## Platform Installer Status

macOS and Windows file associations are intentionally not registered by this repository yet. Those should be added through a future editor package, CLI installer, or language server distribution so the association is owned by an installed application rather than by ad hoc user-level state.
