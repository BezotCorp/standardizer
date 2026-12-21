# Graphical Interface

[Documentation](../../documentation/en/TOC.md) · [Français](README.fr.md)

## Role in the Project

Present repository context, effective conventions, configuration editing and contextual tool operations.

The interface must consume shared application responsibilities rather than duplicate business logic.

## Files

The following existing files locate the principal responsibilities. This is not a compliance assessment.

- [`standardizer_gui.rs`](standardizer_gui.rs) — Graphical entry point.
- [`configuration_editor.rs`](configuration_editor.rs) — Configuration editing.
- [`conventions_view.rs`](conventions_view.rs) — Convention presentation.
- [`tools_panel.rs`](tools_panel.rs) — Contextual tool management.

## Documentation

- [Graphical architecture](../../documentation/en/architecture/graphical_interface.md)
- [Configuration contract](../../documentation/en/contracts/configuration.md)
- [Tool contract](../../documentation/en/contracts/tools.md)
