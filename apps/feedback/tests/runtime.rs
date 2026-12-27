//! Anyone sends feedback with no sign-in; the deployment's owner alone reads it,
//! newest first, and clears it.

use anyhow::Result;
use axum::http::HeaderMap;
use berm_api::{Output, host::Caller};
use berm_host::test::{self, TestHost};
use serde_json::{Value, json};

const SERVICE: &str = "crabtalk/feedback";

async fn call(host: &TestHost, tool: &str, args: Value, caller: Option<Value>) -> Result<Value> {
    let caller = caller.map(serde_json::from_value::<Caller>).transpose()?;
    let called = host
        .host
        .outside(
            SERVICE,
            tool,
            false,
            serde_json::to_vec(&args)?,
            caller,
            HeaderMap::new(),
        )
        .await
        .map_err(|denied| {
            anyhow::anyhow!("{} {:?} {}", denied.status, denied.explain, denied.message)
        })?;
    match called
        .into_output()
        .map_err(|denied| anyhow::anyhow!("{}", denied.message))?
        .1
    {
        Output::Done(result) if result.is_empty() => Ok(Value::Null),
        Output::Done(result) => Ok(serde_json::from_str(&result)?),
        Output::Failed(failure) => anyhow::bail!("{failure}"),
    }
}

#[tokio::test]
async fn anyone_sends_and_the_owner_alone_reads_newest_first() -> Result<()> {
    let host = TestHost::open(1_000).await?;
    host.deploy(SERVICE, &test::build("crab-feedback")?).await?;

    call(
        &host,
        "send",
        json!({"text": "  deploy failed with E0042  "}),
        None,
    )
    .await?;
    host.advance(1_000);
    call(
        &host,
        "send",
        json!({"text": "the crons guide is clear"}),
        Some(json!({"id": "bob"})),
    )
    .await?;

    let read = call(
        &host,
        "feedback",
        json!({}),
        Some(json!({"id": "crabtalk"})),
    )
    .await?;
    assert_eq!(read["messages"][0]["text"], "the crons guide is clear");
    assert_eq!(read["messages"][1]["text"], "deploy failed with E0042");
    assert_eq!(read["messages"][1]["at"], 1_000);
    assert_eq!(
        read["messages"][0].as_object().unwrap().len(),
        4,
        "nothing about the sender"
    );

    let older = call(
        &host,
        "feedback",
        json!({"before": read["messages"][0]["id"]}),
        Some(json!({"id": "crabtalk"})),
    )
    .await?;
    assert_eq!(older["messages"].as_array().unwrap().len(), 1);

    let member = call(
        &host,
        "feedback",
        json!({}),
        Some(json!({"id": "alice", "member": true})),
    )
    .await?;
    assert_eq!(member, read, "a member of the owning org reads it");

    for caller in [
        None,
        Some(json!({"id": "bob"})),
        Some(json!({"id": "crabtalk", "app": "site"})),
    ] {
        let shown = call(&host, "feedback", json!({}), caller.clone()).await?;
        assert_eq!(shown["owner"], false, "{caller:?}");
        assert_eq!(shown["open"], 0, "{caller:?}");
        assert_eq!(shown["messages"], json!([]), "{caller:?}");
    }
    Ok(())
}

#[tokio::test]
async fn empty_feedback_is_skipped_and_overlong_refused() -> Result<()> {
    let host = TestHost::open(1_000).await?;
    host.deploy(SERVICE, &test::build("crab-feedback")?).await?;
    for text in ["", "   "] {
        call(&host, "send", json!({"text": text}), None).await?;
    }
    assert!(
        call(&host, "send", json!({"text": "x".repeat(4_001)}), None)
            .await
            .is_err()
    );
    let read = call(
        &host,
        "feedback",
        json!({}),
        Some(json!({"id": "crabtalk"})),
    )
    .await?;
    assert_eq!(read["messages"], json!([]));
    Ok(())
}

#[tokio::test]
async fn the_owner_alone_marks_done_and_deletes() -> Result<()> {
    let host = TestHost::open(1_000).await?;
    host.deploy(SERVICE, &test::build("crab-feedback")?).await?;
    let owner = Some(json!({"id": "crabtalk"}));
    for text in ["first", "second", "third"] {
        call(&host, "send", json!({"text": text}), None).await?;
    }
    let page = call(&host, "feedback", json!({"limit": 2}), owner.clone()).await?;
    assert_eq!(page["open"], 3);
    assert_eq!(page["next"], page["messages"][1]["id"]);
    let rest = call(
        &host,
        "feedback",
        json!({"limit": 2, "before": page["next"]}),
        owner.clone(),
    )
    .await?;
    assert_eq!(rest["messages"][0]["text"], "first");
    assert!(rest["next"].is_null());

    let id = &page["messages"][0]["id"];
    for tool in ["mark", "delete"] {
        for caller in [
            None,
            Some(json!({"id": "bob"})),
            Some(json!({"id": "crabtalk", "app": "site"})),
        ] {
            assert!(
                call(&host, tool, json!({"id": id}), caller.clone())
                    .await
                    .is_err(),
                "{tool} {caller:?}"
            );
        }
    }

    call(&host, "mark", json!({"id": id}), owner.clone()).await?;
    let open = call(&host, "feedback", json!({}), owner.clone()).await?;
    assert_eq!(open["open"], 2);
    assert_eq!(open["messages"].as_array().unwrap().len(), 2);
    let done = call(&host, "feedback", json!({"done": true}), owner.clone()).await?;
    assert_eq!(done["messages"][0]["text"], "third");

    call(
        &host,
        "mark",
        json!({"id": id, "done": false}),
        owner.clone(),
    )
    .await?;
    let open = call(&host, "feedback", json!({}), owner.clone()).await?;
    assert_eq!(open["open"], 3);

    call(&host, "delete", json!({"id": id}), owner.clone()).await?;
    let open = call(&host, "feedback", json!({}), owner.clone()).await?;
    assert_eq!(open["open"], 2);
    for tool in ["mark", "delete"] {
        assert!(
            call(&host, tool, json!({"id": id}), owner.clone())
                .await
                .is_err(),
            "{tool} on a message that is gone"
        );
    }
    Ok(())
}

#[tokio::test]
async fn a_period_answers_what_arrived_in_it_done_or_not() -> Result<()> {
    let host = TestHost::open(1_000).await?;
    host.deploy(SERVICE, &test::build("crab-feedback")?).await?;
    let owner = Some(json!({"id": "crabtalk"}));
    for text in ["one", "two", "three", "four"] {
        call(&host, "send", json!({"text": text}), None).await?;
        host.advance(1_000);
    }
    let all = call(&host, "feedback", json!({}), owner.clone()).await?;
    let three = &all["messages"][1]["id"];
    call(&host, "mark", json!({"id": three}), owner.clone()).await?;

    let read = async |args: Value| -> Result<(Vec<String>, Value, Value)> {
        let read = call(&host, "feedback", args, owner.clone()).await?;
        let texts = read["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|message| message["text"].as_str().unwrap().to_owned())
            .collect();
        Ok((texts, read["open"].clone(), read["next"].clone()))
    };
    let period = json!({"since": "1970-01-01T08:00:02+08:00", "until": "1970-01-01T00:00:04Z"});
    let (texts, open, _) = read(period.clone()).await?;
    assert_eq!(texts, ["three", "two"]);
    assert_eq!(open, 1);

    let with = |key: &str, value: Value| {
        let mut args = period.clone();
        args[key] = value;
        args
    };
    assert_eq!(read(with("done", json!(true))).await?.0, ["three"]);
    assert_eq!(read(with("done", json!(false))).await?.0, ["two"]);
    let (texts, _, next) = read(with("limit", json!(1))).await?;
    assert_eq!(texts, ["three"]);
    assert_eq!(read(with("before", next)).await?.0, ["two"]);

    assert_eq!(
        read(json!({"since": "1970-01-01T00:00:03Z"})).await?.0,
        ["four", "three"]
    );
    assert!(read(json!({"since": "2026-12-21"})).await?.0.is_empty());
    for time in ["this week", "now", "12", ""] {
        assert!(read(json!({"since": time})).await.is_err(), "{time:?}");
    }
    Ok(())
}
