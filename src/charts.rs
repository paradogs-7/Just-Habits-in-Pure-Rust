use crate::model::{select_contrasting_text_color, ColorThemePalette};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2};
use std::f32::consts::TAU;

pub fn draw_vertical_bar_chart_panel(
    ui: &mut egui::Ui,
    panel_title: &str,
    axis_labels: &[String],
    completion_ratios: &[f32],
    panel_size: Vec2,
    theme_palette: &ColorThemePalette,
) {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();
    let accent_band_text_color = select_contrasting_text_color(primary_accent_color);
    let surface_text_color = select_contrasting_text_color(panel_surface_color);

    let (panel_rect, _) = ui.allocate_exact_size(panel_size, Sense::hover());
    let panel_painter = ui.painter_at(panel_rect);

    panel_painter.rect_filled(panel_rect, Rounding::ZERO, panel_surface_color);

    let header_height = 26.0;
    let header_rect = Rect::from_min_max(
        panel_rect.min,
        Pos2::new(panel_rect.max.x, panel_rect.min.y + header_height),
    );
    panel_painter.rect_filled(header_rect, Rounding::ZERO, primary_accent_color);
    panel_painter.text(
        header_rect.center(),
        Align2::CENTER_CENTER,
        panel_title,
        FontId::proportional(13.0),
        accent_band_text_color,
    );

    let footer_band_rect = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, panel_rect.max.y - header_height),
        panel_rect.max,
    );
    panel_painter.rect_filled(footer_band_rect, Rounding::ZERO, primary_accent_color);

    let vertical_plot_padding = 14.0;
    let plot_left_x = panel_rect.min.x + 38.0;
    let plot_right_x = panel_rect.max.x - 10.0;
    let plot_top_y = panel_rect.min.y + header_height + vertical_plot_padding;
    let plot_bottom_y = footer_band_rect.min.y - vertical_plot_padding;

    if plot_right_x <= plot_left_x || plot_bottom_y <= plot_top_y {
        return;
    }

    let plot_height = plot_bottom_y - plot_top_y;
    let plot_width = plot_right_x - plot_left_x;

    for grid_step_index in 0..=4 {
        let vertical_fraction = grid_step_index as f32 / 4.0;
        let grid_line_y = plot_bottom_y - vertical_fraction * plot_height;
        panel_painter.line_segment(
            [
                Pos2::new(plot_left_x, grid_line_y),
                Pos2::new(plot_right_x, grid_line_y),
            ],
            Stroke::new(1.0_f32, separator_neutral_color),
        );
        let percentage_axis_label = format!("{}%", grid_step_index * 25);
        panel_painter.text(
            Pos2::new(plot_left_x - 6.0, grid_line_y),
            Align2::RIGHT_CENTER,
            percentage_axis_label,
            FontId::proportional(9.5),
            surface_text_color,
        );
    }

    let bar_count = completion_ratios.len();
    if bar_count == 0 {
        return;
    }

    let bar_slot_width = plot_width / bar_count as f32;
    let bar_width = (bar_slot_width * 0.62).clamp(4.0, 44.0);

    for (bar_index, &raw_ratio) in completion_ratios.iter().enumerate() {
        let clamped_ratio = raw_ratio.clamp(0.0, 1.0);
        let bar_center_x = plot_left_x + (bar_index as f32 + 0.5) * bar_slot_width;
        let bar_height = clamped_ratio * plot_height;
        let bar_rect = Rect::from_min_max(
            Pos2::new(bar_center_x - bar_width * 0.5, plot_bottom_y - bar_height),
            Pos2::new(bar_center_x + bar_width * 0.5, plot_bottom_y),
        );
        if bar_height > 0.5 {
            panel_painter.rect_filled(bar_rect, Rounding::ZERO, primary_accent_color);
        }

        if let Some(axis_label) = axis_labels.get(bar_index) {
            let should_display_label =
                bar_count <= 12 || bar_index % 2 == 0 || bar_index + 1 == bar_count;
            if should_display_label {
                panel_painter.text(
                    Pos2::new(bar_center_x, footer_band_rect.center().y),
                    Align2::CENTER_CENTER,
                    axis_label,
                    FontId::proportional(9.5),
                    accent_band_text_color,
                );
            }
        }
    }
}

pub fn draw_overall_completion_donut_panel(
    ui: &mut egui::Ui,
    total_goal_checks: usize,
    total_completed_checks: usize,
    remaining_checks: usize,
    completion_ratio: f32,
    panel_size: Vec2,
    theme_palette: &ColorThemePalette,
) {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();
    let header_text_color = select_contrasting_text_color(primary_accent_color);
    let surface_text_color = select_contrasting_text_color(panel_surface_color);
    let neutral_text_color = select_contrasting_text_color(separator_neutral_color);

    let (panel_rect, _) = ui.allocate_exact_size(panel_size, Sense::hover());
    let panel_painter = ui.painter_at(panel_rect);

    panel_painter.rect_filled(panel_rect, Rounding::ZERO, panel_surface_color);

    let header_height = 26.0;
    let header_rect = Rect::from_min_max(
        panel_rect.min,
        Pos2::new(panel_rect.max.x, panel_rect.min.y + header_height),
    );
    panel_painter.rect_filled(header_rect, Rounding::ZERO, primary_accent_color);
    panel_painter.text(
        header_rect.center(),
        Align2::CENTER_CENTER,
        "Overall Stats",
        FontId::proportional(13.0),
        header_text_color,
    );

    let summary_strip_height = 46.0;
    let summary_strip_top_y = panel_rect.max.y - summary_strip_height;
    let donut_area_rect = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, panel_rect.min.y + header_height),
        Pos2::new(panel_rect.max.x, summary_strip_top_y),
    );

    let donut_center = donut_area_rect.center();
    let donut_radius = (donut_area_rect.width().min(donut_area_rect.height()) * 0.36).max(16.0);
    let donut_ring_thickness = (donut_radius * 0.34).max(8.0);

    let ring_segment_count = 96usize;
    let clamped_ratio = completion_ratio.clamp(0.0, 1.0);
    let filled_segment_count = (clamped_ratio * ring_segment_count as f32).round() as usize;

    for segment_index in 0..ring_segment_count {
        let start_angle = -TAU * 0.25 + (segment_index as f32 / ring_segment_count as f32) * TAU;
        let end_angle =
            -TAU * 0.25 + ((segment_index + 1) as f32 / ring_segment_count as f32) * TAU;
        let segment_start = Pos2::new(
            donut_center.x + donut_radius * start_angle.cos(),
            donut_center.y + donut_radius * start_angle.sin(),
        );
        let segment_end = Pos2::new(
            donut_center.x + donut_radius * end_angle.cos(),
            donut_center.y + donut_radius * end_angle.sin(),
        );
        let segment_color = if segment_index < filled_segment_count {
            primary_accent_color
        } else {
            separator_neutral_color
        };
        panel_painter.line_segment(
            [segment_start, segment_end],
            Stroke::new(donut_ring_thickness, segment_color),
        );
    }

    let rounded_percentage = (clamped_ratio * 100.0).round() as i32;
    panel_painter.text(
        donut_center,
        Align2::CENTER_CENTER,
        format!("{}%", rounded_percentage),
        FontId::proportional(20.0),
        surface_text_color,
    );

    let summary_metrics = [
        ("Goal", total_goal_checks),
        ("Completed", total_completed_checks),
        ("Left", remaining_checks),
    ];
    let metric_column_width = panel_rect.width() / 3.0;
    let metric_label_height = 18.0;

    for (metric_index, (metric_label, metric_value)) in summary_metrics.iter().enumerate() {
        let column_left_x = panel_rect.min.x + metric_index as f32 * metric_column_width;
        let column_right_x = if metric_index == 2 {
            panel_rect.max.x
        } else {
            column_left_x + metric_column_width
        };

        let label_band_rect = Rect::from_min_max(
            Pos2::new(column_left_x, summary_strip_top_y),
            Pos2::new(column_right_x, summary_strip_top_y + metric_label_height),
        );
        panel_painter.rect_filled(label_band_rect, Rounding::ZERO, separator_neutral_color);
        panel_painter.text(
            label_band_rect.center(),
            Align2::CENTER_CENTER,
            *metric_label,
            FontId::proportional(10.0),
            neutral_text_color,
        );

        let value_band_rect = Rect::from_min_max(
            Pos2::new(column_left_x, summary_strip_top_y + metric_label_height),
            Pos2::new(column_right_x, panel_rect.max.y),
        );
        panel_painter.text(
            value_band_rect.center(),
            Align2::CENTER_CENTER,
            metric_value.to_string(),
            FontId::proportional(13.5),
            surface_text_color,
        );

        if metric_index > 0 {
            panel_painter.line_segment(
                [
                    Pos2::new(column_left_x, summary_strip_top_y),
                    Pos2::new(column_left_x, panel_rect.max.y),
                ],
                Stroke::new(1.0_f32, separator_neutral_color),
            );
        }
    }
}

pub fn draw_habit_completion_progress_bar_cell(
    ui: &mut egui::Ui,
    completion_ratio: f32,
    cell_width: f32,
    cell_height: f32,
    theme_palette: &ColorThemePalette,
) {
    let primary_accent_color = theme_palette.primary_accent_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();

    let (cell_rect, _) = ui.allocate_exact_size(Vec2::new(cell_width, cell_height), Sense::hover());
    let cell_painter = ui.painter_at(cell_rect);
    let track_width = (cell_width - 14.0).max(8.0);
    let track_height = 10.0;
    let track_rect = Rect::from_center_size(cell_rect.center(), Vec2::new(track_width, track_height));
    cell_painter.rect_filled(track_rect, Rounding::ZERO, separator_neutral_color);

    let clamped_ratio = completion_ratio.clamp(0.0, 1.0);
    if clamped_ratio > 0.0 {
        let filled_bar_rect = Rect::from_min_max(
            track_rect.min,
            Pos2::new(
                track_rect.min.x + track_rect.width() * clamped_ratio,
                track_rect.max.y,
            ),
        );
        cell_painter.rect_filled(filled_bar_rect, Rounding::ZERO, primary_accent_color);
    }
}

pub fn draw_habit_day_completion_checkbox_cell(
    ui: &mut egui::Ui,
    is_day_completed: &mut bool,
    cell_width: f32,
    cell_height: f32,
    theme_palette: &ColorThemePalette,
) -> bool {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();

    let (cell_rect, cell_response) =
        ui.allocate_exact_size(Vec2::new(cell_width, cell_height), Sense::click());
    let mut was_toggled = false;
    if cell_response.clicked() {
        *is_day_completed = !*is_day_completed;
        was_toggled = true;
    }

    let cell_painter = ui.painter_at(cell_rect);
    let checkbox_side_length = (cell_width.min(cell_height) - 6.0).clamp(12.0, 20.0);
    let checkbox_rect =
        Rect::from_center_size(cell_rect.center(), Vec2::splat(checkbox_side_length));

    if *is_day_completed {
        cell_painter.rect_filled(checkbox_rect, Rounding::ZERO, primary_accent_color);
        let check_start = Pos2::new(
            checkbox_rect.min.x + checkbox_rect.width() * 0.22,
            checkbox_rect.min.y + checkbox_rect.height() * 0.52,
        );
        let check_bend = Pos2::new(
            checkbox_rect.min.x + checkbox_rect.width() * 0.43,
            checkbox_rect.min.y + checkbox_rect.height() * 0.74,
        );
        let check_end = Pos2::new(
            checkbox_rect.min.x + checkbox_rect.width() * 0.78,
            checkbox_rect.min.y + checkbox_rect.height() * 0.28,
        );
        let checkmark_stroke = Stroke::new(1.8_f32, panel_surface_color);
        cell_painter.line_segment([check_start, check_bend], checkmark_stroke);
        cell_painter.line_segment([check_bend, check_end], checkmark_stroke);
    } else {
        let unchecked_fill = if cell_response.hovered() {
            separator_neutral_color
        } else {
            panel_surface_color
        };
        cell_painter.rect_filled(checkbox_rect, Rounding::ZERO, unchecked_fill);
        cell_painter.rect_stroke(
            checkbox_rect,
            Rounding::ZERO,
            Stroke::new(1.0_f32, separator_neutral_color),
        );
    }

    was_toggled
}

pub fn draw_wellness_trend_line_chart_panel(
    ui: &mut egui::Ui,
    daily_mood_scores: &[u8],
    daily_energy_scores: &[u8],
    day_count: usize,
    panel_size: Vec2,
    theme_palette: &ColorThemePalette,
) {
    let primary_accent_color = theme_palette.primary_accent_color();
    let panel_surface_color = theme_palette.panel_surface_color();
    let separator_neutral_color = theme_palette.separator_neutral_color();
    let accent_band_text_color = select_contrasting_text_color(primary_accent_color);
    let surface_text_color = select_contrasting_text_color(panel_surface_color);

    let (panel_rect, _) = ui.allocate_exact_size(panel_size, Sense::hover());
    let panel_painter = ui.painter_at(panel_rect);

    panel_painter.rect_filled(panel_rect, Rounding::ZERO, panel_surface_color);

    let header_height = 26.0;
    let header_rect = Rect::from_min_max(
        panel_rect.min,
        Pos2::new(panel_rect.max.x, panel_rect.min.y + header_height),
    );
    panel_painter.rect_filled(header_rect, Rounding::ZERO, primary_accent_color);
    panel_painter.text(
        header_rect.center(),
        Align2::CENTER_CENTER,
        "Wellness Trend",
        FontId::proportional(13.0),
        accent_band_text_color,
    );

    let footer_band_rect = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, panel_rect.max.y - header_height),
        panel_rect.max,
    );
    panel_painter.rect_filled(footer_band_rect, Rounding::ZERO, primary_accent_color);

    let legend_center_y = panel_rect.min.y + header_height + 13.0;
    panel_painter.circle_filled(
        Pos2::new(panel_rect.min.x + 18.0, legend_center_y),
        4.0,
        primary_accent_color,
    );
    panel_painter.text(
        Pos2::new(panel_rect.min.x + 26.0, legend_center_y),
        Align2::LEFT_CENTER,
        "Mood",
        FontId::proportional(11.0),
        surface_text_color,
    );

    let energy_marker_center = Pos2::new(panel_rect.min.x + 84.0, legend_center_y);
    panel_painter.circle_filled(energy_marker_center, 4.0, separator_neutral_color);
    panel_painter.text(
        Pos2::new(panel_rect.min.x + 93.0, legend_center_y),
        Align2::LEFT_CENTER,
        "Energy",
        FontId::proportional(11.0),
        surface_text_color,
    );

    let bottom_plot_padding = 14.0;
    let plot_left_x = panel_rect.min.x + 34.0;
    let plot_right_x = panel_rect.max.x - 14.0;
    let plot_top_y = panel_rect.min.y + header_height + 26.0;
    let plot_bottom_y = footer_band_rect.min.y - bottom_plot_padding;

    if plot_right_x <= plot_left_x || plot_bottom_y <= plot_top_y || day_count == 0 {
        return;
    }

    let plot_height = plot_bottom_y - plot_top_y;
    let plot_width = plot_right_x - plot_left_x;

    for score_tick in [0u8, 5, 10] {
        let vertical_fraction = score_tick as f32 / 10.0;
        let tick_y = plot_bottom_y - vertical_fraction * plot_height;
        panel_painter.line_segment(
            [Pos2::new(plot_left_x, tick_y), Pos2::new(plot_right_x, tick_y)],
            Stroke::new(1.0_f32, separator_neutral_color),
        );
        panel_painter.text(
            Pos2::new(plot_left_x - 6.0, tick_y),
            Align2::RIGHT_CENTER,
            score_tick.to_string(),
            FontId::proportional(9.5),
            surface_text_color,
        );
    }

    let compute_day_x_position = |day_index: usize| -> f32 {
        if day_count <= 1 {
            plot_left_x + plot_width * 0.5
        } else {
            plot_left_x + (day_index as f32 / (day_count - 1) as f32) * plot_width
        }
    };

    for day_index in 0..day_count {
        if day_index % 2 == 0 || day_index + 1 == day_count {
            panel_painter.text(
                Pos2::new(compute_day_x_position(day_index), footer_band_rect.center().y),
                Align2::CENTER_CENTER,
                (day_index + 1).to_string(),
                FontId::proportional(9.5),
                accent_band_text_color,
            );
        }
    }

    draw_wellness_metric_polyline_series(
        &panel_painter,
        daily_energy_scores,
        day_count,
        &compute_day_x_position,
        plot_bottom_y,
        plot_height,
        separator_neutral_color,
        2.6,
    );
    draw_wellness_metric_polyline_series(
        &panel_painter,
        daily_mood_scores,
        day_count,
        &compute_day_x_position,
        plot_bottom_y,
        plot_height,
        primary_accent_color,
        2.0,
    );
}

fn draw_wellness_metric_polyline_series<F>(
    painter: &egui::Painter,
    daily_scores: &[u8],
    day_count: usize,
    compute_day_x_position: &F,
    plot_bottom_y: f32,
    plot_height: f32,
    series_color: Color32,
    line_thickness: f32,
) where
    F: Fn(usize) -> f32,
{
    let mut previous_point: Option<Pos2> = None;
    for day_index in 0..day_count {
        let day_score = daily_scores.get(day_index).copied().unwrap_or(0);
        if day_score == 0 {
            previous_point = None;
            continue;
        }
        let clamped_score = day_score.min(10) as f32;
        let current_point = Pos2::new(
            compute_day_x_position(day_index),
            plot_bottom_y - (clamped_score / 10.0) * plot_height,
        );
        if let Some(previous_pos) = previous_point {
            painter.line_segment(
                [previous_pos, current_point],
                Stroke::new(line_thickness, series_color),
            );
        }
        painter.circle_filled(current_point, 3.2, series_color);
        previous_point = Some(current_point);
    }
}
