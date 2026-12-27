# Gabarit

[![CI](https://github.com/Masmarino/Gabarit/actions/workflows/ci.yml/badge.svg)](https://github.com/Masmarino/Gabarit/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/%40masmarino%2Fgabarit)](https://www.npmjs.com/package/@masmarino/gabarit)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Angular design system for self-hosted applications — UI components and
dataviz, no external dependency.

## Installation

```bash
npm install @masmarino/gabarit
```

## Imports

Every component is an entry point of its own, named after its folder (the folder of the README the
link on its name opens). Import it from there:

```ts
import { Button } from '@masmarino/gabarit/button'
import { Select, type SelectOption } from '@masmarino/gabarit/select'
import { AuthLogin } from '@masmarino/gabarit/auth-login'
```

An application's bundler (esbuild, behind `ng build`) splits its code by file, and an entry point is
one file: a component only a lazily loaded page uses stays in that page's chunk, out of the first
download. The root, `@masmarino/gabarit`, exports every name too, but importing from it puts every component the application uses anywhere into its first
chunk: an application should not import from it.

A few entry points hold more than one component, because they are used together:

| Entry point      | Holds                                                                                          |
| ---------------- | ---------------------------------------------------------------------------------------------- |
| `accordion`      | `Accordion`, `AccordionItem`                                                                   |
| `app-shell`      | `AppShell`, `AppShellNavGroup`                                                                 |
| `card`           | `Card`, `CardHeader`, `CardLink`                                                               |
| `chart`          | The chart's building blocks (`ChartFrame`, `ChartAxis`, `ChartTooltip`…) and its scales, ticks and paths |
| `copy-button`    | `CopyButton` and the clipboard helpers (`copyToClipboard`, `ClipboardFeedback`…)               |
| `date-picker`    | `DatePicker`, `DateRangePicker`                                                                |
| `format`         | The formatting functions and their pipes                                                       |
| `icon`           | `Icon`, `IconRegistry`                                                                         |
| `list-toolbar`   | `ListToolbar`, `createListToolbarState`                                                        |
| `menu`           | `Menu`, `MenuTrigger`, `MenuItem`                                                              |
| `nav-tabs`       | `NavTabs`, `NavTab`                                                                            |
| `stat-tile`      | `StatTile`, `StatTileLink`                                                                     |
| `tabs`           | `Tabs`, `Tab`                                                                                  |
| `auth`           | The auth kit's ports, labels, rules and error helpers, `AuthPanel`, `AuthFooter`               |
| `mfa-enrollment` | `MfaEnrollment`, `TotpQr`, `BackupCodes`                                                       |
| `docs`           | The documentation reader (see below)                                                           |

The auth pages are `auth-login`, `auth-register`, `auth-activate` and `auth-reset-password`; the
account settings blocks `mfa-settings` and `passkey-settings`.

## Components

Each component has its own README, with the detail of its inputs and
outputs — the link is on its name.

### Atoms

| Component                                                                               | Selector               | Role                                                                 |
| --------------------------------------------------------------------------------------- | ---------------------- | -------------------------------------------------------------------- |
| [Avatar](avatar/README.md)                    | `gbt-avatar`           | User picture with an initials fallback.                              |
| [Badge](badge/README.md)                      | `gbt-badge`            | Status/category label pill.                                          |
| [Button](button/README.md)                    | `gbt-button`           | Action button.                                                       |
| [Checkbox](checkbox/README.md)                | `gbt-checkbox`         | Checkbox, integrated with forms.                                     |
| [CopyButton](copy-button/README.md)           | `gbt-copy-button`      | Copies a value to the clipboard, with a live-region confirmation.    |
| [Divider](divider/README.md)                  | `gbt-divider`          | Separating line with an optional centred label.                      |
| [GaugeBar](gauge-bar/README.md)               | `gbt-gauge-bar`        | Progress gauge with alert thresholds.                                |
| [Icon](icon/README.md)                        | `gbt-icon`             | Registered SVG icon, with generic built-in glyphs (`Gallery` story). |
| [IconMarker](icon-marker/README.md)           | `gbt-icon-marker`      | Icon on a soft tinted disc or tile, six tones.                       |
| [Input](input/README.md)                      | `gbt-input`            | Text or password field.                                              |
| [JobStatus](job-status/README.md)             | `gbt-job-status`       | CI job status glyph (extracted from the job graph).                  |
| [NotificationDot](notification-dot/README.md) | `gbt-notification-dot` | Dot or count overlaid on the corner of what it wraps.                |
| [SaveStatus](save-status/README.md)           | `gbt-save-status`      | Saving / saved / not saved status, live region.                      |
| [Skeleton](skeleton/README.md)                | `gbt-skeleton`         | Loading placeholder: line, circle or rectangle.                      |
| [Slider](slider/README.md)                    | `gbt-slider`           | Native range slider, integrated with forms.                          |
| [Sparkline](sparkline/README.md)              | `gbt-sparkline`        | Fixed-size trend mini-chart.                                         |
| [Spinner](spinner/README.md)                  | `gbt-spinner`          | Standalone loading indicator.                                        |
| [Switch](switch/README.md)                    | `gbt-switch`           | On/off toggle.                                                       |
| [Tag](tag/README.md)                          | `gbt-tag`              | Custom-colored, optionally removable label.                          |
| [Textarea](textarea/README.md)                | `gbt-textarea`         | Multiline text field.                                                |
| [CheckCircle](check-circle/README.md) | `gbt-check-circle` | The round of a thing to do: empty, or ticked. |
| [ColorBar](color-bar/README.md) | `gbt-color-bar` | A bar of colour that marks what it stands beside: an appointment, a note. |
| [ColorSwatch](color-swatch/README.md) | `gbt-color-swatch` | A round of colour one chooses among others, or none of them. |
| [DateTile](date-tile/README.md) | `gbt-date-tile` | A day, as on a wall calendar: its name over its number. |
| [DayDisc](day-disc/README.md) | `gbt-day-disc` | A day of a small calendar in a form. |
| [Disc](disc/README.md) | `gbt-disc` | A disc: a colour, two colours, an icon. |
| [Dot](dot/README.md) | `gbt-dot` | A dot of colour: something unread, a role or a list, a state. |
| [DropLine](drop-line/README.md) | `gbt-drop-line` | Where what one drags in a column will land: a ring and a line across it. |
| [Equalizer](equalizer/README.md) | `gbt-equalizer` | Three bars that dance while something plays. |
| [IconTile](icon-tile/README.md) | `gbt-icon-tile` | An icon, or a figure, in the middle of a disc or a rounded square of its colour. |
| [KeyCap](key-cap/README.md) | `gbt-key-cap` | A shortcut's keys, as on the keyboard. |
| [LogoTile](logo-tile/README.md) | `gbt-logo-tile` | The square of a community, of a server: its picture, else its initials on its colour. |
| [MentionCount](mention-count/README.md) | `gbt-mention-count` | The red count of what waits for one: mentions, private messages. |
| [OverlayPill](overlay-pill/README.md) | `gbt-overlay-pill` | A name written on an image: a face, a shared screen. |
| [PageTitle](page-title/README.md) | `gbt-page-title` | A page's title, large in the page, and the sentence that says what it is for. |
| [Ring](ring/README.md) | `gbt-ring` | A ring around a picture: a space's photo, a story to see. |
| [TextLink](text-link/README.md) | `button[gbt-text-link], a[gbt-text-link]` | A few words one clicks, within a sentence or a line. |
| [TypingDots](typing-dots/README.md) | `gbt-typing-dots` | The three dots of someone typing. |
| [GroupLabel](group-label/README.md) | `gbt-group-label` | The small title over some rows of a list or of a panel. |
| [GlassButton](glass-button/README.md) | `button[gbt-glass-button], a[gbt-glass-button]` | A round button of glass, for what floats and for a header's actions. |
| [MediaButton](media-button/README.md) | `button[gbt-media-button]` | A button of a call, of a player, of what is shown on an image: an icon on a ground of its own colour. |
| [ProgressBar](progress-bar/README.md) | `gbt-progress-bar` | How far something has gone, as a thin rounded bar. |
| [ProgressRing](progress-ring/README.md) | `gbt-progress-ring` | How far something has gone, or what is left of it, on a ring. |
| [SpeakingRing](pulse/README.md) | `gbt-speaking-ring` | Rings around a picture: who is speaking, what is ringing. |
| [QrCode](qr-code/README.md) | `gbt-qr-code` | A QR code, drawn from its modules, black on white with its margin (a phone reads it in dark mode too). |
| [NumberStepper](number-stepper/README.md) | `gbt-number-stepper` | A number to raise or lower: its title, and two buttons on either side of the value. |
| [VolumeSlider](volume-slider/README.md) | `gbt-volume-slider` | A volume on a dark ground: a call, a player. |
| [Waveform](waveform/README.md) | `gbt-waveform` | The bars of a sound: a voice message and how far it is played, a recording as it goes. |
| [Artwork](artwork/README.md) | `gbt-artwork` | The cover of an album, of a list, the photo of an artist; its drawing in its own colour until the picture comes. |
| [PresenceDot](presence-dot/README.md) | `gbt-presence-dot` | The dot of a person's presence; each state has its own shape, not only its colour. |

### Molecules

| Component                                                                                     | Selector                                 | Role                                                                   |
| --------------------------------------------------------------------------------------------- | ---------------------------------------- | ---------------------------------------------------------------------- |
| [Accordion](accordion/README.md)                | `gbt-accordion` / `gbt-accordion-item`   | Collapsible sections.                                                  |
| [Alert](alert/README.md)                        | `gbt-alert`                              | Persistent inline banner message.                                      |
| [Autocomplete](autocomplete/README.md)          | `gbt-autocomplete`                       | Text field with async suggestions.                                     |
| [AvatarGroup](avatar-group/README.md)           | `gbt-avatar-group`                       | Overlapping avatars with a +N overflow menu.                           |
| [Breadcrumb](breadcrumb/README.md)              | `gbt-breadcrumb`                         | Ancestor trail plus current segment.                                   |
| [Card](card/README.md)                          | `gbt-card`                               | Titled container.                                                      |
| [CheckboxGroup](checkbox-group/README.md)       | `gbt-checkbox-group`                     | Group of checkboxes (fieldset + legend), value is an array.            |
| [CopyField](copy-field/README.md)               | `gbt-copy-field`                         | Read-only monospace value with a copy button.                          |
| [DatePicker](date-picker/README.md)             | `gbt-date-picker`                        | Single date, calendar dropdown, integrated with forms.                 |
| [DateRangePicker](date-picker/date-range-picker/README.md)  | `gbt-date-range-picker`                  | Start and end dates, calendar dropdown.                                |
| [DescriptionList](description-list/README.md)   | `gbt-description-list`                   | Label/value pairs on a `dl`, `valueAlign`, opt-in stacking.            |
| [DimensionCard](dimension-card/README.md)       | `gbt-dimension-card`                     | Dimension table with an accented hover row.                            |
| [Disclosure](disclosure/README.md)              | `gbt-disclosure`                         | Single disclosure: toggle button and panel, `open` model.              |
| [EmptyState](empty-state/README.md)             | `gbt-empty-state`                        | Placeholder for an empty list/grid.                                    |
| [FileUpload](file-upload/README.md)             | `gbt-file-upload`                        | Drag-and-drop or click file selection, removable list.                 |
| [FunnelChart](funnel-chart/README.md)           | `gbt-funnel-chart`                       | Step-by-step conversion funnel.                                        |
| [JobGraph](job-graph/README.md)                 | `gbt-job-graph`                          | Pipeline jobs by stage, linked by their dependencies.                  |
| [ListCard](list-card/README.md)                 | `gbt-list-card`                          | Card for a list: header band, loading / failed / empty / ready states. |
| [ListRow](list-row/README.md)                   | `gbt-list-row`                           | List item: leading status, title, meta, trailing actions.              |
| [ListToolbar](list-toolbar/README.md)           | `gbt-list-toolbar`                       | Search + sort controls for a list.                                     |
| [Menu](menu/README.md)                          | `gbt-menu`                               | Generic dropdown menu.                                                 |
| [MenuItem](menu/menu-item/README.md)                 | `button[gbtMenuItem]` / `a[gbtMenuItem]` | Menu item: icon, danger variant, disabled, link form.                  |
| [NavTabs](nav-tabs/README.md)                   | `gbt-nav-tabs` / `a[gbtNavTab]`          | Router-agnostic nav links: icon, badge, orientation, fades.            |
| [PageHeader](page-header/README.md)             | `gbt-page-header`                        | Page title block: heading, badges, meta, actions.                      |
| [Pagination](pagination/README.md)              | `gbt-pagination`                         | Page navigation for a list/table.                                      |
| [Panel](panel/README.md)                        | `gbt-panel`                              | Flat side-panel section: heading, actions, content.                    |
| [Popover](popover/README.md)                    | `gbt-popover`                            | Floating panel opened by a click on its trigger.                       |
| [RadioGroup](radio-group/README.md)             | `gbt-radio-group`                        | Radio button group, integrated with forms.                             |
| [SecretReveal](secret-reveal/README.md)         | `gbt-secret-reveal`                      | Masked secret: show / hide and copy.                                   |
| [SegmentedControl](segmented-control/README.md) | `gbt-segmented-control`                  | Exclusive-choice button group (`tinted`, `fullWidth`, `wrap`).         |
| [Select](select/README.md)                      | `gbt-select`                             | Dropdown list, single or multiple.                                     |
| [SkeletonList](skeleton-list/README.md)         | `gbt-skeleton-list`                      | Placeholder rows for a loading list, with a polite status.             |
| [StatGrid](stat-grid/README.md)                 | `gbt-stat-grid`                          | Responsive grid of stat tiles (container query), loading state.        |
| [StatTile](stat-tile/README.md)                 | `gbt-stat-tile`                          | Figure with label, icon, hint, trend and optional link.                |
| [Stepper](stepper/README.md)                    | `gbt-stepper`                            | Informational progress through numbered steps.                         |
| [Table](table/README.md)                        | `gbt-table`                              | Data table.                                                            |
| [Tabs](tabs/README.md)                          | `gbt-tabs` / `gbt-tab`                   | Tab navigation.                                                        |
| [TagInput](tag-input/README.md)                 | `gbt-tag-input`                          | Free-typed values shown as removable tags.                             |
| [Tooltip](tooltip/README.md)                    | `gbt-tooltip`                            | Hover/focus info bubble for any content.                               |
| [Tree](tree/README.md)                          | `gbt-tree`                               | Expandable hierarchical list (WAI-ARIA tree view).                     |
| [UserChip](user-chip/README.md)                 | `gbt-user-chip`                          | Avatar + name on one line.                                             |
| [ChatBubble](chat-bubble/README.md) | `gbt-chat-bubble` | The bubble of a message, and what goes in one: a file, a voice message, a link. |
| [MessageRow](message-row/README.md) | `gbt-message-row` | A message in a conversation without bubbles: the avatar, the name and the time, the text. |
| [ChatLine](chat-line/README.md) | `gbt-chat-line` | A line of a talk with an assistant: what one asked, what it answered, a notice between the two. |
| [Quote](quote/README.md) | `gbt-quote, button[gbtQuote]` | What a message answers: a bar, who said it, what they said, in two lines at most. |
| [TypingBubble](typing-bubble/README.md) | `gbt-typing-bubble` | Someone is typing: three dots that wave, in a thought bubble. |
| [ThreadLine](thread-line/README.md) | `gbt-thread-line` | A line in the middle of a thread that is not a message: a call, and calling back. |
| [HoverActions](hover-actions/README.md) | `gbt-hover-actions` | The small buttons that come over a row or a card while the pointer is on it. |
| [TranscriptEntry](transcript/README.md) | `gbt-transcript-entry` | What was said in a session with a coding assistant: long texts one reads rather than a chat. |
| [VoiceOverlayRow](voice-overlay/README.md) | `gbt-voice-overlay-row` | Who is in a voice channel, over a game: each name on its own dark ground, legible on anything. |
| [FileTile](file-tile/README.md) | `gbt-file-tile` | A file: joined to a message, a card one opens, a chip before it leaves. |
| [GifTile](gif-tile/README.md) | `gbt-gif-tile` | An animated picture in a conversation, marked "GIF". |
| [CodeGrid](code-grid/README.md) | `gbt-code-grid` | What one copies by hand or compares aloud: numbered words, groups of digits. |
| [Idea](suggestion/README.md) | `button[gbtIdea]` | What an assistant offers: an idea to ask it, something to do of a message, a card with its proposal, an agreement it waits for. |
| [FloatingPill](floating-pill/README.md) | `button[gbtFloatingPill]` | A pill over a list that takes one where something is new, a button full of its colour in a bar, the way back. |
| [SectionHeader](section-header/README.md) | `gbt-section-header` | The title of a part of a page, its counts beside it, its button at the right; and the bar that takes its place while one chooses several things. |
| [MenuRow](menu-row/README.md) | `button[gbtMenuRow], a[gbtMenuRow]` | A row that opens a page: its icon, its name, its value and the chevron. |
| [SidebarRow](sidebar-row/README.md) | `button[gbtSidebarRow], a[gbtSidebarRow]` | A section in a side column: its icon, its name, its count; the open one on thick glass. |
| [CardRow](card-row/README.md) | `gbt-card-row` | One thing in a card of its own: a task, an appointment, a document. |
| [OptionTile](option-tile/README.md) | `gbt-option-tile` | One choice among several, shown as it will look: a tile, a disc, a frame, a pill, a line. |
| [ContentGate](content-gate/README.md) | `gbt-content-gate` | What stands before something: a warning to accept, a word of welcome. |
| [Strip](strip/README.md) | `gbt-strip` | A strip across a page or a sheet, with a hairline that parts it from what follows or comes before. |
| [StepRow](step-row/README.md) | `gbt-step-row` | One step of several: its number and what to do, or how far it is. |
| [LibraryRow](media-row/README.md) | `button[gbtLibraryRow]` | Music in a list: a shelf of the library, an album, a track, a track of the queue. |
| [MediaTile](media-tile/README.md) | `gbt-media-tile` | A photo or a video in a thread: its frame, its colour until it is there, its play sign. |
| [Cover](cover/README.md) | `gbt-cover` | The picture at the top of something: a banner, and the ground that parts from it what overlaps it. |
| [StageButton](stage-controls/README.md) | `button[gbtStageButton]` | What one presses on the dark ground of a call: a button, tabs, a pill among several, a switch. |
| [VideoBar](video-bar/README.md) | `gbt-video-bar` | The bar of a video: play, where it is, how long it lasts. |
| [SearchField](search-field/README.md) | `gbt-search-field` | A field in a capsule of glass: its icon, its text, a cross that empties it, and what is put at its end. |
| [SearchResult](search-result/README.md) | `button[gbtSearchResult]` | What a search finds: who, where, when, and the words it found; and the rows it offers while one types. |
| [Notice](notice/README.md) | `gbt-notice` | A line of notice within a page, a card or a column: an icon, a sentence, what one can do. |
| [DisclosureHeader](disclosure-header/README.md) | `gbt-disclosure-header` | The small titles of a side column: one that folds what follows, one that only names it. |
| [DragPreview](drag-preview/README.md) | `gbt-drag-preview` | What follows the pointer while one drags something: its name, or how many there are. |

### Organisms

| Component                                                                                          | Selector                   | Role                                                                     |
| -------------------------------------------------------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------ |
| [BarChart](bar-chart/README.md)                      | `gbt-bar-chart`            | Bar chart on the dataviz base.                                           |
| [ChartAxis](chart/chart-axis/README.md)                    | `g[gbtChartAxis]`          | Axis ticks — base building block.                                        |
| [ChartEmpty](chart/chart-empty/README.md)                  | `gbt-chart-empty`          | Empty state — base building block.                                       |
| [ChartFrame](chart/chart-frame/README.md)                  | `gbt-chart-frame`          | Low-level base, for a custom chart.                                      |
| [ChartLegend](chart/chart-legend/README.md)                | `gbt-chart-legend`         | Multi-series legend — base building block.                               |
| [ChartTable](chart/chart-table/README.md)                  | `gbt-chart-table`          | Non-visual table — base building block.                                  |
| [ChartTooltip](chart/chart-tooltip/README.md)              | `gbt-chart-tooltip`        | Tooltip — base building block.                                           |
| [ConfirmDangerModal](confirm-danger-modal/README.md) | `gbt-confirm-danger-modal` | Type-to-confirm destructive-action dialog.                               |
| [Drawer](drawer/README.md)                           | `gbt-drawer`               | Side panel from a screen edge, focus trapped.                            |
| [GbtToastService](toaster/README.md)                 | `GbtToastService`          | Signal store of toasts; `gbt-toaster` shows it when `toasts` is omitted. |
| [LineChart](line-chart/README.md)                    | `gbt-line-chart`           | Line(s) on the dataviz base.                                             |
| [Modal](modal/README.md)                             | `gbt-modal`                | Modal dialog box.                                                        |
| [PieChart](pie-chart/README.md)                      | `gbt-pie-chart`            | Pie or donut chart.                                                      |
| [SearchBar](search-bar/README.md)                    | `gbt-search-bar`           | Search with grouped results.                                             |
| [TimelineChart](timeline-chart/README.md)            | `gbt-timeline-chart`       | Timeline on the dataviz base.                                            |
| [Toaster](toaster/README.md)                         | `gbt-toaster`              | Stack of temporary notifications.                                        |
| [ReactionCluster](reactions/README.md) | `button[gbtReactions]` | The reactions hung on a message, the bar of the quick ones, and who reacted. |
| [Composer](composer/README.md) | `gbt-composer` | Where one writes a message: the field between its buttons, and what stands above it (what one answers, the files to send, a notice) or in its place. |
| [ConversationRow](conversation-row/README.md) | `button[gbtConversationRow], a[gbtConversationRow]` | A conversation in its list, and pinned above it as a tile. |
| [ChannelRow](channel-row/README.md) | `button[gbtChannelRow], a[gbtChannelRow]` | A channel in the column of its community, and who is in a voice channel. |
| [NavigationRail](navigation-rail/README.md) | `gbt-navigation-rail` | The rail at the left of a window: the brand, the pages, its small buttons at the foot. |
| [Dock](dock/README.md) | `gbt-dock` | A dock: tiles in a bar of liquid glass, with a mark under the open one. |
| [InsetList](inset-list/README.md) | `gbt-inset-list` | Rows gathered without lines, two pixels apart: the row under the pointer veiled, the chosen one on thick glass. |
| [PageBand](page-band/README.md) | `gbt-page-band` | The head of a page (an icon on a square of liquid glass, the title, the sentence), and the header of a window laid in the page. |
| [ProfileCard](profile-card/README.md) | `gbt-profile-card` | The card of a person: their banner, their picture, what they say of themselves, and a field to write to them. |
| [AssistantHeader](assistant/README.md) | `gbt-assistant-header` | The assistant's panel: its header, what it offers, where one writes to it, who it is before it is turned on, its installation. |
| [FloatingBubble](floating-assistant/README.md) | `button[gbtFloatingBubble]` | An assistant always at hand: the bubble one moves over the page, the disc where one drops it to hide it, the pointed panel of its talk. |
| [LitCard](plan/README.md) | `gbt-lit-card` | What one can take, and how far one has come: a lit card, a plan to choose, the steps of a path. |
| [InvitationCard](invitation-card/README.md) | `gbt-invitation-card` | An invitation to an event: what, when, where, who; the answers. |
| [MediaShelf](media-shelf/README.md) | `gbt-media-shelf` | Covers side by side, that scroll from one edge of the page to the other, and the head of an album. |
| [MiniPlayer](player/README.md) | `gbt-mini-player` | What plays: the bar at the bottom of a page, and the sheet in the colours of the cover, with its position and its switches. |
| [CallBar](call-stage/README.md) | `gbt-call-bar` | A call and what surrounds it: its state, its bar of buttons, the way in, what one shares, the zoom of a shared screen. |
| [ParticipantTile](participant-tile/README.md) | `gbt-participant-tile` | Someone in a call: their camera or their photo, their name, what is cut, a green edge when they speak. |
| [Soundboard](soundboard/README.md) | `gbt-soundboard` | Short sounds played for everyone in a room, three to a row; the line that offers more. |
| [StoryCard](story-viewer/README.md) | `gbt-story-card` | A story full of the page: a card, a line per story, a click on each side to go back or on; who has seen it, the answer, and the row of people who have one. |
| [ImageCropper](image-cropper/README.md) | `gbt-image-cropper` | A square to choose what one keeps of a picture: one drags it, zooms it with the wheel, and sees the circle it will be cut to. |
| [TimeGrid](calendar/README.md) | `button[gbtCalendarEvent]` | A calendar: the hours of a day or of a week, the days of a month, a list. |
| [PickerTabs](emoji-picker/README.md) | `gbt-picker-tabs` | The parts of a picker of emojis, stickers and pictures: its tabs, a rail of sections, cells that grow under the pointer, a foot that shows the one in hand. |
| [MailRow](mail/README.md) | `button[gbtMailRow]` | Mail: a row of a list, one folded in its conversation, the sheet its author drew, who it goes to. |
| [LongList](long-list/README.md) | `gbt-long-list` | A long list of rows of any height: only those in view are drawn, and a conversation stays at its end. |
| [Form](form/README.md) | `gbt-form` | A page of settings: its title large in the page, its sections as cards of glass, rows of a constant height, a sentence discreet below. |

### Layouts

| Component                                                                                       | Selector                  | Role                                                      |
| ----------------------------------------------------------------------------------------------- | ------------------------- | --------------------------------------------------------- |
| [AppShell](app-shell/README.md)                   | `gbt-app-shell`           | Page shell: side nav, header, content.                    |
| [AppShellNavGroup](app-shell/app-shell-nav-group/README.md) | `gbt-app-shell-nav-group` | Collapsible nav group, works in the collapsed rail.       |
| [GitField](git-field/README.md)                   | `gbt-git-field`           | The family's animated commit graph, behind the sign-in panel (`[auth-backdrop]`) or a dark band. |
| [PageLayout](page-layout/README.md)               | `gbt-page-layout`         | Page grid: main, aside and nav columns (container query). |

### Pages

Whole screens without their content, which the application gives.

| Component | Selector | Role |
| --- | --- | --- |
| [ReadingPage](pages/README.md) | `gbt-reading-page` | One column to read; the same entry point holds a page beside its column, an application's settings and a window of a single page. |
| [AuthLogin](auth-login/README.md) | `gbt-auth-login` | Signing in, with the second factor. |
| [AuthRegister](auth-register/README.md) | `gbt-auth-register` | Creating an account. |
| [AuthActivate](auth-activate/README.md) | `gbt-auth-activate` | Choosing a password from an invitation link. |
| [AuthResetPassword](auth-reset-password/README.md) | `gbt-auth-reset-password` | Choosing a new password from a reset link. |

### Directives and helper components to import

These are not standalone widgets: they decorate a projected element of a
component above. **They must be imported next to the component** (`imports:
[Card, CardHeader]`); without the import the element is still rendered
but plain, without the layout the directive provides.

| Class          | Selector             | Used with                                                            |
| -------------- | -------------------- | -------------------------------------------------------------------- |
| `CardHeader`   | `[card-header]`      | `gbt-card`: your own header above the box, actions on the right.     |
| `CardLink`     | `a[gbtCardLink]`     | `gbt-card`: link mode, the card's box is clickable (stretched link). |
| `MenuTrigger`  | `[gbtMenuTrigger]`   | `gbt-menu`: a custom trigger element instead of the default button.  |
| `StatTileLink` | `a[gbtStatTileLink]` | `gbt-stat-tile`: the router-agnostic link, its text is the label.    |

## Documentation reader

`@masmarino/gabarit/docs` is a reader for documentation written in Markdown and shipped with an app (navigation,
search, outline, neighbours), with `gbt-markdown-view` for Markdown anywhere else. It is a separate entry point
because it needs `@angular/router`, `marked` and `dompurify`; see [its README](docs/README.md).

## Primitives and pipes

Pure functions from `@masmarino/gabarit/format` (the charts' scales, ticks and paths come from
`@masmarino/gabarit/chart`), usable in any TypeScript
file (no component, no injection context, no browser API beyond `Intl`) and
tree-shakable. Every formatter takes the **locale first**, because Gabarit
has no i18n of its own; the pipes default it to Angular's `LOCALE_ID`.
A missing value (`null`/`undefined`) prints `''`; a value that is not a
finite number or a valid date prints `—`.

| Function                                                      | Role                                                                 |
| ------------------------------------------------------------- | -------------------------------------------------------------------- |
| `formatBytes(bytes, locale, { base, decimals })` | A file size: `1.5 KiB`, `1,5 Kio`, `1,5 ko` (base 1000).             |
| `formatRelativeTime(date, locale, now?, options?)`            | "5 minutes ago" through `Intl.RelativeTimeFormat`.                   |
| `formatDateTime(date, locale, options?)`                      | A date and time through `Intl.DateTimeFormat`.                       |
| `formatDuration(ms, locale, { days })`                        | `1 min 30 s`, `2 h 5 min`; `{ days: true }` adds `2 d 3 h`.          |
| `formatNumber`, `formatCompact`, `formatPercent`              | Locale-aware numbers (`1,234`, `1.2K`, `12.3%`).                     |
| `computeInitials(name)`                                       | Up to two capitals for an avatar: `Ada Lovelace` gives `AL`.         |
| `createListToolbarState(config)`                              | Search and sort signals for a `gbt-list-toolbar`.                    |
| `copyToClipboard`, `ClipboardFeedback`, `selectContents`      | The clipboard helpers behind `gbt-copy-button` and `gbt-copy-field`. |

Numbers and units in `formatBytes` are joined by a no-break space (`U+00A0`).
The examples below write it as a plain space.

| Call                                                | `en`                    | `fr`                   |
| --------------------------------------------------- | ----------------------- | ---------------------- |
| `formatBytes(1536, l)`                              | `1.5 KiB`               | `1,5 Kio`              |
| `formatBytes(1500, l, { base: 1000 })`              | `1.5 kB`                | `1,5 ko`               |
| `formatBytes(512, l)`, `formatBytes(NaN, l)`        | `512 B`, `—`            | `512 o`, `—`           |
| `formatRelativeTime(d, l, now)`, 5 minutes earlier  | `5 minutes ago`         | `il y a 5 minutes`     |
| the same, 26 hours earlier                          | `yesterday`             | `hier`                 |
| the same, 3 days earlier                            | `3 days ago`            | `il y a 3 jours`       |
| the same, 2 hours later                             | `in 2 hours`            | `dans 2 heures`        |
| the same, less than 10 s away                       | `now`                   | `maintenant`           |
| `formatRelativeTime(d, l, now, { style: 'short' })` | `5 min. ago`            | `il y a 5 min`         |
| `formatDateTime(d, l)`                              | `Sep 26, 2026, 2:05 PM` | `26 sept. 2026, 14:05` |
| `formatDateTime(d, l, { dateStyle: 'long' })`       | `September 26, 2026`    | `26 septembre 2026`    |
| `formatDuration(90_000_000, l, { days: true })`     | `1 d 1 h`               | `1 j 1 h`              |

Details worth knowing:

- **`formatBytes`** counts in 1024 by default (as a file manager does) and
  labels with the unambiguous binary units; `base: 1000` counts in thousands
  and labels with the SI units of the locale (`kB`, `ko`). Bytes are never
  fractional, the ranks above show at most `decimals` (default 1) digits and
  roll over (`1023.96 KiB` is `1 MiB`), a negative size keeps its sign. The
  binary label is the locale's SI label with an `i` (`Kio` in `fr`, `KiB` in
  `en`, `de`, `ja`), except where the locale writes its byte in another script
  (`ru`, `uk`, `ar`): those get the Latin `KiB`, `MiB`... so a label never mixes
  two scripts.
- **`formatRelativeTime`** picks the unit from the gap, rounding toward zero:
  under 10 s `now`, seconds under a minute, then minutes, hours, days (under
  7 days), weeks (under 30 days), months (30 days each, under a year), years.
  Past and future are handled. `now` defaults to the current time; pass it for
  a deterministic render. The dates are `Date`, ISO strings or epoch
  milliseconds. Options:
  - `style`: `'long'` (default, `5 minutes ago`), `'short'` (`5 min. ago`),
    `'narrow'`.
  - `numeric`: `'auto'` (default) says `yesterday` / `hier`; `'always'` says
    `1 day ago` / `il y a 1 jour`.
  - `maxUnit`: `'hour' | 'day' | 'week' | 'month'` caps the largest unit, so
    `'day'` gives `il y a 12 jours` instead of `il y a 2 semaines` (and
    `il y a 400 jours` instead of years). Without it weeks and months always
    appear.
  - `absoluteAfterDays: 30` switches to the numeric date (`26/08/2026`) from
    that gap on; `timeZone` sets the zone of that date.
- **`formatDateTime`** uses the runtime's time zone unless `options.timeZone`
  says otherwise. Options that select fields replace the default medium date
  and short time, other options (a time zone) apply on top of it.
- **`formatDuration`** counts in hours at most; with `days: true`
  a duration of a day or more prints days and hours (minutes are dropped, as
  with hours and seconds) using the locale's day letter (`d`, `j`).

### Pipes

Standalone, **pure** pipes that call the primitives. The locale is
`options.locale`, else Angular's `LOCALE_ID` (`en-US` unless the application
provides another, for instance `{ provide: LOCALE_ID, useValue: 'fr' }`); the
document's `lang` is deliberately not read, so server and browser render
alike.

| Pipe              | Example                                       | Output (`fr`)          |
| ----------------- | --------------------------------------------- | ---------------------- |
| `gbtRelativeTime` | `{{ event.at \| gbtRelativeTime }}`           | `il y a 5 minutes`     |
| `gbtBytes`        | `{{ file.size \| gbtBytes: { base: 1000 } }}` | `1,5 ko`               |
| `gbtDateTime`     | `{{ event.at \| gbtDateTime }}`               | `26 sept. 2026, 14:05` |

Relative time goes stale, and a pure pipe is not re-evaluated as time passes:
the text is right as of the last time the value or the options changed. That
is what most lists want (no timer per row). For a view that must stay live,
update one signal on a timer and pass it as `now`:

```html
{{ event.at | gbtRelativeTime: { now: clock() } }}
```

### List toolbar state

`createListToolbarState(config)` holds the three signals behind a
`gbt-list-toolbar` (`search`, `sortValue`, `direction`) and the filter and sort
that go with them, so a list page does not re-declare them. It needs no
injection context.

```ts
readonly toolbar = createListToolbarState({
  sortOptions: [
    { value: 'name', label: 'Name' },
    { value: 'created', label: 'Created' },
  ],
  defaultSort: 'name', // defaults to the first option
})

readonly rows = this.toolbar.filtered(() => this.repos(), {
  text: (repo) => [repo.name, repo.description], // searched, case-insensitive
  sortBy: { name: (repo) => repo.name, created: (repo) => repo.createdAt },
})
```

```html
<gbt-list-toolbar
  searchLabel="Search"
  [sortOptions]="toolbar.sortOptions"
  [searchValue]="toolbar.search()"
  (searchValueChange)="toolbar.search.set($event)"
  [sortValue]="toolbar.sortValue()"
  (sortValueChange)="toolbar.sortValue.set($event)"
  [sortDirection]="toolbar.direction()"
  (sortDirectionChange)="toolbar.direction.set($event)"
/>
```

| Member                             | Role                                                                              |
| ---------------------------------- | --------------------------------------------------------------------------------- |
| `search`, `sortValue`, `direction` | The writable signals.                                                             |
| `sortOptions`                      | The options given in the config, ready to bind.                                   |
| `dirty()`, `reset()`               | Whether anything differs from the start values, and back to them.                 |
| `apply(items, accessors)`          | Filters then sorts a list now; call it inside a `computed` to follow the signals. |
| `filtered(source, accessors)`      | A `computed` of `apply(source(), accessors)`; `source` is read lazily.            |

The accessors are `text` (a string or an array of strings, matched as a
case-insensitive substring of the trimmed search) and `sortBy` (one accessor
per sort field, returning a string, number, boolean or `Date`; missing or
non-finite values sort last in both directions). Strings compare with `Intl.Collator` (case-insensitive, numeric: `runner
2` before `runner 10`; pass `locale`). To take over, give `matches(item,
query)` and/or `compare(a, b, key)` instead. There is no debounce: the search
updates on every keystroke. With `sortBy`, `desc` sorts descending (equal items
keep their source order); with `compare`, `desc` reverses the ascending result.

## Styles

Gabarit carries the look of the Ferris family: white paper and near-black ink in the light theme, a
cool graphite in the dark one, IBM Plex throughout, one ground and its surfaces, and the apps' corners. Neutrals carry
the screens; the crab's rust is kept for the marks that are the brand's own (focus, the current page),
patina green says success. Every text token reaches 7:1 on the page and on a panel, in both themes,
and at every colour of the ground, bare or under its surfaces (`contrast.spec.ts`).

Import the tokens, and the fonts, in the application's `styles.scss`:

```scss
@use '@masmarino/gabarit/fonts' with ($path: '/fonts/ibm-plex/');
@use '@masmarino/gabarit/tokens';

// Optional: the ground on the body; body, h1–h3, code and selection in the family's type.
@include tokens.document-base;
```

The fonts entry declares IBM Plex Sans (400, 500, 600), Sans Condensed (600) and Mono (400, 500),
subset to Latin-1 (OFL licence beside the files). The application serves the files at `$path`, for
instance with an Angular asset:

```json
{ "glob": "*.woff2", "input": "node_modules/@masmarino/gabarit/fonts", "output": "fonts/ibm-plex" }
```

Without them the stacks fall back to the system's sans and monospace.

### The ground and its surfaces

One ground runs under the whole window (`--gbt-ground`), held still while the page scrolls. The panels are the
**content surface** laid on it (`gbt-card` by default, `gbt-list-card`, `gbt-stat-tile`, the modal and the drawer in
its thick, opaque density); what commands and floats is the **liquid surface** (the current page in the rail, the search
bar, menus, popovers, tooltips, the lists of a select, toasts, the command palette). Both are a share of the ink over the
ground, held by one fine line. Lists have no line between their rows; the line stays on the controls (a field's edge, the
focus ring) and on `gbt-table`.

The recipes are mixins of `_glass.scss`, for an application's own parts: `ground`, `glass($density)`,
`liquid-glass`, `floating-glass`, and `on-ground`, which gives the discreet text, the status texts and a field's edge
the shades that keep 7:1 and 3:1 there. The same as classes: `.gbt-ground`, `.gbt-glass` (`--thin`, `--thick`),
`.gbt-liquid-glass`. Where the system asks for more contrast, the line is stronger.

```scss
.side-note {
  border-radius: var(--gbt-radius-glass);
  @include tokens.glass(thin);
}
```

### Color tokens

Every component reads only the custom properties below, set on `:root` from the `light-tokens` and
`dark-tokens` mixins (`_themes.scss`). **These are what an application overrides to re-theme
itself**; the raw palette (`--slate-*`, `--graphite-*`, `--rust-*`…) is never referenced by a
component (enforced by `token-usage.spec.ts`).

| Category    | Token                                                                    | Role                                                              |
| ----------- | ------------------------------------------------------------------------ | ----------------------------------------------------------------- |
| Brand       | `--primary` / `--primary-hover`                                          | Action colour (buttons, selected states): the ink                 |
|             | `--accent` / `--accent-text`                                             | The rust, for marks; its text shade                               |
|             | `--focus-ring`                                                           | Every focus outline                                               |
| Backgrounds | `--bg-principal`                                                         | Surfaces: cards, panels, fields                                   |
|             | `--bg-panel`                                                             | The page's ground                                                 |
|             | `--bg-hover`                                                             | Hover state of an interactive element on a neutral background     |
|             | `--bg-track`                                                             | Track of a segmented control, visible on the page and on a panel  |
| Border      | `--border-color`                                                         | The edge of a field or a control (3:1)                            |
|             | `--gbt-hairline` / `--gbt-card-border`                                   | The few lines left: a table's, a chip's                           |
| Text        | `--text-primary` / `--text-secondary` / `--text-discret`                 | From most to least emphasized                                     |
|             | `--text-on-primary` / `--text-on-error` / `--text-on-color`              | Text set on a `--primary` fill, an error fill, or a solid colour  |
| Success     | `--color-success-base` / `-hover` / `-text` / `-bg` / `-bg-text`         | Fill, hover, text, light background, text on that background      |
| Warning     | `--color-warning-base` / `-hover` / `-text` / `-bg` / `-bg-text`         | Same                                                              |
| Error       | `--color-error-base` / `-fill` / `-hover` / `-text` / `-bg` / `-bg-text` | Same (`-fill`: a solid fill, the danger button)                   |
| Info        | `--color-info-bg` / `-bg-text` / `-vivid-base`                           | Light background, text on it, the mark                            |
| Dataviz     | `--chart-series-1-base` … `-6-base`                                      | The chart series, in order                                        |
|             | `--chart-grid`                                                           | Chart grid and axes                                               |

Other tokens live on `:root` without being colours: border radii (`--site-border-radius*`, 4 to
12px, the apps' scale: a control 6, what floats 8, a card or a sheet 12), shadows (`--site-shadow-*`), transitions (`--site-transition-*`) and
the type stacks (`--font-family`, `--font-display`, `--gbt-font-mono`).

### Rest, hover and press

Controls are flat: what tells their state is a share of the ink laid over them. The recipes are the mixins of
`_depth.scss`: `raised`, `ink`, their `-hover`, `surface-hover`, `surface-sunk`, `sunk` and `sink`. Elsewhere, what is
under the pointer takes `--bg-hover`, and what is held down the stronger `--bg-press`; the half-pixel `sink` is off when
the system asks for reduced motion (`depth.spec.ts` holds both). A sheet (`gbt-modal`, `gbt-drawer`) is one thick glass,
its header and its footer included.

In `<gbt-card form>` the card is the fields' frame: `gbt-input`, `gbt-textarea` and `gbt-tag-input` lose theirs, a
focused field keeps its ring. It is opt-in: a field with no edge of its own does not meet WCAG 1.4.11 by itself, so check
it with the row's label and line.

### Theming hooks

A few more tokens are not set on `:root`: each component falls back to the value in the last column,
so an app that leaves them alone gets the family's look. Set one to take that part in hand.

| Token                                           | Used by                                                                   | Fallback                             |
| ----------------------------------------------- | ------------------------------------------------------------------------- | ------------------------------------ |
| `--gbt-focus-ring`                              | Every focus outline                                                       | `var(--focus-ring)`                  |
| `--gbt-font-display`                            | Page, card, panel, modal and drawer titles, stat tile values, empty state | `var(--font-display)`                |
| `--gbt-radius-badge`                            | Badges, card and tab counts                                               | `999px` |
| `--gbt-radius-chip`                             | Mono badges, inline code in a list row, search bar keys                   | `var(--site-border-radius)` |
| `--gbt-radius-menu`                             | Select and autocomplete panels, menu items, search results                | `var(--gbt-radius-row)` |
| `--gbt-radius-tile`                             | Icon marker tiles, job graph nodes, avatar group overflow, TOTP QR code   | `var(--gbt-radius-row)` |
| `--gbt-radius-search`                           | The search bar field                                                      | `var(--gbt-radius-row)` |
| `--gbt-nav-active-bg` / `--gbt-nav-active-text` | The current page in the app shell navigation                              | `var(--gbt-glass-liquid)` / `--text-primary`     |
| `--gbt-nav-active-mark`                         | A 2px rule on the start edge of the current page link                     | none                                 |
| `--gbt-shell-bar`                               | The height of the app shell's bar and of the logo's corner                | `4rem`                               |
| `--gbt-shell-border`                            | The app shell's navigation and header edges                               | `transparent`                        |
| `--gbt-shell-header-bg`                         | The app shell's header                                                    | the ground (`var(--gbt-ground)`)    |
| `--gbt-shell-content-padding`                   | The app shell's bar and main content area                                 | `clamp(1rem, 0.25rem + 2vw, 2rem)`   |
| `--gbt-auth-panel-backdrop`                     | The page behind the auth panels (login, register…)                        | the ground (`var(--gbt-ground)`)    |
| `--gbt-auth-panel-radius`                       | The auth panel card                                                       | `var(--gbt-radius-glass)`           |

Overriding a token after the import:

```scss
@use '@masmarino/gabarit/tokens';

:root {
  --accent: #7c3aed;
}
```

**Dark mode activates via `prefers-color-scheme` or `[data-theme='dark']` on `<html>`, and
reapplies to the same tokens.** An override set on a bare `:root` applies to both themes; for a value
specific to dark mode, redeclare it under the same conditions as Gabarit, after its import:

```scss
@media (prefers-color-scheme: dark) {
  :root {
    --accent: #a78bfa;
  }
}
```

## Internationalization

Gabarit ships no translation mechanism. Every visible string is a
component input, supplied by the application.

## Accessibility

[`ACCESSIBILITY.md`](ACCESSIBILITY.md) documents what Gabarit
guarantees with respect to RGAA (30 out of 106 criteria, checked on every
push by CI — `axe-core` in the unit tests and a dedicated contrast test —
plus a manual audit checklist for 69 components), what remains the application's
responsibility (76 criteria), and the points to watch when integrating
each component. Read it before writing your application's accessibility
statement — without it, that statement will be incomplete.

## Known limitations

**Not every non-resting state is covered by a test.** Hover and focus
are: `contrast.spec.ts` checks every hover fill and its perceptibility,
and `token-usage.spec.ts` measures the text/fill pairing as it will
actually be painted, translucent overlays and compositing included,
`:active` too. `tools/web_states.mjs` holds, on the compiled CSS, that what
is clickable answers the pointer and keeps still under reduced motion. The
`:disabled` state is not measured: it is out of scope for RGAA, which exempts
inactive controls.

**Token-usage checking only reads the library's own CSS.** If your
application overrides a semantic token, verifying the resulting contrast
is your responsibility: Gabarit's tests only measure its own values. See
`ACCESSIBILITY.md`.

**Two global utility classes are not prefixed: `.sr-only` and
`.skip-link`.** They live in `_utilities.scss`, which `@use
'gabarit/tokens'` pours unencapsulated into the application's **global**
stylesheet — deliberately, so they stay usable outside the library's
components. An application that already defines one of these two common
names collides with it. Inside the library's own components
(`gbt-search-bar`, `gbt-button`), it's safe: each carries its own local
`.sr-only`, and the scoping attribute Angular adds under encapsulation
(specificity 0-2-0) beats the unscoped global rule (0-1-0). The other
utilities in the same file do carry the `gbt-` prefix.

## License

MIT.
