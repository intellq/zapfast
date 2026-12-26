//! Desktop entry point.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use zapfast::{app, backend, paths, settings, single_instance};

use clap::Parser;

/// A fast, native WhatsApp client.
#[derive(Debug, Parser)]
#[command(name = "zapfast", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Control>,
    /// A WhatsApp link to open, such as `https://wa.me/5511999999999`,
    /// `whatsapp://send?phone=5511999999999` or `wa://send?phone=...`, as the
    /// desktop hands it over, or a phone number such as `+55 11 99999-9999`
    /// (7 to 15 digits; spaces, hyphens, and brackets allowed).
    #[arg(value_name = "LINK_OR_NUMBER", num_args = 0..)]
    link: Vec<String>,
    /// Log more from the WhatsApp library.
    #[arg(short, long)]
    verbose: bool,
    /// Started at login: never surfaces a copy already running, and stays in
    /// the tray without a window when "Start minimized" is on, the tray is
    /// available and ZapFast keeps running in the background.
    #[arg(long)]
    start_hidden: bool,
    /// Start an account in anonymous mode: ZapFast only reads it and sends
    /// nothing. The account is the one `--account` names, or the first.
    #[arg(long)]
    anonymous: bool,
    /// With `--anonymous`, the account by its place in the account list,
    /// counting from 1.
    #[arg(long, value_name = "N", requires = "anonymous")]
    account: Option<usize>,

    /// Start with offline sample chats.
    #[cfg(feature = "demo")]
    #[arg(long)]
    demo: bool,

    /// Prepare an offline, scripted tour. Press Space to play or replay it.
    #[cfg(feature = "demo")]
    #[arg(long, conflicts_with = "demo_page")]
    demo_tour: bool,

    /// Start the tour automatically after this many milliseconds.
    #[cfg(feature = "demo")]
    #[arg(long, requires = "demo_tour", value_name = "MS")]
    demo_tour_delay: Option<u64>,

    /// Save pointer and shortcut timing for video captions (demo tour only).
    #[cfg(feature = "demo")]
    #[arg(long, requires = "demo_tour", value_name = "PATH")]
    demo_tour_events: Option<std::path::PathBuf>,

    /// Which tour to play: `launch` (41 seconds) or `whats-new` (what 0.16
    /// added, 86 seconds).
    #[cfg(feature = "demo")]
    #[arg(
        long,
        requires = "demo_tour",
        value_name = "NAME",
        default_value = "launch",
        value_parser = clap::builder::PossibleValuesParser::new(zapfast::demo::tour::Script::NAMES),
    )]
    demo_tour_script: String,

    /// Play the tour at once on a virtual clock, save every frame as a PNG in
    /// this directory, and quit when it ends.
    #[cfg(feature = "demo")]
    #[arg(
        long,
        requires = "demo_tour",
        conflicts_with = "demo_tour_delay",
        value_name = "DIR"
    )]
    demo_tour_frames: Option<std::path::PathBuf>,

    /// Frames per second for `--demo-tour-frames` (default 30).
    #[cfg(feature = "demo")]
    #[arg(long, requires = "demo_tour_frames", value_name = "FPS", value_parser = clap::value_parser!(u32).range(1..=120))]
    demo_fps: Option<u32>,

    /// Preview macOS content layout on another platform (demo only).
    #[cfg(feature = "demo")]
    #[arg(long, requires = "demo")]
    demo_macos: bool,

    /// Draw ZapFast's own title bar and window buttons, as Settings >
    /// Appearance > Custom title bar does, on Windows and Linux (demo only).
    #[cfg(feature = "demo")]
    #[arg(long, conflicts_with = "demo_macos")]
    demo_titlebar: bool,

    /// Demo view: `chat`, `phone-menu`, `empty`, `settings`, `login`,
    /// `pair`, `shortcuts`, `about`, `info`, `mention`, `light`, `whatsapp-dark`,
    /// or a comma-separated
    /// mix such as `chat,light`.
    #[cfg(feature = "demo")]
    #[arg(long)]
    demo_page: Option<String>,

    /// Save the demo window as a PNG and exit. Implies `--demo`.
    #[cfg(feature = "demo")]
    #[arg(long, value_name = "PATH")]
    demo_shot: Option<std::path::PathBuf>,
    /// Screenshot window size as WxH logical points.
    #[arg(long, value_name = "WxH")]
    demo_size: Option<String>,

    /// Delay before taking the screenshot, in milliseconds.
    #[cfg(feature = "demo")]
    #[arg(long, value_name = "MS", default_value_t = 1500)]
    demo_shot_delay: u64,

    /// Hold a synthetic pointer at `X,Y` (logical points) to capture hover
    /// states in demo screenshots without moving the real cursor.
    #[cfg(feature = "demo")]
    #[arg(long, value_name = "X,Y")]
    demo_hover: Option<String>,
}

#[derive(Debug, clap::Subcommand)]
enum Control {
    /// Reload palettes in an already-running ZapFast without showing its window.
    ReloadThemes,
    /// Quit an already-running ZapFast, which closing its window leaves in the tray.
    Quit,
}

impl Control {
    /// The request the running copy is sent.
    fn verb(&self) -> &'static str {
        match self {
            Control::ReloadThemes => "reload-themes",
            Control::Quit => "quit",
        }
    }
}

/// The exit code and the line for stderr after `command` was sent. Quitting
/// when nothing runs is what was asked for, so it succeeds quietly.
fn control(command: &Control, sent: std::io::Result<()>) -> (i32, Option<String>) {
    use std::io::ErrorKind;
    match sent {
        Ok(()) => (0, None),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::NotFound | ErrorKind::ConnectionRefused
            ) =>
        {
            match command {
                Control::Quit => (0, None),
                Control::ReloadThemes => (
                    1,
                    Some("ZapFast is not running, so there are no themes to reload.".to_owned()),
                ),
            }
        }
        Err(error) => (
            1,
            Some(format!("Could not reach the running ZapFast: {error}")),
        ),
    }
}

/// Default log filter, used when `RUST_LOG` is unset.
///
/// `fastframe_fonts` logs, once at startup, which installed face draws each
/// script Inter lacks, which is what a report of odd Arabic or CJK text
/// needs first.
///
/// `arboard` warns on every clipboard open when a Wayland compositor has no
/// data-control protocol (GNOME, mutter) and it falls back to X11, which works
/// there. Quiet that one target so it does not fill the log file, without
/// hiding real clipboard failures (`arboard=error`) or any other warning.
fn default_log_filter(verbose: bool) -> &'static str {
    if verbose {
        "info,zapfast=debug,whatsapp_rust=debug,wacore=debug"
    } else {
        // env_logger treats '/' as a message-regex separator, so it cannot
        // select the literal target Client/AppState here. Enable Client INFO;
        // the protocol redactor reduces every such line to a fixed category.
        "warn,zapfast=info,fastframe_fonts=info,Client=info,arboard=error"
    }
}

fn main() -> eframe::Result<()> {
    let result = run();
    // A Windows release has no console, so an error that ends the start
    // would otherwise leave the reader nothing to see (#349). `run` has
    // already released the single-instance lock.
    // A missing OpenGL has its own translated notice (`report_missing_opengl`).
    #[cfg(windows)]
    if let Err(error) = &result
        && !graphics_unavailable(error)
    {
        startup_failure_dialog(error);
    }
    result
}

fn run() -> eframe::Result<()> {
    // First, before parsing the command line or touching any state: run the
    // update helper when asked (`--apply-update <job>`, then exit), and take
    // `--update-receipt` and `--update-error` off the command line.
    let launch = fastframe_update::intercept(&zapfast::updates::CONFIG);
    let cli = Cli::parse_from(&launch.arguments);
    let discovered = paths::AppDirs::discover();
    // A control command only talks to the running copy: whatever the answer,
    // it never starts ZapFast and never stops a process itself.
    if let Some(command) = &cli.command {
        let (code, message) = control(
            command,
            single_instance::send(&discovered.runtime, command.verb()),
        );
        if let Some(message) = message {
            eprintln!("{message}");
        }
        if code != 0 {
            std::process::exit(code);
        }
        return Ok(());
    }
    // Only a WhatsApp link is taken; anything else starts ZapFast as usual.
    let link = {
        let link = cli.link.join(" ").trim().to_owned();
        let known = !link.is_empty() && zapfast::wa_link::parse_argument(&link).is_some();
        if !known && !link.is_empty() {
            eprintln!("Not a WhatsApp link or phone number ZapFast opens: {link}");
        }
        known.then_some(link)
    };
    let waker = backend::Waker::default();
    #[cfg(feature = "demo")]
    let demo = cli.demo || cli.demo_shot.is_some() || cli.demo_tour;
    #[cfg(not(feature = "demo"))]
    let demo = false;
    // Keep one linked instance. Demo runs do not participate.
    let instance = if demo {
        None
    } else {
        // A hidden start must not surface a copy that is already running.
        let verb = match &link {
            Some(link) => format!("{}{link}", single_instance::OPEN),
            None if cli.anonymous => {
                format!("{}{}", single_instance::ANONYMOUS, cli.account.unwrap_or(1))
            }
            None if cli.start_hidden => "ping".to_owned(),
            None => "show".to_owned(),
        };
        match single_instance::acquire(&discovered.runtime, &waker, &verb) {
            single_instance::Outcome::Only(guard) => Some(guard),
            single_instance::Outcome::Surfaced if link.is_some() => {
                eprintln!("ZapFast is already running; asked it to open the link");
                return Ok(());
            }
            single_instance::Outcome::Surfaced if cli.anonymous => {
                eprintln!("ZapFast is already running; asked it to turn on anonymous mode");
                return Ok(());
            }
            single_instance::Outcome::Surfaced if cli.start_hidden => {
                eprintln!("ZapFast is already running");
                return Ok(());
            }
            single_instance::Outcome::Surfaced => {
                eprintln!("ZapFast or FastsApp is already running; asked it to show its window");
                return Ok(());
            }
            single_instance::Outcome::Unanswered => {
                eprintln!("ZapFast is already running but did not answer");
                return Ok(());
            }
        }
    };
    let default_filter = default_log_filter(cli.verbose);
    // A demo must not create empty ZapFast directories that would prevent a
    // later real launch from adopting the existing FastsApp session.
    let dirs = if demo {
        paths::AppDirs::under(&std::env::temp_dir().join(format!(
            "zapfast-demo-{}-{}",
            std::process::id(),
            jiff::Timestamp::now().as_millisecond(),
        )))
    } else {
        discovered
    };
    if !demo {
        dirs.adopt_previous_names()
            .map_err(|error| eframe::Error::AppCreation(error.into()))?;
    }
    // Do not open logs, settings, or either database unless their parent
    // directories have been created and secured successfully.
    dirs.ensure()
        .map_err(|error| eframe::Error::AppCreation(error.into()))?;
    let log_rotation = if demo { Ok(()) } else { dirs.rotate_log() };
    let logging = fastframe_log::Logging::new("zapfast", env!("CARGO_PKG_VERSION"))
        .filter(default_filter)
        .panic_log(dirs.panic_log())
        .redact(redact_protocol);
    // Write desktop-session logs to disk. Demo runs use stderr so they do not
    // replace a live session's log.
    let logging = if demo || log_rotation.is_err() {
        logging
    } else {
        logging.file(dirs.log_file())
    };
    logging
        .init()
        .map_err(|error| eframe::Error::AppCreation(error.into()))?;
    if let Err(error) = log_rotation {
        // Keep the existing log intact when rotation fails, and use stderr
        // for this run so initializing the logger cannot truncate it.
        log::warn!("could not retain the previous run's log; logging to stderr: {error}");
    }
    // Moving a single-account setup into its account folder needs the
    // keyring; when it cannot finish, the log says why.
    if !demo && let Err(error) = dirs.adopt_single_account() {
        log::error!("could not move the linked account into its folder: {error}");
        return Err(eframe::Error::AppCreation(error.into()));
    }
    let _ = fastframe_audio::set_app_info(fastframe_audio::AppInfo {
        name: "ZapFast".into(),
        icon: Some("zapfast".into()),
    });
    let first_run = !dirs.settings_file().exists();
    let (mut settings, settings_loaded) = settings::Settings::load_checked(&dirs.settings_file());
    // Before anything imports a sound: follow a moved state folder and delete
    // the copies no setting names. Files of the person's own, saved by
    // releases before these copies, are copied later, off this path. A
    // settings file that is missing or failed to load may still name copies
    // somewhere: keep them.
    if !demo
        && settings_loaded
        && zapfast::sounds::tidy(&mut settings, &dirs.state)
        && let Err(error) = settings.save(&dirs.settings_file())
    {
        log::warn!("could not save the notification sounds' copies: {error}");
    }
    zapfast::util::prepare_phone_formats();
    // On the first run, a WhatsApp emoji font already in place turns its
    // option on.
    if first_run && !demo && zapfast::emoji::whatsapp_font_file(&dirs.emoji_font_dir()).is_some() {
        settings.whatsapp_emoji = true;
    }
    // The drawn title bar (Windows and Linux): GNOME's button layout and
    // icons, read once, and the choice every window is made with.
    fastframe_titlebar::init();
    #[cfg(feature = "demo")]
    let custom_titlebar = settings.custom_titlebar || cli.demo_titlebar;
    #[cfg(not(feature = "demo"))]
    let custom_titlebar = settings.custom_titlebar;
    fastframe_titlebar::set_enabled(custom_titlebar);
    let start_minimized = settings.start_minimized;

    #[allow(unused_mut)]
    let mut app = if demo {
        demo_app(&waker, dirs, settings)
    } else {
        app::App::new(
            &waker,
            dirs,
            settings,
            app::AppOptions {
                tray: true,
                anonymous_account: cli.anonymous.then(|| cli.account.unwrap_or(1)),
            },
        )
        .map_err(|error| eframe::Error::AppCreation(error.into()))?
    };
    if !demo {
        // After App::new, which sets the interface language the rule is named in.
        zapfast::kwin_rule::ensure();
    }
    if cli.verbose {
        app.update_arguments.push("--verbose".into());
    }
    if let Some(error) = launch.error {
        app.toast_error(error);
    }
    if let Some(guard) = &instance {
        if let Some(error) = guard.legacy_unavailable() {
            log::info!("not answering launches from 0.15 and earlier: {error}");
        }
        // The link that started ZapFast is opened like one a later launch
        // hands over.
        if let Some(link) = link.clone() {
            guard
                .commands()
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(single_instance::ControlCommand::Open(link));
        }
        app.set_remote_control(guard);
    }
    #[cfg(feature = "demo")]
    if demo {
        zapfast::demo::populate(&mut app);
        zapfast::demo::apply_flags(&mut app, cli.demo_page.as_deref());
        if cli.demo_tour {
            tour_script(&cli.demo_tour_script).prepare(&mut app);
        }
    }
    #[cfg(feature = "demo")]
    let shot = cli.demo_shot.clone().map(|path| Shot {
        path,
        due: std::time::Instant::now() + std::time::Duration::from_millis(cli.demo_shot_delay),
        asked: false,
        image: Default::default(),
    });
    #[cfg(feature = "demo")]
    let demo_hover = cli.demo_hover.as_deref().and_then(|value| {
        let (x, y) = value.split_once(',')?;
        Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?))
    });
    #[cfg(feature = "demo")]
    let demo_phone_menu = cli
        .demo_page
        .as_deref()
        .is_some_and(|page| page.split(',').any(|part| part.trim() == "phone-menu"));
    let mut update_receipt = launch.receipt;
    // The link, archive, and tray outlive windows. The shell recreates a
    // window when the tray, a notification, or another launch requests one;
    // without a tray a hidden start shows the window (App::start_hidden).
    let start_hidden =
        cli.start_hidden && start_minimized && !demo && update_receipt.is_none() && link.is_none();
    let result = fastframe_shell::Shell::new(app, &waker)
        .start_hidden(start_hidden)
        .run(|lease| {
            // A call that rings while the main window is in the tray opens only the call window.
            if !demo && lease.peek(|app: &app::App| app.call_window_alone()) {
                log::info!("[WINDOW] a call rings in the tray: opening the call window alone");
                let viewport = lease.peek(zapfast::ui::call::standalone_viewport);
                return eframe::run_native(
                    "ZapFast",
                    eframe::NativeOptions {
                        viewport,
                        ..Default::default()
                    },
                    Box::new(move |cc| {
                        let app = lease.take(&cc.egui_ctx);
                        zapfast::theme::set_font(&cc.egui_ctx, &app.settings.font);
                        zapfast::theme::install(&cc.egui_ctx);
                        Ok(Box::new(CallShell {
                            app,
                            window: Default::default(),
                        }))
                    }),
                );
            }
            let receipt = update_receipt.take();
            // The latest geometry lives in the app waiting in the shell, so
            // a reopened window (tray, notification, Wayland reopen) uses
            // what the last one remembered, not what the process started
            // with. Demo runs keep their fixed screenshot size.
            let geometry = if demo {
                fastframe_shell::window::Geometry::default()
            } else {
                lease.peek(|app: &app::App| app.settings.window_geometry())
            };
            #[cfg(feature = "demo")]
            let shot = shot.clone();
            #[cfg(feature = "demo")]
            let tour = cli.demo_tour.then(|| {
                zapfast::demo::tour::Tour::scripted(
                    tour_script(&cli.demo_tour_script),
                    cli.demo_tour_delay.map(std::time::Duration::from_millis),
                    cli.demo_tour_events.clone(),
                    cli.demo_tour_frames
                        .clone()
                        .map(|dir| zapfast::demo::tour::Capture {
                            dir,
                            fps: cli.demo_fps.unwrap_or(30),
                        }),
                )
            });
            // A window made for a clicked notification activates itself with
            // the token the click brought, which ends GNOME's busy cursor
            // (#1072). Taken everywhere, so a token never waits for a later
            // window; only Linux has any.
            let activation = lease.peek(app::App::take_window_activation);
            #[cfg(target_os = "linux")]
            if let Some(token) = activation {
                zapfast::notify::hand_to_next_window(token);
            }
            #[cfg(not(target_os = "linux"))]
            drop(activation);
            eframe::run_native(
                "ZapFast",
                native_options(demo, geometry),
                Box::new(move |cc| {
                    let mut app = lease.take(&cc.egui_ctx);
                    app.attach(&cc.egui_ctx);
                    #[cfg(target_os = "linux")]
                    app.attach_clipboard(
                        raw_window_handle::HasDisplayHandle::display_handle(cc)
                            .ok()
                            .map(|display| display.as_raw()),
                    );
                    // Registered here rather than in `attach`, which headless
                    // tests call too: they must never start a browser.
                    #[cfg(all(unix, not(target_os = "macos")))]
                    let links = zapfast::opener::Links::default();
                    #[cfg(all(unix, not(target_os = "macos")))]
                    cc.egui_ctx.add_plugin(links.plugin());
                    #[cfg(target_os = "windows")]
                    cc.egui_ctx
                        .add_plugin(zapfast::opener::SystemLinks::default());
                    #[cfg(feature = "demo")]
                    if cli.demo_macos {
                        zapfast::theme::preview_macos(&cc.egui_ctx);
                    }
                    Ok(Box::new(Shell {
                        app,
                        window_recovery_checked: false,
                        undrawn_pass: false,
                        undrawn_since: None,
                        #[cfg(all(unix, not(target_os = "macos")))]
                        links,
                        stalls: Default::default(),
                        update_receipt: receipt,
                        #[cfg(target_os = "windows")]
                        taskbar: Default::default(),
                        #[cfg(feature = "demo")]
                        shot,
                        #[cfg(feature = "demo")]
                        hover: demo_hover,
                        #[cfg(feature = "demo")]
                        open_phone_menu: demo_phone_menu,
                        #[cfg(feature = "demo")]
                        tour,
                    }))
                }),
            )
        });
    if let Err(error) = &result
        && graphics_unavailable(error)
    {
        report_missing_opengl();
    }
    result?;
    drop(instance);
    Ok(())
}

/// Whether the window failed for want of OpenGL 2.0, as on a missing graphics
/// driver or in a virtual machine without 3D acceleration.
fn graphics_unavailable(error: &eframe::Error) -> bool {
    matches!(
        error,
        eframe::Error::OpenGL(_) | eframe::Error::Glutin(_) | eframe::Error::NoGlutinConfigs(..)
    )
}

/// Says why ZapFast cannot open, which would otherwise end it with no window
/// and only a line in the log.
fn report_missing_opengl() {
    let text = zapfast::i18n::tr(
        "This operating system does not offer OpenGL 2.0. Update your graphics card driver. If you are running in a virtual machine, turn on 3D acceleration.",
    );
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        use windows::core::HSTRING;
        // SAFETY: both strings outlive the call, and no owner window is needed.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(text),
                &HSTRING::from("ZapFast"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("{text}");
        // The notification worker runs off this thread; wait briefly for the
        // desktop to take it, since the process exits right after.
        use fastframe_notifications::{App, Client, Notification};
        if let Ok(client) = Client::new(
            App::new("me.paolino.zapfast", "ZapFast")
                .desktop_entry("zapfast")
                .icon("zapfast"),
        ) {
            let (sender, receiver) = std::sync::mpsc::channel();
            let shown = client.show_with(
                Notification::new("ZapFast").body(text).category("im.error"),
                move |event| {
                    let _ = sender.send(event);
                },
            );
            if shown.is_ok() {
                let _ = receiver.recv_timeout(std::time::Duration::from_secs(2));
            }
        }
    }
}

/// The text of the dialog shown when ZapFast cannot start for a reason other
/// than OpenGL, which [`report_missing_opengl`] explains. Kept apart from the
/// dialog so it is tested on every platform.
#[cfg(any(windows, test))]
fn startup_failure_text(details: &str, log: &std::path::Path) -> String {
    zapfast::i18n::tr(
        "ZapFast could not start.\n\nDetails: {details}\n\nThe log may say more: {log}",
    )
    .replace("{details}", details)
    .replace("{log}", &log.display().to_string())
}

/// Explains a failed start in a message box, the only thing a release
/// without a console can show before its window exists.
#[cfg(windows)]
fn startup_failure_dialog(error: &eframe::Error) {
    use windows::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };
    use windows::core::PCWSTR;

    let text = startup_failure_text(&error.to_string(), &paths::AppDirs::discover().log_file());
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, caption) = (wide(&text), wide("ZapFast"));
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(caption.as_ptr()),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// Summarises the WhatsApp library's lines, which can quote protocol
/// payloads, into fixed categories.
fn redact_protocol(
    record: &log::Record<'_>,
    message: &str,
) -> Option<std::borrow::Cow<'static, str>> {
    use zapfast::diagnostics::{is_protocol_target, protocol_summary};
    (is_protocol_target(record.target())
        || is_protocol_target(record.module_path().unwrap_or_default()))
    .then(|| protocol_summary(message))
}

/// Parses `--demo-size WxH`.
fn demo_size_arg() -> Option<[f32; 2]> {
    let value = std::env::args()
        .skip_while(|arg| arg != "--demo-size")
        .nth(1)?;
    let (w, h) = value.split_once('x')?;
    Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])
}

/// The offline app of a demo run, repainting through the shell's waker.
#[cfg(feature = "demo")]
fn demo_app(
    waker: &backend::Waker,
    dirs: paths::AppDirs,
    settings: settings::Settings,
) -> app::App {
    app::App::demo(waker, dirs, settings)
}

/// Without the `demo` feature no run is a demo.
#[cfg(not(feature = "demo"))]
fn demo_app(
    _waker: &backend::Waker,
    dirs: paths::AppDirs,
    settings: settings::Settings,
) -> app::App {
    app::App::headless(dirs, settings).0
}

/// The tour `--demo-tour-script` names; clap has already checked the name.
#[cfg(feature = "demo")]
fn tour_script(name: &str) -> zapfast::demo::tour::Script {
    zapfast::demo::tour::Script::from_name(name).unwrap_or_default()
}

fn native_options(
    demo: bool,
    geometry: fastframe_shell::window::Geometry,
) -> eframe::NativeOptions {
    let default_size = demo_size_arg().unwrap_or([1180.0, 780.0]);
    let viewport = egui::ViewportBuilder::default()
        .with_title(if demo { "ZapFast Demo" } else { "ZapFast" })
        .with_app_id(if demo {
            "zapfast-demo".to_owned()
        } else {
            fastframe_desktop::desktop_entry("zapfast")
        });
    // The remembered size and position, from the settings, over the default
    // size. Demo runs keep their fixed screenshot size.
    let viewport = viewport.with_inner_size(default_size);
    let viewport = if demo {
        viewport
    } else {
        geometry.apply(viewport)
    };
    let viewport = viewport
        // Keep the floor small enough that Windows can still snap the window
        // into narrow Aero Snap and LG Screen Split zones (a 2560 px ultrawide
        // split four ways is about 640 px wide, which a 720 px minimum blocks).
        .with_min_inner_size([400.0, 300.0])
        .with_icon(app_icon())
        // macOS uses a full-size content view under the traffic lights.
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        // Windows and Linux: no frame when ZapFast draws its own title bar.
        // Fixed for the window's life; a new choice replaces the window.
        .with_decorations(!fastframe_titlebar::enabled());
    // eframe caps the restored size at the largest monitor, but under Wayland
    // winit reports a monitor's integer scale (a 125% screen counts as 200%),
    // which makes that cap far too small: a window left tall came back short
    // after closing to the tray. The first frame checks the size instead.
    #[cfg(target_os = "linux")]
    let viewport = viewport.with_clamp_size_to_monitor_size(false);
    // ZapFast keeps no eframe storage of its own (the `persistence` feature is
    // off). eframe loaded the window it had saved at every start, whatever the
    // settings remembered, so the window opened where a release before 0.20
    // left it (#874), and egui's memory brought back a zoom that scaled that
    // geometry a second time. The settings hold the window, in logical pixels,
    // and the zoom.
    eframe::NativeOptions {
        viewport,
        ..Default::default()
    }
}

/// The size, in physical pixels, a window gets when it is larger than the
/// monitor it is on, or `None` when it fits.
#[cfg(any(target_os = "linux", test))]
fn size_within_monitor(window: (u32, u32), monitor: (u32, u32)) -> Option<(u32, u32)> {
    if monitor.0 == 0 || monitor.1 == 0 || (window.0 <= monitor.0 && window.1 <= monitor.1) {
        return None;
    }
    Some((window.0.min(monitor.0), window.1.min(monitor.1)))
}

/// Shrinks a restored window that is larger than its monitor, which some
/// Linux systems cannot show. The window's own scale is exact where the
/// monitor's is rounded, so this compares physical pixels.
#[cfg(target_os = "linux")]
fn fit_to_monitor(ctx: &egui::Context, frame: &eframe::Frame) {
    let Some(window) = frame.winit_window() else {
        return;
    };
    let Some(monitor) = window.current_monitor() else {
        return;
    };
    let (inner, size) = (window.inner_size(), monitor.size());
    let Some((width, height)) =
        size_within_monitor((inner.width, inner.height), (size.width, size.height))
    else {
        return;
    };
    log::warn!(
        "the restored window ({}x{}) is larger than its monitor; fitting it to {width}x{height}",
        inner.width,
        inner.height
    );
    let points = ctx.input(|input| input.pixels_per_point);
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
        egui::vec2(width as f32, height as f32) / points,
    ));
}

/// eframe adapter holding the long-lived [`app::App`] for one window; it goes
/// back to the shell when the window closes.
struct Shell {
    /// Whether this window's first frame checked that a monitor shows it.
    window_recovery_checked: bool,
    /// Whether the last logic pass has not been drawn yet: eframe runs only
    /// the logic of a minimized, occluded or never shown window.
    undrawn_pass: bool,
    /// Since when every pass ran without drawing the window.
    undrawn_since: Option<std::time::Instant>,
    /// Opens this window's links with an activation token.
    #[cfg(all(unix, not(target_os = "macos")))]
    links: zapfast::opener::Links,
    /// Logs an update that froze the window for a moment.
    stalls: fastframe_shell::StallWatch,
    update_receipt: Option<fastframe_update::Receipt>,
    app: fastframe_shell::Held<app::App>,
    /// This window's unread overlay on its taskbar button.
    #[cfg(target_os = "windows")]
    taskbar: zapfast::notify::Taskbar,
    #[cfg(feature = "demo")]
    shot: Option<Shot>,
    #[cfg(feature = "demo")]
    tour: Option<zapfast::demo::tour::Tour>,
    #[cfg(feature = "demo")]
    hover: Option<egui::Pos2>,
    #[cfg(feature = "demo")]
    open_phone_menu: bool,
}

/// Pending screenshot request.
#[cfg(feature = "demo")]
#[derive(Clone)]
struct Shot {
    path: std::path::PathBuf,
    due: std::time::Instant,
    asked: bool,
    /// The picture, once the window has drawn it.
    image: std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<egui::ColorImage>>>>,
}

#[cfg(feature = "demo")]
impl Shell {
    fn drive_shot(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        ctx.request_repaint();
        if !shot.asked && std::time::Instant::now() >= shot.due {
            let taken = std::sync::Arc::clone(&shot.image);
            ctx.request_screenshot(move |image| {
                *taken.lock().unwrap_or_else(|p| p.into_inner()) = Some(image);
            });
            shot.asked = true;
        }
        let image = shot.image.lock().unwrap_or_else(|p| p.into_inner()).take();
        let Some(image) = image else {
            return;
        };
        let [width, height] = image.resolution().map(|side| side as u32);
        let pixels: Vec<u8> = image
            .pixels()
            .iter()
            .flat_map(|pixel| pixel.to_srgba_unmultiplied())
            .collect();
        match image::RgbaImage::from_raw(width, height, pixels) {
            Some(buffer) => match buffer.save(&shot.path) {
                Ok(()) => log::info!("wrote {}x{} to {}", width, height, shot.path.display()),
                Err(error) => log::error!("could not write {}: {error}", shot.path.display()),
            },
            None => log::error!("the frame buffer did not match {width}x{height}"),
        }
        self.shot = None;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for Shell {
    #[cfg(feature = "demo")]
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if let Some(tour) = &mut self.tour {
            tour.input(&mut self.app, ctx, input);
        }
        // Moves the pointer only while it is elsewhere: each move restarts
        // egui's tooltip delay, so a fake pointer that kept moving in place
        // would never show one.
        if let Some(pos) = self.hover
            && ctx.input(|input| input.pointer.latest_pos()) != Some(pos)
        {
            input.events.push(egui::Event::PointerMoved(pos));
        }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let mut stalls = std::mem::take(&mut self.stalls);
        stalls.logic(|| self.window_logic(ctx, frame));
        self.stalls = stalls;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut stalls = std::mem::take(&mut self.stalls);
        stalls.ui(|| self.window_ui(ui));
        self.stalls = stalls;
    }

    /// Saves essential state before the window closes.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.save_state();
    }
}

impl Shell {
    fn window_logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if !std::mem::replace(&mut self.window_recovery_checked, true) {
            fastframe_shell::window::recover_offscreen(ctx, frame);
            #[cfg(target_os = "linux")]
            fit_to_monitor(ctx, frame);
        }
        #[cfg(target_os = "windows")]
        restore_focus(frame);
        let app = &mut *self.app;
        #[cfg(feature = "demo")]
        if let Some(tour) = self.tour.as_mut() {
            tour.drive(app, ctx);
        }
        // The call window opens in the corner of the screen this window is on.
        if app.call.is_some()
            && let Some(monitor) = frame
                .winit_window()
                .and_then(|window| window.current_monitor())
        {
            let scale = monitor.scale_factor() as f32;
            let (position, size) = (monitor.position(), monitor.size());
            app.main_monitor = Some(egui::Rect::from_min_size(
                egui::pos2(position.x as f32 / scale, position.y as f32 / scale),
                egui::vec2(size.width as f32 / scale, size.height as f32 / scale),
            ));
        }
        app.background_frame(ctx);
        app.window_logic(ctx);
        // A window nobody sees (minimized, occluded, or never shown by the
        // compositor) leaves a call to the call window alone.
        if std::mem::replace(&mut self.undrawn_pass, true) {
            let since = *self
                .undrawn_since
                .get_or_insert_with(std::time::Instant::now);
            if since.elapsed() >= std::time::Duration::from_secs(2) {
                app.main_window_undrawn(ctx);
            }
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        self.links.drive(ctx, frame);
        #[cfg(target_os = "windows")]
        if std::mem::take(&mut app.raise_window) && !raise_window(frame) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        #[cfg(target_os = "windows")]
        if let (Some(window), Some(count)) = (frame.winit_window(), app.taskbar_badge_count())
            && let Some(at) = self.taskbar.show(window, count, app.locale)
        {
            ctx.request_repaint_after(at.saturating_duration_since(std::time::Instant::now()));
        }
        // The chat header is 60 points and zooms; the linking screen keeps
        // AppKit's own 28-point strip.
        // Over the rail alone the lights have a 32-point strip of their own.
        let title_bar = if zapfast::ui::macos_title_strip(app, ctx) {
            zapfast::ui::title_strip_height(ctx)
        } else if app.is_linked() && !app.app_lock.is_locked() {
            zapfast::ui::appkit_bar_height(zapfast::theme::TOP_BAR_HEIGHT, ctx.zoom_factor())
        } else {
            28.0 / ctx.zoom_factor()
        };
        fastframe_titlebar::align_traffic_lights(frame, ctx, title_bar);
        #[cfg(feature = "demo")]
        {
            // Keep requesting the configured screenshot size until it is applied.
            if self.shot.is_some()
                && let Some([w, h]) = demo_size_arg()
            {
                let now = ctx.input(|input| input.raw.screen_rect.map(|rect| rect.size()));
                if now.is_none_or(|now| (now.x - w).abs() > 1.0 || (now.y - h).abs() > 1.0) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                }
            }
            self.drive_shot(ctx);
        }
    }

    fn window_ui(&mut self, ui: &mut egui::Ui) {
        self.undrawn_pass = false;
        self.undrawn_since = None;
        let app = &mut *self.app;
        #[cfg(feature = "demo")]
        if std::mem::take(&mut self.open_phone_menu) {
            egui::Popup::open_id(ui.ctx(), zapfast::demo::phone_menu_popup_id());
        }
        app.frame_ui(ui);
        let startups: Vec<_> = app
            .accounts
            .iter_mut()
            .filter_map(|account| account.backend.take_startup())
            .collect();
        if let Some(receipt) = self.update_receipt.take() {
            std::thread::spawn(move || {
                if let Err(error) = receipt.acknowledge() {
                    log::warn!("could not acknowledge the update: {error:#}");
                    return;
                }
                for startup in startups {
                    let _ = startup.send(());
                }
                receipt.clean_up();
            });
        } else {
            for startup in startups {
                let _ = startup.send(());
            }
        }
        #[cfg(feature = "demo")]
        match self.tour.as_mut() {
            Some(tour) => tour.observe(app, ui.ctx()),
            // A demo without a tour still answers the interface's commands
            // itself, since there is no backend to answer them.
            None => zapfast::demo::tour::respond(app),
        }
    }
}

/// Gives a visible window back the keyboard focus it lost while opening.
///
/// Opening maximized shows and hides the window before its first frame. The
/// hide takes the focus but leaves the window active, so showing it again
/// activates nothing and the focus stays empty. Windows then sends each key as
/// a system key, which types its character and also plays the error sound.
#[cfg(target_os = "windows")]
fn restore_focus(frame: &eframe::Frame) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetActiveWindow, GetFocus, SetFocus};

    let visible = frame
        .winit_window()
        .is_some_and(|window| window.is_visible() == Some(true));
    if visible
        && let Ok(handle) = frame.window_handle()
        && let RawWindowHandle::Win32(handle) = handle.as_raw()
    {
        let window = handle.hwnd.get() as HWND;
        // SAFETY: these read and set this thread's own focus. A window that is
        // not its active one is left alone.
        unsafe {
            if !window.is_null() && GetActiveWindow() == window && GetFocus().is_null() {
                SetFocus(window);
            }
        }
    }
}

/// Restores and raises the window through Win32. winit's own focus presses
/// and releases a synthetic Alt first, which other apps' global hotkeys see
/// as Right Alt. A tray click or another launch lets this process come
/// forward; returns whether the window is now in front, so the caller can
/// fall back to winit's focus when Windows refuses.
#[cfg(target_os = "windows")]
fn raise_window(frame: &eframe::Frame) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };

    let Ok(handle) = frame.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return false;
    };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    // SAFETY: a live top-level window of this process, on its own thread.
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
        GetForegroundWindow() == hwnd
    }
}

/// The call window alone, for a call that rings while the main window is in the tray. The app
/// keeps running as it does in the tray; the window closes once the call is no longer shown in it,
/// and makes way for the main window when that is asked for.
struct CallShell {
    app: fastframe_shell::Held<app::App>,
    window: zapfast::ui::call::StandaloneWindow,
}

impl eframe::App for CallShell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.window.logic(&mut self.app, ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.window.drawn();
        zapfast::ui::call::standalone(ui, &self.app);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.save_state();
    }
}

fn app_icon() -> egui::IconData {
    #[cfg(target_os = "macos")]
    {
        // eframe replaces the bundle's Dock icon with this viewport icon.
        let image = image::load_from_memory(include_bytes!("../packaging/macos/icon-1024.png"))
            .expect("bundled macOS icon")
            .into_rgba8();
        egui::IconData {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        const SIZE: usize = 128;
        egui::IconData {
            rgba: zapfast::util::app_icon_rgba(SIZE),
            width: SIZE as u32,
            height: SIZE as u32,
        }
    }
}

#[cfg(all(test, feature = "demo"))]
mod tests {
    use super::*;

    /// `quit` is the subcommand, not a link to open.
    #[test]
    fn quit_is_a_subcommand() {
        let cli = Cli::try_parse_from(["zapfast", "quit"]).unwrap();
        assert!(matches!(cli.command, Some(Control::Quit)));
        assert_eq!(Control::Quit.verb(), "quit");
    }

    /// A number split over several arguments is one number.
    #[test]
    fn a_number_may_span_arguments() {
        let cli = Cli::try_parse_from(["zapfast", "5594", "9277-7990"]).unwrap();
        assert_eq!(cli.link.join(" "), "5594 9277-7990");
        assert!(cli.command.is_none());
        let cli = Cli::try_parse_from(["zapfast", "+55", "(94)", "9277-7990"]).unwrap();
        assert_eq!(
            zapfast::wa_link::parse_argument(&cli.link.join(" ")),
            Some(zapfast::wa_link::WaLink::Chat {
                phone: "559492777990".into(),
                text: None
            })
        );
        let cli = Cli::try_parse_from(["zapfast", "wa://send?phone=559492777990"]).unwrap();
        assert_eq!(cli.link.len(), 1);
    }

    /// Quitting succeeds when the running copy takes it and, quietly, when
    /// nothing runs; reloading themes with nothing running fails.
    #[test]
    fn quit_reports_what_the_running_copy_did() {
        use std::io::ErrorKind;
        assert_eq!(control(&Control::Quit, Ok(())), (0, None));
        assert_eq!(
            control(&Control::Quit, Err(ErrorKind::NotFound.into())),
            (0, None)
        );
        assert_eq!(
            control(&Control::Quit, Err(ErrorKind::TimedOut.into())).0,
            1
        );
        assert_eq!(
            control(&Control::ReloadThemes, Err(ErrorKind::NotFound.into())).0,
            1
        );
        assert_eq!(control(&Control::ReloadThemes, Ok(())), (0, None));
    }

    #[test]
    fn tour_cli_accepts_manual_and_delayed_starts() {
        let cli = Cli::try_parse_from(["zapfast", "--demo-tour"]).unwrap();
        assert!(cli.demo_tour);
        assert!(cli.demo_tour_delay.is_none());
        let cli =
            Cli::try_parse_from(["zapfast", "--demo-tour", "--demo-tour-delay", "5000"]).unwrap();
        assert_eq!(cli.demo_tour_delay, Some(5000));
        assert!(Cli::try_parse_from(["zapfast", "--demo-tour-delay", "5000"]).is_err());
        assert!(Cli::try_parse_from(["zapfast", "--demo-tour", "--demo-page", "login",]).is_err());
    }

    #[test]
    fn tour_cli_picks_a_script_and_a_frame_capture() {
        let cli = Cli::try_parse_from(["zapfast", "--demo-tour"]).unwrap();
        assert_eq!(
            tour_script(&cli.demo_tour_script),
            zapfast::demo::tour::Script::Launch
        );
        let cli = Cli::try_parse_from([
            "zapfast",
            "--demo-tour",
            "--demo-tour-script",
            "whats-new",
            "--demo-tour-frames",
            "frames",
            "--demo-fps",
            "60",
        ])
        .unwrap();
        assert_eq!(
            tour_script(&cli.demo_tour_script),
            zapfast::demo::tour::Script::WhatsNew
        );
        assert_eq!(
            cli.demo_tour_frames.as_deref(),
            Some(std::path::Path::new("frames"))
        );
        assert_eq!(cli.demo_fps, Some(60));
        assert!(
            Cli::try_parse_from(["zapfast", "--demo-tour", "--demo-tour-script", "other"]).is_err()
        );
        assert!(Cli::try_parse_from(["zapfast", "--demo-tour-script", "whats-new"]).is_err());
        assert!(Cli::try_parse_from(["zapfast", "--demo-tour", "--demo-fps", "30"]).is_err());
        assert!(
            Cli::try_parse_from([
                "zapfast",
                "--demo-tour",
                "--demo-tour-frames",
                "frames",
                "--demo-tour-delay",
                "5000",
            ])
            .is_err()
        );
    }
}

#[cfg(test)]
mod window_fit_tests {
    use super::*;

    #[test]
    fn a_window_is_shrunk_only_when_it_exceeds_the_monitor() {
        assert_eq!(size_within_monitor((1500, 1380), (3440, 1440)), None);
        assert_eq!(size_within_monitor((3440, 1440), (3440, 1440)), None);
        assert_eq!(
            size_within_monitor((3600, 1380), (3440, 1440)),
            Some((3440, 1380))
        );
        assert_eq!(
            size_within_monitor((900, 2000), (1920, 1080)),
            Some((900, 1080))
        );
        // A monitor that reports no size leaves the window alone.
        assert_eq!(size_within_monitor((900, 800), (0, 0)), None);
    }
}

#[cfg(test)]
mod startup_failure_tests {
    use super::*;

    #[test]
    fn a_failed_start_shows_its_details_and_the_log() {
        let log = std::path::Path::new("C:/zapfast/zapfast.log");
        let text = startup_failure_text("The directory is not writable", log);
        assert!(text.starts_with("ZapFast could not start."));
        assert!(text.contains("The directory is not writable"));
        assert!(text.contains(&log.display().to_string()));
    }
}

#[cfg(test)]
mod log_filter_tests {
    use super::*;

    fn matches(filter: &str, level: log::Level, target: &str) -> bool {
        let logger = env_logger::Builder::new().parse_filters(filter).build();
        logger.matches(
            &log::Record::builder()
                .level(level)
                .target(target)
                .args(format_args!("fixture"))
                .build(),
        )
    }

    /// A compositor without data-control makes arboard fall back to X11 and
    /// warn. That is expected, so the default log must not record it, while a
    /// genuine arboard failure still must.
    #[test]
    fn the_default_log_drops_arboards_wayland_fallback_warning() {
        let filter = default_log_filter(false);
        assert!(!matches(
            filter,
            log::Level::Warn,
            "arboard::platform::linux"
        ));
        assert!(matches(
            filter,
            log::Level::Error,
            "arboard::platform::linux"
        ));
        assert!(matches(
            filter,
            log::Level::Warn,
            "zapfast::backend::worker"
        ));
    }

    /// Every log names the face chosen for each fallback script, without
    /// asking a reporter to start with `--verbose`.
    #[test]
    fn the_default_log_records_the_fallback_fonts() {
        assert!(matches(
            default_log_filter(false),
            log::Level::Info,
            "fastframe_fonts::system"
        ));
        assert!(!matches(
            default_log_filter(false),
            log::Level::Debug,
            "fastframe_fonts::system"
        ));
    }

    #[test]
    fn default_log_records_protocol_recovery_lifecycle_and_redacts_other_client_info() {
        let filter = default_log_filter(false);
        assert!(matches(filter, log::Level::Info, "Client/AppState"));
        assert!(!matches(filter, log::Level::Info, "AppState"));
        // env_logger cannot select a literal target containing '/'. The
        // broader Client INFO target must remain inside the redaction boundary.
        assert!(matches(filter, log::Level::Info, "Client/Message"));
        let record = log::Record::builder()
            .level(log::Level::Info)
            .target("Client/Message")
            .module_path(Some("whatsapp_rust::client::message"))
            .args(format_args!("private"))
            .build();
        assert_eq!(
            redact_protocol(&record, "private 12345@s.whatsapp.net"),
            Some(std::borrow::Cow::Borrowed(
                "protocol diagnostic (private details omitted)"
            ))
        );
    }

    #[test]
    fn app_state_info_is_redacted_even_with_a_custom_log_target() {
        let record = log::Record::builder()
            .args(format_args!("private 12345@s.whatsapp.net"))
            .level(log::Level::Info)
            .target("Client/AppState")
            .module_path(Some("whatsapp_rust::client::app_state"))
            .build();
        assert_eq!(
            redact_protocol(
                &record,
                "Recovered the regular_low collection from the primary device: 12345@s.whatsapp.net"
            ),
            Some(std::borrow::Cow::Borrowed(
                "app-state regular_low recovery reply applied by library"
            ))
        );
    }

    #[test]
    fn verbose_keeps_arboard_warnings() {
        assert!(matches(
            default_log_filter(true),
            log::Level::Warn,
            "arboard::platform::linux"
        ));
    }
}

#[cfg(test)]
mod eframe_storage_tests {
    /// ZapFast builds no eframe storage, so nothing eframe saved for it is
    /// read at start (#874) and the window comes from the settings alone.
    /// eframe's `persistence` feature is what brings `ron` in, through any
    /// crate that asks for it, so its absence from eframe's own dependencies
    /// in the lock file is the proof that the feature is off.
    #[test]
    fn eframe_keeps_no_storage_of_its_own() {
        let lock = include_str!("../Cargo.lock");
        // By line: a Windows checkout ends them with CRLF.
        let package = lock
            .split("[[package]]")
            .find(|package| package.lines().any(|line| line == "name = \"eframe\""))
            .expect("eframe is a dependency");
        assert!(
            !package.contains("\"ron\""),
            "eframe has the persistence feature back, and reads the window a release before 0.20 saved (#874)"
        );
    }
}
