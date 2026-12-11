use std::collections::HashMap;

use bevy::prelude::*;
use worldbox_core::{
    BuildingKind, GodPower, ItemKind, World, ART_APPLE, ART_ARMOR, ART_BOAT, ART_BOW,
    ART_FALLBACK_ITEM, ART_PICKAXE, ART_SHIELD, ART_STONE, ART_SWORD, ART_TORCH, ART_WOOD,
    MAX_ITEM_ART_DIM,
};

use crate::chat::ChatRes;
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

const MC_SLOT_BG: Color = Color::srgba(0.115, 0.122, 0.142, 0.96);
const MC_SLOT_BORDER: Color = Color::srgba(0.34, 0.36, 0.42, 0.95);
const MC_SLOT_ACTIVE_BORDER: Color = Color::srgb(1.0, 0.82, 0.36);

#[derive(Component)]
pub struct HudStatsText;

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

#[derive(Component)]
pub struct InspectorActionBtn;

#[derive(Component)]
pub struct InspectorActionBtnText;

pub const HAND_SLOT_IDX: usize = 16;

#[derive(Component)]
pub struct MinecraftInvPanel;

#[derive(Component)]
pub struct MinecraftInvSlot(pub usize);

#[derive(Component)]
pub struct MinecraftInvSlotIcon(pub usize);

#[derive(Component)]
pub struct MinecraftInvSlotQty(pub usize);

#[derive(Component)]
pub struct MinecraftInvCaption;

#[derive(Component)]
pub struct DragCursorIcon;

#[derive(Resource)]
pub struct InventoryUiRes {
    pub unit_id: Option<u32>,
    pub inv_slots: [Option<String>; 16],
    pub dragging_from: Option<usize>,
    pub dragging_key: Option<String>,
    pub selected_slot: usize,
    pub icon_cache: HashMap<String, Handle<Image>>,
}

impl Default for InventoryUiRes {
    fn default() -> Self {
        Self {
            unit_id: None,
            inv_slots: std::array::from_fn(|_| None),
            dragging_from: None,
            dragging_key: None,
            selected_slot: 0,
            icon_cache: HashMap::new(),
        }
    }
}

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
    InspectResidentInHome,
    ToggleUnitInsideHome,
    CloseHomeCutaway,
}

pub fn setup_ui(mut commands: Commands) {
    commands.spawn((
        DragCursorIcon,
        ImageNode::default(),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(34.0),
            height: Val::Px(34.0),
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            ..default()
        },
        GlobalZIndex(100),
        PickingBehavior::IGNORE,
        Visibility::Hidden,
    ));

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
            root.spawn(Node {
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
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(BG_PANEL),
                            BorderColor(BORDER_SUBTLE),
                            BorderRadius::all(Val::Px(8.0)),
                        ))
                        .with_children(|chat_box| {
                            chat_box.spawn((
                                Text::new("DIALOGUE  /  LOCAL LLM"),
                                TextFont {
                                    font_size: 10.5,
                                    ..default()
                                },
                                TextColor(TEXT_MUTED),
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
                        width: Val::Px(308.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                    BackgroundColor(BG_PANEL),
                    BorderColor(BORDER_SUBTLE),
                    BorderRadius::all(Val::Px(8.0)),
                    Visibility::Hidden,
                ))
                .with_children(|insp| {
                    insp.spawn((
                        Text::new("INSPECTOR"),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(TEXT_MUTED),
                    ));
                    insp.spawn((
                        InspectorText,
                        Text::new("Click any person or home with Inspect."),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(TEXT_MAIN),
                    ));
                    // Minecraft-style HAND (1x1) + INVENTORY (4x4) drag-and-drop UI
                    insp.spawn((
                        MinecraftInvPanel,
                        Node {
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        },
                    ))
                    .with_children(|inv| {
                        // 1x1 HAND Slot
                        inv.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|hand_sec| {
                            hand_sec.spawn((
                                Text::new("HAND (1x1)"),
                                TextFont {
                                    font_size: 10.5,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.45, 0.92, 0.64)),
                            ));
                            hand_sec
                                .spawn((
                                    Button,
                                    MinecraftInvSlot(HAND_SLOT_IDX),
                                    Node {
                                        width: Val::Px(52.0),
                                        height: Val::Px(52.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(MC_SLOT_BG),
                                    BorderColor(Color::srgb(0.32, 0.90, 0.56)),
                                    BorderRadius::all(Val::Px(5.0)),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        MinecraftInvSlotIcon(HAND_SLOT_IDX),
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(34.0),
                                            height: Val::Px(34.0),
                                            ..default()
                                        },
                                        Visibility::Hidden,
                                    ));
                                    slot.spawn((
                                        MinecraftInvSlotQty(HAND_SLOT_IDX),
                                        Text::new(""),
                                        TextFont {
                                            font_size: 10.5,
                                            ..default()
                                        },
                                        TextColor(TEXT_MAIN),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(3.0),
                                            bottom: Val::Px(1.0),
                                            ..default()
                                        },
                                    ));
                                });
                        });

                        // 4x4 INVENTORY Grid
                        inv.spawn((
                            Text::new("INVENTORY (4x4)"),
                            TextFont {
                                font_size: 10.5,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                        inv.spawn(Node {
                            display: Display::Grid,
                            grid_template_columns: RepeatedGridTrack::px(4, 48.0),
                            row_gap: Val::Px(4.0),
                            column_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|grid| {
                            for idx in 0..16usize {
                                grid.spawn((
                                    Button,
                                    MinecraftInvSlot(idx),
                                    Node {
                                        width: Val::Px(48.0),
                                        height: Val::Px(48.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(MC_SLOT_BG),
                                    BorderColor(MC_SLOT_BORDER),
                                    BorderRadius::all(Val::Px(4.0)),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        MinecraftInvSlotIcon(idx),
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(32.0),
                                            height: Val::Px(32.0),
                                            ..default()
                                        },
                                        Visibility::Hidden,
                                    ));
                                    slot.spawn((
                                        MinecraftInvSlotQty(idx),
                                        Text::new(""),
                                        TextFont {
                                            font_size: 10.5,
                                            ..default()
                                        },
                                        TextColor(TEXT_MAIN),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(3.0),
                                            bottom: Val::Px(1.0),
                                            ..default()
                                        },
                                    ));
                                });
                            }
                        });
                        inv.spawn((
                            MinecraftInvCaption,
                            Text::new(""),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));
                    });
                    spawn_inspector_action_btn(
                        insp,
                        "Inspect Resident",
                        UiAction::InspectResidentInHome,
                    );
                    spawn_inspector_action_btn(
                        insp,
                        "Send Inside Home",
                        UiAction::ToggleUnitInsideHome,
                    );
                    spawn_inspector_action_btn(
                        insp,
                        "Close Home View",
                        UiAction::CloseHomeCutaway,
                    );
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

fn spawn_inspector_action_btn(parent: &mut ChildBuilder, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            InspectorActionBtn,
            action,
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BG_BTN),
            BorderColor(BORDER_SUBTLE),
            BorderRadius::all(Val::Px(6.0)),
            Visibility::Hidden,
        ))
        .with_children(|btn| {
            btn.spawn((
                InspectorActionBtnText,
                Text::new(label),
                TextFont {
                    font_size: 11.5,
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
            UiAction::InspectResidentInHome => {
                if let Some((hx, hy)) = sandbox.selected_home {
                    let residents = sandbox.world.units_in_home(hx, hy);
                    if let Some(&uid) = residents.first() {
                        sandbox.selected_dragon = None;
                        sandbox.selected_unit = Some(uid);
                        sandbox.show_inspector = true;
                    }
                }
            }
            UiAction::ToggleUnitInsideHome => {
                if let Some(uid) = sandbox.selected_unit {
                    let inside = sandbox
                        .world
                        .units
                        .iter()
                        .find(|u| u.id == uid)
                        .and_then(|u| u.inside_home);
                    if inside.is_some() {
                        sandbox.world.exit_home(uid);
                        if crate::persist::is_authoritative_mode() {
                            crate::persist::send_auth_toggle_home(uid, false, 0, 0);
                        }
                    } else if let Some((hx, hy)) = sandbox
                        .selected_home
                        .or_else(|| sandbox.world.find_nearest_home_for_unit(uid))
                    {
                        if sandbox.world.enter_home(uid, hx, hy) {
                            sandbox.selected_home = Some((hx, hy));
                            sandbox.selected_tile = Some((hx, hy));
                            if crate::persist::is_authoritative_mode() {
                                crate::persist::send_auth_toggle_home(uid, true, hx as u32, hy as u32);
                            }
                        }
                    }
                } else if let Some((hx, hy)) = sandbox.selected_home {
                    let candidate = sandbox
                        .world
                        .units
                        .iter()
                        .find(|u| u.inside_home.is_none())
                        .or_else(|| sandbox.world.units.first())
                        .map(|u| u.id);
                    if let Some(uid) = candidate {
                        if sandbox.world.enter_home(uid, hx, hy) {
                            sandbox.selected_unit = Some(uid);
                            sandbox.selected_tile = Some((hx, hy));
                            if crate::persist::is_authoritative_mode() {
                                crate::persist::send_auth_toggle_home(uid, true, hx as u32, hy as u32);
                            }
                        }
                    }
                }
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
    chat: Res<ChatRes>,
    mut stats_q: Query<
        &mut Text,
        (
            With<HudStatsText>,
            Without<ChatLogText>,
            Without<InspectorText>,
            Without<VictoryText>,
            Without<InspectorActionBtnText>,
        ),
    >,
    mut chat_log_q: Query<
        &mut Text,
        (
            With<ChatLogText>,
            Without<HudStatsText>,
            Without<InspectorText>,
            Without<VictoryText>,
            Without<InspectorActionBtnText>,
        ),
    >,
    mut insp_text_q: Query<
        &mut Text,
        (
            With<InspectorText>,
            Without<HudStatsText>,
            Without<ChatLogText>,
            Without<VictoryText>,
            Without<InspectorActionBtnText>,
        ),
    >,
    mut victory_text_q: Query<
        &mut Text,
        (
            With<VictoryText>,
            Without<HudStatsText>,
            Without<ChatLogText>,
            Without<InspectorText>,
            Without<InspectorActionBtnText>,
        ),
    >,
    mut action_btn_text_q: Query<
        &mut Text,
        (
            With<InspectorActionBtnText>,
            Without<HudStatsText>,
            Without<ChatLogText>,
            Without<InspectorText>,
            Without<VictoryText>,
        ),
    >,
    mut collapsible_q: Query<
        (&CollapsiblePanel, &mut Node, &mut Visibility),
        (
            Without<VictoryPanel>,
            Without<TabPowersRow>,
            Without<InspectorActionBtn>,
        ),
    >,
    mut victory_panel_q: Query<
        (&mut Visibility, &mut Node),
        (
            With<VictoryPanel>,
            Without<CollapsiblePanel>,
            Without<TabPowersRow>,
            Without<InspectorActionBtn>,
        ),
    >,
    mut tab_rows_q: Query<
        (&TabPowersRow, &mut Node),
        (
            Without<VictoryPanel>,
            Without<CollapsiblePanel>,
            Without<InspectorActionBtn>,
        ),
    >,
    mut home_btns_q: Query<
        (&UiAction, &mut Visibility, &mut Node, &Children),
        (
            With<InspectorActionBtn>,
            Without<CollapsiblePanel>,
            Without<VictoryPanel>,
            Without<TabPowersRow>,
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

    // Update Villager Chat Log (last 4 one-sentence LLM chats)
    if let Ok(mut text) = chat_log_q.get_single_mut() {
        if chat.log.is_empty() {
            **text = "* Listening to nearby civilians...".to_string();
        } else {
            let lines: Vec<String> = chat
                .log
                .iter()
                .rev()
                .take(4)
                .rev()
                .map(|c| format!("* {} -> {}: \"{}\"", c.speaker, c.listener, c.text))
                .collect();
            **text = lines.join("\n");
        }
    }

    // Update Inspector Panel & all collapsible UI sections
    let has_selection = sandbox.selected_dragon.is_some()
        || sandbox.selected_unit.is_some()
        || sandbox.selected_kingdom.is_some()
        || sandbox.selected_tile.is_some()
        || sandbox.selected_home.is_some();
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

    let residents_in_selected_home: Vec<u32> = sandbox
        .selected_home
        .map(|(hx, hy)| world.units_in_home(hx, hy))
        .unwrap_or_default();

    if show_inspector {
        if let Ok(mut text) = insp_text_q.get_single_mut() {
            let mut out = String::new();
            if let Some(did) = sandbox.selected_dragon {
                if let Some(d) = world.dragons.iter().find(|d| d.id == did) {
                    out.push_str(&format!(
                        "* {} ({} Dragon)\nState: {}\nAge: {}y  |  HP: {:.0}/{:.0}  |  Kills: {}\nPosition: ({:.0}, {:.0})\n",
                        d.name,
                        d.scale.name(),
                        d.state.label(),
                        d.age_years(),
                        d.hp,
                        d.max_hp,
                        d.kills,
                        d.x,
                        d.y
                    ));
                }
            }
            if let Some(uid) = sandbox.selected_unit {
                if let Some(u) = world.units.iter().find(|u| u.id == uid) {
                    let ugx = (u.x as usize).clamp(0, worldbox_core::WORLD_W - 1);
                    let ugy = (u.y as usize).clamp(0, worldbox_core::WORLD_H - 1);
                    let loc = if let Some((hx, hy)) = u.inside_home {
                        let bname = world
                            .custom_house_at(hx, hy)
                            .map(|cs| cs.name.as_str())
                            .unwrap_or_else(|| {
                                world.buildings[hy * worldbox_core::WORLD_W + hx].name()
                            });
                        if u.home_activity.is_empty() {
                            format!("Inside {}", bname)
                        } else {
                            format!("Inside {} - {}", bname, u.home_activity)
                        }
                    } else if u.has_boat && world.tile(ugx, ugy).is_water() {
                        "Sailing on water (Boat)".to_string()
                    } else {
                        "Exploring outside".to_string()
                    };
                    let boat_status = if u.has_boat { "Ready" } else { "None" };
                    out.push_str(&format!(
                        "* {} ({})\nLocation: {}\nAge: {}y  |  HP: {:.0}/{:.0}  |  Kills: {}\nWood: {}  |  Stone: {}  |  Boat: {}\nTraits: {}\n",
                        u.name,
                        u.race.name(),
                        loc,
                        u.age_years(),
                        u.hp,
                        u.max_hp,
                        u.kills,
                        u.wood,
                        u.stone,
                        boat_status,
                        u.traits.summary()
                    ));
                    if let Some(quote) = chat.last_quote_by_unit.get(&u.id) {
                        out.push_str(&format!("Last said: \"{}\"\n", quote));
                    }
                }
            }
            if let Some((hx, hy)) = sandbox.selected_home {
                if let Some(cs) = world.custom_house_at(hx, hy) {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(&format!(
                        "* HOUSE ({},{}): {} (by {})\n* Inside ({} resident{}):",
                        hx,
                        hy,
                        cs.name,
                        cs.creator,
                        residents_in_selected_home.len(),
                        if residents_in_selected_home.len() == 1 { "" } else { "s" }
                    ));
                    if residents_in_selected_home.is_empty() {
                        out.push_str("\n  (Empty - click house again to close roof)");
                    } else {
                        for &rid in &residents_in_selected_home {
                            if let Some(ru) = world.units.iter().find(|u| u.id == rid) {
                                out.push_str(&format!(
                                    "\n  * {} - {}",
                                    ru.name,
                                    if ru.home_activity.is_empty() {
                                        "Resting indoors"
                                    } else {
                                        ru.home_activity
                                    }
                                ));
                            }
                        }
                    }
                    out.push('\n');
                } else {
                    let bkind = world.buildings[hy * worldbox_core::WORLD_W + hx];
                    if bkind.is_enterable() {
                        if !out.is_empty() {
                            out.push('\n');
                        }
                        let bhp = world.building_hp[hy * worldbox_core::WORLD_W + hx];
                        out.push_str(&format!(
                            "* HOME ({},{}): {}  HP {}/{}\n* Inside ({} resident{}):",
                            hx,
                            hy,
                            bkind.name(),
                            bhp,
                            bkind.max_hp(),
                            residents_in_selected_home.len(),
                            if residents_in_selected_home.len() == 1 { "" } else { "s" }
                        ));
                        if residents_in_selected_home.is_empty() {
                            out.push_str("\n  (Empty - click Send Inside Home below)");
                        } else {
                            for &rid in &residents_in_selected_home {
                                if let Some(ru) = world.units.iter().find(|u| u.id == rid) {
                                    out.push_str(&format!(
                                        "\n  * {} - {}",
                                        ru.name,
                                        if ru.home_activity.is_empty() {
                                            "Resting indoors"
                                        } else {
                                            ru.home_activity
                                        }
                                    ));
                                }
                            }
                        }
                        out.push('\n');
                    }
                }
            }
            if let Some(kid) = sandbox.selected_kingdom {
                if let Some(k) = world.kingdom_by_id(kid) {
                    if !out.is_empty() {
                        out.push('\n');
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
                        "* Kingdom: {} ({}s)\nPop: {}  |  Tech Lv.{}  |  Crafted: {}\nTerritory: {} tiles ({:.1}% of map)\nAtk Bldgs: {}  |  Def Bldgs: {}\nLLM Plan: {}\nFood {:.0} | Wood {:.0} | Stone {:.0}\nCoal {:.0} | Iron {:.0} | Gold {:.0}\nDiplomacy: {}",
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
                        war_status
                    ));
                }
            }
            if let Some((tx, ty)) = sandbox.selected_tile {
                if sandbox.selected_home != Some((tx, ty)) {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    let t = world.tile(tx, ty);
                    out.push_str(&format!("* Block ({},{}): {}", tx, ty, t.name()));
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
            }
            **text = out;
        }
    }

    // Update Inspector Home Action Buttons (Inspect Resident / Send Inside / Close Home View)
    let first_resident_name: Option<String> = residents_in_selected_home
        .first()
        .and_then(|&rid| world.units.iter().find(|u| u.id == rid))
        .map(|u| u.name.clone());
    let selected_unit_inside = sandbox
        .selected_unit
        .and_then(|uid| world.units.iter().find(|u| u.id == uid))
        .and_then(|u| u.inside_home)
        .is_some();
    let has_any_home = sandbox.selected_home.is_some()
        || sandbox
            .selected_unit
            .and_then(|uid| world.find_nearest_home_for_unit(uid))
            .is_some();

    for (&action, mut vis, mut node, children) in home_btns_q.iter_mut() {
        let (visible, label): (bool, String) = match action {
            UiAction::InspectResidentInHome => {
                if let Some(ref name) = first_resident_name {
                    (true, format!("* Inspect {} (Inside)", name))
                } else {
                    (false, String::new())
                }
            }
            UiAction::ToggleUnitInsideHome => {
                if selected_unit_inside {
                    (true, "* Step Outside".to_string())
                } else if show_inspector && has_any_home && !world.units.is_empty() {
                    (true, "* Send Inside Home".to_string())
                } else {
                    (false, String::new())
                }
            }
            UiAction::CloseHomeCutaway => {
                (sandbox.selected_home.is_some(), "* Close Home View".to_string())
            }
            _ => (false, String::new()),
        };

        node.display = if visible && show_inspector {
            Display::Flex
        } else {
            Display::None
        };
        *vis = if visible && show_inspector {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if visible {
            for &child in children.iter() {
                if let Ok(mut bt) = action_btn_text_q.get_mut(child) {
                    **bt = label.clone();
                }
            }
        }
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
            UiAction::InspectResidentInHome
            | UiAction::ToggleUnitInsideHome
            | UiAction::CloseHomeCutaway => false,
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
    mut q: Query<&mut Text, With<ZoomPercentText>>,
) {
    if let Ok(mut t) = q.get_single_mut() {
        let pct = (100.0 / sandbox.zoom_scale.max(0.05)).round() as u32;
        **t = format!("{}%", pct);
    }
}

fn item_kind_art(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::WoodenSword
        | ItemKind::StoneSword
        | ItemKind::IronSword
        | ItemKind::DiamondSword => ART_SWORD,
        ItemKind::Bow => ART_BOW,
        ItemKind::WoodenPickaxe | ItemKind::IronPickaxe | ItemKind::DiamondPickaxe => ART_PICKAXE,
        ItemKind::Shield => ART_SHIELD,
        ItemKind::LeatherArmor | ItemKind::IronArmor | ItemKind::DiamondArmor => ART_ARMOR,
        ItemKind::Torch => ART_TORCH,
        ItemKind::Bread | ItemKind::GoldenApple => ART_APPLE,
        _ => ART_FALLBACK_ITEM,
    }
}

/// Populates the Inspector's Minecraft-style HAND (1x1) + INVENTORY (4x4) visual grid for the
/// selected unit, supporting click-and-hold drag-and-drop between slots and live cloud equip sync.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_minecraft_inventory(
    mut sandbox: ResMut<SandboxRes>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    mut images: ResMut<Assets<Image>>,
    mut inv_ui: ResMut<InventoryUiRes>,
    mut panel_q: Query<&mut Node, (With<MinecraftInvPanel>, Without<DragCursorIcon>)>,
    mut slot_q: Query<(&MinecraftInvSlot, &Interaction, &mut BorderColor)>,
    mut icon_q: Query<
        (&MinecraftInvSlotIcon, &mut ImageNode, &mut Visibility),
        Without<DragCursorIcon>,
    >,
    mut qty_q: Query<(&MinecraftInvSlotQty, &mut Text), Without<MinecraftInvCaption>>,
    mut cap_q: Query<&mut Text, With<MinecraftInvCaption>>,
    mut drag_q: Query<
        (&mut Node, &mut ImageNode, &mut Visibility),
        (With<DragCursorIcon>, Without<MinecraftInvPanel>),
    >,
) {
    let selected_uid = sandbox.selected_unit;
    let unit_idx = selected_uid
        .and_then(|uid| sandbox.world.units.iter().position(|u| u.id == uid));

    let Ok(mut panel_node) = panel_q.get_single_mut() else {
        return;
    };

    let Some(ui_idx) = unit_idx else {
        panel_node.display = Display::None;
        inv_ui.dragging_from = None;
        inv_ui.dragging_key = None;
        if let Ok((_, _, mut dvis)) = drag_q.get_single_mut() {
            *dvis = Visibility::Hidden;
        }
        return;
    };
    panel_node.display = Display::Flex;

    let uid = sandbox.world.units[ui_idx].id;
    if inv_ui.unit_id != Some(uid) {
        inv_ui.unit_id = Some(uid);
        inv_ui.inv_slots = std::array::from_fn(|_| None);
        inv_ui.dragging_from = None;
        inv_ui.dragging_key = None;
        inv_ui.selected_slot = HAND_SLOT_IDX;
    }

    #[derive(Clone)]
    struct SlotEntry {
        key: String,
        name: String,
        category: String,
        description: String,
        qty: u16,
        art: String,
        custom_id: Option<u32>,
    }

    let u = &sandbox.world.units[ui_idx];
    let mut catalog: HashMap<String, SlotEntry> = HashMap::new();
    let mut ordered_keys: Vec<String> = Vec::new();
    let mut add_entry = |entry: SlotEntry| {
        ordered_keys.push(entry.key.clone());
        catalog.insert(entry.key.clone(), entry);
    };

    if u.wood > 0 {
        add_entry(SlotEntry {
            key: "wood".to_string(),
            name: "Wood".to_string(),
            category: "resource".to_string(),
            description: "Chopped timber".to_string(),
            qty: u.wood as u16,
            art: ART_WOOD.to_string(),
            custom_id: None,
        });
    }
    if u.stone > 0 {
        add_entry(SlotEntry {
            key: "stone".to_string(),
            name: "Stone".to_string(),
            category: "resource".to_string(),
            description: "Mined stone".to_string(),
            qty: u.stone as u16,
            art: ART_STONE.to_string(),
            custom_id: None,
        });
    }
    if u.has_boat {
        add_entry(SlotEntry {
            key: "boat".to_string(),
            name: "Wooden Boat".to_string(),
            category: "vehicle".to_string(),
            description: "Sails across shallow & deep water".to_string(),
            qty: 1,
            art: ART_BOAT.to_string(),
            custom_id: None,
        });
    }
    for opt in [
        u.inventory.weapon,
        u.inventory.armor,
        u.inventory.tool,
        u.inventory.offhand,
        u.inventory.utility,
        u.inventory.consumable,
    ] {
        if let Some(kind) = opt {
            add_entry(SlotEntry {
                key: format!("gear:{}", kind.name()),
                name: kind.name().to_string(),
                category: "gear".to_string(),
                description: "Equipped survival gear".to_string(),
                qty: 1,
                art: item_kind_art(kind).to_string(),
                custom_id: None,
            });
        }
    }
    for ci in &u.custom_items {
        add_entry(SlotEntry {
            key: format!("custom:{}", ci.id),
            name: ci.name.clone(),
            category: ci.category.clone(),
            description: ci.description.clone(),
            qty: ci.qty,
            art: ci.art.clone(),
            custom_id: Some(ci.id),
        });
    }

    let mut hand_key: Option<String> = u
        .held_item_id
        .map(|hid| format!("custom:{}", hid))
        .filter(|k| catalog.contains_key(k));

    // Reconcile inv_slots[0..16]: remove missing or hand-equipped keys, place newly acquired items in first free slot
    for slot in &mut inv_ui.inv_slots {
        if let Some(k) = slot {
            if !catalog.contains_key(k) || hand_key.as_deref() == Some(k.as_str()) {
                *slot = None;
            }
        }
    }
    for k in &ordered_keys {
        if hand_key.as_deref() == Some(k.as_str()) {
            continue;
        }
        let already = inv_ui.inv_slots.iter().any(|s| s.as_deref() == Some(k.as_str()));
        if !already {
            if let Some(empty) = inv_ui.inv_slots.iter_mut().find(|s| s.is_none()) {
                *empty = Some(k.clone());
            }
        }
    }

    // Detect currently hovered slot (0..=16)
    let mut hovered_slot: Option<usize> = None;
    for (slot, interaction, _) in slot_q.iter() {
        if matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            hovered_slot = Some(slot.0);
        }
    }

    let slot_key_at = |idx: usize, inv_slots: &[Option<String>; 16], hk: &Option<String>| -> Option<String> {
        if idx == HAND_SLOT_IDX {
            hk.clone()
        } else {
            inv_slots.get(idx).and_then(|s| s.clone())
        }
    };

    // Start click-and-hold drag on left mouse press over a filled slot
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(src) = hovered_slot {
            inv_ui.selected_slot = src;
            if let Some(k) = slot_key_at(src, &inv_ui.inv_slots, &hand_key) {
                inv_ui.dragging_from = Some(src);
                inv_ui.dragging_key = Some(k);
            }
        }
    }

    // Complete drop / swap on left mouse release
    if mouse.just_released(MouseButton::Left) {
        if let (Some(src), Some(drag_k)) = (inv_ui.dragging_from.take(), inv_ui.dragging_key.take())
        {
            if let Some(dst) = hovered_slot {
                if dst != src {
                    if src < 16 && dst < 16 {
                        // Move or swap inside 4x4 INVENTORY
                        inv_ui.inv_slots.swap(src, dst);
                        inv_ui.selected_slot = dst;
                    } else if src < 16 && dst == HAND_SLOT_IDX {
                        // Drag from INVENTORY -> HAND (1x1)
                        if let Some(entry) = catalog.get(&drag_k) {
                            if let Some(cid) = entry.custom_id {
                                let prev_hand = hand_key.take();
                                inv_ui.inv_slots[src] = prev_hand;
                                hand_key = Some(drag_k.clone());
                                sandbox.world.units[ui_idx].held_item_id = Some(cid);
                                crate::persist::send_auth_equip(uid, &entry.name);
                                inv_ui.selected_slot = HAND_SLOT_IDX;
                            }
                        }
                    } else if src == HAND_SLOT_IDX && dst < 16 {
                        // Drag from HAND (1x1) -> INVENTORY
                        let dst_key = inv_ui.inv_slots[dst].clone();
                        if let Some(dk) = dst_key {
                            if let Some(dst_entry) = catalog.get(&dk) {
                                if let Some(dst_cid) = dst_entry.custom_id {
                                    // Swap HAND item with target custom item in inventory
                                    inv_ui.inv_slots[dst] = Some(drag_k.clone());
                                    hand_key = Some(dk);
                                    sandbox.world.units[ui_idx].held_item_id = Some(dst_cid);
                                    crate::persist::send_auth_equip(uid, &dst_entry.name);
                                    inv_ui.selected_slot = dst;
                                }
                            }
                        } else {
                            // Drop HAND item into empty inventory slot (unequip)
                            inv_ui.inv_slots[dst] = Some(drag_k.clone());
                            hand_key = None;
                            sandbox.world.units[ui_idx].held_item_id = None;
                            crate::persist::send_auth_equip(uid, "");
                            inv_ui.selected_slot = dst;
                        }
                    }
                }
            }
        }
    }

    // Update floating DragCursorIcon while holding mouse button
    if let Ok((mut dnode, mut dimg, mut dvis)) = drag_q.get_single_mut() {
        if let Some(ref dk) = inv_ui.dragging_key {
            if let Some(entry) = catalog.get(dk) {
                let handle = if let Some(h) = inv_ui.icon_cache.get(&entry.art) {
                    Some(h.clone())
                } else if let Some(h) =
                    crate::buildings::pixel_art_to_image(&mut images, &entry.art, MAX_ITEM_ART_DIM)
                {
                    inv_ui.icon_cache.insert(entry.art.clone(), h.clone());
                    Some(h)
                } else {
                    None
                };
                if let Some(h) = handle {
                    dimg.image = h;
                    if let Ok(win) = windows.get_single() {
                        if let Some(pos) = win.cursor_position() {
                            dnode.left = Val::Px(pos.x - 17.0);
                            dnode.top = Val::Px(pos.y - 17.0);
                        }
                    }
                    *dvis = Visibility::Visible;
                } else {
                    *dvis = Visibility::Hidden;
                }
            } else {
                *dvis = Visibility::Hidden;
            }
        } else {
            *dvis = Visibility::Hidden;
        }
    }

    let active_idx = hovered_slot.unwrap_or(inv_ui.selected_slot);

    for (slot, interaction, mut border) in slot_q.iter_mut() {
        let is_hand = slot.0 == HAND_SLOT_IDX;
        let is_hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        let is_selected = slot.0 == active_idx;
        border.0 = if is_hovered {
            MC_SLOT_ACTIVE_BORDER
        } else if is_hand {
            Color::srgb(0.32, 0.90, 0.56)
        } else if is_selected {
            BORDER_HOVER
        } else {
            MC_SLOT_BORDER
        };
    }

    for (icon_slot, mut img_node, mut vis) in icon_q.iter_mut() {
        let lifted = inv_ui.dragging_from == Some(icon_slot.0);
        let key_opt = slot_key_at(icon_slot.0, &inv_ui.inv_slots, &hand_key);
        if !lifted {
            if let Some(entry) = key_opt.as_deref().and_then(|k| catalog.get(k)) {
                let handle = if let Some(h) = inv_ui.icon_cache.get(&entry.art) {
                    h.clone()
                } else if let Some(h) = crate::buildings::pixel_art_to_image(
                    &mut images,
                    &entry.art,
                    MAX_ITEM_ART_DIM,
                ) {
                    inv_ui.icon_cache.insert(entry.art.clone(), h.clone());
                    h
                } else if let Some(h) = crate::buildings::pixel_art_to_image(
                    &mut images,
                    ART_FALLBACK_ITEM,
                    MAX_ITEM_ART_DIM,
                ) {
                    inv_ui.icon_cache.insert(entry.art.clone(), h.clone());
                    h
                } else {
                    continue;
                };
                img_node.image = handle;
                *vis = Visibility::Inherited;
                continue;
            }
        }
        *vis = Visibility::Hidden;
    }

    for (qty_slot, mut txt) in qty_q.iter_mut() {
        let lifted = inv_ui.dragging_from == Some(qty_slot.0);
        let key_opt = slot_key_at(qty_slot.0, &inv_ui.inv_slots, &hand_key);
        if !lifted {
            if let Some(entry) = key_opt.as_deref().and_then(|k| catalog.get(k)) {
                **txt = if entry.qty > 1 {
                    entry.qty.to_string()
                } else {
                    String::new()
                };
                continue;
            }
        }
        **txt = String::new();
    }

    if let Ok(mut cap) = cap_q.get_single_mut() {
        let active_key = slot_key_at(active_idx, &inv_ui.inv_slots, &hand_key);
        if let Some(entry) = active_key.as_deref().and_then(|k| catalog.get(k)) {
            let prefix = if active_idx == HAND_SLOT_IDX {
                "[HAND] "
            } else {
                ""
            };
            if entry.description.is_empty() {
                **cap = format!("{}{} ({}) x{}", prefix, entry.name, entry.category, entry.qty);
            } else {
                **cap = format!("{}{} — {}", prefix, entry.name, entry.description);
            }
        } else if catalog.is_empty() {
            **cap = "Empty — drag items between Hand (1x1) and Inventory (4x4)".to_string();
        } else {
            **cap = "Click & drag items between Hand (1x1) and Inventory (4x4)".to_string();
        }
    }
}
