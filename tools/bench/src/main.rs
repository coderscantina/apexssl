//! The milestone 02 benchmark. It generates 10,000 domains with 1,000,000 rules, measures the
//! engine (snapshot build, memory, `Snapshot::resolve` on one and on all cores), then runs the
//! service on that data and on 100,000 rules (startup, memory, HTTP latency at a fixed rate on
//! the redirect listener), and finds how many regex rules one domain can hold before their set
//! hits the engine's size limit. It prints a report and writes it to
//! `docs/evidence/m02-benchmark.md`.
//!
//! Run it in release mode: `cargo run --release -p apexssl-bench`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use apexssl_engine::{
    DomainRecord, Outcome, Request, RuleKind, RuleRecord, Snapshot, validate_domain,
};
use apexssl_server::config::Config;
use apexssl_server::server::Server;
use bytes::Bytes;
use clap::{Parser, Subcommand};
use http_body_util::{BodyExt, Empty};
use hyper::header::HOST;
use hyper_util::rt::TokioIo;
use sqlx::{QueryBuilder, Sqlite};
use tokio::sync::{Mutex, mpsc};
use uuid::Uuid;

#[derive(Parser)]
#[command(about = "Benchmarks the redirect engine and the redirect listener")]
struct Args {
    /// Where the report goes.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/evidence/m02-benchmark.md"))]
    out: PathBuf,
    /// Requests per second of the HTTP run.
    #[arg(long, default_value_t = 1000)]
    rate: u64,
    /// Length of the HTTP run on the large data set.
    #[arg(long, default_value_t = 30)]
    seconds: u64,
    #[command(subcommand)]
    mode: Option<Mode>,
}

#[derive(Subcommand)]
enum Mode {
    /// The service under test, started by the benchmark in its own process.
    #[command(hide = true)]
    Serve(Config),
}

const DOMAINS: usize = 10_000;
const RULES: usize = 1_000_000;
const SMALL_DOMAINS: usize = 1_000;
const SMALL_RULES: usize = 100_000;
const ENGINE_REQUESTS: usize = 1_000_000;
const CONNECTIONS: usize = 16;
/// Seconds of load before each measured HTTP run, not counted.
const WARM_UP: u64 = 2;
const WORDS: [&str; 8] = [
    "blog",
    "produkt",
    "standort",
    "news",
    "kategorie",
    "angebot",
    "matratze",
    "ratgeber",
];

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let runtime = tokio::runtime::Runtime::new()?;
    if let Some(Mode::Serve(config)) = args.mode {
        return runtime.block_on(async {
            let stop = async {
                let _ = tokio::signal::ctrl_c().await;
            };
            Server::bind(config).await?.run(stop).await
        });
    }

    let mut report = Report::default();
    engine(&mut report);
    runtime.block_on(service(&mut report, args.rate, args.seconds))?;
    regex_limits(&mut report);

    let text = report.markdown();
    print!("{text}");
    std::fs::write(&args.out, &text).with_context(|| format!("write {}", args.out.display()))?;
    eprintln!("wrote {}", args.out.display());
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// The generated workload.

/// splitmix64, so every run generates the same data.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).expect("below n")
    }
}

/// `count` domains with `rules` rules in all. Like real sites, most domains have few rules and
/// a few have many: per 1,000 domains, 900 have weight 1, 99 weight 10 and 1 weight 100. Rules
/// are 90% exact, 9% prefix and 1% regex. Half the domains include `www`.
fn dataset(count: usize, rules: usize) -> Vec<DomainRecord> {
    let mut rng = Rng(7);
    let weights: Vec<usize> = (0..count)
        .map(|i| match i % 1000 {
            0 => 100,
            1..=99 => 10,
            _ => 1,
        })
        .collect();
    let total: usize = weights.iter().sum();
    let mut counts: Vec<usize> = weights.iter().map(|w| w * rules / total).collect();
    let missing = rules - counts.iter().sum::<usize>();
    for count in counts.iter_mut().take(missing) {
        *count += 1;
    }
    counts
        .iter()
        .enumerate()
        .map(|(d, &n)| {
            let base = (d as u128 + 1) << 64;
            let target = format!("https://target-{d}.example");
            let mut position = 0;
            let rules = (0..n)
                .map(|i| {
                    let word = WORDS[rng.below(WORDS.len())];
                    let (kind, source, to) = match rng.below(100) {
                        0..90 => (
                            RuleKind::Exact,
                            format!("/{word}/eintrag-{i}"),
                            format!("{target}/{word}/{i}"),
                        ),
                        90..99 => (
                            RuleKind::Prefix,
                            format!("/{word}-archiv-{i}/*"),
                            format!("{target}/archiv/{word}/*"),
                        ),
                        _ => (
                            RuleKind::Regex,
                            format!(r"/legacy-{i}/(\d+)/(.*)"),
                            format!("{target}/item/$1/$2"),
                        ),
                    };
                    if kind == RuleKind::Regex {
                        position += 1;
                    }
                    RuleRecord {
                        id: Uuid::from_u128(base | (i as u128 + 1)),
                        kind,
                        source,
                        target: to,
                        status: 301,
                        keep_query: i % 3 == 0,
                        position: if kind == RuleKind::Regex { position } else { 0 },
                        enabled: true,
                    }
                })
                .collect();
            DomainRecord {
                id: Uuid::from_u128(base),
                name: format!("site-{d}.example"),
                include_www: d % 2 == 0,
                default_target: format!("{target}/"),
                default_status: 301,
                default_keep_path: d % 4 == 0,
                default_keep_query: true,
                rules,
            }
        })
        .collect()
}

struct Req {
    host: String,
    path: String,
    query: Option<String>,
}

/// A request mix: 60% exact rules (some with other case or a trailing slash), 15% prefix
/// rules, 3% regex rules, 17% paths no rule has, and 5% unknown hosts when `unknown` is set
/// (otherwise more unmatched paths). A fifth carry a query.
fn requests(domains: &[DomainRecord], n: usize, unknown: bool) -> Vec<Req> {
    let mut rng = Rng(11);
    let by_kind = |d: &DomainRecord, kind| -> Vec<usize> {
        d.rules
            .iter()
            .enumerate()
            .filter(|(_, r)| r.kind == kind)
            .map(|(i, _)| i)
            .collect()
    };
    let index: Vec<[Vec<usize>; 3]> = domains
        .iter()
        .map(|d| {
            [
                by_kind(d, RuleKind::Exact),
                by_kind(d, RuleKind::Prefix),
                by_kind(d, RuleKind::Regex),
            ]
        })
        .collect();
    (0..n)
        .map(|k| {
            let d = rng.below(domains.len());
            let domain = &domains[d];
            let www = domain.include_www && rng.below(2) == 0;
            let mut host = if www {
                format!("www.{}", domain.name)
            } else {
                domain.name.clone()
            };
            let pick = |rng: &mut Rng, kind: usize| {
                let list = &index[d][kind];
                (!list.is_empty()).then(|| &domain.rules[list[rng.below(list.len())]])
            };
            let roll = rng.below(100);
            let path = match roll {
                0..60 => pick(&mut rng, 0).map(|rule| match rng.below(10) {
                    0 => rule.source.to_uppercase(),
                    1 => format!("{}/", rule.source),
                    _ => rule.source.clone(),
                }),
                60..75 => pick(&mut rng, 1)
                    .map(|rule| format!("{}seite/2", rule.source.trim_end_matches('*'))),
                75..78 => pick(&mut rng, 2).map(|rule| {
                    let base = rule.source.trim_end_matches(r"(\d+)/(.*)");
                    format!("{base}4711/alt.html")
                }),
                _ => None,
            };
            if unknown && roll >= 95 {
                host = format!("unknown-{k}.example");
            }
            Req {
                host,
                path: path.unwrap_or_else(|| format!("/nicht-vorhanden-{k}")),
                query: (rng.below(5) == 0).then(|| "utm_source=bench&q=a%20b".to_owned()),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Measurements.

fn percentile(sorted: &[u64], q: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let at = ((sorted.len() - 1) as f64 * q).round() as usize;
    sorted[at]
}

fn rss_kib(pid: u32) -> Option<u64> {
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

fn mib(kib: Option<u64>) -> String {
    kib.map_or_else(
        || "unknown".into(),
        |kib| format!("{:.1} MB", kib as f64 / 1024.0),
    )
}

fn micros(nanos: u64) -> String {
    format!("{:.2} µs", nanos as f64 / 1000.0)
}

fn millis(nanos: u64) -> String {
    format!("{:.2} ms", nanos as f64 / 1e6)
}

/// Resolves every request once and returns the latencies in nanoseconds, sorted.
fn resolve_all(snapshot: &Snapshot, requests: &[Req]) -> Vec<u64> {
    let mut latencies = Vec::with_capacity(requests.len());
    for r in requests {
        let start = Instant::now();
        let outcome = snapshot.resolve(&Request {
            host: &r.host,
            path: &r.path,
            query: r.query.as_deref(),
        });
        std::hint::black_box(&outcome);
        drop(outcome);
        latencies.push(start.elapsed().as_nanos() as u64);
    }
    latencies.sort_unstable();
    latencies
}

#[derive(Default)]
struct Report {
    /// Section title and its rows.
    sections: Vec<(String, Vec<[String; 2]>)>,
    targets: Vec<[String; 4]>,
    notes: Vec<String>,
}

impl Report {
    fn section(&mut self, title: &str) -> &mut Vec<[String; 2]> {
        self.sections.push((title.to_owned(), Vec::new()));
        &mut self.sections.last_mut().expect("just pushed").1
    }

    fn markdown(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "# Milestone 02 benchmark\n");
        let _ = writeln!(
            out,
            "Generated by `cargo run --release -p apexssl-bench` ({}). Machine: {}. \
             Versions: {}, apexssl {}. Commit: {}.\n",
            today(),
            machine(),
            run(&["rustc", "--version"]).unwrap_or_else(|| "rustc unknown".into()),
            env!("CARGO_PKG_VERSION"),
            commit(),
        );
        let _ = writeln!(out, "## Targets\n");
        let _ = writeln!(
            out,
            "From the [technical briefing](../technical-briefing.md#targets). The briefing \
             measures them on ops02 in milestone 05; these numbers are the developer machine.\n"
        );
        let _ = writeln!(
            out,
            "| Target | Required | Measured | Met |\n| --- | --- | --- | --- |"
        );
        for [what, required, measured, met] in &self.targets {
            let _ = writeln!(out, "| {what} | {required} | {measured} | {met} |");
        }
        for (title, rows) in &self.sections {
            let _ = writeln!(out, "\n## {title}\n\n| Measure | Value |\n| --- | --- |");
            for [what, value] in rows {
                let _ = writeln!(out, "| {what} | {value} |");
            }
        }
        if !self.notes.is_empty() {
            let _ = writeln!(out, "\n## Notes\n");
            for note in &self.notes {
                let _ = writeln!(out, "- {note}");
            }
        }
        out
    }
}

fn met(ok: bool) -> String {
    if ok { "yes" } else { "no" }.to_owned()
}

fn engine(report: &mut Report) {
    let me = std::process::id();
    let rss_start = rss_kib(me);
    eprintln!("generating {DOMAINS} domains with {RULES} rules");
    let domains = dataset(DOMAINS, RULES);
    let regex: usize = domains
        .iter()
        .map(|d| d.rules.iter().filter(|r| r.kind == RuleKind::Regex).count())
        .sum();
    let prefix: usize = domains
        .iter()
        .map(|d| {
            d.rules
                .iter()
                .filter(|r| r.kind == RuleKind::Prefix)
                .count()
        })
        .sum();
    let largest = domains.iter().map(|d| d.rules.len()).max().unwrap_or(0);
    let rss_records = rss_kib(me);

    let start = Instant::now();
    let (snapshot, skipped) = Snapshot::build(&domains);
    assert!(skipped.is_empty(), "generated records build: {skipped:?}");
    let build = start.elapsed();
    let rss_built = rss_kib(me);
    let requests = requests(&domains, ENGINE_REQUESTS, true);
    drop(domains);
    let rss_snapshot = rss_kib(me);

    let mut mix = BTreeMap::new();
    for r in &requests {
        let kind = match snapshot.resolve(&Request {
            host: &r.host,
            path: &r.path,
            query: r.query.as_deref(),
        }) {
            Outcome::Redirect(redirect) => match redirect.matched {
                apexssl_engine::Matched::Rule { kind, .. } => kind.as_str(),
                apexssl_engine::Matched::Default => "default",
            },
            Outcome::UnknownHost => "unknown host",
        };
        *mix.entry(kind).or_insert(0usize) += 1;
    }
    let mix: Vec<String> = mix
        .iter()
        .map(|(kind, n)| format!("{kind} {:.1}%", *n as f64 * 100.0 / requests.len() as f64))
        .collect();

    eprintln!("resolving {ENGINE_REQUESTS} requests on one thread");
    resolve_all(&snapshot, &requests);
    let single = resolve_all(&snapshot, &requests);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    eprintln!("resolving on {threads} threads");
    let start = Instant::now();
    let mut all: Vec<u64> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| scope.spawn(|| resolve_all(&snapshot, &requests)))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a resolve thread"))
            .collect()
    });
    let wall = start.elapsed();
    all.sort_unstable();
    let per_second = (threads * requests.len()) as f64 / wall.as_secs_f64();

    report.targets.push([
        "Snapshot build, 10,000 domains and 1,000,000 rules".into(),
        "part of startup under 5 s".into(),
        format!("{:.2} s in memory", build.as_secs_f64()),
        met(build < Duration::from_secs(5)),
    ]);
    let rows = report.section("Engine");
    rows.extend([
        [
            "Domains, rules".into(),
            format!(
                "{DOMAINS}, {RULES} ({} prefix, {regex} regex, largest domain {largest})",
                prefix
            ),
        ],
        [
            "Snapshot::build".into(),
            format!("{:.2} s", build.as_secs_f64()),
        ],
        [
            "RSS at start, with the records, with records and snapshot, snapshot only".into(),
            format!(
                "{}, {}, {}, {}",
                mib(rss_start),
                mib(rss_records),
                mib(rss_built),
                mib(rss_snapshot)
            ),
        ],
        ["Request mix".into(), mix.join(", ")],
        [
            "Snapshot::resolve, 1 thread, p50 / p99 / max".into(),
            format!(
                "{} / {} / {}",
                micros(percentile(&single, 0.5)),
                micros(percentile(&single, 0.99)),
                micros(*single.last().unwrap_or(&0))
            ),
        ],
        [
            format!("Snapshot::resolve, {threads} threads, p50 / p99"),
            format!(
                "{} / {}",
                micros(percentile(&all, 0.5)),
                micros(percentile(&all, 0.99))
            ),
        ],
        [
            format!("Snapshot::resolve, {threads} threads, throughput"),
            format!("{:.1} million per second", per_second / 1e6),
        ],
    ]);
}

// ---------------------------------------------------------------------------------------------
// The service in its own process.

fn free_port() -> SocketAddr {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a free port")
}

/// Kills the child when dropped.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Writes the records into a fresh database, all `active` with no check due.
async fn seed(data_dir: &Path, domains: &[DomainRecord]) -> anyhow::Result<()> {
    let pool = apexssl_server::db::open(data_dir).await?;
    let project = Uuid::now_v7();
    sqlx::query("INSERT INTO projects (id, name, created_at) VALUES (?, 'bench', 0)")
        .bind(project)
        .execute(&pool)
        .await?;
    let far = i64::MAX / 2;
    let mut tx = pool.begin().await?;
    for chunk in domains.chunks(1000) {
        let mut insert: QueryBuilder<Sqlite> = QueryBuilder::new(
            "INSERT INTO domains (id, project_id, name, include_www, default_target, \
             default_status, default_keep_path, default_keep_query, state, state_changed_at, \
             created_at, updated_at) ",
        );
        insert.push_values(chunk, |mut row, d| {
            row.push_bind(d.id)
                .push_bind(project)
                .push_bind(d.name.as_str())
                .push_bind(d.include_www)
                .push_bind(d.default_target.as_str())
                .push_bind(d.default_status)
                .push_bind(d.default_keep_path)
                .push_bind(d.default_keep_query)
                .push_bind("active")
                .push_bind(0)
                .push_bind(0)
                .push_bind(0);
        });
        insert.build().execute(&mut *tx).await?;
        let mut checks: QueryBuilder<Sqlite> = QueryBuilder::new(
            "INSERT INTO domain_checks (domain_id, dns_ok, dns_next_check_at, dns_backoff_from, \
             cert_next_check_at) ",
        );
        checks.push_values(chunk, |mut row, d| {
            row.push_bind(d.id)
                .push_bind(true)
                .push_bind(far)
                .push_bind(0)
                .push_bind(far);
        });
        checks.build().execute(&mut *tx).await?;
    }
    let rules: Vec<(Uuid, &RuleRecord)> = domains
        .iter()
        .flat_map(|d| d.rules.iter().map(move |r| (d.id, r)))
        .collect();
    for chunk in rules.chunks(2000) {
        let mut insert: QueryBuilder<Sqlite> = QueryBuilder::new(
            "INSERT INTO rules (id, domain_id, kind, source, target, status, keep_query, \
             position, enabled, created_at, updated_at) ",
        );
        insert.push_values(chunk, |mut row, (domain, r)| {
            row.push_bind(r.id)
                .push_bind(*domain)
                .push_bind(r.kind.as_str())
                .push_bind(r.source.as_str())
                .push_bind(r.target.as_str())
                .push_bind(r.status)
                .push_bind(r.keep_query)
                .push_bind(r.position)
                .push_bind(r.enabled)
                .push_bind(0)
                .push_bind(0);
        });
        insert.build().execute(&mut *tx).await?;
    }
    tx.commit().await?;
    pool.close().await;
    Ok(())
}

/// One request over a new connection. The status, or None when the connection closed.
fn probe(addr: SocketAddr, host: &str) -> Option<u16> {
    let mut stream = TcpStream::connect(addr).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    write!(
        stream,
        "GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    response.get(9..12)?.parse().ok()
}

struct Started {
    child: Running,
    redirect: SocketAddr,
    startup: Duration,
}

/// Starts the service on `data_dir` and waits until it answers a redirect.
fn start(data_dir: &Path, host: &str) -> anyhow::Result<Started> {
    let redirect = free_port();
    let started = Instant::now();
    let child = Command::new(std::env::current_exe()?)
        .arg("serve")
        .env("APEXSSL_DATA_DIR", data_dir)
        .env("APEXSSL_PUBLIC_URL", "https://bench.apexssl.test")
        .env("APEXSSL_ADMIN_ADDR", free_port().to_string())
        .env("APEXSSL_REDIRECT_ADDR", redirect.to_string())
        .env("APEXSSL_INTERNAL_ADDR", free_port().to_string())
        .env("APEXSSL_CADDY_TLS_ADDR", free_port().to_string())
        .env("APEXSSL_DNS_RESOLVERS", "127.0.0.1")
        .env("APEXSSL_LOG", "warn")
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()?;
    let child = Running(child);
    while probe(redirect, host) != Some(301) {
        if started.elapsed() > Duration::from_secs(120) {
            bail!("the service did not answer within 120 s");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(Started {
        child,
        redirect,
        startup: started.elapsed(),
    })
}

struct Load {
    /// Nanoseconds from sending the request to the end of the response, sorted.
    latencies: Vec<u64>,
    /// Nanoseconds from when the request was due to the end of the response, sorted. Adds the
    /// client's timer lateness (tokio timers tick in milliseconds) and any queueing.
    from_due: Vec<u64>,
    errors: usize,
    statuses: BTreeMap<u16, usize>,
}

/// Sends requests at `rate` per second for `seconds` over keep-alive connections, without
/// waiting for answers, so a stall in the server queues requests instead of slowing the
/// sender.
async fn load(
    addr: SocketAddr,
    requests: Arc<Vec<Req>>,
    rate: u64,
    seconds: u64,
) -> anyhow::Result<Load> {
    let total = usize::try_from(rate * seconds)?;
    let (jobs, queue) = mpsc::channel::<(Instant, usize)>(total.max(1));
    let queue = Arc::new(Mutex::new(queue));
    let mut workers = Vec::new();
    for _ in 0..CONNECTIONS {
        let stream = tokio::net::TcpStream::connect(addr).await?;
        stream.set_nodelay(true)?;
        let (mut sender, connection) =
            hyper::client::conn::http1::handshake(TokioIo::new(stream)).await?;
        tokio::spawn(connection);
        let (queue, requests) = (queue.clone(), requests.clone());
        workers.push(tokio::spawn(async move {
            let mut done = Load {
                latencies: Vec::new(),
                from_due: Vec::new(),
                errors: 0,
                statuses: BTreeMap::new(),
            };
            loop {
                let job = queue.lock().await.recv().await;
                let Some((due, i)) = job else { break };
                let r = &requests[i % requests.len()];
                let target = match &r.query {
                    Some(query) => format!("{}?{query}", r.path),
                    None => r.path.clone(),
                };
                let request = hyper::Request::get(target)
                    .header(HOST, r.host.as_str())
                    .body(Empty::<Bytes>::new())
                    .expect("a valid request");
                let sent = Instant::now();
                let answer = async {
                    sender.ready().await?;
                    let response = sender.send_request(request).await?;
                    let status = response.status().as_u16();
                    response.into_body().collect().await?;
                    Ok::<u16, hyper::Error>(status)
                };
                match answer.await {
                    Ok(status) => {
                        done.latencies.push(sent.elapsed().as_nanos() as u64);
                        done.from_due.push(due.elapsed().as_nanos() as u64);
                        *done.statuses.entry(status).or_default() += 1;
                    }
                    Err(_) => {
                        done.errors += 1;
                        break;
                    }
                }
            }
            done
        }));
    }
    let period = Duration::from_nanos(1_000_000_000 / rate);
    let start = tokio::time::Instant::now() + Duration::from_millis(50);
    for i in 0..total {
        let due = start + period * u32::try_from(i)?;
        tokio::time::sleep_until(due).await;
        jobs.send((due.into_std(), i)).await?;
    }
    drop(jobs);
    let mut all = Load {
        latencies: Vec::new(),
        from_due: Vec::new(),
        errors: 0,
        statuses: BTreeMap::new(),
    };
    for worker in workers {
        let done = worker.await?;
        all.latencies.extend(done.latencies);
        all.from_due.extend(done.from_due);
        all.errors += done.errors;
        for (status, n) in done.statuses {
            *all.statuses.entry(status).or_default() += n;
        }
    }
    all.latencies.sort_unstable();
    all.from_due.sort_unstable();
    Ok(all)
}

async fn service(report: &mut Report, rate: u64, seconds: u64) -> anyhow::Result<()> {
    let temp = std::env::temp_dir().join(format!("apexssl-bench-{}", std::process::id()));
    let result = service_in(report, rate, seconds, &temp).await;
    let _ = std::fs::remove_dir_all(&temp);
    result
}

async fn service_in(
    report: &mut Report,
    rate: u64,
    seconds: u64,
    temp: &Path,
) -> anyhow::Result<()> {
    // 100,000 rules: the memory target.
    let small = dataset(SMALL_DOMAINS, SMALL_RULES);
    let small_dir = temp.join("small");
    seed(&small_dir, &small).await?;
    let small_requests = Arc::new(requests(&small, 100_000, false));
    drop(small);
    eprintln!("starting the service on {SMALL_RULES} rules");
    let service = start(&small_dir, "site-0.example")?;
    let small_idle = rss_kib(service.child.0.id());
    load(service.redirect, small_requests.clone(), rate, WARM_UP).await?;
    let small_load = load(service.redirect, small_requests.clone(), rate, 10).await?;
    let small_after = rss_kib(service.child.0.id());
    drop(service);

    // The same 100,000 rules with every regex rule turned into an exact one, to show what the
    // regex rules cost.
    let mut plain = dataset(SMALL_DOMAINS, SMALL_RULES);
    for rule in plain.iter_mut().flat_map(|d| d.rules.iter_mut()) {
        if rule.kind == RuleKind::Regex {
            rule.kind = RuleKind::Exact;
            rule.source = rule.source.replace(r"/(\d+)/(.*)", "");
            rule.target = rule.target.replace("/$1/$2", "");
            rule.position = 0;
        }
    }
    let plain_dir = temp.join("plain");
    seed(&plain_dir, &plain).await?;
    drop(plain);
    eprintln!("starting the service on {SMALL_RULES} rules without regex rules");
    let service = start(&plain_dir, "site-0.example")?;
    let plain_idle = rss_kib(service.child.0.id());
    load(service.redirect, small_requests, rate, WARM_UP).await?;
    let plain_after = rss_kib(service.child.0.id());
    drop(service);

    // 1,000,000 rules: startup and latency.
    let large = dataset(DOMAINS, RULES);
    let large_dir = temp.join("large");
    let started = Instant::now();
    seed(&large_dir, &large).await?;
    let seeding = started.elapsed();
    // The two halves of startup, in this process.
    let pool = apexssl_server::db::open(&large_dir).await?;
    let started = Instant::now();
    let stored = apexssl_server::redirects::store::load_all(&pool).await?;
    let loading = started.elapsed();
    let records: Vec<DomainRecord> = stored.into_iter().map(|d| d.record).collect();
    let started = Instant::now();
    drop(Snapshot::build(&records));
    let building = started.elapsed();
    drop(records);
    pool.close().await;
    let large_requests = Arc::new(requests(&large, 200_000, false));
    drop(large);
    eprintln!("starting the service on {RULES} rules");
    let service = start(&large_dir, "site-0.example")?;
    let large_idle = rss_kib(service.child.0.id());
    eprintln!("{rate} requests per second for {seconds} s");
    load(service.redirect, large_requests.clone(), rate, WARM_UP).await?;
    let large_load = load(service.redirect, large_requests, rate, seconds).await?;
    let large_after = rss_kib(service.child.0.id());
    let startup = service.startup;
    drop(service);

    let p99 = percentile(&large_load.latencies, 0.99);
    let small_rss = small_after.max(small_idle);
    report.targets.extend([
        [
            format!("Redirect latency at {rate} requests per second, 1,000,000 rules"),
            "p99 under 2 ms".into(),
            format!("p99 {} over HTTP on loopback, client included", millis(p99)),
            met(p99 < 2_000_000 && large_load.errors == 0),
        ],
        [
            "Startup with 10,000 domains and 1,000,000 rules".into(),
            "under 5 s".into(),
            format!(
                "{:.2} s from process start to the first redirect",
                startup.as_secs_f64()
            ),
            met(startup < Duration::from_secs(5)),
        ],
        [
            "Service memory with 100,000 rules".into(),
            "RSS under 64 MB".into(),
            format!(
                "{} after {} requests",
                mib(small_rss),
                small_load.latencies.len()
            ),
            met(small_rss.is_some_and(|kib| kib < 64 * 1024)),
        ],
    ]);
    let statuses = |load: &Load| {
        load.statuses
            .iter()
            .map(|(status, n)| format!("{n} × {status}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let rows = report.section("Service");
    rows.extend([
        ["Writing 1,000,000 rules to SQLite (setup, not startup)".into(), format!("{:.1} s", seeding.as_secs_f64())],
        ["Startup, 1,000,000 rules: process start to first redirect".into(), format!("{:.2} s", startup.as_secs_f64())],
        ["Startup halves, 1,000,000 rules: `store::load_all` from SQLite, `Snapshot::build`".into(), format!("{:.2} s, {:.2} s", loading.as_secs_f64(), building.as_secs_f64())],
        ["RSS, 1,000,000 rules: idle, after the HTTP run".into(), format!("{}, {}", mib(large_idle), mib(large_after))],
        [format!("HTTP, 1,000,000 rules, {rate}/s for {seconds} s, {CONNECTIONS} connections: p50 / p99 / p99.9 / max"),
            format!("{} / {} / {} / {}", millis(percentile(&large_load.latencies, 0.5)), millis(p99),
                millis(percentile(&large_load.latencies, 0.999)), millis(*large_load.latencies.last().unwrap_or(&0)))],
        ["HTTP, 1,000,000 rules, counted from when each request was due: p50 / p99".into(),
            format!("{} / {}", millis(percentile(&large_load.from_due, 0.5)), millis(percentile(&large_load.from_due, 0.99)))],
        ["HTTP, 1,000,000 rules: answers, errors".into(), format!("{}; {} errors", statuses(&large_load), large_load.errors)],
        ["RSS, 100,000 rules: idle, after 10 s of HTTP".into(), format!("{}, {}", mib(small_idle), mib(small_after))],
        ["RSS, 100,000 rules with the 1% regex rules made exact: idle, after HTTP".into(), format!("{}, {}", mib(plain_idle), mib(plain_after))],
        [format!("HTTP, 100,000 rules, {rate}/s for 10 s: p50 / p99"),
            format!("{} / {}; {} errors", millis(percentile(&small_load.latencies, 0.5)), millis(percentile(&small_load.latencies, 0.99)), small_load.errors)],
    ]);
    report.notes.push(format!(
        "Each HTTP run follows {WARM_UP} s of the same load that is not counted. The client and \
         the service share the machine. HTTP latency counts from sending a request to the end \
         of its response; the row counted from when a request was due adds the client's \
         millisecond timer and any queueing in it."
    ));
    report.notes.push(
        "The HTTP runs leave unknown hosts out of the mix: the listener closes their connection, \
         which would measure reconnects. The engine section includes them."
            .into(),
    );
    report.notes.push(
        "Hit counting (`stats::record`) is still a no-op on this branch, so the HTTP numbers do \
         not include it."
            .into(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// How many regex rules fit in one domain.

/// The regex source of rule `n`.
type Shape = fn(usize) -> String;

fn regex_limits(report: &mut Report) {
    let shapes: [(&str, Shape); 2] = [
        ("`/legacy-<n>/(\\d+)/(.*)`", |i| {
            format!(r"/legacy-{i}/(\d+)/(.*)")
        }),
        ("`/(\\w+)/artikel-<n>/(.*)`, Unicode `\\w`", |i| {
            format!(r"/(\w+)/artikel-{i}/(.*)")
        }),
    ];
    let counts = [100, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000];
    let mut rows = Vec::new();
    for (label, shape) in shapes {
        let mut largest_ok = None;
        for &n in &counts {
            let domain = DomainRecord {
                id: Uuid::from_u128(1),
                name: "regex.example".into(),
                include_www: false,
                default_target: "https://t.example/".into(),
                default_status: 301,
                default_keep_path: false,
                default_keep_query: false,
                rules: (0..n)
                    .map(|i| RuleRecord {
                        id: Uuid::from_u128(i as u128 + 2),
                        kind: RuleKind::Regex,
                        source: shape(i),
                        target: "https://t.example/$1/$2".into(),
                        status: 301,
                        keep_query: false,
                        position: i as i64 + 1,
                        enabled: true,
                    })
                    .collect(),
            };
            eprintln!("building one domain with {n} regex rules of {label}");
            let start = Instant::now();
            let (snapshot, skipped) = Snapshot::build(std::slice::from_ref(&domain));
            let took = start.elapsed();
            match skipped.first() {
                None => {
                    let miss = |path: &str| {
                        let mut latencies: Vec<u64> = (0..200)
                            .map(|_| {
                                let start = Instant::now();
                                let outcome = snapshot.resolve(&Request {
                                    host: "regex.example",
                                    path,
                                    query: None,
                                });
                                std::hint::black_box(&outcome);
                                start.elapsed().as_nanos() as u64
                            })
                            .collect();
                        latencies.sort_unstable();
                        percentile(&latencies, 0.5)
                    };
                    let last = shape(n - 1)
                        .replace(r"(\d+)/(.*)", "42/x")
                        .replace(r"(\w+)", "wort")
                        .replace("(.*)", "x");
                    rows.push([
                        format!("{label}, {n} rules"),
                        format!(
                            "builds in {:.2} s; resolve p50: no match {}, last rule {}",
                            took.as_secs_f64(),
                            micros(miss("/nothing/here")),
                            micros(miss(&last))
                        ),
                    ]);
                    largest_ok = Some(n);
                    if took > Duration::from_secs(60) {
                        break;
                    }
                }
                Some(error) => {
                    let refused = validate_domain(&domain)
                        .err()
                        .and_then(|errors| errors.into_iter().next())
                        .map_or("passes".into(), |e| {
                            format!("refuses `{}` on {}", e.code.as_str(), e.field)
                        });
                    rows.push([
                        format!("{label}, {n} rules"),
                        format!(
                            "skipped after {:.2} s: {error}. `validate_domain` {refused}",
                            took.as_secs_f64()
                        ),
                    ]);
                    break;
                }
            }
        }
        report.notes.push(match largest_ok {
            Some(n) if n == *counts.last().expect("counts") => format!("{label}: one domain holds 100,000 regex rules, the per-domain rule limit, without hitting the regex size limit."),
            Some(n) => format!("{label}: the largest tried regex rule count that builds is {n}. Above it `validate_domain` refuses the rules, and `Snapshot::build` leaves out a stored domain like it and builds the others."),
            None => format!("{label}: even 100 regex rules fail to build."),
        });
    }
    report.section("Regex rules in one domain").extend(rows);
}

// ---------------------------------------------------------------------------------------------
// Where it ran.

fn run(command: &[&str]) -> Option<String> {
    let out = Command::new(command[0]).args(&command[1..]).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn machine() -> String {
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    if cfg!(target_os = "macos") {
        let cpu = run(&["sysctl", "-n", "machdep.cpu.brand_string"]).unwrap_or_default();
        let memory = run(&["sysctl", "-n", "hw.memsize"])
            .and_then(|bytes| bytes.parse::<u64>().ok())
            .map_or_else(String::new, |bytes| format!("{} GB", bytes >> 30));
        let os = run(&["sw_vers", "-productVersion"]).unwrap_or_default();
        format!("{cpu}, {cores} cores, {memory}, macOS {os}")
    } else {
        let read = |path| std::fs::read_to_string(path).unwrap_or_default();
        let field = |text: &str, key: &str| {
            text.lines()
                .find(|line| line.starts_with(key))
                .and_then(|line| line.split(':').nth(1))
                .map(|value| value.trim().to_owned())
                .unwrap_or_default()
        };
        let cpu = field(&read("/proc/cpuinfo"), "model name");
        let memory = field(&read("/proc/meminfo"), "MemTotal");
        let os = run(&["uname", "-sr"]).unwrap_or_default();
        format!("{cpu}, {cores} cores, {memory}, {os}")
    }
}

fn commit() -> String {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let head = run(&["git", "-C", dir, "rev-parse", "--short", "HEAD"])
        .unwrap_or_else(|| "unknown".into());
    let dirty = run(&[
        "git",
        "-C",
        dir,
        "status",
        "--porcelain",
        "--untracked-files=no",
    ])
    .is_some_and(|status| !status.is_empty());
    if dirty {
        format!("{head} with uncommitted changes")
    } else {
        head
    }
}

fn today() -> String {
    run(&["date", "-u", "+%Y-%m-%d"]).unwrap_or_default()
}
