//!
//! @package Showcase-Workflow-Engines
//!
//! @file Workflow handlers
//! @copyright 2026-present Christoph Kappel <christoph@unexist.dev>
//! @version $Id$
//!
//! This program can be distributed under the terms of the GNU GPLv2.
//! See the file LICENSE for details.
//!
use std::{
    sync::atomic::{AtomicI32, Ordering},
    time::Duration,
};

use dapr::workflow::{
    ActivityContext, ActivityContextExt, ActivityOptions, RegistryExt, RetryPolicy, WorkflowClient,
    WorkflowContext, WorkflowContextExt, WorkflowError,
};
use log::info;
use stdext::function_name;

use crate::todo::Todo;

pub const TODO_WORKFLOW: &str = "TodoWorkflow";
pub const TODO_EVENT: &str = "TodoEvent";
const SUCCESS_ACTIVITY: &str = "SuccessActivity";
const FAIL_ACTIVITY: &str = "FailActivity";

static FAIL_RETRIES: AtomicI32 = AtomicI32::new(0);

async fn test_workflow(ctx: WorkflowContext) -> dapr::workflow::Result<Option<String>> {
    let input: String = ctx.get_input_typed()?;
    let _: String = ctx
        .call_activity_typed(SUCCESS_ACTIVITY, input.clone())
        .await?;

    let event_payload: String = ctx
        .wait_for_external_event_typed(TODO_EVENT, Some(Duration::from_secs(60)))
        .await?;

    if !ctx.is_replaying() {
        info!("Workflow received event payload: {event_payload}");
    }

    let output: String = ctx.call_activity_typed(SUCCESS_ACTIVITY, input).await?;

    let retry_policy = RetryPolicy::new(3, Duration::from_millis(100))
        .with_backoff_coefficient(2.0)
        .with_max_retry_interval(Duration::from_secs(1));

    let fail_result = ctx
        .call_activity_with_options_typed::<String>(
            FAIL_ACTIVITY,
            ActivityOptions::new().with_retry_policy(retry_policy),
        )
        .await;

    if fail_result.is_ok() {
        return Err(WorkflowError::Other(
            "Unexpected no error executing fail activity".to_string(),
        ));
    }

    Ok(Some(serde_json::to_string(&output)?))
}

async fn success_activity(
    ctx: ActivityContext,
    input: Option<String>,
) -> dapr::workflow::Result<Option<String>> {
    let input: String = ctx.get_input(input.as_deref())?;
    let mut todo: Todo = serde_json::from_str(&input)?;

    todo.done = !todo.done;

    let message = format!("todo={}", todo);

    info!("{}: input: {}", function_name!(), message);

    Ok(Some(serde_json::to_string(&todo)?))
}

async fn fail_activity(
    _ctx: ActivityContext,
    _input: Option<String>,
) -> dapr::workflow::Result<Option<String>> {
    let retries = FAIL_RETRIES.fetch_add(1, Ordering::SeqCst);

    let message = format!("Activity error retries={}", retries);

    info!("{}: {}", function_name!(), message);

    Err(WorkflowError::Other(message))
}

pub fn create_client() -> impl Future<Output = anyhow::Result<WorkflowClient>> {
    async {
        let mut workflow_client = WorkflowClient::new().await?;

        /* Register workflow and activities */
        workflow_client
            .registry_mut()
            .add_workflow(TODO_WORKFLOW, test_workflow);

        workflow_client
            .registry_mut()
            .add_activity(SUCCESS_ACTIVITY, success_activity);

        workflow_client
            .registry_mut()
            .add_activity(FAIL_ACTIVITY, fail_activity);

        Ok(workflow_client)
    }
}
