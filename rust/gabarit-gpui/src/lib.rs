pub mod atoms;
pub mod foundations;
pub mod layouts;
pub mod molecules;
pub mod organisms;
pub mod pages;

pub use atoms::{
    artwork, avatar, badge, blank, button, check_circle, checkbox, color_bar, color_swatch, dark,
    date_tile, day_disc, disc, divider, dot, drop_line, equalizer, glass_button, group_label,
    icon_button, icon_tile, key_cap, logo_tile, media_button, mention_count, overlay_pill,
    page_title, panel, press, progress, pulse, qr_code, ring, skeleton, slider, stepper, switch,
    text_field, text_link, tip, tooltip, typing_dots, volume, waveform,
};
pub use foundations::{
    assets, corners, glass, ground, hover, keyboard, motion, presentation, relief, stage, theme,
    title_bar, tokens, tone, zoom,
};
#[cfg(target_os = "macos")]
pub use layouts::glass_bubble;
pub use layouts::overlay;
pub use layouts::scroll;
pub use layouts::shell;
pub use layouts::window;
pub use molecules::{
    address_token, back_button, banner, bar_pill, bar_title, card_row, chat_bubble, chat_line,
    chip, code_grid, cover, disclosure_header, drag_preview, empty_state, file_tile, floating_pill,
    form_rows, gate, gif_tile, glass_tabs, hover_actions, hover_card, mail_paper, media_row,
    media_tile, menu, menu_row, message_row, nav_tabs, notice, option_tile, picker, quote,
    rail_item, row_action, search_field, search_result, section_header, sidebar_row, source_tile,
    stage_controls, step_row, strip, suggestion, surfaces, tag_preview, thread_line,
    thumbnail_strip, transcript, typing_bubble, video_bar, voice_overlay,
};
pub use organisms::{
    assistant, calendar, call_stage, call_window, channel_row, chart, command_palette, composer,
    conversation_row, dock, emoji_picker, floating_assistant, form, image_cropper, inset_list,
    invitation_card, long_list, mail_row, media_shelf, navigation_rail, page_band,
    participant_tile, photo_stack, plan, player, popover, profile_card, reactions, sheet,
    soundboard, story_viewer, toast, weather, window_header,
};
pub use pages::{reading_page, settings_page, sided_page, window_page};

pub use address_token::GAddressToken;
pub use artwork::GArtwork;
pub use assets::{GAssets, icon};
pub use assistant::{
    GAssistantComposer, GAssistantHeader, GAssistantOffer, GAssistantWelcome, GInstallCard,
};
pub use avatar::{GAvatar, GPresence};
pub use back_button::GBackButton;
pub use badge::{GBadge, GTone, GUnreadBadge};
pub use banner::GBanner;
pub use bar_pill::GBarPill;
pub use bar_title::GBarTitle;
pub use blank::GBlank;
pub use button::{GButton, GButtonVariant, GCloseButton};
pub use calendar::{
    GAgendaRow, GBandButton, GCalendarEvent, GMonthDay, GMonthGrid, GTimeDay, GTimeGrid,
    GViewSwitch, GWeekdays,
};
pub use call_stage::{
    GCallBar, GCallControl, GCallLobby, GCallStatus, GOwnShare, GSharePanel, GZoomControls,
    GZoomWords,
};
pub use call_window::{GCallPictures, GDeviceList};
pub use card_row::GCardRow;
pub use channel_row::{GChannelRow, GPersonRow, GVoicePresenceRow};
pub use chart::{
    GChart, GChartColor, GChartSeries, GColumns, GFigure, GGauge, GLegendRow, GMetricTile, GRings,
    GSegmentedBar, GUsageRow,
};
pub use chat_bubble::{
    GBubbleInk, GBubbleItem, GBubbleSide, GChatBubble, GLinkPreview, GVoiceNote, chat_bubble,
    received_ground,
};
pub use chat_line::GChatLine;
pub use check_circle::GCheckCircle;
pub use checkbox::GCheckbox;
pub use chip::{GChip, GChipStyle};
pub use code_grid::GCodeGrid;
pub use color_bar::GColorBar;
pub use color_swatch::GColorSwatch;
pub use command_palette::{GCommand, GCommandPalette};
pub use composer::{
    GAttachment, GCompletion, GCompletionList, GComposer, GComposerClosed, GComposerContext,
    GComposerField, GComposerGate, GComposerHint,
};
pub use conversation_row::{GConversationRow, GConversationTile};
pub use corners::GCorners;
pub use cover::GCover;
pub use date_tile::GDateTile;
pub use day_disc::GDayDisc;
pub use disc::GDisc;
pub use disclosure_header::{GDisclosureHeader, GSidebarLabel};
pub use divider::GDivider;
pub use dock::GDropHint;
pub use dot::GDot;
pub use drag_preview::GDragPreview;
pub use drop_line::GDropLine;
pub use emoji_picker::{
    GPickerCell, GPickerChoices, GPickerEmpty, GPickerFoot, GPickerMore, GPickerRailItem,
    GPickerSection, GPickerTabs,
};
pub use empty_state::GEmptyState;
pub use equalizer::GEqualizer;
pub use file_tile::GFileTile;
pub use floating_assistant::{GDropDisc, GPointedPanel, floating_bubble};
pub use floating_pill::GFloatingPill;
pub use form::{GForm, GFormButtons, GFormSection};
pub use form_rows::{GFormRowButton, GLabeledContent};
pub use gate::{GContentGate, GWelcomeCard};
pub use gif_tile::GGifTile;
pub use glass::{GGlassDensity, GMaterial};
pub use glass_button::GGlassButton;
pub use glass_tabs::GGlassTabs;
pub use ground::{GBackdrop, GGround, GGroundPaint};
pub use group_label::GGroupLabel;
pub use hover::{GHover, GHoverBox, GPurpose};
pub use hover_card::GHoverCard;
pub use icon_button::GIconButton;
pub use icon_tile::GIconTile;
pub use image_cropper::GImageCropper;
pub use inset_list::GInsetList;
pub use invitation_card::GInvitationCard;
pub use key_cap::GKeyCap;
pub use keyboard::GReachable;
pub use logo_tile::GLogoTile;
pub use long_list::GLongList;
pub use mail_paper::{GBlockEdges, GPicturePlace};
pub use mail_row::GMailSummary;
pub use media_button::GMediaButton;
pub use media_row::{GLibraryRow, GMediaRow, GQueueRow, GTrackRow};
pub use media_shelf::{GMediaCard, GMediaHeader, GMediaShelf};
pub use media_tile::GMediaTile;
pub use mention_count::GMentionCount;
pub use menu::{
    GContextMenu, GMenu, GMenuBuilder, GMenuButton, GMenuClose, GMenuItem, GMenuPlacement,
    GSpotlight, shortcut_label,
};
pub use menu_row::GMenuRow;
pub use message_row::GMessageRow;
pub use motion::{GLeaving, GMotion, GMotionExt};
pub use navigation_rail::{GNavigationRail, GRailButton, GRailSearch};
pub use notice::GNotice;
pub use option_tile::{GOptionDisc, GOptionPill, GOptionRow, GOptionTile};
pub use overlay::page_overlay;
pub use overlay_pill::GOverlayPill;
pub use page_title::GPageTitle;
pub use panel::GPanel;
pub use participant_tile::GParticipantTile;
pub use photo_stack::{GPhotoStack, GPhotoStackLabels};
pub use picker::GPicker;
pub use plan::{GLitCard, GPathState, GPathStep, GPlanCard};
pub use player::{GMiniPlayer, GNowPlaying, GPlayerNote, GPlayerToggle, GPlayingTitle, GScrubber};
pub use popover::{GPopover, GPopoverRow};
pub use presentation::{
    GLineSpacing, GLineStyle, GLink, GMark, GMarkKind, GPresentation, GSegment, GStyleSpan,
};
pub use profile_card::{GProfileCard, GProfileGround, GProfileInk, GProfileMark, GProfileReply};
pub use progress::{GProgressBar, GProgressRing};
pub use pulse::{GPulseRings, GSpeakingRing};
pub use qr_code::GQrCode;
pub use quote::GQuote;
pub use reactions::{GEmojiCell, GEmojiSection, GReaction, GReactionCluster, GReactionRow};
pub use relief::GPointer;
pub use ring::GRing;
pub use row_action::{GRowAction, GSettingRow};
pub use search_field::GSearchField;
pub use search_result::{GSearchResult, GSuggestionRow};
pub use section_header::{GSectionHeader, GSelectionBar};
pub use sheet::{GSheet, GSheetTitle};
pub use soundboard::{GOffer, GSoundTile, GSoundboard};
pub use source_tile::GSourceTile;
pub use stage_controls::{GStageButton, GStagePill, GStageSwitch, GStageTabs, GStageTone};
pub use step_row::{GStepRow, GStepState};
pub use story_viewer::{GStoryCard, GStoryPerson, GStoryReply, GStoryViews};
pub use suggestion::{
    GApprovalCard, GIdea, GIdeaStyle, GSuggestion, GSuggestionCard, GSuggestionItem,
};
pub use surfaces::{GCard, GGlass, GLiquidGlass, GPane};
pub use tag_preview::GTagPreview;
pub use text_field::{GFieldFrame, GTextField, GTextInput, GTextInputEvent};
pub use text_link::GTextLink;
pub use theme::{ActiveTheme, GAppearance, GTextExt, GTheme};
pub use thread_line::GThreadLine;
pub use thumbnail_strip::GThumbnailStrip;
pub use tip::{GSide, GTip};
pub use transcript::GTranscriptEntry;
pub use typing_bubble::GTypingBubble;
pub use video_bar::GVideoBar;
pub use voice_overlay::GVoiceOverlayRow;
pub use volume::GVolumeSlider;
pub use waveform::GWaveform;
pub use weather::{
    GDayForecast, GDayMoment, GForecastHour, GForecastRow, GSky, GSkyGround, GSkyRibbon,
    GWeatherFigure, GWeatherFigures, GWeatherGauge, GWeatherHeader, GWeatherSymbol,
};
pub use window::{GWindow, open_window, window_frame};
pub use zoom::{GScaledText, GZoom, GZoomClock};

pub use nav_tabs::GNavTabs;
pub use page_band::GPageBand;
pub use rail_item::GRailItem;
pub use sidebar_row::GSidebarRow;
pub use skeleton::GSkeleton;
pub use slider::GSlider;
pub use stepper::GStepper;
pub use switch::GToggle;
pub use toast::GToastCenter;
pub use tooltip::GTooltip;
pub use typing_dots::GTypingDots;
pub use window_header::GWindowHeader;

pub fn init(cx: &mut gpui::App) {
    theme::init(cx);
    text_field::bind_keys(cx);
    // Windows would otherwise pick ClearType for most sizes.
    cx.set_text_rendering_mode(gpui::TextRenderingMode::Grayscale);
}
