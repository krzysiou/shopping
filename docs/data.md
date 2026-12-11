# Where the data comes from

Shopping uses only public pages. It needs no account and no login.

| Data | Source |
| --- | --- |
| Leaflet list | `www.biedronka.pl/pl/gazetki` |
| Leaflet page pictures | The leaflet viewer's public API (`leaflet-api.prod.biedronka.cloud`) and its image host (`images.biedronka.cloud`) |

Leaflets are the only source of products, prices and pictures. The online shop is not read.

## Reading offers

Biedronka publishes offer prices only inside leaflet pictures. Shopping reads them with Apple's on-device text recognition (Vision); nothing is sent anywhere.

One reading of a page misses or misreads small print, so `promo/ocr.rs` reads each page four ways (whole and in six overlapping tiles, each at original and double size) and `promo/merge.rs` combines them by position and agreement. This takes a few seconds a page: reading all leaflets for the first time, or again after the reader changes, takes around a quarter of an hour.

1. `promo/offers.rs` finds price badges and discount labels and pairs each with the nearest product headline. Footnotes, bullet points and captions are not accepted as names.
2. A price is checked against the regular price and discount, or the price per kilogram, when these are printed.
3. For deals on further items ("1+1 gratis", "Drugi za 5 zł") the price shown is that of one item. Some deals cover a whole range and print no price; the app then says to look in the leaflet, since the online shop publishes no prices either.
4. A deal printed twice (cover and inside page, or two leaflets) is listed once.
5. Pages headed as the online shop's ("Sklep internetowy") give no offers.

## Dates

`promo/validity.rs` gives every offer its own dates. A banner ("TYLKO W NIEDZIELĘ 6.12", "PIĄTEK - NIEDZIELA 4.12-6.12") dates everything under it, or under it in one column. A note beside an offer ("OFERTA TYLKO 30.11", "DOSTĘPNE OD 3.12") dates that offer alone. Offers with neither take the page's dates, and failing those the leaflet's. A line counts only if it holds nothing but dates and words about them, so "6.12 MIKOŁAJKI" or a list of trading Sundays dates nothing. Add a case to `tests/backend/promo/validity.rs` for a new layout.

## Pictures

`promo/photos.rs` asks Apple's on-device subject detection (macOS 14 and later) what stands out on a page, looking at the whole page and at pieces of it. `promo/offers.rs` drops finds that are mostly badge or caption text and gives each remaining photo to the closest offer. `promo/pictures.rs` cuts that part of the page into a small JPEG in `~/.shopping/pictures/`. An offer with no photo found is pictured by its tile of the page.

## Categories

Leaflets print no categories. `promo/category.rs` works one out from the words of a name, the earliest meaningful word deciding. Add a case to `tests/backend/promo/category.rs` when one is wrong.

## Layouts the reader knows

A badge (price, percentage, "2+1 gratis", "Drugi za 5 zł") is paired with the closest product name. The reader allows for crowded grids with very small names, names in capitals, "Cena za 1 szt." captions, large print on single-product pages, prices under one złoty, per-offer date banners, flavour lists, counted sizes ("20 torebek"), right-aligned names, deals on weighed goods ("5 zł za kg") and figures printed on packages, which are not deals. Each has a test in `tests/backend/promo/parse.rs`; add one when a new layout is read wrongly.

## Limits

- Which banner covers which offer is judged from positions, so an unusual layout can get an offer the wrong days. A banner or note that recognition misses leaves the offer with its page's dates.
- Text recognition sometimes misreads a digit or a word, and non-food pages are read less well than grocery pages.
- Offers can be misread, attached to the wrong headline or missed. Text printed on a package is occasionally taken for a name.
- Deals that give one product for buying another are not read.
- A picture can show a neighbouring product, part of the product or its price badge, and some offers have no clear photo on the page.
- Categories are guesses from names.
- After changing how offers are read, raise `OFFERS_VERSION` in `promo/refresh.rs`: the app rebuilds the offers from what it stored for each page on next start. After changing text recognition or photo finding, also raise `VERSION` in `promo/ocr.rs`: it then reads the page pictures again.
- Homeware, toy, alcohol and delivery-app leaflets are skipped.
- A change to the shop's pages or the leaflet design can break reading. When no leaflets are found the stored offers are kept.

## Being a polite client

Four requests at a time, only to Biedronka's hosts, with an honest `Shopping` user agent. Pages already read are not downloaded again unless text recognition changes.

## Not used

The Moja Biedronka mobile app has a private API with structured promotions. Reaching it means signing in with your phone number and posing as the official app, so Shopping does not use it.
