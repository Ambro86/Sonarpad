//! Public YouTube comments use the WEB catalog's next endpoint, not the player.
use super::{continuation, find, post, s, walk};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct YoutubeComment {
    pub id: String,
    pub parent: String,
    pub author: String,
    pub text: String,
    pub time_text: String,
}

fn initial_token(data: &Value) -> Option<String> {
    let mut result = None;
    walk(data, 0, &mut |node| {
        let section = &node["itemSectionRenderer"];
        if section["sectionIdentifier"] == "comment-item-section"
            || section["targetId"] == "comments-section"
        {
            result = continuation(&section["contents"]);
        }
        result.is_none()
    });
    result
}

fn rows(data: &Value) -> impl Iterator<Item = &Value> {
    ["onResponseReceivedEndpoints", "onResponseReceivedActions"]
        .into_iter()
        .flat_map(|key| data[key].as_array().into_iter().flatten())
        .flat_map(|action| {
            [
                "reloadContinuationItemsCommand",
                "appendContinuationItemsAction",
            ]
            .into_iter()
            .flat_map(|key| {
                action[key]["continuationItems"]
                    .as_array()
                    .into_iter()
                    .flatten()
            })
        })
}

fn load(
    initial: &Value,
    limit: Option<usize>,
    mut next: impl FnMut(&str) -> Result<Value, String>,
) -> Result<(Vec<YoutubeComment>, bool), String> {
    let Some(token) = initial_token(initial) else {
        return Ok((Vec::new(), false));
    };
    let mut pending = VecDeque::from([("root".to_string(), token)]);
    let mut tokens = HashSet::new();
    let mut ids = HashSet::new();
    let mut comments = Vec::new();
    let mut roots = 0;
    let mut more = false;
    while let Some((parent, token)) = pending.pop_front() {
        if !tokens.insert(token.clone()) {
            continue;
        }
        let data = next(&token)?;
        let before = comments.len();
        let mut next_page = None;
        // The ordered rows only contain keys. Text and authors arrive separately.
        let entities: HashMap<_, _> = data["frameworkUpdates"]["entityBatchUpdate"]["mutations"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                let entity = &m["payload"]["commentEntityPayload"];
                Some((entity["key"].as_str()?, entity))
            })
            .collect();
        for row in rows(&data) {
            if let Some(item) = row.get("continuationItemRenderer") {
                next_page = find(item, &["continuationCommand"])
                    .and_then(|cmd| cmd["token"].as_str())
                    .filter(|t| !t.is_empty());
                continue;
            }
            let thread = row.get("commentThreadRenderer").unwrap_or(row);
            let view = &thread["commentViewModel"];
            let key = s(&view.get("commentViewModel").unwrap_or(view)["commentKey"]);
            let Some(entity) = entities.get(key) else {
                continue;
            };
            let props = &entity["properties"];
            let id = s(&props["commentId"]);
            let text = s(&props["content"]["content"]).trim();
            if id.is_empty() || text.is_empty() || !ids.insert(id.to_owned()) {
                continue;
            }
            if parent == "root" {
                if limit.is_some_and(|max| roots >= max) {
                    more = true;
                    break;
                }
                roots += 1;
            }
            comments.push(YoutubeComment {
                id: id.into(),
                parent: parent.clone(),
                author: s(&entity["author"]["displayName"]).trim().into(),
                text: text.into(),
                time_text: s(&props["publishedTime"]).trim().into(),
            });
            if let Some(token) = continuation(&thread["replies"]) {
                pending.push_back((id.to_owned(), token));
            }
        }
        // Some empty or repeated pages return a different token for the same items.
        if comments.len() > before
            && let Some(token) = next_page
        {
            // The first view includes the first page of each thread. A popular
            // video may have hundreds of replies to a single pinned comment.
            if limit.is_some_and(|max| parent != "root" || roots >= max) {
                more = true;
            } else {
                pending.push_back((parent, token.to_owned()));
            }
        }
    }
    Ok((comments, more))
}

pub(crate) fn fetch(
    video_id: &str,
    locale: &str,
    limit: Option<usize>,
    cancelled: &std::sync::atomic::AtomicBool,
) -> Result<(Vec<YoutubeComment>, bool), String> {
    let request = |body: Value| {
        let send = |body| {
            if cancelled.load(std::sync::atomic::Ordering::Acquire) {
                return Err("Comments cancelled".into());
            }
            post(false, "next", body, locale)
        };
        match send(body.clone()) {
            Err(error) if error == super::CONNECTION_FAILED => send(body),
            result => result,
        }
    };
    let data = request(json!({"videoId":video_id}))?;
    load(&data, limit, |token| request(json!({"continuation":token})))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(token: &str) -> Value {
        json!({"continuationItemRenderer":{"continuationEndpoint":{"continuationCommand":{"token":token}}}})
    }

    fn initial() -> Value {
        json!([
            {"itemSectionRenderer":{"targetId":"related","contents":[cursor("wrong")]}},
            {"itemSectionRenderer":{"targetId":"comments-section","contents":[cursor("posts")]}}
        ])
    }

    fn page(id: &str, row: Value, token: &str) -> Value {
        json!({
            "onResponseReceivedEndpoints":[{"appendContinuationItemsAction":{
                "continuationItems":[row,cursor(token)]
            }}],
            "frameworkUpdates":{"entityBatchUpdate":{"mutations":[{"payload":{
                "commentEntityPayload":{"key":id,"author":{"displayName":"Author"},
                    "properties":{"commentId":id,"content":{"content":" Test "},"publishedTime":"1 giorno fa"}}
            }}]}}
        })
    }

    #[test]
    fn preview_preserves_threads_and_load_all_follows_reply_pages() -> Result<(), String> {
        for limit in [Some(1), None] {
            let (items, more) = load(&initial(), limit, |token| {
                Ok(match token {
                    "posts" => page(
                        "a",
                        json!({"commentThreadRenderer":{
                            "commentViewModel":{"commentViewModel":{"commentKey":"a"}},
                            "replies":{"contents":[cursor("replies")]}
                        }}),
                        "posts",
                    ),
                    "replies" => page("b", json!({"commentViewModel":{"commentKey":"b"}}), "next"),
                    "next" => page(
                        "c",
                        json!({"commentViewModel":{"commentKey":"c"}}),
                        "repeat",
                    ),
                    "repeat" => page("c", json!({"commentViewModel":{"commentKey":"c"}}), "wrong"),
                    _ => panic!("unexpected continuation"),
                })
            })?;
            assert_eq!(items.len(), if limit.is_some() { 2 } else { 3 });
            assert_eq!(more, limit.is_some());
            assert_eq!(items[0].parent, "root");
            assert_eq!(items[0].author, "Author");
            assert_eq!(items[0].time_text, "1 giorno fa");
            assert!(
                items[1..]
                    .iter()
                    .all(|c| c.parent == "a" && c.text == "Test")
            );
        }
        Ok(())
    }

    #[test]
    fn no_comments_does_not_follow_related_videos() -> Result<(), String> {
        let (items, more) = load(&initial()[0], Some(50), |_| panic!("wrong section"))?;
        assert!(items.is_empty() && !more);
        Ok(())
    }
}
