use std::time::Duration;

use crate::cli::{Day, Part};
use crate::error::AppError;

/// Advent of Code over HTTP: input, puzzle page, and answers. Never retries.
pub struct Client {
    agent: ureq::Agent,
    base: String,
    session: Option<String>,
    user_agent: String,
}

impl Client {
    pub fn new(base: impl Into<String>, session: Option<String>, user_agent: impl Into<String>) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .max_redirects(0)
            .build();
        Client {
            agent: ureq::Agent::new_with_config(config),
            base: base.into().trim_end_matches('/').to_string(),
            session,
            user_agent: user_agent.into(),
        }
    }

    /// The personal puzzle input. 404 means the day is not unlocked yet.
    pub fn input(&self, year: i32, day: Day) -> Result<String, AppError> {
        self.get(&format!("/{year}/day/{}/input", day.n()), day, |missing| {
            format!("day {missing} is not unlocked yet")
        })
    }

    /// The puzzle page, as HTML — both parts once they are unlocked.
    pub fn page(&self, year: i32, day: Day) -> Result<String, AppError> {
        self.get(&format!("/{year}/day/{}", day.n()), day, |missing| {
            format!("puzzle page for day {missing} is not available")
        })
    }

    /// Post an answer. The reply is AoC's answer page; nothing is retried.
    pub fn submit(&self, year: i32, day: Day, part: Part, answer: &str) -> Result<String, AppError> {
        let cookie = self.cookie()?;
        let url = format!("{}/{year}/day/{}/answer", self.base, day.n());
        let response = self
            .agent
            .post(&url)
            .header("Cookie", &cookie)
            .header("User-Agent", &self.user_agent)
            .send_form([("level", part.level()), ("answer", answer.trim())])
            .map_err(|err| describe(err, day))?;
        let status = response.status().as_u16();
        if status == 302 || status == 500 {
            return Err(session_rejected());
        }
        let mut response = response;
        response
            .body_mut()
            .read_to_string()
            .map_err(|err| AppError::network(format!("cannot read AoC's answer for day {}: {err}", day.n())))
    }

    fn get(
        &self,
        path: &str,
        day: Day,
        not_found: impl Fn(u8) -> String,
    ) -> Result<String, AppError> {
        let cookie = self.cookie()?;
        let url = format!("{}{path}", self.base);
        let response = self
            .agent
            .get(&url)
            .header("Cookie", &cookie)
            .header("User-Agent", &self.user_agent)
            .call();
        let mut response = match response {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => {
                return Err(AppError::network(not_found(day.n())));
            }
            Err(err) => return Err(describe(err, day)),
        };
        let status = response.status().as_u16();
        if status == 302 || status == 500 {
            return Err(session_rejected());
        }
        response
            .body_mut()
            .read_to_string()
            .map_err(|err| AppError::network(format!("cannot read AoC's response for day {}: {err}", day.n())))
    }

    fn cookie(&self) -> Result<String, AppError> {
        self.session
            .as_deref()
            .filter(|session| !session.is_empty())
            .map(|session| format!("session={session}"))
            .ok_or_else(|| {
                AppError::network("no AoC session cookie — set AOC_SESSION in .env")
            })
    }
}

fn session_rejected() -> AppError {
    AppError::network("AoC rejected the session cookie — check AOC_SESSION in .env")
}

fn describe(err: ureq::Error, day: Day) -> AppError {
    match err {
        ureq::Error::StatusCode(302) | ureq::Error::StatusCode(500) => session_rejected(),
        ureq::Error::StatusCode(code) => {
            AppError::network(format!("AoC returned HTTP {code} for day {}", day.n()))
        }
        other => AppError::network(format!(
            "cannot reach adventofcode.com for day {}: {other}",
            day.n()
        )),
    }
}
