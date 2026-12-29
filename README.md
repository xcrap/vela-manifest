# Vela Manifest

## Workspace checkout

This repository is pinned at `apps/vela-manifest` in the [Vela workspace](https://github.com/xcrap/vela). Build and test from the workspace root so the compiler and shared fixtures match.

```sh
git clone --recurse-submodules https://github.com/xcrap/vela.git
cd vela
git -C apps/vela-manifest switch -c my-change
```

For an existing workspace, run `git submodule update --init --recursive` before starting work. Commit changes inside this repository first, then update the workspace pin when the integration tests pass.

Read the final package name and version from a JSON document.

From the Vela workspace root, run the supplied example.

```sh
./vela run apps/vela-manifest/main.vel -- apps/vela-manifest/sample.json
```

See the [comparison harness](https://github.com/xcrap/vela/blob/main/apps/README.md) for matching inputs and verification.

## License

Vela Manifest is available under the [MIT License](LICENSE).
