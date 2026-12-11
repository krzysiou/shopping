# Shopping

A desktop app for grocery shopping lists for the Biedronka chain in Poland. Browse what the current leaflets offer, build a list, and send it to your iPhone with AirDrop.

Built with Tauri 2 (Rust), React 19, TypeScript, styled-components and MySQL. macOS only.

## Features

- **Products** on offer in the [current leaflets](https://www.biedronka.pl/pl/gazetki), the offers of the physical shops, with prices and pictures read on your Mac from the leaflet pages. Search and categories included.
- **Leaflets** page by page, with every product on a page clickable.
- **Shopping lists** with quantities, notes, tick-off, grouping by category and copies for the next trip.
- **AirDrop** a list to your iPhone as a text file, copy it, or save it.
- Light and dark themes, eight color schemes, font and density options, a sidebar you can hide.
- English and Polish interface.

## Install

You need macOS 14+, [Homebrew](https://brew.sh) (for MySQL), Node 22.12+ and Rust 1.88+.

```sh
cd techcart
./scripts/install.sh --open
```

The script builds the app and installs it to `/Applications/Shopping.app`. Run it again to update. Your data stays in `~/.shopping`. See [docs/installation.md](docs/installation.md).

## Documentation

- [Installation and maintenance](docs/installation.md)
- [Using the app](docs/usage.md)
- [Where the products come from](docs/data.md)
- [Architecture and data storage](docs/architecture.md)
- [Development](docs/development.md)

## Good to know

- Offers and prices are read automatically from pictures, so some are wrong or missing. Check the leaflet page before relying on a price.
- Only products in a leaflet are listed. Anything else can be typed onto a list.
- Shopping is a personal tool, not affiliated with or endorsed by Biedronka.
