//! # web — the studio in a browser
//!
//! ```text
//!     cargo run -p web --release
//!     cargo run -p web --release -- samples/adding.easel
//!     cargo run -p web --release -- --open        and let the network in
//!     then open http://127.0.0.1:8088
//! ```
//!
//! ## Rooms
//!
//! One server holds many games. A room is a name in the address —
//! `?room=PEAR` — and the board, the seats and the post office all hang off
//! it. **A link is the invitation:** the first person to use a name makes the
//! room, so there is no create step, no list, and nothing to tidy if nobody
//! turns up.
//!
//! Somebody who asks for no room gets one anyway, so a person opening the
//! studio to draw is never made to think about rooms, and every link that
//! worked before this existed still works.
//!
//! See [`rooms`] for the alphabet — codes get read down a telephone, so it has
//! no letter that sounds like another — and for why a room ends by being
//! forgotten rather than by being left.
//!
//! ## Letting another machine in
//!
//! `--open` binds every interface instead of loopback. Off by default because
//! this server opens files by name, and a thing that reads files should not
//! appear on a network because somebody forgot that it could.
//!
//! **The game works over plain `http` on a network; the talking does not.** A
//! browser will not hand a page a microphone unless the page is a *secure
//! context* — `https`, or `localhost` — and on `http://192.0.2.10` the
//! microphone API is not blocked, it is **absent**, so the failure is a
//! `TypeError` about `undefined` rather than a refusal anybody could act on.
//!
//! The cheapest way round it needs no certificate at all: forward the port from
//! the other machine, so *its* browser is talking to `localhost`.
//!
//! ```text
//!     ssh -N -L 8088:localhost:8088 you@this-machine
//! ```
//!
//! ## Testing the talking with two tabs
//!
//! Two tabs on one machine is `localhost`, so the microphone works with no
//! certificate and nothing forwarded. Open `http://127.0.0.1:8088/studio`
//! twice and press the microphone in both. They get different names because
//! the peer id lives in `sessionStorage`, which is per-tab.
//!
//! Two things to know before deciding it is broken:
//!
//! - **Use headphones, or expect a howl.** Each tab's microphone hears the
//!   other tab's speaker. Echo cancellation is meant for a person in a room,
//!   not for two copies of the same page a centimetre apart.
//! - **Watch the meter rather than listening.** Sound arriving into a muted
//!   element is indistinguishable from no sound at all, so the level bars are
//!   the only honest answer to *is it connected*.
//!
//! ## Why a server and not WebAssembly
//!
//! Both put the drawing in a browser. WebAssembly needs a second compiler
//! target, a JavaScript glue generator and a bundler; a server needs `cargo
//! run` and a URL. Everything here is already pure Rust, so a server adds
//! nothing to the build — and this repository has spent some effort on not
//! needing a toolchain nobody asked for.
//!
//! If the round trip ever hurts, the same [`easel::wire`] format is what a
//! WebAssembly build would produce anyway, so that door stays open.
//!
//! ## What each side is for
//!
//! ```text
//!     Rust        what the drawing IS   -- shapes, poses, rules, the file
//!     the browser what it LOOKS like    -- a canvas, and real inputs
//! ```
//!
//! The split is not arbitrary. Everything that gave trouble in the desktop
//! window — a text caret, arrow keys, scrolling, a colour picker, a layout
//! that reflows, a font with lower case in it — is something a browser has had
//! for thirty years and I was writing by hand. None of it is mathematics, and
//! none of it was worth writing.
//!
//! Everything that *is* mathematics stays in Rust, tested, and does not move.
//!
//! ## Panning and zooming never reach here
//!
//! Shapes go over in the numbers the drawing is written in, and the browser
//! applies the view. So a drag of the paper is a matrix on the client at
//! whatever rate the hand moves. Only what changes the *drawing* is a request.
//!
//! ## One board, one lock
//!
//! There is a single drawing and a single person drawing it, so a mutex round
//! it is honest rather than lazy. If two people ever share one, the thing to
//! reach for is the event log this repository already believes in — send the
//! edits, not the state — and not a finer-grained lock.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use axum::extract::{Query, State};
use axum::http::header;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use easel::wire::Look;
use easel::{Action, Board, Tool};
use plotkit::Cx;
use serde::Deserialize;

use std::fmt::Write as _;

mod learn;
mod rooms;
mod talk;
mod trace;

/// Every room on this server, and what it takes to make another.
///
/// One lock over all of them rather than one each: a lock per room would be
/// the right shape if rooms were busy, and they are not — a room is four
/// people, and the work behind the lock is a scene, which is milliseconds.
/// Splitting it would buy nothing and cost the ability to reason about it.
struct House {
    rooms: rooms::Rooms<Studio>,
    /// What a new room starts from.
    file: String,
    began: std::time::Instant,
}

impl House {
    fn now(&self) -> f64 {
        self.began.elapsed().as_secs_f64()
    }

    /// The room by that name, opening the starting file if it is new.
    fn room(&mut self, name: &str) -> &mut Studio {
        let now = self.now();
        let file = self.file.clone();
        self.rooms.get(name, now, || {
            let mut board = Board::new();
            let say = if std::path::Path::new(&file).exists() {
                match board.load(&file) {
                    Ok(0) => String::new(),
                    Ok(bad) => format!("opened {file} -- {bad} lines lost"),
                    Err(e) => format!("could not open {file}: {e}"),
                }
            } else {
                String::new()
            };
            Studio { board, file: file.clone(), say, room: talk::Room::new(), began: std::time::Instant::now(), last_bot: 0.0, asked: 0.0, ticked: std::time::Instant::now(), last_scene: None }
        })
    }
}

type Shared = Arc<Mutex<House>>;

/// The drawing, and the one thing about it the browser cannot hold.
struct Studio {
    /// Who is in the room and what post is waiting for them. Only signalling —
    /// no voice passes through this server. See [`talk`].
    room: talk::Room,
    /// When the server started, so a peer's "last heard from" is a number
    /// rather than a clock reading.
    began: std::time::Instant,
    /// The board clock when a bot last played, so they do not play instantly.
    last_bot: f64,
    /// The last drawing built, and what it was built from.
    ///
    /// See [`scene_for`]. Keyed on what the drawing actually depends on, which
    /// is **not** the clock — that was the whole bug.
    last_scene: Option<Drawn>,
    /// When the rules were last asked whether anything had become true.
    asked: f64,
    /// When the clock was last moved on.
    ///
    /// **The room owns its clock.** Every browser used to send its own tick to
    /// the same board, so two players ran the game at twice real time and four
    /// at four times -- and each tick cost a whole scene. The server advances
    /// it once by however long has really passed, however many people are
    /// watching.
    ticked: std::time::Instant,
    board: Board,
    file: String,
    say: String,
}

#[tokio::main]
async fn main() {
    // `--open` puts the server on every interface so another machine on the
    // same network can reach it. Off by default, and deliberately: this server
    // opens files by name, and a thing that reads files should not appear on a
    // network because somebody forgot it could.
    let open = std::env::args().any(|a| a == "--open");
    let file = std::env::args()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .unwrap_or_else(|| "drawing.easel".to_string());
    let mut board = Board::new();
    let mut say = String::new();
    if std::path::Path::new(&file).exists() {
        say = match board.load(&file) {
            Ok(0) => format!("opened {file}"),
            Ok(bad) => format!("opened {file} -- {bad} lines lost"),
            Err(e) => format!("could not open {file}: {e}"),
        };
        println!("{say}");
    }

        // The room somebody alone in the studio is in, opened with whatever file
    // was named on the command line. Every other room starts from the same
    // file, which is what makes a link an invitation to *this* game.
    let mut house = House { rooms: rooms::Rooms::new(), file: file.clone(), began: std::time::Instant::now() };
    let now = house.now();
    house.rooms.get(rooms::ALONE, now, || Studio {
        board,
        file,
        say,
        room: talk::Room::new(),
        began: std::time::Instant::now(),
        last_bot: 0.0,
        asked: 0.0,
        ticked: std::time::Instant::now(),
        last_scene: None,
    });
    let shared: Shared = Arc::new(Mutex::new(house));
    let app = Router::new()
        .route("/", get(home))
        .route("/studio", get(page))
        .route("/list", get(list_files))
        .route("/app.js", get(js))
        .route("/app.css", get(css))
        .route("/scene", get(scene))
        .route("/do", post(act))
        .route("/talk", post(chat))
        .route("/room", post(new_room))
        // The daily mathematics. No state, no room, nothing stored -- see
        // [`learn`]. Two routes because a page and its data are two things.
        .route("/learn", get(learn_page))
        .route("/learn.js", get(learn_js))
        .route("/learn.css", get(learn_css))
        .route("/home.css", get(home_css))
        // Shared by the front door and the lesson page: the six figure
        // renderers. One copy, so a picture cannot mean one thing on the first
        // page and another inside.
        .route("/figure.js", get(figure_js))
        // THE CHARACTER WORKSHOP. `/make/who.json` is the only place the
        // geometry of a character is worked out, so the page can hold no copy
        // of it to drift.
        .route("/make", get(make_page))
        .route("/make.js", get(make_js))
        .route("/make.css", get(make_css))
        .route("/cutout.js", get(cutout_js))
        .route("/gap.js", get(gap_js))
        .route("/make/who.json", get(who_json))
        .route("/play", get(play_page))
        .route("/play.js", get(play_js))
        .route("/play/hop.json", get(hop_json))
        .route("/flap", get(flap_page))
        .route("/flap.js", get(flap_js))
        .route("/flap.css", get(flap_css))
        .route("/flap/level.json", get(level_json))
        // The engine itself, for the one page that cannot wait for an answer.
        .route("/engine.wasm", get(engine_wasm))
        .route("/fart.wav", get(fart_wav))
        .route("/sfx/{name}", get(sfx_wav))
        .route("/sfx/tune.wav", post(tune_wav))
        .route("/noise", get(noise_page))
        .route("/noise.js", get(noise_js))
        .route("/noise/wave.json", get(wave_json))
        .route("/mission", get(quest_page))
        .route("/quest.js", get(quest_js))
        .route("/quest.css", get(quest_css))
        .route("/mission/world.json", get(quest_json))
        .route("/listen", get(listen_page))
        .route("/listen.js", get(listen_js))
        .route("/listen/analyse", post(analyse))
        .route("/learn/day.json", get(learn::day_json))
        // Both absent unless `STUDIO_TRACE` is set -- see [`trace`].
        .route("/tell", post(tell))
        .route("/trace", get(read_trace))
        .with_state(shared);

    let at = SocketAddr::from((if open { [0, 0, 0, 0] } else { [127, 0, 0, 1] }, 8088));
    // A plain `expect` here says "could not take the port" and nothing else,
    // which is the least useful thing it could say: the reason is almost always
    // a server from an earlier run still holding it, and the symptom is a
    // browser quietly showing you a page built before your last change.
    let listener = match tokio::net::TcpListener::bind(at).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("could not take port 8088: {e}");
            eprintln!();
            eprintln!("  Almost certainly an older copy of this server is still running, and");
            eprintln!("  your browser has been talking to IT -- showing a page built before");
            eprintln!("  whatever you just changed. Stop it and try again:");
            eprintln!("    lsof -ti:8088 | xargs kill        (or: pkill -f target/.*/web)");
            std::process::exit(1);
        }
    };
    println!("http://127.0.0.1:8088");
    if open {
        println!("open to the network on port 8088 -- find this machine's address with `ip addr` or `ipconfig`");
        println!();
        // The one text, from the one place that is tested for it.
        if let Some(why) = talk::Room::advice(false, "0.0.0.0") {
            println!("  NOTE ON VOICE: {why}");
        }
        println!("  It is not blocked, it is ABSENT -- the page fails with a TypeError.");
        println!("  The game itself works over http perfectly well; only the talking does not.");
        println!();
        println!("  Three ways round it, cheapest first:");
        println!("   1. From the other machine, forward the port so its browser sees");
        println!("      localhost -- which IS a secure context, with no certificate:");
        println!("        ssh -N -L 8088:localhost:8088 you@this-machine");
        println!("      then open http://localhost:8088 there.");
        println!("   2. Tell that browser to trust this origin. In Chrome, at");
        println!("      chrome://flags/#unsafely-treat-insecure-origin-as-secure,");
        println!("      add http://<this machine>:8088 and restart it.");
        println!("   3. Put it behind https properly -- a reverse proxy or a tunnel.");
        println!();
        println!("  To try the talking WITHOUT another machine: open this page twice on");
        println!("  this one. Two tabs are two peers. Use headphones -- each tab's");
        println!("  microphone hears the other's speaker -- and watch the level bars");
        println!("  rather than listening, since audio arriving into a muted element");
        println!("  sounds exactly like no audio at all.");
        println!();
    } else {
        println!("(only this machine -- pass --open to let others on the network in)");
    }
    axum::serve(listener, app).await.expect("the server stopped");
}

/// A number that changes whenever the page's own code does.
///
/// **Because "hard-reload it" is not a fix.** Three times running, a change was
/// deployed, tested, and reported as not working -- and the browser was serving
/// a copy of `app.js` from before the change. That is not the user's mistake: a
/// page that ships new behaviour under an old URL is asking to be cached.
///
/// So the assets are fetched as `/app.js?v=<this>`, a different URL the moment
/// their contents differ, which the browser fetches because it has never seen
/// it. The HTML is never cached, since it carries the number.
///
/// FNV over the two files, worked out once. Same trick and same reasoning about
/// non-cryptographic hashes as `easel::wire::still_mark`.
fn assets_version() -> u64 {
    use std::sync::OnceLock;
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for part in [
            include_str!("../static/app.js"),
            include_str!("../static/app.css"),
            include_str!("../static/learn.js"),
            include_str!("../static/learn.css"),
            include_str!("../static/figure.js"),
            include_str!("../static/home.css"),
            include_str!("../static/cutout.js"),
            include_str!("../static/make.js"),
            include_str!("../static/make.css"),
            include_str!("../static/flap.js"),
            include_str!("../static/flap.css"),
            include_str!("../static/noise.js"),
            include_str!("../static/listen.js"),
            include_str!("../static/quest.js"),
            include_str!("../static/quest.css"),
            include_str!("../static/play.js"),
            include_str!("../static/gap.js"),
        ] {
            for b in part.as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        }
        h
    })
}

/// Stamp the asset version into a page, and refuse to let the page be cached.
fn served(html: &'static str) -> impl IntoResponse {
    let v = assets_version();
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        html.replace("/app.js", &format!("/app.js?v={v}"))
            .replace("/app.css", &format!("/app.css?v={v}"))
            .replace("/learn.js", &format!("/learn.js?v={v}"))
            .replace("/learn.css", &format!("/learn.css?v={v}"))
            .replace("/home.css", &format!("/home.css?v={v}"))
            .replace("/figure.js", &format!("/figure.js?v={v}"))
            .replace("/cutout.js", &format!("/cutout.js?v={v}"))
            .replace("/make.js", &format!("/make.js?v={v}"))
            .replace("/make.css", &format!("/make.css?v={v}"))
            .replace("/play.js", &format!("/play.js?v={v}"))
            .replace("/gap.js", &format!("/gap.js?v={v}"))
            // Pages that write `?v=ASSETS` themselves. **This line was
            // missing and nothing said so**: the literal text shipped as the
            // version, so /flap.js went out as `?v=ASSETS` with a year of
            // immutable caching behind it -- a URL that can never change,
            // which means a returning visitor pinned to yesterday's script
            // for a year. It looked right in every browser that had never
            // been there before, which is every browser in testing.
            .replace("v=ASSETS", &format!("v={v}")),
    )
}

/// Every page this server serves, for the checks that have to see all of them.
#[cfg(test)]
const PAGES: &[(&str, &str)] = &[
    ("home.html", include_str!("../static/home.html")),
    ("index.html", include_str!("../static/index.html")),
    ("learn.html", include_str!("../static/learn.html")),
    ("make.html", include_str!("../static/make.html")),
    ("play.html", include_str!("../static/play.html")),
    ("flap.html", include_str!("../static/flap.html")),
    ("noise.html", include_str!("../static/noise.html")),
    ("listen.html", include_str!("../static/listen.html")),
    ("quest.html", include_str!("../static/quest.html")),
];

async fn home() -> impl IntoResponse {
    served(include_str!("../static/home.html"))
}

async fn page() -> impl IntoResponse {
    served(include_str!("../static/index.html"))
}

/// The daily mathematics page.
///
/// Its own stylesheet and script rather than lines added to the studio's. The
/// studio is a dark drawing surface with a toolbar; this is read in the
/// morning, often aloud, often on a phone held by a child. They share a
/// palette and nothing else, and keeping them apart means a change to one
/// cannot disturb the other.
async fn learn_page() -> impl IntoResponse {
    served(include_str!("../static/learn.html"))
}

async fn learn_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/learn.js"),
    )
}

/// The front door's own stylesheet.
///
/// Warm and light, in the lesson page's palette rather than the studio's dark
/// one -- the door opens onto the mathematics, so it should look like it. See
/// the top of `home.css`.
async fn home_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/home.css"),
    )
}

/// The six figure renderers, shared by both pages that draw them.
async fn figure_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/figure.js"),
    )
}

async fn make_page() -> impl IntoResponse {
    served(include_str!("../static/make.html"))
}

async fn make_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/make.js"),
    )
}

async fn gap_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/gap.js"),
    )
}

async fn flap_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/flap.js"),
    )
}

async fn flap_css() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")],
        include_str!("../static/flap.css"),
    )
}

async fn flap_page() -> impl IntoResponse {
    served(include_str!("../static/flap.html"))
}

/// The engine, compiled for the browser.
///
/// **This file is built, not written**, and it is committed so that the server
/// image needs no wasm toolchain:
///
/// ```text
///     cargo build -p wasm --target wasm32-unknown-unknown --release
///     cp target/wasm32-unknown-unknown/release/wasm.wasm web/static/engine.wasm
/// ```
///
/// Which means it can go stale against the `physics` it was built from, and a
/// stale copy would be the worst kind of drift: the page and the server would
/// disagree about gravity and both would look fine. `scripts/check-wasm.mjs`
/// flies the same flight both ways and refuses to let them differ.
async fn engine_wasm() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/wasm"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_bytes!("../static/engine.wasm").as_slice(),
    )
}

/// A fart, rendered.
///
/// Sent as sound rather than as instructions for making a sound, for the same
/// reason the shapes are sent as shapes: the formula lives in one place, and
/// `sound::kit::fart` is tested -- it has to fall in pitch, outlast a smaller
/// one, and stay under Nyquist. A page synthesising its own would be promising
/// a noise nothing checked.
async fn fart_wav(Query(q): Query<FartAsk>) -> impl IntoResponse {
    // 22050, not 44100. Nyquist asks for more than twice the highest thing in
    // the sound, and the loudest, brightest fart there is tops out near
    // 5.6 kHz -- `no_fart_aliases_at_the_rate_it_will_be_played_at` holds the
    // claim. Half the rate is half the bytes down somebody's phone.
    const RATE: u32 = 22_050;
    let samples = render_fart(&q.shape(), RATE);
    (
        [
            (header::CONTENT_TYPE, "audio/wav"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        sound::wav::chunks(&samples, RATE).concat(),
    )
}

/// A corridor to fly, by number.
///
/// The walls come from Rust because the guarantee does: `Corridor::make` is
/// only allowed to build one that `Corridor::fly` can get through, and that is
/// checked for four hundred seeds before any of them is served. A page that
/// scattered its own walls would be able to build one nobody can fly, and
/// would have no way of knowing it had.
async fn level_json(Query(q): Query<LevelAsk>) -> impl IntoResponse {
    use physics::flap::Corridor;
    use shapes::cutout::Character;

    let who = match q.c.as_deref() {
        Some(c) if !c.is_empty() => Character::from_code(c),
        _ => Character::starter(),
    };
    let seed = q.seed.unwrap_or(1);
    let corridor = Corridor::make(seed, q.walls.unwrap_or(30).clamp(4, 120));
    let (from, launch) = corridor.start();
    let walls = corridor
        .walls
        .iter()
        .map(|w| format!("{{\"at\":{:.3},\"low\":{:.3},\"high\":{:.3}}}", w.at, w.low, w.high))
        .collect::<Vec<_>>()
        .join(",");
    (
        [(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "no-store")],
        format!(
            "{{\"seed\":{seed},\"who\":{},\"across\":{:.3},\"g\":{:.3},\"tau\":{:.3},\"push\":{:.3},\
             \"floor\":{:.3},\"ceiling\":{:.3},\"from\":[{:.3},{:.3}],\"launch\":[{:.3},{:.3}],\
             \"thick\":{:.3},\"halfW\":{:.3},\"halfH\":{:.3},\
             \"tick\":{:.6},\"flyable\":{},\"walls\":[{walls}]}}",
            who.json(),
            corridor.across,
            corridor.fall.g,
            corridor.fall.tau.unwrap_or(0.0),
            corridor.push,
            corridor.floor,
            corridor.ceiling,
            from.re,
            from.im,
            launch.re,
            launch.im,
            corridor.thick,
            corridor.half_w,
            corridor.half_h,
            physics::flap::TICK,
            corridor.flyable(),
        ),
    )
}

/// Every knob on [`sound::kit::Fart`], all optional.
///
/// Anything left out keeps the value `Fart::of(push)` chose, so `?push=0.7`
/// still works and `/noise` can override one thing at a time without having to
/// restate the rest.
#[derive(Deserialize)]
struct FartAsk {
    push: Option<f64>,
    pitch: Option<f64>,
    to: Option<f64>,
    slide: Option<f64>,
    harmonics: Option<usize>,
    decay: Option<f64>,
    attack: Option<f64>,
    flutter: Option<f64>,
    depth: Option<f64>,
    breath: Option<f64>,
    cut: Option<f64>,
    gain: Option<f64>,
}

impl FartAsk {
    fn shape(&self) -> sound::kit::Fart {
        let base = sound::kit::Fart::of(self.push.unwrap_or(0.6).clamp(0.0, 1.0));
        sound::kit::Fart {
            pitch: self.pitch.unwrap_or(base.pitch).clamp(20.0, 900.0),
            to: self.to.unwrap_or(base.to).clamp(10.0, 900.0),
            slide: self.slide.unwrap_or(base.slide).clamp(0.005, 2.0),
            harmonics: self.harmonics.unwrap_or(base.harmonics).clamp(1, 64),
            decay: self.decay.unwrap_or(base.decay).clamp(0.01, 2.0),
            attack: self.attack.unwrap_or(base.attack).clamp(0.0, 0.5),
            flutter: self.flutter.unwrap_or(base.flutter).clamp(0.0, 120.0),
            depth: self.depth.unwrap_or(base.depth).clamp(0.0, 0.99),
            breath: self.breath.unwrap_or(base.breath).clamp(0.0, 1.0),
            cut: self.cut.unwrap_or(base.cut).clamp(60.0, 8000.0),
            gain: self.gain.unwrap_or(base.gain).clamp(0.0, 1.0),
        }
    }
}

/// Render a shape to samples, trimmed and faded. Shared by the sound and the
/// picture of it, so what you see is exactly what you hear.
fn render_fart(shape: &sound::kit::Fart, rate: u32) -> Vec<f64> {
    let mut mixer = sound::Mixer::new();
    for v in shape.voices() {
        mixer.strike(v);
    }
    let mut buf = vec![0.0f32; (2.2 * f64::from(rate)) as usize];
    mixer.fill(&mut buf, 1, rate);
    let loudest = buf.iter().fold(0.0f32, |a, s| a.max(s.abs())).max(1e-9);
    let heard = buf.iter().rposition(|s| s.abs() > loudest / 200.0).map_or(1, |i| i + 1);
    // Make `gain` mean what it says. A `Timbre` is divided by the sum of its
    // parts so it can never clip, which left the default fart peaking at 0.29
    // -- ten decibels down, for no reason the person turning the knob could
    // see. Scaling to the gain asked for keeps the knob honest and keeps the
    // relative loudness of a big fart over a small one, because `Fart::of`
    // raises the gain with the push.
    let want = shape.gain.clamp(0.0, 1.0) * 0.95;
    let scale = if loudest > 1e-6 { f64::from(want as f32 / loudest) } else { 1.0 };
    let mut samples: Vec<f64> = buf[..heard].iter().map(|&s| f64::from(s) * scale).collect();
    // Ease the cut: stopping a wave mid-cycle is a step, and a step clicks.
    let fade = ((0.02 * f64::from(rate)) as usize).min(samples.len());
    let n = samples.len();
    if fade > 0 {
        for (i, v) in samples[n - fade..].iter_mut().enumerate() {
            *v *= 1.0 - i as f64 / fade as f64;
        }
    }
    samples
}

/// Every other noise the game makes.
///
/// **None of these is a recording.** `sound::kit` builds each one out of the
/// same Fourier series and the same `e^{-t/tau}` as the pictures -- "if you
/// can read the maths you can predict the sound, which is the entire point"
/// -- so the whole sound design of the game is a few dozen numbers and costs
/// nothing to serve. Rendered here rather than synthesised in the page for
/// the same reason the shapes are: the formula lives in one place and that
/// place is tested.
async fn sfx_wav(
    axum::extract::Path(name): axum::extract::Path<String>,
    Query(q): Query<SfxAsk>,
) -> axum::response::Response {
    const RATE: u32 = 22_050;
    let strength = q.strength.unwrap_or(0.6).clamp(0.0, 1.0);
    let samples = match name.trim_end_matches(".wav") {
        // A landing. Louder, brighter and shorter the harder it was.
        "bounce" => from_voices(vec![sound::kit::bounce(strength)], RATE),
        // Picking something up.
        "tap" => from_voices(vec![sound::kit::tap()], RATE),
        "step" => sound::noise::render(&sound::kit::step(), RATE),
        // A place refusing an armful.
        "cut" => sound::noise::render(&sound::kit::cut(), RATE),
        // A place taking one.
        "home" => sound::noise::render(&sound::kit::home(), RATE),
        "music" => sound::noise::render(&tune(q.day.as_deref()), RATE),
        _ => return (axum::http::StatusCode::NOT_FOUND, "no such noise").into_response(),
    };
    let samples: Vec<f64> = samples.iter().map(|&s| f64::from(s)).collect();
    (
        [
            (header::CONTENT_TYPE, "audio/wav"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        sound::wav::chunks(&samples, RATE).concat(),
    )
        .into_response()
}

/// What a `/sfx/` request may ask for.
#[derive(Deserialize)]
struct SfxAsk {
    /// How hard it happened, 0 to 1. Ignored by the noises that have no
    /// strength -- a footstep is a footstep.
    strength: Option<f64>,
    /// Which day's tune, so the music changes with the world.
    day: Option<String>,
}

/// Strike some voices and render what comes out.
fn from_voices(voices: Vec<sound::mixer::Voice>, rate: u32) -> Vec<f32> {
    let mut mixer = sound::Mixer::new();
    // Long enough for the slowest thing in the kit to die away on its own.
    // Trimming to where it actually went quiet happens below, so an over-
    // estimate here costs nothing and an under-estimate clips the tail.
    let mut longest: f64 = 0.4;
    for v in voices {
        if let sound::mixer::Source::Note(t) = &v.source {
            longest = longest.max(t.decay * 6.0 + t.attack);
        }
        mixer.strike(v);
    }
    let mut buf = vec![0.0f32; ((longest + 0.1) * f64::from(rate)) as usize];
    mixer.fill(&mut buf, 1, rate);
    // Cut it where it stopped being audible, so a short knock is not padded
    // out with half a second of silence down somebody's phone.
    let loudest = buf.iter().fold(0.0f32, |a, s| a.max(s.abs())).max(1e-9);
    let heard = buf.iter().rposition(|s| s.abs() > loudest / 200.0).map_or(1, |i| i + 1);
    buf.truncate(heard);
    fade_out(&mut buf, rate);
    buf
}

/// Ease the last 20ms to nothing. Stopping a wave mid-cycle is a step, and a
/// step clicks -- the same reason `render_fart` does it.
fn fade_out(buf: &mut [f32], rate: u32) {
    let fade = ((0.02 * f64::from(rate)) as usize).min(buf.len());
    let n = buf.len();
    if fade == 0 {
        return;
    }
    for (i, v) in buf[n - fade..].iter_mut().enumerate() {
        *v *= 1.0 - i as f32 / fade as f32;
    }
}

/// **Play a tune somebody wrote.**
///
/// POST the text of a `.tune` file and get back what it sounds like. This is
/// the "uploaded at play time" half of the owner's question on 31 December:
/// his voice becomes a `voice` line -- eleven numbers measured by
/// `sound::listen` from a recording of him -- and the notes are the lines
/// under it, so the thing that gets uploaded is a few hundred bytes of text he
/// can open and edit rather than a megabyte of WAV he cannot.
///
/// Nothing here trusts the file. `Tune::from_text` skips a line it cannot read
/// instead of failing, clamps everything that reaches the synthesiser, and the
/// length is capped below -- a tune is text from outside, and text from
/// outside does not get to decide how much memory to allocate.
async fn tune_wav(body: String) -> axum::response::Response {
    const RATE: u32 = 22_050;
    const LONGEST: f64 = 120.0;

    let tune = sound::tune::Tune::from_text(&body);
    if tune.notes.is_empty() {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            "no notes in that tune -- a `note <beat> <voice> <push>` line needs a \
             `voice <name> ...` line above it",
        )
            .into_response();
    }
    let seconds = tune.length().clamp(0.1, LONGEST);
    let mut mixer = sound::Mixer::new();
    let mut buf = vec![0.0f32; (seconds * f64::from(RATE)) as usize];
    // Each note is struck at its own moment, so the mixer is filled in pieces
    // and every voice keeps its own clock -- which is what makes the block
    // size inaudible.
    let mut at = 0usize;
    let mut notes = tune.voices_at();
    notes.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (when, shape) in notes {
        let mark = ((when * f64::from(RATE)) as usize).min(buf.len());
        if mark > at {
            mixer.fill(&mut buf[at..mark], 1, RATE);
            at = mark;
        }
        for v in shape.voices() {
            mixer.strike(v);
        }
    }
    if at < buf.len() {
        mixer.fill(&mut buf[at..], 1, RATE);
    }
    // Never clip, whatever was asked for.
    let loudest = buf.iter().fold(0.0f32, |a, s| a.max(s.abs()));
    if loudest > 0.95 {
        let scale = 0.95 / loudest;
        for s in &mut buf {
            *s *= scale;
        }
    }
    fade_out(&mut buf, RATE);
    let samples: Vec<f64> = buf.iter().map(|&s| f64::from(s)).collect();
    (
        [(header::CONTENT_TYPE, "audio/wav"), (header::CACHE_CONTROL, "no-store")],
        sound::wav::chunks(&samples, RATE).concat(),
    )
        .into_response()
}

/// **A tune to leave playing, if you want one.**
///
/// Eight seconds, and it loops because it begins and ends in silence rather
/// than because anything was crossfaded: the last note is struck at 6.6s with
/// a short decay, so there is nothing still sounding when the buffer wraps.
/// A seam you can hear is a seam, however cleverly it was hidden.
///
/// Every note comes from a **minor pentatonic** scale, which is the cheapest
/// trick in music: no two notes in it clash, so a tune picked at random out
/// of one cannot come out wrong. That is what makes it safe to let the date
/// choose the notes.
fn tune(day: Option<&str>) -> Vec<sound::noise::Grain> {
    // The scale, in semitones above the root.
    const STEPS: [i32; 5] = [0, 3, 5, 7, 10];
    const BEAT: f64 = 0.4;
    const BEATS: usize = 20;

    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    for b in day.unwrap_or("today").bytes() {
        seed = (seed ^ u64::from(b)).wrapping_mul(0x100_0000_01B3);
    }
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    let root = -24.0; // two octaves below A440, a comfortable low A
    let mut out = Vec::new();
    for b in 0..BEATS {
        let at = b as f64 * BEAT;
        // A low note on every fourth beat: the floor the rest sits on.
        if b % 4 == 0 {
            let k = STEPS[(next() % 2) as usize];
            out.push(sound::noise::Grain::note(
                at,
                sound::pitch::from_a(root + f64::from(k)),
                0.5,
                0.22,
            ));
        }
        // And a melody note on most of them. A rest is part of a tune.
        if next() % 5 != 0 {
            let k = STEPS[(next() % 5) as usize];
            let octave = if next() % 4 == 0 { 12.0 } else { 0.0 };
            out.push(sound::noise::Grain::note(
                at,
                sound::pitch::from_a(root + 24.0 + f64::from(k) + octave),
                0.26,
                0.13,
            ));
        }
    }
    out
}

/// The sound as a picture: the loudest and quietest sample in each of 420
/// buckets, which is how a waveform is actually drawn.
async fn wave_json(Query(q): Query<FartAsk>) -> impl IntoResponse {
    const RATE: u32 = 22_050;
    let shape = q.shape();
    let samples = render_fart(&shape, RATE);
    let buckets = 420usize;
    let per = (samples.len() / buckets).max(1);
    let bars: Vec<String> = samples
        .chunks(per)
        .take(buckets)
        .map(|c| {
            let lo = c.iter().fold(f64::INFINITY, |a, &b| a.min(b));
            let hi = c.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
            format!("[{lo:.4},{hi:.4}]")
        })
        .collect();
    let f = &shape;
    (
        [(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "no-store")],
        format!(
            "{{\"seconds\":{:.4},\"bars\":[{}],\"shape\":{{\"pitch\":{:.2},\"to\":{:.2},\
             \"slide\":{:.4},\"harmonics\":{},\"decay\":{:.4},\"attack\":{:.4},\
             \"flutter\":{:.2},\"depth\":{:.3},\"breath\":{:.3},\"cut\":{:.0},\"gain\":{:.3}}}}}",
            samples.len() as f64 / f64::from(RATE),
            bars.join(","),
            f.pitch,
            f.to,
            f.slide,
            f.harmonics,
            f.decay,
            f.attack,
            f.flutter,
            f.depth,
            f.breath,
            f.cut,
            f.gain
        ),
    )
}

/// Take a recording apart.
///
/// The body is raw 16-bit mono samples, little-endian -- not a WAV, not an
/// MP3, nothing to decode. The browser already has the numbers after
/// `decodeAudioData`, so sending anything else would mean encoding them just
/// to take them apart again at this end.
///
/// What comes back is a [`sound::kit::Fart`] that would make roughly this
/// noise, plus the three pictures worth seeing: which harmonics are in it,
/// where the pitch went, and how the loudness moved.
async fn analyse(Query(q): Query<AnalyseAsk>, body: axum::body::Bytes) -> impl IntoResponse {
    let rate = q.rate.unwrap_or(22_050.0).clamp(8_000.0, 48_000.0);
    let samples: Vec<f64> =
        body.chunks_exact(2).map(|b| f64::from(i16::from_le_bytes([b[0], b[1]])) / 32_768.0).collect();

    if samples.len() < 512 {
        return (
            [(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "no-store")],
            "{\"heard\":false,\"why\":\"too short to take apart\"}".to_string(),
        );
    }

    let shape = sound::listen::listen(&samples, rate);
    let track = sound::listen::pitch_track(&samples, rate, 48);
    let env = sound::listen::envelope(&samples, rate, 0.006);

    // The harmonics, as a share of the biggest -- which is what a picture of a
    // spectrum actually shows.
    //
    // Asked ALONG THE GLIDE, because this sound's pitch is moving and a
    // standing-still spectrum of a moving pitch is mush. See
    // `sound::listen::along_glide`.
    let (from, to, tau) = sound::listen::glide_of(&samples, rate);
    let look = &samples[..samples.len().min((rate * (tau * 3.0).clamp(0.08, 0.6)) as usize)];
    let amps: Vec<f64> = (1..=24)
        .map(|n| {
            if shape.pitch * n as f64 >= rate / 2.0 {
                0.0
            } else {
                sound::listen::along_glide(look, rate, from, to, tau, f64::from(n))
            }
        })
        .collect();
    let biggest = amps.iter().fold(0.0f64, |a, &b| a.max(b)).max(1e-12);

    let f = &shape;
    let json = format!(
        "{{\"heard\":true,\"seconds\":{:.3},\"rate\":{rate:.0},\
         \"harmonics\":[{}],\"pitchTrack\":[{}],\"envelope\":[{}],\
         \"shape\":{{\"pitch\":{:.2},\"to\":{:.2},\"slide\":{:.4},\"harmonics\":{},\
         \"decay\":{:.4},\"attack\":{:.4},\"flutter\":{:.2},\"depth\":{:.3},\
         \"breath\":{:.3},\"cut\":{:.0},\"gain\":{:.3}}}}}",
        samples.len() as f64 / rate,
        amps.iter().map(|a| format!("{:.4}", a / biggest)).collect::<Vec<_>>().join(","),
        track.iter().map(|p| format!("{p:.1}")).collect::<Vec<_>>().join(","),
        env.iter().map(|v| format!("{v:.4}")).collect::<Vec<_>>().join(","),
        f.pitch,
        f.to,
        f.slide,
        f.harmonics,
        f.decay,
        f.attack,
        f.flutter,
        f.depth,
        f.breath,
        f.cut,
        f.gain
    );
    ([(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "no-store")], json)
}

#[derive(Deserialize)]
struct AnalyseAsk {
    rate: Option<f64>,
}

/// A world to walk about in, with a rocket to build in it.
///
/// This replaced a launch console on 2026-12-31, the same day it shipped. The
/// console was ten sheets with a number to tap on each; the owner looked at it
/// and said he wanted something his child could play, with a character moving
/// about and finding things. See `lessons::quest` for what that changed.
async fn quest_page() -> impl IntoResponse {
    served(include_str!("../static/quest.html"))
}

async fn quest_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/quest.js"),
    )
}

async fn quest_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/quest.css"),
    )
}

#[derive(serde::Deserialize)]
struct QuestAsk {
    /// `2026-12-31`. Absent is today; unparseable falls back to today rather
    /// than erroring, because a mangled bookmark should still get a world.
    day: Option<String>,
    attempt: Option<u32>,
    /// The character they built at `/make`, as its code. Absent is the starter.
    c: Option<String>,
}

/// Today's world, with the player's own character in it.
async fn quest_json(Query(q): Query<QuestAsk>) -> impl IntoResponse {
    use shapes::cutout::Character;
    let day = q
        .day
        .as_deref()
        .and_then(lessons::parse_iso)
        .unwrap_or_else(learn::utc_today);
    let who = match q.c.as_deref() {
        Some(c) if !c.is_empty() => Character::from_code(c),
        _ => Character::starter(),
    };
    let world = lessons::quest::quest(day, q.attempt.unwrap_or(0), who.json());
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        world.json(),
    )
}

async fn listen_page() -> impl IntoResponse {
    served(include_str!("../static/listen.html"))
}

async fn listen_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/listen.js"),
    )
}

async fn noise_page() -> impl IntoResponse {
    served(include_str!("../static/noise.html"))
}

async fn noise_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/noise.js"),
    )
}

#[derive(Deserialize)]
struct LevelAsk {
    c: Option<String>,
    seed: Option<u64>,
    walls: Option<usize>,
}

async fn cutout_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/cutout.js"),
    )
}

async fn play_page() -> impl IntoResponse {
    served(include_str!("../static/play.html"))
}

async fn play_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/play.js"),
    )
}

async fn make_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/make.css"),
    )
}

#[derive(Deserialize)]
struct HopAsk {
    c: Option<String>,
    angle: Option<f64>,
    speed: Option<f64>,
    gap: Option<f64>,
    /// When the puff is spent, in seconds after the launch.
    puff: Option<f64>,
    /// How much it is worth, in metres a second. The lesson decides this, not
    /// the page -- a bench that invented its own fart would be promising a
    /// jump `well_formed` never checked.
    p: Option<f64>,
}

/// One throw, solved. The page draws the answer; it never works one out.
///
/// The arc comes back as points already sampled, because the alternative is
/// the page holding its own copy of the equations -- which is the exact
/// mirror that has cost this project a screenshot every time it has been
/// allowed to happen.
async fn hop_json(Query(q): Query<HopAsk>) -> impl IntoResponse {
    use physics::fall::{gravity::EARTH, Fall};
    use physics::hop::Hop;
    use plotkit::Cx;
    use shapes::cutout::Character;

    let who = match q.c.as_deref() {
        Some(c) if !c.is_empty() => Character::from_code(c),
        _ => Character::starter(),
    };
    // A finger cannot set more than a degree, and the extremes are no fun:
    // nothing at 2 degrees and nothing at 89 either.
    let angle = q.angle.unwrap_or(45.0).clamp(5.0, 85.0);
    let speed = q.speed.unwrap_or(9.0).clamp(4.0, 14.0);
    let fall = Fall::vacuum(EARTH);
    let from = Cx::new(0.0, 0.0);
    let mut hop = Hop::aimed(fall, from, speed, angle.to_radians());
    // One puff, mid-air, straight UP -- because that is what a fart aimed
    // downwards does, and because up is the direction that makes the round
    // worth playing: it buys hang time and leaves your across-speed exactly
    // as it was. Nothing changes how fast you are going across the page once
    // you have left the ledge, which is the whole of the lesson this sits in.
    let p = q.p.unwrap_or(0.0).clamp(0.0, 20.0);
    // NOT BEFORE THE TOP. The hang time a puff buys is
    //     [ p + sqrt( (v sin t)^2 + 2 u p + p^2 ) - v sin t ] / g
    // which grows with `u`, the speed you are still going UP at. So if a puff
    // could be spent at any moment the best moment would always be the first
    // one -- tap instantly, every time, and "when" would not be a decision at
    // all. On the way down `u` is at its largest exactly at the top, so
    // forbidding it on the way up turns the apex into the right answer rather
    // than a consolation. It is also the funnier rule.
    //
    // Enforced here and not only in the page, because the page is not where a
    // guarantee can live.
    let (apex_t, apex) = hop.apex(0.0);
    let mut puffed_at = None;
    if let (Some(t), true) = (q.puff, p > 0.0) {
        // A hair early is still the top. `apexAt` goes out rounded to three
        // decimals, so a page that taps at exactly the instant it was TOLD was
        // the top would otherwise be refused -- a correct tap doing nothing,
        // which reads as a broken button. The grace is wider than the rounding
        // and far narrower than a person, and the puff is then applied AT the
        // top, so nobody gains anything by tapping early.
        if t >= apex_t - 0.02 {
            let t = t.max(apex_t);
            hop = hop.puff(t, Cx::new(0.0, p));
            puffed_at = Some(t);
        }
    }
    let lands = hop.lands(0.0).unwrap_or(0.0);
    let range = hop.at(lands).re;
    // The sandbox clamps the gap to something this push can beat, so /play can
    // never set one nobody can cross. A LESSON may deliberately set a wider
    // one -- the fart round's whole point is that aiming alone is not enough --
    // so the clamp lifts once a puff is on the table. `well_formed` is what
    // guarantees those, and it is stricter than this line could be.
    let (_, best) = Hop::furthest(fall, from, speed, 0.0);
    let ceiling = if p > 0.0 { best * 4.0 } else { best * 0.85 };
    let gap = q.gap.unwrap_or(4.0).clamp(1.0, ceiling);

    // How far this push could POSSIBLY go, fart included. The page frames the
    // picture by this, so it must cover the best puffed throw -- otherwise a
    // good jump lands off the right-hand edge, which is what the first
    // screenshot of the fart round showed. It depends only on the push and
    // the fart, never on the angle actually chosen, so framing by it leaks
    // nothing about whether this throw was any good.
    let reachable = if p > 0.0 {
        let mut most = best;
        for d in 1..90 {
            let a = (d as f64).to_radians();
            let h = Hop::aimed(fall, from, speed, a);
            let (apex_t, _) = h.apex(0.0);
            if let Some(r) = h.puff(apex_t, Cx::new(0.0, p)).range(0.0) {
                if r > most {
                    most = r;
                }
            }
        }
        most
    } else {
        best
    };

    let n = 96;
    let mut pts = String::new();
    for k in 0..=n {
        let t = lands * k as f64 / n as f64;
        let p = hop.at(t);
        if k > 0 {
            pts.push(',');
        }
        pts.push_str(&format!("[{:.3},{:.3}]", p.re, p.im));
    }
    let body = format!(
        "{{\"who\":{},\"angle\":{angle:.1},\"speed\":{speed:.1},\
         \"gap\":{gap:.3},\"range\":{range:.3},\"lands\":{lands:.3},\
         \"clears\":{},\"apex\":[{:.3},{:.3}],\"apexAt\":{apex_t:.3},\
         \"furthest\":{reachable:.3},\"puffWorth\":{p:.3},\
         \"puffedAt\":{},\"path\":[{pts}]}}",
        who.json(),
        range > gap,
        apex.re,
        apex.im,
        match puffed_at {
            Some(t) => format!("{t:.3}"),
            None => "null".into(),
        }
    );
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
}

#[derive(Deserialize)]
struct WhoAsk {
    c: Option<String>,
}

/// A character, and everything the page needs in order to offer the knobs
/// without keeping its own copy of their ranges.
///
/// A missing or mangled `c` opens the starter rather than erroring, for the
/// same reason `day_json` falls back to today: somebody arriving with a bad
/// bookmark should meet a character, not a stack trace.
async fn who_json(Query(q): Query<WhoAsk>) -> impl IntoResponse {
    use shapes::cutout::{Character, PAPERS, SKINS, TOPS};
    let who = match q.c.as_deref() {
        Some(c) if !c.is_empty() => Character::from_code(c),
        _ => Character::starter(),
    };
    let join = |v: &[u32]| {
        v.iter()
            .map(|p| format!("\"#{p:06x}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let tops = TOPS
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let body = format!(
        "{{\"who\":{},\"tops\":[{tops}],\"papers\":[{}],\"skins\":[{}]}}",
        who.json(),
        join(&PAPERS),
        join(&SKINS)
    );
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
}

async fn learn_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/learn.css"),
    )
}

/// The drawings this server will open.
///
/// Listed by looking, not by a list kept somewhere — a list would go stale the
/// first time somebody saved something new.
async fn list_files() -> impl IntoResponse {
    let mut found: Vec<String> = Vec::new();
    for dir in ["samples", "."] {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("easel") {
                continue;
            }
            let name = path.to_string_lossy().replace('\\', "/");
            let name = name.strip_prefix("./").unwrap_or(&name).to_string();
            if !found.contains(&name) {
                found.push(name);
            }
        }
    }
    found.sort();
    let body = format!("[{}]", found.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(","));
    ([(header::CONTENT_TYPE, "application/json")], body)
}

/// Is this a file this server is willing to touch?
///
/// Only `.easel` and `.rec`, only relative, and nothing with `..` in it. A
/// server that opens whatever path it is handed will one day be asked for
/// `../../../etc/passwd`, and the fact that this one is meant for one person
/// on one machine is not a reason to leave the door open — it is a reason
/// nobody would notice it was open.
fn allowed(name: &str) -> bool {
    let ok_kind = name.ends_with(".easel") || name.ends_with(".rec");
    let traversal = name.split(['/', '\\']).any(|part| part == "..");
    let absolute = name.starts_with('/') || name.contains(':');
    ok_kind && !traversal && !absolute && !name.is_empty()
}

async fn js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/javascript"),
            // Cached hard, because the URL carries the version: a changed file
            // is a changed URL and is fetched.
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/app.js"),
    )
}

async fn css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        include_str!("../static/app.css"),
    )
}

/// Where the client is looking, so curves sampled against the window are
/// sampled against the right one.
#[derive(Deserialize)]
struct Where {
    lox: f64,
    loy: f64,
    hix: f64,
    hiy: f64,
    px: usize,
    /// Which still half the page already holds. Nought means none.
    #[serde(default)]
    have: u64,
    /// Who is asking. Empty when nobody has taken a seat, which is every
    /// drawing that is not a game with seats in it.
    #[serde(default)]
    me: String,
    /// Which game. Absent means the one somebody alone in the studio is in.
    #[serde(default)]
    room: String,
}

impl From<&Where> for Look {
    fn from(w: &Where) -> Look {
        Look::new(Cx::new(w.lox, w.loy), Cx::new(w.hix, w.hiy), w.px)
    }
}

async fn scene(State(s): State<Shared>, Query(w): Query<Where>) -> impl IntoResponse {
    // Started before the lock, deliberately. Time spent queueing and time spent
    // working have the same symptom and opposite cures -- see [`trace`].
    let watch = trace::Watch::new();
    let mut house = s.lock().expect("the drawing");
    let watch = watch.got_it();
    let studio = house.room(&w.room);
    advance(studio);
    let turn_was = studio.board.whose_turn();
    let body = scene_for(studio, (&w).into(), "", w.have);
    let now = studio.began.elapsed().as_secs_f64();
    turned(studio, &w.room, turn_was);
    watch.done(now, &w.room, &w.me, "/scene");
    ([(header::CONTENT_TYPE, "application/json")], body)
}

/// Write down a change of turn, once, wherever it happened.
///
/// The clock moves inside `advance`, and a turn can pass because a token
/// finished walking rather than because anybody tapped -- so this cannot live
/// only where taps are handled.
fn turned(studio: &Studio, room: &str, was: Option<usize>) {
    if !trace::on() {
        return;
    }
    let now = studio.board.whose_turn();
    if now != was {
        let at = studio.began.elapsed().as_secs_f64();
        let seat = |t: Option<usize>| t.map_or("-".into(), |n| format!("seat {}", n + 1));
        let who = now
            .and_then(|t| {
                studio.room.seated().into_iter().find(|(s, _)| *s == t).map(|(_, w)| w)
            })
            .map_or_else(|| "EMPTY CHAIR".into(), |w| studio.room.name_of(&w));
        trace::note(
            at,
            room,
            "",
            format!("TURN {} -> {} ({who})", seat(was), seat(now)),
        );
    }
}

/// Everything the browser can ask the drawing to do.
///
/// One shape of message rather than a route each. A route per verb reads
/// tidily and then every new verb is a new route, a new handler and a new
/// place to forget the lock — where this is one `match` arm.
#[derive(Deserialize)]
#[serde(tag = "do")]
enum Ask {
    Pointer { x: f64, y: f64, down: bool },
    Tool { name: String },
    Nib { which: usize },
    Paint { colour: String },
    Verb { name: String },
    Row { id: usize, text: String },
    RowOn { id: usize, on: bool },
    Dial { id: usize, value: f64 },
    AddRow,
    AddShape,
    Choose { mark: Option<usize>, group: Option<u32> },
    Fold { group: u32 },
    Group,
    Ungroup,
    Play { on: bool },
    /// Watch it rather than edit it: the pen taps and nothing else.
    Watch { on: bool },
    Rewind,
    Key,
    Unkey,
    Step { forwards: bool },
    Undo,
    Redo,
    Smooth,
    Clear,
    Save,
    Open,
    /// Open a different drawing, by name.
    OpenFile { name: String },
    Tick { seconds: f64 },
}

async fn act(State(s): State<Shared>, Query(w): Query<Where>, Json(ask): Json<Ask>) -> impl IntoResponse {
    let watch = trace::Watch::new();
    let mut house = s.lock().expect("the drawing");
    let watch = watch.got_it();
    let studio = house.room(&w.room);
    advance(studio);
    let turn_was = studio.board.whose_turn();
    // Only lifts are worth a line. A drag is a hundred moves and none of them
    // is a decision -- writing those down would bury the one that is.
    let worth_saying = matches!(ask, Ask::Pointer { down: false, .. })
        || !matches!(ask, Ask::Pointer { .. });
    let named = name_of_ask(&ask);
    match refuse(studio, &w.me, &ask) {
        Some(why) => {
            let at = studio.began.elapsed().as_secs_f64();
            // **The line that answers "why could my friend not roll".** A
            // refusal is the server disagreeing with the player about whose
            // turn it is, and until now it was written only to that one
            // player's screen, in passing, in a box they were not looking at.
            trace::note(at, &w.room, &w.me, format!("REFUSED {named}: {why}"));
            studio.say = why;
        }
        None => {
            if worth_saying {
                let at = studio.began.elapsed().as_secs_f64();
                trace::note(at, &w.room, &w.me, format!("did {named}"));
            }
            apply(studio, ask);
        }
    }
    let word = std::mem::take(&mut studio.say);
    let body = scene_for(studio, (&w).into(), &word, w.have);
    let now = studio.began.elapsed().as_secs_f64();
    turned(studio, &w.room, turn_was);
    watch.done(now, &w.room, &w.me, "/do");
    ([(header::CONTENT_TYPE, "application/json")], body)
}

/// A short name for what was asked, for the trace.
fn name_of_ask(ask: &Ask) -> String {
    match ask {
        Ask::Pointer { x, y, down } => {
            format!("{} at {x:.0},{y:.0}", if *down { "press" } else { "tap" })
        }
        Ask::Play { on } => format!("Play({on})"),
        Ask::Verb { name } => format!("Verb({name})"),
        Ask::RowOn { id, on } => format!("RowOn({id},{on})"),
        Ask::Dial { id, value } => format!("Dial({id},{value})"),
        Ask::OpenFile { name } => format!("OpenFile({name})"),
        Ask::Watch { on } => format!("Watch({on})"),
        Ask::Tick { seconds } => format!("Tick({seconds:.3})"),
        Ask::Tool { name } => format!("Tool({name})"),
        Ask::Row { id, .. } => format!("Row({id})"),
        Ask::Choose { .. } => "Choose".into(),
        Ask::Fold { .. } => "Fold".into(),
        Ask::Nib { .. } => "Nib".into(),
        Ask::Paint { .. } => "Paint".into(),
        Ask::AddRow => "AddRow".into(),
        Ask::AddShape => "AddShape".into(),
        Ask::Group => "Group".into(),
        Ask::Ungroup => "Ungroup".into(),
        Ask::Rewind => "Rewind".into(),
        Ask::Key => "Key".into(),
        Ask::Unkey => "Unkey".into(),
        Ask::Step { forwards } => format!("Step({forwards})"),
        Ask::Undo => "Undo".into(),
        Ask::Redo => "Redo".into(),
        Ask::Smooth => "Smooth".into(),
        Ask::Clear => "Clear".into(),
        Ask::Save => "Save".into(),
        Ask::Open => "Open".into(),
    }
}

/// Make a room nobody is using, and say what it is called.
///
/// The **server** names it, because the server is the one that knows which
/// names are taken. A page that made up its own would sooner or later drop two
/// sets of friends into one game.
async fn new_room(State(s): State<Shared>, body: Option<Json<Chat>>) -> impl IntoResponse {
    let mut house = s.lock().expect("the drawing");
    let now = house.now();
    let name = house.rooms.make(now);
    // Made here and now, so the name is genuinely taken by the time the page
    // is told it -- otherwise two people pressing together could be handed the
    // same one.
    let studio = house.room(&name);
    // **Whoever pressed the button holds the controls**, said here rather than
    // left to whichever browser calls in first. The page has not even loaded
    // yet, and without this the host is decided by a race between the person
    // who made the room and the first guest to open the link.
    if let Some(Json(chat)) = body {
        if !chat.me.is_empty() {
            studio.room.call(&chat.me, now);
        }
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        format!("{{\"room\":{}}}", serde_json::to_string(&name).unwrap_or_default()),
    )
}

/// How many seats this drawing has, or none if it is not that sort of drawing.
fn seats_for_bots(studio: &Studio) -> usize {
    studio.board.sheet.script.seats(studio.board.clock).map_or(0, |(_, n)| n)
}

/// Move the clock on by however long has really passed, and let the bots play.
///
/// Called once per request rather than once per client, which is the whole
/// point: the clock belongs to the room. A board being watched by four people
/// runs at the same speed as one being watched by nobody.
///
/// Clamped, so a room nobody has looked at for an hour does not leap an hour
/// forward the moment somebody opens it -- and a paused board does not move at
/// all, which is what pausing means.
///
/// The clamp has to be generous, though, and 0.25 was not: whatever it discards
/// is time the clock never gets back, so a gap between requests left the board
/// running behind real time and the die settling late. Two seconds covers any
/// plausible gap between frames and still refuses to replay an idle afternoon.
fn advance(studio: &mut Studio) {
    let gone = studio.ticked.elapsed().as_secs_f64();
    studio.ticked = std::time::Instant::now();
    advance_by(studio, gone);
}

/// The same, by a said amount — so a test can move a clock without waiting.
///
/// Split out because the whole point of the other one is that it reads the
/// real clock, and a test that had to sleep for a second to watch a die settle
/// would be a test nobody runs.
fn advance_by(studio: &mut Studio, seconds: f64) {
    if !studio.board.playing {
        return;
    }
    let dt = seconds.clamp(0.0, 2.0);

    // **Asking the rules costs more than drawing the board.**
    //
    // `tick` re-evaluates every `when` condition, because the clock moving can
    // make one true. That runs the whole script, up to eight passes -- and once
    // the drawing was made free, this was the entire remaining cost of an idle
    // room: two and a half milliseconds, twenty times a second, finding nothing.
    //
    // A drawing that has been seen to repeat is a game in which nothing is
    // moving, so nothing can become true except a rule waiting on the clock
    // itself. Those are asked once a second rather than twenty times -- the
    // same `HOLD` that governs how stale a held drawing may be, for the same
    // reason and with the same worst case.
    let resting =
        studio.last_scene.as_ref().is_some_and(|d| d.still) && studio.board.clock - studio.asked < HOLD;
    if resting {
        studio.board.drift(dt);
    } else {
        studio.board.tick(dt);
        studio.asked = studio.board.clock;
    }
    // **On to a frame grid.** Not for the animation -- a thirtieth of a second
    // is finer than anybody sees -- but so that four people watching one board
    // ask about the same instant. Land the clock anywhere and every request is
    // a different drawing; land it on a grid and the second, third and fourth
    // get the answer the first one paid for.
    studio.board.clock = (studio.board.clock * FRAMES).round() / FRAMES;
    bot_turn(studio);
}

/// Frames a second the clock lands on.
const FRAMES: f64 = 30.0;

/// A drawing that has been built, and what it was built from.
struct Drawn {
    /// The tally, the rows, and the window — everything the drawing depends on
    /// except the clock.
    of: (u64, u64, u64),
    /// When it was built, so a held one can be checked again now and then.
    at: f64,
    /// Whether this drawing has been seen to repeat. Set when two consecutive
    /// builds from the same state came out identical, which means nothing in it
    /// is a function of time.
    still: bool,
    body: String,
}

/// How long a drawing may be held without being checked again.
///
/// The reasoning that lets it be held at all: **anything that depends on time
/// changes every frame**, because time does. So two consecutive frames coming
/// out identical means nothing in the drawing is moving, and it will stay that
/// way until the game itself changes.
///
/// One exception is worth the second: a row like `digits(floor(time))` is
/// constant for a second and then jumps. So a held drawing is rebuilt once a
/// second regardless, which caps how stale that could ever be at the length of
/// the thing it was hiding.
const HOLD: f64 = 1.0;

/// The scene, built once per room per frame however many people ask.
fn scene_for(studio: &mut Studio, look: easel::Look, word: &str, have: u64) -> String {
    let mark = easel::wire::still_mark(&studio.board, look);
    // What the answer depends on: the instant, the drawing, and the window it
    // is drawn for. Nothing else goes into it.
    let when = studio.board.clock.to_bits();
    let window = {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for v in [look.lo.re, look.lo.im, look.hi.re, look.hi.im, look.px as f64, have as f64] {
            for b in v.to_bits().to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        }
        h
    };
    let _ = when;

    // **What the drawing depends on, and the clock is not in it.**
    //
    // It used to be, and that was the bug. A room where nobody was doing
    // anything produced a byte-identical drawing on 29 of 29 consecutive
    // frames -- and a response that never once repeated, because the clock is
    // in the response and the clock always moves. So the cache never hit, and
    // four people sitting and thinking cost the same as a die in mid-air:
    // twenty milliseconds a frame, each, for a picture nobody could tell apart.
    let of = (tally_mark(&studio.board), mark, window);
    let now = studio.board.clock;

    let held = match &studio.last_scene {
        Some(d) if d.of == of && d.still && now - d.at < HOLD => Some(d.body.clone()),
        _ => None,
    };

    let drawing = match held {
        Some(body) => body,
        None => {
            let fresh = easel::wire::drawn(&studio.board, look, have);
            // Seen twice from the same state and come out the same: nothing in
            // it is a function of time, so it may be held.
            let still = matches!(&studio.last_scene, Some(d) if d.of == of && d.body == fresh);
            studio.last_scene =
                Some(Drawn { of, at: now, still, body: fresh.clone() });
            fresh
        }
    };

    // The cheap half is always fresh. It is a few dozen bytes of formatting,
    // and the clock in it is what made the whole thing unrepeatable.
    let mut body = drawing;
    easel::wire::rest_of(&mut body, &studio.board, word, have, mark);
    body
}

/// A number that changes when the game does.
///
/// The tally is *everything a game has got to* -- whose turn, where the tokens
/// are, what has been thrown. If it has not changed and nothing in the drawing
/// depends on time, the picture cannot have changed either.
fn tally_mark(board: &Board) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut names: Vec<&String> = board.tally.values.keys().collect();
    // Sorted, or the same game hashes differently depending on how a map felt
    // about its keys that morning.
    names.sort();
    for name in names {
        for b in name.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
        for b in board.tally.values[name].to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    // And whether it is running at all, so pausing is noticed.
    h ^= board.playing as u64;
    h
}

/// How long an empty chair is left before its turn passes.
///
/// Short, because nothing is happening and nobody is watching a seat think.
/// Not nothing, because a turn that vanishes in the same frame it arrived
/// makes the game look as though it skipped somebody.
pub const EMPTY_PAUSE: f64 = 0.4;

/// How long a bot waits between moves, in game seconds.
///
/// Not for the bot's sake. A player who taps the die and sees three other
/// turns happen in the same frame has not watched a game, they have been shown
/// a result -- and the die takes about two and a half seconds to settle, so
/// anything faster than that is playing before the number is known.
pub const BOT_PAUSE: f64 = 1.1;

/// Let a bot take one action, if it is a bot's turn and it has waited.
///
/// ## Deliberately witless
///
/// It knows nothing about Ludo, or about what any tap does. It tries each
/// tappable figure in turn and keeps the first one that **changed something**
/// -- and since the game's own rules already refuse every illegal move, the
/// first tap that changes anything is by construction a legal one.
///
/// So the die gets thrown because tapping it changes `rolled`; nothing happens
/// while the die is still rolling because every move is refused until it
/// settles; and a token moves because moving it changes `at`. None of which is
/// written here.
///
/// It plays *a* legal move rather than a good one -- the first that works,
/// which on this board means the lowest-numbered token that can go. That is
/// the whole brief for now. A better one would score the moves it found
/// instead of taking the first, and it would need to know what the numbers
/// mean, which is where the game would have to start telling it.
fn bot_turn(studio: &mut Studio) {
    if !studio.room.begun() {
        return;
    }
    let Some((_, how_many)) = studio.board.sheet.script.seats(studio.board.clock) else { return };
    let Some(turn) = studio.board.whose_turn() else { return };
    if !studio.room.empty_seats(how_many).contains(&turn) {
        return;
    }
    // **A table of two, playing a game of two.** With bots off an empty chair
    // is not a player at all, and its turn is simply passed -- otherwise two
    // people in seats one and three would wait for seats two and four for
    // ever, which is what "no bots" would otherwise mean.
    if !studio.room.bots_play() {
        if studio.board.clock - studio.last_bot < EMPTY_PAUSE {
            return;
        }
        studio.last_bot = studio.board.clock;
        studio.board.pass_turn();
        return;
    }
    if studio.board.clock - studio.last_bot < BOT_PAUSE {
        return;
    }
    studio.last_bot = studio.board.clock;

    let mut groups: Vec<u32> = studio.board.sheet.marks.iter().map(|m| m.group).collect();
    groups.sort_unstable();
    groups.dedup();
    groups.retain(|g| *g != 0);

    let was_here = board_now(&studio.board);
    let was_turn = studio.board.whose_turn();
    for group in groups {
        let before = studio.board.tally.values.clone();
        studio.board.play_tap(group);
        if board_now(&studio.board) != was_here || studio.board.whose_turn() != was_turn {
            return;
        }
        // Nothing moved, so put back what the tap wrote. A refused move still
        // sets its own working-out down -- `ok`, `was`, `cut` -- and leaving
        // that behind would make the NEXT thing the bot tried look as though
        // it had worked.
        studio.board.tally.values = before;
    }
}

/// Where everything on the board is, as numbers.
///
/// **The question a bot has to ask is "did anything move", not "did anything
/// change".** A refused move still writes its own working-out to the tally, so
/// comparing the tally says yes to every tap -- which it did, and the bot
/// happily "played" by tapping the first token and moving nothing.
///
/// This is every mark's position, which is cheap: a mark is placed by two
/// expressions and evaluating them is arithmetic, not drawing. It says nothing
/// about what any of them mean, which is the point.
fn board_now(board: &Board) -> Vec<(i64, i64)> {
    let env = board.sheet.script.env(board.clock, &board.tally);
    board
        .sheet
        .marks
        .iter()
        .map(|m| {
            let at = m.pose_in(board.clock, &env).apply(plotkit::Cx::ZERO);
            // To the hundredth, so a hair of floating-point drift is not a move.
            ((at.re * 100.0).round() as i64, (at.im * 100.0).round() as i64)
        })
        .collect()
}

/// Why this person may not do this, if they may not.
///
/// **The server never learns what a tap would have done.** It asks the drawing
/// whose turn it is — the drawing already works that out, and a second copy
/// here would be a second thing to keep in step — and compares that with the
/// seat this person is sitting in. Everything else goes through untouched.
///
/// A drawing with no `seats(…)` row has no seats, so nothing is ever refused:
/// that is a sketch, or a game round one screen, and both are right.
///
/// Only *taps* are refused. Panning, zooming and looking are nobody's turn.
fn refuse(studio: &Studio, me: &str, ask: &Ask) -> Option<String> {
    // A lift is a tap; a press is not, and neither is anything else.
    if !matches!(ask, Ask::Pointer { down: false, .. }) {
        return None;
    }
    let (_, how_many) = studio.board.sheet.script.seats(studio.board.clock)?;
    let seated = studio.room.seated();
    // Until somebody has actually sat down, everybody plays -- otherwise a game
    // opened by one person to look at it cannot be touched at all.
    if seated.is_empty() {
        return None;
    }
    let turn = studio.board.whose_turn()?;
    if studio.room.may(me, auth::Deed::Play(turn), Some(turn)) {
        return None;
    }
    match studio.room.seat_of(me) {
        Some(mine) => Some(format!("seat {} to play, and you are seat {}", turn + 1, mine + 1)),
        None => Some(format!(
            "take one of the {how_many} seats before playing -- seat {} is to move",
            turn + 1
        )),
    }
}

/// What a page sends to the post office, and gets back.
///
/// One call does both halves: it says the peer is still here, hands over
/// anything it wants delivered, and collects whatever is waiting. A peer that
/// is collecting is by that fact still here, so there is nothing a client can
/// forget to do.
#[derive(serde::Deserialize)]
struct Chat {
    /// Who is calling.
    me: String,
    /// Notes to leave for other people, if any.
    #[serde(default)]
    post: Vec<Outbound>,
    /// A seat to take, if this call is claiming one. `-1` gives one up.
    #[serde(default)]
    sit: Option<i64>,
    #[serde(default)]
    room: String,
    /// What to be called. Absent leaves it as it was.
    #[serde(default)]
    name: Option<String>,
    /// Begin the game, for everybody in the room.
    #[serde(default)]
    start: bool,
    /// Give the controls to somebody else. Only the holder may.
    #[serde(default)]
    give: Option<String>,
    /// The page is closing. Sent by a beacon on the way out, so a real
    /// departure is prompt where merely going quiet is not.
    #[serde(default)]
    gone: bool,
    /// Which game the room is playing. The holder of the controls chooses.
    #[serde(default)]
    game: Option<String>,
    /// Whether empty seats are played by bots. A table of two who want a game
    /// of two should get one.
    #[serde(default)]
    bots: Option<bool>,
}

#[derive(serde::Deserialize)]
struct Outbound {
    to: String,
    kind: String,
    body: String,
}

/// **Signalling only.** No voice passes through this server -- see [`talk`].
async fn chat(State(s): State<Shared>, Json(chat): Json<Chat>) -> impl IntoResponse {
    let watch = trace::Watch::new();
    let mut house = s.lock().expect("the drawing");
    let watch = watch.got_it();
    let studio = house.room(&chat.room);
    let now = studio.began.elapsed().as_secs_f64();
    // **Asked once.**
    //
    // `seats()` is not the cheap lookup its name suggests: it builds the whole
    // environment -- every row of the script evaluated -- and then reads one
    // number out of it. This handler used to ask four times, and the post
    // office was costing thirty milliseconds a call to deliver a handful of
    // notes. Three people calling twice a second is a fifth of every second
    // spent holding the one lock the whole server passes through, before a
    // single frame of the game has been drawn.
    //
    // Nothing between here and the end changes what the answer would be: the
    // seat count comes from the script, and the only thing that swaps the
    // script is choosing a different game, which cannot happen once a game has
    // begun. So the value is taken now and used throughout.
    let mut how_many_seats = seats_for_bots(studio);
    for out in chat.post {
        // **Signalling, written down.** Who offered whom, and whether an answer
        // ever came back, is the whole of a one-way-audio fault, and none of it
        // is visible from either end -- each side can only see its own half.
        trace::note(
            now,
            &chat.room,
            &chat.me,
            format!("post {} -> {}", out.kind, short_who(&out.to)),
        );
        let note = talk::Note { from: chat.me.clone(), kind: out.kind, body: out.body };
        studio.room.send(&out.to, note);
    }
    // Sitting down rides on the same call as everything else, because a peer
    // that is claiming a seat is by that fact still here.
    match chat.sit {
        Some(n) if n < 0 => {
            trace::note(now, &chat.room, &chat.me, "stood up");
            studio.room.stand(&chat.me);
        }
        Some(n) => {
            let how_many = how_many_seats;
            let took = studio.room.sit(&chat.me, n as usize, how_many);
            // **Whether it was granted, not merely asked for.** A seat that
            // silently went to somebody else is how a player turns from green
            // to blue, and from the page it looks like nothing happened at all.
            trace::note(
                now,
                &chat.room,
                &chat.me,
                format!("sit seat {} of {how_many}: {}", n + 1, if took { "TOOK" } else { "REFUSED" }),
            );
        }
        None => {}
    }
    if let Some(name) = &chat.name {
        studio.room.call_them(&chat.me, name);
    }
    if chat.gone {
        trace::note(now, &chat.room, &chat.me, "GONE (beacon)");
        studio.room.depart(&chat.me, now);
    }
    if let Some(to) = &chat.give {
        // Refused rather than ignored if it is not theirs to give -- see
        // `auth::Table::hand_over`.
        let gave = studio.room.hand_over(&chat.me, to);
        trace::note(
            now,
            &chat.room,
            &chat.me,
            format!("hand over to {}: {}", short_who(to), if gave { "DONE" } else { "REFUSED" }),
        );
    }
    // Both belong to whoever holds the controls, for the same reason the house
    // rules do: four people choosing a game is three people having theirs
    // chosen for them by whoever clicked last.
    if let Some(on) = chat.bots {
        if studio.room.may(&chat.me, auth::Deed::SetRules, None) {
            studio.room.set_bots(on);
        }
    }
    if let Some(file) = &chat.game {
        if studio.room.may(&chat.me, auth::Deed::SetRules, None)
            && !studio.room.begun()
            && allowed(file)
        {
            // Loaded rather than merely remembered: the room IS its board, and
            // a name kept beside one is a second thing to keep in step.
            let mut board = Board::new();
            if board.load(file).is_ok() {
                studio.board = board;
                studio.file = file.clone();
                studio.last_scene = None;
                studio.say = String::new();
                // **The one thing that invalidates the count taken above.**
                // A different game is a different script, and a three-seat
                // game begun with four seats seats a bot in a chair that does
                // not exist.
                how_many_seats = seats_for_bots(studio);
            }
        }
    }
    if chat.start {
        let allowed_to = studio.room.may(&chat.me, auth::Deed::Start, None);
        // **"I started the game and my friend was still waiting."** Either the
        // start never happened or it never arrived; from the host's screen
        // those look identical, and this is the line that separates them.
        trace::note(
            now,
            &chat.room,
            &chat.me,
            format!(
                "START asked: {} (host is {})",
                if allowed_to { "ALLOWED" } else { "REFUSED -- not the host" },
                studio.room.host().map_or("nobody".into(), |h| short_who(&h))
            ),
        );
        if allowed_to {
            let how_many = how_many_seats;
            studio.room.begin(how_many);
        }
    }
    let mine = studio.room.call(&chat.me, now);
    let here = studio.room.here();
    let seated = studio.room.seated();
    // Worked out before the loop, since `seated` borrows the room.
    let name_by: std::collections::HashMap<usize, String> =
        seated.iter().map(|(seat, who)| (*seat, studio.room.name_of(who))).collect();
    let my_name = studio.room.name_of(&chat.me);
    let begun = studio.room.begun();
    let playing_file = studio.file.clone();
    let bots_on = studio.room.bots_play();
    let host = studio.room.host().is_some_and(|h| h == chat.me);
    let bots = studio.room.empty_seats(how_many_seats);
    let my_seat = studio.room.seat_of(&chat.me);
    let seats = how_many_seats;
    let turn = studio.board.whose_turn();

    // Who this peer should ring. Worked out HERE, with the tested rule, rather
    // than in the page: both sides deciding independently is how a rule ends up
    // in two places and disagrees with itself.
    let ring: Vec<&String> =
        here.iter().filter(|w| **w != chat.me && talk::Room::calls(&chat.me, w)).collect();

    let mut body = String::from("{\"here\":[");
    for (k, who) in here.iter().enumerate() {
        if k > 0 {
            body.push(',');
        }
        body.push_str(&serde_json::to_string(who).unwrap_or_else(|_| "\"\"".into()));
    }
    body.push_str("],\"ring\":[");
    for (k, who) in ring.iter().enumerate() {
        if k > 0 {
            body.push(',');
        }
        body.push_str(&serde_json::to_string(who).unwrap_or_else(|_| "\"\"".into()));
    }
    // Everybody in the room, seated or not. `seats` only ever carried the
    // people who had chosen a colour, so somebody who had opened the link and
    // was deciding did not appear anywhere -- and "who is here" is exactly the
    // question a room full of people waiting to start is asking.
    body.push_str("],\"who\":[");
    for (k, id) in here.iter().enumerate() {
        if k > 0 {
            body.push(',');
        }
        let _ = write!(
            body,
            "{{\"id\":{},\"name\":{},\"seat\":{}}}",
            serde_json::to_string(id).unwrap_or_default(),
            serde_json::to_string(&studio.room.name_of(id)).unwrap_or_default(),
            studio.room.seat_of(id).map_or("null".into(), |n| n.to_string())
        );
    }
    body.push_str("],\"seats\":[");
    for (k, (seat, who)) in seated.iter().enumerate() {
        if k > 0 {
            body.push(',');
        }
        let _ = write!(
            body,
            "{{\"seat\":{seat},\"who\":{},\"name\":{}}}",
            serde_json::to_string(who).unwrap_or_default(),
            serde_json::to_string(name_by.get(seat).map_or("", |s| s.as_str())).unwrap_or_default()
        );
    }
    let _ = write!(
        body,
        "],\"howmany\":{seats},\"begun\":{begun},\"host\":{host},\"botsOn\":{bots_on},\"game\":{},\"hostid\":{},\"bots\":{},\"myname\":{},\"mine\":{},\"turn\":{}",
        serde_json::to_string(&playing_file).unwrap_or_default(),
        serde_json::to_string(&studio.room.host()).unwrap_or_else(|_| "null".into()),
        serde_json::to_string(&bots).unwrap_or_else(|_| "[]".into()),
        serde_json::to_string(&my_name).unwrap_or_default(),
        my_seat.map_or("null".into(), |n| n.to_string()),
        turn.map_or("null".into(), |n| n.to_string())
    );
    body.push_str(",\"post\":[");
    for (k, n) in mine.iter().enumerate() {
        if k > 0 {
            body.push(',');
        }
        body.push_str(&format!(
            "{{\"from\":{},\"kind\":{},\"body\":{}}}",
            serde_json::to_string(&n.from).unwrap_or_default(),
            serde_json::to_string(&n.kind).unwrap_or_default(),
            serde_json::to_string(&n.body).unwrap_or_default()
        ));
    }
    body.push_str("]}");
    // Note what was DELIVERED, not merely what was posted. A note that was
    // posted and never collected is a peer that stopped calling in, which is a
    // different fault from one that never offered.
    if trace::on() && !mine.is_empty() {
        let kinds: Vec<String> =
            mine.iter().map(|n| format!("{} from {}", n.kind, short_who(&n.from))).collect();
        trace::note(now, &chat.room, &chat.me, format!("collected {}", kinds.join(", ")));
    }
    watch.done(now, &chat.room, &chat.me, "/talk");
    ([(header::CONTENT_TYPE, "application/json")], body)
}

/// Enough of an id to follow one person through a log, and not the whole of it.
///
/// A peer id is a long random string. Printed in full, four of them per line,
/// nothing else on the line is readable.
fn short_who(who: &str) -> String {
    who.chars().take(6).collect()
}

/// What a page has noticed about itself.
///
/// **The half of a voice fault that no server can see.** Whether a microphone
/// was granted, whether a connection reached `connected`, whether any audio is
/// actually arriving on it — all of that happens in the browser and none of it
/// reaches here. So the page says, and it is written down beside everything
/// else, in the same order it happened.
#[derive(Deserialize)]
struct Tell {
    me: String,
    #[serde(default)]
    room: String,
    what: String,
}

async fn tell(State(s): State<Shared>, Json(t): Json<Tell>) -> impl IntoResponse {
    if !trace::on() {
        return axum::http::StatusCode::NOT_FOUND;
    }
    let now = {
        let mut house = s.lock().expect("the drawing");
        let studio = house.room(&t.room);
        studio.began.elapsed().as_secs_f64()
    };
    // Cut, because this is a public server and a field from a browser is not a
    // thing to keep at whatever length it arrives in.
    let what: String = t.what.chars().take(200).collect();
    trace::note(now, &t.room, &t.me, format!("page: {what}"));
    axum::http::StatusCode::NO_CONTENT
}

/// Read the trace.
///
/// Guarded by a key from the environment, and absent entirely without one — see
/// [`trace`]. Room codes and the names people chose are not public.
async fn read_trace(State(s): State<Shared>, Query(q): Query<TraceAsk>) -> impl IntoResponse {
    if !trace::on() || q.key != trace::key() {
        return (axum::http::StatusCode::NOT_FOUND, String::new());
    }
    if q.clear {
        trace::clear();
        return (axum::http::StatusCode::OK, "cleared\n".to_string());
    }
    let now = {
        let mut house = s.lock().expect("the drawing");
        house.room(&q.room).began.elapsed().as_secs_f64()
    };
    (axum::http::StatusCode::OK, trace::dump(now, &q.room, q.since))
}

#[derive(Deserialize)]
struct TraceAsk {
    key: String,
    #[serde(default)]
    room: String,
    /// Only lines at or after this room-clock reading. Zero means all of them.
    #[serde(default)]
    since: f64,
    #[serde(default)]
    clear: bool,
}

/// Do one thing to the drawing.
///
/// Separate from the handler on purpose: the handler is a lock, a call and a
/// scene, and everything that could be *wrong* is in here, where it can be
/// tested without a socket.
fn apply(st: &mut Studio, ask: Ask) {
    match ask {
        Ask::Pointer { x, y, down } => {
            st.board.pointer(Cx::new(x, y), down);
            if !down {
                // What a lift actually did, in the page's own words. A studio
                // that silently does nothing is one you cannot tell from a
                // studio that is broken -- which is exactly the position I was
                // in a moment ago.
                st.say = match (st.board.playing_game, st.board.selected.len()) {
                    (true, _) => String::new(),
                    (false, 0) => "nothing chosen".into(),
                    (false, n) => format!("{n} chosen"),
                };
            }
        }
        Ask::Tool { name } => {
            st.board.tool = match name.as_str() {
                "pick" => Tool::Pick,
                "rub" => Tool::Erase,
                _ => Tool::Draw,
            }
        }
        Ask::Nib { which } => {
            let w = match st.board.nib {
                shapes::Nib::Round(w) => w,
                shapes::Nib::Quill { slow, .. } => slow,
                shapes::Nib::Broad { width, .. } => width,
            };
            st.board.nib = match which {
                1 => shapes::Nib::Round(w),
                2 => shapes::Nib::Broad { width: w, angle: std::f64::consts::FRAC_PI_4 },
                _ => shapes::Nib::Quill { slow: w, fast: w * 0.15, pace: 0.16 },
            };
        }
        Ask::Paint { colour } => {
            if let Some(c) = hex(&colour) {
                st.board.paint(c);
            }
        }
        Ask::Verb { name } => {
            let action = verb(&name);
            st.say = match action {
                None => {
                    if st.board.stop_doing() {
                        "it does nothing now".into()
                    } else {
                        "choose a shape first".into()
                    }
                }
                Some(a) if st.board.give(a, Some(easel::tree::STEP)) => format!("{name} added"),
                Some(_) => "choose a shape first".into(),
            };
        }
        // The text arrives whole rather than as keystrokes, because the input
        // it came from is a real one -- the caret, the arrow keys, selecting,
        // pasting and undoing inside the box are all the browser's business
        // and none of them need to be sent.
        Ask::Row { id, text } => {
            if let Some(r) = st.board.sheet.script.rows.get_mut(id) {
                r.text = text;
            }
        }
        Ask::RowOn { id, on } => {
            if st.board.sheet.script.rows.get(id).is_some_and(|r| r.on != on) {
                st.board.toggle_row(id);
            }
        }
        Ask::Dial { id, value } => {
            st.board.set_dial(id, value);
        }
        Ask::AddRow => st.board.add_row(),
        Ask::AddShape => {
            let k = st.board.add_shape();
            st.say = format!("shape {k} added");
        }
        Ask::Choose { mark, group } => match (mark, group) {
            (Some(k), _) => st.board.choose_only(k),
            (_, Some(g)) => st.board.choose_group(g),
            _ => st.board.selected.clear(),
        },
        Ask::Fold { group } => st.board.fold(group),
        Ask::Group => {
            st.say = if st.board.group() { "one figure now".into() } else { "choose two or more".into() };
        }
        Ask::Ungroup => {
            st.board.ungroup();
        }
        Ask::Play { on } => {
            st.board.play(on);
            st.board.playing_game = on && !st.board.sheet.script.rules().is_empty();
        }
        Ask::Watch { on } => st.board.watch(on),
        Ask::Rewind => {
            st.board.rewind();
            st.board.restart();
            st.board.playing_game = false;
        }
        Ask::Key => {
            st.board.key();
        }
        Ask::Unkey => {
            st.board.unkey();
        }
        Ask::Step { forwards } => {
            st.board.next_key(forwards);
        }
        Ask::Undo => {
            st.board.undo();
        }
        Ask::Redo => {
            st.board.redo();
        }
        Ask::Smooth => st.board.smooth_all(4),
        Ask::Clear => st.board.clear(),
        Ask::Save => {
            st.say = match st.board.save(&st.file) {
                Ok(()) => format!("saved {}", st.file),
                Err(e) => format!("could not save: {e}"),
            }
        }
        Ask::OpenFile { name } => {
            st.say = if !allowed(&name) {
                format!("{name} is not a drawing this will open")
            } else if name.ends_with(".rec") {
                match std::fs::read_to_string(&name) {
                    Ok(text) => {
                        st.board = Board::new();
                        st.board.sheet.script = easel::Script::from_rec(&text);
                        st.file = name.replace(".rec", ".easel");
                        format!("imported {name} -- saving goes to {}", st.file)
                    }
                    Err(e) => format!("could not read {name}: {e}"),
                }
            } else {
                let mut fresh = Board::new();
                match fresh.load(&name) {
                    Ok(bad) => {
                        st.board = fresh;
                        st.file = name.clone();
                        if bad == 0 {
                            format!("opened {name}")
                        } else {
                            format!("opened {name} -- {bad} lines lost")
                        }
                    }
                    // A name that is not there yet is a new drawing, not a
                    // mistake: that is how a blank page is asked for.
                    Err(_) => {
                        st.board = Board::new();
                        st.file = name.clone();
                        format!("a blank page, which will save to {name}")
                    }
                }
            };
        }
        Ask::Open => {
            st.say = match st.board.load(&st.file) {
                Ok(_) => format!("opened {}", st.file),
                Err(e) => format!("could not open: {e}"),
            }
        }
        // The clock is stepped by the client, because the client is what knows
        // when it drew last. A server ticking on its own would run at a rate
        // nobody was watching at.
        // Kept so an older page does not break, and deliberately doing
        // nothing: the clock is the room's, moved on by `advance`. A browser
        // that could push the clock along is a browser that could push it four
        // times as fast by being four browsers.
        Ask::Tick { seconds: _ } => {}
    }
}

fn hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s.trim_start_matches('#'), 16).ok()
}

fn verb(name: &str) -> Option<Action> {
    easel::tree::verbs_list().into_iter().find(|(n, _)| *n == name).and_then(|(_, a)| a)
}

// ===========================================================================
#[cfg(test)]
mod tests {
    /// No page may ship an asset without a version on it.
    ///
    /// Scripts and stylesheets go out with a year of immutable caching, so a
    /// URL that does not change is a URL that can never be updated. Both ways
    /// of getting that wrong have now happened: a file missing from the list
    /// in `served` goes out bare, and a page writing `?v=ASSETS` when nothing
    /// substitutes `ASSETS` goes out with the word itself as the version.
    /// Neither shows up in a browser that has never visited before.
    #[test]
    fn every_page_versions_every_asset_it_asks_for() {
        let v = super::assets_version();
        for (name, html) in super::PAGES {
            let out = html
                .replace("/app.js", &format!("/app.js?v={v}"))
                .replace("/app.css", &format!("/app.css?v={v}"))
                .replace("/learn.js", &format!("/learn.js?v={v}"))
                .replace("/learn.css", &format!("/learn.css?v={v}"))
                .replace("/home.css", &format!("/home.css?v={v}"))
                .replace("/figure.js", &format!("/figure.js?v={v}"))
                .replace("/cutout.js", &format!("/cutout.js?v={v}"))
                .replace("/make.js", &format!("/make.js?v={v}"))
                .replace("/make.css", &format!("/make.css?v={v}"))
                .replace("/play.js", &format!("/play.js?v={v}"))
                .replace("/gap.js", &format!("/gap.js?v={v}"))
                .replace("v=ASSETS", &format!("v={v}"));
            assert!(
                !out.contains("ASSETS"),
                "{name} still says ASSETS after being served -- the version was never put in"
            );
            for piece in out.split(&['"', '\''][..]) {
                let is_asset = piece.starts_with('/')
                    && (piece.contains(".js") || piece.contains(".css"))
                    && !piece.starts_with("//");
                if is_asset {
                    assert!(
                        piece.contains("?v="),
                        "{name} asks for {piece} with no version, and it is cached for a year"
                    );
                }
            }
        }
    }

    use super::*;

    /// ★ Every verb the browser can name is one the studio knows. A button
    /// that posts a word nothing matches does nothing and says nothing, which
    /// is the hardest kind of broken to notice.
    #[test]
    fn every_verb_the_page_offers_is_one_the_studio_knows() {
        for (name, action) in easel::tree::verbs_list() {
            assert_eq!(verb(name).is_some(), action.is_some(), "{name}");
        }
        assert!(verb("cartwheel").is_none());
    }

    /// The page and the server must agree on the verbs, or a button is a
    /// button that does nothing.
    #[test]
    fn the_page_names_the_same_verbs_the_server_does() {
        let page = include_str!("../static/index.html");
        for (name, _) in easel::tree::verbs_list() {
            assert!(page.contains(&format!("data-verb=\"{name}\"")), "the page never offers {name}");
        }
    }

    fn a_game() -> Studio {
        let mut board = Board::new();
        board.load("../samples/adding.easel").expect("the game opens");
        Studio { board, file: String::new(), say: String::new(), room: talk::Room::new(), began: std::time::Instant::now(), last_bot: 0.0, asked: 0.0, ticked: std::time::Instant::now(), last_scene: None }
    }

    fn score(st: &Studio) -> f64 {
        st.board.written().vars.iter().find(|(n, _)| n == "score").map(|(_, v)| v.re).unwrap_or(f64::NAN)
    }

    /// ★ The whole path a browser takes: press play, put the pointer down on
    /// the right box, lift it. Through the same messages the page sends, so
    /// what is tested is what will actually happen.
    #[test]
    fn a_tap_through_the_wire_scores() {
        let mut st = a_game();
        apply(&mut st, Ask::Play { on: true });
        assert!(st.board.playing_game, "a drawing with rules should play as a game");

        apply(&mut st, Ask::Pointer { x: 0.0, y: -2.2, down: true });
        apply(&mut st, Ask::Pointer { x: 0.0, y: -2.2, down: false });
        assert_eq!(score(&st), 1.0, "the middle box is the right answer");

        apply(&mut st, Ask::Pointer { x: -3.4, y: -2.2, down: true });
        apply(&mut st, Ask::Pointer { x: -3.4, y: -2.2, down: false });
        assert_eq!(score(&st), 0.0, "and a wrong one takes it back");
    }

    fn ludo() -> Studio {
        let mut board = Board::new();
        board.load("../samples/ludogame.easel").expect("the game opens");
        Studio { board, file: String::new(), say: String::new(), room: talk::Room::new(), began: std::time::Instant::now(), last_bot: 0.0, asked: 0.0, ticked: std::time::Instant::now(), last_scene: None }
    }

    /// Where the die is lying. The board throws it across the whole square, so
    /// there is no fixed spot to tap any more.
    fn die_at(st: &Studio) -> Cx {
        let age = (st.board.clock - var(st, "flung")).max(0.0);
        plotkit::dice::thrown(var(st, "seed"), var(st, "rolls"), age, 6.4).at
    }

    fn var(st: &Studio, name: &str) -> f64 {
        st.board.written().vars.iter().find(|(n, _)| n == name).map(|(_, v)| v.re).unwrap_or(f64::NAN)
    }

    /// ★ The whole path a browser takes to roll the die: open the game, press
    /// play, put the pointer down on the die and lift it. Through the same
    /// messages the page sends, because the board being right says nothing
    /// about the page reaching it.
    #[test]
    fn the_die_rolls_through_the_wire() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        assert!(st.board.playing_game, "ludo has rules, so it plays as a game");

        let d = die_at(&st);
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: true });
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: false });
        assert_eq!(var(&st, "rolled"), 1.0, "the die was thrown");
        assert_eq!(var(&st, "rolls"), 1.0, "and counted");
    }

    /// ★ **A thrown die needs the clock.** Everything about the throw is a
    /// function of `time - flung`, so with no ticks `age` stays at nought, the
    /// die reads 1 for ever and `settled` never comes true — which looks
    /// exactly like a die that will not roll, and means no token can be moved
    /// either, since a move waits for it to stop.
    #[test]
    fn the_die_needs_the_clock_to_settle() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let d = die_at(&st);
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: true });
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: false });
        assert_eq!(var(&st, "settled"), 0.0, "it has only just left the hand");

        // Past `plotkit::dice::OVER`, which is where the throw ends. Taken
        // from there rather than written down, so a change to the physics
        // moves this test with it instead of breaking it.
        let ticks = (plotkit::dice::OVER / 0.05).ceil() as usize + 2;
        for _ in 0..ticks {
            advance_by(&mut st, 0.05);
        }
        assert_eq!(var(&st, "settled"), 1.0, "and now it has stopped");
        let face = var(&st, "die");
        assert!((1.0..=6.0).contains(&face), "on a real face: {face}");
    }

    /// ★ **A tap that drifts is still a tap.** A mouse click lands on one
    /// pixel; a pen or a finger never does. Every earlier test pressed and
    /// released on the very same point, which is the one gesture no human
    /// makes — and so all of them missed that in a browser a press was quietly
    /// starting an ink stroke, the drift was ruled a drag, and the die could
    /// not be rolled at all.
    #[test]
    fn a_tap_that_drifts_still_rolls_the_die() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let d = die_at(&st);
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: true });
        // A few pixels of drift, which is what a pen does.
        apply(&mut st, Ask::Pointer { x: d.re + 0.09, y: d.im + 0.08, down: true });
        apply(&mut st, Ask::Pointer { x: d.re + 0.12, y: d.im + 0.1, down: false });
        assert_eq!(var(&st, "rolled"), 1.0, "the die was thrown");
    }

    /// And a drifting tap in play leaves no scribble behind, which is the
    /// other half of the same bug.
    #[test]
    fn a_drifting_tap_in_play_draws_nothing() {
        let mut st = ludo();
        let marks = st.board.sheet.len();
        apply(&mut st, Ask::Play { on: true });
        apply(&mut st, Ask::Pointer { x: 2.0, y: 2.0, down: true });
        for k in 1..12 {
            apply(&mut st, Ask::Pointer { x: 2.0 + 0.2 * k as f64, y: 2.0, down: true });
        }
        apply(&mut st, Ask::Pointer { x: 4.2, y: 2.0, down: false });
        assert_eq!(st.board.sheet.len(), marks, "nothing was drawn");
    }

    /// And the other edge of the same rule: a slide **from** one mark **to**
    /// another is a tap on neither. Otherwise a swipe across the board would
    /// move whichever token it happened to lift over.
    #[test]
    fn a_slide_between_marks_taps_neither() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        // Down on the die, up on a token in seat 0's yard.
        let yard = plotkit::ludo::waiting(0, 0);
        let d = die_at(&st);
        apply(&mut st, Ask::Pointer { x: d.re, y: d.im, down: true });
        apply(&mut st, Ask::Pointer { x: yard.re, y: yard.im, down: true });
        apply(&mut st, Ask::Pointer { x: yard.re, y: yard.im, down: false });
        assert_eq!(var(&st, "rolled"), 0.0, "the die was not thrown");
        assert!(var(&st, "at0") < 0.0, "and the token did not move");
    }

    /// ★ **The post office, over the wire.** Four peers, six links, and every
    /// pair with exactly one caller — worked out on this side so the rule is
    /// not written twice.
    #[test]
    fn the_room_tells_each_peer_who_to_ring() {
        let mut room = talk::Room::new();
        for who in ["ann", "bob", "cat", "dan"] {
            room.call(who, 0.0);
        }
        let here = room.here();
        let mut rings = 0;
        for me in &here {
            for other in &here {
                if me != other && talk::Room::calls(me, other) {
                    rings += 1;
                }
            }
        }
        assert_eq!(rings, 6, "four people, six connections, nobody ringing twice");
    }

    /// ★ **A tap from the wrong seat is refused**, and the server never learns
    /// what the tap would have done — it asks the drawing whose turn it is and
    /// compares.
    #[test]
    fn a_tap_from_the_wrong_seat_is_refused() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.call("bob", 0.0);
        st.room.sit("ann", 0, 4);
        st.room.sit("bob", 1, 4);
        assert_eq!(st.board.whose_turn(), Some(0), "seat 0 begins");

        let lift = Ask::Pointer { x: 0.0, y: 0.0, down: false };
        assert!(refuse(&st, "ann", &lift).is_none(), "seat 0 may play");
        assert!(refuse(&st, "bob", &lift).is_some(), "seat 1 may not");
        assert!(refuse(&st, "nobody", &lift).is_some(), "and a bystander may not");
    }

    /// Only taps. Looking, panning and pressing are nobody's turn.
    #[test]
    fn only_a_tap_is_refused() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("bob", 0.0);
        st.room.sit("bob", 1, 4);
        assert!(refuse(&st, "bob", &Ask::Pointer { x: 0.0, y: 0.0, down: true }).is_none());
        assert!(refuse(&st, "bob", &Ask::Tick { seconds: 0.1 }).is_none());
        assert!(refuse(&st, "bob", &Ask::Play { on: true }).is_none());
    }

    /// ★ Until somebody sits down, everybody plays. A game opened by one
    /// person to look at must still be touchable, and a drawing with no seats
    /// at all is a sketch.
    #[test]
    fn nothing_is_refused_before_anybody_sits() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let lift = Ask::Pointer { x: 0.0, y: 0.0, down: false };
        assert!(refuse(&st, "ann", &lift).is_none(), "nobody has sat down yet");

        let mut plain = a_game();
        apply(&mut plain, Ask::Play { on: true });
        plain.room.call("ann", 0.0);
        assert!(refuse(&plain, "zed", &lift).is_none(), "the adding game has no seats");
    }

    /// ★ And the refusal follows the game: when the turn passes, so does who
    /// may move. Read from the drawing, not kept beside it.
    #[test]
    fn the_refusal_follows_whose_turn_it_is() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 0, 4);
        st.room.call("bob", 0.0);
        st.room.sit("bob", 1, 4);
        let lift = Ask::Pointer { x: 0.0, y: 0.0, down: false };
        assert!(refuse(&st, "ann", &lift).is_none());

        st.board.tally.values.insert("turn".into(), 1.0);
        assert_eq!(st.board.whose_turn(), Some(1));
        assert!(refuse(&st, "ann", &lift).is_some(), "not any more");
        assert!(refuse(&st, "bob", &lift).is_none(), "bob's turn now");
    }

    /// ★ **A bot plays the seats nobody took**, and knows nothing about Ludo
    /// to do it: it taps each figure until one changes something, and the
    /// game's own rules refuse everything illegal, so the first tap that
    /// changes anything is by construction a legal move.
    #[test]
    fn a_bot_plays_an_empty_seat() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 1, 4); // ann is green; seats 0, 2 and 3 are bots
        st.room.begin(4);
        assert_eq!(st.board.whose_turn(), Some(0), "a bot's turn");

        let before = st.board.tally.values.clone();
        for _ in 0..60 {
            advance_by(&mut st, 0.1);
        }
        assert_ne!(st.board.tally.values, before, "the bot did something");
        let rolled = st.board.written().vars.iter().find(|(n, _)| n == "rolls").map(|(_, v)| v.re);
        assert!(rolled.unwrap_or(0.0) >= 1.0, "and what it did was throw the die");
    }

    /// ★ It does not play a seat somebody is sitting in, however long it waits.
    #[test]
    fn a_bot_leaves_a_taken_seat_alone() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 0, 4); // ann has the seat that plays first
        st.room.begin(4);
        let before = st.board.tally.values.clone();
        for _ in 0..60 {
            advance_by(&mut st, 0.1);
        }
        assert_eq!(st.board.tally.values, before, "it waited for her");
    }

    /// And nothing moves until somebody starts the game.
    #[test]
    fn no_bot_plays_before_the_game_begins() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 1, 4);
        let before = st.board.tally.values.clone();
        for _ in 0..40 {
            advance_by(&mut st, 0.1);
        }
        assert_eq!(st.board.tally.values, before, "nobody has pressed start");
    }

    /// ★ A bot pauses between moves. A player who taps the die and sees three
    /// turns happen in the same frame has been shown a result rather than
    /// having watched a game.
    #[test]
    fn a_bot_waits_between_moves() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 3, 4);
        st.room.begin(4);
        advance_by(&mut st, 0.1);
        let after_one = st.board.tally.values.clone();
        // Well within the pause: nothing more should happen.
        advance_by(&mut st, 0.1);
        advance_by(&mut st, 0.1);
        assert_eq!(st.board.tally.values, after_one, "it is still waiting");
    }

    /// ★ **A table of two, playing a game of two.** With bots off an empty
    /// chair is not a player, and its turn is passed -- otherwise two people
    /// in seats one and three would wait for seats two and four for ever,
    /// which is what "no bots" would otherwise mean.
    #[test]
    fn an_empty_chair_is_skipped_when_bots_are_off() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.call("bob", 0.0);
        st.room.sit("ann", 0, 4);
        st.room.sit("bob", 2, 4);
        st.room.set_bots(false);
        st.room.begin(4);

        // Ann has seat 0 and it is her turn; nothing should move.
        assert_eq!(st.board.whose_turn(), Some(0));
        for _ in 0..20 {
            advance_by(&mut st, 0.1);
        }
        assert_eq!(st.board.whose_turn(), Some(0), "it is a person's turn, so it waits");

        // Now it is seat 1's turn, and nobody is in it.
        st.board.tally.values.insert("turn".into(), 1.0);
        for _ in 0..20 {
            advance_by(&mut st, 0.1);
        }
        assert_eq!(st.board.whose_turn(), Some(2), "passed to bob rather than played");
    }

    /// And with bots on, the same chair is played rather than skipped.
    #[test]
    fn the_same_chair_is_played_when_bots_are_on() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.room.call("ann", 0.0);
        st.room.sit("ann", 1, 4);
        st.room.begin(4);
        let before = st.board.tally.values.clone();
        for _ in 0..20 {
            advance_by(&mut st, 0.1);
        }
        assert_ne!(st.board.tally.values, before, "a bot took seat 0's turn");
    }

    /// ★ Passing a turn clears the throw with it. A seat that inherited a die
    /// somebody else had rolled would move on a number it never threw.
    #[test]
    fn passing_a_turn_clears_the_throw() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        st.board.tally.values.insert("rolled".into(), 1.0);
        st.board.tally.values.insert("turn".into(), 0.0);
        assert!(st.board.pass_turn());
        assert_eq!(st.board.whose_turn(), Some(1));
        let rolled =
            st.board.written().vars.iter().find(|(n, _)| n == "rolled").map(|(_, v)| v.re);
        assert_eq!(rolled, Some(0.0), "the next seat throws for itself");
    }

    /// It wraps, and a drawing with no seats has no turn to pass.
    #[test]
    fn passing_wraps_and_needs_seats() {
        let mut st = ludo();
        st.board.tally.values.insert("turn".into(), 3.0);
        assert!(st.board.pass_turn());
        assert_eq!(st.board.whose_turn(), Some(0));

        let mut plain = a_game();
        assert!(!plain.board.pass_turn(), "the adding game has no seats");
    }

    /// ★ **The host chooses the game, and only the host.** Four people
    /// choosing is three having it chosen for them by whoever clicked last.
    #[test]
    fn only_the_host_may_change_the_game() {
        let mut st = ludo();
        st.room.call("ann", 0.0);
        st.room.call("bob", 1.0);
        assert!(st.room.may("ann", auth::Deed::SetRules, None), "she was here first");
        assert!(!st.room.may("bob", auth::Deed::SetRules, None));
    }

    /// ★ **A room where nothing is happening is nearly free.**
    ///
    /// It was not. The clock is in the response and the clock always moves, so
    /// every cache missed and four people sitting and thinking cost the same
    /// as a die in mid-air. This is the fix, asserted rather than hoped for:
    /// the same drawing, handed out again, without being built again.
    #[test]
    fn an_idle_room_is_built_once() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let look = easel::Look::new(plotkit::Cx::new(-12.0, -9.0), plotkit::Cx::new(12.0, 9.0), 900);
        let have = easel::wire::still_mark(&st.board, look);

        // Twice, to let it see the drawing repeat -- one sighting proves
        // nothing, since a moving thing is also identical to itself once.
        scene_for(&mut st, look, "", have);
        advance_by(&mut st, 1.0 / 30.0);
        scene_for(&mut st, look, "", have);
        assert!(st.last_scene.as_ref().is_some_and(|d| d.still), "seen to repeat");

        // Now the clock may move as much as it likes without a rebuild.
        let built_at = st.last_scene.as_ref().map(|d| d.at);
        for _ in 0..10 {
            advance_by(&mut st, 1.0 / 30.0);
            scene_for(&mut st, look, "", have);
        }
        assert_eq!(st.last_scene.as_ref().map(|d| d.at), built_at, "never rebuilt");
    }

    /// ★ And a room where something IS happening is never held. A die in the
    /// air that stopped being redrawn would be a die that had stopped.
    #[test]
    fn a_moving_room_is_never_held() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let look = easel::Look::new(plotkit::Cx::new(-12.0, -9.0), plotkit::Cx::new(12.0, 9.0), 900);
        let have = easel::wire::still_mark(&st.board, look);
        st.board.play_tap(17); // throw it

        let mut seen: Vec<String> = Vec::new();
        for _ in 0..8 {
            advance_by(&mut st, 1.0 / 30.0);
            seen.push(scene_for(&mut st, look, "", have));
        }
        assert!(!st.last_scene.as_ref().is_some_and(|d| d.still), "it is moving");
        // Every frame of a throw is a different picture.
        let mut sorted = seen.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), seen.len(), "no two frames of a throw are the same");
    }

    /// ★ A held drawing is let go the moment the game changes -- somebody taps,
    /// and the picture must follow.
    #[test]
    fn a_tap_lets_a_held_drawing_go() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let look = easel::Look::new(plotkit::Cx::new(-12.0, -9.0), plotkit::Cx::new(12.0, 9.0), 900);
        let have = easel::wire::still_mark(&st.board, look);
        scene_for(&mut st, look, "", have);
        advance_by(&mut st, 1.0 / 30.0);
        let idle = scene_for(&mut st, look, "", have);
        assert!(st.last_scene.as_ref().is_some_and(|d| d.still));

        st.board.play_tap(17);
        let after = scene_for(&mut st, look, "", have);
        assert_ne!(idle, after, "the throw is on the board");
    }

    /// And it is checked again at least once a second, so a row like
    /// `digits(floor(time))` -- constant for a second, then jumping -- is never
    /// stale by more than the thing it was hiding.
    #[test]
    fn a_held_drawing_is_checked_again_within_a_second() {
        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let look = easel::Look::new(plotkit::Cx::new(-12.0, -9.0), plotkit::Cx::new(12.0, 9.0), 900);
        let have = easel::wire::still_mark(&st.board, look);
        scene_for(&mut st, look, "", have);
        advance_by(&mut st, 1.0 / 30.0);
        scene_for(&mut st, look, "", have);
        let built_at = st.last_scene.as_ref().map(|d| d.at);

        advance_by(&mut st, HOLD + 0.1);
        scene_for(&mut st, look, "", have);
        assert_ne!(st.last_scene.as_ref().map(|d| d.at), built_at, "looked again");
    }

    /// What a room actually costs, since a server was bought against it.
    #[test]
    #[ignore]
    fn what_a_room_costs() {
        use std::time::Instant;
        let look = easel::Look::new(plotkit::Cx::new(-12.0, -9.0), plotkit::Cx::new(12.0, 9.0), 900);

        let mut st = ludo();
        apply(&mut st, Ask::Play { on: true });
        let have = easel::wire::still_mark(&st.board, look);
        // Settle it into the held state, as a real idle room would be.
        for _ in 0..3 {
            advance_by(&mut st, 1.0 / 30.0);
            scene_for(&mut st, look, "", have);
        }
        let t = Instant::now();
        for _ in 0..600 {
            advance_by(&mut st, 1.0 / 30.0);
            let _ = scene_for(&mut st, look, "", have);
        }
        let idle = t.elapsed().as_secs_f64() * 1000.0 / 600.0;

        let mut live = ludo();
        apply(&mut live, Ask::Play { on: true });
        let t = Instant::now();
        for k in 0..600 {
            if k % 90 == 0 {
                live.board.play_tap(17); // keep something in the air
            }
            advance_by(&mut live, 1.0 / 30.0);
            let _ = scene_for(&mut live, look, "", have);
        }
        let busy = t.elapsed().as_secs_f64() * 1000.0 / 600.0;

        // Where the remaining time goes.
        use easel::wire;
        let t = Instant::now();
        for _ in 0..2000 { let _ = wire::still_mark(&st.board, look); }
        println!("  still_mark: {:.3}ms", t.elapsed().as_secs_f64() * 1000.0 / 2000.0);
        let t = Instant::now();
        for _ in 0..2000 { let _ = tally_mark(&st.board); }
        println!("  tally_mark: {:.3}ms", t.elapsed().as_secs_f64() * 1000.0 / 2000.0);
        let t = Instant::now();
        for _ in 0..2000 { advance_by(&mut st, 1.0 / 30.0); }
        println!("  advance:    {:.3}ms", t.elapsed().as_secs_f64() * 1000.0 / 2000.0);

        println!("  idle frame: {idle:.2}ms");
        println!("  busy frame: {busy:.2}ms");
        println!("  -- four players polling 20/s, one room --");
        println!("     idle: {:.2} cores", idle * 20.0 * 4.0 / 1000.0);
        println!("     busy: {:.2} cores", busy * 20.0 * 4.0 / 1000.0);
    }

    /// ★ A server that opens whatever path it is handed will one day be
    /// asked for something it should not have. That this one is meant for one
    /// person on one machine is not a reason to leave the door open -- it is a
    /// reason nobody would notice it was open.
    #[test]
    fn it_will_not_open_just_any_path() {
        assert!(allowed("samples/ludo.easel"));
        assert!(allowed("drawing.easel"));
        assert!(allowed("scripts/playground.rec"));

        assert!(!allowed("../../../etc/passwd"), "no walking up");
        assert!(!allowed("samples/../../secret.easel"), "not even hidden in the middle");
        assert!(!allowed("/etc/passwd"), "nothing absolute");
        assert!(!allowed("C:/Windows/win.ini"), "nor on the other kind of machine");
        assert!(!allowed("Cargo.toml"), "and only drawings");
        assert!(!allowed(""));
    }

    /// ★ Opening a name that is not there is a **blank page**, not a
    /// mistake: that is how you ask for one.
    #[test]
    fn a_name_that_is_not_there_yet_is_a_blank_page() {
        let mut st = Studio { board: Board::new(), file: String::new(), say: String::new(), room: talk::Room::new(), began: std::time::Instant::now(), last_bot: 0.0, asked: 0.0, ticked: std::time::Instant::now(), last_scene: None };
        apply(&mut st, Ask::OpenFile { name: "nothing-here-yet.easel".into() });
        assert!(st.board.sheet.is_empty());
        assert_eq!(st.file, "nothing-here-yet.easel", "and saving will go there");
        assert!(st.say.contains("blank"));
    }

    /// And opening a real one replaces what was there.
    ///
    /// Written next to where the test runs rather than reached for with `..`,
    /// because `..` is exactly what the guard above refuses -- and a test that
    /// needs the guard turned off is testing something else.
    #[test]
    fn opening_a_drawing_replaces_the_one_before_it() {
        let mut first = Board::new();
        first.sheet.script.add("circle(0, 3)");
        first.save("web-test-open.easel").expect("wrote one");

        let mut st = Studio { board: Board::new(), file: String::new(), say: String::new(), room: talk::Room::new(), began: std::time::Instant::now(), last_bot: 0.0, asked: 0.0, ticked: std::time::Instant::now(), last_scene: None };
        st.board.sheet.script.add("ngon(0, 1, 5)");
        apply(&mut st, Ask::OpenFile { name: "web-test-open.easel".into() });

        assert_eq!(st.board.sheet.script.rows.len(), 1, "{}", st.say);
        assert_eq!(st.board.sheet.script.rows[0].text, "circle(0, 3)", "the one before it is gone");
        assert_eq!(st.file, "web-test-open.easel", "and saving goes to the new one");
        let _ = std::fs::remove_file("web-test-open.easel");
    }

    /// ★ The Ludo board opens and draws, which is what the front page links to.
    #[test]
    fn the_ludo_board_opens_and_draws() {
        let mut b = Board::new();
        if b.load("../samples/ludo.easel").is_err() {
            return; // not generated in this checkout
        }
        let made = b.written();
        assert!(made.errors.is_empty(), "{:?}", made.errors);
        assert!(made.shapes.len() > plotkit::ludo::TRACK, "the board and some tokens");

        // And the tokens walk when the clock runs.
        b.clock = 3.0;
        let later = b.written().shapes.len();
        assert!(later > 0);
        b.clock = 0.0;
        let at_rest = easel::wire::scene(&b, easel::Look::default());
        b.clock = 3.0;
        assert_ne!(easel::wire::scene(&b, easel::Look::default()), at_rest, "the tokens should have moved");
    }

    /// Colours arrive as `#RRGGBB`, which is what an `<input type=color>`
    /// gives — and anything else is refused rather than turned into black.
    #[test]
    fn a_colour_arrives_as_the_browser_writes_it() {
        assert_eq!(hex("#E0A44A"), Some(0xE0_A4_4A));
        assert_eq!(hex("E0A44A"), Some(0xE0_A4_4A));
        assert_eq!(hex("nonsense"), None);
    }
}
