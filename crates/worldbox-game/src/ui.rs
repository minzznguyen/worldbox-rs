use bevy::prelude::*;
use worldbox_core::{GodPower, World};

use crate::chat::ChatRes;
use crate::strangers::Strangers;
use crate::{CameraCommand, PowerTab, SandboxRes};

// Unified modern Gray shadcn/ui design tokens (shared with HTML/CSS overlays)
const BG_PANEL: Color = Color::srgba(0.165, 0.172, 0.188, 0.93); // sleek charcoal gray (#2a2c30)
const BG_BTN: Color = Color::srgba(0.220, 0.228, 0.248, 0.95); // elevated gray (#383a3f)
const BG_BTN_HOVER: Color = Color::srgb(0.285, 0.295, 0.318); // lighter hover gray (#494b51)
const BG_ACTIVE: Color = Color::srgb(0.980, 0.980, 0.980); // crisp white active (#fafafa)
const BORDER_SUBTLE: Color = Color::srgba(0.38, 0.40, 0.44, 0.88); // crisp gray hairline
const BORDER_HOVER: Color = Color::srgba(0.58, 0.60, 0.65, 0.95); // bright gray ring
const BORDER_ACTIVE: Color = Color::srgb(0.980, 0.980, 0.980); // white active border
const TEXT_ACCENT: Color = Color::srgb(0.980, 0.980, 0.980); // crisp title
const TEXT_MAIN: Color = Color::srgb(0.965, 0.968, 0.975); // bright foreground
const TEXT_MUTED: Color = Color::srgb(0.75, 0.77, 0.80); // readable muted gray
const TEXT_DARK: Color = Color::srgb(0.11, 0.115, 0.125); // dark text on white active buttons

#[derive(Component)]
pub struct HudStatsText;

#[derive(Component)]
pub struct VictoryPanel;

#[derive(Component)]
pub struct VictoryText;

#[derive(Component)]
pub struct ZoomPercentText;

#[derive(Component)]
pub struct InteriorBannerNode;

#[derive(Component)]
pub struct InteriorBannerText;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiSection {
    TopBar,
    Chat,
    Inspector,
    Dock,
}

#[derive(Component)]
pub struct CollapsiblePanel(pub UiSection);

#[derive(Component)]
pub struct TabPowersRow(pub PowerTab);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    SetSpeed(u32),
    ToggleBorders,
    NewWorld,
    SelectTab(PowerTab),
    SelectPower(GodPower),
    SetBrush(i32),
    ToggleSection(UiSection),
    ToggleAllUi,
    OpenWorldCreator,
    TogglePanMode,
    ZoomOut,
    ResetZoom,
    ZoomIn,
    FitWorld,
    TogglePeekHomes,
    CloseHomeCutaway,
}

pub fn setup_ui(mut commands: Commands) {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|root| {
            // ---- COMPACT UI COLLAPSE TOGGLE STRIP (sits flush left of 'Spawn your agent here' CTA on top row) ----
            // Hidden: the town is shown without the editor's toolbars (as are the top bar, the
            // zoom controls and the god-powers dock, see `SandboxRes::show_top_bar`/`show_dock`).
            root.spawn(Node {
                display: Display::None,
                width: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                padding: UiRect::right(Val::Px(182.0)),
                margin: UiRect::bottom(Val::Px(4.0)),
                ..default()
            })
            .with_children(|strip| {
                strip
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_PANEL),
                        BorderColor(BORDER_SUBTLE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|pills| {
                        pills.spawn((
                            Text::new("View"),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                        spawn_compact_btn(pills, "Info", UiAction::ToggleSection(UiSection::TopBar));
                        spawn_compact_btn(pills, "Chat", UiAction::ToggleSection(UiSection::Chat));
                        spawn_compact_btn(
                            pills,
                            "Inspector",
                            UiAction::ToggleSection(UiSection::Inspector),
                        );
                        spawn_compact_btn(pills, "Tools", UiAction::ToggleSection(UiSection::Dock));
                        spawn_compact_btn(pills, "All", UiAction::ToggleAllUi);
                        spawn_compact_btn(pills, "Peek", UiAction::TogglePeekHomes);
                    });
            });

            // ---- TOP BAR ----
            root.spawn((
                CollapsiblePanel(UiSection::TopBar),
                Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.0),
                    column_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_SUBTLE),
                BorderRadius::all(Val::Px(8.0)),
            ))
            .with_children(|bar| {
                // Brand + live stats
                bar.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Text::new("WorldBox"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(TEXT_ACCENT),
                    ));
                    left.spawn((
                        HudStatsText,
                        Text::new("01/01/01 08:00  |  Pop 1  |  Kingdoms 0  |  Wars 0"),
                        TextFont {
                            font_size: 12.5,
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                    ));
                });

                // Time speed & world controls
                bar.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(4.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|right| {
                    spawn_btn(right, "||", UiAction::SetSpeed(0));
                    spawn_btn(right, "1x", UiAction::SetSpeed(1));
                    spawn_btn(right, "3x", UiAction::SetSpeed(3));
                    spawn_btn(right, "8x", UiAction::SetSpeed(8));
                    spawn_btn(right, "Borders", UiAction::ToggleBorders);
                    spawn_btn(right, "New World", UiAction::NewWorld);
                });
            });

            // ---- MIDDLE OVERLAYS (Left: Event Log + Villager Chat, Right: Inspector) ----
            // With the toolbars hidden these sit at the top; the extra top padding keeps the
            // Inspector clear of the page's 'Spawn your agent here' button (top right, 10-40px).
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                padding: UiRect {
                    top: Val::Px(34.0),
                    bottom: Val::Px(8.0),
                    ..default()
                },
                ..default()
            })
            .with_children(|mid| {
                // (Both sides are the page's: the World Chat is in its window on the left, see
                // `send_world_chat`, and the inspector's its board on the right, see `inspect.rs`.)
                mid.spawn(Node::default());
            });

            // ---- EXCALIDRAW-STYLE BOTTOM-LEFT HAND & ZOOM CONTROLS ----
            // Hidden (see the toggle strip above); scroll, pinch, +/- and 0 still zoom.
            root.spawn(Node {
                display: Display::None,
                width: Val::Percent(100.0),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                margin: UiRect::bottom(Val::Px(6.0)),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_SUBTLE),
                    BorderRadius::all(Val::Px(8.0)),
                ))
                .with_children(|bar| {
                    spawn_compact_btn(bar, "Hand", UiAction::TogglePanMode);
                    spawn_compact_btn(bar, "-", UiAction::ZoomOut);
                    bar.spawn((
                        Button,
                        UiAction::ResetZoom,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(BG_BTN),
                        BorderColor(BORDER_SUBTLE),
                        BorderRadius::all(Val::Px(6.0)),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            ZoomPercentText,
                            Text::new("172%"),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(TEXT_MAIN),
                        ));
                    });
                    spawn_compact_btn(bar, "+", UiAction::ZoomIn);
                    spawn_compact_btn(bar, "Fit", UiAction::FitWorld);
                });
            });

            // ---- BOTTOM GOD POWERS DOCK ----
            root.spawn((
                CollapsiblePanel(UiSection::Dock),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_SUBTLE),
                BorderRadius::all(Val::Px(8.0)),
            ))
            .with_children(|dock| {
                // Row 1: Category tabs + Brush size
                dock.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.0),
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|top_row| {
                    top_row
                        .spawn(Node {
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            spawn_btn(tabs, "World Terrain", UiAction::SelectTab(PowerTab::World));
                            spawn_btn(tabs, "Life & Traits", UiAction::SelectTab(PowerTab::Life));
                            spawn_btn(
                                tabs,
                                "Nature & Disasters",
                                UiAction::SelectTab(PowerTab::Disasters),
                            );
                        });

                    top_row
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|brush| {
                            brush.spawn((
                                Text::new("Brush:"),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(TEXT_MUTED),
                            ));
                            spawn_btn(brush, "S", UiAction::SetBrush(2));
                            spawn_btn(brush, "M", UiAction::SetBrush(4));
                            spawn_btn(brush, "L", UiAction::SetBrush(8));
                            spawn_btn(brush, "XL", UiAction::SetBrush(13));
                        });
                });

                // Row 2: Active tab's God Power buttons
                spawn_power_row(
                    dock,
                    PowerTab::World,
                    &[
                        GodPower::RaiseLand,
                        GodPower::ForestSeeds,
                    ],
                );
                spawn_power_row(
                    dock,
                    PowerTab::Life,
                    &[
                        GodPower::Inspect,
                        GodPower::SupplyCrate,
                        GodPower::BlessGenius,
                        GodPower::CurseIdiot,
                        GodPower::SpiteWar,
                    ],
                );
                spawn_power_row(
                    dock,
                    PowerTab::Disasters,
                    &[
                        GodPower::Rain,
                        GodPower::Fire,
                        GodPower::TNT,
                        GodPower::Lightning,
                        GodPower::Meteor,
                        GodPower::SpawnDragon,
                    ],
                );

                // Controls hint
                dock.spawn((
                    Text::new(
                        "Drag (or Space+Drag / 2-finger): Pan  |  Scroll / Pinch / +/-: Zoom  |  H: Hand  |  0: Fit  |  Space: Pause",
                    ),
                    TextFont {
                        font_size: 11.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
            });

            // ---- VICTORY OVERLAY (visible when a kingdom conquers >= 90% of the map) ----
            root.spawn((
                VictoryPanel,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.05, 0.08, 0.58)),
                Visibility::Hidden,
                ZIndex(30),
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            width: Val::Px(390.0),
                            padding: UiRect::all(Val::Px(22.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(12.0),
                            ..default()
                        },
                        BackgroundColor(BG_PANEL),
                        BorderColor(BORDER_SUBTLE),
                        BorderRadius::all(Val::Px(10.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new("World Conquered - Victory"),
                            TextFont {
                                font_size: 17.5,
                                ..default()
                            },
                            TextColor(TEXT_ACCENT),
                        ));
                        card.spawn((
                            VictoryText,
                            Text::new(""),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                        spawn_btn(card, "Play New World", UiAction::NewWorld);
                    });
            });

            // Floating top-center Interior Room Banner (shown only while inside a building)
            root.spawn((
                InteriorBannerNode,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(52.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(8.0)),
                    display: Display::None,
                    ..default()
                },
                PickingBehavior::IGNORE,
                Visibility::Hidden,
                ZIndex(18),
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    Node {
                        max_width: Val::Px(520.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.07, 0.10, 0.94)),
                    BorderColor(Color::srgb(0.95, 0.82, 0.45)),
                    BorderRadius::all(Val::Px(8.0)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        InteriorBannerText,
                        Text::new("INSIDE ROOM"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.99, 0.90, 0.62)),
                    ));
                    spawn_btn(bar, "<- Exit to Village (Esc)", UiAction::CloseHomeCutaway);
                });
            });
        });
}

fn spawn_power_row(parent: &mut ChildBuilder, tab: PowerTab, powers: &[GodPower]) {
    parent
        .spawn((
            TabPowersRow(tab),
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.0),
                row_gap: Val::Px(5.0),
                display: if tab == PowerTab::Life {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
        ))
        .with_children(|row| {
            for &p in powers {
                spawn_btn(row, p.label(), UiAction::SelectPower(p));
            }
        });
}

fn spawn_compact_btn(parent: &mut ChildBuilder, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_BTN),
            BorderColor(BORDER_SUBTLE),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: 11.0,
                    ..default()
                },
                TextColor(TEXT_MAIN),
            ));
        });
}

fn spawn_btn(parent: &mut ChildBuilder, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(BG_BTN),
            BorderColor(BORDER_SUBTLE),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(TEXT_MAIN),
            ));
        });
}

pub fn handle_ui_buttons(
    mut interactions: Query<(&Interaction, &UiAction), (Changed<Interaction>, With<Button>)>,
    mut sandbox: ResMut<SandboxRes>,
    mut chat: ResMut<ChatRes>,
) {
    for (interaction, &action) in interactions.iter_mut() {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action {
            UiAction::SetSpeed(sp) => sandbox.sim_speed = sp,
            UiAction::ToggleBorders => sandbox.show_borders = !sandbox.show_borders,
            UiAction::NewWorld => {
                sandbox.seed_counter = sandbox.seed_counter.wrapping_add(137);
                sandbox.world =
                    World::generate_empty_with_config(sandbox.seed_counter, &sandbox.theme.config);
                sandbox.mark_terrain_dirty();
                sandbox.sim_speed = 1;
                sandbox.selected_unit = None;
                sandbox.selected_dragon = None;
                sandbox.selected_kingdom = None;
                sandbox.selected_tile = None;
                sandbox.selected_home = None;
                sandbox.pending_camera_focus = true;
                chat.log.clear();
                chat.active_bubble = None;
                chat.last_quote_by_unit.clear();
                chat.timer = 1.0;
                chat.build_timer = 2.2;
            }
            UiAction::SelectTab(tab) => {
                sandbox.active_tab = tab;
                sandbox.pan_mode = false;
                sandbox.active_power = match tab {
                    PowerTab::World => GodPower::RaiseLand,
                    PowerTab::Life => GodPower::Inspect,
                    PowerTab::Disasters => GodPower::Meteor,
                };
            }
            UiAction::SelectPower(power) => {
                sandbox.active_power = power;
                sandbox.pan_mode = false;
            }
            UiAction::SetBrush(r) => {
                sandbox.brush_radius = r;
            }
            UiAction::ToggleSection(sec) => match sec {
                UiSection::TopBar => sandbox.show_top_bar = !sandbox.show_top_bar,
                UiSection::Chat => sandbox.show_chat = !sandbox.show_chat,
                UiSection::Inspector => sandbox.show_inspector = !sandbox.show_inspector,
                UiSection::Dock => sandbox.show_dock = !sandbox.show_dock,
            },
            UiAction::ToggleAllUi => {
                let any_open = sandbox.show_top_bar
                    || sandbox.show_chat
                    || sandbox.show_inspector
                    || sandbox.show_dock;
                let next = !any_open;
                sandbox.show_top_bar = next;
                sandbox.show_chat = next;
                sandbox.show_inspector = next;
                sandbox.show_dock = next;
            }
            UiAction::OpenWorldCreator => {
                crate::chat::wb_open_world_creator();
            }
            UiAction::TogglePanMode => {
                sandbox.pan_mode = !sandbox.pan_mode;
            }
            UiAction::ZoomOut => {
                sandbox.pending_camera_cmd = Some(CameraCommand::ZoomOut);
            }
            UiAction::ResetZoom => {
                sandbox.pending_camera_cmd = Some(CameraCommand::ResetZoom);
            }
            UiAction::ZoomIn => {
                sandbox.pending_camera_cmd = Some(CameraCommand::ZoomIn);
            }
            UiAction::FitWorld => {
                sandbox.pending_camera_cmd = Some(CameraCommand::FitWorld);
            }
            UiAction::TogglePeekHomes => {
                sandbox.peek_all_homes = !sandbox.peek_all_homes;
            }
            UiAction::CloseHomeCutaway => {
                sandbox.selected_home = None;
            }
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_hud(
    sandbox: Res<SandboxRes>,
    _chat: Res<ChatRes>,
    mut stats_q: Query<
        &mut Text,
        (
            With<HudStatsText>,
            Without<VictoryText>,
        ),
    >,
    mut victory_text_q: Query<
        &mut Text,
        (
            With<VictoryText>,
            Without<HudStatsText>,
        ),
    >,
    mut collapsible_q: Query<
        (&CollapsiblePanel, &mut Node, &mut Visibility),
        (
            Without<VictoryPanel>,
            Without<TabPowersRow>,
        ),
    >,
    mut victory_panel_q: Query<
        (&mut Visibility, &mut Node),
        (
            With<VictoryPanel>,
            Without<CollapsiblePanel>,
            Without<TabPowersRow>,
        ),
    >,
    mut tab_rows_q: Query<
        (&TabPowersRow, &mut Node),
        (
            Without<VictoryPanel>,
            Without<CollapsiblePanel>,
        ),
    >,
    mut btns_q: Query<(
        &UiAction,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut btn_text_q: Query<
        &mut TextColor,
        (
            Without<HudStatsText>,
            Without<VictoryText>,
        ),
    >,
) {
    let world = &sandbox.world;
    let alive_kingdoms = world.kingdoms.iter().filter(|k| k.alive).count();
    let active_wars = world
        .kingdoms
        .iter()
        .filter(|k| k.alive)
        .map(|k| k.at_war_with.len())
        .sum::<usize>()
        / 2;

    if let Ok(mut text) = stats_q.get_single_mut() {
        let dragon_str = if !world.dragons.is_empty() {
            format!("  |  Dragons {}", world.dragons.len())
        } else {
            String::new()
        };
        let lead_str = if let Some((_, lname, pct)) = world.leading_kingdom() {
            format!("  |  Lead: {} {:.1}%", lname, pct)
        } else {
            String::new()
        };
        **text = format!(
            "{}  |  Pop {}  |  Kingdoms {}  |  Wars {}{}{}  |  Power: {}",
            world.clock_datetime(),
            world.units.len(),
            alive_kingdoms,
            active_wars,
            dragon_str,
            lead_str,
            sandbox.active_power.label()
        );
    }

    // Update all collapsible UI sections (the inspector's the page's: see `inspect.rs`)
    for (panel, mut node, mut vis) in collapsible_q.iter_mut() {
        let visible = match panel.0 {
            UiSection::TopBar => sandbox.show_top_bar,
            UiSection::Chat => sandbox.show_chat,
            UiSection::Inspector => false,
            UiSection::Dock => sandbox.show_dock,
        };
        node.display = if visible { Display::Flex } else { Display::None };
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    // Update Victory Modal Overlay
    if let Ok((mut v_vis, mut v_node)) = victory_panel_q.get_single_mut() {
        if let Some(v) = &world.victory {
            *v_vis = Visibility::Visible;
            v_node.display = Display::Flex;
            if let Ok(mut vtext) = victory_text_q.get_single_mut() {
                **vtext = format!(
                    "Kingdom of {} ({}s) conquered {:.1}% of the world!\nCompleted on {}  |  Final Pop: {}\n\nThe realm stands united under one banner.",
                    v.kingdom_name,
                    v.race.name(),
                    v.map_percent,
                    world.clock_datetime(),
                    v.population
                );
            }
        } else {
            *v_vis = Visibility::Hidden;
            v_node.display = Display::None;
        }
    }

    // Toggle visible tab row
    for (row, mut node) in tab_rows_q.iter_mut() {
        node.display = if row.0 == sandbox.active_tab {
            Display::Flex
        } else {
            Display::None
        };
    }

    // Highlight active buttons
    for (&action, interaction, mut bg, mut border, children) in btns_q.iter_mut() {
        let active = match action {
            UiAction::SetSpeed(sp) => sandbox.sim_speed == sp,
            UiAction::ToggleBorders => sandbox.show_borders,
            UiAction::SelectTab(tab) => sandbox.active_tab == tab,
            UiAction::SelectPower(p) => sandbox.active_power == p,
            UiAction::SetBrush(r) => sandbox.brush_radius == r,
            UiAction::NewWorld => false,
            UiAction::ToggleSection(sec) => match sec {
                UiSection::TopBar => sandbox.show_top_bar,
                UiSection::Chat => sandbox.show_chat,
                UiSection::Inspector => sandbox.show_inspector,
                UiSection::Dock => sandbox.show_dock,
            },
            UiAction::ToggleAllUi => {
                sandbox.show_top_bar
                    || sandbox.show_chat
                    || sandbox.show_inspector
                    || sandbox.show_dock
            }
            UiAction::OpenWorldCreator => false,
            UiAction::TogglePanMode => sandbox.pan_mode,
            UiAction::ZoomOut | UiAction::ResetZoom | UiAction::ZoomIn | UiAction::FitWorld => {
                false
            }
            UiAction::TogglePeekHomes => sandbox.peek_all_homes,
            UiAction::CloseHomeCutaway => false,
        };

        if active {
            *bg = BackgroundColor(BG_ACTIVE);
            *border = BorderColor(BORDER_ACTIVE);
        } else if *interaction == Interaction::Hovered {
            *bg = BackgroundColor(BG_BTN_HOVER);
            *border = BorderColor(BORDER_HOVER);
        } else {
            *bg = BackgroundColor(BG_BTN);
            *border = BorderColor(BORDER_SUBTLE);
        }

        for &child in children.iter() {
            if let Ok(mut tc) = btn_text_q.get_mut(child) {
                tc.0 = if active { TEXT_DARK } else { TEXT_MAIN };
            }
        }
    }
}

pub fn sync_zoom_label(
    sandbox: Res<SandboxRes>,
    mut q: Query<&mut Text, (With<ZoomPercentText>, Without<InteriorBannerText>)>,
    mut banner_q: Query<(&mut Visibility, &mut Node), With<InteriorBannerNode>>,
    mut banner_txt_q: Query<&mut Text, (With<InteriorBannerText>, Without<ZoomPercentText>)>,
) {
    if let Ok(mut t) = q.get_single_mut() {
        let pct = (100.0 / sandbox.zoom_scale.max(0.05)).round() as u32;
        **t = format!("{}%", pct);
    }
    if let Ok((mut vis, mut node)) = banner_q.get_single_mut() {
        if let Some((hx, hy)) = crate::buildings::active_expanded_home(&sandbox) {
            *vis = Visibility::Visible;
            node.display = Display::Flex;
            if let Ok(mut btxt) = banner_txt_q.get_single_mut() {
                let label = if let Some(cs) = sandbox.world.custom_house_at(hx, hy) {
                    cs.name.to_uppercase()
                } else {
                    sandbox.world.buildings[hy * worldbox_core::WORLD_W + hx]
                        .name()
                        .to_uppercase()
                };
                let inside_names: Vec<&str> = sandbox
                    .world
                    .units
                    .iter()
                    .filter(|u| u.inside_home == Some((hx, hy)))
                    .map(|u| u.name.as_str())
                    .collect();
                let unknown = inside_names.iter().filter(|n| sandbox.strangers.has(n)).count();
                let mut inside_names: Vec<String> = inside_names.into_iter().filter(|n| !sandbox.strangers.has(n)).map(str::to_string).collect();
                match unknown {
                    0 => {}
                    1 => inside_names.push("a stranger".into()),
                    n => inside_names.push(format!("{n} strangers")),
                }
                // The casino town's rooms are never empty: the staff in them are casino.rs's.
                let staff = sandbox
                    .world
                    .custom_house_at(hx, hy)
                    .map_or(0, |cs| worldbox_core::village_interiors::casino_people(&cs.name).len());
                let who = if inside_names.is_empty() && staff > 0 {
                    format!("{staff} staff")
                } else if inside_names.is_empty() {
                    "Empty".to_string()
                } else {
                    inside_names.join(", ")
                };
                // A plain hyphen: the game's font has no dash.
                **btxt = format!("{} - {}", label, who);
            }
        } else {
            *vis = Visibility::Hidden;
            node.display = Display::None;
        }
    }
}

const CHAT_NAME_COLOURS: [&str; 8] = [
    "#ffc766", // amber
    "#8cd9ff", // sky
    "#9eeb8c", // leaf
    "#ff9e9e", // rose
    "#ccadff", // lilac
    "#73ebd9", // teal
    "#ffb3e6", // pink
    "#f2e680", // straw
];

/// The colour somebody's name is in: always the same one.
fn chat_name_colour(name: &str) -> &'static str {
    let h = name
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    CHAT_NAME_COLOURS[(h as usize) % CHAT_NAME_COLOURS.len()]
}

/// What's in the World Chat, for the page: who's talking, who to, when and what they said, and
/// the colours of their names.
fn chat_for_page(msgs: &[worldbox_core::ChatMessage], strangers: Strangers) -> String {
    serde_json::Value::from(
        msgs.iter()
            .map(|m| {
                serde_json::json!({
                    "id": m.id,
                    "who": strangers.name(&m.speaker_name),
                    "colour": chat_name_colour(&m.speaker_name),
                    "to": strangers.name(&m.target_name),
                    "to_colour": chat_name_colour(&m.target_name),
                    "at": worldbox_core::daytime::twelve_hour(&m.clock_hhmm),
                    "text": m.text,
                })
            })
            .collect::<Vec<_>>(),
    )
    .to_string()
}

/// Gives the page the World Chat whenever a new message comes in. It's shown there, in the
/// same window as the talk with one's own character (`#pc-talk` in `web/agent-town.js`).
pub fn send_world_chat(sandbox: Res<SandboxRes>, mut shown: Local<Option<(u64, usize, u32, Strangers)>>) {
    let msgs = &sandbox.world.chat_messages;
    let now = (sandbox.world.seed, msgs.len(), msgs.last().map(|m| m.id).unwrap_or(0), sandbox.strangers);
    if *shown != Some(now) {
        *shown = Some(now);
        crate::chat::wb_world_chat(&chat_for_page(msgs, sandbox.strangers));
    }
}

#[cfg(test)]
mod chat_tests {
    use super::*;

    #[test]
    fn the_page_gets_the_world_chat() {
        let m = worldbox_core::ChatMessage {
            id: 7,
            speaker_id: 1,
            speaker_name: "Dave".into(),
            target_name: String::new(),
            text: "She's \"not\" <rusty>".into(),
            clock_hhmm: "16:50".into(),
            created_tick: 0,
        };
        let v: serde_json::Value = serde_json::from_str(&chat_for_page(&[m.clone()], Strangers::default())).unwrap();
        assert_eq!((v[0]["id"].as_u64(), v[0]["who"].as_str(), v[0]["at"].as_str()), (Some(7), Some("Dave"), Some("4:50 PM")));
        assert_eq!(v[0]["text"], "She's \"not\" <rusty>");
        assert_eq!(v[0]["colour"], chat_name_colour("Dave"));
        assert_eq!(chat_for_page(&[], Strangers::default()), "[]");
        // Somebody the character being played hasn't met isn't given away.
        let v: serde_json::Value = serde_json::from_str(&chat_for_page(&[m], Strangers::to(&worldbox_core::World::generate_for_world_id("norcal-town", 1), "Ann"))).unwrap();
        assert_eq!(v[0]["who"], worldbox_core::village::journal::STRANGER);
    }
}
