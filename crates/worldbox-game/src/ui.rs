use bevy::prelude::*;
use worldbox_core::{BuildingKind, GodPower, World};

use crate::chat::ChatRes;
use crate::{CameraCommand, PowerTab, SandboxRes};

const BG_PANEL: Color = Color::srgba(0.08, 0.095, 0.12, 0.92);
const BG_BTN: Color = Color::srgb(0.15, 0.18, 0.22);
const BG_BTN_HOVER: Color = Color::srgb(0.22, 0.26, 0.32);
const BG_ACTIVE: Color = Color::srgb(0.86, 0.56, 0.16);
const BORDER_SUBTLE: Color = Color::srgb(0.26, 0.30, 0.37);
const BORDER_GOLD: Color = Color::srgb(0.96, 0.80, 0.30);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.96, 0.98);
const TEXT_MUTED: Color = Color::srgb(0.68, 0.72, 0.78);
const TEXT_DARK: Color = Color::srgb(0.07, 0.08, 0.10);

#[derive(Component)]
pub struct HudStatsText;

#[derive(Component)]
pub struct WorldLogText;

#[derive(Component)]
pub struct ChatLogText;

#[derive(Component)]
pub struct InspectorPanel;

#[derive(Component)]
pub struct InspectorText;

#[derive(Component)]
pub struct VictoryPanel;

#[derive(Component)]
pub struct VictoryText;

#[derive(Component)]
pub struct ZoomPercentText;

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
            // ---- COMPACT UI COLLAPSE TOGGLE STRIP (always accessible in top-right) ----
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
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
                            padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.06, 0.08, 0.11, 0.85)),
                        BorderColor(BORDER_SUBTLE),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|pills| {
                        pills.spawn((
                            Text::new("UI:"),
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
                        spawn_compact_btn(pills, "Theme", UiAction::OpenWorldCreator);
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
                    column_gap: Val::Px(10.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_SUBTLE),
                BorderRadius::all(Val::Px(10.0)),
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
                        Text::new("WORLDBOX  RUST"),
                        TextFont {
                            font_size: 14.5,
                            ..default()
                        },
                        TextColor(BORDER_GOLD),
                    ));
                    left.spawn((
                        HudStatsText,
                        Text::new("Year 1  |  Pop 14  |  Kingdoms 0  |  Wars 0"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(TEXT_MAIN),
                    ));
                });

                // Time speed & world controls
                bar.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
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
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                padding: UiRect::vertical(Val::Px(8.0)),
                ..default()
            })
            .with_children(|mid| {
                // Left column: World Log + Live LLM Villager Chat
                mid.spawn((
                    CollapsiblePanel(UiSection::Chat),
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        max_width: Val::Px(340.0),
                        ..default()
                    },
                ))
                .with_children(|left_col| {
                    left_col
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.06, 0.08, 0.10, 0.72)),
                            BorderColor(BORDER_SUBTLE),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|log| {
                            log.spawn((
                                WorldLogText,
                                Text::new("Year 1: World created."),
                                TextFont {
                                    font_size: 11.5,
                                    ..default()
                                },
                                TextColor(TEXT_MUTED),
                            ));
                        });

                    left_col
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.06, 0.08, 0.11, 0.82)),
                            BorderColor(Color::srgb(0.30, 0.44, 0.56)),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|chat_box| {
                            chat_box.spawn((
                                Text::new("VILLAGER AI  (Local LLM Chat & Build Plans)"),
                                TextFont {
                                    font_size: 10.5,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.56, 0.84, 0.98)),
                            ));
                            chat_box.spawn((
                                ChatLogText,
                                Text::new("Listening to nearby civilians..."),
                                TextFont {
                                    font_size: 11.5,
                                    ..default()
                                },
                                TextColor(TEXT_MAIN),
                            ));
                        });
                });

                // Unit & Kingdom Inspector Card (visible when Inspect selects a unit, kingdom, or block)
                mid.spawn((
                    InspectorPanel,
                    CollapsiblePanel(UiSection::Inspector),
                    Node {
                        width: Val::Px(280.0),
                        padding: UiRect::all(Val::Px(11.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_GOLD),
                    BorderRadius::all(Val::Px(10.0)),
                    Visibility::Hidden,
                ))
                .with_children(|insp| {
                    insp.spawn((
                        Text::new("INSPECTOR"),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(BORDER_GOLD),
                    ));
                    insp.spawn((
                        InspectorText,
                        Text::new("Click any unit or kingdom with Inspect."),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(TEXT_MAIN),
                    ));
                });
            });

            // ---- EXCALIDRAW-STYLE BOTTOM-LEFT HAND & ZOOM CONTROLS ----
            root.spawn(Node {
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
                    BorderRadius::all(Val::Px(9.0)),
                ))
                .with_children(|bar| {
                    spawn_compact_btn(bar, "Hand", UiAction::TogglePanMode);
                    spawn_compact_btn(bar, "-", UiAction::ZoomOut);
                    bar.spawn((
                        Button,
                        UiAction::ResetZoom,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(2.5)),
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
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BG_PANEL),
                BorderColor(BORDER_SUBTLE),
                BorderRadius::all(Val::Px(12.0)),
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
                        GodPower::LowerOcean,
                        GodPower::Sand,
                        GodPower::ForestSeeds,
                        GodPower::Mountain,
                    ],
                );
                spawn_power_row(
                    dock,
                    PowerTab::Life,
                    &[
                        GodPower::Inspect,
                        GodPower::SpawnHuman,
                        GodPower::SpawnElf,
                        GodPower::SpawnOrc,
                        GodPower::SpawnDwarf,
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
                            width: Val::Px(380.0),
                            padding: UiRect::all(Val::Px(20.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(12.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.96)),
                        BorderColor(BORDER_GOLD),
                        BorderRadius::all(Val::Px(14.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new("WORLD CONQUERED - VICTORY!"),
                            TextFont {
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(BORDER_GOLD),
                        ));
                        card.spawn((
                            VictoryText,
                            Text::new(""),
                            TextFont {
                                font_size: 13.5,
                                ..default()
                            },
                            TextColor(TEXT_MAIN),
                        ));
                        spawn_btn(card, "Play New World", UiAction::NewWorld);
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
                column_gap: Val::Px(6.0),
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
                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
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
            BorderRadius::all(Val::Px(7.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: 12.5,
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
                    World::generate_with_config(sandbox.seed_counter, &sandbox.theme.config);
                sandbox.sim_speed = 1;
                sandbox.selected_unit = None;
                sandbox.selected_kingdom = None;
                sandbox.selected_tile = None;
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
                    PowerTab::Life => GodPower::SpawnHuman,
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
        }
    }
}

pub fn sync_hud(
    sandbox: Res<SandboxRes>,
    chat: Res<ChatRes>,
    mut stats_q: Query<
        &mut Text,
        (
            With<HudStatsText>,
            Without<WorldLogText>,
            Without<ChatLogText>,
            Without<InspectorText>,
            Without<VictoryText>,
        ),
    >,
    mut log_q: Query<
        &mut Text,
        (
            With<WorldLogText>,
            Without<HudStatsText>,
            Without<ChatLogText>,
            Without<InspectorText>,
            Without<VictoryText>,
        ),
    >,
    mut chat_log_q: Query<
        &mut Text,
        (
            With<ChatLogText>,
            Without<HudStatsText>,
            Without<WorldLogText>,
            Without<InspectorText>,
            Without<VictoryText>,
        ),
    >,
    mut insp_text_q: Query<
        &mut Text,
        (
            With<InspectorText>,
            Without<HudStatsText>,
            Without<WorldLogText>,
            Without<ChatLogText>,
            Without<VictoryText>,
        ),
    >,
    mut victory_text_q: Query<
        &mut Text,
        (
            With<VictoryText>,
            Without<HudStatsText>,
            Without<WorldLogText>,
            Without<ChatLogText>,
            Without<InspectorText>,
        ),
    >,
    mut collapsible_q: Query<
        (&CollapsiblePanel, &mut Node, &mut Visibility),
        (Without<VictoryPanel>, Without<TabPowersRow>),
    >,
    mut victory_panel_q: Query<
        (&mut Visibility, &mut Node),
        (With<VictoryPanel>, Without<CollapsiblePanel>, Without<TabPowersRow>),
    >,
    mut tab_rows_q: Query<
        (&TabPowersRow, &mut Node),
        (Without<VictoryPanel>, Without<CollapsiblePanel>),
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
            Without<WorldLogText>,
            Without<ChatLogText>,
            Without<InspectorText>,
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
        let lead_str = if let Some((_, lname, pct)) = world.leading_kingdom() {
            format!("  |  Lead: {} {:.1}%", lname, pct)
        } else {
            String::new()
        };
        **text = format!(
            "Year {}  |  Pop {}  |  Kingdoms {}  |  Wars {}{}  |  Power: {}",
            world.year(),
            world.units.len(),
            alive_kingdoms,
            active_wars,
            lead_str,
            sandbox.active_power.label()
        );
    }

    // Update World Event Log (last 4 events)
    if let Ok(mut text) = log_q.get_single_mut() {
        let lines: Vec<String> = world
            .events
            .iter()
            .rev()
            .take(4)
            .rev()
            .map(|e| format!("Y{}: {}", e.year, e.text))
            .collect();
        **text = lines.join("\n");
    }

    // Update Villager Chat Log (last 4 one-sentence LLM chats)
    if let Ok(mut text) = chat_log_q.get_single_mut() {
        if chat.log.is_empty() {
            **text = "Listening to nearby civilians...".to_string();
        } else {
            let lines: Vec<String> = chat
                .log
                .iter()
                .rev()
                .take(4)
                .rev()
                .map(|c| format!("{} -> {}: \"{}\"", c.speaker, c.listener, c.text))
                .collect();
            **text = lines.join("\n");
        }
    }

    // Update Inspector Panel & all collapsible UI sections
    let has_selection = sandbox.selected_unit.is_some()
        || sandbox.selected_kingdom.is_some()
        || sandbox.selected_tile.is_some();
    let show_inspector = sandbox.show_inspector && has_selection;
    for (panel, mut node, mut vis) in collapsible_q.iter_mut() {
        let visible = match panel.0 {
            UiSection::TopBar => sandbox.show_top_bar,
            UiSection::Chat => sandbox.show_chat,
            UiSection::Inspector => show_inspector,
            UiSection::Dock => sandbox.show_dock,
        };
        node.display = if visible { Display::Flex } else { Display::None };
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if show_inspector {
        if let Ok(mut text) = insp_text_q.get_single_mut() {
            let mut out = String::new();
            if let Some(uid) = sandbox.selected_unit {
                if let Some(u) = world.units.iter().find(|u| u.id == uid) {
                    out.push_str(&format!(
                        "{} ({})\nAge: {}y  |  HP: {:.0}/{:.0}  |  Kills: {}\nTraits: {}\nItems ({}): {}\n",
                        u.name,
                        u.race.name(),
                        u.age_years(),
                        u.hp,
                        u.max_hp,
                        u.kills,
                        u.traits.summary(),
                        u.inventory.item_count(),
                        u.inventory.summary()
                    ));
                    if let Some(quote) = chat.last_quote_by_unit.get(&u.id) {
                        out.push_str(&format!("Last said: \"{}\"\n", quote));
                    }
                }
            }
            if let Some(kid) = sandbox.selected_kingdom {
                if let Some(k) = world.kingdom_by_id(kid) {
                    if !out.is_empty() {
                        out.push_str("\n");
                    }
                    let pop = world.kingdom_population(kid);
                    let area = world.kingdom_area(kid);
                    let map_pct = world.kingdom_map_percent(kid);
                    let (atk_b, def_b) = world.kingdom_building_counts(kid);
                    let war_status = if k.at_war_with.is_empty() {
                        "Peace".to_string()
                    } else {
                        format!("At War ({})", k.at_war_with.len())
                    };
                    let plan_str = match k.planned_building {
                        Some(pb) if !k.build_plan_reason.is_empty() => {
                            format!("{} ({})", pb.name(), k.build_plan_reason)
                        }
                        Some(pb) => pb.name().to_string(),
                        None => "Deciding...".to_string(),
                    };
                    out.push_str(&format!(
                        "Kingdom: {} ({}s)\nPop: {}  |  Tech Lv.{}  |  Crafted: {}\nTerritory: {} tiles ({:.1}% of map)\nAtk Bldgs: {}  |  Def Bldgs: {}\nLLM Plan: {}\nFood {:.0} | Wood {:.0} | Stone {:.0}\nCoal {:.0} | Iron {:.0} | Gold {:.0}\nDia {:.0} | Red {:.0} | Obs {:.0} | Glow {:.0}\nDiplomacy: {}",
                        k.name,
                        k.race.name(),
                        pop,
                        k.tech_level,
                        k.items_crafted,
                        area,
                        map_pct,
                        atk_b,
                        def_b,
                        plan_str,
                        k.food,
                        k.wood,
                        k.stone,
                        k.coal,
                        k.iron,
                        k.gold,
                        k.diamond,
                        k.redstone,
                        k.obsidian,
                        k.glowstone,
                        war_status
                    ));
                }
            }
            if let Some((tx, ty)) = sandbox.selected_tile {
                if !out.is_empty() {
                    out.push_str("\n");
                }
                let t = world.tile(tx, ty);
                out.push_str(&format!("Block ({},{}): {}", tx, ty, t.name()));
                let idx = world.idx(tx, ty);
                let rhp = world.resource_hp[idx];
                if rhp > 0 {
                    out.push_str(&format!("  (Resource left: {})", rhp));
                }
                let b = world.buildings[idx];
                if b != BuildingKind::None {
                    let bhp = world.building_hp[idx];
                    if b.max_hp() > 0 {
                        out.push_str(&format!(
                            "\nBuilding: {} [{}] HP {}/{}",
                            b.name(),
                            b.category(),
                            bhp,
                            b.max_hp()
                        ));
                    } else {
                        out.push_str(&format!("\nBuilding: {} [{}]", b.name(), b.category()));
                    }
                }
            }
            **text = out;
        }
    }

    // Update Victory Modal Overlay
    if let Ok((mut v_vis, mut v_node)) = victory_panel_q.get_single_mut() {
        if let Some(v) = &world.victory {
            *v_vis = Visibility::Visible;
            v_node.display = Display::Flex;
            if let Ok(mut vtext) = victory_text_q.get_single_mut() {
                **vtext = format!(
                    "Kingdom of {} ({}s) conquered {:.1}% of the world!\nCompleted in Year {}  |  Final Pop: {}\n\nThe realm stands united under one banner.",
                    v.kingdom_name,
                    v.race.name(),
                    v.map_percent,
                    v.year,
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
        };

        if active {
            *bg = BackgroundColor(BG_ACTIVE);
            *border = BorderColor(BORDER_GOLD);
        } else if *interaction == Interaction::Hovered {
            *bg = BackgroundColor(BG_BTN_HOVER);
            *border = BorderColor(BORDER_GOLD);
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
    mut q: Query<&mut Text, With<ZoomPercentText>>,
) {
    if let Ok(mut t) = q.get_single_mut() {
        let pct = (100.0 / sandbox.zoom_scale.max(0.05)).round() as u32;
        **t = format!("{}%", pct);
    }
}
