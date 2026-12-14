mod charts;
mod model;

use charts::{
    draw_habit_completion_progress_bar_cell, draw_habit_day_completion_checkbox_cell,
    draw_overall_completion_donut_panel, draw_vertical_bar_chart_panel,
    draw_wellness_trend_line_chart_panel,
};
use eframe::egui::{self, Align2, Color32, FontId, Margin, Pos2, Rect, Rounding, Stroke, Vec2};
use model::{
    calculate_average_recorded_wellness_score, calculate_daily_habit_completion_ratios,
    calculate_monthly_overall_completion_summary, calculate_single_habit_monthly_statistics,
    calculate_weekly_habit_completion_ratios, count_days_in_calendar_month,
    get_current_calendar_year_and_month, select_contrasting_text_color, ColorThemePalette,
    HabitTrackerStorage, MONTH_DISPLAY_NAMES,
};

const PANEL_SEPARATOR_GAP: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditableThemeColorRole {
    PrimaryAccent,
    PanelSurface,
    SeparatorNeutral,
}

struct HabitTrackerApplication {
    storage: HabitTrackerStorage,
    selected_year: i32,
    selected_month: u32,
    new_habit_input_text: String,
    editing_habit_row_index: Option<usize>,
    editing_habit_title_buffer: String,
    active_theme_color_role: Option<EditableThemeColorRole>,
    color_picker_popup_position: Pos2,
    is_month_selector_dropdown_open: bool,
    month_selector_dropdown_position: Pos2,
    month_selector_dropdown_width: f32,
}

impl HabitTrackerApplication {
    fn initialize_application(creation_context: &eframe::CreationContext<'_>) -> Self {
        let (current_year, current_month) = get_current_calendar_year_and_month();
        let mut storage = HabitTrackerStorage::load_from_disk_or_default();
        let selected_year = storage.last_selected_year.unwrap_or(current_year);
        let selected_month = storage
            .last_selected_month
            .filter(|&month_number| (1..=12).contains(&month_number))
            .unwrap_or(current_month);
        storage.last_selected_year = Some(selected_year);
        storage.last_selected_month = Some(selected_month);
        storage.get_or_create_month_record(selected_year, selected_month);
        apply_theme_visuals_to_context(&creation_context.egui_ctx, &storage.color_theme_palette);
        Self {
            storage,
            selected_year,
            selected_month,
            new_habit_input_text: String::new(),
            editing_habit_row_index: None,
            editing_habit_title_buffer: String::new(),
            active_theme_color_role: None,
            color_picker_popup_position: Pos2::new(16.0, 210.0),
            is_month_selector_dropdown_open: false,
            month_selector_dropdown_position: Pos2::new(16.0, 140.0),
            month_selector_dropdown_width: 120.0,
        }
    }

    fn select_calendar_year_and_month(&mut self, year: i32, month: u32) {
        self.selected_year = year;
        self.selected_month = month;
        self.storage.last_selected_year = Some(year);
        self.storage.last_selected_month = Some(month);
        self.storage.get_or_create_month_record(year, month);
        self.storage.save_to_disk();
    }

    fn render_top_summary_dashboard(
        &mut self,
        ui: &mut egui::Ui,
        day_count: usize,
        left_column_width: f32,
        middle_section_width: f32,
        right_column_width: f32,
        top_section_height: f32,
    ) {
        let theme_palette = self.storage.color_theme_palette;
        let primary_accent_color = theme_palette.primary_accent_color();
        let panel_surface_color = theme_palette.panel_surface_color();
        let separator_neutral_color = theme_palette.separator_neutral_color();

        let month_record_snapshot = self
            .storage
            .get_or_create_month_record(self.selected_year, self.selected_month)
            .clone();
        let daily_completion_ratios =
            calculate_daily_habit_completion_ratios(&month_record_snapshot, day_count);
        let daily_axis_labels: Vec<String> =
            (1..=day_count).map(|day_number| day_number.to_string()).collect();

        let weekly_completion_entries =
            calculate_weekly_habit_completion_ratios(&month_record_snapshot, day_count);
        let weekly_axis_labels: Vec<String> = weekly_completion_entries
            .iter()
            .map(|(week_label, _)| week_label.clone())
            .collect();
        let weekly_completion_ratios: Vec<f32> = weekly_completion_entries
            .iter()
            .map(|(_, completion_ratio)| *completion_ratio)
            .collect();

        let (total_goal_checks, total_completed_checks, remaining_checks, overall_completion_ratio) =
            calculate_monthly_overall_completion_summary(&month_record_snapshot, day_count);

        let daily_chart_width = ((middle_section_width - PANEL_SEPARATOR_GAP) * 0.62).floor();
        let weekly_chart_width =
            (middle_section_width - PANEL_SEPARATOR_GAP - daily_chart_width).max(120.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(PANEL_SEPARATOR_GAP, 0.0);

            egui::Frame::none()
                .fill(panel_surface_color)
                .stroke(Stroke::NONE)
                .rounding(Rounding::ZERO)
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(left_column_width, top_section_height));
                    ui.set_max_size(Vec2::new(left_column_width, top_section_height));
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        let (app_title_rect, _) = ui.allocate_exact_size(
                            Vec2::new(left_column_width, 32.0),
                            egui::Sense::hover(),
                        );
                        ui.painter()
                            .rect_filled(app_title_rect, Rounding::ZERO, primary_accent_color);
                        ui.painter().text(
                            app_title_rect.center(),
                            Align2::CENTER_CENTER,
                            "Just Habits in Pure Rust",
                            FontId::proportional(13.0),
                            select_contrasting_text_color(primary_accent_color),
                        );

                        let (settings_banner_rect, _) = ui.allocate_exact_size(
                            Vec2::new(left_column_width, 22.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            settings_banner_rect,
                            Rounding::ZERO,
                            separator_neutral_color,
                        );
                        ui.painter().text(
                            settings_banner_rect.center(),
                            Align2::CENTER_CENTER,
                            "CALENDAR SETTINGS",
                            FontId::proportional(10.5),
                            select_contrasting_text_color(separator_neutral_color),
                        );

                        let horizontal_padding = 10.0;
                        let controls_inner_width =
                            (left_column_width - horizontal_padding * 2.0).max(120.0);
                        let step_button_width = 32.0;
                        let control_row_height = 28.0;
                        let control_gap = 4.0;
                        let center_display_width = (controls_inner_width
                            - step_button_width * 2.0
                            - control_gap * 2.0)
                            .max(60.0);

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.add_space(horizontal_padding);
                            if draw_flat_contrasting_button(
                                ui,
                                "<",
                                Vec2::new(step_button_width, control_row_height),
                                15.0,
                                &theme_palette,
                            ) {
                                self.select_calendar_year_and_month(
                                    self.selected_year - 1,
                                    self.selected_month,
                                );
                            }
                            ui.add_space(control_gap);
                            let (year_display_rect, _) = ui.allocate_exact_size(
                                Vec2::new(center_display_width, control_row_height),
                                egui::Sense::hover(),
                            );
                            ui.painter().text(
                                year_display_rect.center(),
                                Align2::CENTER_CENTER,
                                self.selected_year.to_string(),
                                FontId::proportional(17.5),
                                select_contrasting_text_color(panel_surface_color),
                            );
                            ui.add_space(control_gap);
                            if draw_flat_contrasting_button(
                                ui,
                                ">",
                                Vec2::new(step_button_width, control_row_height),
                                15.0,
                                &theme_palette,
                            ) {
                                self.select_calendar_year_and_month(
                                    self.selected_year + 1,
                                    self.selected_month,
                                );
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.add_space(horizontal_padding);
                            if draw_flat_contrasting_button(
                                ui,
                                "<",
                                Vec2::new(step_button_width, control_row_height),
                                15.0,
                                &theme_palette,
                            ) {
                                let (previous_year, previous_month) = if self.selected_month == 1 {
                                    (self.selected_year - 1, 12)
                                } else {
                                    (self.selected_year, self.selected_month - 1)
                                };
                                self.select_calendar_year_and_month(previous_year, previous_month);
                            }
                            ui.add_space(control_gap);

                            let (month_button_rect, month_button_response) = ui.allocate_exact_size(
                                Vec2::new(center_display_width, control_row_height),
                                egui::Sense::click(),
                            );
                            let month_button_fill =
                                if self.is_month_selector_dropdown_open
                                    || month_button_response.hovered()
                                {
                                    primary_accent_color
                                } else {
                                    separator_neutral_color
                                };
                            ui.painter().rect_filled(
                                month_button_rect,
                                Rounding::ZERO,
                                month_button_fill,
                            );
                            let selected_month_name =
                                MONTH_DISPLAY_NAMES[(self.selected_month - 1) as usize];
                            ui.painter().text(
                                month_button_rect.center(),
                                Align2::CENTER_CENTER,
                                selected_month_name,
                                FontId::proportional(14.5),
                                select_contrasting_text_color(month_button_fill),
                            );
                            if month_button_response.clicked() {
                                self.is_month_selector_dropdown_open =
                                    !self.is_month_selector_dropdown_open;
                                self.month_selector_dropdown_position = Pos2::new(
                                    month_button_rect.min.x,
                                    month_button_rect.max.y + 2.0,
                                );
                                self.month_selector_dropdown_width = center_display_width;
                            }

                            ui.add_space(control_gap);
                            if draw_flat_contrasting_button(
                                ui,
                                ">",
                                Vec2::new(step_button_width, control_row_height),
                                15.0,
                                &theme_palette,
                            ) {
                                let (next_year, next_month) = if self.selected_month == 12 {
                                    (self.selected_year + 1, 1)
                                } else {
                                    (self.selected_year, self.selected_month + 1)
                                };
                                self.select_calendar_year_and_month(next_year, next_month);
                            }
                        });

                        let swatch_band_height = (top_section_height - 128.0).max(40.0);
                        let (swatch_band_rect, _) = ui.allocate_exact_size(
                            Vec2::new(left_column_width, swatch_band_height),
                            egui::Sense::hover(),
                        );

                        let swatch_slot_width = left_column_width / 3.0;
                        let swatch_radius = (swatch_band_height * 0.30).clamp(12.0, 18.0);
                        let theme_color_swatches = [
                            (EditableThemeColorRole::PrimaryAccent, primary_accent_color),
                            (EditableThemeColorRole::PanelSurface, panel_surface_color),
                            (EditableThemeColorRole::SeparatorNeutral, separator_neutral_color),
                        ];
                        let swatch_center_y = swatch_band_rect.center().y;

                        for (swatch_index, (color_role, swatch_color)) in
                            theme_color_swatches.iter().enumerate()
                        {
                            let swatch_center_x = swatch_band_rect.min.x
                                + (swatch_index as f32 + 0.5) * swatch_slot_width;
                            let swatch_center = Pos2::new(swatch_center_x, swatch_center_y);
                            let swatch_hit_rect = Rect::from_center_size(
                                swatch_center,
                                Vec2::splat(swatch_radius * 2.0 + 6.0),
                            );
                            let swatch_response = ui.interact(
                                swatch_hit_rect,
                                ui.id().with(("theme_color_swatch_circle", swatch_index)),
                                egui::Sense::click(),
                            );
                            let is_active_swatch =
                                self.active_theme_color_role == Some(*color_role);
                            let swatch_border_thickness: f32 =
                                if is_active_swatch || swatch_response.hovered() {
                                    2.2_f32
                                } else {
                                    1.2_f32
                                };
                            let swatch_painter = ui.painter();
                            swatch_painter.circle_filled(swatch_center, swatch_radius, *swatch_color);
                            swatch_painter.circle_stroke(
                                swatch_center,
                                swatch_radius,
                                Stroke::new(swatch_border_thickness, separator_neutral_color),
                            );

                            if swatch_response.clicked() {
                                if self.active_theme_color_role == Some(*color_role) {
                                    self.active_theme_color_role = None;
                                } else {
                                    self.active_theme_color_role = Some(*color_role);
                                    self.color_picker_popup_position = Pos2::new(
                                        swatch_band_rect.min.x,
                                        swatch_band_rect.max.y + PANEL_SEPARATOR_GAP,
                                    );
                                }
                            }
                        }
                    });
                });

            draw_vertical_bar_chart_panel(
                ui,
                "Daily Progress",
                &daily_axis_labels,
                &daily_completion_ratios,
                Vec2::new(daily_chart_width, top_section_height),
                &theme_palette,
            );

            draw_vertical_bar_chart_panel(
                ui,
                "Weekly Progress",
                &weekly_axis_labels,
                &weekly_completion_ratios,
                Vec2::new(weekly_chart_width, top_section_height),
                &theme_palette,
            );

            draw_overall_completion_donut_panel(
                ui,
                total_goal_checks,
                total_completed_checks,
                remaining_checks,
                overall_completion_ratio,
                Vec2::new(right_column_width, top_section_height),
                &theme_palette,
            );
        });
    }

    fn render_habits_and_analysis_section(
        &mut self,
        ui: &mut egui::Ui,
        day_count: usize,
        left_column_width: f32,
        middle_section_width: f32,
        right_column_width: f32,
        habit_row_height: f32,
    ) {
        let theme_palette = self.storage.color_theme_palette;
        let primary_accent_color = theme_palette.primary_accent_color();
        let panel_surface_color = theme_palette.panel_surface_color();
        let separator_neutral_color = theme_palette.separator_neutral_color();
        let surface_text_color = select_contrasting_text_color(panel_surface_color);
        let accent_band_text_color = select_contrasting_text_color(primary_accent_color);

        let aligned_day_column_widths =
            compute_aligned_day_column_widths(middle_section_width, day_count);
        let exact_grid_width: f32 = aligned_day_column_widths.iter().sum();

        let analysis_done_column_width = (right_column_width * 0.18).floor();
        let analysis_left_column_width = (right_column_width * 0.18).floor();
        let analysis_percentage_column_width = (right_column_width * 0.18).floor();
        let analysis_progress_bar_column_width = right_column_width
            - analysis_done_column_width
            - analysis_left_column_width
            - analysis_percentage_column_width;

        let shared_section_header_height = 38.0;
        let shared_section_footer_height = 28.0;
        let week_and_analysis_header_height = 20.0;
        let day_and_subheader_height = 18.0;

        let visible_habit_count = self.storage.tracked_habits.len();
        let mut storage_was_modified = false;
        let mut habit_index_to_delete: Option<usize> = None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(PANEL_SEPARATOR_GAP, 0.0);

            egui::Frame::none()
                .fill(panel_surface_color)
                .stroke(Stroke::NONE)
                .rounding(Rounding::ZERO)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        draw_header_label_cell(
                            ui,
                            "My Habits",
                            Vec2::new(left_column_width, shared_section_header_height),
                            primary_accent_color,
                            separator_neutral_color,
                            13.5,
                            false,
                            true,
                        );

                        for habit_row_index in 0..visible_habit_count {
                            ui.allocate_ui_with_layout(
                                Vec2::new(left_column_width, habit_row_height),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add_space(8.0);
                                    if self.editing_habit_row_index == Some(habit_row_index) {
                                        let edit_response = ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.editing_habit_title_buffer,
                                            )
                                            .desired_width(left_column_width - 28.0),
                                        );
                                        if edit_response.lost_focus()
                                            || ui.input(|input_state| {
                                                input_state.key_pressed(egui::Key::Enter)
                                            })
                                        {
                                            let trimmed_title = self
                                                .editing_habit_title_buffer
                                                .trim()
                                                .to_string();
                                            if !trimmed_title.is_empty() {
                                                self.storage.tracked_habits[habit_row_index].title =
                                                    trimmed_title;
                                                storage_was_modified = true;
                                            }
                                            self.editing_habit_row_index = None;
                                        }
                                    } else {
                                        let delete_button_width = 22.0;
                                        let habit_title_width = (left_column_width
                                            - 8.0
                                            - delete_button_width
                                            - 6.0)
                                            .max(40.0);
                                        let (title_rect, title_response) = ui.allocate_exact_size(
                                            Vec2::new(habit_title_width, habit_row_height),
                                            egui::Sense::click(),
                                        );
                                        let title_painter = ui.painter_at(title_rect);
                                        title_painter.text(
                                            Pos2::new(title_rect.min.x, title_rect.center().y),
                                            Align2::LEFT_CENTER,
                                            &self.storage.tracked_habits[habit_row_index].title,
                                            FontId::proportional(12.0),
                                            surface_text_color,
                                        );
                                        if title_response.double_clicked() {
                                            self.editing_habit_row_index = Some(habit_row_index);
                                            self.editing_habit_title_buffer = self
                                                .storage
                                                .tracked_habits[habit_row_index]
                                                .title
                                                .clone();
                                        }

                                        let (delete_rect, delete_response) = ui
                                            .allocate_exact_size(
                                                Vec2::new(delete_button_width, habit_row_height),
                                                egui::Sense::click(),
                                            );
                                        let delete_painter = ui.painter_at(delete_rect);
                                        delete_painter.text(
                                            delete_rect.center(),
                                            Align2::CENTER_CENTER,
                                            "x",
                                            FontId::proportional(10.5),
                                            surface_text_color,
                                        );
                                        if delete_response.clicked() {
                                            habit_index_to_delete = Some(habit_row_index);
                                        }
                                    }
                                },
                            );

                            let (row_divider_rect, _) = ui.allocate_exact_size(
                                Vec2::new(left_column_width, 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                row_divider_rect,
                                Rounding::ZERO,
                                separator_neutral_color,
                            );
                        }

                        egui::Frame::none()
                            .fill(primary_accent_color)
                            .stroke(Stroke::NONE)
                            .rounding(Rounding::ZERO)
                            .show(ui, |ui| {
                                ui.set_min_size(Vec2::new(
                                    left_column_width,
                                    shared_section_footer_height,
                                ));
                                ui.set_max_size(Vec2::new(
                                    left_column_width,
                                    shared_section_footer_height,
                                ));
                                ui.allocate_ui_with_layout(
                                    Vec2::new(left_column_width, shared_section_footer_height),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        let add_button_width = 48.0;
                                        let input_field_width =
                                            (left_column_width - add_button_width - 28.0).max(60.0);
                                        ui.add_space(6.0);
                                        let new_habit_response = ui.add(
                                            egui::TextEdit::singleline(
                                                &mut self.new_habit_input_text,
                                            )
                                            .hint_text("Add new habit...")
                                            .desired_width(input_field_width),
                                        );
                                        ui.add_space(6.0);
                                        let pressed_enter = new_habit_response.lost_focus()
                                            && ui.input(|input_state| {
                                                input_state.key_pressed(egui::Key::Enter)
                                            });
                                        let clicked_add = draw_flat_contrasting_button(
                                            ui,
                                            "+ Add",
                                            Vec2::new(add_button_width, 20.0),
                                            11.0,
                                            &theme_palette,
                                        );
                                        if clicked_add || pressed_enter {
                                            let pending_title =
                                                std::mem::take(&mut self.new_habit_input_text);
                                            if !pending_title.trim().is_empty() {
                                                self.storage.append_new_habit(pending_title);
                                                storage_was_modified = true;
                                            }
                                        }
                                    },
                                );
                            });
                    });
                });

            egui::Frame::none()
                .fill(panel_surface_color)
                .stroke(Stroke::NONE)
                .rounding(Rounding::ZERO)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            let mut week_start_day = 0usize;
                            let mut week_number = 1usize;
                            while week_start_day < day_count {
                                let week_end_day = (week_start_day + 7).min(day_count);
                                let exact_week_box_width: f32 = aligned_day_column_widths
                                    [week_start_day..week_end_day]
                                    .iter()
                                    .sum();
                                let is_last_week = week_end_day == day_count;
                                draw_header_label_cell(
                                    ui,
                                    &format!("Week {}", week_number),
                                    Vec2::new(
                                        exact_week_box_width,
                                        week_and_analysis_header_height,
                                    ),
                                    primary_accent_color,
                                    separator_neutral_color,
                                    10.5,
                                    !is_last_week,
                                    true,
                                );
                                week_start_day = week_end_day;
                                week_number += 1;
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            for (day_index, &day_column_width) in
                                aligned_day_column_widths.iter().enumerate()
                            {
                                let is_last_day = day_index + 1 == day_count;
                                draw_header_label_cell(
                                    ui,
                                    &(day_index + 1).to_string(),
                                    Vec2::new(day_column_width, day_and_subheader_height),
                                    primary_accent_color,
                                    separator_neutral_color,
                                    9.5,
                                    !is_last_day,
                                    true,
                                );
                            }
                        });

                        for habit_row_index in 0..visible_habit_count {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                let month_record = self.storage.get_or_create_month_record(
                                    self.selected_year,
                                    self.selected_month,
                                );
                                for (day_index, &day_column_width) in
                                    aligned_day_column_widths.iter().enumerate()
                                {
                                    if draw_habit_day_completion_checkbox_cell(
                                        ui,
                                        &mut month_record.habit_completion_grid[habit_row_index]
                                            [day_index],
                                        day_column_width,
                                        habit_row_height,
                                        &theme_palette,
                                    ) {
                                        storage_was_modified = true;
                                    }
                                }
                            });

                            let (row_divider_rect, _) = ui.allocate_exact_size(
                                Vec2::new(exact_grid_width, 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                row_divider_rect,
                                Rounding::ZERO,
                                separator_neutral_color,
                            );
                        }

                        let (checkbox_grid_footer_rect, _) = ui.allocate_exact_size(
                            Vec2::new(exact_grid_width, shared_section_footer_height),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            checkbox_grid_footer_rect,
                            Rounding::ZERO,
                            primary_accent_color,
                        );
                        ui.painter().text(
                            Pos2::new(
                                checkbox_grid_footer_rect.max.x - 10.0,
                                checkbox_grid_footer_rect.center().y,
                            ),
                            Align2::RIGHT_CENTER,
                            format!(
                                "Habits: {}  |  Double-click name to edit",
                                self.storage.tracked_habits.len()
                            ),
                            FontId::proportional(11.0),
                            accent_band_text_color,
                        );
                    });
                });

            egui::Frame::none()
                .fill(panel_surface_color)
                .stroke(Stroke::NONE)
                .rounding(Rounding::ZERO)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        draw_header_label_cell(
                            ui,
                            "Analysis",
                            Vec2::new(right_column_width, week_and_analysis_header_height),
                            primary_accent_color,
                            separator_neutral_color,
                            12.0,
                            false,
                            true,
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            draw_header_label_cell(
                                ui,
                                "Done",
                                Vec2::new(analysis_done_column_width, day_and_subheader_height),
                                separator_neutral_color,
                                panel_surface_color,
                                10.0,
                                true,
                                true,
                            );
                            draw_header_label_cell(
                                ui,
                                "Left",
                                Vec2::new(analysis_left_column_width, day_and_subheader_height),
                                separator_neutral_color,
                                panel_surface_color,
                                10.0,
                                true,
                                true,
                            );
                            draw_header_label_cell(
                                ui,
                                "Progress",
                                Vec2::new(
                                    analysis_progress_bar_column_width,
                                    day_and_subheader_height,
                                ),
                                separator_neutral_color,
                                panel_surface_color,
                                10.0,
                                true,
                                true,
                            );
                            draw_header_label_cell(
                                ui,
                                "%",
                                Vec2::new(
                                    analysis_percentage_column_width,
                                    day_and_subheader_height,
                                ),
                                separator_neutral_color,
                                panel_surface_color,
                                10.0,
                                false,
                                true,
                            );
                        });

                        for habit_row_index in 0..visible_habit_count {
                            let (_, completed_count, remaining_count, completion_ratio) = {
                                let month_record = self.storage.get_or_create_month_record(
                                    self.selected_year,
                                    self.selected_month,
                                );
                                calculate_single_habit_monthly_statistics(
                                    month_record,
                                    habit_row_index,
                                    day_count,
                                )
                            };

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                draw_centered_metric_value_cell(
                                    ui,
                                    &completed_count.to_string(),
                                    Vec2::new(analysis_done_column_width, habit_row_height),
                                    surface_text_color,
                                );
                                draw_centered_metric_value_cell(
                                    ui,
                                    &remaining_count.to_string(),
                                    Vec2::new(analysis_left_column_width, habit_row_height),
                                    surface_text_color,
                                );
                                draw_habit_completion_progress_bar_cell(
                                    ui,
                                    completion_ratio,
                                    analysis_progress_bar_column_width,
                                    habit_row_height,
                                    &theme_palette,
                                );
                                draw_centered_metric_value_cell(
                                    ui,
                                    &format!("{}%", (completion_ratio * 100.0).round() as i32),
                                    Vec2::new(analysis_percentage_column_width, habit_row_height),
                                    surface_text_color,
                                );
                            });

                            let (row_divider_rect, _) = ui.allocate_exact_size(
                                Vec2::new(right_column_width, 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                row_divider_rect,
                                Rounding::ZERO,
                                separator_neutral_color,
                            );
                        }

                        let (analysis_footer_band_rect, _) = ui.allocate_exact_size(
                            Vec2::new(right_column_width, shared_section_footer_height),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            analysis_footer_band_rect,
                            Rounding::ZERO,
                            primary_accent_color,
                        );
                    });
                });
        });

        if let Some(delete_index) = habit_index_to_delete {
            self.storage.delete_habit_at_index(delete_index);
            self.editing_habit_row_index = None;
            storage_was_modified = true;
        }

        if storage_was_modified {
            self.storage.save_to_disk();
        }
    }

    fn render_bottom_wellness_section(
        &mut self,
        ui: &mut egui::Ui,
        day_count: usize,
        total_dashboard_width: f32,
        bottom_section_height: f32,
    ) {
        let theme_palette = self.storage.color_theme_palette;
        let primary_accent_color = theme_palette.primary_accent_color();
        let panel_surface_color = theme_palette.panel_surface_color();
        let separator_neutral_color = theme_palette.separator_neutral_color();
        let accent_band_text_color = select_contrasting_text_color(primary_accent_color);

        let trend_chart_width = ((total_dashboard_width - PANEL_SEPARATOR_GAP) * 0.42).floor();
        let wellness_grid_panel_width =
            (total_dashboard_width - PANEL_SEPARATOR_GAP - trend_chart_width).max(320.0);

        let month_record_snapshot = self
            .storage
            .get_or_create_month_record(self.selected_year, self.selected_month)
            .clone();
        let mut storage_was_modified = false;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(PANEL_SEPARATOR_GAP, 0.0);

            draw_wellness_trend_line_chart_panel(
                ui,
                &month_record_snapshot.daily_mood_scores,
                &month_record_snapshot.daily_energy_scores,
                day_count,
                Vec2::new(trend_chart_width, bottom_section_height),
                &theme_palette,
            );

            egui::Frame::none()
                .fill(panel_surface_color)
                .stroke(Stroke::NONE)
                .rounding(Rounding::ZERO)
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(wellness_grid_panel_width, bottom_section_height));
                    ui.set_max_size(Vec2::new(wellness_grid_panel_width, bottom_section_height));
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        let wellness_header_band_height = 26.0;
                        draw_header_label_cell(
                            ui,
                            "Overall Wellness",
                            Vec2::new(wellness_grid_panel_width, wellness_header_band_height),
                            primary_accent_color,
                            separator_neutral_color,
                            13.0,
                            false,
                            true,
                        );

                        let metric_label_column_width = 104.0;
                        let aligned_wellness_day_widths = compute_aligned_day_column_widths(
                            wellness_grid_panel_width - metric_label_column_width,
                            day_count,
                        );
                        let day_header_height = 22.0;
                        let wellness_rows_area_height = (bottom_section_height
                            - wellness_header_band_height
                            - day_header_height
                            - wellness_header_band_height
                            - 1.0)
                            .max(60.0);
                        let single_wellness_row_height = (wellness_rows_area_height * 0.5).floor();

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            draw_header_label_cell(
                                ui,
                                "Metric",
                                Vec2::new(metric_label_column_width, day_header_height),
                                separator_neutral_color,
                                panel_surface_color,
                                10.5,
                                true,
                                true,
                            );
                            for (day_index, &day_column_width) in
                                aligned_wellness_day_widths.iter().enumerate()
                            {
                                let is_last_day = day_index + 1 == day_count;
                                draw_header_label_cell(
                                    ui,
                                    &(day_index + 1).to_string(),
                                    Vec2::new(day_column_width, day_header_height),
                                    separator_neutral_color,
                                    panel_surface_color,
                                    9.5,
                                    !is_last_day,
                                    true,
                                );
                            }
                        });

                        {
                            let month_record = self.storage.get_or_create_month_record(
                                self.selected_year,
                                self.selected_month,
                            );
                            if render_daily_wellness_score_input_row(
                                ui,
                                "Mood",
                                true,
                                &mut month_record.daily_mood_scores,
                                &aligned_wellness_day_widths,
                                metric_label_column_width,
                                single_wellness_row_height,
                                &theme_palette,
                            ) {
                                storage_was_modified = true;
                            }
                            let (metric_divider_rect, _) = ui.allocate_exact_size(
                                Vec2::new(wellness_grid_panel_width, 1.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                metric_divider_rect,
                                Rounding::ZERO,
                                separator_neutral_color,
                            );

                            if render_daily_wellness_score_input_row(
                                ui,
                                "Energy",
                                false,
                                &mut month_record.daily_energy_scores,
                                &aligned_wellness_day_widths,
                                metric_label_column_width,
                                (wellness_rows_area_height - single_wellness_row_height - 1.0)
                                    .max(24.0),
                                &theme_palette,
                            ) {
                                storage_was_modified = true;
                            }
                        }

                        let (footer_divider_rect, _) = ui.allocate_exact_size(
                            Vec2::new(wellness_grid_panel_width, 1.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            footer_divider_rect,
                            Rounding::ZERO,
                            separator_neutral_color,
                        );

                        let updated_month_record = self.storage.get_or_create_month_record(
                            self.selected_year,
                            self.selected_month,
                        );
                        let average_mood_label = calculate_average_recorded_wellness_score(
                            &updated_month_record.daily_mood_scores,
                            day_count,
                        )
                        .map(|average_value| format!("{:.1}", average_value))
                        .unwrap_or_else(|| "-".to_string());
                        let average_energy_label = calculate_average_recorded_wellness_score(
                            &updated_month_record.daily_energy_scores,
                            day_count,
                        )
                        .map(|average_value| format!("{:.1}", average_value))
                        .unwrap_or_else(|| "-".to_string());

                        let (footer_rect, _) = ui.allocate_exact_size(
                            Vec2::new(wellness_grid_panel_width, wellness_header_band_height),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            footer_rect,
                            Rounding::ZERO,
                            primary_accent_color,
                        );
                        ui.painter().text(
                            Pos2::new(footer_rect.min.x + 10.0, footer_rect.center().y),
                            Align2::LEFT_CENTER,
                            "Left-click: +1   |   Right-click: -1   (1-10)",
                            FontId::proportional(10.5),
                            accent_band_text_color,
                        );
                        ui.painter().text(
                            Pos2::new(footer_rect.max.x - 10.0, footer_rect.center().y),
                            Align2::RIGHT_CENTER,
                            format!(
                                "Avg Mood: {}   |   Avg Energy: {}",
                                average_mood_label, average_energy_label
                            ),
                            FontId::proportional(11.0),
                            accent_band_text_color,
                        );
                    });
                });
        });

        if storage_was_modified {
            self.storage.save_to_disk();
        }
    }

    fn render_floating_month_selector_dropdown(&mut self, ctx: &egui::Context) {
        if !self.is_month_selector_dropdown_open {
            return;
        }

        let theme_palette = self.storage.color_theme_palette;
        let primary_accent_color = theme_palette.primary_accent_color();
        let panel_surface_color = theme_palette.panel_surface_color();
        let separator_neutral_color = theme_palette.separator_neutral_color();

        let mut chosen_month: Option<u32> = None;

        egui::Area::new(egui::Id::new("floating_month_selector_dropdown"))
            .order(egui::Order::Foreground)
            .fixed_pos(self.month_selector_dropdown_position)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(panel_surface_color)
                    .stroke(Stroke::new(1.0_f32, separator_neutral_color))
                    .rounding(Rounding::ZERO)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            for (month_index, month_name) in MONTH_DISPLAY_NAMES.iter().enumerate()
                            {
                                let month_number = (month_index + 1) as u32;
                                let (item_rect, item_response) = ui.allocate_exact_size(
                                    Vec2::new(self.month_selector_dropdown_width, 24.0),
                                    egui::Sense::click(),
                                );
                                let item_fill_color = if month_number == self.selected_month {
                                    primary_accent_color
                                } else if item_response.hovered() {
                                    separator_neutral_color
                                } else {
                                    panel_surface_color
                                };
                                ui.painter()
                                    .rect_filled(item_rect, Rounding::ZERO, item_fill_color);
                                ui.painter().text(
                                    item_rect.center(),
                                    Align2::CENTER_CENTER,
                                    *month_name,
                                    FontId::proportional(13.0),
                                    select_contrasting_text_color(item_fill_color),
                                );
                                if item_response.clicked() {
                                    chosen_month = Some(month_number);
                                }
                            }
                        });
                    });
            });

        if let Some(month_number) = chosen_month {
            self.select_calendar_year_and_month(self.selected_year, month_number);
            self.is_month_selector_dropdown_open = false;
        }
    }

    fn render_floating_color_picker_panel(&mut self, ctx: &egui::Context, picker_width: f32) {
        let Some(selected_color_role) = self.active_theme_color_role else {
            return;
        };

        let theme_palette = self.storage.color_theme_palette;
        let primary_accent_color = theme_palette.primary_accent_color();
        let panel_surface_color = theme_palette.panel_surface_color();
        let separator_neutral_color = theme_palette.separator_neutral_color();
        let header_text_color = select_contrasting_text_color(primary_accent_color);

        let (picker_title, mut editing_color) = match selected_color_role {
            EditableThemeColorRole::PrimaryAccent => {
                ("Primary Color", theme_palette.primary_accent_color())
            }
            EditableThemeColorRole::PanelSurface => {
                ("Secondary Color", theme_palette.panel_surface_color())
            }
            EditableThemeColorRole::SeparatorNeutral => {
                ("Neutral Color", theme_palette.separator_neutral_color())
            }
        };

        let mut palette_was_changed = false;
        let mut should_close_picker = false;

        egui::Area::new(egui::Id::new("floating_theme_color_picker"))
            .order(egui::Order::Foreground)
            .fixed_pos(self.color_picker_popup_position)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(panel_surface_color)
                    .stroke(Stroke::new(1.0_f32, separator_neutral_color))
                    .rounding(Rounding::ZERO)
                    .show(ui, |ui| {
                        ui.set_width(picker_width);
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;

                            let (header_rect, _) = ui.allocate_exact_size(
                                Vec2::new(picker_width, 26.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                header_rect,
                                Rounding::ZERO,
                                primary_accent_color,
                            );
                            ui.painter().text(
                                Pos2::new(header_rect.min.x + 10.0, header_rect.center().y),
                                Align2::LEFT_CENTER,
                                picker_title,
                                FontId::proportional(12.0),
                                header_text_color,
                            );

                            let close_button_rect = Rect::from_min_max(
                                Pos2::new(header_rect.max.x - 26.0, header_rect.min.y),
                                header_rect.max,
                            );
                            let close_button_response = ui.interact(
                                close_button_rect,
                                ui.id().with("close_theme_color_picker_button"),
                                egui::Sense::click(),
                            );
                            ui.painter().text(
                                close_button_rect.center(),
                                Align2::CENTER_CENTER,
                                "x",
                                FontId::proportional(13.0),
                                header_text_color,
                            );
                            if close_button_response.clicked() {
                                should_close_picker = true;
                            }

                            egui::Frame::none()
                                .inner_margin(Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 8.0);

                                    if egui::color_picker::color_picker_color32(
                                        ui,
                                        &mut editing_color,
                                        egui::color_picker::Alpha::Opaque,
                                    ) {
                                        let updated_rgb = [
                                            editing_color.r(),
                                            editing_color.g(),
                                            editing_color.b(),
                                        ];
                                        match selected_color_role {
                                            EditableThemeColorRole::PrimaryAccent => {
                                                self.storage
                                                    .color_theme_palette
                                                    .primary_accent_rgb = updated_rgb
                                            }
                                            EditableThemeColorRole::PanelSurface => {
                                                self.storage
                                                    .color_theme_palette
                                                    .panel_surface_rgb = updated_rgb
                                            }
                                            EditableThemeColorRole::SeparatorNeutral => {
                                                self.storage
                                                    .color_theme_palette
                                                    .separator_neutral_rgb = updated_rgb
                                            }
                                        }
                                        palette_was_changed = true;
                                    }

                                    let (divider_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(picker_width - 20.0, 1.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        divider_rect,
                                        Rounding::ZERO,
                                        separator_neutral_color,
                                    );

                                    ui.horizontal(|ui| {
                                        if draw_flat_contrasting_button(
                                            ui,
                                            "Reset Defaults",
                                            Vec2::new(104.0, 22.0),
                                            11.0,
                                            &theme_palette,
                                        ) {
                                            self.storage.color_theme_palette =
                                                ColorThemePalette::default();
                                            palette_was_changed = true;
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if draw_flat_contrasting_button(
                                                    ui,
                                                    "Done",
                                                    Vec2::new(56.0, 22.0),
                                                    11.0,
                                                    &theme_palette,
                                                ) {
                                                    should_close_picker = true;
                                                }
                                            },
                                        );
                                    });
                                });
                        });
                    });
            });

        if should_close_picker {
            self.active_theme_color_role = None;
        }
        if palette_was_changed {
            apply_theme_visuals_to_context(ctx, &self.storage.color_theme_palette);
            self.storage.save_to_disk();
        }
    }
}

fn apply_theme_visuals_to_context(ctx: &egui::Context, theme_palette: &ColorThemePalette) {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();
    let surface_text_color = select_contrasting_text_color(panel_surface_color);
    let primary_text_color = select_contrasting_text_color(primary_accent_color);
    let neutral_text_color = select_contrasting_text_color(separator_neutral_color);

    let mut egui_visuals = egui::Visuals::light();
    egui_visuals.panel_fill = separator_neutral_color;
    egui_visuals.window_fill = panel_surface_color;
    egui_visuals.faint_bg_color = panel_surface_color;
    egui_visuals.extreme_bg_color = panel_surface_color;
    egui_visuals.override_text_color = Some(surface_text_color);
    egui_visuals.window_stroke = Stroke::new(1.0_f32, separator_neutral_color);
    egui_visuals.window_rounding = Rounding::ZERO;
    egui_visuals.menu_rounding = Rounding::ZERO;
    egui_visuals.selection.bg_fill = primary_accent_color;
    egui_visuals.selection.stroke = Stroke::new(1.0_f32, primary_text_color);

    egui_visuals.widgets.noninteractive.rounding = Rounding::ZERO;
    egui_visuals.widgets.noninteractive.bg_fill = panel_surface_color;
    egui_visuals.widgets.noninteractive.weak_bg_fill = panel_surface_color;
    egui_visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    egui_visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, surface_text_color);

    egui_visuals.widgets.inactive.rounding = Rounding::ZERO;
    egui_visuals.widgets.inactive.bg_fill = panel_surface_color;
    egui_visuals.widgets.inactive.weak_bg_fill = panel_surface_color;
    egui_visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, separator_neutral_color);
    egui_visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, surface_text_color);

    egui_visuals.widgets.hovered.rounding = Rounding::ZERO;
    egui_visuals.widgets.hovered.bg_fill = separator_neutral_color;
    egui_visuals.widgets.hovered.weak_bg_fill = separator_neutral_color;
    egui_visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    egui_visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, neutral_text_color);

    egui_visuals.widgets.active.rounding = Rounding::ZERO;
    egui_visuals.widgets.active.bg_fill = primary_accent_color;
    egui_visuals.widgets.active.weak_bg_fill = primary_accent_color;
    egui_visuals.widgets.active.bg_stroke = Stroke::NONE;
    egui_visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, primary_text_color);

    egui_visuals.widgets.open.rounding = Rounding::ZERO;
    egui_visuals.widgets.open.bg_fill = separator_neutral_color;
    egui_visuals.widgets.open.weak_bg_fill = separator_neutral_color;
    egui_visuals.widgets.open.bg_stroke = Stroke::NONE;
    egui_visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, neutral_text_color);

    ctx.set_visuals(egui_visuals);
}

fn compute_aligned_day_column_widths(total_grid_width: f32, day_count: usize) -> Vec<f32> {
    let total_integer_pixels = total_grid_width.floor().max(day_count as f32);
    let mut day_column_widths = Vec::with_capacity(day_count);
    let mut previous_pixel_edge = 0.0_f32;
    for day_index in 0..day_count {
        let next_pixel_edge =
            ((day_index + 1) as f32 * total_integer_pixels / day_count as f32).round();
        day_column_widths.push(next_pixel_edge - previous_pixel_edge);
        previous_pixel_edge = next_pixel_edge;
    }
    day_column_widths
}

fn draw_header_label_cell(
    ui: &mut egui::Ui,
    header_text: &str,
    cell_size: Vec2,
    background_color: Color32,
    divider_color: Color32,
    font_size: f32,
    draw_right_divider: bool,
    draw_bottom_divider: bool,
) {
    let (cell_rect, _) = ui.allocate_exact_size(cell_size, egui::Sense::hover());
    let cell_painter = ui.painter_at(cell_rect);
    cell_painter.rect_filled(cell_rect, Rounding::ZERO, background_color);
    if draw_right_divider {
        cell_painter.line_segment(
            [
                Pos2::new(cell_rect.max.x - 0.5, cell_rect.min.y),
                Pos2::new(cell_rect.max.x - 0.5, cell_rect.max.y),
            ],
            Stroke::new(1.0_f32, divider_color),
        );
    }
    if draw_bottom_divider {
        cell_painter.line_segment(
            [
                Pos2::new(cell_rect.min.x, cell_rect.max.y - 0.5),
                Pos2::new(cell_rect.max.x, cell_rect.max.y - 0.5),
            ],
            Stroke::new(1.0_f32, divider_color),
        );
    }
    cell_painter.text(
        cell_rect.center(),
        Align2::CENTER_CENTER,
        header_text,
        FontId::proportional(font_size),
        select_contrasting_text_color(background_color),
    );
}

fn draw_centered_metric_value_cell(
    ui: &mut egui::Ui,
    metric_text: &str,
    cell_size: Vec2,
    text_color: Color32,
) {
    let (cell_rect, _) = ui.allocate_exact_size(cell_size, egui::Sense::hover());
    let cell_painter = ui.painter_at(cell_rect);
    cell_painter.text(
        cell_rect.center(),
        Align2::CENTER_CENTER,
        metric_text,
        FontId::proportional(11.5),
        text_color,
    );
}

fn draw_flat_contrasting_button(
    ui: &mut egui::Ui,
    button_label: &str,
    button_size: Vec2,
    font_size: f32,
    theme_palette: &ColorThemePalette,
) -> bool {
    let (button_rect, button_response) = ui.allocate_exact_size(button_size, egui::Sense::click());
    let button_fill_color = if button_response.hovered() {
        theme_palette.primary_accent_color()
    } else {
        theme_palette.separator_neutral_color()
    };
    let button_painter = ui.painter_at(button_rect);
    button_painter.rect_filled(button_rect, Rounding::ZERO, button_fill_color);
    button_painter.text(
        button_rect.center(),
        Align2::CENTER_CENTER,
        button_label,
        FontId::proportional(font_size),
        select_contrasting_text_color(button_fill_color),
    );
    button_response.clicked()
}

fn render_daily_wellness_score_input_row(
    ui: &mut egui::Ui,
    metric_label: &str,
    use_primary_marker: bool,
    daily_scores: &mut [u8],
    day_column_widths: &[f32],
    metric_label_column_width: f32,
    row_height: f32,
    theme_palette: &ColorThemePalette,
) -> bool {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();
    let surface_text_color = select_contrasting_text_color(panel_surface_color);

    let mut score_was_modified = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let (label_cell_rect, _) = ui.allocate_exact_size(
            Vec2::new(metric_label_column_width, row_height),
            egui::Sense::hover(),
        );
        let label_painter = ui.painter_at(label_cell_rect);
        let marker_center = Pos2::new(label_cell_rect.min.x + 14.0, label_cell_rect.center().y);
        let marker_color = if use_primary_marker {
            primary_accent_color
        } else {
            separator_neutral_color
        };
        label_painter.circle_filled(marker_center, 4.0, marker_color);
        label_painter.text(
            Pos2::new(label_cell_rect.min.x + 25.0, label_cell_rect.center().y),
            Align2::LEFT_CENTER,
            metric_label,
            FontId::proportional(11.5),
            surface_text_color,
        );

        for (day_index, &day_column_width) in day_column_widths.iter().enumerate() {
            let (cell_rect, cell_response) = ui.allocate_exact_size(
                Vec2::new(day_column_width, row_height),
                egui::Sense::click(),
            );
            if cell_response.clicked() {
                daily_scores[day_index] = if daily_scores[day_index] >= 10 {
                    0
                } else {
                    daily_scores[day_index] + 1
                };
                score_was_modified = true;
            }
            if cell_response.secondary_clicked() {
                daily_scores[day_index] = if daily_scores[day_index] == 0 {
                    10
                } else {
                    daily_scores[day_index] - 1
                };
                score_was_modified = true;
            }
            let cell_painter = ui.painter_at(cell_rect);
            let score_box_rect = cell_rect.shrink2(Vec2::new(1.5, 4.0));
            let score_box_fill = if daily_scores[day_index] > 0 {
                primary_accent_color
            } else if cell_response.hovered() {
                separator_neutral_color
            } else {
                panel_surface_color
            };
            cell_painter.rect_filled(score_box_rect, Rounding::ZERO, score_box_fill);
            cell_painter.rect_stroke(
                score_box_rect,
                Rounding::ZERO,
                Stroke::new(1.0_f32, separator_neutral_color),
            );
            let score_display_text = if daily_scores[day_index] == 0 {
                "-".to_string()
            } else {
                daily_scores[day_index].to_string()
            };
            cell_painter.text(
                score_box_rect.center(),
                Align2::CENTER_CENTER,
                score_display_text,
                FontId::proportional(10.0),
                select_contrasting_text_color(score_box_fill),
            );
        }
    });
    score_was_modified
}

impl eframe::App for HabitTrackerApplication {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let day_count = count_days_in_calendar_month(self.selected_year, self.selected_month) as usize;
        let separator_neutral_color = self.storage.color_theme_palette.separator_neutral_color();

        let root_panel_frame = egui::Frame::none()
            .fill(separator_neutral_color)
            .inner_margin(Margin::same(PANEL_SEPARATOR_GAP));

        let mut color_picker_width = 270.0;

        egui::CentralPanel::default()
            .frame(root_panel_frame)
            .show(ctx, |ui| {
                let available_viewport_size = ui.available_size();
                let total_dashboard_width = available_viewport_size.x.max(980.0);
                let available_dashboard_height = available_viewport_size.y.max(640.0);

                let equal_side_column_width =
                    (total_dashboard_width * 0.185).clamp(240.0, 310.0).floor();
                let left_column_width = equal_side_column_width;
                let right_column_width = equal_side_column_width;
                let middle_section_width = (total_dashboard_width
                    - left_column_width
                    - right_column_width
                    - PANEL_SEPARATOR_GAP * 2.0)
                    .floor()
                    .max(400.0);
                color_picker_width = right_column_width;

                let top_section_height =
                    (available_dashboard_height * 0.23).clamp(184.0, 224.0).floor();
                let habit_count_for_layout = self.storage.tracked_habits.len().max(1);
                let target_bottom_section_height =
                    (available_dashboard_height * 0.23).clamp(180.0, 226.0).floor();
                let matrix_chrome_height = 38.0 + 28.0 + habit_count_for_layout as f32;
                let habit_row_height = ((available_dashboard_height
                    - top_section_height
                    - target_bottom_section_height
                    - matrix_chrome_height
                    - PANEL_SEPARATOR_GAP * 2.0)
                    / habit_count_for_layout as f32)
                    .clamp(22.0, 29.0)
                    .floor();
                let total_matrix_height =
                    matrix_chrome_height + habit_row_height * habit_count_for_layout as f32;
                let bottom_section_height = (available_dashboard_height
                    - top_section_height
                    - total_matrix_height
                    - PANEL_SEPARATOR_GAP * 2.0)
                    .max(176.0)
                    .floor();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, PANEL_SEPARATOR_GAP);
                        self.render_top_summary_dashboard(
                            ui,
                            day_count,
                            left_column_width,
                            middle_section_width,
                            right_column_width,
                            top_section_height,
                        );
                        let current_month_day_count =
                            count_days_in_calendar_month(self.selected_year, self.selected_month)
                                as usize;
                        self.render_habits_and_analysis_section(
                            ui,
                            current_month_day_count,
                            left_column_width,
                            middle_section_width,
                            right_column_width,
                            habit_row_height,
                        );
                        self.render_bottom_wellness_section(
                            ui,
                            current_month_day_count,
                            total_dashboard_width,
                            bottom_section_height,
                        );
                    });
            });

        self.render_floating_month_selector_dropdown(ctx);
        self.render_floating_color_picker_panel(ctx, color_picker_width);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.storage.last_selected_year = Some(self.selected_year);
        self.storage.last_selected_month = Some(self.selected_month);
        self.storage.save_to_disk();
    }
}

fn main() -> eframe::Result {
    let native_window_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 860.0])
            .with_min_inner_size([1024.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Just Habits in Pure Rust",
        native_window_options,
        Box::new(|creation_context| {
            Ok(Box::new(HabitTrackerApplication::initialize_application(
                creation_context,
            )))
        }),
    )
}
