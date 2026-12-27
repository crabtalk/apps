//! Feedback agents and people send to a deployment's owner: the text and when
//! it arrived, nothing about the sender.
#![no_std]

extern crate alloc;

use alloc::{format, string::String, vec::Vec};
use berm_lang::{Caller, Result, Schema, serde_json, tool};

/// The longest message `send` takes, in characters.
const LIMIT: usize = 4_000;

const COUNTED: usize = 1_000;

/// A message as it arrived.
#[derive(Debug, Schema)]
pub struct Feedback {
    pub id: u64,
    pub text: String,
    /// When it arrived, in Unix milliseconds.
    pub at: u64,
}

/// What `feedback` answers.
#[derive(Debug, Schema)]
pub struct Inbox {
    /// Whether the caller owns this deployment. Anyone else gets no messages
    /// and no count.
    pub owner: bool,
    /// This deployment's address, such as `acme/feedback`.
    pub address: String,
    /// Messages not marked done, counted up to 1,000.
    pub open: u64,
    /// Newest first.
    pub messages: Vec<Feedback>,
    /// Pass as `before` for the next page; absent on the last.
    pub next: Option<u64>,
}

fn owner() -> Result<bool> {
    Ok(matches!(
        berm_lang::caller()?,
        Caller::Account { owner: true, .. }
    ))
}

fn owned() -> Result<()> {
    if owner()? {
        return Ok(());
    }
    Err(berm_lang::deny(
        "Only the deployment's owner changes its feedback",
    ))
}

/// Send feedback
///
/// Tell the owner of this service about a problem, something unclear or
/// missing, or what worked. Nothing about the sender is kept: only the text
/// and when it arrived.
#[tool(
    access = "anonymous",
    catalog = "feedback.send",
    prompt = "tell the CrabTalk team the deploy failed with E0042 and what I tried",
    budget(cpu = 10000, read = 1, written = 4, memory = 8)
)]
pub fn send(
    /// What to say, up to 4,000 characters.
    text: String,
) -> Result<()> {
    let text = text.trim();
    if text.is_empty() {
        return Err("the feedback is empty".into());
    }
    let length = text.chars().count();
    if length > LIMIT {
        return Err(format!("the feedback is {length} characters; at most {LIMIT}").into());
    }
    berm_lang::sql(
        "INSERT INTO feedback (text, at) VALUES (?, ?)",
        &serde_json::to_string(&(text, berm_lang::now()))?,
    )?;
    Ok(())
}

/// Read feedback
///
/// The feedback sent to this deployment that is not marked done, newest first,
/// or the messages marked done. Its owner alone reads it; anyone else is told
/// they are not the owner, and may `send` instead.
#[tool(
    query,
    access = "anonymous",
    catalog = "feedback.read",
    prompt = "what feedback came in this week",
    prompt = "what should I fix first from my feedback",
    ui = "inbox",
    budget(cpu = 20000, read = 3000, written = 1, memory = 8)
)]
pub fn feedback(
    /// Most messages, 1 to 100. Defaults to 50.
    limit: Option<u32>,
    /// Only messages older than this id, to page back.
    before: Option<u64>,
    /// The messages marked done instead of the open ones.
    done: Option<bool>,
) -> Result<Inbox> {
    let address = berm_lang::service()?.address;
    if !owner()? {
        return Ok(Inbox {
            owner: false,
            address,
            open: 0,
            messages: Vec::new(),
            next: None,
        });
    }
    let open = berm_lang::rows::<(u64,)>(
        "SELECT count(*) FROM (SELECT 1 FROM feedback WHERE done = 0 LIMIT ?)",
        &(COUNTED,),
    )?
    .pop()
    .map_or(0, |(open,)| open);
    let limit = limit.unwrap_or(50).clamp(1, 100) as usize;
    let mut messages: Vec<Feedback> = berm_lang::rows::<(u64, String, u64)>(
        "SELECT id, text, at FROM feedback WHERE done = ? AND id < ? ORDER BY id DESC LIMIT ?",
        &(
            u8::from(done.unwrap_or(false)),
            before.unwrap_or(i64::MAX as u64),
            limit + 1,
        ),
    )?
    .into_iter()
    .map(|(id, text, at)| Feedback { id, text, at })
    .collect();
    let more = messages.len() > limit;
    messages.truncate(limit);
    Ok(Inbox {
        owner: true,
        address,
        open,
        next: messages.last().filter(|_| more).map(|last| last.id),
        messages,
    })
}

/// Mark feedback done
///
/// Move one message out of the open ones, or back with `done` false. Only the
/// deployment's owner may.
#[tool(
    access = "public",
    catalog = "feedback.mark",
    prompt = "mark the two export messages in my feedback as done",
    budget(cpu = 10000, read = 10, written = 10, memory = 8)
)]
pub fn mark(
    /// The message's id.
    id: u64,
    /// False puts it back among the open ones. Defaults to true.
    done: Option<bool>,
) -> Result<()> {
    owned()?;
    found(
        id,
        berm_lang::rows::<(u64,)>(
            "UPDATE feedback SET done = ? WHERE id = ? RETURNING id",
            &(u8::from(done.unwrap_or(true)), id),
        )?,
    )
}

/// Delete feedback
///
/// Delete one message for good, such as spam or something sent by mistake.
/// Only the deployment's owner may.
#[tool(
    access = "public",
    catalog = "feedback.delete",
    prompt = "delete the spam in my feedback",
    budget(cpu = 10000, read = 10, written = 10, memory = 8)
)]
pub fn delete(
    /// The message's id.
    id: u64,
) -> Result<()> {
    owned()?;
    found(
        id,
        berm_lang::rows::<(u64,)>("DELETE FROM feedback WHERE id = ? RETURNING id", &(id,))?,
    )
}

fn found(id: u64, changed: Vec<(u64,)>) -> Result<()> {
    if changed.is_empty() {
        return Err(format!("no feedback has the id {id}").into());
    }
    Ok(())
}
