# Installation and maintenance

## Install or update

```sh
./scripts/install.sh --open
```

The script checks for the Xcode Command Line Tools, Node.js, Rust and MySQL, builds the app and copies it to `/Applications/Shopping.app`. Missing Node.js and Rust are downloaded into `.tooling/` inside the repository. Missing MySQL is installed with `brew install mysql`.

The app used to be called TechCart. Installing removes `/Applications/TechCart.app` and its data folder `~/.shopcart` if they are there; nothing is carried over.

`npm run app:install` does the same. `npm run app:update` pulls the latest source first.

## MySQL

Shopping does not use a system-wide MySQL service. It starts its own server from the installed `mysqld` binary:

- data in `~/.shopping/mysql`
- reachable only through the socket `~/.shopping/mysql.sock`, never over the network
- started when the app opens and stopped when it quits

You do not need `brew services start mysql`, and a server you already run is left alone. Set `SHOPPING_MYSQLD` to use a different binary.

Upgrading MySQL with Homebrew upgrades the data directory on the next start. MySQL cannot go back to an older version afterwards.

## Reset and uninstall

```sh
./scripts/install.sh --reset      # delete ~/.shopping, keep the app
./scripts/install.sh --uninstall  # delete ~/.shopping and the app
```

Neither removes MySQL; use `brew uninstall mysql` if nothing else needs it.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| "MySQL is not installed" | `brew install mysql`, then reopen Shopping. |
| "MySQL stopped while starting" | Read `~/.shopping/mysql.log`. |
| No products | Click the status in the sidebar to update, and check your connection. |
| AirDrop is not available | Turn on Wi-Fi and Bluetooth, and AirDrop on the iPhone. |
