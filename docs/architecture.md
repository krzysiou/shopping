# Architecture and data storage

```
React (src/)  ── invoke ──▶  Tauri commands (src-tauri/src/commands/)
                                 │
             promo/  lists/  share/  storage/
                                 │
                         private mysqld ── ~/.shopping/mysql
```

| Folder | Contents |
| --- | --- |
| `promo/` | Downloading leaflets, text recognition, offer reading, product pictures and categories |
| `lists/` | Shopping lists and their text export |
| `share/` | AirDrop through AppKit |
| `storage/` | Data folder, MySQL server lifecycle, schema, settings |

## Data folder

| Path | Contents |
| --- | --- |
| `~/.shopping/mysql/` | MySQL data |
| `~/.shopping/mysql.log` | Server log |
| `~/.shopping/pictures/` | Product pictures cut from leaflet pages |
| `~/.shopping/shared/` | Lists written out for AirDrop |

The folder is readable by your user only, because the socket inside accepts the database's `root` user without a password. `SHOPPING_HOME` moves it.

## Tables

`leaflets`, `leaflet_pages` (with the recognized text and photo boxes), `leaflet_offers`, `offer_pictures`, `lists`, `list_items`, `settings`.

Items added from a leaflet keep their price, picture and dates, so they stay readable after the leaflet is gone. The window shows pictures through the app's own `picture://` protocol, which serves only files from the pictures folder.
