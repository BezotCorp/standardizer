# Standardizer

[Français](README.fr.md)

Standardizer assesses and corrects the technical conformance of Git repositories. It applies shared development
conventions, integrates native ecosystem tools and coordinates recoverable corrections with repository protections.

## Installation

```sh
cargo install standardizer --locked
```

Standardizer requires Git and the external formatting tools applicable to the files being processed.

Precompiled releases are available from the [GitHub releases page](https://github.com/BezotCorp/standardizer/releases) .

## Usage

```sh
standardizer check
standardizer fix
standardizer resume
```

- `check` assesses conformance without correcting the repository.
- `fix` protects local Standardizer data, recovers interrupted work and applies applicable corrections.
- `resume` recovers an interrupted correction.

**After an interruption, run `standardizer resume` before modifying the repository again.**

Do not modify the repository while `fix` or `resume` is running.

Standardizer must preserve the applicable repository protections. Successful correction does not necessarily mean that
the working tree is clean.

## Configuration

Standardizer distinguishes shared team conventions from local developer preferences.

- `.standardizer/team.json` — Shared conventions and applicable policies.
- `.standardizer/dev.json` — Local versioning preferences.

Both files are optional. Rust conventions belong exclusively to the team configuration.

## Tool Management

```sh
standardizer tools
standardizer tools status
```

Tool management supports contextual discovery and explicit installation operations. External tools remain responsible
for their own transformations.

## Project Structure

- [`src/`](src/README.md) — Production implementation.
- [`tests/`](tests/) — Integration tests.
- [`scripts/`](scripts/) — Development and validation scripts.
- [`documentation/`](documentation/README.md) — Product documentation and historical records.

## Development

Initialize the development environment with:

```sh
./scripts/local/bootstrap.sh
```

Development prerequisites, integration tests and package preparation are described in the
[implementation reference](documentation/en/implementation_reference.md) .

The integration tests use the published
[`standardizer-prepare-test-repository`](https://github.com/BezotCorp/standardizer-prepare-test-repository) .

## Documentation

- [English documentation](documentation/en/TOC.md)
- [Documentation française](documentation/fr/TOC.md)
- [Functional contracts](documentation/en/contracts/README.md)
- [Target architecture](documentation/en/architecture/README.md)
- [Open decisions](documentation/en/open_decisions.md)

The contracts and target architecture describe the intended product. They are not a claim that every corresponding
behavior has already been implemented or verified.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) .
