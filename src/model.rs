use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    Light,
    #[default]
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    #[default]
    Ru,
    En,
    Hy,
    El,
    Zh,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::Ru,
        Language::En,
        Language::Hy,
        Language::El,
        Language::Zh,
    ];

    pub fn native_name(self) -> &'static str {
        match self {
            Language::Ru => "Русский",
            Language::En => "English",
            Language::Hy => "Հայերեն",
            Language::El => "Ελληνικά",
            Language::Zh => "中文",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::Ru => "ru",
            Language::En => "en",
            Language::Hy => "hy",
            Language::El => "el",
            Language::Zh => "zh",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "ru" => Some(Language::Ru),
            "en" => Some(Language::En),
            "hy" => Some(Language::Hy),
            "el" => Some(Language::El),
            "zh" => Some(Language::Zh),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Entry {
    pub trigger: String,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppData {
    pub theme: Theme,
    #[serde(default)]
    pub language: Language,
    pub started: String,
    pub relapses: BTreeMap<String, Entry>,
    pub victories: u32,
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

impl AppData {
    pub fn new() -> Self {
        Self {
            theme: Theme::Dark,
            language: Language::Ru,
            started: today().format("%Y-%m-%d").to_string(),
            relapses: BTreeMap::new(),
            victories: 0,
        }
    }

    pub fn mark_relapse(&mut self, date: NaiveDate, trigger: String, note: String) {
        let key = date.format("%Y-%m-%d").to_string();
        self.relapses.insert(key, Entry { trigger, note });
    }

    pub fn remove_relapse(&mut self, date: NaiveDate) -> bool {
        let key = date.format("%Y-%m-%d").to_string();
        self.relapses.remove(&key).is_some()
    }

    pub fn entry(&self, date: NaiveDate) -> Option<&Entry> {
        let key = date.format("%Y-%m-%d").to_string();
        self.relapses.get(&key)
    }

    pub fn started_date(&self) -> NaiveDate {
        parse_date(&self.started).unwrap_or_else(today)
    }

    pub fn last_relapse(&self) -> Option<NaiveDate> {
        self.relapses.keys().next_back().and_then(|k| parse_date(k))
    }

    pub fn current_streak(&self) -> i64 {
        let base = self.last_relapse().unwrap_or_else(|| self.started_date());
        (today() - base).num_days().max(0)
    }

    pub fn best_streak(&self) -> i64 {
        let mut prev = self.started_date();
        let mut best: i64 = 0;
        for date in self.relapses.keys().filter_map(|k| parse_date(k)) {
            let gap = (date - prev).num_days();
            if gap > best {
                best = gap;
            }
            if date > prev {
                prev = date;
            }
        }
        let tail = (today() - prev).num_days();
        if tail > best {
            best = tail;
        }
        best.max(0)
    }
}
