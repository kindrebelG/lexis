//! The word lists that ship with lexis, embedded in the binary.

use crate::core::vocabulary::dictionary::{Dict, Matter, WordLists};

const LISTS: WordLists = WordLists {
    technical: include_str!("../../../dict/technical.txt"),
    generic: include_str!("../../../dict/generic.txt"),
    business: include_str!("../../../dict/domain.txt"),
    commonness: include_str!("../../../dict/background.tsv"),
    english: include_str!("../../../dict/english.txt"),
    stopwords: include_str!("../../../dict/stopwords.txt"),
    abbreviations: include_str!("../../../dict/abbrev.txt"),
    grades: include_str!("../../../dict/grades.txt"),
    values: include_str!("../../../dict/values.txt"),
    // `time` and `math` are value vocabulary (a due date, price × quantity):
    // neither business concepts nor infrastructure.
    glue: &["construct", "lang", "common", "time", "math"],
    infrastructure: &[
        "cloud", "storage", "network", "security", "concurrency", "observability", "serialization", "build", "system", "web",
        "platform",
    ],
    matters: &[
        Matter { category: "storage", label: "storage", libraries: true, acts: true, proofs: &["database", "sql", "sqlite", "postgres", "mysql", "redis", "mongo", "storage", "persist", "persistence", "prisma", "drizzle", "keyvalue"], drivers: &["aiomysql", "aioredis", "aiosqlite", "algoliasearch", "asyncpg", "bbolt", "cassandra", "clickhouse", "dalli", "dapper", "dbal", "dexie", "diesel", "doctrine", "drivermanager", "duckdb", "dynamodb", "elasticsearch", "gocql", "gomemcache", "gorm", "ioredis", "jdbc", "jedis", "jooq", "knex", "kysely", "meilisearch", "memcached", "memjs", "mongo", "mongodb", "mongoose", "mssql", "mysql", "mysql2", "mysqlconnector", "mysqli", "neo4j", "npgsql", "npoco", "olivere", "opensearchpy", "oracledb", "pdo", "peewee", "yessql", "pg", "pg_connect", "pgx", "predis", "psycopg", "psycopg2", "pylibmc", "pymemcache", "pymongo", "pymysql", "pyodbc", "pysolr", "r2dbc", "redigo", "redis", "redisson", "rocksdb", "rusqlite", "searchkick", "sequelize", "solrj", "sqlalchemy", "sqlclient", "sqlite", "sqlite3", "sqlx", "typeorm", "typesense"] },
        Matter {
            category: "security",
            label: "security",
            libraries: true, acts: false, proofs: &["authentication", "authenticate", "authenticated", "authorization", "oauth", "jwt", "login", "logout", "credential", "password", "encrypt", "encrypted", "encryption", "decrypt", "bearer"], drivers: &[],
        },
        Matter { category: "network", label: "the network", libraries: false, acts: true, proofs: &["http", "https", "url", "uri", "socket", "websocket", "webhook", "endpoint", "cookie", "grpc", "cors", "download", "upload"], drivers: &[] },
        Matter { category: "cloud", label: "the cloud", libraries: true, acts: true, proofs: &["s3", "aws", "gcs", "r2", "lambda", "kubernetes", "presigned", "cloudflare", "supabase", "firebase"], drivers: &["aioboto3", "amazonaws", "aws", "aws_sdk_dynamodb", "aws_sdk_s3", "aws_sdk_ses", "aws_sdk_sns", "aws_sdk_sqs", "awssdk", "azblob", "bigquery", "boto", "boto3", "botocore", "firestore"] },
        // Only a library shows these are dealt with. The words say where that is expected.
        Matter { category: "messaging", label: "a message broker", libraries: false, acts: false, proofs: &["broker", "queue", "messaging", "event", "bus", "amqp", "kafka", "rabbitmq", "pubsub"], drivers: &["activemq", "aiokafka", "amqp", "amqp091", "amqplib", "bullmq", "dramatiq", "kafka", "kafkajs", "karafka", "masstransit", "mqtt", "nservicebus", "phpamqplib", "pika", "rabbitmq", "rdkafka", "resque", "sarama", "sidekiq", "zmq"] },
        Matter { category: "mail", label: "mail or text messages", libraries: false, acts: false, proofs: &["mail", "mailer", "email", "smtp", "sms", "courier", "notification", "notifier"], drivers: &["aiosmtplib", "gomail", "imaplib", "javamail", "lettre", "mailgun", "mailkit", "nodemailer", "phpmailer", "poplib", "sendgrid", "smtp", "smtpclient", "smtplib", "swiftmailer", "twilio", "vonage"] },
        Matter { category: "payment", label: "a payment provider", libraries: false, acts: false, proofs: &["payment", "billing", "checkout", "stripe", "paypal", "braintree"], drivers: &["activemerchant", "braintree", "braintreegateway", "omnipay", "razorpay"] },
        Matter { category: "system", label: "files and processes", libraries: false, acts: true, proofs: &["directory", "folder", "filename", "filepath", "filesystem", "subprocess", "shell", "stdin", "cwd"], drivers: &[] },
        Matter { category: "concurrency", label: "concurrency", libraries: false, acts: true, proofs: &["mutex", "rwlock", "semaphore", "thread", "threadpool", "goroutine", "deadlock"], drivers: &[] },
    ],
    deeds: (
        &["login", "logout", "encrypt", "decrypt", "upload", "download", "authenticate", "authorize", "persist"],
        &[
            "add", "cancel", "clear", "close", "commit", "connect", "copy", "create", "delete", "destroy", "ensure", "evict", "exchange", "execute", "fetch", "find", "get", "handle", "hash",
            "initiate", "insert", "issue", "list", "load", "lock", "make", "migrate", "move", "open", "publish", "purge", "put", "query", "read", "refresh", "release", "remove", "require", "restore",
            "revoke", "run", "save", "scan", "send", "set", "sign", "spawn", "start", "stop", "store", "stream", "sync", "synchronize", "update", "validate", "verify", "write",
        ],
    ),
    places: TECHNICAL_ROLES,
    homes: DRIVER_HOMES,
    handles: &["cache", "caching", "db", "database"],
    claimable: &["construct", "common", "graphics", "media", "ml"],
};

/// Words that name a place where infrastructure is expected: a file called
/// one of these is not surprising when it talks to a machine. A controller
/// is where requests come in, not where data is kept.
/// Libraries that talk to other machines and are no driver of any one store.
const CLIENTS: &[&str] = &[
    "aiohttp", "axios", "electron", "got", "httpx", "hyper", "ky", "octokit", "openai", "anthropic", "paramiko", "playwright", "puppeteer",
    "reqwest", "requests", "stripe", "superagent", "supabase", "tungstenite", "undici", "ureq", "ws", "firebase", "prisma", "drizzle", "libsql",
    "tauri", "walkdir", "ignore", "notify", "git2", "nix", "libc", "winapi", "windows", "wgpu", "cpal", "smithy", "tonic", "nats", "minio", "ffmpeg", "mediabunny", "mp4box",
];

/// The client or driver an import brings in, by its name.
pub fn client(module: &str) -> Option<&'static str> {
    // What is its own is no library, whatever it is called.
    let own = ["crate", "super", "self", ".", "@/", "~", "#"].iter().any(|o| module.starts_with(o));
    let first = module.split("::").next()?.to_lowercase();
    let known = || LISTS.matters.iter().filter(|m| m.libraries || !m.acts).flat_map(|m| m.drivers).chain(CLIENTS);
    first.split(['/', '-', '.', '@', '_']).filter(|_| !own).find_map(|w| known().find(|k| **k == w)).copied()
}

pub const TECHNICAL_ROLES: &[&str] = &[
    "adapter", "gateway", "client", "repository", "repo", "store", "storage", "dao", "driver", "connector", "infrastructure", "infra",
    "persistence", "transport", "handler", "api", "server", "worker", "consumer", "producer", "publisher",
    "exporter", "importer", "integration", "migration", "middleware", "db", "database", "idb", "sql", "config", "configuration", "setting", "test", "testing",
    "mock", "fixture", "dummy", "seed",
];

/// Those where a driver itself is expected. A server, an api or a handler is
/// where requests come in: what they need is kept behind one of these.
const DRIVER_HOMES: &[&str] = &[
    "adapter", "gateway", "client", "repository", "repo", "store", "storage", "dao", "driver", "connector", "connection", "infrastructure", "infra",
    "persistence", "transport", "integration", "migration", "db", "database", "idb", "sql", "cache", "test", "testing", "mock", "fixture", "dummy", "seed",
];

/// The built-in dictionary.
pub fn dictionary() -> Dict {
    Dict::compile(&LISTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cls(d: &Dict, w: &str) -> Vec<(String, String)> {
        let mut v = vec![];
        d.classify(w, &mut v);
        v.into_iter().map(|(t, c)| (t, d.class_name(c).to_string())).collect()
    }

    #[test]
    fn classifies() {
        let d = dictionary();
        assert_eq!(cls(&d, "s3"), [("s3".into(), "cloud".into())]);
        assert_eq!(cls(&d, "users"), [("user".into(), "domain".into())]);
        assert_eq!(cls(&d, "invoices"), [("invoice".into(), "domain".into())]);
        assert_eq!(cls(&d, "ctx"), [("context".into(), "construct".into())]);
        assert_eq!(cls(&d, "kubernetes"), [("kubernetes".into(), "cloud".into())]);
        assert!(cls(&d, "the").is_empty());
        assert_eq!(cls(&d, "json2"), [("json".into(), "serialization".into())]);
    }

    #[test]
    fn user_overrides() {
        let mut d = dictionary();
        d.merge_user("[domain]\nsession\n[payments]\nstripe ledger\n");
        assert_eq!(cls(&d, "session"), [("session".into(), "domain".into())]);
        assert_eq!(cls(&d, "stripe"), [("stripe".into(), "payments".into())]);
    }
}

/// How usual a type's name is, from 0 to 1: by how many of 40 open-source
/// repositories have one called that.
pub fn usual(name: &str) -> f32 {
    static NAMES: std::sync::LazyLock<std::collections::HashMap<&str, f32>> = std::sync::LazyLock::new(|| {
        include_str!("../../../dict/type_names.tsv").lines().filter_map(|l| l.split_once('\t')).filter_map(|(n, c)| Some((n, c.trim().parse::<f32>().ok()?))).collect()
    });
    NAMES.get(name).map_or(0.0, |n| n.ln() / 40f32.ln())
}
