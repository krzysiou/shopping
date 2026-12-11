# Development

```sh
npm install
npm run dev          # app with hot reload
npm run check        # typecheck, lint, tests
npm run lint:fix
npm run format:rust
npm run icons        # after changing src/resources/icon.svg
```

Use a separate data folder so development does not touch your lists:

```sh
SHOPPING_HOME=/tmp/shopping-dev npm run dev
```

Keep the path short: Unix socket names are limited to about 100 bytes.

Rust tests live in `tests/backend/`, frontend tests in `tests/frontend/`. The database test starts a real MySQL server in a temporary folder, so `mysqld` must be installed. Fixtures are synthetic.
