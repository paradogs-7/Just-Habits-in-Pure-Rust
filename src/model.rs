use chrono::{Datelike, Local, NaiveDate};
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

pub const MONTH_DISPLAY_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn select_contrasting_text_color(background_color: Color32) -> Color32 {
    let perceived_luminance = (background_color.r() as u32 * 299
        + background_color.g() as u32 * 587
        + background_color.b() as u32 * 114)
        / 1000;
    if perceived_luminance < 128 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorThemePalette {
    #[serde(alias = "primary")]
    pub primary_accent_rgb: [u8; 3],
    #[serde(alias = "secondary")]
    pub panel_surface_rgb: [u8; 3],
    #[serde(alias = "neutral")]
    pub separator_neutral_rgb: [u8; 3],
}

impl Default for ColorThemePalette {
    fn default() -> Self {
        Self {
            primary_accent_rgb: [18, 18, 18],
            panel_surface_rgb: [255, 255, 255],
            separator_neutral_rgb: [184, 184, 184],
        }
    }
}

impl ColorThemePalette {
    pub fn primary_accent_color(&self) -> Color32 {
        Color32::from_rgb(
            self.primary_accent_rgb[0],
            self.primary_accent_rgb[1],
            self.primary_accent_rgb[2],
        )
    }

    pub fn panel_surface_color(&self) -> Color32 {
        Color32::from_rgb(
            self.panel_surface_rgb[0],
            self.panel_surface_rgb[1],
            self.panel_surface_rgb[2],
        )
    }

    pub fn separator_neutral_color(&self) -> Color32 {
        Color32::from_rgb(
            self.separator_neutral_rgb[0],
            self.separator_neutral_rgb[1],
            self.separator_neutral_rgb[2],
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedHabit {
    #[serde(alias = "name")]
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyTrackingRecord {
    #[serde(alias = "checks")]
    pub habit_completion_grid: Vec<Vec<bool>>,
    #[serde(alias = "mood")]
    pub daily_mood_scores: Vec<u8>,
    #[serde(alias = "energy")]
    pub daily_energy_scores: Vec<u8>,
}

impl MonthlyTrackingRecord {
    pub fn create_empty_for_month(habit_count: usize, day_count: usize) -> Self {
        Self {
            habit_completion_grid: vec![vec![false; day_count]; habit_count],
            daily_mood_scores: vec![0; day_count],
            daily_energy_scores: vec![0; day_count],
        }
    }

    pub fn resize_to_match_habits_and_days(&mut self, habit_count: usize, day_count: usize) {
        self.habit_completion_grid
            .resize_with(habit_count, || vec![false; day_count]);
        for habit_row_days in &mut self.habit_completion_grid {
            habit_row_days.resize(day_count, false);
        }
        self.daily_mood_scores.resize(day_count, 0);
        self.daily_energy_scores.resize(day_count, 0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitTrackerStorage {
    #[serde(alias = "habits")]
    pub tracked_habits: Vec<TrackedHabit>,
    #[serde(alias = "months")]
    pub monthly_records: BTreeMap<String, MonthlyTrackingRecord>,
    #[serde(default, alias = "palette")]
    pub color_theme_palette: ColorThemePalette,
    #[serde(default, alias = "last_year")]
    pub last_selected_year: Option<i32>,
    #[serde(default, alias = "last_month")]
    pub last_selected_month: Option<u32>,
}

impl Default for HabitTrackerStorage {
    fn default() -> Self {
        let default_habit_titles = vec![
            "Wake up at 05:00",
            "Gym",
            "Reading / Learning",
            "Day Planning",
            "Project Work",
            "Social Media Detox",
            "Goal Journaling",
            "Cold Shower",
            "Meditation",
            "Sleep 8 Hours",
        ]
        .into_iter()
        .map(|habit_title| TrackedHabit {
            title: habit_title.to_string(),
        })
        .collect();

        Self {
            tracked_habits: default_habit_titles,
            monthly_records: BTreeMap::new(),
            color_theme_palette: ColorThemePalette::default(),
            last_selected_year: None,
            last_selected_month: None,
        }
    }
}

impl HabitTrackerStorage {
    pub fn json_file_path() -> PathBuf {
        PathBuf::from("data.json")
    }

    pub fn load_from_disk_or_default() -> Self {
        let storage_file_path = Self::json_file_path();
        if let Ok(serialized_content) = fs::read_to_string(storage_file_path) {
            if let Ok(loaded_storage) = serde_json::from_str::<Self>(&serialized_content) {
                return loaded_storage;
            }
        }
        Self::default()
    }

    pub fn save_to_disk(&self) {
        if let Ok(formatted_json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(Self::json_file_path(), formatted_json);
        }
    }

    pub fn format_month_storage_key(year: i32, month: u32) -> String {
        format!("{:04}-{:02}", year, month)
    }

    pub fn get_or_create_month_record(
        &mut self,
        year: i32,
        month: u32,
    ) -> &mut MonthlyTrackingRecord {
        let month_storage_key = Self::format_month_storage_key(year, month);
        let day_count = count_days_in_calendar_month(year, month) as usize;
        let habit_count = self.tracked_habits.len();
        let month_record = self
            .monthly_records
            .entry(month_storage_key)
            .or_insert_with(|| MonthlyTrackingRecord::create_empty_for_month(habit_count, day_count));
        month_record.resize_to_match_habits_and_days(habit_count, day_count);
        month_record
    }

    pub fn append_new_habit(&mut self, raw_habit_title: String) {
        let trimmed_title = raw_habit_title.trim();
        if trimmed_title.is_empty() {
            return;
        }
        self.tracked_habits.push(TrackedHabit {
            title: trimmed_title.to_string(),
        });
        for month_record in self.monthly_records.values_mut() {
            let day_count = month_record.daily_mood_scores.len();
            month_record
                .habit_completion_grid
                .push(vec![false; day_count]);
        }
    }

    pub fn delete_habit_at_index(&mut self, habit_index: usize) {
        if habit_index >= self.tracked_habits.len() {
            return;
        }
        self.tracked_habits.remove(habit_index);
        for month_record in self.monthly_records.values_mut() {
            if habit_index < month_record.habit_completion_grid.len() {
                month_record.habit_completion_grid.remove(habit_index);
            }
        }
    }
}

pub fn get_current_calendar_year_and_month() -> (i32, u32) {
    let today_local_date = Local::now().date_naive();
    (today_local_date.year(), today_local_date.month())
}

pub fn count_days_in_calendar_month(year: i32, month: u32) -> u32 {
    let (next_month_year, next_month_number) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let month_start_date = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let next_month_start_date =
        NaiveDate::from_ymd_opt(next_month_year, next_month_number, 1).unwrap();
    (next_month_start_date - month_start_date).num_days() as u32
}

pub fn calculate_daily_habit_completion_ratios(
    month_record: &MonthlyTrackingRecord,
    day_count: usize,
) -> Vec<f32> {
    let habit_count = month_record.habit_completion_grid.len();
    if habit_count == 0 {
        return vec![0.0; day_count];
    }
    (0..day_count)
        .map(|day_index| {
            let completed_habits_on_day = month_record
                .habit_completion_grid
                .iter()
                .filter(|habit_days| habit_days.get(day_index).copied().unwrap_or(false))
                .count();
            completed_habits_on_day as f32 / habit_count as f32
        })
        .collect()
}

pub fn calculate_weekly_habit_completion_ratios(
    month_record: &MonthlyTrackingRecord,
    day_count: usize,
) -> Vec<(String, f32)> {
    let habit_count = month_record.habit_completion_grid.len();
    let mut weekly_ratios = Vec::new();
    let mut week_number = 1;
    let mut week_start_day = 0;
    while week_start_day < day_count {
        let week_end_day = (week_start_day + 7).min(day_count);
        let days_in_week_span = week_end_day - week_start_day;
        let total_possible_checks = habit_count * days_in_week_span;
        let completion_ratio = if total_possible_checks == 0 {
            0.0
        } else {
            let mut completed_checks = 0usize;
            for habit_days in &month_record.habit_completion_grid {
                for day_index in week_start_day..week_end_day {
                    if habit_days.get(day_index).copied().unwrap_or(false) {
                        completed_checks += 1;
                    }
                }
            }
            completed_checks as f32 / total_possible_checks as f32
        };
        weekly_ratios.push((format!("week {}", week_number), completion_ratio));
        week_start_day = week_end_day;
        week_number += 1;
    }
    weekly_ratios
}

pub fn calculate_monthly_overall_completion_summary(
    month_record: &MonthlyTrackingRecord,
    day_count: usize,
) -> (usize, usize, usize, f32) {
    let total_goal_checks = month_record.habit_completion_grid.len() * day_count;
    let mut total_completed_checks = 0usize;
    for habit_days in &month_record.habit_completion_grid {
        for day_index in 0..day_count {
            if habit_days.get(day_index).copied().unwrap_or(false) {
                total_completed_checks += 1;
            }
        }
    }
    let remaining_checks = total_goal_checks.saturating_sub(total_completed_checks);
    let completion_ratio = if total_goal_checks == 0 {
        0.0
    } else {
        total_completed_checks as f32 / total_goal_checks as f32
    };
    (
        total_goal_checks,
        total_completed_checks,
        remaining_checks,
        completion_ratio,
    )
}

pub fn calculate_single_habit_monthly_statistics(
    month_record: &MonthlyTrackingRecord,
    habit_index: usize,
    day_count: usize,
) -> (usize, usize, usize, f32) {
    let completed_day_count = month_record
        .habit_completion_grid
        .get(habit_index)
        .map(|habit_days| habit_days.iter().take(day_count).filter(|&&checked| checked).count())
        .unwrap_or(0);
    let remaining_day_count = day_count.saturating_sub(completed_day_count);
    let completion_ratio = if day_count == 0 {
        0.0
    } else {
        completed_day_count as f32 / day_count as f32
    };
    (
        day_count,
        completed_day_count,
        remaining_day_count,
        completion_ratio,
    )
}

pub fn calculate_average_recorded_wellness_score(
    daily_scores: &[u8],
    day_count: usize,
) -> Option<f32> {
    let mut score_sum = 0u32;
    let mut recorded_day_count = 0u32;
    for &score in daily_scores.iter().take(day_count) {
        if score > 0 {
            score_sum += score as u32;
            recorded_day_count += 1;
        }
    }
    if recorded_day_count == 0 {
        None
    } else {
        Some(score_sum as f32 / recorded_day_count as f32)
    }
}
