// Copyright (c) 2024, Owen Bulka
// All rights reserved.
// This source code is licensed under the BSD-style license found in the
// LICENSE file in the root directory of this source tree.

use std::{collections::BTreeMap, fmt::Debug, str::FromStr};

use iced;
use macro_rules_attribute::derive;
use strum::IntoEnumIterator;

use damascus::{Enumerator, data_types::ExpressionData};

use crate::{
    EnumTraits,
    app::Context,
    icons::Icons,
    widgets::{Widget, style::Style, tab_bar::TabBar},
};

pub mod pane;
pub mod tabs;

use pane::{Pane, PaneMessage};
use tabs::{Tab, TabMessage, Tabs};

#[derive(Debug, Clone)]
pub enum PanelMessage {
    Split(iced::widget::pane_grid::Axis, iced::widget::pane_grid::Pane),
    SplitFocused(iced::widget::pane_grid::Axis),
    FocusAdjacent(iced::widget::pane_grid::Direction),
    Clicked(iced::widget::pane_grid::Pane),
    Dragged(iced::widget::pane_grid::DragEvent),
    Resized(iced::widget::pane_grid::ResizeEvent),
    Maximize(iced::widget::pane_grid::Pane),
    Restore,
    Close(iced::widget::pane_grid::Pane),
    CloseFocused,
    Detach(iced::widget::pane_grid::Pane),
    FocusChanged,
    Pane(iced::widget::pane_grid::Pane, PaneMessage),
}

#[derive(Default, EnumTraits!)]
pub enum PanelAxis {
    #[default]
    Horizontal,
    Vertical,
}

impl From<iced::widget::pane_grid::Axis> for PanelAxis {
    fn from(axis: iced::widget::pane_grid::Axis) -> Self {
        match axis {
            iced::widget::pane_grid::Axis::Horizontal => Self::Horizontal,
            iced::widget::pane_grid::Axis::Vertical => Self::Vertical,
        }
    }
}

impl From<PanelAxis> for iced::widget::pane_grid::Axis {
    fn from(axis: PanelAxis) -> Self {
        match axis {
            PanelAxis::Horizontal => Self::Horizontal,
            PanelAxis::Vertical => Self::Vertical,
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(bound = "T: Clone + Debug + Default + for<'a> serde::Deserialize<'a> + serde::Serialize")]
pub enum PanelContext<T>
where
    T: Clone + Debug + Default + for<'a> serde::Deserialize<'a> + serde::Serialize,
{
    Split {
        axis: PanelAxis,
        ratio: f32,
        a: Box<PanelContext<T>>,
        b: Box<PanelContext<T>>,
    },
    Pane(T),
}

impl<T> PanelContext<T>
where
    T: Clone + Debug + Default + for<'de> serde::Deserialize<'de> + serde::Serialize,
{
    pub fn from_node(
        node: &iced::widget::pane_grid::Node,
        panes: &BTreeMap<iced::widget::pane_grid::Pane, T>,
    ) -> Self {
        match node {
            iced::widget::pane_grid::Node::Split {
                id: _,
                axis,
                ratio,
                a,
                b,
            } => Self::Split {
                axis: (*axis).into(),
                ratio: *ratio,
                a: Box::new(Self::from_node(a, panes)),
                b: Box::new(Self::from_node(b, panes)),
            },
            iced::widget::pane_grid::Node::Pane(pane) => match panes.get(&pane) {
                Some(state) => Self::Pane(state.clone()),
                None => Self::Pane(T::default()),
            },
        }
    }
}

impl<T> From<PanelContext<T>> for iced::widget::pane_grid::Configuration<T>
where
    T: Clone + Debug + Default + for<'de> serde::Deserialize<'de> + serde::Serialize,
{
    fn from(panel_context: PanelContext<T>) -> Self {
        match panel_context {
            PanelContext::Split { axis, ratio, a, b } => Self::Split {
                axis: axis.into(),
                ratio: ratio,
                a: Box::new((*a).into()),
                b: Box::new((*b).into()),
            },
            PanelContext::Pane(state) => Self::Pane(state),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Panel {
    pub focus: Option<iced::widget::pane_grid::Pane>,
    pub panes: iced::widget::pane_grid::State<Pane>,
}

impl serde::Serialize for Panel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_context().serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Panel {
    fn deserialize<D>(deserializer: D) -> Result<Panel, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match PanelContext::deserialize(deserializer) {
            Ok(context) => Ok(Self::from_context(context)),
            Err(error) => Err(error),
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Panel::new()
    }
}

impl Panel {
    pub fn as_context(&self) -> PanelContext<Pane> {
        PanelContext::from_node(self.panes.layout(), &self.panes.panes)
    }

    pub fn from_context(context: PanelContext<Pane>) -> Self {
        Self {
            focus: None,
            panes: iced::widget::pane_grid::State::with_configuration(
                <PanelContext<Pane> as Into<iced::widget::pane_grid::Configuration<Pane>>>::into(
                    context,
                ),
            ),
        }
    }

    pub fn close_pane(
        &mut self,
        context: &mut Context,
        pane_id: iced::widget::pane_grid::Pane,
    ) -> iced::Task<PanelMessage> {
        let tasks: iced::Task<PanelMessage> = iced::Task::batch(
            self.panes
                .get_mut(pane_id)
                .iter_mut()
                .flat_map(|pane| pane.tabs.iter_mut())
                .map(|tab| {
                    tab.closed(context)
                        .map(move |message| PanelMessage::Pane(pane_id, message.into()))
                }),
        );

        if let Some((_, sibling)) = self.panes.close(pane_id) {
            self.focus = Some(sibling);
        }

        tasks
    }

    fn view_controls<'a>(
        style: &'a Style,
        pane: iced::widget::pane_grid::Pane,
        total_panes: usize,
        is_maximized: bool,
    ) -> iced::Element<'a, PanelMessage> {
        iced::widget::row![
            style.tooltip(
                style
                    .horizontal_split_button()
                    .on_press(PanelMessage::Split(
                        iced::widget::pane_grid::Axis::Horizontal,
                        pane,
                    )),
                "Split pane horizontally",
            ),
            style.tooltip(
                style.vertical_split_button().on_press(PanelMessage::Split(
                    iced::widget::pane_grid::Axis::Vertical,
                    pane,
                )),
                "Split pane vertically",
            ),
            if total_panes > 1 {
                Some(iced::widget::row![
                    style.tooltip(
                        style
                            .maximize_button(is_maximized)
                            .on_press(if is_maximized {
                                PanelMessage::Restore
                            } else {
                                PanelMessage::Maximize(pane)
                            }),
                        if is_maximized {
                            "Exit full screen"
                        } else {
                            "Enter full screen"
                        },
                    ),
                    style.tooltip(
                        style.detach_button().on_press(PanelMessage::Detach(pane)),
                        "Detach pane into new window",
                    ),
                    style.tooltip(
                        style.close_button().on_press(PanelMessage::Close(pane)),
                        "Close pane",
                    ),
                ])
            } else {
                None
            },
        ]
        .spacing(style.spacing.value())
        .into()
    }
}

impl Widget<PanelMessage> for Panel {
    fn new() -> Self {
        let (panes, pane) = iced::widget::pane_grid::State::new(Pane::default());

        Self {
            focus: Some(pane),
            panes,
        }
    }

    fn update(&mut self, context: &mut Context, message: PanelMessage) -> iced::Task<PanelMessage> {
        match message {
            PanelMessage::Split(axis, pane) => {
                let result = self.panes.split(axis, pane, Pane::default());

                if let Some((pane, _)) = result {
                    self.focus = Some(pane);
                    iced::Task::done(PanelMessage::FocusChanged)
                } else {
                    iced::Task::none()
                }
            }
            PanelMessage::SplitFocused(axis) => {
                if let Some(pane) = self.focus {
                    let result = self.panes.split(axis, pane, Pane::default());

                    if let Some((pane, _)) = result {
                        self.focus = Some(pane);
                        iced::Task::done(PanelMessage::FocusChanged)
                    } else {
                        iced::Task::none()
                    }
                } else {
                    iced::Task::none()
                }
            }
            PanelMessage::FocusAdjacent(direction) => {
                if let Some(pane) = self.focus
                    && let Some(adjacent) = self.panes.adjacent(pane, direction)
                {
                    self.focus = Some(adjacent);
                    iced::Task::done(PanelMessage::FocusChanged)
                } else {
                    iced::Task::none()
                }
            }
            PanelMessage::Clicked(pane) => {
                self.focus = Some(pane);

                iced::Task::done(PanelMessage::FocusChanged)
            }
            PanelMessage::Resized(iced::widget::pane_grid::ResizeEvent { split, ratio }) => {
                self.panes.resize(split, ratio);

                iced::Task::none()
            }
            PanelMessage::Dragged(iced::widget::pane_grid::DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target);

                iced::Task::none()
            }
            PanelMessage::Dragged(_drag_event) => iced::Task::none(),
            PanelMessage::Maximize(pane) => {
                self.panes.maximize(pane);

                iced::Task::none()
            }
            PanelMessage::Restore => {
                self.panes.restore();

                iced::Task::none()
            }
            PanelMessage::Close(pane_id) => self.close_pane(context, pane_id),
            PanelMessage::CloseFocused => {
                if let Some(pane_id) = self.focus {
                    self.close_pane(context, pane_id)
                } else {
                    iced::Task::none()
                }
            }
            PanelMessage::FocusChanged => {
                if let Some(pane) = self.focus
                    && let Some(pane_widget) = self.panes.get_mut(pane)
                    && let Some(tab) = pane_widget.active_tab_mut()
                    && let Tab::Properties(properties) = tab
                {
                    if let Some(properties_id) = properties.id()
                        && let Ok(mut node_graph) = context.node_graph.lock()
                    {
                        node_graph.active_properties = Some(*properties_id);
                    } else {
                        properties.create_properties(context);
                    }
                }
                iced::Task::none()
            }
            PanelMessage::Detach(pane_id) => {
                self.panes.close(pane_id);
                if let Some(focused_pane) = self.focus
                    && focused_pane == pane_id
                {
                    self.focus = None;
                    iced::Task::done(PanelMessage::FocusChanged)
                } else {
                    iced::Task::none()
                }
            }
            PanelMessage::Pane(pane_id, pane_message) => {
                if let Some(pane_widget) = self.panes.get_mut(pane_id) {
                    pane_widget
                        .update(context, pane_message)
                        .map(move |pane_message| PanelMessage::Pane(pane_id, pane_message))
                } else {
                    iced::Task::none()
                }
            }
        }
    }

    fn view<'a>(
        &'a self,
        window_id: iced::window::Id,
        style: &'a Style,
    ) -> iced::Element<'a, PanelMessage> {
        let focus = self.focus;
        let total_panes = self.panes.len();

        let pane_grid = iced::widget::PaneGrid::new(&self.panes, |id, pane, is_maximized| {
            let is_focused = focus == Some(id);

            let title_bar = iced::widget::pane_grid::TitleBar::new(
                iced::widget::row![
                    style.tooltip(
                        style.dropdown_menu(
                            Tabs::iter()
                                .map(|variant| variant.variant_pascal_label())
                                .collect::<Vec<String>>(),
                            String::new(),
                            Some(Icons::Plus.as_core_svg()),
                            move |option| -> PanelMessage {
                                PanelMessage::Pane(id, TabMessage::from_str(&option).into())
                            },
                            false,
                        ),
                        "New tab"
                    ),
                    pane.tabs
                        .iter()
                        .fold(
                            TabBar::new(move |tab_index| {
                                PanelMessage::Pane(id, TabMessage::Selected(tab_index).into())
                            }),
                            |tab_bar, tab| {
                                let tab_count = tab_bar.size();
                                tab_bar.push(
                                    tab_count,
                                    match tab {
                                        Tab::Viewport(viewport) => viewport.label(),
                                        Tab::Properties(properties) => properties.label(),
                                        _ => tab.as_tabs().variant_pascal_label(),
                                    },
                                )
                            },
                        )
                        .set_active_tab(&pane.active_tab)
                        .on_close(move |tab_index| {
                            PanelMessage::Pane(id, TabMessage::Closed(tab_index).into())
                        })
                        .tab_width(iced::Length::Shrink)
                        .width(iced::Length::Shrink)
                        .spacing(style.spacing.value())
                        .padding(style.padding.value())
                        .text_size(style.text_size.value())
                        .minimum_height(style.icon_size() as f32)
                        .close_size(style.text_size.value() * 0.69),
                ]
                .spacing(style.spacing.value()),
            )
            .controls(iced::widget::pane_grid::Controls::dynamic(
                Self::view_controls(style, id, total_panes, is_maximized),
                style.close_button().on_press_maybe(if total_panes > 1 {
                    Some(PanelMessage::Close(id))
                } else {
                    None
                }),
            ))
            .padding(iced::Padding {
                top: style.border_width.value() + style.padding.value(),
                right: style.border_width.value() + style.padding.value(),
                bottom: style.border_width.value(),
                left: style.border_width.value() + style.padding.value(),
            })
            .style(move |_theme| {
                if is_focused {
                    style.title_bar_focused()
                } else {
                    style.title_bar()
                }
            });

            iced::widget::pane_grid::Content::new(iced::widget::responsive(move |_size| {
                pane.view(window_id, style)
                    .map(move |pane_message| PanelMessage::Pane(id, pane_message))
            }))
            .title_bar(title_bar)
            .style(move |_theme| {
                if is_focused {
                    style.pane_focused()
                } else {
                    style.pane()
                }
            })
        })
        .width(iced::Fill)
        .height(iced::Fill)
        .spacing(style.spacing.value())
        .on_click(PanelMessage::Clicked)
        .on_drag(PanelMessage::Dragged)
        .on_resize(style.leeway.value(), PanelMessage::Resized);

        iced::widget::container(pane_grid).into()
    }
}
