# Quick Presenter

[Website](https://quickpresenter.com/) ·
[Downloads](https://github.com/koichiro/quick-presenter/releases) ·
[CLI reference](docs/CLI.md) ·
[Changelog](CHANGELOG.md) ·
[Privacy](https://quickpresenter.com/privacy/)

![Rust](https://img.shields.io/badge/language-Rust-b7410e)
[![License](https://img.shields.io/badge/license-GPL--3.0--only-blue)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey)
![Input](https://img.shields.io/badge/input-PDF-orange)

![Quick Presenter icon](assets/icons/png/quick-presenter-icon-128.png)

**PDF slides, presenter notes, and live audience interaction.**

Quick Presenter plays prepared PDF slide decks in separate presenter and audience
windows. The presenter sees the current slide, next-slide preview, speaker notes,
timer, clock, and page status. Keyboard navigation, fullscreen, blackout, and
saved window placement keep the presentation close at hand.

The bundled `qp` CLI lets scripts and external AI agents read slide text and
notes, control playback, and watch presentation changes. Quick Presenter handles
PDF display and presentation state; your integration supplies interpretation,
narration, or other automation. The app does not create slides or bundle an AI
model or TTS engine.

Version **3.0.0** introduces **Audience Live**: attendees join from a browser
with a QR code and send reactions and comments that appear over your slides.
Use local LAN hosting or configure a compatible remote relay. PDF playback,
presenter notes, and the existing `qp` CLI remain at the center of the app.

**Release status:** [v3.0.0](https://github.com/koichiro/quick-presenter/releases/tag/v3.0.0)
is the stable GitHub release for macOS Apple silicon (DMG) and Ubuntu amd64 (DEB).
Mac App Store and Microsoft Store updates follow their own review and rollout
schedules. Check your installed version for Audience Live support.
See the [changelog](CHANGELOG.md) for changes and release limitations.

## Audience Live in v3.0.0

Bring audience responses into a PDF presentation without distributing the deck
or speaker notes. Attendees scan the join QR code and use their browser to send
thumbs-up, heart, applause, laugh, and question reactions, plus short comments.
The presenter sees the connection count, recent reactions, and comment history.

### Flowing comments

Comments move across the Audience Window in spaced lanes while reactions
animate over the slide. Anonymous comments display just their message.

![Anonymous English and Japanese comments flowing over a PDF slide with animated reactions](docs/assets/audience-live/flowing.gif)

### Bubble comments

Comments enter from the bottom right and stack upward in translucent cards.
Up to five settled bubbles stay visible, making recent messages easier to read.

![Anonymous English and Japanese comments stacking in bubbles at the lower right of a PDF slide with animated reactions](docs/assets/audience-live/bubbles.gif)

In **Settings > Comment display**, enable **Flowing comments**, **Bubble
comments**, or both. Flowing comments are on by default; bubbles are off.
**Pause** clears visible comments while reception and presenter history continue;
**Resume** shows new comments without replaying paused messages. Blackout hides
the slide and audience overlays together. Comments are also saved in rotating
local logs; see [privacy and retention](docs/PRIVACY.md).

### Start a local LAN session

If you previously imported relay settings, stop Audience Live and choose
**Settings > Reset** to return to local hosting. Saved relay settings remain
selected until you reset them.

1. Open a PDF and connect the presenter computer and audience devices to the
   same trusted LAN. Select the LAN IPv4 address in the Audience Live panel.
2. Click **Audience Live ON**. The Audience Window shows a join screen with a
   QR code and URL; attendees scan it with their phones.
3. Advance once to show your PDF. Reactions and comments continue during
   playback. Previous from PDF page 1 returns to the join screen.
4. Click **Audience Live OFF** to end the session and invalidate its join link.

Local hosting needs no relay account. Venue Wi-Fi isolation or firewall rules
can prevent devices from joining; local HTTP/WebSocket traffic is unencrypted.

### Use Audience Live beyond your LAN

A relay lets attendees join from other networks, including over the Internet.
Choose the option that fits your presentation and hosting needs:

- **Self-hosted OSS Relay:** [Quick Presenter Relay](https://github.com/koichiro/quick-presenter-relay)
  is an open-source server for Audience Live reactions and comments. Run it on
  your own infrastructure and configure HTTPS for remote access. See its
  [self-hosting guide](https://github.com/koichiro/quick-presenter-relay/blob/main/docs/SELF_HOSTED.md)
  for setup and generating the Quick Presenter connection settings.
- **Official Relay service:** If you cannot deploy your own relay, prefer to
  leave server operations to the service, or are planning a larger presentation,
  use [Quick Presenter Official Relay](https://shop.quickpresenter.com/).
  Visit the Shop for service plans and setup information.

To start a relay session:

1. Obtain the relay's TOML settings file from your self-hosted server or Official
   Relay service. The presenter computer and attendees need Internet access to
   the relay; they do not need to share a LAN.
2. Open a PDF and, while Audience Live is off, import the TOML file through
   **Settings > Import settings**. The settings apply immediately.
3. For an unused Official Relay ticket, open its details in your account, select
   **Review activation**, and confirm when ready. Activation starts the ticket's
   validity period. Skip this step if the ticket is already active.
4. Click **Audience Live ON**, then share the join URL or have attendees scan the
   QR code. Advance once to show your PDF; reactions and comments continue.
5. Click **Audience Live OFF** when the presentation ends.

Relay service access is separate from the app. Network errors are reported
without stopping PDF playback.

An experimental **Sticky QR code** option keeps a small join QR at the bottom
left of PDF pages. It is off by default. The full join screen remains available.

See [local sessions](docs/AUDIENCE_LOCAL.md),
[comment display](docs/AUDIENCE_COMMENTS.md), and
[remote relay setup and recovery](docs/AUDIENCE_RELAY.md).

## Install

Use the package for your platform:

| Platform | Installation | CLI |
| --- | --- | --- |
| macOS direct | Download the signed/notarized DMG from [GitHub Releases](https://github.com/koichiro/quick-presenter/releases) and copy the app to Applications or a writable user Applications folder. | `Quick Presenter.app/Contents/MacOS/qp` |
| Mac App Store | Install from the [Mac App Store](https://apps.apple.com/app/quick-presenter-pdf-slides/id6820406883); the Store channel requires macOS 14.4 or later. | Since **2.5.0**: `Quick Presenter.app/Contents/Helpers/ControlCLI.app/Contents/MacOS/qp` |
| Windows x64 | Install from [Microsoft Store](https://apps.microsoft.com/detail/9N913S9NJ6D1). | Registered `qp.exe` app execution alias |
| Ubuntu x64 | Install the released `quick-presenter_<version>_amd64.deb` from [GitHub Releases](https://github.com/koichiro/quick-presenter/releases). | `/usr/bin/qp` |

Mac App Store versions before 2.5.0 do not provide CLI control. GitHub and the
stores distribute their builds on separate schedules. Microsoft Store is the
supported Windows channel. Windows MSI, direct MSIX, and raw CI executables
are validation artifacts.

Launch the installed app and choose **Open**, or drop a PDF onto its presenter
or audience window. On macOS, install the app before using PDF drag and drop:
dropping onto the app icon while it is still on the read-only DMG is unsupported.

See [installation and launch details](docs/RELEASE.md) and
[CLI paths and PATH setup](docs/CLI.md#installation). Use the GUI and CLI from
the same package; keep the macOS CLI inside its signed app bundle.

## Start with the CLI

After setting up the matching CLI on PATH:

```sh
qp --version --json
qp open slides.pdf --json
qp status --json
```

`qp open` can start the companion GUI. In the Mac App Store build, the first
open of a new PDF presents a permission picker: select the exact requested file
within 120 seconds. Later opens can reuse its saved read-only bookmark.

Wait for `opening: false`, `render_state: "ready"`, and `notes_state: "ready"`.
Then read the deck or request controls:

```sh
# Export the entire deck without navigating
qp export --json > deck-context.json

# Read the current and next page, then navigate
qp context --full --json
qp goto 3 --json
qp next --json

# Observe state; stop watch with Ctrl-C
qp status --json
qp watch --json
```

Presentation commands other than `open` require a running GUI; metadata commands
such as `--version` and `--help` work without one. Content queries also require
an open PDF. Navigation acknowledges the logical page, so query status before
assuming rendering or notes are ready. Check exit codes and JSON errors on
stderr before retrying a request whose outcome is uncertain.

| Capability | Commands |
| --- | --- |
| Read slide text and speaker notes | `qp slide --full --json`, `qp context --full --json`, `qp export --json` |
| Open/close and control playback | `qp open slides.pdf --json`, `qp close --json`, `qp next --json`, `qp goto 3 --json`, `qp blackout on --json` |
| Query state and observe changes | `qp status --json`, `qp timer elapsed --json`, `qp watch --json` |

The interface remains **Control Protocol v1**, introduced in 2.0.0. Parse JSON
fields and error codes, accept additional object fields, and treat watch output
as NDJSON. Export returns one JSON array; `--include-next` enables the older
format with duplicated next-page context. Text extraction does not perform OCR
or interpret images; image-only pages may have empty text.

See the [CLI reference](docs/CLI.md), [protocol contract](docs/CONTROL_PROTOCOL.md),
and [export JSON Schema](docs/schemas/qp-export.schema.json).

## Integration examples

### Interactive AI Presenter

An external agent reads the deck with `qp export --json`, answers questions,
and selects relevant pages. It can save the session/document identity and page,
then restore that position on request after checking the same document is open.

[![Interactive AI Presenter with Codex](website/src/assets/interactive-ai-poster.jpg)](https://quickpresenter.com/#agentic-presentation)

[Watch the short demo](https://quickpresenter.com/#agentic-presentation)
(29 seconds, no audio; processing waits edited) ·
[Prompt and reproduction guide](docs/INTERACTIVE_AI_PRESENTER.md) ·
[Sample PDF with notes](website/src/assets/interactive-ai-sample.pdf)

### Autopilot

The external Python runner reads prepared speaker notes aloud using optional
[Kokoro](https://github.com/hexgrad/kokoro) TTS, waits for audio completion, then
requests the next page. It checks rendering and note readiness and stops on
failure. TTS setup and model downloads are separate from Quick Presenter.

[![Autopilot narration and page advance](website/src/assets/kokoro-demo-poster.jpg)](https://quickpresenter.com/#autopilot)

[Watch Autopilot](https://quickpresenter.com/#autopilot)
(72 seconds, English narration) · [Runner and setup](examples/autopresent/README.md)

## PDF slides and speaker notes

Export your finished deck from Keynote, PowerPoint, Google Slides,
[Marp](https://marp.app/), or [LaTeX Beamer](https://ctan.org/pkg/beamer).
The app opens the resulting PDF, not the authoring project. Password-protected
PDFs are rejected without replacing an already active deck.

Speaker notes require supported PDF annotations. Ordinary slide exports or
visible notes-page layouts do not guarantee extractable presenter notes.
The tested workflows are:

- **Marp:** write notes in Markdown comments and export with
  `marp --no-config --pdf --pdf-notes talk.md --output talk.pdf`.
- **Beamer:** use transparent `pdfcomment` Text annotations as described in
  the [speaker-note compatibility guide](docs/SPEAKER_NOTE_COMPATIBILITY.md).

Check the exported notes before a talk. See [PDF compatibility](docs/PDF_COMPATIBILITY.md)
and the [notes-bearing sample](website/src/assets/interactive-ai-sample.pdf).

The audience-facing window is called **Audience Window** starting with v3.0.0
(previously Slide Window). Use **Window > Show Audience Window**,
**Hide Audience Window**, or **Bring Audience Window to Front** to manage it.
See the [Audience Window contract](docs/AUDIENCE_WINDOW.md) for its role and
compatibility guarantees.

On orderly exit, the app remembers the PDF and normal audience-window placement.
The next launch reopens the PDF at page 1 in windowed mode; an explicit startup
PDF takes precedence. Missing or inaccessible files leave the app ready to
select another deck. Display changes use an available-screen fallback; Wayland
leaves placement to the compositor. Valid external PDF saves reload the active
deck while preserving the current page where possible and retaining the last
good display through incomplete or failed saves.

See [keyboard controls](docs/KEYBOARD.md), [window placement](docs/AUDIENCE_WINDOW_PLACEMENT.md),
[privacy/reset](docs/PRIVACY.md), and [diagnostic logs](docs/PACKAGING.md#diagnostic-logs).

<details>
<summary>macOS screenshots (recorded with v2.0.0)</summary>

![Presenter window with slide text and speaker notes](website/src/assets/presenter-window-v2-macos.png)

![Audience Window](docs/assets/audience-window-title-en-macos.png)

The screenshots use the [repository-owned sample deck](docs/samples/quick-presenter-demo.md).

</details>

## Build and development

The app is built with Rust, Slint, and PDFium. Install Rust stable and Python 3:

```sh
python3 scripts/fetch_pdfium.py
cargo build --bins
cargo run --bin quick-presenter -- --pdf tests/fixtures/marp-speaker-notes.pdf
```

For development CLI use, keep `target/debug/qp` beside the GUI binary and use
both from the same checkout. Packaged macOS rendering needs its signed helper
layout; follow [packaging instructions](docs/PACKAGING.md) for channel builds.

Run the standard checks after changing Rust, Slint, or build configuration:

```sh
cargo fmt --check
cargo check
cargo test
```

Dependency review uses `scripts/audit_deps.sh`; coverage uses
`scripts/coverage.sh` (80% line target). See [architecture](docs/ARCHITECTURE.md),
[repository conventions](AGENTS.md), [release instructions](docs/RELEASE.md),
and [validation results](docs/validation/README.md). Keep state transitions,
PDF ownership, rendering and error handling in Rust; Slint handles display and
input events.

## Development priorities

For isolated desktop validation, set `QP_PROFILE_DIR` to an absolute path in a
new private directory before launching the GUI executable. Startup restoration,
recent files, default TOML settings, diagnostic logs, and audience comment logs
then use that directory (logs are under `logs/`). Create the directory with
owner-only access; never point it at an existing user's profile. An explicit
`--config`, `--log-file`, or `QP_RECENT_FILES_PATH` still selects its explicit
destination, so keep those paths inside the validation directory as well.

This development override does not change the application identity or control
endpoint. On Unix, use a separate owner-only `XDG_RUNTIME_DIR` for the validation
GUI and its `qp` CLI. On Windows, run only one GUI per OS user so control requests
cannot target a different instance. It does not turn an unsigned development
build into a qualified signed or Store-installed package.

`main` is the 3.0.x development stream; `v2.5` preserves the maintenance
line at `a930165` before the v3 integration. Target maintenance fixes at `v2.5`
and forward-port applicable fixes to `main`. The former `v3.0.0` branch is no
longer the integration target.

Audience Live adds optional local and relay sessions alongside PDF playback.
See [Local Audience Sessions](docs/AUDIENCE_LOCAL.md),
[relay configuration](docs/AUDIENCE_RELAY.md), and the
[v3.0.0 release notes](https://github.com/koichiro/quick-presenter/releases/tag/v3.0.0).
The [RC1 checklist](docs/releases/V3_0_0_RC1.md) records prerelease verification.

## Contributing

Open or join an issue before broad changes. Keep PDF playback predictable and
editing, model inference, and speech orchestration outside the presentation
core. Start with [repository conventions](AGENTS.md) and the
[architecture notes](docs/ARCHITECTURE.md).

Related project: [Présentation.app](https://iihm.imag.fr/blanch/software/osx-presentation/),
a PDF presentation tool for macOS.

## License and security

Quick Presenter is licensed under [GPL-3.0-only](LICENSE). Release packages
include bundled-component licenses, corresponding-source notices, and
[artifact-bound SBOMs](docs/SBOM.md). See the
[PDF processing security policy](docs/PDF_RENDERING_SECURITY.md) for helper
isolation, update policy, and security limitations.

Paid distribution is allowed under the GPL, while preserving recipients' GPL
freedoms and providing corresponding source for the exact distributed build.
Bundled PDFium packages must retain PDFium and third-party license files; see
[packaging](docs/PACKAGING.md) for distribution requirements.
