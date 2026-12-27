export { GABARIT_VERSION } from './lib/version'
export { Icon } from '@masmarino/gabarit/icon'
export { IconRegistry } from '@masmarino/gabarit/icon'
export { AppShell } from '@masmarino/gabarit/app-shell'
export { AppShellNavGroup } from '@masmarino/gabarit/app-shell'
export {
  Button,
  type ButtonHaspopup,
  type ButtonSize,
  type ButtonVariant,
} from '@masmarino/gabarit/button'
export {
  Badge,
  type BadgeAppearance,
  type BadgeSize,
  type BadgeVariant,
} from '@masmarino/gabarit/badge'
export { Avatar, type AvatarSize } from '@masmarino/gabarit/avatar'
export { Skeleton, type SkeletonVariant } from '@masmarino/gabarit/skeleton'
export { AvatarGroup, type AvatarGroupItem } from '@masmarino/gabarit/avatar-group'
export {
  Alert,
  type AlertAppearance,
  type AlertIconAlign,
  type AlertLive,
  type AlertSize,
  type AlertVariant,
} from '@masmarino/gabarit/alert'
export { Tag } from '@masmarino/gabarit/tag'
export {
  EmptyState,
  type EmptyStateHeadingLevel,
  type EmptyStateIllustration,
  type EmptyStateSize,
  type EmptyStateTone,
} from '@masmarino/gabarit/empty-state'
export { ListToolbar, type ListToolbarSortOption } from '@masmarino/gabarit/list-toolbar'
export { Card, CardHeader, type CardTone } from '@masmarino/gabarit/card'
export { CardLink } from '@masmarino/gabarit/card'
export { GbtInput } from '@masmarino/gabarit/input'
export type { InputCombobox } from '@masmarino/gabarit/input'
export { Checkbox } from '@masmarino/gabarit/checkbox'
export { Select, type SelectOption } from '@masmarino/gabarit/select'
export { Modal } from '@masmarino/gabarit/modal'
export { Drawer, type DrawerEdge } from '@masmarino/gabarit/drawer'
export { Table, type TableColumn } from '@masmarino/gabarit/table'
export {
  SearchBar,
  type SearchBarCollapsible,
  type SearchResultCategory,
} from '@masmarino/gabarit/search-bar'
export {
  CommandPalette,
  CommandPaletteTrigger,
  matchCommand,
  shortcutLabel,
  type CommandGroup,
  type CommandItem,
} from '@masmarino/gabarit/command-palette'
export { Tabs } from '@masmarino/gabarit/tabs'
export { Tab } from '@masmarino/gabarit/tabs'
export { arcPath, areaPath, linePath, type Arc, type Point } from '@masmarino/gabarit/chart'
export {
  bandScale,
  linearScale,
  timeScale,
  type BandScale,
  type Scale,
} from '@masmarino/gabarit/chart'
export { computeInitials } from '@masmarino/gabarit/format'
export {
  createListToolbarState,
  type ListToolbarAccessors,
  type ListToolbarDirection,
  type ListToolbarSortValue,
  type ListToolbarState,
  type ListToolbarStateConfig,
} from '@masmarino/gabarit/list-toolbar'
export { formatBytes, type FormatBytesOptions } from '@masmarino/gabarit/format'
export {
  formatCompact,
  formatDuration,
  formatNumber,
  formatPercent,
  type FormatDurationOptions,
} from '@masmarino/gabarit/format'
export {
  formatDateTime,
  formatRelativeTime,
  type DateInput,
  type FormatRelativeTimeOptions,
} from '@masmarino/gabarit/format'
export { nearestIndex } from '@masmarino/gabarit/chart'
export { niceTicks, timeTicks, type TimeTicks, type TimeUnit } from '@masmarino/gabarit/chart'
export {
  GbtBytesPipe,
  GbtDateTimePipe,
  GbtRelativeTimePipe,
  type GbtBytesPipeOptions,
  type GbtDateTimePipeOptions,
  type GbtPipeLocale,
  type GbtRelativeTimePipeOptions,
} from '@masmarino/gabarit/format'
export { ChartFrame } from '@masmarino/gabarit/chart'
export { ChartAxis } from '@masmarino/gabarit/chart'
export { ChartTooltip, type TooltipPoint, type TooltipRow } from '@masmarino/gabarit/chart'
export { ChartLegend, type LegendEntry } from '@masmarino/gabarit/chart'
export { ChartEmpty } from '@masmarino/gabarit/chart'
export { ChartTable } from '@masmarino/gabarit/chart'
export {
  CHART_CONTEXT,
  type AxisSpec,
  type ChartBox,
  type ChartMargin,
  type ChartReader,
  type LinearAxisSpec,
  type PointValue,
} from '@masmarino/gabarit/chart'
export { LineChart } from '@masmarino/gabarit/line-chart'
export { LineSeries } from '@masmarino/gabarit/line-chart'
export { BarChart } from '@masmarino/gabarit/bar-chart'
export { BarSeries } from '@masmarino/gabarit/bar-chart'
export { TimelineChart } from '@masmarino/gabarit/timeline-chart'
export { TimelineSeries } from '@masmarino/gabarit/timeline-chart'
export { PieChart, type PieSlice } from '@masmarino/gabarit/pie-chart'
export {
  niceXDomain,
  niceYDomain,
  type ChartInterval,
  type ChartPoint,
  type ChartSeries,
} from '@masmarino/gabarit/chart'
export { Sparkline } from '@masmarino/gabarit/sparkline'
export { GaugeBar } from '@masmarino/gabarit/gauge-bar'
export { DimensionCard, type DimensionRow } from '@masmarino/gabarit/dimension-card'
export { FunnelChart, type FunnelStep } from '@masmarino/gabarit/funnel-chart'
export { Menu, MenuTrigger } from '@masmarino/gabarit/menu'
export { MenuItem, type MenuItemVariant } from '@masmarino/gabarit/menu'
export { Popover, type PopoverAlign } from '@masmarino/gabarit/popover'
export {
  DescriptionList,
  type DescriptionListEntry,
  type DescriptionListLayout,
  type DescriptionListResponsive,
  type DescriptionListValueAlign,
} from '@masmarino/gabarit/description-list'
export {
  SegmentedControl,
  type SegmentedControlOption,
  type SegmentedControlSize,
} from '@masmarino/gabarit/segmented-control'
export { DatePicker } from '@masmarino/gabarit/date-picker'
export { DateRangePicker, type DateRangeValue } from '@masmarino/gabarit/date-picker'
export { type CalendarDay, type WeekStartsOn } from '@masmarino/gabarit/date-picker'
export { Accordion, type AccordionMode } from '@masmarino/gabarit/accordion'
export { AccordionItem } from '@masmarino/gabarit/accordion'
export { Pagination } from '@masmarino/gabarit/pagination'
export { Breadcrumb } from '@masmarino/gabarit/breadcrumb'
export {
  ConfirmDangerModal,
  type ConfirmDangerModalTone,
} from '@masmarino/gabarit/confirm-danger-modal'
export {
  Toaster,
  type ToastItem,
  type ToastVariant,
  type ToasterPosition,
} from '@masmarino/gabarit/toaster'
export {
  GbtToastService,
  type GbtToastKind,
  type GbtToastOptions,
} from '@masmarino/gabarit/toaster'
export { Tooltip, type TooltipPosition } from '@masmarino/gabarit/tooltip'
export { RadioGroup, type RadioOption } from '@masmarino/gabarit/radio-group'
export {
  CheckboxGroup,
  type CheckboxGroupOption,
  type CheckboxGroupSection,
} from '@masmarino/gabarit/checkbox-group'
export { Switch } from '@masmarino/gabarit/switch'
export { Textarea } from '@masmarino/gabarit/textarea'
export { Autocomplete, type AutocompleteSearchFn } from '@masmarino/gabarit/autocomplete'
export { Divider, type DividerOrientation } from '@masmarino/gabarit/divider'
export { Spinner, type SpinnerSize } from '@masmarino/gabarit/spinner'
export { Slider } from '@masmarino/gabarit/slider'
export {
  Stepper,
  type StepperOrientation,
  type StepperStatus,
  type StepperStep,
} from '@masmarino/gabarit/stepper'
export { JobGraph } from '@masmarino/gabarit/job-graph'
export type { JobGraphJob, JobGraphStage, JobGraphStatus } from '@masmarino/gabarit/job-graph'
export { FileUpload } from '@masmarino/gabarit/file-upload'
export { NotificationDot, type NotificationDotVariant } from '@masmarino/gabarit/notification-dot'
export { TagInput } from '@masmarino/gabarit/tag-input'
export { Tree } from '@masmarino/gabarit/tree'
export { type FlatTreeNode, type TreeNode } from '@masmarino/gabarit/tree'
export { UserChip, type UserChipSize } from '@masmarino/gabarit/user-chip'
export { Panel, type PanelHeadingLevel } from '@masmarino/gabarit/panel'
export { PageHeader, type PageHeaderLevel } from '@masmarino/gabarit/page-header'
export {
  PageLayout,
  type PageLayoutWidth,
  type PageLayoutAsideWidth,
  type PageLayoutAsidePosition,
} from '@masmarino/gabarit/page-layout'
export { ListRow, type ListRowTone } from '@masmarino/gabarit/list-row'
export { ListCard, type ListCardState } from '@masmarino/gabarit/list-card'
export { CopyButton, type CopyButtonFeedback, type CopyValue } from '@masmarino/gabarit/copy-button'
export {
  ClipboardFeedback,
  copyToClipboard,
  selectContents,
  type CopyOutcome,
  type CopyStatus,
} from '@masmarino/gabarit/copy-button'
export { CopyField, COPY_FIELD_WRAP_AT } from '@masmarino/gabarit/copy-field'
export { SecretReveal } from '@masmarino/gabarit/secret-reveal'
export { SaveStatus, type SaveStatusState } from '@masmarino/gabarit/save-status'
export {
  IconMarker,
  type IconMarkerAppearance,
  type IconMarkerShape,
  type IconMarkerSize,
  type IconMarkerTone,
} from '@masmarino/gabarit/icon-marker'
export { StatGrid, type StatGridColumns } from '@masmarino/gabarit/stat-grid'
export { StatTile, type StatTileTrend, type StatTileTrendTone } from '@masmarino/gabarit/stat-tile'
export { StatTileLink } from '@masmarino/gabarit/stat-tile'
export { SkeletonList, type SkeletonListLeading } from '@masmarino/gabarit/skeleton-list'
export {
  Disclosure,
  type DisclosureAppearance,
  type DisclosureHeadingLevel,
} from '@masmarino/gabarit/disclosure'
export { JobStatus, type JobStatusValue } from '@masmarino/gabarit/job-status'
export { NavTabs, type NavTabsOrientation } from '@masmarino/gabarit/nav-tabs'
export { NavTab } from '@masmarino/gabarit/nav-tabs'
export {
  AUTH_PORT,
  type AuthConfig,
  type AuthPort,
  type LoginResponse,
  type MfaProof,
  type MfaSetupResult,
  type PasskeyChallenge,
  type TotpEnrollment,
} from '@masmarino/gabarit/auth'
export {
  MFA_PORT,
  type BackupCodesResult,
  type MfaPort,
  type MfaStatus,
  type Passkey,
} from '@masmarino/gabarit/auth'
export {
  base64UrlToBuffer,
  bufferToBase64Url,
  classifyPasskeyError,
  createPasskeyCredential,
  getPasskeyAssertion,
  passkeysSupported,
  type PasskeyFailure,
} from '@masmarino/gabarit/auth'
export {
  AUTH_LABELS,
  DEFAULT_ACTIVATE_LABELS,
  DEFAULT_BACKUP_CODES_LABELS,
  DEFAULT_LOGIN_LABELS,
  DEFAULT_MFA_ENROLLMENT_LABELS,
  DEFAULT_MFA_SETTINGS_LABELS,
  DEFAULT_PASSKEY_SETTINGS_LABELS,
  DEFAULT_REGISTER_LABELS,
  DEFAULT_RESET_PASSWORD_LABELS,
  DEFAULT_TOTP_QR_LABELS,
  provideAuthLabels,
  type ActivateLabels,
  type AuthLabels,
  type BackupCodesLabels,
  type EnrolledFactor,
  type LoginLabels,
  type MfaEnrollmentLabels,
  type MfaSettingsLabels,
  type PasskeySettingsLabels,
  type RegisterLabels,
  type ResetPasswordLabels,
  type TotpQrLabels,
} from '@masmarino/gabarit/auth'
export {
  AUTH_PORT_ERROR_BODIES,
  isAuthPortError,
  portErrorMessage,
  type AuthPortError,
} from '@masmarino/gabarit/auth'
export {
  classifyMfaFailure,
  classifyPasswordFailure,
  isTooManyPasskeys,
  type MfaFailure,
  type PasswordGatedFailure,
} from '@masmarino/gabarit/auth'
export {
  classifyActivateFailure,
  classifyRegisterFailure,
  type ActivateFailure,
  type RegisterFailure,
} from '@masmarino/gabarit/auth'
export {
  MIN_PASSWORD_LENGTH,
  USERNAME_PATTERN,
  accountName,
  emailProblem,
  passwordProblem,
  usernameProblem,
  type EmailProblem,
  type PasswordProblem,
  type UsernameProblem,
} from '@masmarino/gabarit/auth'
export { ACTIVATION_TOKEN_SHAPE, activationToken } from '@masmarino/gabarit/auth'
export {
  PASSKEY_NAME_MAX,
  passkeyNameProblem,
  type PasskeyNameProblem,
} from '@masmarino/gabarit/auth'
export { MfaSettingsState, type MfaFormOwner } from '@masmarino/gabarit/auth'
export { AuthPanel } from '@masmarino/gabarit/auth'
export { AuthFooter, AuthFooterLink } from '@masmarino/gabarit/auth'
export {
  TOTP_QR_RENDERER,
  TotpQr,
  type TotpQrRenderOptions,
  type TotpQrRenderer,
} from '@masmarino/gabarit/mfa-enrollment'
export { BackupCodes } from '@masmarino/gabarit/mfa-enrollment'
export { MfaEnrollment } from '@masmarino/gabarit/mfa-enrollment'
export { AuthLogin } from '@masmarino/gabarit/auth-login'
export { AuthRegister } from '@masmarino/gabarit/auth-register'
export { AuthActivate } from '@masmarino/gabarit/auth-activate'
export { AuthResetPassword } from '@masmarino/gabarit/auth-reset-password'
export { MfaSettings } from '@masmarino/gabarit/mfa-settings'
export { PasskeySettings } from '@masmarino/gabarit/passkey-settings'
export { GitField } from '@masmarino/gabarit/git-field'
export {
  GROUND_AMBIANCES,
  groundAccent,
  type GroundAccent,
  type GroundAccentProperties,
  type GroundAmbiance,
  type GroundAmbianceName,
  type GroundKind,
} from '@masmarino/gabarit/ground'
export { CheckCircle } from '@masmarino/gabarit/check-circle'
export { ColorBar } from '@masmarino/gabarit/color-bar'
export { ColorSwatch } from '@masmarino/gabarit/color-swatch'
export { DateTile } from '@masmarino/gabarit/date-tile'
export { DayDisc } from '@masmarino/gabarit/day-disc'
export { Disc } from '@masmarino/gabarit/disc'
export { Dot } from '@masmarino/gabarit/dot'
export { DropLine } from '@masmarino/gabarit/drop-line'
export { Equalizer } from '@masmarino/gabarit/equalizer'
export { IconTile } from '@masmarino/gabarit/icon-tile'
export { KeyCap } from '@masmarino/gabarit/key-cap'
export { LogoTile } from '@masmarino/gabarit/logo-tile'
export { MentionCount } from '@masmarino/gabarit/mention-count'
export { OverlayPill } from '@masmarino/gabarit/overlay-pill'
export { PageTitle } from '@masmarino/gabarit/page-title'
export { Ring } from '@masmarino/gabarit/ring'
export { TextLink } from '@masmarino/gabarit/text-link'
export { TypingDots } from '@masmarino/gabarit/typing-dots'
export { GroupLabel } from '@masmarino/gabarit/group-label'
export { GlassButton } from '@masmarino/gabarit/glass-button'
export { MediaButton } from '@masmarino/gabarit/media-button'
export { ProgressBar } from '@masmarino/gabarit/progress-bar'
export { ProgressRing } from '@masmarino/gabarit/progress-ring'
export { SpeakingRing, PulseRings } from '@masmarino/gabarit/pulse'
export { QrCode } from '@masmarino/gabarit/qr-code'
export { NumberStepper } from '@masmarino/gabarit/number-stepper'
export { VolumeSlider } from '@masmarino/gabarit/volume-slider'
export { Waveform, reduceLevels } from '@masmarino/gabarit/waveform'
export { Artwork } from '@masmarino/gabarit/artwork'
export { PresenceDot, type Presence } from '@masmarino/gabarit/presence-dot'
export {
  ChatBubble,
  BubbleItem,
  VoiceNote,
  LinkPreview,
  type BubbleSide,
} from '@masmarino/gabarit/chat-bubble'
export { MessageRow } from '@masmarino/gabarit/message-row'
export { ChatLine } from '@masmarino/gabarit/chat-line'
export { Quote } from '@masmarino/gabarit/quote'
export {
  ReactionCluster,
  ReactionBar,
  ReactionRow,
  type Reaction,
} from '@masmarino/gabarit/reactions'
export { TypingBubble } from '@masmarino/gabarit/typing-bubble'
export { ThreadLine } from '@masmarino/gabarit/thread-line'
export { HoverActions } from '@masmarino/gabarit/hover-actions'
export { TranscriptEntry } from '@masmarino/gabarit/transcript'
export { VoiceOverlayRow } from '@masmarino/gabarit/voice-overlay'
export { FileTile, FileCard, FileChip } from '@masmarino/gabarit/file-tile'
export { GifTile } from '@masmarino/gabarit/gif-tile'
export { CodeGrid } from '@masmarino/gabarit/code-grid'
export {
  Idea,
  Suggestion,
  SuggestionCard,
  SuggestionItem,
  ApprovalCard,
} from '@masmarino/gabarit/suggestion'
export {
  Composer,
  ComposerContext,
  Attachment,
  ComposerHint,
  ComposerClosed,
  ComposerGate,
} from '@masmarino/gabarit/composer'
export { ConversationRow, ConversationTile } from '@masmarino/gabarit/conversation-row'
export { ChannelRow, VoicePresenceRow } from '@masmarino/gabarit/channel-row'
export {
  NavigationRail,
  RailItem,
  RailButton,
  RailSearch,
} from '@masmarino/gabarit/navigation-rail'
export { Dock, DockTile, DockButton, DockSeparator } from '@masmarino/gabarit/dock'
export { FloatingPill, BarPill, BackButton } from '@masmarino/gabarit/floating-pill'
export { SectionHeader, SelectionBar } from '@masmarino/gabarit/section-header'
export { MenuRow } from '@masmarino/gabarit/menu-row'
export { SidebarRow } from '@masmarino/gabarit/sidebar-row'
export { CardRow } from '@masmarino/gabarit/card-row'
export { OptionTile } from '@masmarino/gabarit/option-tile'
export { InsetList, InsetRow } from '@masmarino/gabarit/inset-list'
export { PageBand, WindowHeader } from '@masmarino/gabarit/page-band'
export { ContentGate, WelcomeCard } from '@masmarino/gabarit/content-gate'
export { ProfileCard, ProfileSection, ProfileReply } from '@masmarino/gabarit/profile-card'
export { Strip } from '@masmarino/gabarit/strip'
export {
  AssistantHeader,
  AssistantComposer,
  AssistantOffer,
  AssistantWelcome,
  InstallCard,
} from '@masmarino/gabarit/assistant'
export { FloatingBubble, DropDisc, PointedPanel } from '@masmarino/gabarit/floating-assistant'
export { LitCard, PlanCard, PathStep } from '@masmarino/gabarit/plan'
export { InvitationCard } from '@masmarino/gabarit/invitation-card'
export { StepRow } from '@masmarino/gabarit/step-row'
export { LibraryRow, MediaRow, TrackRow, QueueRow } from '@masmarino/gabarit/media-row'
export { MediaTile } from '@masmarino/gabarit/media-tile'
export { MediaShelf, MediaCard, MediaHeader } from '@masmarino/gabarit/media-shelf'
export { Cover, Plinth } from '@masmarino/gabarit/cover'
export {
  MiniPlayer,
  NowPlaying,
  PlayingTitle,
  Scrubber,
  PlayerToggle,
  PlayerNote,
} from '@masmarino/gabarit/player'
export { StageButton, StageTabs, StagePill, StageSwitch } from '@masmarino/gabarit/stage-controls'
export {
  CallBar,
  CallControl,
  CallStatus,
  CallLobby,
  SharePanel,
  SourceTile,
  ZoomControls,
} from '@masmarino/gabarit/call-stage'
export { ParticipantTile } from '@masmarino/gabarit/participant-tile'
export { VideoBar } from '@masmarino/gabarit/video-bar'
export { Soundboard, SoundTile, SoundSection, Offer } from '@masmarino/gabarit/soundboard'
export {
  StoryCard,
  StoryHead,
  StoryViews,
  StoryReply,
  StoryPerson,
} from '@masmarino/gabarit/story-viewer'
export { ImageCropper } from '@masmarino/gabarit/image-cropper'
export {
  TimeGrid,
  MonthGrid,
  CalendarEvent,
  AgendaRow,
  type GridEvent,
  type TimedEvent,
  type TimeGridDay,
  type MonthGridDay,
} from '@masmarino/gabarit/calendar'
export {
  PickerTabs,
  PickerRailItem,
  PickerSection,
  PickerCell,
  PickerEmpty,
  PickerFoot,
} from '@masmarino/gabarit/emoji-picker'
export { SearchField } from '@masmarino/gabarit/search-field'
export { SearchResult, SuggestionRow } from '@masmarino/gabarit/search-result'
export { Notice } from '@masmarino/gabarit/notice'
export { DisclosureHeader, SidebarLabel } from '@masmarino/gabarit/disclosure-header'
export {
  MailRow,
  FoldedMail,
  MailPaper,
  PicturePlace,
  AddressToken,
  HeaderLine,
} from '@masmarino/gabarit/mail'
export { DragPreview } from '@masmarino/gabarit/drag-preview'
export { LongList } from '@masmarino/gabarit/long-list'
export { Form, FormSection, FormRow, FormRowButton, LabeledContent } from '@masmarino/gabarit/form'
export { ReadingPage, SidedPage, SettingsPage, WindowPage } from '@masmarino/gabarit/pages'
