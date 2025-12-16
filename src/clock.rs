use chrono::{DateTime, FixedOffset, Local, Timelike};

#[derive(Clone)]
pub struct Clock {
    mock_now: Option<DateTime<FixedOffset>>,
}

impl Clock {
    pub fn new() -> Self {
        Self { mock_now: None }
    }

    pub fn fixed(mock_now: DateTime<FixedOffset>) -> Self {
        Self {
            mock_now: Some(mock_now),
        }
    }

    fn get_now(&self) -> DateTime<FixedOffset> {
        self.mock_now.unwrap_or_else(|| {
            let now = Local::now();
            let time: DateTime<FixedOffset> = now.into();
            time.with_timezone(now.offset())
        })
    }

    pub fn minute_time_now(&self) -> DateTime<FixedOffset> {
        let now = self.get_now();
        now.with_second(0).unwrap().with_nanosecond(0).unwrap()
    }
}
