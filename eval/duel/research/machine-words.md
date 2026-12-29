# Machine words: notes

`machine-words.tsv` has no header. "safe" means safe to flag from one import-line hit.

## Calls that give machine work away
Match the whole identifier, not its split words. From general knowledge, not checked against docs.

- **SQL/storage:** `executeQuery`, `executeUpdate`, `prepareStatement`, `ExecuteNonQuery`, `ExecuteReaderAsync`, `SaveChangesAsync`, `QueryRowContext`, `ExecContext`, `fetchall`, `fetchone`, `insertOne`, `updateOne`, `findOneAndUpdate`; strings `BEGIN TRANSACTION`, `INSERT INTO`, `SELECT … FROM`
- **Cache:** `setex`, `hgetall`, `lpush`
- **Messaging:** `basic_publish`, `basicPublish`, `QueueDeclare`
- **Cloud:** `PutObject`, `put_object`, `getSignedUrl`
- **Mail:** `sendMail`, `send_mail`, `SendMailAsync`
- **HTTP:** `urlopen`, `curl_exec`
- **Files/process:** `readFileSync`, `writeFileSync`, `file_get_contents`, `ReadAllText`, `WriteAllText`, `Process.Start`, `getRuntime`
- **Crypto:** `createHash`, `createCipheriv`, `MessageDigest`, `Cipher.getInstance`

## Most often mistaken
- Domain vocabulary: `request(s)`, `queue`, `mail(er)`, `client`, `driver`, `stripe`, `ring`, `diesel`, `motor`, `bull`, `lettuce`, `azure`.
- Annotations or types only, no I/O: `persistence`/`jpa`, `sqlalchemy`, `typeorm`, `doctrine`, `prisma` enums, `java.sql.Timestamp`, `botocore` exceptions.
- Pure helpers: `pathlib`, `urllib.parse`, `hashlib` digests, `Flurl` URLs.
- Relative/local imports: `./redis`, `app.mail`. Count only third-party or stdlib import paths where possible.
- Telemetry is cross-cutting: report it separately or not at all.

## Splitting loses signal
- CamelCase splitting destroys `SendGrid`, `MailKit`, `HttpClient`, `RabbitMQ`, `GuzzleHttp`: also match each segment unsplit.
- Underscore splitting destroys `child_process`, `shell_exec`, `curl_init`, `active_record`.
- Adjacent pairs are far safer than single words: `net/http`, `net/smtp`, `database/sql`, `os/exec`, `java.net`, `java.nio.file`, `javax.crypto`, `jakarta.mail`, `System.IO`, `System.Net.Http`, `std::fs`, `std::process`, `child_process`, `node:fs`.

## Not confirmed
- Each package (or stdlib page) answered HTTP 200 from its registry or docs. Source URLs for packages are the human pages for those entries.
- The mapping from package to import word is from knowledge, not checked in each library's docs.
- Popularity was not measured: no download rankings or "awesome" lists consulted. Abandoned or deprecated status was not audited (`swiftmailer`, `aioredis` are old).
- Safe/ambiguous is judgement, not measured on a code corpus. Test on real repos before failing anything on it.
