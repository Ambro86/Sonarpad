use super::*;
// Navigation is scoped to one search. Returning to a previous page reuses its
// service replies, including the temporary booking, without submitting again.
#[derive(Default)]
pub(super) struct History {
    steps: Vec<Step>,
    cursor: usize,
    target: usize,
    pub active: bool,
}
enum Step {
    Reply(Request, Value),
    Input {
        title: String,
        answer: Answer,
        checkpoint: bool,
    },
}
impl History {
    pub fn start(&mut self) {
        *self = Self {
            active: true,
            ..Default::default()
        };
    }
    pub fn back(&mut self) -> String {
        if !self.active {
            return "back".into();
        }
        if let Some(i) = self.steps[..self.cursor].iter().rposition(|s| {
            matches!(
                s,
                Step::Input {
                    checkpoint: true,
                    ..
                }
            )
        }) {
            self.target = i;
            self.cursor = 0;
            "rewind".into()
        } else {
            "edit".into()
        }
    }
    pub fn recall(&mut self, req: &Request) -> Option<Value> {
        if let Some(Step::Reply(saved, v)) = self.steps.get(self.cursor)
            && saved == req
        {
            self.cursor += 1;
            return Some(v.clone());
        }
        None
    }
    pub fn remember(&mut self, r: Request, v: Value) {
        self.steps.truncate(self.cursor);
        self.steps.push(Step::Reply(r, v));
        self.cursor += 1;
    }
    pub fn input(&mut self, title: &str, fields: &mut [Field]) -> Option<Answer> {
        if let Some(Step::Input {
            title: old, answer, ..
        }) = self.steps.get(self.cursor)
            && old == title
        {
            if self.cursor < self.target {
                self.cursor += 1;
                return Some(answer.clone());
            }
            for f in fields {
                f.restore(&answer.values);
            }
        }
        None
    }
    pub fn answered(&mut self, title: &str, a: &Answer, checkpoint: bool) -> TravelResult<()> {
        if matches!(self.steps.get(self.cursor),Some(Step::Input{title:old,answer,..}) if old==title && a==answer)
        {
            self.cursor += 1;
            return Ok(());
        }
        // An edited choice must never silently resubmit a booking or reuse an earlier
        // search ID for different cities. Return to the search form for a new session.
        if self.steps[self.cursor..].iter().any(|s|matches!(s,Step::Reply(req,_) if matches!(req.route.as_str(),"/v1/search"|"/v1/bookings"|"/v1/booking/passengers"))){return Err("edit".into());}
        self.steps.truncate(self.cursor);
        self.steps.push(Step::Input {
            title: title.into(),
            answer: a.clone(),
            checkpoint,
        });
        self.cursor += 1;
        Ok(())
    }
}
