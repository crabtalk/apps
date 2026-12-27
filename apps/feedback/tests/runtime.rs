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
        3,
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
async fn empty_and_overlong_feedback_is_refused() -> Result<()> {
    let host = TestHost::open(1_000).await?;
    host.deploy(SERVICE, &test::build("crab-feedback")?).await?;
    for text in ["   ".to_owned(), "x".repeat(4_001)] {
        assert!(
            call(&host, "send", json!({"text": text}), None)
                .await
                .is_err()
        );
    }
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
