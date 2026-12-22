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
use std::time::Duration;

use dapr::workflow::{
    ActivityContext, ActivityContextExt, ActivityOptions, RegistryExt, RetryPolicy, WorkflowClient,
    WorkflowContext, WorkflowContextExt,
};
use log::info;
use stdext::function_name;

use crate::todo::Todo;

pub const TODO_WORKFLOW: &str = "TodoWorkflow";
pub const TODO_EVENT: &str = "TodoEvent";
const SUCCESS_ACTIVITY: &str = "SuccessActivity";

async fn test_workflow(ctx: WorkflowContext) -> dapr::workflow::Result<Option<String>> {
    let input: String = ctx.get_input_typed()?;

    info!("Workflow started - waiting for event");

    let event_payload: String = ctx
        .wait_for_external_event_typed(TODO_EVENT, Some(Duration::from_secs(60)))
        .await?;

    if !ctx.is_replaying() {
        info!("Workflow received event payload: {event_payload}");
    }

    let retry_policy = RetryPolicy::new(3, Duration::from_millis(100))
        .with_backoff_coefficient(2.0)
        .with_max_retry_interval(Duration::from_secs(1));

    let result: String = ctx
        .call_activity_with_options_typed(
            SUCCESS_ACTIVITY,
            ActivityOptions::new()
                .with_input(input)
                .with_retry_policy(retry_policy),
        )
        .await?;

    Ok(Some(serde_json::to_string(&result)?))
}

async fn todo_activity(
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

pub fn create_client() -> impl Future<Output = anyhow::Result<WorkflowClient>> {
    async {
        let mut workflow_client = WorkflowClient::new().await?;

        /* Register workflow and activities */
        workflow_client
            .registry_mut()
            .add_workflow(TODO_WORKFLOW, test_workflow);

        workflow_client
            .registry_mut()
            .add_activity(SUCCESS_ACTIVITY, todo_activity);

        Ok(workflow_client)
    }
}
