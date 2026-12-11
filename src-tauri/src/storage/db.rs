use std::path::Path;

use anyhow::{Context, Result};
use mysql::{prelude::Queryable, OptsBuilder, Pool, PooledConn};

pub const DATABASE: &str = "shopping";

/// Each migration is a list of statements. MySQL commits DDL on its own, so a
/// statement must be safe to run again if a migration was interrupted.
const MIGRATIONS: &[&[&str]] = &[
    &[
        "CREATE TABLE IF NOT EXISTS settings (
        name   VARCHAR(64) PRIMARY KEY,
        value  TEXT NOT NULL
    )",
        "CREATE TABLE IF NOT EXISTS products (
        sku           VARCHAR(20) PRIMARY KEY,
        name          VARCHAR(300) NOT NULL,
        brand         VARCHAR(120) NOT NULL DEFAULT '',
        category      VARCHAR(120) NOT NULL DEFAULT '',
        subcategory   VARCHAR(160) NOT NULL DEFAULT '',
        size_label    VARCHAR(40) NOT NULL DEFAULT '',
        image_url     VARCHAR(700) NOT NULL DEFAULT '',
        url           VARCHAR(500) NOT NULL,
        search_text   VARCHAR(800) NOT NULL,
        online_promo  BOOLEAN NOT NULL DEFAULT FALSE,
        active        BOOLEAN NOT NULL DEFAULT TRUE,
        INDEX products_category (category)
    )",
        "CREATE TABLE IF NOT EXISTS leaflets (
        uuid        CHAR(36) PRIMARY KEY,
        title       VARCHAR(200) NOT NULL,
        url         VARCHAR(500) NOT NULL,
        valid_from  CHAR(10),
        valid_to    CHAR(10),
        position    INT NOT NULL
    )",
        "CREATE TABLE IF NOT EXISTS leaflet_pages (
        leaflet_uuid  CHAR(36) NOT NULL,
        page          INT NOT NULL,
        image_url     VARCHAR(700) NOT NULL,
        ocr           MEDIUMTEXT NOT NULL,
        valid_from    CHAR(10),
        valid_to      CHAR(10),
        PRIMARY KEY (leaflet_uuid, page),
        FOREIGN KEY (leaflet_uuid) REFERENCES leaflets(uuid) ON DELETE CASCADE
    )",
        "CREATE TABLE IF NOT EXISTS leaflet_offers (
        id             BIGINT AUTO_INCREMENT PRIMARY KEY,
        leaflet_uuid   CHAR(36) NOT NULL,
        page           INT NOT NULL,
        title          VARCHAR(200) NOT NULL,
        search_text    VARCHAR(400) NOT NULL,
        price_cents    INT,
        regular_cents  INT,
        label          VARCHAR(80) NOT NULL DEFAULT '',
        unit_price     VARCHAR(60) NOT NULL DEFAULT '',
        card           BOOLEAN NOT NULL DEFAULT FALSE,
        verified       BOOLEAN NOT NULL DEFAULT FALSE,
        INDEX leaflet_offers_page (leaflet_uuid, page),
        FOREIGN KEY (leaflet_uuid) REFERENCES leaflets(uuid) ON DELETE CASCADE
    )",
        "CREATE TABLE IF NOT EXISTS leaflet_products (
        sku       VARCHAR(20) NOT NULL,
        offer_id  BIGINT NOT NULL,
        PRIMARY KEY (sku, offer_id),
        FOREIGN KEY (offer_id) REFERENCES leaflet_offers(id) ON DELETE CASCADE
    )",
        "CREATE TABLE IF NOT EXISTS lists (
        id          BIGINT AUTO_INCREMENT PRIMARY KEY,
        name        VARCHAR(120) NOT NULL,
        created_at  VARCHAR(32) NOT NULL,
        updated_at  VARCHAR(32) NOT NULL
    )",
        "CREATE TABLE IF NOT EXISTS list_items (
        id         BIGINT AUTO_INCREMENT PRIMARY KEY,
        list_id    BIGINT NOT NULL,
        sku        VARCHAR(20),
        name       VARCHAR(300) NOT NULL,
        category   VARCHAR(120) NOT NULL DEFAULT '',
        image_url  VARCHAR(700) NOT NULL DEFAULT '',
        quantity   INT NOT NULL DEFAULT 1,
        note       VARCHAR(200) NOT NULL DEFAULT '',
        checked    BOOLEAN NOT NULL DEFAULT FALSE,
        offer_label  VARCHAR(80) NOT NULL DEFAULT '',
        price_cents  INT,
        offer_until  CHAR(10),
        UNIQUE KEY list_items_product (list_id, sku),
        FOREIGN KEY (list_id) REFERENCES lists(id) ON DELETE CASCADE
    )",
    ],
    &[
        // Where on its leaflet page each offer is shown, as 'x,y,width,height'.
        "CREATE TABLE IF NOT EXISTS offer_crops (
        offer_id  BIGINT PRIMARY KEY,
        crop      VARCHAR(40) NOT NULL,
        FOREIGN KEY (offer_id) REFERENCES leaflet_offers(id) ON DELETE CASCADE
    )",
    ],
    &[
        // Products now come from leaflets alone: the online shop's catalogue
        // goes, and with it every picture downloaded from there. Each offer
        // keeps a picture cut from its leaflet page instead.
        "DROP TABLE IF EXISTS leaflet_products",
        "DROP TABLE IF EXISTS products",
        "DROP TABLE IF EXISTS offer_crops",
        "CREATE TABLE IF NOT EXISTS offer_pictures (
        offer_id  BIGINT PRIMARY KEY,
        picture   VARCHAR(40) NOT NULL,
        area      VARCHAR(40) NOT NULL,
        FOREIGN KEY (offer_id) REFERENCES leaflet_offers(id) ON DELETE CASCADE
    )",
        // `list_items.image_url` now holds a picture file name.
        "UPDATE list_items SET image_url = '' WHERE image_url LIKE 'http%'",
    ],
    &[
        // An offer can run for less time than its page: a banner may give one
        // row of it a single day.
        "ALTER TABLE leaflet_offers ADD COLUMN valid_from CHAR(10), ADD COLUMN valid_to CHAR(10)",
        "ALTER TABLE list_items ADD COLUMN offer_from CHAR(10)",
    ],
];

/// Shared handle to the MySQL database.
#[derive(Clone)]
pub struct Db(Pool);

impl Db {
    /// Connects over the server's Unix socket, creating the database and
    /// bringing its tables up to date.
    pub fn open(socket: &Path) -> Result<Self> {
        let options = || {
            OptsBuilder::new()
                .socket(Some(socket.to_string_lossy().into_owned()))
                .user(Some("root"))
                .prefer_socket(true)
        };
        let setup = Pool::new(options()).context("connecting to MySQL")?;
        setup
            .get_conn()
            .context("connecting to MySQL")?
            .query_drop(format!("CREATE DATABASE IF NOT EXISTS {DATABASE} CHARACTER SET utf8mb4"))?;

        let db = Self(Pool::new(options().db_name(Some(DATABASE))).context("opening the database")?);
        migrate(&mut db.conn()?)?;
        Ok(db)
    }

    pub fn conn(&self) -> Result<PooledConn> {
        self.0.get_conn().context("connecting to the database")
    }
}

fn migrate(conn: &mut PooledConn) -> Result<()> {
    conn.query_drop("CREATE TABLE IF NOT EXISTS schema_version (version INT NOT NULL)")?;
    let version: i64 = conn.query_first("SELECT COALESCE(MAX(version), 0) FROM schema_version")?.unwrap_or(0);
    for (index, statements) in MIGRATIONS.iter().enumerate().skip(version.max(0) as usize) {
        for statement in statements.iter() {
            conn.query_drop(*statement).with_context(|| format!("running migration {}", index + 1))?;
        }
        conn.exec_drop("INSERT INTO schema_version (version) VALUES (?)", (index as i64 + 1,))?;
    }
    Ok(())
}

/// Current time as an RFC 3339 string.
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Today's date in the Mac's time zone, as `YYYY-MM-DD`.
pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
